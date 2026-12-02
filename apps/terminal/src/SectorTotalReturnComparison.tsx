import { useState } from 'react'
import type { FormEvent } from 'react'
import type { GrossHeatmapListing, GrossSectorComparisonQuery, GrossSectorHeatmap, GrossSectorHeatmapComparison,
  MarketCore, ScreenCutoff, SectorGroup } from './market-core'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import { SectorBreadth } from './SectorBreadth'
import { universeReturnStatuses } from './universe-return-evidence'
import { utc } from './workspace'

export type GrossSectorProvenance = {
  membership: string
  prices: string
  calendar: string
  splits: string
  dividends: string
  redistribute: boolean
}

export type GrossSectorComparisonSources = {
  membership: string
  prices: string
  sectors: string
  sectorName: string
  redistributeSectors: boolean
  provenance: GrossSectorProvenance
  query: GrossSectorComparisonQuery
}

type Sides<T> = { before: T; after: T }
type GrossGroup = SectorGroup<GrossHeatmapListing>
type Listing = { sector: string | null; evidence: GrossHeatmapListing }
type SectorRow = { sector: string | null } & Sides<GrossGroup | undefined>
type ListingRow = { id: string; instrument: string } & Sides<Listing | undefined>
type Report = GrossSectorHeatmapComparison & {
  cutoffs: Sides<ScreenCutoff>
  sources: GrossSectorComparisonSources
  sectors: SectorRow[]
  listings: ListingRow[]
}

const sides = ['before', 'after'] as const
const LISTINGS_PER_PAGE = 50
const sectorName = (sector: string | null) => sector ?? 'Unclassified'
const percent = (value: bigint | null) => value === null ? '—' : fixed(value, 6) + '%'
const weight = (value: number | null) => value === null ? '—' : fixed(BigInt(value), 4) + '%'
const time = (value: number | null | undefined) => value == null ? undefined : utc(value)

function change(before: bigint | null | undefined, after: bigint | null | undefined) {
  return before == null || after == null ? null : after - before
}

function percentagePoints(value: bigint | null) {
  return value === null ? '—' : (value > 0n ? '+' : '') + fixed(value, 6) + ' pp'
}

function listingMap(map: GrossSectorHeatmap) {
  return new Map(map.groups.flatMap(group => group.listings.map(evidence =>
    [evidence.ranking.listingId, { sector: group.sector, evidence }] as const)))
}

function compare(maps: GrossSectorHeatmapComparison, cutoffs: Sides<ScreenCutoff>, sources: GrossSectorComparisonSources): Report {
  const beforeGroups = new Map(maps.before.groups.map(group => [group.sector, group]))
  const afterGroups = new Map(maps.after.groups.map(group => [group.sector, group]))
  const keys = new Set([...beforeGroups.keys(), ...afterGroups.keys()])
  const orderedSectors = [...keys].filter(key => key !== null).sort()
  const sectors = (keys.has(null) ? [...orderedSectors, null] : orderedSectors)
    .map(sector => ({ sector, before: beforeGroups.get(sector), after: afterGroups.get(sector) }))
  const beforeListings = listingMap(maps.before)
  const afterListings = listingMap(maps.after)
  const listings = [...new Set([...beforeListings.keys(), ...afterListings.keys()])].sort().map(id => {
    const before = beforeListings.get(id)
    const after = afterListings.get(id)
    return { id, instrument: (before ?? after)!.evidence.ranking.instrument, before, after }
  })
  return { ...maps, cutoffs, sources, sectors, listings }
}

function Totals({ map }: { map: GrossSectorHeatmap | GrossGroup | undefined }) {
  if (!map) return 'No members'
  return <>
    {weight(map.coveredWeight)} of {weight(map.knownWeight)} covered
    {'weightedReturn' in map && <><br />Weighted gross return {percent(map.weightedReturn)}</>}
    <br />Contribution {percent(map.contribution)}
    <br /><SectorBreadth {...map.breadth} />
  </>
}

function ListingEvidence({ listing }: { listing: Listing | undefined }) {
  if (!listing) return 'Out of universe'
  const { sector, evidence: { ranking, weight: reportedWeight, observedAt, contribution } } = listing
  return <>
    <strong>{sectorName(sector)}</strong> · Weight {weight(reportedWeight)}
    <br />Rank {ranking.rank ?? 'Unranked'} · Gross return {percent(ranking.window?.percentTicks ?? null)}
    <br />Contribution {percent(contribution)}
    <br />{universeReturnStatuses[ranking.status]}{ranking.missingCloseAt !== null && ' · ' + utc(ranking.missingCloseAt)}
    {observedAt !== null && <><br />Classification known {utc(observedAt)}</>}
    {ranking.window?.dividendReportAt != null && <><br />Dividend known {utc(ranking.window.dividendReportAt)}</>}
  </>
}

const columns = [
  'scope', 'side', 'baseline_at', 'effective_at', 'known_at', 'currency', 'present', 'sector', 'listing_id', 'instrument',
  'known_weight_units', 'covered_weight_units', 'reported_weight_units', 'contribution_ticks', 'weighted_return_ticks',
  'contribution_change_ticks', 'weighted_return_change_ticks', 'advancing', 'declining', 'unchanged', 'missing', 'net_advances',
  'rank', 'rank_move', 'status', 'missing_close_at', 'linked_index_ticks', 'gross_return_ticks', 'gross_return_change_ticks',
  'membership_change_id', 'membership_effective_at', 'membership_observed_at', 'classification_effective_at',
  'classification_observed_at', 'baseline_close_ticks', 'baseline_report_at', 'target_close_ticks', 'target_report_at',
  'split_count', 'dividend_count', 'latest_split_report_at', 'latest_dividend_report_at',
  'membership_source', 'price_source', 'sector_source', 'calendar_source', 'split_source', 'dividend_source',
] as const

type CsvFields = Partial<Record<typeof columns[number], string | number | bigint | null>>

function totalsFields(map: GrossSectorHeatmap | GrossGroup | undefined): CsvFields {
  return map ? {
    known_weight_units: map.knownWeight, covered_weight_units: map.coveredWeight,
    contribution_ticks: map.contribution,
    weighted_return_ticks: 'weightedReturn' in map ? map.weightedReturn : null,
    advancing: map.breadth.advancing, declining: map.breadth.declining,
    unchanged: map.breadth.unchanged, missing: map.breadth.missing, net_advances: map.breadth.netAdvances,
  } : {}
}

function listingFields(listing: Listing | undefined): CsvFields {
  if (!listing) return {}
  const { sector, evidence: { ranking, weight, effectiveAt, observedAt, contribution } } = listing
  const { window, baseline, current } = ranking
  return {
    sector, reported_weight_units: weight, contribution_ticks: contribution,
    rank: ranking.rank, status: ranking.status, missing_close_at: time(ranking.missingCloseAt),
    linked_index_ticks: window?.indexTicks, gross_return_ticks: window?.percentTicks,
    membership_change_id: ranking.changeId, membership_effective_at: utc(ranking.membershipEffectiveAt),
    membership_observed_at: utc(ranking.membershipObservedAt),
    classification_effective_at: time(effectiveAt), classification_observed_at: time(observedAt),
    baseline_close_ticks: baseline?.ticks, baseline_report_at: time(baseline?.observedAt),
    target_close_ticks: current?.ticks, target_report_at: time(current?.observedAt),
    split_count: window?.splitCount, dividend_count: window?.dividendCount,
    latest_split_report_at: time(window?.splitReportAt), latest_dividend_report_at: time(window?.dividendReportAt),
  }
}

function rankMove(row: ListingRow) {
  const before = row.before?.evidence.ranking.rank
  const after = row.after?.evidence.ranking.rank
  return before == null || after == null ? null : before - after
}

function exportComparison(report: Report) {
  const { cutoffs, sources, sectors, listings } = report
  const provenance = sources.provenance
  const shared: CsvFields = {
    baseline_at: sources.query.baselineAt, currency: sources.query.currency,
    membership_source: provenance.membership, price_source: provenance.prices, sector_source: sources.sectorName,
    calendar_source: provenance.calendar, split_source: provenance.splits, dividend_source: provenance.dividends,
  }
  const lines = [columns.join(',')]
  const append = (fields: CsvFields, side: keyof typeof cutoffs) => {
    const row = { ...shared, side, effective_at: cutoffs[side].effective, known_at: cutoffs[side].known, ...fields }
    lines.push(columns.map(column => {
      const value = row[column]
      if (value == null) return ''
      return typeof value === 'string' ? quoteText(value) : String(value)
    }).join(','))
  }
  for (const side of sides) {
    append({ scope: 'universe', present: 1, ...totalsFields(report[side]),
      contribution_change_ticks: change(report.before.contribution, report.after.contribution) }, side)
    for (const row of sectors) {
      append({ scope: 'sector', sector: row.sector, present: row[side] ? 1 : 0,
        ...totalsFields(row[side]),
        contribution_change_ticks: change(row.before?.contribution, row.after?.contribution),
        weighted_return_change_ticks: change(row.before?.weightedReturn, row.after?.weightedReturn) }, side)
    }
    for (const row of listings) {
      append({ scope: 'listing', listing_id: row.id, instrument: row.instrument, present: row[side] ? 1 : 0,
        ...listingFields(row[side]), rank_move: rankMove(row),
        contribution_change_ticks: change(row.before?.evidence.contribution, row.after?.evidence.contribution),
        gross_return_change_ticks: change(row.before?.evidence.ranking.window?.percentTicks,
          row.after?.evidence.ranking.window?.percentTicks) }, side)
    }
  }
  downloadFile('gross-sector-heatmap-comparison.csv', new Blob([lines.join('\r\n') + '\r\n'],
    { type: 'text/csv;charset=utf-8' }))
}

export function SectorTotalReturnComparison({ core, sources, current }: {
  core: MarketCore
  sources: GrossSectorComparisonSources
  current: ScreenCutoff
}) {
  const [cutoffs, setCutoffs] = useState<Sides<ScreenCutoff>>(() => ({ before: current, after: current }))
  const [lastReport, setLastReport] = useState<Report>()
  const [error, setError] = useState('')
  const [page, setPage] = useState(0)
  const report = lastReport?.sources === sources ? lastReport : undefined

  function run(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const trim = ({ effective, known }: ScreenCutoff) => ({ effective: effective.trim(), known: known.trim() })
    const chosen = { before: trim(cutoffs.before), after: trim(cutoffs.after) }
    try {
      const maps = core.compareSectorTotalReturnHeatmaps(sources.membership, sources.prices, sources.sectors,
        sources.query, chosen.before, chosen.after)
      setLastReport(compare(maps, chosen, sources))
      setPage(0)
      setError('')
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not compare gross sector heatmaps.')
    }
  }

  const first = page * LISTINGS_PER_PAGE
  const last = Math.min(first + LISTINGS_PER_PAGE, report?.listings.length ?? 0)
  const canExport = sources.provenance.redistribute && sources.redistributeSectors
  return <details className="research-details sector-comparison">
    <summary>Compare gross sector heatmaps at two cutoffs</summary>
    <form className="universe-query" aria-label="Gross sector comparison cutoffs" onSubmit={run}>
      {sides.map(side => {
        const label = side === 'before' ? 'Before' : 'After'
        return <fieldset key={side}>
          <legend>{label}</legend>
          {(['effective', 'known'] as const).map(field => <label key={field}>
            {label} {field} (UTC)
            <input required value={cutoffs[side][field]} spellCheck={false} autoComplete="off"
              onChange={event => setCutoffs({ ...cutoffs, [side]: { ...cutoffs[side], [field]: event.target.value } })} />
          </label>)}
          <button type="button" className="outline" onClick={() => setCutoffs({ ...cutoffs, [side]: current })}>
            Use current as {side}
          </button>
        </fieldset>
      })}
      <button className="outline">Compare gross sectors</button>
    </form>
    {error && <p role="alert" className="warning">{error}</p>}
    {lastReport && !report && <p role="status">Sources changed. Run the comparison again.</p>}
    {report && <>
      <p>Baseline {sources.query.baselineAt} · {sources.query.currency}</p>
      {sides.map(side => <p key={side}>{side === 'before' ? 'Before' : 'After'} {report.cutoffs[side].effective}
        {' · Known ' + report.cutoffs[side].known}</p>)}
      <div className="replay-table-scroll">
        <table aria-label="Gross sector comparison" className="universe-table">
          <thead><tr>{['Sector', 'Before', 'After', 'Change'].map(label => <th key={label} scope="col">{label}</th>)}</tr></thead>
          <tbody>
            <tr><th scope="row">Universe total</th>
              {sides.map(side => <td key={side}><Totals map={report[side]} /></td>)}
              <td>Contribution {percentagePoints(change(report.before.contribution, report.after.contribution))}</td>
            </tr>
            {report.sectors.map(row => <tr key={row.sector ?? ''}>
              <th scope="row">{sectorName(row.sector)}</th>
              {sides.map(side => <td key={side}><Totals map={row[side]} /></td>)}
              <td>Weighted return {percentagePoints(change(row.before?.weightedReturn, row.after?.weightedReturn))}
                <br />Contribution {percentagePoints(change(row.before?.contribution, row.after?.contribution))}</td>
            </tr>)}
          </tbody>
        </table>
      </div>
      {report.listings.length ? <details className="research-details">
        <summary>Gross sector listing evidence</summary>
        <div className="replay-table-scroll">
          <table aria-label="Gross sector listing comparison" className="universe-table">
            <thead><tr>{['Listing', 'Before', 'After', 'Change'].map(label => <th key={label} scope="col">{label}</th>)}</tr></thead>
            <tbody>{report.listings.slice(first, last).map(row => {
              const move = rankMove(row)
              return <tr key={row.id}>
                <th scope="row">{row.id}<br />{row.instrument}</th>
                {sides.map(side => <td key={side}><ListingEvidence listing={row[side]} /></td>)}
                <td>Gross return {percentagePoints(change(row.before?.evidence.ranking.window?.percentTicks,
                  row.after?.evidence.ranking.window?.percentTicks))}
                  <br />Rank move {move === null ? '—' : move > 0 ? '+' + move : move}</td>
              </tr>
            })}</tbody>
          </table>
        </div>
        {report.listings.length > LISTINGS_PER_PAGE && <div className="replay-actions">
          <button className="outline" type="button" disabled={page === 0} onClick={() => setPage(page - 1)}>Previous listings</button>
          <span role="status">{first + 1}–{last} of {report.listings.length} listings</span>
          <button className="outline" type="button" disabled={last >= report.listings.length} onClick={() => setPage(page + 1)}>Next listings</button>
        </div>}
      </details> : <p role="status">No members at either cutoff.</p>}
      <button type="button" className="outline" disabled={!canExport}
        onClick={() => { if (canExport) exportComparison(report) }}>Download gross sector comparison CSV</button>
    </>}
  </details>
}