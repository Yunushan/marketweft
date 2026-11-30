import { useEffect, useMemo, useRef, useState } from 'react'
import { CalendarYearRange, CALENDAR_MONTHS, coveredCalendarYears } from './CalendarYearRange'
import { formatAnnotationAnchor } from './chart-annotations'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SeriesMetadata } from './catalog-schema'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { AnnualReturnPoint, MarketCore } from './market-core'
import { ReturnChartPlot, WIDTH, HEIGHT } from './ReturnChartPlot'
import type { Asset } from './workspace'

const INSET = 8
const utc = (at: number) => formatAnnotationAnchor('time', at)
const percent = (value: bigint) => fixed(value, 6) + '%'

function formatClose(close: AnnualReturnPoint['current']) {
  return close ? <>{fixed(close.ticks, 6)}<br /><time dateTime={utc(close.at)}>{utc(close.at)}</time></> : '—'
}

export function AnnualReturnPathsChart({ asset, core, cutoff, exportOptions }: {
  asset: Asset
  core: MarketCore
  cutoff?: number
  exportOptions?: { metadata?: SeriesMetadata }
}) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const known = cutoff ?? asset.bars.at(-1)?.time
  const [[firstYear, lastYear], setYears] = useState(() => coveredCalendarYears(asset.bars))
  const [inspected, setInspected] = useState<number>()
  const [exportError, setExportError] = useState('')
  const selected = inspected ?? lastYear
  const { rows, error } = useMemo<{ rows?: AnnualReturnPoint[]; error?: string }>(() => {
    if (known === undefined) return {}
    try {
      return { rows: core.annualReturnPaths(asset.bars, firstYear, lastYear, known) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate annual return paths.' }
    }
  }, [asset.bars, core, firstYear, lastYear, known])

  const summary = useMemo(() => {
    const total = { minimum: 0n, maximum: 0n, observed: 0, unavailable: 0, pending: 0 }
    const years = new Map<number, AnnualReturnPoint[]>()
    for (const row of rows ?? []) {
      const group = years.get(row.year)
      if (group) group.push(row)
      else years.set(row.year, [row])
      if (row.percent !== null) {
        if (row.percent < total.minimum) total.minimum = row.percent
        if (row.percent > total.maximum) total.maximum = row.percent
        total.observed += 1
      } else if (row.window === 'complete') total.unavailable += 1
      else total.pending += 1
    }
    return { ...total, years }
  }, [rows])

  useEffect(() => {
    const ctx = canvas.current?.getContext('2d')
    if (!ctx) return
    const span = Number(summary.maximum - summary.minimum)
    const y = (value: bigint) => span ? HEIGHT - INSET - (HEIGHT - 2 * INSET) *
      Number(value - summary.minimum) / span : HEIGHT / 2
    const x = (month: number) => INSET + (WIDTH - 2 * INSET) * (month - 1) / 11
    ctx.clearRect(0, 0, WIDTH, HEIGHT)
    ctx.fillStyle = '#53646c'
    ctx.fillRect(INSET, y(0n), WIDTH - 2 * INSET, 1)
    function drawPath(year: number, points: AnnualReturnPoint[]) {
      if (!ctx) return
      ctx.fillStyle = year === selected ? '#69c9b6' : '#8494a7'
      ctx.strokeStyle = ctx.fillStyle
      ctx.lineWidth = year === selected ? 3 : 1
      ctx.beginPath()
      let connected = false
      for (const row of points) {
        if (row.percent === null) {
          connected = false
          continue
        }
        const px = x(row.month)
        const py = y(row.percent)
        if (connected) ctx.lineTo(px, py)
        else ctx.moveTo(px, py)
        connected = true
        ctx.fillRect(px - 2, py - 2, 4, 4)
      }
      ctx.stroke()
    }
    for (const [year, points] of summary.years) {
      if (year !== selected) drawPath(year, points)
    }
    const focused = summary.years.get(selected)
    if (focused) drawPath(selected, focused)
  }, [summary, selected])

  function download() {
    if (!rows || known === undefined) return
    if (sourcePermissionRestriction(exportOptions?.metadata?.sourceRights, 'redistribution')) {
      setExportError('Annual return paths CSV export requires a granted redistribution permission.')
      return
    }
    setExportError('')
    const header = 'known_through_utc,year,month,window,ytd_percent,baseline_utc,baseline_close,closing_utc,closing_price'
    const wireClose = (close: AnnualReturnPoint['current']) =>
      close ? [utc(close.at), fixed(close.ticks, 6)] : ['', '']
    const lines = rows.map(row => [utc(known), row.year, row.month, row.window,
      row.percent !== null ? fixed(row.percent, 6) : '',
      ...wireClose(row.baseline), ...wireClose(row.current)].join(','))
    const identity = (asset.venue + '-' + asset.symbol).replace(/[^A-Za-z0-9_.-]/g, '_')
    downloadFile(identity + '-annual-return-paths.csv', new Blob([[header, ...lines].join('\n') + '\n'],
      { type: 'text/csv;charset=utf-8' }))
  }

  return <section className="return-plot-panel" aria-label="Annual return paths chart">
    <CalendarYearRange label="Annual path year range" firstYear={firstYear} lastYear={lastYear} apply={(first, last) => {
      setYears([first, last])
      setInspected(undefined)
      setExportError('')
    }}>
      {exportOptions && <button className="outline" type="button" onClick={download} disabled={!rows}>
        Download annual return paths CSV
      </button>}
    </CalendarYearRange>
    {exportError && <p role="alert">{exportError}</p>}
    {error && <p role="alert">{error}</p>}
    {!rows && !error && <p role="status">No source closes are available.</p>}
    {rows && <>
      <p role="status">Plotted closes {summary.observed} · Missing completed months {summary.unavailable} · Pending months {summary.pending}</p>
      <ReturnChartPlot canvas={canvas} label="Year-to-date return paths aligned by UTC calendar month"
        xLabel="UTC calendar month" yLabel="Year-to-date return (%)"
        xRange={['Jan', 'Dec']} yRange={[percent(summary.minimum), percent(summary.maximum)]} />
      <label>Evidence year
        <select value={selected} onChange={event => setInspected(Number(event.target.value))}>
          {Array.from(summary.years.keys(), year => <option key={year} value={year}>{year}</option>)}
        </select>
      </label>
      <div className="return-evidence">
        <table aria-label="Annual return path evidence">
          <thead><tr><th scope="col">Month</th><th scope="col">Status</th><th scope="col">Year-to-date return</th>
            <th scope="col">December baseline</th><th scope="col">Month close</th></tr></thead>
          <tbody>{summary.years.get(selected)?.map(row => <tr key={row.month}>
            <th scope="row">{CALENDAR_MONTHS[row.month - 1]}</th>
            <td>{row.window === 'future' ? 'Future' : row.window !== 'complete' ? 'Pending' :
              row.percent === null ? 'Missing' : 'Complete'}</td>
            <td>{row.percent === null ? '—' : percent(row.percent)}</td>
            <td>{formatClose(row.baseline)}</td>
            <td>{formatClose(row.current)}</td>
          </tr>)}</tbody>
        </table>
      </div>
    </>}
  </section>
}
