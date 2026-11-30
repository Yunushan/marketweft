import { useEffect, useMemo, useRef, useState } from 'react'
import { formatAnnotationAnchor } from './chart-annotations'
import type { TimeframeView } from './chart-export'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SeriesMetadata } from './catalog-schema'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { MarketCore, NormalQq } from './market-core'
import { returnCloseObservations } from './return-close-observations'
import type { Asset } from './workspace'

const PAGE_SIZE = 12
const WIDTH = 640
const HEIGHT = 216
const INSET = 8
const utc = (at: number) => formatAnnotationAnchor('time', at)
const sigma = (value: number) => fixed(BigInt(value), 6)

export function NormalQqChart({ asset, core, timeframe, cutoff, exportOptions, linkedTimestamp, onTimestamp }: {
  asset: Asset
  core: MarketCore
  timeframe?: TimeframeView
  cutoff?: number
  exportOptions?: { metadata?: SeriesMetadata }
  linkedTimestamp?: number | null
  onTimestamp?: (at: number | null) => void
}) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const [requestedPage, setPage] = useState(0)
  const [inspectedAt, setInspectedAt] = useState<number>()
  const [exportError, setExportError] = useState('')
  const result = useMemo<{ report?: NormalQq; error?: string }>(() => {
    try {
      return { report: core.observedNormalQq(returnCloseObservations(asset.bars, timeframe)) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate the Normal Q–Q plot.' }
    }
  }, [asset.bars, core, timeframe])
  const points = result.report?.points
  const selectedAt = linkedTimestamp ?? inspectedAt
  const firstPoint = points?.[0]
  const lastPoint = points?.at(-1)
  const lastPage = Math.max(0, Math.ceil((points?.length ?? 0) / PAGE_SIZE) - 1)
  const page = Math.min(requestedPage, lastPage)
  const first = page * PAGE_SIZE
  const visible = points?.slice(first, first + PAGE_SIZE) ?? []

  useEffect(() => {
    const ctx = canvas.current?.getContext('2d')
    if (!ctx || !points || !firstPoint || !lastPoint) return
    const qMin = firstPoint.quantile
    const qSpan = lastPoint.quantile - qMin
    const rMin = firstPoint.percent
    const rSpan = Number(lastPoint.percent - rMin)
    ctx.clearRect(0, 0, WIDTH, HEIGHT)
    ctx.fillStyle = '#69c9b6'
    let target: { x: number; y: number } | undefined
    for (const point of points) {
      const x = qSpan ? INSET + (WIDTH - 2 * INSET) * (point.quantile - qMin) / qSpan : WIDTH / 2
      const y = rSpan ? HEIGHT - INSET - (HEIGHT - 2 * INSET) * Number(point.percent - rMin) / rSpan : HEIGHT / 2
      ctx.fillRect(x - 2, y - 2, 4, 4)
      if (point.at === selectedAt) target = { x, y }
    }
    if (target) {
      ctx.strokeStyle = '#ffda87'
      ctx.lineWidth = 2
      ctx.strokeRect(target.x - 6, target.y - 6, 12, 12)
    }
  }, [firstPoint, lastPoint, points, selectedAt])

  function download() {
    const report = result.report
    if (!report?.points.length) return
    if (sourcePermissionRestriction(exportOptions?.metadata?.sourceRights, 'redistribution')) {
      setExportError('Normal Q–Q CSV export requires a granted redistribution permission.')
      return
    }
    setExportError('')
    const header = 'known_through_utc,rollup_seconds,pairs,unavailable_pairs,unchanged_pairs,rank,' +
      'normal_quantile,return_percent,prior_close_utc,prior_close,close_utc,close'
    const prefix = [cutoff === undefined ? '' : utc(cutoff), timeframe?.targetSeconds ?? '',
      report.points.length, report.unavailable, report.unchanged]
    const rows = report.points.map((point, index) => [...prefix, index + 1, sigma(point.quantile),
      fixed(point.percent, 6), utc(point.priorAt), fixed(point.priorClose, 6),
      utc(point.at), fixed(point.close, 6)].join(','))
    const identity = (asset.venue + '-' + asset.symbol).replace(/[^A-Za-z0-9_.-]/g, '_')
    downloadFile(identity + '-normal-qq.csv', new Blob([[header, ...rows].join('\n') + '\n'],
      { type: 'text/csv;charset=utf-8' }))
  }

  return <section className="normal-qq" aria-label="Normal Q–Q chart">
    {exportOptions && <button className="outline" type="button" onClick={download} disabled={!points?.length}>
      Download Normal Q–Q CSV
    </button>}
    {exportError && <p role="alert">{exportError}</p>}
    {result.error && <p role="alert">{result.error}</p>}
    {result.report && <p role="status">Eligible returns {points?.length} · Unavailable pairs {result.report.unavailable} · Unchanged {result.report.unchanged}</p>}
    {points && !points.length && <p>At least one adjacent pair of positive closes is needed.</p>}
    {firstPoint && lastPoint && <>
      <figure className="normal-qq-figure">
        <figcaption>Observed return (%)</figcaption>
        <div className="normal-qq-plot">
          <div className="normal-qq-range" aria-hidden="true">
            <span>{fixed(lastPoint.percent, 6)}%</span><span>{fixed(firstPoint.percent, 6)}%</span>
          </div>
          <canvas ref={canvas} width={WIDTH} height={HEIGHT} role="img"
            aria-label="Ordered returns against standard normal quantiles" />
          <div className="normal-qq-ticks" aria-hidden="true">
            <span>{sigma(firstPoint.quantile)}</span><span>{sigma(lastPoint.quantile)}</span>
          </div>
          <p>Standard normal quantile (σ)</p>
        </div>
      </figure>
      <div className="normal-qq-evidence">
        <table aria-label="Ranked return evidence">
          <thead><tr><th scope="col">Rank</th><th scope="col">Quantile</th><th scope="col">Return</th>
            <th scope="col">Prior close</th><th scope="col">Observed close</th></tr></thead>
          <tbody>{visible.map((point, index) => <tr key={point.at}>
            <th scope="row">{first + index + 1}</th>
            <td>{sigma(point.quantile)}</td><td>{fixed(point.percent, 6)}%</td>
            <td>{fixed(point.priorClose, 6)}<br /><time dateTime={utc(point.priorAt)}>{utc(point.priorAt)}</time></td>
            <td>{fixed(point.close, 6)}<br /><button className="outline" type="button"
              aria-pressed={selectedAt === point.at} onClick={() => {
                setInspectedAt(point.at)
                onTimestamp?.(point.at)
              }}>{utc(point.at)}</button></td>
          </tr>)}</tbody>
        </table>
      </div>
      {lastPage > 0 && <div className="return-distribution-pages">
        <button className="outline" type="button" disabled={page === 0} onClick={() => setPage(page - 1)}>
          Previous points
        </button>
        <span>Points {first + 1}–{first + visible.length} of {points?.length}</span>
        <button className="outline" type="button" disabled={page === lastPage} onClick={() => setPage(page + 1)}>
          Next points
        </button>
      </div>}
    </>}
  </section>
}
