import { useEffect, useMemo, useRef, useState } from 'react'
import { formatAnnotationAnchor } from './chart-annotations'
import type { TimeframeView } from './chart-export'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SeriesMetadata } from './catalog-schema'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { LagReturn, MarketCore, ReturnLag } from './market-core'
import { ReturnChartPlot, WIDTH, HEIGHT } from './ReturnChartPlot'
import { returnCloseObservations } from './return-close-observations'
import type { Asset } from './workspace'

const PAGE_SIZE = 12
const INSET = 8
const utc = (at: number) => formatAnnotationAnchor('time', at)
const percent = (ticks: bigint) => fixed(ticks, 6) + '%'

function exportReturn(row: LagReturn) {
  return [fixed(row.percent, 6), utc(row.priorAt), fixed(row.priorClose, 6), utc(row.at), fixed(row.close, 6)]
}

export function ReturnLagChart({ asset, core, timeframe, cutoff, exportOptions, linkedTimestamp, onTimestamp }: {
  asset: Asset
  core: MarketCore
  timeframe?: TimeframeView
  cutoff?: number
  exportOptions?: { metadata?: SeriesMetadata }
  linkedTimestamp?: number | null
  onTimestamp?: (at: number | null) => void
}) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const [lag, setLag] = useState(1)
  const [requestedPage, setPage] = useState(0)
  const [inspectedAt, setInspectedAt] = useState<number>()
  const [exportError, setExportError] = useState('')
  const { report, error } = useMemo<{ report?: ReturnLag; error?: string }>(() => {
    try {
      return { report: core.observedReturnLag(lag, returnCloseObservations(asset.bars, timeframe)) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate the return lag scatter.' }
    }
  }, [asset.bars, core, timeframe, lag])
  const selectedAt = linkedTimestamp ?? inspectedAt
  const lastPage = Math.max(0, Math.ceil((report?.points.length ?? 0) / PAGE_SIZE) - 1)
  const page = Math.min(requestedPage, lastPage)
  const first = page * PAGE_SIZE
  const visible = report?.points.slice(first, first + PAGE_SIZE) ?? []
  const range = useMemo(() => {
    const firstPoint = report?.points[0]
    if (!firstPoint) return
    let minimum = firstPoint.earlier.percent
    let maximum = minimum
    for (const point of report.points) {
      for (const value of [point.earlier.percent, point.later.percent]) {
        if (value < minimum) minimum = value
        if (value > maximum) maximum = value
      }
    }
    return { minimum, maximum }
  }, [report])

  useEffect(() => {
    const ctx = canvas.current?.getContext('2d')
    if (!ctx || !report || !range) return
    const span = Number(range.maximum - range.minimum)
    ctx.clearRect(0, 0, WIDTH, HEIGHT)
    ctx.fillStyle = '#69c9b6'
    let selected: { x: number; y: number } | undefined
    for (const point of report.points) {
      const x = span ? INSET + (WIDTH - 2 * INSET) * Number(point.earlier.percent - range.minimum) / span : WIDTH / 2
      const y = span ? HEIGHT - INSET - (HEIGHT - 2 * INSET) * Number(point.later.percent - range.minimum) / span : HEIGHT / 2
      ctx.fillRect(x - 2, y - 2, 4, 4)
      if (point.later.at === selectedAt) selected = { x, y }
    }
    if (selected) {
      ctx.strokeStyle = '#ffda87'
      ctx.lineWidth = 2
      ctx.strokeRect(selected.x - 6, selected.y - 6, 12, 12)
    }
  }, [report, range, selectedAt])

  function download() {
    if (!report?.points.length) return
    if (sourcePermissionRestriction(exportOptions?.metadata?.sourceRights, 'redistribution')) {
      setExportError('Return lag CSV export requires a granted redistribution permission.')
      return
    }
    setExportError('')
    const header = 'known_through_utc,rollup_seconds,lag,paired_returns,unavailable_windows,' +
      'earlier_return_percent,earlier_prior_utc,earlier_prior_close,earlier_close_utc,earlier_close,' +
      'later_return_percent,later_prior_utc,later_prior_close,later_close_utc,later_close'
    const prefix = [cutoff === undefined ? '' : utc(cutoff), timeframe?.targetSeconds ?? '', lag,
      report.points.length, report.unavailable]
    const rows = report.points.map(point => [...prefix, ...exportReturn(point.earlier), ...exportReturn(point.later)].join(','))
    const identity = (asset.venue + '-' + asset.symbol).replace(/[^A-Za-z0-9_.-]/g, '_')
    downloadFile(identity + '-return-lag.csv', new Blob([[header, ...rows].join('\n') + '\n'],
      { type: 'text/csv;charset=utf-8' }))
  }

  return <section className="return-plot-panel" aria-label="Return lag scatter chart">
    <div className="chart-export price-size-control">
      <label>Return lag
        <select value={lag} onChange={event => {
          setLag(Number(event.target.value))
          setPage(0)
          setInspectedAt(undefined)
          setExportError('')
          onTimestamp?.(null)
        }}>
          {[1, 2, 5, 10].map(value => <option key={value} value={value}>{value}</option>)}
        </select>
      </label>
      {exportOptions && <button className="outline" type="button" onClick={download} disabled={!range}>
        Download return lag CSV
      </button>}
      {exportError && <p role="alert">{exportError}</p>}
      {error && <p role="alert">{error}</p>}
    </div>
    {report && <p role="status">Paired returns {report.points.length} · Unavailable windows {report.unavailable}</p>}
    {report && !range && <p>No continuous positive-close window covers the selected lag.</p>}
    {report && range && <>
      <ReturnChartPlot canvas={canvas} label="Earlier returns paired with later returns at the selected lag"
        xLabel="Earlier return (%)" yLabel="Later return (%)"
        xRange={[percent(range.minimum), percent(range.maximum)]}
        yRange={[percent(range.minimum), percent(range.maximum)]} />
      <div className="return-evidence">
        <table aria-label="Return lag evidence">
          <thead><tr><th scope="col">Earlier return</th><th scope="col">Earlier close</th>
            <th scope="col">Later return</th><th scope="col">Later close</th></tr></thead>
          <tbody>{visible.map(({ earlier, later }) => <tr key={later.at}>
            <th scope="row">{percent(earlier.percent)}</th>
            <td>{fixed(earlier.close, 6)}<br /><time dateTime={utc(earlier.at)}>{utc(earlier.at)}</time></td>
            <td>{percent(later.percent)}</td>
            <td>{fixed(later.close, 6)}<br /><button className="outline" type="button"
              aria-pressed={selectedAt === later.at} onClick={() => {
                setInspectedAt(later.at)
                onTimestamp?.(later.at)
              }}>{utc(later.at)}</button></td>
          </tr>)}</tbody>
        </table>
      </div>
      {lastPage > 0 && <div className="return-distribution-pages">
        <button className="outline" type="button" disabled={page === 0} onClick={() => setPage(page - 1)}>
          Previous return pairs
        </button>
        <span>Pairs {first + 1}–{first + visible.length} of {report.points.length}</span>
        <button className="outline" type="button" disabled={page === lastPage} onClick={() => setPage(page + 1)}>
          Next return pairs
        </button>
      </div>}
    </>}
  </section>
}
