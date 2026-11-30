import { useMemo, useState } from 'react'
import { quoteText } from './chart-export'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SourceRights } from './catalog-schema'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { Bar, MarketCore, SessionReturnClose, SessionWeekdayReturns } from './market-core'
import { utc } from './workspace'

const weekdays = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday']
const tradingDate = (value: number) => utc(value).slice(0, 10)
const exact = (value: bigint | null) => value === null ? '' : fixed(value, 6)
const pct = (value: bigint | null) => value === null ? 'Unavailable' : fixed(value, 6) + '%'
const closeText = (close: SessionReturnClose | null) => close ? fixed(close.ticks, 6) : 'Unavailable'

function exportReport(series: string, interval: number, cutoff: number, report: SessionWeekdayReturns) {
  const common = [quoteText(series), interval, utc(cutoff)]
  const header = ['series', 'interval_seconds', 'known_through_utc', 'row', 'weekday', 'observed', 'unavailable',
    'pending', 'positive', 'negative', 'unchanged', 'minimum_percent', 'q1_percent', 'median_percent',
    'q3_percent', 'maximum_percent', 'trading_date', 'session_closed_at_utc', 'early_close',
    'prior_close_at_utc', 'prior_close', 'current_close_at_utc', 'current_close', 'return_percent']
  const close = (point: SessionReturnClose | null) => point ? [utc(point.at), fixed(point.ticks, 6)] : ['', '']
  const blank = (count: number) => Array<string>(count).fill('')
  const summaries = report.weekdays.map(day => {
    const box = day.distribution
    const distribution = box ? [box.minimum, box.lowerQuartile, box.median, box.upperQuartile, box.maximum].map(exact) :
      blank(5)
    return [...common, 'weekday', weekdays[day.weekday - 1], day.observed, day.unavailable, day.pending,
      day.positive, day.negative, day.unchanged, ...distribution, ...blank(8)]
  })
  const sessions = report.sessions.map(day => [...common, 'session', weekdays[day.weekday - 1], ...blank(11),
    tradingDate(day.tradingDate), utc(day.closedAt), Number(day.earlyClose), ...close(day.prior), ...close(day.current),
    exact(day.percent)])
  const csv = [header, ...summaries, ...sessions].map(row => row.join(',')).join('\r\n') + '\r\n'
  downloadFile('session-weekday-returns.csv', new Blob([csv], { type: 'text/csv;charset=utf-8' }))
}

export function SessionWeekdayReturnsReplay({ core, series, calendar, interval, bars, cutoff, sourceRights }: {
  core: MarketCore
  series: string
  calendar: string
  interval: number
  bars: readonly Bar[]
  cutoff: number | undefined
  sourceRights?: SourceRights
}) {
  const [open, setOpen] = useState(false)
  const restriction = sourcePermissionRestriction(sourceRights, 'automatedUse')
  const exportRestriction = sourcePermissionRestriction(sourceRights, 'redistribution')
  const result = useMemo(() => {
    if (!open || restriction || cutoff === undefined) return null
    try {
      return { report: core.sessionWeekdayReturns(calendar, interval, bars, cutoff) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate session weekday returns.' }
    }
  }, [open, restriction, cutoff, core, calendar, interval, bars])
  const report = result?.report
  const error = result?.error || (restriction === 'expired' ? 'The source grant has expired.' :
    restriction === 'permission' ? 'Session weekday returns require granted automated-use permission.' : '')

  return <details className="side-card replay-panel" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>Session returns by weekday</summary>
    {open && error && <p role="alert">{error}</p>}
    {open && cutoff === undefined && !error && <p role="status">Choose a replay cutoff to see completed sessions.</p>}
    {report && cutoff !== undefined && <>
      <p role="status">{report.sessions.length} completed {report.sessions.length === 1 ? 'session' : 'sessions'} through {utc(cutoff)}.</p>
      <div className="replay-table-scroll">
        <table className="universe-table" aria-label="Weekday return summary">
          <thead><tr>
            <th scope="col">Trading weekday</th><th scope="col">Observed</th><th scope="col">Unavailable</th>
            <th scope="col">Pending</th><th scope="col">Positive</th><th scope="col">Negative</th>
            <th scope="col">Unchanged</th><th scope="col">Lower quartile</th><th scope="col">Median</th>
            <th scope="col">Upper quartile</th>
          </tr></thead>
          <tbody>{report.weekdays.map(day => <tr key={day.weekday}>
            <th scope="row">{weekdays[day.weekday - 1]}</th><td>{day.observed}</td><td>{day.unavailable}</td>
            <td>{day.pending}</td><td>{day.positive}</td><td>{day.negative}</td><td>{day.unchanged}</td>
            <td>{pct(day.distribution?.lowerQuartile ?? null)}</td><td>{pct(day.distribution?.median ?? null)}</td>
            <td>{pct(day.distribution?.upperQuartile ?? null)}</td>
          </tr>)}</tbody>
        </table>
      </div>
      {report.sessions.length > 25 && <p>Showing the latest 25 completed sessions.</p>}
      {report.sessions.length > 0 && <div className="replay-table-scroll">
        <table className="universe-table" aria-label="Session close evidence">
          <thead><tr>
            <th scope="col">Trading date</th><th scope="col">Session close (UTC)</th>
            <th scope="col">Prior close</th><th scope="col">Current close</th><th scope="col">Return</th>
          </tr></thead>
          <tbody>{report.sessions.slice(-25).reverse().map(day => <tr key={day.closedAt}>
            <th scope="row">{tradingDate(day.tradingDate)}</th>
            <td><time dateTime={utc(day.closedAt)}>{utc(day.closedAt)}</time>{day.earlyClose && ' · Early close'}</td>
            <td>{closeText(day.prior)}</td><td>{closeText(day.current)}</td><td>{pct(day.percent)}</td>
          </tr>)}</tbody>
        </table>
      </div>}
      <button type="button" className="outline" disabled={Boolean(exportRestriction)} onClick={() => {
        if (!sourcePermissionRestriction(sourceRights, 'automatedUse') &&
          !sourcePermissionRestriction(sourceRights, 'redistribution')) exportReport(series, interval, cutoff, report)
      }}>Download session weekday returns CSV</button>
      {exportRestriction && <p role="status">CSV export requires a current redistribution grant.</p>}
    </>}
  </details>
}
