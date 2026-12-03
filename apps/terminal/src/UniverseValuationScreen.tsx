import { useMemo, useState } from 'react'
import type { FormEvent } from 'react'
import type {
  MarketCore, UniverseValuationBasis, UniverseValuationMetric, UniverseValuationReport, UniverseValuationRow,
} from './market-core'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import { utc } from './workspace'
import demoLinks from '../../../crates/core/tests/fixtures/synthetic-universe-valuation-links.csv?raw'
import demoFilings from '../../../crates/core/tests/fixtures/synthetic-universe-valuation-filings.csv?raw'
import demoCaps from '../../../crates/core/tests/fixtures/synthetic-universe-valuation-market-caps.csv?raw'

type Source = { csv: string; name: string }
type Sources = { membership: string; links: Source; filings: Source; caps: Source; redistribute: boolean }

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

function exportScreen(report: UniverseValuationReport, sources: Sources, membershipSource: string) {
  const header = ['universe_id', 'effective_at', 'known_at', 'metric', 'basis', 'listing_id', 'instrument',
    'membership_change_id', 'membership_effective_at', 'membership_observed_at', 'issuer_id',
    'issuer_link_effective_at', 'issuer_link_observed_at', 'rank', 'status', 'multiple_ticks',
    'denominator_ticks', 'cap_report_id', 'cap_effective_at', 'cap_observed_at', 'cap_currency', 'cap_ticks',
    'filing_ids', 'filing_fiscal_ends', 'filing_published_at', 'filing_observed_at', 'filing_currencies',
    'membership_source', 'issuer_link_source', 'filing_source', 'capitalization_source']
  const names = [membershipSource, sources.links.name, sources.filings.name, sources.caps.name].map(quoteText)
  const rows = report.rows.map(row => {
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
    ].join(',')
  })
  downloadFile('universe-valuation-ranks.csv', new Blob([[header.join(','), ...rows].join('\r\n') + '\r\n'],
    { type: 'text/csv;charset=utf-8' }))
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
      return { report: core.universeValuationScreen(membership, sources.links.csv, sources.filings.csv, sources.caps.csv, query) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not rank universe valuation.' }
    }
  }, [core, membership, open, query, sources])
  const report = result?.report

  function loadDemo() {
    setError('')
    setApplied({ membership, links: { csv: demoLinks, name: 'Synthetic listing issuer reports' },
      filings: { csv: demoFilings, name: 'Synthetic filing vintages' },
      caps: { csv: demoCaps, name: 'Synthetic capitalization observations' }, redistribute: true })
  }

  async function apply(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const data = new FormData(event.currentTarget)
    setBusy(true)
    setError('')
    try {
      if (!data.has('authorized')) throw new Error('Confirm permission to display and analyze these sources.')
      const [links, filings, caps] = await Promise.all([
        readSource(data.get('links'), 'Issuer links'), readSource(data.get('filings'), 'Financial filings'),
        readSource(data.get('caps'), 'Capitalization'),
      ])
      core.universeValuationScreen(membership, links.csv, filings.csv, caps.csv, query)
      setApplied({ membership, links, filings, caps, redistribute: data.has('redistribute') })
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not apply valuation sources.')
    } finally {
      setBusy(false)
    }
  }

  return <details className="research-details" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>Valuation ranking</summary>
    {open && <section aria-label="Universe valuation screen">
      {demo && <button className="outline" type="button" onClick={loadDemo} disabled={busy}>Load universe valuation demo</button>}
      <form className="universe-query" onSubmit={apply}>
        <label>Listing issuer links CSV <input name="links" required type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label>Universe valuation filings CSV <input name="filings" required type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label>Universe capitalization CSV <input name="caps" required type="file" accept=".csv,text/csv" disabled={busy} /></label>
        <label><input name="authorized" required type="checkbox" disabled={busy} /> I may display and analyze the issuer links, filings and capitalization.</label>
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
      </>}
    </section>}
  </details>
}
