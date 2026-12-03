import { useMemo, useState } from 'react'
import { sourcePermissionRestriction } from './catalog-schema'
import type { History, SourceRights } from './catalog-schema'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type {
  Bar, MarketCore, ObservedSessionNetTotalReturn, ObservedSessionTotalReturnLeg, SessionCloseObservation,
  NetSessionTotalReturn, SessionTotalReturnLeg,
} from './market-core'
import { utc } from './workspace'
import seriesObservations from '../../../crates/core/tests/fixtures/synthetic-total-return-provider-series.csv?raw'
import benchmarkObservations from '../../../crates/core/tests/fixtures/synthetic-total-return-provider-benchmark.csv?raw'

const statusNames: Record<NetSessionTotalReturn['status'], string> = {
  baseline: 'Baseline',
  complete: 'Observed',
  'missing-close': 'Missing final bar',
  'missing-prior': 'Missing prior final bar',
  'nonpositive-close': 'Nonpositive close',
  'nonpositive-prior': 'Nonpositive prior close',
  'currency-mismatch': 'Dividend currency differs',
  'missing-withholding': 'Missing reported withholding',
}

const tradingDate = (date: number) => utc(date).slice(0, 10)
const time = (second: number | null | undefined) => second == null ? '' : utc(second)
const numeric = (value: bigint | null | undefined) => value == null ? '' : fixed(value, 6)
const available = (value: bigint | null | undefined, suffix = '') =>
  value == null ? 'Unavailable' : fixed(value, 6) + suffix

const returnColumns = ['prior_close_at_utc', 'prior_close', 'current_close_at_utc', 'current_close',
  'split_numerator', 'split_denominator', 'split_count', 'split_report_at_utc',
  'dividend_count', 'dividend_report_at_utc', 'gross_cash_per_prior_share', 'total_return_percent', 'index_level', 'status']
const netReturnColumns = returnColumns.map(column => column === 'gross_cash_per_prior_share'
  ? 'net_cash_per_prior_share' : column)

function returnEvidence(row: NetSessionTotalReturn) {
  return [time(row.prior?.at), numeric(row.prior?.ticks), time(row.current?.at), numeric(row.current?.ticks),
    row.splitNumerator, row.splitDenominator, row.splitCount, time(row.splitReportAt),
    row.dividendCount, time(row.dividendReportAt), numeric(row.cashTicks),
    numeric(row.percent), numeric(row.indexTicks), row.status]
}

function downloadReport(filename: string, header: string[], lines: (string | number | bigint)[][]) {
  const csv = [header, ...lines].map(line => line.join(',')).join('\r\n') + '\r\n'
  downloadFile(filename, new Blob([csv], { type: 'text/csv;charset=utf-8' }))
}

export function SessionTotalReturnsReplay({
  core, series, calendar, interval, bars, allBars, cutoff, splitsCsv, dividendsCsv, initialCurrency, sourceRights,
  histories, demoBenchmark, initialNet = false,
}: {
  core: MarketCore
  series: string
  calendar: string
  interval: number
  bars: readonly Bar[]
  allBars: readonly Bar[]
  cutoff: number | undefined
  splitsCsv?: string
  dividendsCsv?: string
  initialCurrency?: string
  initialNet?: boolean
  sourceRights?: SourceRights
  histories: readonly History[]
  demoBenchmark?: SessionTotalReturnLeg
}) {
  const [open, setOpen] = useState(false)
  const [draft, setDraft] = useState(initialCurrency ?? '')
  const [currency, setCurrency] = useState(initialCurrency ?? '')
  const [net, setNet] = useState(initialNet)
  const basis = net ? 'Net' : 'Gross'
  const restriction = sourcePermissionRestriction(sourceRights, 'automatedUse')
  const exportRestriction = sourcePermissionRestriction(sourceRights, 'redistribution')
  const result = useMemo(() => {
    if (!open || !currency || restriction || cutoff === undefined) return null
    try {
      const calculate = net ? core.sessionNetTotalReturns : core.sessionTotalReturns
      return { rows: calculate(calendar, interval, bars, cutoff, {
        instrument: series, currency, splitsCsv, dividendsCsv,
      }) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate session total returns.' }
    }
  }, [open, currency, restriction, cutoff, core, series, calendar, interval, bars, splitsCsv, dividendsCsv, net])
  const rows = result?.rows
  const error = result?.error || (restriction === 'expired' ? 'The source grant has expired.' :
    restriction === 'permission' ? 'Session total returns require granted automated-use permission.' : '')
  const last = rows?.at(-1)

  return <details className="side-card replay-panel" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>Session total returns</summary>
    {open && <>
      <p>The index starts at 100 and links observed session returns. A missing return breaks the link.</p>
      <label>Session return basis <select value={net ? 'net' : 'gross'} onChange={event => setNet(event.currentTarget.value === 'net')}>
        <option value="gross">Gross total return</option>
        <option value="net">Net total return after reported withholding</option>
      </select></label>
      {error && <p role="alert">{error}</p>}
      <form className="replay-controls" onSubmit={event => {
        event.preventDefault()
        if (/^[A-Z]{3}$/.test(draft)) setCurrency(draft)
      }}>
        <label>Quote currency <input value={draft} required pattern="[A-Z]{3}" maxLength={3}
          onChange={event => setDraft(event.currentTarget.value.toUpperCase())} /></label>
        <button type="submit" className="outline">Apply quote currency</button>
      </form>
      {!error && (!currency || cutoff === undefined) && <p role="status">
        {currency ? 'Choose a replay cutoff to see completed sessions.' : 'Enter the currency of the raw OHLCV prices.'}
      </p>}
      {rows && cutoff !== undefined && <>
        <p role="status">{rows.length} completed {rows.length === 1 ? 'session' : 'sessions'} through {utc(cutoff)}.
          {last && <> Linked index level <strong>{available(last.indexTicks)}</strong>.</>}
        </p>
        {rows.length > 25 && <p>Showing the latest 25 completed sessions.</p>}
        {rows.length > 0 && <div className="replay-table-scroll">
          <table className="universe-table" aria-label={net ? "Net total return across completed sessions" : "Total return across completed sessions"}>
            <thead><tr>
              <th scope="col">Trading date</th><th scope="col">Prior raw close</th><th scope="col">Raw close</th>
              <th scope="col">Split factor</th><th scope="col">{basis} cash per prior share ({currency})</th>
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
            !sourcePermissionRestriction(sourceRights, 'redistribution')) {
            const columns = net ? netReturnColumns : returnColumns
            downloadReport(net ? 'session-net-total-returns.csv' : 'session-total-returns.csv',
              ['series', 'currency', 'interval_seconds', 'known_through_utc', 'trading_date', 'session_closed_at_utc', ...columns],
              rows.map(row => [quoteText(series), currency, interval, utc(cutoff), tradingDate(row.tradingDate),
                utc(row.closedAt), ...returnEvidence(row)]))
          }
        }}>{net ? 'Download net session total returns CSV' : 'Download session total returns CSV'}</button>
        {exportRestriction && <p role="status">CSV export requires a current redistribution grant.</p>}
      </>}
      {!restriction && currency && <SessionTotalReturnBenchmarkReplay net={net}
        core={core} calendar={calendar} interval={interval} cutoff={cutoff} currency={currency}
        primary={{ instrument: series, bars, splitsCsv, dividendsCsv }} primaryRights={sourceRights}
        histories={histories} demoBenchmark={demoBenchmark} />}
      {currency && <ObservedTotalReturnReplay net={net}
        key={currency}
        core={core} calendar={calendar} interval={interval} cutoff={cutoff} currency={currency}
        primary={{ instrument: series, bars: allBars, splitsCsv, dividendsCsv }}
        primaryRights={sourceRights} demoBenchmark={demoBenchmark} />}
    </>}
  </details>
}

type ObservedReplayLeg = {
  leg: ObservedSessionTotalReturnLeg
  provider?: string
  canRedistribute: boolean
}

async function providerPriceFile(core: MarketCore, input: FormDataEntryValue | null) {
  if (!(input instanceof File) || !input.name) return undefined
  if (!input.size || input.size > 8 * 1024 * 1024) throw Error('Choose a price observation CSV of at most 8 MiB.')
  const csv = new TextDecoder('utf-8', { fatal: true }).decode(await input.arrayBuffer())
  const { instrument, provider } = core.providerHistoryIdentity(csv)
  return { instrument, provider, prices: { kind: 'provider' as const, csv } }
}

const observationColumns = ['prior_price_bar_at_utc', 'prior_price_report_at_utc', 'prior_price_action',
  'current_price_bar_at_utc', 'current_price_report_at_utc', 'current_price_action']

function observedEvidence(row: ObservedSessionNetTotalReturn) {
  return [...returnEvidence(row), ...[row.priorPriceObservation, row.currentPriceObservation].flatMap(report =>
    [time(report?.barAt), time(report?.observedAt), report?.action ?? ''])]
}

function PriceReport({ report, provider }: { report: SessionCloseObservation | null; provider?: string }) {
  if (!report) return provider ? 'No report' : 'Raw history'
  return <>{report.action === 'withdraw' ? 'Withdrawn' : 'Reported'}{' '}
    <time dateTime={utc(report.observedAt)}>{utc(report.observedAt)}</time></>
}

function ObservedTotalReturnReplay({
  core, calendar, interval, cutoff, currency, primary, primaryRights, demoBenchmark, net,
}: {
  core: MarketCore
  calendar: string
  interval: number
  cutoff: number | undefined
  currency: string
  primary: SessionTotalReturnLeg
  primaryRights?: SourceRights
  demoBenchmark?: SessionTotalReturnLeg
  net: boolean
}) {
  const [inputs, setInputs] = useState<{ series: ObservedReplayLeg; benchmark?: ObservedReplayLeg }>()
  const [draft, setDraft] = useState<string>()
  const [knownAt, setKnownAt] = useState<number>()
  const [problem, setProblem] = useState('')
  const [busy, setBusy] = useState(false)
  const rawAllowed = !sourcePermissionRestriction(primaryRights, 'display') &&
    !sourcePermissionRestriction(primaryRights, 'automatedUse')
  const rawExport = !sourcePermissionRestriction(primaryRights, 'redistribution')
  const useRaw = inputs?.series.leg.prices.kind === 'raw'
  const canExport = inputs?.series.canRedistribute && (!useRaw || rawExport) &&
    (!inputs.benchmark || inputs.benchmark.canRedistribute)
  const result = useMemo(() => {
    if (!inputs || knownAt === undefined || (useRaw && !rawAllowed)) return null
    const { series, benchmark } = inputs
    try {
      if (benchmark) {
        const compare = net ? core.compareObservedSessionNetTotalReturns : core.compareObservedSessionTotalReturns
        return { rows: compare(calendar, interval, knownAt, currency, series.leg, benchmark.leg) }
      }
      const replay = net ? core.observedSessionNetTotalReturns : core.observedSessionTotalReturns
      return { rows: replay(calendar, interval, knownAt, currency, series.leg)
        .map(row => ({ series: row, benchmark: null, activePercent: null })) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not replay the price observations.' }
    }
  }, [inputs, knownAt, useRaw, rawAllowed, core, calendar, interval, currency, net])

  function applyCutoff(value: string) {
    const seconds = Date.parse(value) / 1000
    if (/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(value) && Number.isSafeInteger(seconds) &&
      value.slice(0, 4) !== '0000' && utc(seconds) === value) {
      setKnownAt(seconds)
      setDraft(value)
      return true
    }
    setProblem('Enter an exact UTC observation cutoff such as 2025-06-03T14:01:40Z.')
    return false
  }

  return <details className="replay-panel">
    <summary>Price observation history</summary>
    <p>Use provider reports for the exact final bar at each completed session. The observation cutoff also selects the split and dividend revisions.</p>
    <p>Leave the series file empty to use the authorized raw primary history with a benchmark provider file.</p>
    {demoBenchmark && currency === 'USD' && <button type="button" className="outline" disabled={busy} onClick={() => {
      setProblem('')
      setInputs({
        series: { leg: { ...primary, prices: { kind: 'provider', csv: seriesObservations } },
          provider: 'synthetic-series', canRedistribute: true },
        benchmark: { leg: { ...demoBenchmark, prices: { kind: 'provider', csv: benchmarkObservations } },
          provider: 'synthetic-benchmark', canRedistribute: true },
      })
      applyCutoff('2025-06-03T14:01:30Z')
    }}>Load price observation demo</button>}
    <form className="replay-controls" onSubmit={async event => {
      event.preventDefault()
      const form = new FormData(event.currentTarget)
      setProblem('')
      setBusy(true)
      try {
        if (!form.has('authorized')) throw Error('Confirm your permission to display and analyze the price reports.')
        const [series, benchmark, splitsCsv, dividendsCsv] = await Promise.all([
          providerPriceFile(core, form.get('series')), providerPriceFile(core, form.get('benchmark')),
          benchmarkReport(form.get('splits')), benchmarkReport(form.get('dividends')),
        ])
        if (!series && !benchmark) throw Error('Choose at least one provider price observation CSV.')
        if (!series && !rawAllowed) throw Error('The primary raw history requires current display and automated-use grants.')
        if (series && series.instrument !== primary.instrument) throw Error('The series provider history must match the primary instrument.')
        if (benchmark?.instrument === primary.instrument) throw Error('Use a different instrument for the benchmark.')
        if (!benchmark && (splitsCsv || dividendsCsv)) throw Error('Choose benchmark price observations for the benchmark action reports.')
        if (!applyCutoff(draft ?? time(cutoff))) return
        setInputs({
          series: {
            leg: { ...primary, prices: series?.prices ?? { kind: 'raw', bars: primary.bars } },
            provider: series?.provider, canRedistribute: series ? form.has('series-export') : true,
          },
          benchmark: benchmark && {
            leg: { ...benchmark, splitsCsv, dividendsCsv },
            provider: benchmark.provider, canRedistribute: form.has('benchmark-export'),
          },
        })
      } catch (cause) {
        setProblem(cause instanceof Error ? cause.message : 'Could not load the price observations.')
      } finally {
        setBusy(false)
      }
    }}>
      <label>Series price observations CSV <input name="series" type="file" accept=".csv,text/csv" disabled={busy} /></label>
      <label>Benchmark price observations CSV <input name="benchmark" type="file" accept=".csv,text/csv" disabled={busy} /></label>
      <label>Benchmark observation splits CSV <input name="splits" type="file" accept=".csv,text/csv" disabled={busy} /></label>
      <label>Benchmark observation dividends CSV <input name="dividends" type="file" accept=".csv,text/csv" disabled={busy} /></label>
      <label><input type="checkbox" name="authorized" required disabled={busy} /> I have permission to display and analyze these price reports, and they match this calendar, interval and quote currency.</label>
      <label><input type="checkbox" name="series-export" disabled={busy} /> I may redistribute the series price reports.</label>
      <label><input type="checkbox" name="benchmark-export" disabled={busy} /> I may redistribute the benchmark price reports.</label>
      <button type="submit" className="outline" disabled={busy}>Apply price observation files</button>
    </form>
    <form className="replay-controls" onSubmit={event => {
      event.preventDefault()
      setProblem('')
      applyCutoff(draft ?? time(cutoff))
    }}>
      <label>Price observation cutoff (UTC) <input required value={draft ?? time(cutoff)}
        placeholder="2025-06-03T14:01:40Z" onChange={event => setDraft(event.target.value)} /></label>
      <button type="submit" className="outline">Apply observation cutoff</button>
    </form>
    {(problem || result?.error || (useRaw && !rawAllowed)) && <p role="alert">
      {problem || result?.error || 'The primary raw history requires current display and automated-use grants.'}
    </p>}
    {inputs && result?.rows && knownAt !== undefined && <>
      <p role="status">{inputs.series.leg.instrument} ({inputs.series.provider ?? 'raw history'})
        {inputs.benchmark && <> and {inputs.benchmark.leg.instrument} ({inputs.benchmark.provider})</>}
        {' · '}{result.rows.length} completed sessions through {utc(knownAt)}.</p>
      {result.rows.length > 25 && <p>Showing the latest 25 completed sessions.</p>}
      {result.rows.length > 0 && <div className="replay-table-scroll">
        <table className="universe-table" aria-label={net ? 'Net total returns from price observations' : 'Total returns from price observations'}>
          <thead><tr><th scope="col">Trading date</th><th scope="col">Series return</th><th scope="col">Series close report</th>
            {net && <th scope="col">Series evidence</th>}
            {inputs.benchmark && <><th scope="col">Benchmark return</th><th scope="col">Benchmark close report</th>
              {net && <th scope="col">Benchmark evidence</th>}
              <th scope="col">Active return</th></>}
          </tr></thead>
          <tbody>{result.rows.slice(-25).reverse().map(({ series, benchmark, activePercent }) => <tr key={series.closedAt}>
            <th scope="row">{tradingDate(series.tradingDate)}</th><td>{available(series.percent, '%')}</td>
            <td><PriceReport report={series.currentPriceObservation} provider={inputs.series.provider} /></td>
            {net && <td>{statusNames[series.status]}</td>}
            {benchmark && <><td>{available(benchmark.percent, '%')}</td>
              <td><PriceReport report={benchmark.currentPriceObservation} provider={inputs.benchmark?.provider} /></td>
              {net && <td>{statusNames[benchmark.status]}</td>}
              <td>{available(activePercent, ' pp')}</td></>}
          </tr>)}</tbody>
        </table>
      </div>}
      <button type="button" className="outline" disabled={!canExport} onClick={() => {
        if (!canExport) return
        const columns = [...(net ? netReturnColumns : returnColumns), ...observationColumns]
        const benchmark = inputs.benchmark
        downloadReport(net ? 'session-net-total-return-price-observations.csv' : 'session-total-return-price-observations.csv',
          ['series', 'series_provider', 'currency', 'interval_seconds', 'known_through_utc', 'trading_date', 'session_closed_at_utc',
            ...columns.map(column => 'series_' + column),
            ...(benchmark ? ['benchmark', 'benchmark_provider', 'active_return_percentage_points', ...columns.map(column => 'benchmark_' + column)] : [])],
          result.rows.map(row => [quoteText(inputs.series.leg.instrument), inputs.series.provider ?? '', currency, interval,
            utc(knownAt), tradingDate(row.series.tradingDate), utc(row.series.closedAt), ...observedEvidence(row.series),
            ...(benchmark && row.benchmark ? [quoteText(benchmark.leg.instrument), benchmark.provider ?? '',
              numeric(row.activePercent), ...observedEvidence(row.benchmark)] : [])]))
      }}>{net ? 'Download net price observation return CSV' : 'Download price observation return CSV'}</button>
      {!canExport && <p role="status">CSV export requires redistribution permission for every selected price source.</p>}
    </>}
  </details>
}

async function benchmarkReport(input: FormDataEntryValue | null) {
  if (!(input instanceof File) || !input.name) return undefined
  if (!input.size || input.size > 1024 * 1024) throw Error('Choose a nonempty benchmark action CSV of at most 1 MiB.')
  return new TextDecoder('utf-8', { fatal: true }).decode(await input.arrayBuffer())
}

function SessionTotalReturnBenchmarkReplay({
  core, calendar, interval, cutoff, currency, primary, primaryRights, histories, demoBenchmark, net,
}: {
  core: MarketCore
  calendar: string
  interval: number
  cutoff: number | undefined
  currency: string
  primary: SessionTotalReturnLeg
  primaryRights?: SourceRights
  histories: readonly History[]
  demoBenchmark?: SessionTotalReturnLeg
  net: boolean
}) {
  const [open, setOpen] = useState(false)
  const [selection, setSelection] = useState<{ leg: SessionTotalReturnLeg; currency: string; historyCsv?: string }>()
  const [busy, setBusy] = useState(false)
  const [formError, setFormError] = useState('')
  const choices = histories.filter(history => history.id !== primary.instrument)
  const current = selection?.historyCsv === undefined
    ? undefined : choices.find(history => history.id === selection.leg.instrument)
  const benchmarkRights = current?.descriptor.sourceRights
  const benchmarkRestriction = sourcePermissionRestriction(benchmarkRights, 'automatedUse')
  const sourceChanged = selection?.historyCsv !== undefined && current?.csv !== selection.historyCsv
  const restriction = sourceChanged ? 'The benchmark history changed. Apply it again.' :
    benchmarkRestriction ? 'The benchmark needs a current automated-use grant.' :
    selection && selection.currency !== currency ? 'Apply a benchmark in the selected quote currency.' : ''
  const exportRestricted = [primaryRights, benchmarkRights].some(rights => sourcePermissionRestriction(rights, 'redistribution'))
  const result = useMemo(() => {
    if (!open || !selection || restriction || cutoff === undefined) return null
    try {
      const compare = net ? core.compareSessionNetTotalReturns : core.compareSessionTotalReturns
      return { rows: compare(calendar, interval, cutoff, currency, primary, selection.leg) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not compare session total returns.' }
    }
  }, [open, selection, restriction, cutoff, core, calendar, interval, currency, primary, net])

  return <details className="replay-panel" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>Compare with a benchmark</summary>
    {open && <>
      <p>Compare {net ? 'net' : 'gross'} returns on the same session calendar and in {currency}. Active return is the difference in percentage points.</p>
      {demoBenchmark && currency === 'USD' && <button type="button" className="outline" disabled={busy} onClick={() => {
        setFormError('')
        setSelection({ leg: demoBenchmark, currency })
      }}>Load benchmark demo</button>}
      {choices.length > 0 ? <form key={currency} className="replay-controls" onSubmit={async event => {
        event.preventDefault()
        const form = new FormData(event.currentTarget)
        const history = choices.find(item => item.id === form.get('benchmark'))
        if (!history) return
        setBusy(true)
        setFormError('')
        try {
          if (sourcePermissionRestriction(history.descriptor.sourceRights, 'automatedUse'))
            throw Error('The benchmark needs a current automated-use grant.')
          const [splitsCsv, dividendsCsv] = await Promise.all([
            benchmarkReport(form.get('splits')), benchmarkReport(form.get('dividends')),
          ])
          setSelection({
            currency, historyCsv: history.csv,
            leg: { instrument: history.id, bars: core.parseCsv(history.csv), splitsCsv, dividendsCsv },
          })
        } catch (cause) {
          setFormError(cause instanceof Error ? cause.message : 'Could not load benchmark history.')
        } finally {
          setBusy(false)
        }
      }}>
        <label>Benchmark history <select name="benchmark" defaultValue="" required disabled={busy}>
          <option value="" disabled>Choose an imported history</option>
          {choices.map(history => <option key={history.id} value={history.id}>{history.id}</option>)}
        </select></label>
        <label>Benchmark splits CSV <input type="file" name="splits" accept=".csv,text/csv" disabled={busy} /></label>
        <label>Benchmark dividends CSV <input type="file" name="dividends" accept=".csv,text/csv" disabled={busy} /></label>
        <label><input type="checkbox" required disabled={busy} /> The benchmark uses raw prices in {currency} on this calendar and bar interval.</label>
        <button type="submit" className="outline" disabled={busy}>Apply benchmark</button>
      </form> : <p>Import an authorized OHLCV history to use your own benchmark.</p>}
      {(formError || restriction || result?.error) && <p role="alert">{formError || restriction || result?.error}</p>}
      {selection && !restriction && cutoff === undefined && <p role="status">Choose a replay cutoff to see completed sessions.</p>}
      {selection && result?.rows && cutoff !== undefined && <>
        <p role="status">{primary.instrument} and {selection.leg.instrument} through {utc(cutoff)}.</p>
        {result.rows.length > 25 && <p>Showing the latest 25 completed sessions.</p>}
        {result.rows.length > 0 && <div className="replay-table-scroll">
          <table className="universe-table" aria-label={net
            ? 'Net session total returns against benchmark' : 'Session total returns against benchmark'}>
            <thead><tr>
              <th scope="col">Trading date</th><th scope="col">Series return</th><th scope="col">Benchmark return</th>
              <th scope="col">Active return</th><th scope="col">Series index</th><th scope="col">Benchmark index</th>
              <th scope="col">Series evidence</th><th scope="col">Benchmark evidence</th>
            </tr></thead>
            <tbody>{result.rows.slice(-25).reverse().map(row => <tr key={row.series.closedAt}>
              <th scope="row">{tradingDate(row.series.tradingDate)}</th>
              <td>{available(row.series.percent, '%')}</td><td>{available(row.benchmark.percent, '%')}</td>
              <td>{available(row.activePercent, ' pp')}</td>
              <td>{available(row.series.indexTicks)}</td><td>{available(row.benchmark.indexTicks)}</td>
              <td>{statusNames[row.series.status]}</td><td>{statusNames[row.benchmark.status]}</td>
            </tr>)}</tbody>
          </table>
        </div>}
        <button type="button" className="outline" disabled={exportRestricted} onClick={() => {
          if ([primaryRights, benchmarkRights].some(rights => sourcePermissionRestriction(rights, 'automatedUse') ||
            sourcePermissionRestriction(rights, 'redistribution'))) return
          const columns = net ? netReturnColumns : returnColumns
          downloadReport(net ? 'session-net-total-return-comparison.csv' : 'session-total-return-comparison.csv',
            ['series', 'benchmark', 'currency', 'interval_seconds', 'known_through_utc', 'trading_date', 'session_closed_at_utc',
              'active_return_percentage_points', ...columns.map(column => 'series_' + column),
              ...columns.map(column => 'benchmark_' + column)],
            result.rows.map(({ series, benchmark, activePercent }) => [
              quoteText(primary.instrument), quoteText(selection.leg.instrument), currency, interval, utc(cutoff),
              tradingDate(series.tradingDate), utc(series.closedAt), numeric(activePercent),
              ...returnEvidence(series), ...returnEvidence(benchmark),
            ]))
        }}>{net ? 'Download net benchmark comparison CSV' : 'Download benchmark comparison CSV'}</button>
        {exportRestricted && <p role="status">CSV export requires a current redistribution grant for each source.</p>}
      </>}
    </>}
  </details>
}
