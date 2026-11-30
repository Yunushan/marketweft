import { useMemo, useState } from 'react'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SeriesMetadata } from './catalog-schema'
import type { TimeframeView } from './chart-export'
import { formatAnnotationAnchor } from './chart-annotations'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { MarketCore, ReturnDistribution } from './market-core'
import type { Asset } from './workspace'

const PAGE_SIZE = 12

export function ReturnDistributionChart({ asset, core, timeframe, cutoff, exportOptions }: {
  asset: Asset
  core: MarketCore
  timeframe?: TimeframeView
  cutoff?: number
  exportOptions?: { metadata?: SeriesMetadata }
}) {
  const [width, setWidth] = useState(100)
  const [requestedPage, setPage] = useState(0)
  const [exportError, setExportError] = useState('')
  const result = useMemo<{ report?: ReturnDistribution; error?: string }>(() => {
    try {
      const observations = timeframe ? timeframe.buckets.map(bucket => ({
        time: 'closeTime' in bucket ? bucket.closeTime : bucket.bar.time + timeframe.targetSeconds,
        close: bucket.observedBars === bucket.expectedBars ? bucket.bar.close : null,
      })) : asset.bars
      return { report: core.observedReturnDistribution(width, observations) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate the return distribution.' }
    }
  }, [asset.bars, core, timeframe, width])

  const { report } = result
  const highest = report?.bins.reduce((max, bin) => Math.max(max, bin.count), 1) ?? 1
  const lastPage = Math.max(0, Math.ceil((report?.bins.length ?? 0) / PAGE_SIZE) - 1)
  const page = Math.min(requestedPage, lastPage)
  const first = page * PAGE_SIZE
  const displayed = report?.bins.slice(first, first + PAGE_SIZE) ?? []
  const timestamp = (at: number) => formatAnnotationAnchor('time', at)

  function download() {
    if (!report) return
    if (sourcePermissionRestriction(exportOptions?.metadata?.sourceRights, 'redistribution')) {
      setExportError('Return distribution CSV export requires a granted redistribution permission.')
      return
    }
    setExportError('')
    const header = 'known_through_utc,rollup_seconds,bin_width_bp,pairs,unavailable_pairs,unchanged_pairs,' +
      'lower_percent,upper_percent_exclusive,count,first_return_utc,last_return_utc'
    const prefix = [cutoff === undefined ? '' : timestamp(cutoff), timeframe?.targetSeconds ?? '', width,
      report.pairs, report.unavailable, report.unchanged]
    const rows = report.bins.map(bin => [...prefix, fixed(bin.lower, 6), fixed(bin.upper, 6), bin.count,
      timestamp(bin.firstAt), timestamp(bin.lastAt)].join(','))
    const identity = (asset.venue + '-' + asset.symbol).replace(/[^A-Za-z0-9_.-]/g, '_')
    downloadFile(identity + '-return-distribution.csv', new Blob([[header, ...rows].join('\n') + '\n'],
      { type: 'text/csv;charset=utf-8' }))
  }

  return <section className="return-distribution" aria-label="Return distribution chart">
    <div className="chart-export price-size-control">
      <label>Return bin width
        <select value={width} onChange={event => {
          setWidth(Number(event.target.value))
          setPage(0)
          setExportError('')
        }}>
          <option value={25}>0.25%</option>
          <option value={100}>1%</option>
          <option value={500}>5%</option>
        </select>
      </label>
      {exportOptions && <button className="outline" type="button" onClick={download} disabled={!report?.bins.length}>
        Download return distribution
      </button>}
      {exportError && <p role="alert">{exportError}</p>}
    </div>
    {result.error && <p role="alert">{result.error}</p>}
    {report && <p role="status">Eligible returns {report.pairs} · Unavailable pairs {report.unavailable} · Unchanged {report.unchanged}</p>}
    {report && !report.bins.length && <p>At least one adjacent pair of positive closes is needed.</p>}
    {report && displayed.length > 0 && <>
      <table aria-label="Occupied return bins">
        <thead><tr><th scope="col">Return band</th><th scope="col">Pairs</th></tr></thead>
        <tbody>{displayed.map(bin => <tr key={String(bin.lower)}>
          <th scope="row">[{fixed(bin.lower, 6)}%, {fixed(bin.upper, 6)}%)</th>
          <td>
            <div className="return-distribution-count">
              <span className={bin.lower < 0n ? 'is-loss' : undefined}
                style={{ width: String(100 * bin.count / highest) + '%' }} aria-hidden="true" />
              <strong>{bin.count}</strong>
            </div>
          </td>
        </tr>)}</tbody>
      </table>
      {lastPage > 0 && <div className="return-distribution-pages">
        <button className="outline" type="button" disabled={page === 0}
          onClick={() => setPage(page - 1)}>Previous bins</button>
        <span>Bins {first + 1}–{first + displayed.length} of {report.bins.length}</span>
        <button className="outline" type="button" disabled={page === lastPage}
          onClick={() => setPage(page + 1)}>Next bins</button>
      </div>}
    </>}
  </section>
}
