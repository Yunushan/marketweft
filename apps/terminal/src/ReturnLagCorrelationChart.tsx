import { useEffect, useMemo, useRef, useState } from 'react'
import { formatAnnotationAnchor } from './chart-annotations'
import type { TimeframeView } from './chart-export'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SeriesMetadata } from './catalog-schema'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { MarketCore, ReturnLagCorrelation } from './market-core'
import { ReturnChartPlot, WIDTH, HEIGHT } from './ReturnChartPlot'
import { returnCloseObservations } from './return-close-observations'
import type { Asset } from './workspace'

const INSET = 8
const utc = (at: number) => formatAnnotationAnchor('time', at)
const coefficient = (value: number) => fixed(BigInt(value), 6)

export function ReturnLagCorrelationChart({ asset, core, timeframe, cutoff, exportOptions, linkedTimestamp, onTimestamp }: {
  asset: Asset
  core: MarketCore
  timeframe?: TimeframeView
  cutoff?: number
  exportOptions?: { metadata?: SeriesMetadata }
  linkedTimestamp?: number | null
  onTimestamp?: (at: number | null) => void
}) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const [maxLag, setMaxLag] = useState(8)
  const [inspectedLag, setInspectedLag] = useState<number>()
  const [exportError, setExportError] = useState('')
  const { rows, error } = useMemo<{ rows?: ReturnLagCorrelation[]; error?: string }>(() => {
    try {
      return { rows: core.observedReturnLagCorrelation(maxLag, returnCloseObservations(asset.bars, timeframe)) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate return lag correlations.' }
    }
  }, [asset.bars, core, timeframe, maxLag])
  const eligible = rows?.filter(row => row.coefficient !== null).length ?? 0
  const hasWindows = rows?.some(row => row.pairs > 0 || row.unavailable > 0) ?? false

  useEffect(() => {
    const ctx = canvas.current?.getContext('2d')
    if (!ctx || !rows) return
    const mid = HEIGHT / 2
    const step = (WIDTH - 2 * INSET) / maxLag
    const barWidth = Math.min(14, step * 0.55)
    ctx.clearRect(0, 0, WIDTH, HEIGHT)
    ctx.fillStyle = '#53646c'
    ctx.fillRect(INSET, mid, WIDTH - 2 * INSET, 1)
    for (const row of rows) {
      if (row.coefficient === null) continue
      const height = (mid - INSET) * row.coefficient / 1_000_000
      const x = INSET + (row.lag - 0.5) * step
      const selected = linkedTimestamp == null ? row.lag === inspectedLag : row.lastAt === linkedTimestamp
      ctx.fillStyle = selected ? '#ffda87' : height < 0 ? '#da927f' : '#69c9b6'
      if (height === 0) {
        ctx.fillRect(x - 2, mid - 2, 4, 4)
      } else {
        ctx.fillRect(x - barWidth / 2, mid - Math.max(height, 0), barWidth, Math.abs(height))
      }
    }
  }, [rows, maxLag, inspectedLag, linkedTimestamp])

  function download() {
    if (!rows || !hasWindows) return
    if (sourcePermissionRestriction(exportOptions?.metadata?.sourceRights, 'redistribution')) {
      setExportError('Return lag correlation CSV export requires a granted redistribution permission.')
      return
    }
    setExportError('')
    const header = 'known_through_utc,rollup_seconds,lag,pairs,unavailable_windows,pearson_r,first_later_close_utc,last_later_close_utc'
    const prefix = [cutoff === undefined ? '' : utc(cutoff), timeframe?.targetSeconds ?? '']
    const lines = rows.map(row => [...prefix, row.lag, row.pairs, row.unavailable,
      row.coefficient === null ? '' : coefficient(row.coefficient),
      row.firstAt === null ? '' : utc(row.firstAt), row.lastAt === null ? '' : utc(row.lastAt)].join(','))
    const identity = (asset.venue + '-' + asset.symbol).replace(/[^A-Za-z0-9_.-]/g, '_')
    downloadFile(identity + '-return-lag-correlation.csv', new Blob([[header, ...lines].join('\n') + '\n'],
      { type: 'text/csv;charset=utf-8' }))
  }

  return <section className="return-plot-panel" aria-label="Return lag correlation chart">
    <div className="chart-export price-size-control">
      <label>Maximum return lag
        <select value={maxLag} onChange={event => {
          setMaxLag(Number(event.target.value))
          setInspectedLag(undefined)
          setExportError('')
          onTimestamp?.(null)
        }}>
          {[4, 8, 16, 32].map(value => <option key={value} value={value}>{value}</option>)}
        </select>
      </label>
      {exportOptions && <button className="outline" type="button" onClick={download} disabled={!hasWindows}>
        Download lag correlation CSV
      </button>}
      {exportError && <p role="alert">{exportError}</p>}
      {error && <p role="alert">{error}</p>}
    </div>
    {rows && <p role="status">Defined correlations {eligible} of {maxLag}</p>}
    {rows && <>
      <ReturnChartPlot canvas={canvas} label="Signed Pearson correlations by return lag"
        xLabel="Return lag" yLabel="Pearson correlation"
        xRange={['1', String(maxLag)]} yRange={['−1', '+1']} />
      <div className="return-evidence">
        <table aria-label="Return lag correlation evidence">
          <thead><tr><th scope="col">Lag</th><th scope="col">Correlation</th><th scope="col">Pairs</th>
            <th scope="col">Unavailable</th><th scope="col">First later close (UTC)</th>
            <th scope="col">Last later close (UTC)</th></tr></thead>
          <tbody>{rows.map(row => <tr key={row.lag}>
            <th scope="row">{row.lag}</th>
            <td>{row.coefficient === null ? 'Unavailable' : coefficient(row.coefficient)}</td>
            <td>{row.pairs}</td><td>{row.unavailable}</td>
            <td>{row.firstAt === null ? '—' : <time dateTime={utc(row.firstAt)}>{utc(row.firstAt)}</time>}</td>
            <td>{row.lastAt === null ? '—' : <button className="outline" type="button"
              aria-pressed={linkedTimestamp == null ? row.lag === inspectedLag : row.lastAt === linkedTimestamp}
              onClick={() => {
                setInspectedLag(row.lag)
                onTimestamp?.(row.lastAt)
              }}>{utc(row.lastAt)}</button>}</td>
          </tr>)}</tbody>
        </table>
      </div>
    </>}
  </section>
}
