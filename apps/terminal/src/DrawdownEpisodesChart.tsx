import { useEffect, useMemo, useRef, useState } from 'react'
import { formatAnnotationAnchor } from './chart-annotations'
import type { TimeframeView } from './chart-export'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SeriesMetadata } from './catalog-schema'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { DrawdownEpisodes, MarketCore } from './market-core'
import { ReturnChartPlot, WIDTH, HEIGHT } from './ReturnChartPlot'
import { returnCloseObservations } from './return-close-observations'
import type { Asset } from './workspace'

const INSET = 8
const PAGE_SIZE = 12
const LABELS = { recovered: 'Recovered', open: 'Open', interrupted: 'Interrupted' }
const COLORS = { recovered: '#69c9b6', open: '#ffda87', interrupted: '#da927f' }
const utc = (at: number) => formatAnnotationAnchor('time', at)

export function DrawdownEpisodesChart({ asset, core, timeframe, cutoff, exportOptions, linkedTimestamp, onTimestamp }: {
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
  const { report, error } = useMemo<{ report?: DrawdownEpisodes; error?: string }>(() => {
    try {
      return { report: core.observedDrawdownEpisodes(returnCloseObservations(asset.bars, timeframe)) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate drawdown episodes.' }
    }
  }, [asset.bars, core, timeframe])
  const selectedAt = linkedTimestamp ?? inspectedAt
  const summary = useMemo(() => {
    let duration = 0
    let depth = 0n
    const counts = { recovered: 0, open: 0, interrupted: 0 }
    for (const row of report?.episodes ?? []) {
      duration = Math.max(duration, row.durationSeconds)
      if (row.depth < depth) depth = row.depth
      counts[row.status] += 1
    }
    return { duration, depth, counts }
  }, [report])
  const lastPage = Math.max(0, Math.ceil((report?.episodes.length ?? 0) / PAGE_SIZE) - 1)
  const page = Math.min(requestedPage, lastPage)
  const first = page * PAGE_SIZE
  const visible = report?.episodes.slice(first, first + PAGE_SIZE) ?? []

  useEffect(() => {
    const ctx = canvas.current?.getContext('2d')
    if (!ctx || !report || !summary.duration) return
    ctx.clearRect(0, 0, WIDTH, HEIGHT)
    ctx.fillStyle = '#53646c'
    ctx.fillRect(INSET, INSET, WIDTH - 2 * INSET, 1)
    let selected: { x: number; y: number } | undefined
    for (const row of report.episodes) {
      const x = INSET + (WIDTH - 2 * INSET) * row.durationSeconds / summary.duration
      const y = summary.depth === 0n ? INSET : INSET + (HEIGHT - 2 * INSET) * Number(row.depth) / Number(summary.depth)
      ctx.fillStyle = COLORS[row.status]
      ctx.fillRect(x - 3, y - 3, 6, 6)
      if (row.end.at === selectedAt) selected = { x, y }
    }
    if (selected) {
      ctx.strokeStyle = '#e7eeea'
      ctx.lineWidth = 2
      ctx.strokeRect(selected.x - 7, selected.y - 7, 14, 14)
    }
  }, [report, summary, selectedAt])

  function download() {
    if (!report?.episodes.length) return
    if (sourcePermissionRestriction(exportOptions?.metadata?.sourceRights, 'redistribution')) {
      setExportError('Drawdown episode CSV export requires a granted redistribution permission.')
      return
    }
    setExportError('')
    const header = 'known_through_utc,rollup_seconds,unavailable_closes,status,depth_percent,duration_seconds,' +
      'peak_utc,peak_close,trough_utc,trough_close,end_utc,end_close'
    const prefix = [cutoff === undefined ? '' : utc(cutoff), timeframe?.targetSeconds ?? '', report.unavailable]
    const lines = report.episodes.map(row => [...prefix, row.status, fixed(row.depth, 6), row.durationSeconds,
      utc(row.peak.at), fixed(row.peak.ticks, 6), utc(row.trough.at), fixed(row.trough.ticks, 6),
      utc(row.end.at), fixed(row.end.ticks, 6)].join(','))
    const identity = (asset.venue + '-' + asset.symbol).replace(/[^A-Za-z0-9_.-]/g, '_')
    downloadFile(identity + '-drawdown-episodes.csv', new Blob([[header, ...lines].join('\n') + '\n'],
      { type: 'text/csv;charset=utf-8' }))
  }

  return <section className="return-plot-panel" aria-label="Drawdown episodes chart">
    {exportOptions && <button className="outline" type="button" onClick={download} disabled={!report?.episodes.length}>
      Download drawdown episodes CSV
    </button>}
    {exportError && <p role="alert">{exportError}</p>}
    {error && <p role="alert">{error}</p>}
    {report && <p role="status">Recovered {summary.counts.recovered} · Open {summary.counts.open} · Interrupted {summary.counts.interrupted} · Unavailable closes {report.unavailable}</p>}
    {report && !report.episodes.length && <p>No drawdown episodes at this cutoff.</p>}
    {report && report.episodes.length > 0 && <>
      <ReturnChartPlot canvas={canvas} label="Drawdown depth against observed duration"
        xLabel="Duration (seconds)" yLabel="Peak-to-trough depth (%)"
        xRange={['0', String(summary.duration)]} yRange={[fixed(summary.depth, 6) + '%', '0%']} />
      <div className="return-evidence">
        <table aria-label="Drawdown episode evidence">
          <thead><tr><th scope="col">Status</th><th scope="col">Depth</th><th scope="col">Duration</th>
            <th scope="col">Peak close</th><th scope="col">Trough close</th><th scope="col">End close</th></tr></thead>
          <tbody>{visible.map(row => <tr key={row.peak.at}>
            <th scope="row" style={{ color: COLORS[row.status] }}>{LABELS[row.status]}</th>
            <td>{fixed(row.depth, 6)}%</td><td>{row.durationSeconds} s</td>
            <td>{fixed(row.peak.ticks, 6)}<br /><time dateTime={utc(row.peak.at)}>{utc(row.peak.at)}</time></td>
            <td>{fixed(row.trough.ticks, 6)}<br /><time dateTime={utc(row.trough.at)}>{utc(row.trough.at)}</time></td>
            <td>{fixed(row.end.ticks, 6)}<br /><button className="outline" type="button"
              aria-pressed={selectedAt === row.end.at} onClick={() => {
                setInspectedAt(row.end.at)
                onTimestamp?.(row.end.at)
              }}>{utc(row.end.at)}</button></td>
          </tr>)}</tbody>
        </table>
      </div>
      {lastPage > 0 && <div className="return-distribution-pages">
        <button className="outline" type="button" disabled={page === 0} onClick={() => setPage(page - 1)}>
          Previous episodes
        </button>
        <span>Episodes {first + 1}–{first + visible.length} of {report.episodes.length}</span>
        <button className="outline" type="button" disabled={page === lastPage} onClick={() => setPage(page + 1)}>
          Next episodes
        </button>
      </div>}
    </>}
  </section>
}
