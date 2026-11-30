import { useEffect, useMemo, useRef, useState } from 'react'
import { formatAnnotationAnchor } from './chart-annotations'
import type { TimeframeView } from './chart-export'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SeriesMetadata } from './catalog-schema'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { MarketCore, ReturnEcdf } from './market-core'
import { ReturnChartPlot, WIDTH, HEIGHT } from './ReturnChartPlot'
import { returnCloseObservations } from './return-close-observations'
import type { Asset } from './workspace'

const PAGE_SIZE = 12
const X_INSET = 24
const Y_INSET = 8
const utc = (at: number) => formatAnnotationAnchor('time', at)

function share(count: number, pairs: number) {
  return fixed(BigInt(Math.round(count * 100_000_000 / pairs)), 6) + '%'
}

export function ReturnEcdfChart({ asset, core, timeframe, cutoff, exportOptions, linkedTimestamp, onTimestamp }: {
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
  const { report, error } = useMemo<{ report?: ReturnEcdf; error?: string }>(() => {
    try {
      return { report: core.observedReturnEcdf(returnCloseObservations(asset.bars, timeframe)) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate the cumulative return distribution.' }
    }
  }, [asset.bars, core, timeframe])
  const firstStep = report?.steps[0]
  const lastStep = report?.steps.at(-1)
  const selectedAt = linkedTimestamp ?? inspectedAt
  const lastPage = Math.max(0, Math.ceil((report?.steps.length ?? 0) / PAGE_SIZE) - 1)
  const page = Math.min(requestedPage, lastPage)
  const first = page * PAGE_SIZE
  const visible = report?.steps.slice(first, first + PAGE_SIZE) ?? []

  useEffect(() => {
    const ctx = canvas.current?.getContext('2d')
    if (!ctx || !report || !firstStep || !lastStep) return
    const span = lastStep.change * firstStep.priorClose - firstStep.change * lastStep.priorClose
    let y = HEIGHT - Y_INSET
    let selected: { x: number; y: number } | undefined
    ctx.clearRect(0, 0, WIDTH, HEIGHT)
    ctx.beginPath()
    ctx.moveTo(Y_INSET, y)
    for (const step of report.steps) {
      const offset = step.change * firstStep.priorClose - firstStep.change * step.priorClose
      const x = span === 0n ? WIDTH / 2 : X_INSET + (WIDTH - 2 * X_INSET) *
        (Number(offset * lastStep.priorClose) / Number(span * step.priorClose))
      ctx.lineTo(x, y)
      y = HEIGHT - Y_INSET - (HEIGHT - 2 * Y_INSET) * step.cumulative / report.pairs
      ctx.lineTo(x, y)
      if (selectedAt === step.firstAt || selectedAt === step.lastAt) selected = { x, y }
    }
    ctx.lineTo(WIDTH - Y_INSET, y)
    ctx.strokeStyle = '#69c9b6'
    ctx.lineWidth = 2
    ctx.stroke()
    if (selected) {
      ctx.fillStyle = '#ffda87'
      ctx.fillRect(selected.x - 3, selected.y - 3, 6, 6)
    }
  }, [report, firstStep, lastStep, selectedAt])

  function download() {
    if (!report?.steps.length) return
    if (sourcePermissionRestriction(exportOptions?.metadata?.sourceRights, 'redistribution')) {
      setExportError('Cumulative return CSV export requires a granted redistribution permission.')
      return
    }
    setExportError('')
    const header = 'known_through_utc,rollup_seconds,pairs,unavailable_pairs,unchanged_pairs,' +
      'return_percent,change_ticks,prior_close_ticks,at_return,at_or_below,first_close_utc,last_close_utc'
    const prefix = [cutoff === undefined ? '' : utc(cutoff), timeframe?.targetSeconds ?? '',
      report.pairs, report.unavailable, report.unchanged]
    const rows = report.steps.map(step => [...prefix, fixed(step.percent, 6), step.change,
      step.priorClose, step.count, step.cumulative, utc(step.firstAt), utc(step.lastAt)].join(','))
    const identity = (asset.venue + '-' + asset.symbol).replace(/[^A-Za-z0-9_.-]/g, '_')
    downloadFile(identity + '-return-ecdf.csv', new Blob([[header, ...rows].join('\n') + '\n'],
      { type: 'text/csv;charset=utf-8' }))
  }

  return <section className="return-plot-panel" aria-label="Cumulative return distribution chart">
    {exportOptions && <button className="outline" type="button" onClick={download} disabled={!firstStep}>
      Download cumulative return CSV
    </button>}
    {exportError && <p role="alert">{exportError}</p>}
    {error && <p role="alert">{error}</p>}
    {report && <p role="status">Eligible returns {report.pairs} · Unavailable pairs {report.unavailable} · Unchanged {report.unchanged}</p>}
    {report && !firstStep && <p>At least one adjacent pair of positive closes is needed.</p>}
    {report && firstStep && lastStep && <>
      <ReturnChartPlot canvas={canvas} label="Cumulative share at or below each observed return"
        xLabel="Observed return (%)" yLabel="Share at or below (%)"
        xRange={[fixed(firstStep.percent, 6) + '%', fixed(lastStep.percent, 6) + '%']} yRange={['0%', '100%']} />
      <div className="return-evidence">
        <table aria-label="Cumulative return evidence">
          <thead><tr><th scope="col">Return</th><th scope="col">At return</th><th scope="col">At or below</th>
            <th scope="col">First close (UTC)</th><th scope="col">Last close (UTC)</th></tr></thead>
          <tbody>{visible.map(step => <tr key={step.firstAt}>
            <th scope="row" title={step.change + ' / ' + step.priorClose}>{fixed(step.percent, 6)}%</th>
            <td>{step.count}</td><td>{step.cumulative} / {report.pairs} · {share(step.cumulative, report.pairs)}</td>
            <td><button className="outline" type="button" aria-pressed={selectedAt === step.firstAt} onClick={() => {
              setInspectedAt(step.firstAt)
              onTimestamp?.(step.firstAt)
            }}>{utc(step.firstAt)}</button></td>
            <td><time dateTime={utc(step.lastAt)}>{utc(step.lastAt)}</time></td>
          </tr>)}</tbody>
        </table>
      </div>
      {lastPage > 0 && <div className="return-distribution-pages">
        <button className="outline" type="button" disabled={page === 0} onClick={() => setPage(page - 1)}>
          Previous returns
        </button>
        <span>Returns {first + 1}–{first + visible.length} of {report.steps.length}</span>
        <button className="outline" type="button" disabled={page === lastPage} onClick={() => setPage(page + 1)}>
          Next returns
        </button>
      </div>}
    </>}
  </section>
}
