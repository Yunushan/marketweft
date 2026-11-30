import { useMemo, useState } from 'react'
import { sourcePermissionRestriction } from './catalog-schema'
import type { SourceRights } from './catalog-schema'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { Bar, MarketCore, SessionTotalReturn } from './market-core'
import { utc } from './workspace'

const statusNames: Record<SessionTotalReturn['status'], string> = {
  baseline: 'Baseline',
  complete: 'Observed',
  'missing-close': 'Missing final bar',
  'missing-prior': 'Missing prior final bar',
  'nonpositive-close': 'Nonpositive close',
  'nonpositive-prior': 'Nonpositive prior close',
  'currency-mismatch': 'Dividend currency differs',
}

const tradingDate = (date: number) => utc(date).slice(0, 10)
const time = (second: number | null | undefined) => second == null ? '' : utc(second)
const numeric = (value: bigint | null | undefined) => value == null ? '' : fixed(value, 6)
const available = (value: bigint | null | undefined, suffix = '') =>
  value == null ? 'Unavailable' : fixed(value, 6) + suffix

function exportRows(series: string, currency: string, interval: number, cutoff: number, rows: SessionTotalReturn[]) {
  const header = ['series', 'currency', 'interval_seconds', 'known_through_utc', 'trading_date',
    'session_closed_at_utc', 'prior_close_at_utc', 'prior_close', 'current_close_at_utc', 'current_close',
    'split_numerator', 'split_denominator', 'split_count', 'split_report_at_utc',
    'dividend_count', 'dividend_report_at_utc', 'gross_cash_per_prior_share',
    'total_return_percent', 'index_level', 'status']
  const lines = rows.map(row => [quoteText(series), currency, interval, utc(cutoff), tradingDate(row.tradingDate),
    utc(row.closedAt), time(row.prior?.at), numeric(row.prior?.ticks), time(row.current?.at), numeric(row.current?.ticks),
    row.splitNumerator, row.splitDenominator, row.splitCount, time(row.splitReportAt),
    row.dividendCount, time(row.dividendReportAt), numeric(row.cashTicks),
    numeric(row.percent), numeric(row.indexTicks), row.status])
  const csv = [header, ...lines].map(line => line.join(',')).join('\r\n') + '\r\n'
  downloadFile('session-total-returns.csv', new Blob([csv], { type: 'text/csv;charset=utf-8' }))
}

export function SessionTotalReturnsReplay({
  core, series, calendar, interval, bars, cutoff, splitsCsv, dividendsCsv, initialCurrency, sourceRights,
}: {
  core: MarketCore
  series: string
  calendar: string
  interval: number
  bars: readonly Bar[]
  cutoff: number | undefined
  splitsCsv?: string
  dividendsCsv?: string
  initialCurrency?: string
  sourceRights?: SourceRights
}) {
  const [open, setOpen] = useState(false)
  const [draft, setDraft] = useState(initialCurrency ?? '')
  const [currency, setCurrency] = useState(initialCurrency ?? '')
  const restriction = sourcePermissionRestriction(sourceRights, 'automatedUse')
  const exportRestriction = sourcePermissionRestriction(sourceRights, 'redistribution')
  const result = useMemo(() => {
    if (!open || !currency || restriction || cutoff === undefined) return null
    try {
      return { rows: core.sessionTotalReturns(calendar, interval, bars, cutoff, {
        instrument: series, currency, splitsCsv, dividendsCsv,
      }) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate session total returns.' }
    }
  }, [open, currency, restriction, cutoff, core, series, calendar, interval, bars, splitsCsv, dividendsCsv])
  const rows = result?.rows
  const error = result?.error || (restriction === 'expired' ? 'The source grant has expired.' :
    restriction === 'permission' ? 'Session total returns require granted automated-use permission.' : '')
  const last = rows?.at(-1)

  return <details className="side-card replay-panel" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>Session total returns</summary>
    {open && <>
      <p>The gross index starts at 100 and links observed session returns. A missing return breaks the link.</p>
      {error && <p role="alert">{error}</p>}
      {!restriction && <form className="replay-controls" onSubmit={event => {
        event.preventDefault()
        if (/^[A-Z]{3}$/.test(draft)) setCurrency(draft)
      }}>
        <label>Quote currency <input value={draft} required pattern="[A-Z]{3}" maxLength={3}
          onChange={event => setDraft(event.currentTarget.value.toUpperCase())} /></label>
        <button type="submit" className="outline">Apply quote currency</button>
      </form>}
      {!error && (!currency || cutoff === undefined) && <p role="status">
        {currency ? 'Choose a replay cutoff to see completed sessions.' : 'Enter the currency of the raw OHLCV prices.'}
      </p>}
      {rows && cutoff !== undefined && <>
        <p role="status">{rows.length} completed {rows.length === 1 ? 'session' : 'sessions'} through {utc(cutoff)}.
          {last && <> Linked index level <strong>{available(last.indexTicks)}</strong>.</>}
        </p>
        {rows.length > 25 && <p>Showing the latest 25 completed sessions.</p>}
        {rows.length > 0 && <div className="replay-table-scroll">
          <table className="universe-table" aria-label="Total return across completed sessions">
            <thead><tr>
              <th scope="col">Trading date</th><th scope="col">Prior raw close</th><th scope="col">Raw close</th>
              <th scope="col">Split factor</th><th scope="col">Gross cash per prior share ({currency})</th>
              <th scope="col">Latest dividend report (UTC)</th><th scope="col">Total return</th>
              <th scope="col">Linked index</th><th scope="col">Evidence</th>
            </tr></thead>
            <tbody>{rows.slice(-25).reverse().map(row => <tr key={row.closedAt}>
              <th scope="row">{tradingDate(row.tradingDate)}</th>
              <td>{available(row.prior?.ticks)}</td><td>{available(row.current?.ticks)}</td>
              <td>{row.splitNumerator.toString()}/{row.splitDenominator.toString()}</td>
              <td>{available(row.cashTicks)}</td>
              <td>{row.dividendReportAt === null ? '—' : <time dateTime={utc(row.dividendReportAt)}>{utc(row.dividendReportAt)}</time>}</td>
              <td>{available(row.percent, '%')}</td><td>{available(row.indexTicks)}</td>
              <td>{statusNames[row.status]}</td>
            </tr>)}</tbody>
          </table>
        </div>}
        <button type="button" className="outline" disabled={Boolean(exportRestriction)} onClick={() => {
          if (!sourcePermissionRestriction(sourceRights, 'automatedUse') &&
            !sourcePermissionRestriction(sourceRights, 'redistribution')) exportRows(series, currency, interval, cutoff, rows)
        }}>Download session total returns CSV</button>
        {exportRestriction && <p role="status">CSV export requires a current redistribution grant.</p>}
      </>}
    </>}
  </details>
}
