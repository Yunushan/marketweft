import { useCallback, useMemo, useState } from 'react'
import type { FormEvent } from 'react'
import type { CrossSectionConfig, CrossSectionReport, CrossSectionTotalReturnSelection, CrossSectionValuationSelection, CrossSectionWalkConfig, MarketCore, PaperConfig, PaperReceipt, PaperSuccessorDeliveryPosting, UniverseValuationBasis, UniverseValuationMetric } from './market-core'
import { CrossSectionWalk } from './CrossSectionWalk'
import { FractionMovements } from './FractionMovements'
import { PaperSplitLedger } from './PaperSplitLedger'
import { PaperCapitalReturns } from './PaperCapitalReturns'
import { SuccessorDeliveryLedger } from './SuccessorDeliveryLedger'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import { utc } from './workspace'
import demoLiquidity from '../../../crates/core/tests/fixtures/synthetic-cross-section-liquidity.csv?raw'
import demoWalkLiquidity from '../../../crates/core/tests/fixtures/synthetic-cross-section-walk-liquidity.csv?raw'
import demoDividends from '../../../crates/core/tests/fixtures/synthetic-cross-section-dividends.csv?raw'
import demoDelistings from '../../../crates/core/tests/fixtures/synthetic-cross-section-delisting.csv?raw'
import demoSuccessors from '../../../crates/core/tests/fixtures/synthetic-paper-successor-shares.csv?raw'
import demoCapitalReturns from '../../../crates/core/tests/fixtures/synthetic-paper-capital-returns.csv?raw'

import demoValuationLinks from '../../../crates/core/tests/fixtures/synthetic-cross-section-valuation-links.csv?raw'
import demoValuationFilings from '../../../crates/core/tests/fixtures/synthetic-cross-section-valuation-filings.csv?raw'
import demoValuationCaps from '../../../crates/core/tests/fixtures/synthetic-cross-section-valuation-market-caps.csv?raw'
import demoValuationLiquidity from '../../../crates/core/tests/fixtures/synthetic-cross-section-valuation-liquidity.csv?raw'

import demoStrategySplits from '../../../crates/core/tests/fixtures/synthetic-cross-section-split-reports.csv?raw'
import demoStrategyLiquidity from '../../../crates/core/tests/fixtures/synthetic-cross-section-split-liquidity.csv?raw'

import demoReturnSplits from '../../../crates/core/tests/fixtures/synthetic-cross-section-return-splits.csv?raw'
import demoReturnCalendar from '../../../crates/core/tests/fixtures/synthetic-cross-section-return-calendar.csv?raw'
import demoReturnDividends from '../../../crates/core/tests/fixtures/synthetic-cross-section-return-dividends.csv?raw'

import demoSettlements from '../../../crates/core/tests/fixtures/synthetic-cross-section-split-settlements.csv?raw'

const valuationFields = [
  ['links', 'Paper issuer links CSV', demoValuationLinks],
  ['filings', 'Paper financial filings CSV', demoValuationFilings],
  ['caps', 'Paper market capitalizations CSV', demoValuationCaps],
] as const

const defaults: CrossSectionConfig = {
  decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4',
  limitBuffer: '1000', participation: '10000',
  paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
}

const rankingFields = [
  ['decisionSeconds', 'Decision interval (seconds)'], ['lookbackSeconds', 'Return lookback (seconds)'],
  ['topListings', 'Ranked listings to hold'], ['targetShares', 'Target shares per listing'],
  ['limitBuffer', 'Limit buffer (basis points)'], ['participation', 'Liquidity participation (basis points)'],
] as const

const accountFields: [keyof PaperConfig, string][] = [
  ['startingCash', 'Starting cash'], ['positionLimit', 'Position limit (shares)'],
  ['exposureLimit', 'Committed cost limit'], ['feePerShare', 'Fee per share'], ['feePerOrder', 'Fee per order'],
]

type Source = { csv: string; name: string }
type CorporateReports = {
  accountCurrency: string; dividends: Source | null; delistings: Source | null; successorShares: Source | null
  capitalReturns: Source | null
}
type ValuationFile = typeof valuationFields[number][0]
type ValuationReports = Record<ValuationFile, Source> & { metric: UniverseValuationMetric; basis: UniverseValuationBasis }
type StrategyReport = CrossSectionReport & {
  valuationSelections?: CrossSectionValuationSelection[]
  returnSelections?: CrossSectionTotalReturnSelection[]
  successorDeliveries?: PaperSuccessorDeliveryPosting[]
}
type TotalReturnReports = { calendar: Source; dividends: Source | null; delistings: Source | null; successorShares: Source | null; currency: string; lookbackSessions: number; net: boolean; rankCapitalReturns: boolean }
type PaperRanking = UniverseValuationMetric | 'split-price-return' | 'gross-total-return' | 'net-total-return' | ''
type Run = {
  from: string; config: CrossSectionConfig; liquidity: Source; corporate: CorporateReports | null
  valuation: ValuationReports | null
  splits: Source | null
  settlement: Source | null
  splitCapitalReturns: Source | null
  settlementCurrency: string
  totalReturn: TotalReturnReports | null
}
type ReplayProps = {
  core: MarketCore; membership: string; membershipSource: string; prices: string; priceSource: string;
  firstCutoff: string; effective: string; known: string; demo: boolean; corporateDemo?: boolean; splitDemo?: boolean
}

function calculationInputs(reports: CorporateReports | null) {
  if (!reports) return undefined
  return { accountCurrency: reports.accountCurrency, dividends: reports.dividends?.csv ?? '',
    delistings: reports.delistings?.csv ?? '', successorShares: reports.successorShares?.csv ?? '',
    capitalReturns: reports.capitalReturns?.csv ?? '' }
}

async function readReport(file: File | null, prior: Source | null, label: string, limit: number) {
  if (!file) return prior
  if (file.size > limit * 1024 * 1024) throw new Error(`${label} CSV exceeds ${limit} MiB.`)
  const csv = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer())
  if (!csv.trim()) throw new Error(`${label} CSV is empty.`)
  return { csv, name: file.name }
}

function calculateReplay(props: Pick<ReplayProps, 'core' | 'membership' | 'prices' | 'effective' | 'known'>, run: Run): StrategyReport {
  const { core, membership, prices, effective, known } = props
  const { liquidity, from, config, valuation } = run
  if (run.totalReturn) {
    const { calendar, dividends, delistings, successorShares, currency, lookbackSessions, net, rankCapitalReturns } = run.totalReturn
    return core.crossSectionTotalReturnReplay(membership, prices, liquidity.csv, from, effective, known, config,
      { calendarCsv: calendar.csv, currency, lookbackSessions, net, splitsCsv: run.splits?.csv, dividendsCsv: dividends?.csv, settlementsCsv: run.settlement?.csv, delistingsCsv: delistings?.csv, successorSharesCsv: successorShares?.csv, capitalReturnsCsv: run.splitCapitalReturns?.csv, rankCapitalReturns })
  }
  if (run.splits) return core.crossSectionSplitReplay(membership, prices, liquidity.csv, run.splits.csv,
    from, effective, known, config,
    run.settlement ? { currency: run.settlementCurrency, csv: run.settlement.csv } : undefined,
    run.splitCapitalReturns ? { currency: run.settlementCurrency, csv: run.splitCapitalReturns.csv } : undefined)
  const actions = calculationInputs(run.corporate)
  if (valuation) {
    const { metric, basis, links, filings, caps } = valuation
    return core.crossSectionValuationReplay(membership, prices, liquidity.csv, from, effective, known,
      config, { metric, basis, issuerLinks: links.csv, filings: filings.csv, caps: caps.csv }, actions)
  }
  return core.crossSectionReplay(membership, prices, liquidity.csv, from, effective, known, config, actions)
}

function money(value: bigint | null) {
  return value === null ? '—' : fixed(value, 6)
}
function decimal(value: bigint | null) {
  return value === null ? '' : fixed(value, 6)
}

function downloadReplay(report: StrategyReport, run: Run, props: ReplayProps) {
  const { membershipSource, priceSource, effective, known } = props
  const { config, liquidity, from, valuation } = run
  const settings = [...rankingFields.map(([key]) => (valuation && key === 'lookbackSeconds') || (run.totalReturn && (key === 'lookbackSeconds' || key === 'decisionSeconds')) ? '' : config[key]), ...accountFields.map(([key]) => config.paper[key])]
  const prefix = [membershipSource, priceSource, liquidity.name, from, effective, known, ...settings].map(quoteText)
  const header = 'membership_source,price_source,liquidity_source,from_utc,effective_through_utc,known_through_utc,decision_seconds,lookback_seconds,top_listings,target_shares,limit_buffer_bps,participation_bps,starting_cash,position_limit,committed_cost_limit,fee_per_share,fee_per_order,row,observed_utc,listing,event_id,action,side,order_id,quote_id,price_utc,shares,price,outcome,cash_change,fee,realized_change,ranked,missing,selected,position_cost,cash,reserved_cash,fees,turnover,equity'
  const rows = [
    ['summary', ...Array<string>(18).fill(''), decimal(report.cash), decimal(report.reservedCash),
      decimal(report.fees), decimal(report.turnover), decimal(report.equity)],
    ...report.decisions.map(row => ['decision', utc(row.at), ...Array<string>(13).fill(''),
      row.eligible, row.missing, quoteText(row.selected.join(' ')), ...Array<string>(6).fill('')]),
    ...report.positions.map(row => ['position', '', quoteText(row.listingId), ...Array<string>(6).fill(''),
      row.shares, decimal(row.mark), ...Array<string>(7).fill(''), decimal(row.cost), ...Array<string>(5).fill('')]),
    ...report.receipts.map(row => ['receipt', utc(row.observedAt), quoteText(row.listingId), row.id, row.kind, row.side,
      row.orderId ?? '', row.sourceId ?? '', row.priceAt === null ? '' : utc(row.priceAt), row.shares ?? '',
      decimal(row.price), row.status, decimal(row.cashDelta), decimal(row.fee), decimal(row.realizedDelta),
      ...Array<string>(9).fill('')]),
  ]
  if (valuation) {
    const sourceHeader = 'valuation_metric,valuation_basis,issuer_link_source,filing_source,market_cap_source,'
    const evidenceHeader = ',issuer,link_effective_utc,link_observed_utc,cap_id,cap_observed_utc,currency,cap,denominator,multiple,filing_ids,filing_published_utc,filing_observed_utc'
    const sources = [valuation.metric, valuation.basis, valuation.links.name, valuation.filings.name, valuation.caps.name].map(quoteText)
    const selections = report.valuationSelections ?? []
    const evidenceRows = selections.map(row => [...sources, ...prefix, 'valuation', utc(row.at), quoteText(row.listingId),
      ...Array<string>(21).fill(''), quoteText(row.issuerId), utc(row.linkEffectiveAt), utc(row.linkObservedAt),
      quoteText(row.capId), utc(row.capObservedAt), row.currency, decimal(row.capTicks), decimal(row.denominatorTicks),
      decimal(row.multipleTicks), quoteText(row.filings.map(filing => filing.id).join(' ')),
      quoteText(row.filings.map(filing => utc(filing.publishedAt)).join(' ')),
      quoteText(row.filings.map(filing => utc(filing.observedAt)).join(' '))].join(','))
    const csv = [sourceHeader + header + evidenceHeader,
      ...rows.map(row => [...sources, ...prefix, ...row, ...Array<string>(12).fill('')].join(',')),
      ...evidenceRows].join('\r\n') + '\r\n'
    downloadFile('cross-sectional-valuation-replay.csv', new Blob([csv], { type: 'text/csv;charset=utf-8' }))
    return
  }
  if (run.totalReturn) {
    const { calendar, dividends, delistings, successorShares, currency, lookbackSessions, net, rankCapitalReturns } = run.totalReturn
    const sources = [net ? 'reported-net' : rankCapitalReturns ? 'gross-with-capital-returns' : 'gross', currency, lookbackSessions.toString(), calendar.name,
      run.splits?.name ?? '', dividends?.name ?? '', run.settlement?.name ?? '', String(report.unresolvedDividends ?? 0),
      ...(rankCapitalReturns ? [run.splitCapitalReturns?.name ?? ''] : [])].map(quoteText)
    const inputFields = 'return_basis,currency,lookback_sessions,calendar_source,split_source,dividend_source,settlement_source,deferred_dividends,' +
      (rankCapitalReturns ? 'ranking_capital_return_source,' : '')
    const evidenceFields = ',baseline_utc,rank,return_percent,linked_index,split_count,dividend_count,split_report_utc,dividend_report_utc' +
      (rankCapitalReturns ? ',capital_return_count,capital_return_report_utc' : '')
    const evidence = (report.returnSelections ?? []).map(({ at, baselineAt, row }) => [
      ...sources, ...prefix, 'return-selection', utc(at), quoteText(row.listingId), ...Array<string>(21).fill(''),
      utc(baselineAt), row.rank, decimal(row.window!.percentTicks), fixed(row.window!.indexTicks, 12),
      row.window!.splitCount, row.window!.dividendCount, row.window!.splitReportAt === null ? '' : utc(row.window!.splitReportAt),
      row.window!.dividendReportAt === null ? '' : utc(row.window!.dividendReportAt),
      ...(rankCapitalReturns ? [row.window!.capitalReturnCount ?? 0,
        row.window!.capitalReturnReportAt == null ? '' : utc(row.window!.capitalReturnReportAt)] : []),
    ])
    const csv = [inputFields + header + evidenceFields,
      ...[...rows.map(row => [...sources, ...prefix, ...row, ...Array<string>(rankCapitalReturns ? 10 : 8).fill('')]), ...evidence].map(row => row.join(',')),
    ].join('\r\n') + '\r\n'
    downloadFile('cross-sectional-total-return-replay.csv', new Blob([csv], { type: 'text/csv;charset=utf-8' }))
    return
  }
  const splitPrefix = run.splits ? [quoteText(run.splits.name)] : []
  if (run.settlement) splitPrefix.push(quoteText(run.settlement.name), quoteText(run.settlementCurrency))
  const splitHeader = run.splits ? 'split_source,' : ''
  const settlementHeader = run.settlement ? 'settlement_source,settlement_currency,' : ''
  const csv = [splitHeader + settlementHeader + header,
    ...rows.map(row => [...splitPrefix, ...prefix, ...row].join(','))].join('\r\n') + '\r\n'
  downloadFile(run.splits ? 'cross-sectional-split-replay.csv' : 'cross-sectional-paper-replay.csv', new Blob([csv], { type: 'text/csv;charset=utf-8' }))
}

function ReturnSelections({ rows, capitalReturns }: { rows: CrossSectionTotalReturnSelection[]; capitalReturns?: boolean }) {
  if (!rows.length) return null
  return <details>
    <summary>Selected total-return evidence</summary>
    {rows.length > 50 && <p>Showing the latest 50 selections. The CSV includes every selection.</p>}
    <div className="replay-table-scroll" tabIndex={0} role="region" aria-label="Scrollable return selections">
      <table className="universe-table" aria-label="Total-return selections">
        <thead><tr><th scope="col">Decision UTC</th><th scope="col">Baseline UTC</th><th scope="col">Listing</th>
          <th scope="col">Return</th><th scope="col">Split reports</th><th scope="col">Dividend reports</th>
          {capitalReturns && <th scope="col">Capital-return reports</th>}</tr></thead>
        <tbody>{rows.slice(-50).map(({ at, baselineAt, row }) => <tr key={at + ':' + row.listingId}>
          <th scope="row">{utc(at)}</th><td>{utc(baselineAt)}</td><td>{row.listingId}</td>
          <td>{decimal(row.window!.percentTicks)}%</td><td>{row.window!.splitCount}</td><td>{row.window!.dividendCount}</td>
          {capitalReturns && <td>{row.window!.capitalReturnCount ?? 0}</td>}
        </tr>)}</tbody>
      </table>
    </div>
  </details>
}
function ValuationSelections({ rows }: { rows: CrossSectionValuationSelection[] }) {
  const [page, setPage] = useState(0)
  const perPage = 50
  const last = Math.max(0, Math.ceil(rows.length / perPage) - 1)
  const current = Math.min(page, last)
  if (!rows.length) return <p>No visible valuations met the ranking requirements.</p>
  return <details>
    <summary>Selected valuation evidence</summary>
    <div className="replay-table-scroll" tabIndex={0} role="region" aria-label="Scrollable selected valuations">
      <table className="universe-table" aria-label="Selected valuations">
        <thead><tr><th scope="col">Decision UTC</th><th scope="col">Listing</th><th scope="col">Issuer</th>
          <th scope="col">Multiple</th><th scope="col">Market cap source</th><th scope="col">Filing sources</th></tr></thead>
        <tbody>{rows.slice(current * perPage, (current + 1) * perPage).map(row =>
          <tr key={JSON.stringify([row.at, row.listingId])}><th scope="row">{utc(row.at)}</th><td>{row.listingId}</td>
            <td>{row.issuerId}</td><td>{decimal(row.multipleTicks)}</td><td>{row.capId}</td>
            <td>{row.filings.map(filing => filing.id).join(', ')}</td></tr>)}</tbody>
      </table>
    </div>
    {last > 0 && <div className="universe-query">
      <button type="button" className="outline" disabled={current === 0} onClick={() => setPage(current - 1)}>Previous valuations</button>
      <p>{current + 1} / {last + 1}</p>
      <button type="button" className="outline" disabled={current === last} onClick={() => setPage(current + 1)}>Next valuations</button>
    </div>}
  </details>
}

function Receipts({ rows }: { rows: (PaperReceipt & { listingId: string; side: string })[] }) {
  const [page, setPage] = useState(0)
  const perPage = 100
  const maxPage = Math.max(0, Math.ceil(rows.length / perPage) - 1)
  const current = Math.min(page, maxPage)
  if (!rows.length) return <p>No orders or fills at these cutoffs.</p>
  return <>
    <div className="replay-table-scroll" tabIndex={0} role="region" aria-label="Scrollable paper receipts">
      <table className="universe-table" aria-label="Cross-sectional paper receipts">
        <thead><tr><th scope="col">Event</th><th scope="col">Observed UTC</th><th scope="col">Listing</th>
          <th scope="col">Action</th><th scope="col">Side</th><th scope="col">Order</th><th scope="col">Source ID</th>
          <th scope="col">Price UTC</th><th scope="col">Shares</th><th scope="col">Price or limit</th>
          <th scope="col">Outcome</th><th scope="col">Cash change</th><th scope="col">Fee</th></tr></thead>
        <tbody>{rows.slice(current * perPage, (current + 1) * perPage).map(row => (
          <tr key={row.id}><th scope="row">{row.id}</th><td>{utc(row.observedAt)}</td><td>{row.listingId}</td>
            <td>{row.kind}</td><td>{row.side || '—'}</td><td>{row.orderId ?? '—'}</td><td>{row.sourceId ?? '—'}</td>
            <td>{row.priceAt === null ? '—' : utc(row.priceAt)}</td><td>{row.shares?.toString() ?? '—'}</td>
            <td>{money(row.price)}</td><td>{row.status}</td><td>{money(row.cashDelta)}</td><td>{money(row.fee)}</td></tr>
        ))}</tbody>
      </table>
    </div>
    {maxPage > 0 && <div className="universe-query">
      <button type="button" className="outline" disabled={current === 0} onClick={() => setPage(current - 1)}>Previous receipts</button>
      <p>{current + 1} / {maxPage + 1}</p>
      <button type="button" className="outline" disabled={current === maxPage} onClick={() => setPage(current + 1)}>Next receipts</button>
    </div>}
  </>
}

function CorporateCash({ report, run, props }: {
  report: CrossSectionReport; run: CorporateReports; props: ReplayProps
}) {
  const hasWithholding = report.hasReportedDividendWithholding
  const rows = [
    ...report.dividendPostings.map(row => ({
      kind: 'Dividend movement', id: row.dividendId, listing: row.listingId,
      at: row.postedAt, effective: row.exAt, observed: row.observedAt, terms: null,
      pay: row.payAt, shares: row.shares, status: '', currency: row.currency,
      amount: null, delta: row.cashDelta, receipt: row.receiptId,
      gross: row.grossDelta ?? null, withheld: row.withholdingDelta ?? null,
    })),
    ...report.delistingClaims.map(claim => ({
      kind: 'Delisting claim', id: claim.changeId, listing: claim.listingId,
      at: null, effective: claim.effectiveAt, observed: claim.observedAt, terms: claim.termsObservedAt,
      pay: claim.payAt, shares: claim.shares, status: claim.state, currency: claim.currency,
      amount: claim.amount, delta: null, receipt: null,
      gross: null, withheld: null,
    })),
    ...report.delistingPostings.map(({ claim, postedAt, cashDelta, receiptId }) => ({
      kind: 'Delisting movement', id: claim.changeId, listing: claim.listingId,
      at: postedAt, effective: claim.effectiveAt, observed: claim.observedAt, terms: claim.termsObservedAt,
      pay: claim.payAt, shares: claim.shares, status: claim.state, currency: claim.currency,
      amount: claim.amount, delta: cashDelta, receipt: receiptId,
      gross: null, withheld: null,
    })),
  ].sort((left, right) => (left.at ?? Infinity) - (right.at ?? Infinity))
  const date = (value: number | null) => value === null ? '' : utc(value)
  const [page, setPage] = useState(0)
  const lastPage = Math.max(0, Math.ceil(rows.length / 100) - 1)
  const current = Math.min(page, lastPage)
  if (!rows.length) return <p>No corporate cash movements or delisting claims at these cutoffs.</p>

  function download() {
    const source = [props.membershipSource, props.priceSource, run.dividends?.name ?? '',
      run.delistings?.name ?? '', run.accountCurrency, props.effective, props.known].map(quoteText)
    const header = 'membership_source,price_source,dividend_source,delisting_source,account_currency,effective_through_utc,known_through_utc,kind,listing,source_id,posted_utc,ex_or_delisting_utc,report_observed_utc,terms_observed_utc,pay_utc,shares,state,currency,amount,cash_change,receipt_id'
    const columns = hasWithholding ? header + ',gross_dividend_change,withholding_change' : header
    const csv = [columns, ...rows.map(row => [...source, row.kind, row.listing, row.id,
      date(row.at), date(row.effective), date(row.observed), date(row.terms), date(row.pay),
      row.shares, row.status, row.currency ?? '', decimal(row.amount), decimal(row.delta), row.receipt ?? '',
      ...(hasWithholding ? [decimal(row.gross), decimal(row.withheld)] : []),
    ].join(','))].join('\r\n') + '\r\n'
    downloadFile('paper-corporate-cash.csv', new Blob([csv], { type: 'text/csv;charset=utf-8' }))
  }

  return <>
    <div className="replay-table-scroll" tabIndex={0} role="region" aria-label="Scrollable corporate cash">
      <table className="universe-table" aria-label="Paper corporate cash">
        <thead><tr><th scope="col">Event</th><th scope="col">Listing</th><th scope="col">Source ID</th>
          <th scope="col">Posted UTC</th><th scope="col">Effective UTC</th><th scope="col">Pay UTC</th>
          <th scope="col">Shares</th><th scope="col">Status</th><th scope="col">Currency</th>
          <th scope="col">Proceeds</th><th scope="col">{hasWithholding ? 'Net cash change' : 'Cash change'}</th>
          <th scope="col">Receipt</th>
          {hasWithholding && <><th scope="col">Gross dividend change</th><th scope="col">Withholding change</th></>}
        </tr></thead>
        <tbody>{rows.slice(current * 100, (current + 1) * 100).map((row, index) => (
          <tr key={current * 100 + index}><th scope="row">{row.kind}</th><td>{row.listing}</td>
            <td>{row.id}</td><td>{date(row.at) || '—'}</td><td>{date(row.effective)}</td><td>{date(row.pay) || '—'}</td>
            <td>{row.shares.toString()}</td><td>{row.status || '—'}</td><td>{row.currency ?? '—'}</td>
            <td>{money(row.amount)}</td><td>{money(row.delta)}</td><td>{row.receipt ?? '—'}</td>
            {hasWithholding && <><td>{money(row.gross)}</td><td>{money(row.withheld)}</td></>}
          </tr>
        ))}</tbody>
      </table>
    </div>
    {lastPage > 0 && <div className="universe-query">
      <button type="button" className="outline" disabled={current === 0} onClick={() => setPage(current - 1)}>Previous cash rows</button>
      <p>{current + 1} / {lastPage + 1}</p>
      <button type="button" className="outline" disabled={current === lastPage} onClick={() => setPage(current + 1)}>Next cash rows</button>
    </div>}
    <button type="button" className="outline" onClick={download}>Download corporate cash</button>
  </>
}

function SuccessorClaims({ report, source, currency, props }: {
  report: CrossSectionReport; source: Source; currency: string; props: ReplayProps
}) {
  const rows = report.successorClaims
  if (!rows.length) return <p>No known paper successor-share claims at these cutoffs.</p>
  const optionalUtc = (value: number | null) => value === null ? '' : utc(value)
  const detail = (row: CrossSectionReport['successorClaims'][number]) => [
    row.listingId, row.changeId, utc(row.effectiveAt), utc(row.observedAt), utc(row.positionAt), row.entitledShares,
    row.successorListing, utc(row.termsObservedAt), optionalUtc(row.deliverAt), row.ratio, row.shares, row.state,
    optionalUtc(row.markObservedAt), decimal(row.mark), decimal(row.value),
  ]
  function download() {
    const prefix = [props.membershipSource, props.priceSource, source.name, currency, props.effective, props.known]
      .map(quoteText)
    const header = 'membership_source,price_source,successor_source,account_currency,effective_through_utc,known_through_utc,listing,change_id,delisting_utc,delisting_observed_utc,holding_observed_utc,entitled_shares,successor_listing,terms_observed_utc,delivery_utc,ratio,successor_shares,state,mark_observed_utc,mark,marked_value'
    const csv = [header, ...rows.map(row => [...prefix, ...detail(row)].join(','))].join('\r\n') + '\r\n'
    downloadFile('paper-successor-claims.csv', new Blob([csv], { type: 'text/csv;charset=utf-8' }))
  }
  return <>
    <div className="replay-table-scroll" tabIndex={0} role="region" aria-label="Scrollable paper successor shares">
      <table className="universe-table" aria-label="Paper successor shares">
        <thead><tr>{['Delisted listing', 'Delisting', 'Effective UTC', 'Observed UTC', 'Holding UTC', 'Entitled shares',
          'Successor listing', 'Terms UTC', 'Delivery UTC', 'Ratio', 'Successor shares', 'State', 'Mark observed UTC',
          'Close', `Marked value (${currency})`].map(label => <th scope="col" key={label}>{label}</th>)}</tr></thead>
        <tbody>{rows.map(row => {
          const [listing, ...values] = detail(row)
          return <tr key={row.changeId}><th scope="row">{listing}</th>
            {values.map((value, index) => <td key={index}>{value === '' ? '—' : value.toString()}</td>)}</tr>
        })}</tbody>
      </table>
    </div>
    <button type="button" className="outline" onClick={download}>Download paper successor shares</button>
  </>
}

export function CrossSectionReplay(props: ReplayProps) {
  const { core, membership, prices, firstCutoff, effective, known, demo, corporateDemo, splitDemo } = props
  const [file, setFile] = useState<File | null>(null)
  const [source, setSource] = useState<Source | null>(null)
  const [enableCorporate, setEnableCorporate] = useState(false)
  const [accountCurrency, setAccountCurrency] = useState('USD')
  const [dividendFile, setDividendFile] = useState<File | null>(null)
  const [delistingFile, setDelistingFile] = useState<File | null>(null)
  const [successorFile, setSuccessorFile] = useState<File | null>(null)
  const [capitalReturnFile, setCapitalReturnFile] = useState<File | null>(null)
  const [dividends, setDividends] = useState<Source | null>(null)
  const [delistings, setDelistings] = useState<Source | null>(null)
  const [returnDelistings, setReturnDelistings] = useState<Source | null>(null)
  const [returnDelistingFile, setReturnDelistingFile] = useState<File | null>(null)
  const [returnSuccessors, setReturnSuccessors] = useState<Source | null>(null)
  const [returnSuccessorFile, setReturnSuccessorFile] = useState<File | null>(null)
  const [splitCapitalReturns, setSplitCapitalReturns] = useState<Source | null>(null)
  const [splitCapitalReturnFile, setSplitCapitalReturnFile] = useState<File | null>(null)
  const [rankCapitalReturns, setRankCapitalReturns] = useState(false)
  const [successorShares, setSuccessorShares] = useState<Source | null>(null)
  const [capitalReturns, setCapitalReturns] = useState<Source | null>(null)
  const [from, setFrom] = useState(() => utc(Date.parse(firstCutoff) / 1000 + 60))
  const [draft, setDraft] = useState(defaults)
  const [metric, setMetric] = useState<PaperRanking>(
    splitDemo ? 'split-price-return' : '')
  const [splits, setSplits] = useState<Source | null>(null)
  const [splitFile, setSplitFile] = useState<File | null>(null)
  const [settlement, setSettlement] = useState<Source | null>(null)
  const [settlementFile, setSettlementFile] = useState<File | null>(null)
  const [settlementCurrency, setSettlementCurrency] = useState('USD')
  const splitMode = metric === 'split-price-return'
  const returnMode = metric === 'gross-total-return' || metric === 'net-total-return'
  const valuationMode = metric && !splitMode && !returnMode
  const [calendar, setCalendar] = useState<Source | null>(null)
  const [calendarFile, setCalendarFile] = useState<File | null>(null)
  const [returnDividends, setReturnDividends] = useState<Source | null>(null)
  const [returnDividendFile, setReturnDividendFile] = useState<File | null>(null)
  const [returnCurrency, setReturnCurrency] = useState('USD')
  const [sessions, setSessions] = useState('1')
  const [basis, setBasis] = useState<UniverseValuationBasis>('annual')
  const [valuationFiles, setValuationFiles] = useState<Partial<Record<ValuationFile, File>>>({})
  const [valuationSources, setValuationSources] = useState<Partial<Record<ValuationFile, Source>>>({})
  const [run, setRun] = useState<Run | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const calculateWalk = useCallback((settings: CrossSectionWalkConfig) => {
    if (!run || run.splits || run.totalReturn) return []
    if (run.valuation) {
      const { links, filings, caps } = run.valuation
      return core.crossSectionValuationWalk(membership, prices, run.liquidity.csv, run.from, effective, known,
        run.config, { issuerLinks: links.csv, filings: filings.csv, caps: caps.csv }, settings, calculationInputs(run.corporate))
    }
    return core.crossSectionWalk(membership, prices, run.liquidity.csv, run.from, effective, known,
      run.config, settings, calculationInputs(run.corporate))
  }, [core, membership, prices, run, effective, known])
  const calculateSuccessorJournal = useCallback(() => {
    const actions = run && calculationInputs(run.corporate)
    if (!run || !actions?.successorShares) return []
    return core.crossSectionSuccessorDeliveryJournal(membership, prices, run.liquidity.csv,
      run.from, effective, known, run.config, actions)
  }, [core, membership, prices, run, effective, known])
  const state = useMemo(() => {
    if (!run) return null
    try {
      return { report: calculateReplay({ core, membership, prices, effective, known }, run) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not run the paper replay.' }
    }
  }, [core, membership, prices, effective, known, run])

  async function submit(event: FormEvent) {
    event.preventDefault()
    if (!file && !source) return
    setBusy(true)
    try {
      const splitReport = splitMode || returnMode ? await readReport(splitFile, splits, 'Paper split report', 1) : null
      if (splitMode && !splitReport) throw new Error('Supply the paper split reports CSV.')
      const settlementReport = splitMode || returnMode
        ? await readReport(settlementFile, settlement, 'Split settlement', 1) : null
      if (settlementReport && !splitReport) throw new Error('Supply split reports when providing cash-in-lieu reports.')
      const splitCapitalReport = splitMode || returnMode
        ? await readReport(splitCapitalReturnFile, splitCapitalReturns, 'Strategy capital returns', 1) : null
      const useCorporate = enableCorporate && !splitMode && !returnMode
      let totalReturn: TotalReturnReports | null = null
      if (returnMode) {
        const [sessionReport, cashReport, delistingReport, successorReport] = await Promise.all([
          readReport(calendarFile, calendar, 'Session calendar', 1),
          readReport(returnDividendFile, returnDividends, 'Total-return dividend', 1),
          readReport(returnDelistingFile, returnDelistings, 'Total-return delisting', 1),
          readReport(returnSuccessorFile, returnSuccessors, 'Total-return successor shares', 1),
        ])
        if (!sessionReport) throw new Error('Supply the total-return session calendar CSV.')
        totalReturn = { calendar: sessionReport, dividends: cashReport, delistings: delistingReport, successorShares: successorReport, currency: returnCurrency.trim(),
          lookbackSessions: Number(sessions), net: metric === 'net-total-return',
          rankCapitalReturns: metric === 'gross-total-return' && !!splitCapitalReport && rankCapitalReturns }
      }

      const [liquidity, dividendReport, delistingReport, successorReport, capitalReturnReport] = await Promise.all([
        readReport(file, source, 'Paper liquidity', 2),
        readReport(useCorporate ? dividendFile : null, dividends, 'Paper dividend', 1),
        readReport(useCorporate ? delistingFile : null, delistings, 'Paper delisting', 1),
        readReport(useCorporate ? successorFile : null, successorShares, 'Paper successor share', 1),
        readReport(useCorporate ? capitalReturnFile : null, capitalReturns, 'Paper capital return', 1),
      ])
      if (!liquidity) return
      const corporate = useCorporate ? { accountCurrency: accountCurrency.trim(),
        dividends: dividendReport, delistings: delistingReport, successorShares: successorReport,
        capitalReturns: capitalReturnReport } : null
      let valuation: ValuationReports | null = null
      if (valuationMode) {
        const [links, filings, caps] = await Promise.all(valuationFields.map(([key, label]) =>
          readReport(valuationFiles[key] ?? null, valuationSources[key] ?? null, label, 2)))
        if (!links || !filings || !caps) throw new Error('Supply issuer links, financial filings and market capitalizations.')
        valuation = { metric, basis, links, filings, caps }
      }
      const next = { from: from.trim(), config: draft, liquidity, corporate, valuation, splits: splitReport, totalReturn,
        settlement: settlementReport, splitCapitalReturns: splitCapitalReport,
        settlementCurrency: totalReturn?.currency ?? settlementCurrency.trim() }
      calculateReplay(props, next)
      if (valuation) {
        setValuationSources(valuation)
        setValuationFiles({})
      }
      setRun(next)
      if (settlementReport) {
        setSettlement(settlementReport)
        setSettlementFile(null)
      }
      if (splitCapitalReport) {
        setSplitCapitalReturns(splitCapitalReport)
        setSplitCapitalReturnFile(null)
      }
      if (totalReturn) {
        setCalendar(totalReturn.calendar)
        setCalendarFile(null)
        setReturnDividends(totalReturn.dividends)
        setReturnDividendFile(null)
        setReturnDelistings(totalReturn.delistings)
        setReturnDelistingFile(null)
        setReturnSuccessors(totalReturn.successorShares)
        setReturnSuccessorFile(null)
      }
      if (splitReport) {
        setSplits(splitReport)
        setSplitFile(null)
      }
      setSource(liquidity)
      setFile(null)
      if (useCorporate) {
        setDividends(dividendReport)
        setDelistings(delistingReport)
        setSuccessorShares(successorReport)
        setCapitalReturns(capitalReturnReport)
        setDividendFile(null)
        setDelistingFile(null)
        setSuccessorFile(null)
        setCapitalReturnFile(null)
      }
      setError('')
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not run the paper replay.')
    } finally {
      setBusy(false)
    }
  }

  const report = state?.report
  return <details className="research-details">
    <summary>Cross-sectional paper replay</summary>
    <section aria-label="Cross-sectional paper replay">
      <form onSubmit={submit}>
        <div className="universe-query">
          <label>Execution liquidity CSV
            <input type="file" accept=".csv,text/csv" disabled={busy}
              onChange={event => setFile(event.target.files?.[0] ?? null)} />
          </label>
          {demo && <button type="button" className="outline" disabled={busy} onClick={() => {
            setSource({ csv: demoLiquidity, name: 'Synthetic paper liquidity' })
            setFile(null)
            setError('')
          }}>Use sample liquidity</button>}
          {demo && <button type="button" className="outline" disabled={busy} onClick={() => {
            setSource({ csv: demoWalkLiquidity, name: 'Synthetic walk-forward liquidity' })
            setFile(null)
            setError('')
          }}>Use walk-forward sample liquidity</button>}
          <label>First decision (UTC)
            <input required value={from} onChange={event => setFrom(event.target.value)}
              autoComplete="off" spellCheck={false} />
          </label>
        </div>
        <div className="universe-query">
          <label>Paper ranking signal
            <select value={metric} disabled={busy} onChange={event => setMetric(event.target.value as typeof metric)}>
              <option value="">Price return</option>
              <option value="split-price-return">Split-adjusted price return</option>
              <option value="gross-total-return">Gross total return</option>
              <option value="net-total-return">Reported-net total return</option>
              <option value="price-earnings">Price to earnings</option>
              <option value="price-sales">Price to sales</option>
              <option value="price-book">Price to book</option>
            </select>
          </label>
          {valuationMode && <label>Paper valuation basis
            <select value={basis} disabled={busy} onChange={event => setBasis(event.target.value as typeof basis)}>
              <option value="annual">Annual</option>
              <option value="trailing">Trailing</option>
            </select>
          </label>}
          {demo && <button type="button" className="outline" disabled={busy} onClick={() => {
            setMetric('price-earnings')
            setBasis('annual')
            setValuationFiles({})
            setValuationSources(Object.fromEntries(valuationFields.map(([key, , csv]) =>
              [key, { csv, name: 'Synthetic valuation ' + key }])))
            setSource({ csv: demoValuationLiquidity, name: 'Synthetic valuation liquidity' })
            setFile(null)
            setError('')
          }}>Use sample valuation reports</button>}
        </div>
        {valuationMode && <div className="universe-query">
          {valuationFields.map(([key, label]) => <label key={key}>{label}
            <input type="file" accept=".csv,text/csv" disabled={busy}
              onChange={event => setValuationFiles({ ...valuationFiles, [key]: event.target.files?.[0] })} />
            {valuationSources[key] && !valuationFiles[key] && <small>{valuationSources[key]?.name}</small>}
          </label>)}
        </div>}
        {(splitMode || returnMode) && <div className="universe-query">
          <label>Paper split reports CSV
            <input type="file" accept=".csv,text/csv" disabled={busy}
              onChange={event => setSplitFile(event.target.files?.[0] ?? null)} />
            {splits && !splitFile && <small>{splits.name}</small>}
          </label>
          {returnMode && (splits || splitFile) && <button type="button" className="outline" onClick={() => {
            setSplits(null)
            setSplitFile(null)
          }}>Remove split reports</button>}
          {splitDemo && splitMode && <button type="button" className="outline" disabled={busy} onClick={() => {
            setSplits({ csv: demoStrategySplits, name: 'Synthetic strategy split reports' })
            setSplitFile(null)
            setSource({ csv: demoStrategyLiquidity, name: 'Synthetic raw split liquidity' })
            setFile(null)
            setError('')
          }}>Use sample split reports and liquidity</button>}
        </div>}
        {(splitMode || returnMode) && <div className="universe-query">
          <label>Cash-in-lieu reports CSV
            <input type="file" accept=".csv,text/csv" disabled={busy}
              onChange={event => setSettlementFile(event.target.files?.[0] ?? null)} />
            {settlement && !settlementFile && <small>{settlement.name}</small>}
          </label>
          {(settlement || settlementFile) && <button type="button" className="outline" disabled={busy} onClick={() => {
            setSettlement(null)
            setSettlementFile(null)
          }}>Remove cash-in-lieu reports</button>}
          {splitMode && (settlement || settlementFile || splitCapitalReturns || splitCapitalReturnFile) && <label>
            {splitCapitalReturns || splitCapitalReturnFile ? 'Split-aware account currency' : 'Cash-in-lieu account currency'}
            <input required maxLength={3} value={settlementCurrency}
              onChange={event => setSettlementCurrency(event.target.value.toUpperCase())} />
          </label>}
          {splitDemo && <button type="button" className="outline" disabled={busy} onClick={() => {
            setSettlement({ csv: demoSettlements, name: 'Synthetic cash-in-lieu reports' })
            setSettlementFile(null)
          }}>Use sample cash-in-lieu reports</button>}
        </div>}
        {(splitMode || returnMode) && <div className="universe-query">
          <label>Strategy capital returns CSV
            <input type="file" accept=".csv,text/csv" disabled={busy}
              onChange={event => setSplitCapitalReturnFile(event.target.files?.[0] ?? null)} />
            {splitCapitalReturns && !splitCapitalReturnFile && <small>{splitCapitalReturns.name}</small>}
          </label>
          {metric === 'gross-total-return' && (splitCapitalReturns || splitCapitalReturnFile) && <label>
            <input type="checkbox" checked={rankCapitalReturns} disabled={busy}
              onChange={event => setRankCapitalReturns(event.target.checked)} /> Include capital returns in gross rankings
          </label>}
          {(splitCapitalReturns || splitCapitalReturnFile) && <button type="button" className="outline" disabled={busy} onClick={() => {
            setSplitCapitalReturns(null)
            setSplitCapitalReturnFile(null)
            setRankCapitalReturns(false)
          }}>Remove strategy capital returns</button>}
        </div>}
        {returnMode && <div className="universe-query">
          <label>Strategy session calendar CSV
            <input type="file" accept=".csv,text/csv" disabled={busy}
              onChange={event => setCalendarFile(event.target.files?.[0] ?? null)} />
            {calendar && !calendarFile && <small>{calendar.name}</small>}
          </label>
          <label>Strategy dividends CSV
            <input type="file" accept=".csv,text/csv" disabled={busy}
              onChange={event => setReturnDividendFile(event.target.files?.[0] ?? null)} />
            {returnDividends && !returnDividendFile && <small>{returnDividends.name}</small>}
          </label>
          {(returnDividends || returnDividendFile) && <button type="button" className="outline" onClick={() => {
            setReturnDividends(null)
            setReturnDividendFile(null)
          }}>Remove dividend reports</button>}
          <label>Strategy delisting terms CSV
            <input type="file" accept=".csv,text/csv" disabled={busy}
              onChange={event => setReturnDelistingFile(event.target.files?.[0] ?? null)} />
            {returnDelistings && !returnDelistingFile && <small>{returnDelistings.name}</small>}
          </label>
          {(returnDelistings || returnDelistingFile) && <button type="button" className="outline" disabled={busy} onClick={() => {
            setReturnDelistings(null)
            setReturnDelistingFile(null)
          }}>Remove strategy delisting terms</button>}
          <label>Strategy successor share terms CSV
            <input type="file" accept=".csv,text/csv" disabled={busy}
              onChange={event => setReturnSuccessorFile(event.target.files?.[0] ?? null)} />
            {returnSuccessors && !returnSuccessorFile && <small>{returnSuccessors.name}</small>}
          </label>
          {(returnSuccessors || returnSuccessorFile) && <button type="button" className="outline" disabled={busy} onClick={() => {
            setReturnSuccessors(null)
            setReturnSuccessorFile(null)
          }}>Remove strategy successor share terms</button>}
          <label>Strategy currency
            <input value={returnCurrency} required maxLength={3}
              onChange={event => setReturnCurrency(event.target.value.toUpperCase())} />
          </label>
          <label>Strategy lookback (sessions)
            <input type="number" min="1" max="252" required value={sessions} onChange={event => setSessions(event.target.value)} />
          </label>
          {splitDemo && <button type="button" className="outline" disabled={busy} onClick={() => {
            setCalendar({ csv: demoReturnCalendar, name: 'Synthetic strategy session calendar' })
            setReturnDividends({ csv: demoReturnDividends, name: 'Synthetic strategy dividends' })
            setSplits({ csv: demoReturnSplits, name: 'Synthetic total-return split reports' })
            setSource({ csv: demoStrategyLiquidity, name: 'Synthetic raw split liquidity' })
            setCalendarFile(null)
            setReturnDividendFile(null)
            setSplitFile(null)
            setFile(null)
            setError('')
          }}>Use sample total-return reports and liquidity</button>}
        </div>}
        {source && !file && <p>Liquidity source {source.name}</p>}
        <div className="universe-query">
          {rankingFields.filter(([key]) => (!returnMode || key !== 'decisionSeconds') && (!metric || splitMode || key !== 'lookbackSeconds')).map(([key, label]) => <label key={key}>{label}
            <input required inputMode="numeric" value={draft[key]}
              onChange={event => setDraft({ ...draft, [key]: event.target.value })} />
          </label>)}
        </div>
        <details>
          <summary>Paper account settings</summary>
          <div className="universe-query">
            {accountFields.map(([key, label]) => <label key={key}>{label}
              <input required inputMode={key === 'positionLimit' ? 'numeric' : 'decimal'} value={draft.paper[key]}
                onChange={event => setDraft({ ...draft, paper: { ...draft.paper, [key]: event.target.value } })} />
            </label>)}
          </div>
        </details>
        {!splitMode && !returnMode && <details>
          <summary>Corporate cash reports</summary>
          <label><input type="checkbox" checked={enableCorporate} disabled={busy}
            onChange={event => setEnableCorporate(event.target.checked)} /> Apply corporate cash and delistings</label>
          {corporateDemo && <button type="button" className="outline" disabled={busy} onClick={() => {
            setEnableCorporate(true)
            setAccountCurrency('USD')
            setDividends({ name: 'Synthetic paper dividends', csv: demoDividends })
            setDelistings({ name: 'Synthetic paper delisting terms', csv: demoDelistings })
            setDividendFile(null)
            setDelistingFile(null)
          }}>Use sample corporate reports</button>}
          {corporateDemo && enableCorporate && <button type="button" className="outline" disabled={busy} onClick={() => {
            setSuccessorShares({ name: 'Synthetic paper successor share terms', csv: demoSuccessors })
            setSuccessorFile(null)
          }}>Use sample successor share terms</button>}
          {corporateDemo && <button type="button" className="outline" disabled={busy} onClick={() => {
            setEnableCorporate(true)
            setCapitalReturns({ name: 'Synthetic paper capital returns', csv: demoCapitalReturns })
            setCapitalReturnFile(null)
          }}>Use sample capital returns</button>}
          {enableCorporate && <div className="universe-query">
            <label>Paper account currency
              <input value={accountCurrency} maxLength={3} required disabled={busy}
                onChange={event => setAccountCurrency(event.target.value.toUpperCase())} />
            </label>
            <label>Paper dividends CSV
              <input type="file" accept=".csv,text/csv" disabled={busy}
                onChange={event => setDividendFile(event.target.files?.[0] ?? null)} />
            </label>
            <label>Paper delisting terms CSV
              <input type="file" accept=".csv,text/csv" disabled={busy}
                onChange={event => setDelistingFile(event.target.files?.[0] ?? null)} />
            </label>
            <label>Paper successor share terms CSV
              <input type="file" accept=".csv,text/csv" disabled={busy}
                onChange={event => setSuccessorFile(event.target.files?.[0] ?? null)} />
            </label>
            <label>Paper capital returns CSV
              <input type="file" accept=".csv,text/csv" disabled={busy}
                onChange={event => setCapitalReturnFile(event.target.files?.[0] ?? null)} />
            </label>
            {dividends && <div>{dividends.name} <button type="button" className="outline" disabled={busy}
              onClick={() => { setDividends(null); setDividendFile(null) }}>Remove dividend source</button></div>}
            {delistings && <div>{delistings.name} <button type="button" className="outline" disabled={busy}
              onClick={() => { setDelistings(null); setDelistingFile(null) }}>Remove delisting source</button></div>}
            {successorShares && <div>{successorShares.name} <button type="button" className="outline" disabled={busy}
              onClick={() => { setSuccessorShares(null); setSuccessorFile(null) }}>Remove successor share source</button></div>}
            {capitalReturns && <div>{capitalReturns.name} <button type="button" className="outline" disabled={busy}
              onClick={() => { setCapitalReturns(null); setCapitalReturnFile(null) }}>Remove capital return source</button></div>}
          </div>}
        </details>}
        <button type="submit" className="outline" disabled={busy || !file && !source}>Run ranking replay</button>
      </form>
      {(error || state?.error) && <p className="warning" role="alert">{error || state?.error}</p>}
      {report && run && <>
        <p role="status">{report.decisions.length} decisions · {report.receipts.length} paper receipts</p>
        <dl className="replay-times">
          <div><dt>Cash</dt><dd>{money(report.cash)}</dd></div>
          <div><dt>Reserved cash</dt><dd>{money(report.reservedCash)}</dd></div>
          <div><dt>Fees</dt><dd>{money(report.fees)}</dd></div>
          <div><dt>Filled turnover</dt><dd>{money(report.turnover)}</dd></div>
          <div><dt>Marked equity</dt><dd>{report.equity === null ? report.unresolvedDividends ? 'Awaiting dividend withholding' : report.splitPostings?.some(row => row.fractionNumerator && !row.settlement)
            ? 'Unsettled split fraction' : 'Incomplete marks' : money(report.equity)}</dd></div>
        </dl>
        {!!report.decisions.length && <div className="replay-table-scroll" tabIndex={0} role="region" aria-label="Scrollable ranking decisions">
          <table className="universe-table" aria-label="Ranking decisions">
            <thead><tr><th scope="col">Decision UTC</th><th scope="col">Ranked</th><th scope="col">Missing</th><th scope="col">Selected</th></tr></thead>
            <tbody>{report.decisions.map(row => <tr key={row.at}><th scope="row">{utc(row.at)}</th>
              <td>{row.eligible}</td><td>{row.missing}</td><td>{row.selected.join(', ') || '—'}</td></tr>)}</tbody>
          </table>
        </div>}
        {report.valuationSelections && <ValuationSelections rows={report.valuationSelections} />}
        {!!report.positions.length && <div className="replay-table-scroll" tabIndex={0} role="region" aria-label="Scrollable ending positions">
          <table className="universe-table" aria-label="Ending paper positions">
            <thead><tr><th scope="col">Listing</th><th scope="col">Shares</th><th scope="col">Cost</th><th scope="col">Exact close</th></tr></thead>
            <tbody>{report.positions.map(row => <tr key={row.listingId}><th scope="row">{row.listingId}</th>
              <td>{row.shares.toString()}</td><td>{money(row.cost)}</td><td>{money(row.mark)}</td></tr>)}</tbody>
          </table>
        </div>}
        <Receipts rows={report.receipts} />
        {report.returnSelections && <ReturnSelections rows={report.returnSelections} capitalReturns={run.totalReturn?.rankCapitalReturns} />}
        {run.totalReturn && (run.totalReturn.dividends || run.totalReturn.delistings) && <CorporateCash report={report} props={props}
          run={{ accountCurrency: run.totalReturn.currency, dividends: run.totalReturn.dividends,
            delistings: run.totalReturn.delistings, successorShares: null, capitalReturns: null }} />}
        {report.splitPostings && run.splits && <PaperSplitLedger rows={report.splitPostings} source={run.splits.name}
          cutoff={known} config={run.config.paper} /> }
        {report.fractionMovements && run.settlement && <FractionMovements rows={report.fractionMovements}
          sources={[props.membershipSource, props.priceSource, run.liquidity.name, run.splits?.name ?? '', run.settlement.name]}
          from={run.from} through={effective} known={known} />}
        {run.corporate && <CorporateCash report={report} run={run.corporate} props={props} />}
        {run.splitCapitalReturns && <PaperCapitalReturns report={report} provenance={[
          ['membership_source', props.membershipSource], ['price_source', props.priceSource],
          ['liquidity_source', run.liquidity.name], ['capital_return_source', run.splitCapitalReturns.name],
          ['split_source', run.splits?.name ?? ''], ['cash_in_lieu_source', run.settlement?.name ?? ''],
          ['calendar_source', run.totalReturn?.calendar.name ?? ''], ['dividend_source', run.totalReturn?.dividends?.name ?? ''],
          ['delisting_source', run.totalReturn?.delistings?.name ?? ''], ['successor_source', run.totalReturn?.successorShares?.name ?? ''],
          ['account_currency', run.settlementCurrency], ['from_utc', run.from],
          ['effective_through_utc', effective], ['known_through_utc', known],
          ...rankingFields.map(([key]): [string, string] => [key, run.config[key]]),
          ...accountFields.map(([key]): [string, string] => [key, run.config.paper[key]]),
        ]} />}
        {run.corporate?.capitalReturns && <PaperCapitalReturns report={report} provenance={[
          ['membership_source', props.membershipSource], ['price_source', props.priceSource],
          ['liquidity_source', run.liquidity.name], ['capital_return_source', run.corporate.capitalReturns.name],
          ['dividend_source', run.corporate.dividends?.name ?? ''], ['delisting_source', run.corporate.delistings?.name ?? ''],
          ['successor_source', run.corporate.successorShares?.name ?? ''],
          ['account_currency', run.corporate.accountCurrency], ['from_utc', run.from],
          ['effective_through_utc', effective], ['known_through_utc', known],
          ...rankingFields.map(([key]): [string, string] => [key, run.config[key]]),
          ...accountFields.map(([key]): [string, string] => [key, run.config.paper[key]]),
        ]} />}
        {run.totalReturn?.successorShares && <>
          <SuccessorClaims report={report} source={run.totalReturn.successorShares}
            currency={run.totalReturn.currency} props={props} />
          <SuccessorDeliveryLedger title="Strategy successor delivery journal"
            filename="strategy-successor-delivery-journal.csv" calculate={() => report.successorDeliveries ?? []}
            effective={effective} known={known} showPositionReceipt sourceFields={[
              ['membership_source', props.membershipSource], ['price_source', props.priceSource],
              ['liquidity_source', run.liquidity.name], ['calendar_source', run.totalReturn.calendar.name],
              ['split_source', run.splits?.name ?? ''], ['successor_source', run.totalReturn.successorShares.name],
              ['dividend_source', run.totalReturn.dividends?.name ?? ''],
              ['delisting_source', run.totalReturn.delistings?.name ?? ''],
              ['cash_in_lieu_source', run.settlement?.name ?? ''],
              ['account_currency', run.totalReturn.currency], ['from_utc', run.from],
            ]} />
        </>}
        {run.corporate?.successorShares && <SuccessorClaims report={report} source={run.corporate.successorShares}
          currency={run.corporate.accountCurrency} props={props} />}
        {!run.valuation && run.corporate?.successorShares && <SuccessorDeliveryLedger title="Paper successor delivery journal"
          filename="paper-successor-delivery-journal.csv" calculate={calculateSuccessorJournal}
          effective={effective} known={known} showPositionReceipt sourceFields={[
            ['membership_source', props.membershipSource], ['price_source', props.priceSource],
            ['liquidity_source', run.liquidity.name], ['successor_source', run.corporate.successorShares.name],
            ['dividend_source', run.corporate.dividends?.name ?? ''], ['delisting_source', run.corporate.delistings?.name ?? ''],
            ...(run.corporate.capitalReturns ? [['capital_return_source', run.corporate.capitalReturns.name] as [string, string]] : []),
            ['account_currency', run.corporate.accountCurrency], ['from_utc', run.from],
          ]} />}
        <button type="button" className="outline" onClick={() => downloadReplay(report, run, props)}>Download paper replay</button>
      </>}
      {run && !run.splits && !run.totalReturn && <CrossSectionWalk key={run.valuation ? 'valuation' : 'return'} valuation={!!run.valuation} calculate={calculateWalk} metadata={[
        ['membership_source', props.membershipSource], ['price_source', props.priceSource],
        ['liquidity_source', run.liquidity.name], ['dividend_source', run.corporate?.dividends?.name ?? ''],
        ['delisting_source', run.corporate?.delistings?.name ?? ''], ['account_currency', run.corporate?.accountCurrency ?? ''],
        ...(run.corporate?.successorShares ? [['successor_share_source', run.corporate.successorShares.name] as [string, string]] : []),
        ...(run.corporate?.capitalReturns ? [['capital_return_source', run.corporate.capitalReturns.name] as [string, string]] : []),
        ...(run.valuation ? [
          ['issuer_link_source', run.valuation.links.name], ['filing_source', run.valuation.filings.name],
          ['market_cap_source', run.valuation.caps.name],
        ] as const : []),
        ['from_utc', run.from], ['effective_through_utc', effective], ['known_through_utc', known],
        ['decision_seconds', run.config.decisionSeconds], ['target_shares', run.config.targetShares],
        ['limit_buffer_bps', run.config.limitBuffer], ['participation_bps', run.config.participation],
        ['starting_cash', run.config.paper.startingCash], ['position_limit', run.config.paper.positionLimit],
        ['committed_cost_limit', run.config.paper.exposureLimit], ['fee_per_share', run.config.paper.feePerShare],
        ['fee_per_order', run.config.paper.feePerOrder],
      ]} />}
    </section>
  </details>
}
