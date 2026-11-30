import { useEffect, useMemo, useRef, useState } from 'react'
import { formatAnnotationAnchor } from './chart-annotations'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SeriesMetadata } from './catalog-schema'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { MarketCore, MonthlySeasonality, SeasonalReturnBox } from './market-core'
import { ReturnChartPlot, WIDTH, HEIGHT } from './ReturnChartPlot'
import type { Asset } from './workspace'

const INSET = 8
const MONTHS = [
  'January', 'February', 'March', 'April', 'May', 'June',
  'July', 'August', 'September', 'October', 'November', 'December',
]
const utcYear = (at: number) => new Date(at * 1000).getUTCFullYear()
const utc = (at: number) => formatAnnotationAnchor('time', at)
const percent = (value: bigint) => fixed(value, 6) + '%'
const boxValues = (box: SeasonalReturnBox) => [box.minimum, box.lowerQuartile, box.median, box.upperQuartile, box.maximum]

export function MonthlySeasonalityChart({ asset, core, cutoff, exportOptions }: {
  asset: Asset
  core: MarketCore
  cutoff?: number
  exportOptions?: { metadata?: SeriesMetadata }
}) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const latest = asset.bars.at(-1)?.time
  const known = cutoff ?? latest
  const defaultLast = latest === undefined ? 1 : utcYear(latest)
  const defaultFirst = asset.bars.length === 0 ? defaultLast :
    Math.max(defaultLast - 29, utcYear(asset.bars[0].time))
  const [first, setFirst] = useState(String(defaultFirst))
  const [last, setLast] = useState(String(defaultLast))
  const [years, setYears] = useState([defaultFirst, defaultLast])
  const [inspected, setInspected] = useState<number>()
  const [exportError, setExportError] = useState('')
  const [firstYear, lastYear] = years
  const { rows, error } = useMemo<{ rows?: MonthlySeasonality[]; error?: string }>(() => {
    if (known === undefined) return {}
    try {
      return { rows: core.monthlySeasonality(asset.bars, firstYear, lastYear, known) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate monthly seasonality.' }
    }
  }, [asset.bars, core, firstYear, lastYear, known])

  const summary = useMemo(() => {
    const total = { minimum: 0n, maximum: 0n, observed: 0, unavailable: 0, pending: 0 }
    for (const row of rows ?? []) {
      total.observed += row.observed
      total.unavailable += row.unavailable
      total.pending += row.pending
      if (row.distribution) {
        if (row.distribution.minimum < total.minimum) total.minimum = row.distribution.minimum
        if (row.distribution.maximum > total.maximum) total.maximum = row.distribution.maximum
      }
    }
    return total
  }, [rows])

  useEffect(() => {
    const ctx = canvas.current?.getContext('2d')
    if (!ctx || !rows) return
    const span = Number(summary.maximum - summary.minimum)
    const y = (value: bigint) => span ? HEIGHT - INSET - (HEIGHT - 2 * INSET) *
      Number(value - summary.minimum) / span : HEIGHT / 2
    const step = (WIDTH - 2 * INSET) / 12
    ctx.clearRect(0, 0, WIDTH, HEIGHT)
    ctx.fillStyle = '#53646c'
    ctx.fillRect(INSET, y(0n), WIDTH - 2 * INSET, 1)
    for (const row of rows) {
      if (!row.distribution) continue
      const [bottom, lower, middle, upper, top] = boxValues(row.distribution).map(y)
      const x = INSET + (row.month - 0.5) * step
      ctx.fillStyle = row.month === inspected ? '#ffda87' : '#69c9b6'
      ctx.fillRect(x - 1, top, 2, Math.max(1, bottom - top))
      ctx.fillRect(x - 5, top - 1, 10, 2)
      ctx.fillRect(x - 5, bottom - 1, 10, 2)
      ctx.fillRect(x - 10, upper, 20, Math.max(2, lower - upper))
      ctx.fillStyle = '#101922'
      ctx.fillRect(x - 10, middle - 1, 20, 2)
      if (lower === upper) {
        ctx.fillStyle = row.month === inspected ? '#ffda87' : '#69c9b6'
        ctx.fillRect(x - 10, middle - 1, 20, 2)
      }
    }
  }, [rows, summary, inspected])

  function download() {
    if (!rows || known === undefined) return
    if (sourcePermissionRestriction(exportOptions?.metadata?.sourceRights, 'redistribution')) {
      setExportError('Monthly seasonality CSV export requires a granted redistribution permission.')
      return
    }
    setExportError('')
    const header = 'known_through_utc,first_year,last_year,month,observed,unavailable,pending,' +
      'first_observed_year,last_observed_year,minimum_percent,lower_quartile_percent,median_percent,upper_quartile_percent,maximum_percent'
    const lines = rows.map(row => [utc(known), firstYear, lastYear, row.month, row.observed, row.unavailable,
      row.pending, row.firstYear ?? '', row.lastYear ?? '',
      ...(row.distribution ? boxValues(row.distribution).map(value => fixed(value, 6)) : ['', '', '', '', ''])].join(','))
    const identity = (asset.venue + '-' + asset.symbol).replace(/[^A-Za-z0-9_.-]/g, '_')
    downloadFile(identity + '-monthly-seasonality.csv', new Blob([[header, ...lines].join('\n') + '\n'],
      { type: 'text/csv;charset=utf-8' }))
  }

  return <section className="return-plot-panel" aria-label="Monthly seasonality chart">
    <form className="chart-export price-size-control" aria-label="Seasonality year range" onSubmit={event => {
      event.preventDefault()
      setYears([Number(first), Number(last)])
      setInspected(undefined)
      setExportError('')
    }}>
      <label>First UTC year
        <input required type="number" min="1" max="9999" value={first} onChange={event => setFirst(event.target.value)} />
      </label>
      <label>Last UTC year
        <input required type="number" min="1" max="9999" value={last} onChange={event => setLast(event.target.value)} />
      </label>
      <button className="outline" type="submit">Apply years</button>
      {exportOptions && <button className="outline" type="button" onClick={download} disabled={!rows}>
        Download monthly seasonality CSV
      </button>}
    </form>
    {exportError && <p role="alert">{exportError}</p>}
    {error && <p role="alert">{error}</p>}
    {!rows && !error && <p role="status">No source closes are available.</p>}
    {rows && <>
      <p role="status">Observed returns {summary.observed} · Missing completed months {summary.unavailable} · Pending months {summary.pending}</p>
      <ReturnChartPlot canvas={canvas} label="Completed monthly return boxes by calendar month"
        xLabel="UTC calendar month" yLabel="Monthly return (%)"
        xRange={['Jan', 'Dec']} yRange={[percent(summary.minimum), percent(summary.maximum)]} />
      <div className="return-evidence">
        <table aria-label="Monthly seasonality evidence">
          <thead><tr><th scope="col">Month</th><th scope="col">Minimum</th><th scope="col">Lower quartile</th>
            <th scope="col">Median</th><th scope="col">Upper quartile</th><th scope="col">Maximum</th>
            <th scope="col">Observed</th><th scope="col">Missing</th><th scope="col">Pending</th>
            <th scope="col">Observed years</th></tr></thead>
          <tbody>{rows.map(row => <tr key={row.month}>
            <th scope="row"><button className="outline" type="button" disabled={!row.distribution}
              aria-pressed={row.month === inspected} onClick={() => setInspected(row.month)}>
              {MONTHS[row.month - 1]}
            </button></th>
            {(row.distribution ? boxValues(row.distribution).map(percent) : Array<string>(5).fill('—')).map(
              (value, index) => <td key={index}>{value}</td>)}
            <td>{row.observed}</td><td>{row.unavailable}</td><td>{row.pending}</td>
            <td>{row.firstYear === null ? '—' : row.firstYear === row.lastYear ? row.firstYear :
              row.firstYear + '–' + row.lastYear}</td>
          </tr>)}</tbody>
        </table>
      </div>
    </>}
  </section>
}
