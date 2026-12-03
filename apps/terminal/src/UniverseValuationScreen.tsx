import { useMemo, useState } from 'react'
import type { FormEvent } from 'react'
import type {
  MarketCore, SectorValuationReport, UniverseValuationBasis, UniverseValuationMetric, UniverseValuationReport, UniverseValuationRow,
} from './market-core'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import { utc } from './workspace'
import demoLinks from '../../../crates/core/tests/fixtures/synthetic-universe-valuation-links.csv?raw'
import demoFilings from '../../../crates/core/tests/fixtures/synthetic-universe-valuation-filings.csv?raw'
import demoCaps from '../../../crates/core/tests/fixtures/synthetic-universe-valuation-market-caps.csv?raw'
import demoSectors from '../../../crates/core/tests/fixtures/synthetic-universe-sectors.csv?raw'

type Source = { csv: string; name: string }
type Sources = { membership: string; links: Source; filings: Source; caps: Source; sectors?: Source; redistribute: boolean }

const metrics: Record<UniverseValuationMetric, string> = { 'price-earnings': 'P/E', 'price-sales': 'P/S', 'price-book': 'P/B' }
const statuses: Record<UniverseValuationRow['status'], string> = {
  complete: 'Complete',
  'missing-issuer': 'Missing issuer link',
  'missing-filing': 'Missing filing',
  'missing-cap': 'Missing exact capitalization',
  currency: 'Currencies differ',
  'missing-denominator': 'Missing denominator',
  'nonpositive-denominator': 'Nonpositive denominator',
  'insufficient-quarters': 'Fewer than four quarters',
  'noncontiguous-quarters': 'Quarterly periods have a gap or overlap',
}

async function readSource(input: FormDataEntryValue | null, label: string): Promise<Source> {
  if (!(input instanceof File) || !input.size || input.size > 1024 * 1024) {
    throw new Error(label + ' must be a nonempty CSV of at most 1 MiB.')
  }
  const csv = new TextDecoder('utf-8', { fatal: true }).decode(await input.arrayBuffer())
  return { csv, name: input.name }
}

const valuationColumns = ['universe_id', 'effective_at', 'known_at', 'metric', 'basis', 'listing_id', 'instrument',
  'membership_change_id', 'membership_effective_at', 'membership_observed_at', 'issuer_id',
  'issuer_link_effective_at', 'issuer_link_observed_at', 'rank', 'status', 'multiple_ticks',
  'denominator_ticks', 'cap_report_id', 'cap_effective_at', 'cap_observed_at', 'cap_currency', 'cap_ticks',
  'filing_ids', 'filing_fiscal_ends', 'filing_published_at', 'filing_observed_at', 'filing_currencies',
  'membership_source', 'issuer_link_source', 'filing_source', 'capitalization_source']

function valuationFields(report: Omit<UniverseValuationReport, 'rows'>, row: UniverseValuationRow, names: string[]) {
  const link = row.issuerLink
  const cap = row.marketCap
  return [
    quoteText(report.universe), utc(report.effectiveAt), utc(report.knownAt), report.metric, report.basis,
    quoteText(row.listingId), quoteText(row.instrument), quoteText(row.changeId),
    utc(row.membershipEffectiveAt), utc(row.membershipObservedAt), quoteText(link?.issuerId ?? ''),
    link ? utc(link.effectiveAt) : '', link ? utc(link.observedAt) : '', row.rank ?? '', row.status,
    row.multipleTicks ?? '', row.denominatorTicks ?? '', quoteText(cap?.sourceId ?? ''), cap ? utc(cap.at) : '',
    cap ? utc(cap.observedAt) : '', cap?.currency ?? '', cap?.ticks ?? '',
    quoteText(row.filings.map(f => f.sourceId).join('|')),
    quoteText(row.filings.map(f => utc(f.fiscalEnd).slice(0, 10)).join('|')),
    quoteText(row.filings.map(f => utc(f.publishedAt)).join('|')),
    quoteText(row.filings.map(f => utc(f.observedAt)).join('|')),
    quoteText(row.filings.map(f => f.currency).join('|')),
    ...names,
  ]
}

function sourceNames(sources: Sources, membershipSource: string) {
  return [membershipSource, sources.links.name, sources.filings.name, sources.caps.name].map(quoteText)
}

function downloadRanks(file: string, columns: string[], rows: (string | number | bigint)[][]) {
  downloadFile(file, new Blob([[columns.join(','), ...rows.map(row => row.join(','))].join('\r\n') + '\r\n'],
    { type: 'text/csv;charset=utf-8' }))
}

function exportScreen(report: UniverseValuationReport, sources: Sources, membershipSource: string) {
  const names = sourceNames(sources, membershipSource)
  downloadRanks('universe-valuation-ranks.csv', valuationColumns, report.rows.map(row => valuationFields(report, row, names)))
}

function exportSectorScreen(report: SectorValuationReport, sources: Sources, membershipSource: string) {
  if (!sources.sectors) return
  const names = sourceNames(sources, membershipSource)
  const columns = [...valuationColumns, 'sector', 'sector_member_count', 'sector_covered_count', 'sector_median_ticks',
    'sector_rank', 'classification_effective_at', 'classification_observed_at', 'sector_source']
  const sectorSource = quoteText(sources.sectors.name)
  const rows = report.groups.flatMap(group => group.listings.map(row => [
    ...valuationFields(report, row.ranking, names), quoteText(group.sector ?? ''), group.memberCount, group.coveredCount,
    group.medianTicks ?? '', row.sectorRank ?? '',
    row.classificationEffectiveAt === null ? '' : utc(row.classificationEffectiveAt),
    row.classificationObservedAt === null ? '' : utc(row.classificationObservedAt), sectorSource,
  ]))
  downloadRanks('sector-valuation-ranks.csv', columns, rows)
}

function SectorValuation({ report, sources, membershipSource }: {
  report: SectorValuationReport; sources: Sources; membershipSource: string
}) {
  return <section aria-label="Sector valuation ranks">
    <h3>Sector valuation ranks</h3>
    <p role="status">{report.coveredCount} of {report.memberCount} members have a valuation.</p>
    {report.groups.map(group => <section key={group.sector ?? ''} aria-label={group.sector ?? 'Unclassified'}>
      <h4>{group.sector ?? 'Unclassified'}</h4>
      <p>{group.coveredCount} of {group.memberCount} valued
        {group.sector && <>{' · Median '}{group.medianTicks === null ? 'unavailable' : fixed(group.medianTicks, 6) + '×'}</>}
      </p>
      <div className="replay-table-scroll">
        <table className="universe-table" aria-label={(group.sector ?? 'Unclassified') + ' valuation ranks'}>
          <thead><tr>{['Sector rank', 'Listing', 'Universe rank', metrics[report.metric], 'Classification known'].map(label =>
            <th scope="col" key={label}>{label}</th>)}</tr></thead>
          <tbody>{group.listings.map(row => <tr key={row.ranking.listingId}>
            <td>{row.sectorRank ?? '—'}</td><th scope="row">{row.ranking.listingId}</th>
            <td>{row.ranking.rank ?? 'Unranked'}</td>
            <td>{row.ranking.multipleTicks === null ? statuses[row.ranking.status] : fixed(row.ranking.multipleTicks, 6) + '×'}</td>
            <td>{row.classificationObservedAt === null ? '—' : utc(row.classificationObservedAt)}</td>
          </tr>)}</tbody>
        </table>
      </div>
    </section>)}
    <button className="outline" type="button" disabled={!sources.redistribute}
      onClick={() => { if (sources.redistribute) exportSectorScreen(report, sources, membershipSource) }}>
      Download sector valuation CSV
    </button>
  </section>
}

export function UniverseValuationScreen({ core, membership, membershipSource, effective, known, demo }: {
  core: MarketCore; membership: string; membershipSource: string; effective: string; known: string; demo: boolean
}) {
  const [open, setOpen] = useState(false)
  const [metric, setMetric] = useState<UniverseValuationMetric>('price-earnings')
  const [basis, setBasis] = useState<UniverseValuationBasis>('annual')
  const [applied, setApplied] = useState<Sources>()
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const sources = applied?.membership === membership ? applied : undefined
  const query = useMemo(() => ({ effectiveAt: effective, knownAt: known, metric, basis }), [effective, known, metric, basis])
  const result = useMemo(() => {
    if (!open || !sources) return null
    try {
      const { links, filings, caps, sectors } = sources
      if (!sectors) return { report: core.universeValuationScreen(membership, links.csv, filings.csv, caps.csv, query) }
      const sectorReport = core.sectorValuationScreen(membership, links.csv, filings.csv, caps.csv, sectors.csv, query)
      const rows = sectorReport.groups.flatMap(group => group.listings.map(row => row.ranking))
      rows.sort((a, b) => (a.rank ?? Number.MAX_SAFE_INTEGER) - (b.rank ?? Number.MAX_SAFE_INTEGER)
        || (a.listingId < b.listingId ? -1 : a.listingId === b.listingId ? 0 : 1))
      const { groups: _groups, memberCount: _members, coveredCount: _covered, ...summary } = sectorReport
      return { report: { ...summary, rows }, sectorReport }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not rank universe valuation.' }
    }
  }, [core, membership, open, query, sources])
  const report = result?.report

  function loadDemo(grouped = false) {
    setError('')
    setApplied({ membership, links: { csv: demoLinks, name: 'Synthetic listing issuer reports' },
      filings: { csv: demoFilings, name: 'Synthetic filing vintages' },
      caps: { csv: demoCaps, name: 'Synthetic capitalization observations' },
      sectors: grouped ? { csv: demoSectors, name: 'Synthetic sector classifications' } : undefined,
      redistribute: true })
  }

  async function apply(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const data = new FormData(event.currentTarget)
    setBusy(true)
    setError('')
    try {
      if (!data.has('authorized')) throw new Error('Confirm permission to display and analyze these sources.')
      const sectorFile = data.get('sectors')
      const [links, filings, caps, sectors] = await Promise.all([
        readSource(data.get('links'), 'Issuer links'), readSource(data.get('filings'), 'Financial filings'),
        readSource(data.get('caps'), 'Capitalization'),
        sectorFile instanceof File && sectorFile.name ? readSource(sectorFile, 'Sector classifications') : undefined,
      ])
      if (sectors) core.sectorValuationScreen(membership, links.csv, filings.csv, caps.csv, sectors.csv, query)
      else core.universeValuationScreen(membership, links.csv, filings.csv, caps.csv, query)
      setApplied({ membership, links, filings, caps, sectors, redistribute: data.has('redistribute') })
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not apply valuation sources.')
    } finally {
      setBusy(false)
    }
  }

  return <details className="research-details" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>Valuation ranking</summary>
    {open && <section aria-label="Universe valuation screen">
      {demo && <div className="replay-controls">
        <button className="outline" type="button" onClick={() => loadDemo()} disabled={busy}>Load universe valuation demo</button>
        <button className="outline" type="button" onClick={() => loadDemo(true)} disabled={busy}>Load sector valuation demo</button>
      </div>}
      <form className="universe-query" onSubmit={apply}>
        <label>Listing issuer links CSV <input name="links" required type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label>Universe valuation filings CSV <input name="filings" required type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label>Universe capitalization CSV <input name="caps" required type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label>Valuation sector classifications CSV (optional) <input name="sectors" type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label><input name="authorized" required type="checkbox" disabled={busy} /> I may display and analyze the valuation sources, including any sector classifications.</label>
        <label><input name="redistribute" type="checkbox" disabled={busy} /> I may redistribute valuation evidence from all selected sources and membership.</label>
        <button className="outline" disabled={busy}>Apply valuation sources</button>
      </form>
      {sources && <div className="replay-controls">
        <label>Valuation metric <select value={metric} onChange={event => setMetric(event.target.value as UniverseValuationMetric)}>
          {Object.entries(metrics).map(([key, label]) => <option key={key} value={key}>{label}</option>)}
        </select></label>
        <label>Universe valuation basis <select value={basis} onChange={event => setBasis(event.target.value === 'trailing' ? 'trailing' : 'annual')}>
          <option value="annual">Annual filing</option><option value="trailing">Trailing twelve months</option>
        </select></label>
      </div>}
      {(error || result?.error) && <p className="warning" role="alert">{error || result?.error}</p>}
      {report && sources && <>
        {report.rows.length === 0 ? <p role="status">No members at these cutoffs.</p> :
          <div className="replay-table-scroll">
            <table className="universe-table" aria-label="Universe valuation rankings">
              <thead><tr>{['Rank', 'Listing', 'Issuer', metrics[metric], 'Filing evidence', 'Capitalization evidence'].map(label =>
                <th scope="col" key={label}>{label}</th>)}</tr></thead>
              <tbody>{report.rows.map(row => <tr key={row.listingId}>
                <td>{row.rank ?? 'Unranked'}</td><th scope="row">{row.listingId}</th>
                <td>{row.issuerLink ? <>{row.issuerLink.issuerId ?? 'Link withdrawn'}<br />
                  <small>Known {utc(row.issuerLink.observedAt)}</small></> : '—'}</td>
                <td>{row.multipleTicks === null ? statuses[row.status] : fixed(row.multipleTicks, 6) + '×'}</td>
                <td>{row.filings.length ? row.filings.map(filing => <div key={filing.sourceId + '/' + filing.fiscalEnd}>
                  {filing.sourceId}<br /><small>Known {utc(filing.observedAt)}</small>
                </div>) : '—'}</td>
                <td>{row.marketCap ? <>{row.marketCap.sourceId} · {row.marketCap.currency}<br />
                  <small>Known {utc(row.marketCap.observedAt)}</small></> : '—'}</td>
              </tr>)}</tbody>
            </table>
          </div>}
        <button className="outline" type="button" disabled={!sources.redistribute}
          onClick={() => { if (sources.redistribute) exportScreen(report, sources, membershipSource) }}>
          Download valuation rankings CSV
        </button>
        {result?.sectorReport && <SectorValuation report={result.sectorReport} sources={sources} membershipSource={membershipSource} />}
      </>}
    </section>}
  </details>
}
