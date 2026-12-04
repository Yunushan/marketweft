import { useMemo, useState } from 'react'
import type { MarketCore, ScreenPrice, UniverseNetTotalReturnRow, UniverseTotalReturnQuery, UniverseTotalReturnRow } from './market-core'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import { utc } from './workspace'
import { SectorTotalReturnHeatmap } from './SectorTotalReturnHeatmap'
import { UniverseReturnHistory } from './UniverseReturnHistory'
import { UniverseTotalReturnComparison } from './UniverseTotalReturnComparison'
import type { SectorReturnProvenance } from './SectorTotalReturnComparison'
import { universeReturnStatuses } from './universe-return-evidence'
import demoCalendar from '../../../crates/core/tests/fixtures/synthetic-universe-total-return-calendar.csv?raw'
import demoPrices from '../../../crates/core/tests/fixtures/synthetic-universe-total-return-prices.csv?raw'
import demoWithdrawalPrices from '../../../crates/core/tests/fixtures/synthetic-universe-close-withdrawals.csv?raw'
import demoSplits from '../../../crates/core/tests/fixtures/synthetic-universe-total-return-splits.csv?raw'
import demoDividends from '../../../crates/core/tests/fixtures/synthetic-universe-total-return-dividends.csv?raw'
import demoWithholding from '../../../crates/core/tests/fixtures/synthetic-universe-net-total-return-dividends.csv?raw'

type ReturnRow = UniverseTotalReturnRow | UniverseNetTotalReturnRow
type Source = { csv: string; source: string }
type Settings = {
  membership: string
  prices: Source
  calendar: Source
  splits?: Source
  dividends?: Source
  capitalReturns?: Source
  currency: string
  baselineAt: string
  redistribute: boolean
}

const optionalTime = (value: number | null | undefined) => value == null ? '' : utc(value)
const closeEvidence = (close: ScreenPrice | null) => close ? [fixed(close.ticks, 6), utc(close.observedAt)] : ['', '']

async function readSource(value: FormDataEntryValue | null, label: string, limit: number) {
  if (!(value instanceof File) || !value.name) return undefined
  if (!value.size || value.size > limit * 1024 * 1024) throw new Error(label + ' must be a nonempty CSV of at most ' + limit + ' MiB.')
  const csv = new TextDecoder('utf-8', { fatal: true }).decode(await value.arrayBuffer())
  return { csv, source: value.name }
}

function exportRanks(rows: ReturnRow[], settings: Settings, membershipSource: string, effective: string, known: string, net = false) {
  const includeWithdrawal = rows.some(row => row.missingCloseWithdrawnAt !== undefined)
  const capitalSource = net ? undefined : settings.capitalReturns?.source
  const header = ['listing_id', 'instrument', 'membership_change_id', 'membership_effective_at', 'membership_observed_at',
    'baseline_at', 'effective_at', 'known_at', 'currency', 'rank', 'status', 'missing_close_at',
    ...(net ? ['missing_withholding_at', 'net_total_return_percent'] : ['gross_total_return_percent']),
    'linked_index', 'baseline_close', 'baseline_report_at', 'target_close', 'target_report_at', 'split_count',
    'dividend_count', 'latest_split_report_at', 'latest_dividend_report_at', 'membership_source', 'price_source',
    'calendar_source', 'split_source', 'dividend_source',
    ...(includeWithdrawal ? ['missing_close_withdrawn_at'] : []),
    ...(capitalSource ? ['capital_return_count', 'latest_capital_return_report_at', 'capital_return_source'] : [])]
  const sources = [membershipSource, settings.prices.source, settings.calendar.source,
    settings.splits?.source ?? '', settings.dividends?.source ?? ''].map(quoteText)
  const lines = rows.map(row => [
    quoteText(row.listingId), quoteText(row.instrument), quoteText(row.changeId),
    utc(row.membershipEffectiveAt), utc(row.membershipObservedAt),
    settings.baselineAt, effective, known, settings.currency, row.rank ?? '', row.status, optionalTime(row.missingCloseAt),
    ...(net ? [optionalTime('missingWithholdingAt' in row ? row.missingWithholdingAt : null)] : []),
    row.window ? fixed(row.window.percentTicks, 6) : '', row.window ? fixed(row.window.indexTicks, 12) : '',
    ...closeEvidence(row.baseline), ...closeEvidence(row.current), row.window?.splitCount ?? '', row.window?.dividendCount ?? '',
    optionalTime(row.window?.splitReportAt), optionalTime(row.window?.dividendReportAt), ...sources,
    ...(includeWithdrawal ? [optionalTime(row.missingCloseWithdrawnAt)] : []),
    ...(capitalSource ? [row.window?.capitalReturnCount ?? '', optionalTime(row.window?.capitalReturnReportAt), quoteText(capitalSource)] : []),
  ].join(','))
  downloadFile(net ? 'universe-net-total-return-rankings.csv' : 'universe-total-return-rankings.csv', new Blob([[header.join(','), ...lines].join('\r\n') + '\r\n'],
    { type: 'text/csv;charset=utf-8' }))
}

function RankingTable({ rows, net = false, includesCapitalReturns = false }: {
  rows: ReturnRow[]; net?: boolean; includesCapitalReturns?: boolean
}) {
  if (!rows.length) return <p>No members at these cutoffs.</p>
  return <div className="replay-table-scroll">
    <table className="universe-table" aria-label={net ? 'Universe net total-return rankings' : 'Universe total-return rankings'}>
      <thead><tr><th scope="col">Rank</th><th scope="col">Listing</th><th scope="col">Instrument</th>
        <th scope="col">{net ? 'Net total return' : 'Gross total return'}</th><th scope="col">Evidence</th></tr></thead>
      <tbody>{rows.map(row => {
        const gap = row.missingCloseAt ?? ('missingWithholdingAt' in row ? row.missingWithholdingAt : null)
        const status = includesCapitalReturns && row.status === 'currency-mismatch'
          ? 'Distribution currency differs' : universeReturnStatuses[row.status]
        return <tr key={row.listingId}>
          <td>{row.rank ?? 'Unranked'}</td><th scope="row">{row.listingId}</th><td>{row.instrument}</td>
          <td>{row.window ? fixed(row.window.percentTicks, 6) + '%' : 'Unavailable'}</td>
          <td>{status}{gap !== null && <> · <time dateTime={utc(gap)}>{utc(gap)}</time></>}
            {row.missingCloseWithdrawnAt !== undefined && <> · Withdrawn <time dateTime={utc(row.missingCloseWithdrawnAt)}>{utc(row.missingCloseWithdrawnAt)}</time></>}
            {row.window?.capitalReturnReportAt != null && <> · Capital return <time dateTime={utc(row.window.capitalReturnReportAt)}>{utc(row.window.capitalReturnReportAt)}</time></>}
          </td>
        </tr>
      })}</tbody>
    </table>
  </div>
}

export function UniverseTotalReturnScreen({ core, membership, membershipSource, prices, demo, initialBaseline, effective, known }: {
  core: MarketCore
  membership: string
  membershipSource: string
  prices: Source | null
  demo: boolean
  initialBaseline: string
  effective: string
  known: string
}) {
  const [open, setOpen] = useState(false)
  const [netOpen, setNetOpen] = useState(false)
  const [applied, setApplied] = useState<Settings>()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const settings = applied?.membership === membership ? applied : undefined
  const query = useMemo<UniverseTotalReturnQuery | undefined>(() => settings && ({
    calendarCsv: settings.calendar.csv, currency: settings.currency,
    baselineAt: settings.baselineAt, effectiveAt: effective, knownAt: known,
    splitsCsv: settings.splits?.csv, dividendsCsv: settings.dividends?.csv,
  }), [effective, known, settings])
  const provenance = useMemo<SectorReturnProvenance | undefined>(() => settings && ({
    membership: membershipSource, prices: settings.prices.source, calendar: settings.calendar.source,
    splits: settings.splits?.source ?? '', dividends: settings.dividends?.source ?? '', redistribute: settings.redistribute,
  }), [membershipSource, settings])
  const historySources = useMemo(() => settings && ({
    calendarCsv: settings.calendar.csv, currency: settings.currency,
    splitsCsv: settings.splits?.csv, dividendsCsv: settings.dividends?.csv,
    capitalReturnsCsv: settings.capitalReturns?.csv,
  }), [settings])
  const comparisonSources = useMemo(() => settings && provenance && ({
    membership, prices: settings.prices.csv, provenance,
    query: { calendarCsv: settings.calendar.csv, currency: settings.currency, baselineAt: settings.baselineAt,
      splitsCsv: settings.splits?.csv, dividendsCsv: settings.dividends?.csv },
  }), [membership, settings, provenance])
  const report = useMemo(() => {
    if (!open || !settings || !query) return null
    try {
      return { rows: core.universeTotalReturnScreen(membership, settings.prices.csv,
        { ...query, capitalReturnsCsv: settings.capitalReturns?.csv }) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not rank the total returns.' }
    }
  }, [core, membership, open, query, settings])

  const netReport = useMemo(() => {
    if (!open || !netOpen || !settings || !query) return null
    try {
      return { rows: core.universeNetTotalReturnScreen(membership, settings.prices.csv, query) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not rank the net total returns.' }
    }
  }, [core, membership, netOpen, open, query, settings])

  function loadDemo(dividends: Source) {
    setError('')
    setApplied({
      membership, currency: 'USD', baselineAt: initialBaseline, redistribute: true,
      prices: { csv: demoPrices, source: 'Synthetic raw closes' },
      calendar: { csv: demoCalendar, source: 'Synthetic calendar' },
      splits: { csv: demoSplits, source: 'Synthetic split reports' },
      dividends,
    })
  }

  function loadWithdrawalDemo() {
    setError('')
    setApplied({
      membership, currency: 'USD', baselineAt: initialBaseline, redistribute: true,
      prices: { csv: demoWithdrawalPrices, source: 'Synthetic close withdrawal reports' },
      calendar: { csv: demoCalendar, source: 'Synthetic calendar' },
    })
  }

  return <details className="replay-panel" onToggle={event => {
    const expanded = event.currentTarget.open
    setOpen(expanded)
    if (!expanded) setNetOpen(false)
  }}>
    <summary>Gross total-return ranking</summary>
    {open && <>
      <p>Rank members at the replay cutoff using every scheduled close from the baseline. Splits change the share count. Gross dividends and reported capital returns are reinvested at the applicable close.</p>
      {demo && <div className="replay-controls">
        <button className="outline" type="button" disabled={busy} onClick={() =>
          loadDemo({ csv: demoDividends, source: 'Synthetic dividend reports' })}>Load total-return ranking demo</button>
        <button className="outline" type="button" disabled={busy} onClick={loadWithdrawalDemo}>Load linked close withdrawal demo</button>
      </div>}
      <form className="universe-query" onSubmit={async event => {
        event.preventDefault()
        const form = new FormData(event.currentTarget)
        setBusy(true)
        setError('')
        try {
          const [calendar, explicitPrices, splits, dividends, capitalReturns] = await Promise.all([
            readSource(form.get('calendar'), 'Total-return calendar', 1),
            readSource(form.get('prices'), 'Total-return raw closes', 2),
            readSource(form.get('splits'), 'Universe split reports', 1),
            readSource(form.get('dividends'), 'Universe dividend reports', 1),
            readSource(form.get('capitalReturns'), 'Gross ranking capital returns', 1),
          ])
          const raw = explicitPrices ?? prices
          if (!calendar || !raw) throw new Error('Supply a session calendar and raw close data.')
          if (!form.has('authorized')) throw new Error('Confirm permission to display and analyze the selected sources.')
          const currency = String(form.get('currency')).trim()
          const baselineAt = String(form.get('baseline')).trim()
          core.universeTotalReturnScreen(membership, raw.csv, {
            calendarCsv: calendar.csv, currency, baselineAt, effectiveAt: effective, knownAt: known,
            splitsCsv: splits?.csv, dividendsCsv: dividends?.csv, capitalReturnsCsv: capitalReturns?.csv,
          })
          setApplied({ membership, prices: raw, calendar, splits, dividends, capitalReturns, currency, baselineAt, redistribute: form.has('redistribute') })
        } catch (cause) {
          setError(cause instanceof Error ? cause.message : 'Could not use these total-return sources.')
        } finally {
          setBusy(false)
        }
      }}>
        <label>Total-return baseline (UTC) <input name="baseline" required defaultValue={initialBaseline} disabled={busy} /></label>
        <label>Total-return quote currency <input name="currency" required pattern="[A-Z]{3}" maxLength={3} defaultValue="USD" disabled={busy} /></label>
        <label>Total-return calendar CSV <input name="calendar" type="file" accept=".csv,text/csv" required disabled={busy} /></label>
        <label>Total-return raw closes CSV <input name="prices" type="file" accept=".csv,text/csv" required={!prices} disabled={busy} /></label>
        {prices && <p>With no closes file selected, use the loaded universe prices after confirming their raw basis.</p>}
        <label>Universe split reports CSV <input name="splits" type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label>Universe dividend reports CSV <input name="dividends" type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label>Gross ranking capital returns CSV <input name="capitalReturns" type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label><input type="checkbox" name="authorized" required disabled={busy} /> The closes are raw in the selected currency, and I may display and analyze these sources.</label>
        <label><input type="checkbox" name="redistribute" disabled={busy} /> I may redistribute the evidence from every selected source.</label>
        <button className="outline" disabled={busy}>Apply total-return sources</button>
      </form>
      {(error || report?.error) && <p className="warning" role="alert">{error || report?.error}</p>}
      {settings && report?.rows && <>
        <p role="status">Baseline {settings.baselineAt} · Effective {effective} · Known {known}.</p>
        <RankingTable rows={report.rows} includesCapitalReturns={!!settings.capitalReturns} />
        <button className="outline" type="button" disabled={!settings.redistribute} onClick={() => {
          if (settings.redistribute && report.rows) exportRanks(report.rows, settings, membershipSource, effective, known)
        }}>Download total-return rankings CSV</button>
      </>}
      <details className="research-details" onToggle={event => setNetOpen(event.currentTarget.open)}>
        <summary>Net total-return ranking</summary>
        {netOpen && <section aria-label="Net total-return ranking">
          <p>Rank the same members using gross cash minus reported withholding. Listings stay unranked when a dividend in the return window has no reported withholding.</p>
          {demo && <button className="outline" type="button" disabled={busy} onClick={() =>
            loadDemo({ csv: demoWithholding, source: 'Synthetic dividend and withholding reports' })}>Load net total-return demo</button>}
          {!settings && <p>Apply the ranking sources above to run the net ranking.</p>}
          {netReport?.error && <p className="warning" role="alert">{netReport.error}</p>}
          {settings && netReport?.rows && <>
            <RankingTable rows={netReport.rows} net />
            <button className="outline" type="button" disabled={!settings.redistribute} onClick={() => {
              if (settings.redistribute && netReport.rows) exportRanks(netReport.rows, settings, membershipSource, effective, known, true)
            }}>Download net total-return rankings CSV</button>
          </>}
        </section>}
      </details>
      {settings && provenance && historySources && <UniverseReturnHistory core={core} membership={membership}
        prices={settings.prices.csv} provenance={provenance} throughAt={effective} knownAt={known}
        sources={historySources} capitalReturnSource={settings.capitalReturns?.source} />}
      {comparisonSources && <UniverseTotalReturnComparison core={core} sources={comparisonSources}
        current={{ effective, known }} />}
    </>}
    {settings && query && provenance && <SectorTotalReturnHeatmap core={core} membership={membership}
      prices={settings.prices.csv} query={query} demo={demo} active={open} provenance={provenance} />}
  </details>
}
