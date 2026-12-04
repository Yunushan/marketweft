import { useMemo, useState } from 'react'
import type { FormEvent } from 'react'
import type { MarketCore, UniverseReturnDecision, UniverseReturnHistoryQuery } from './market-core'
import type { SectorReturnProvenance } from './SectorTotalReturnComparison'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import { utc } from './workspace'

type Settings = Pick<UniverseReturnHistoryQuery, 'fromAt' | 'lookbackSessions' | 'topListings' | 'net'>
type Props = {
  core: MarketCore
  membership: string
  prices: string
  sources: Omit<UniverseReturnHistoryQuery, keyof Settings | 'throughAt' | 'knownAt'>
  provenance: SectorReturnProvenance
  capitalReturnSource?: string
  throughAt: string
  knownAt: string
}

const time = (value: number | null | undefined) => value == null ? '' : utc(value)

function exportHistory(decisions: UniverseReturnDecision[], query: UniverseReturnHistoryQuery,
  provenance: SectorReturnProvenance, capitalReturnSource?: string) {
  const includeCapital = !!query.capitalReturnsCsv
  const header = 'from_utc,through_utc,known_utc,quote_currency,basis,lookback_sessions,top_listings,membership_source,price_source,calendar_source,split_source,dividend_source,baseline_utc,decision_utc,ranked,unranked,listing_id,membership_change_id,membership_effective_utc,membership_observed_utc,rank,total_return_percent,linked_index,baseline_close,baseline_close_observed_utc,target_close,target_close_observed_utc,split_count,dividend_count,split_observed_utc,dividend_observed_utc' + (includeCapital ? ',capital_return_source,capital_return_count,capital_return_report_utc' : '')
  const source = [query.fromAt, query.throughAt, query.knownAt, query.currency, query.net ? 'net' : 'gross',
    query.lookbackSessions, query.topListings, ...[provenance.membership, provenance.prices, provenance.calendar,
      provenance.splits, provenance.dividends].map(quoteText)]
  const lines = decisions.flatMap(decision => {
    const shared = [...source, utc(decision.baselineAt), utc(decision.at), decision.ranked, decision.unranked]
    if (!decision.selected.length) return [[...shared, ...Array<string>(15).fill(''),
      ...(includeCapital ? [quoteText(capitalReturnSource ?? ''), '', ''] : [])].join(',')]
    return decision.selected.map(row => {
      const window = row.window!
      return [...shared, quoteText(row.listingId), quoteText(row.changeId),
        utc(row.membershipEffectiveAt), utc(row.membershipObservedAt), row.rank, fixed(window.percentTicks, 6),
        fixed(window.indexTicks, 12), row.baseline && fixed(row.baseline.ticks, 6), time(row.baseline?.observedAt),
        row.current && fixed(row.current.ticks, 6), time(row.current?.observedAt), window.splitCount, window.dividendCount,
        time(window.splitReportAt), time(window.dividendReportAt),
        ...(includeCapital ? [quoteText(capitalReturnSource ?? ''), window.capitalReturnCount ?? 0, time(window.capitalReturnReportAt)] : [])].join(',')
    })
  })
  downloadFile('universe-total-return-history.csv', new Blob([[header, ...lines].join('\r\n') + '\r\n'],
    { type: 'text/csv;charset=utf-8' }))
}

export function UniverseReturnHistory({ core, membership, prices, sources, provenance, capitalReturnSource, throughAt, knownAt }: Props) {
  const [fromAt, setFromAt] = useState('')
  const [lookback, setLookback] = useState('1')
  const [top, setTop] = useState('5')
  const [net, setNet] = useState(false)
  const [accepted, setAccepted] = useState<Settings>()
  const [selected, setSelected] = useState<number>()
  const result = useMemo(() => {
    if (!accepted) return null
    try {
      const query = { ...sources, ...accepted, throughAt, knownAt, capitalReturnsCsv: accepted.net ? undefined : sources.capitalReturnsCsv }
      return { query, decisions: core.universeTotalReturnHistory(membership, prices, query) }
    } catch (error) {
      return { error: error instanceof Error ? error.message : 'Could not build the ranking history.' }
    }
  }, [accepted, core, membership, prices, sources, throughAt, knownAt])
  const decisions = result?.decisions
  const decision = decisions?.find(row => row.at === selected) ?? decisions?.at(-1)

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    setAccepted({ fromAt: fromAt.trim(), lookbackSessions: Number(lookback), topListings: Number(top), net })
    setSelected(undefined)
  }

  return <details className="research-details">
    <summary>Total-return ranking history</summary>
    <section aria-label="Total-return ranking history">
      <form className="universe-query" onSubmit={submit}>
        <label>First ranking decision (UTC)
          <input value={fromAt} required placeholder="2025-06-02T14:05:00Z" onChange={event => setFromAt(event.target.value)} />
        </label>
        <label>Return lookback (sessions)
          <input type="number" min="1" max="252" required value={lookback} onChange={event => setLookback(event.target.value)} />
        </label>
        <label>Top listings per decision
          <input type="number" min="1" max="64" required value={top} onChange={event => setTop(event.target.value)} />
        </label>
        <label>History return basis
          <select value={net ? 'net' : 'gross'} onChange={event => setNet(event.target.value === 'net')}>
            <option value="gross">Gross</option>
            <option value="net">Reported net</option>
          </select>
        </label>
        <button type="submit" className="outline">Run ranking history</button>
      </form>
      {result?.error && <p role="alert" className="warning">{result.error}</p>}
      {decisions && <p role="status">{decisions.length} ranking {decisions.length === 1 ? 'decision' : 'decisions'}</p>}
      {decisions && decision && result.query && <>
        <label>Ranking decision
          <select value={decision.at} onChange={event => setSelected(Number(event.target.value))}>
            {decisions.map(row => <option key={row.at} value={row.at}>{utc(row.at)}</option>)}
          </select>
        </label>
        <p>Baseline {utc(decision.baselineAt)} · {decision.ranked} ranked · {decision.unranked} unranked</p>
        {!!decision.selected.length && <div className="replay-table-scroll">
          <table className="universe-table" aria-label="Historical total-return selections">
            <thead><tr><th scope="col">Listing</th><th scope="col">Rank</th><th scope="col">Return</th>
              <th scope="col">Latest split observation</th><th scope="col">Latest dividend observation</th>
              {result.query.capitalReturnsCsv && <th scope="col">Latest capital-return observation</th>}</tr></thead>
            <tbody>{decision.selected.map(row => <tr key={row.listingId}>
              <th scope="row">{row.listingId}</th><td>{row.rank}</td><td>{fixed(row.window!.percentTicks, 6)}%</td>
              <td>{time(row.window?.splitReportAt) || '—'}</td><td>{time(row.window?.dividendReportAt) || '—'}</td>
            </tr>)}</tbody>
          </table>
        </div>}
        <button type="button" className="outline" disabled={!provenance.redistribute} onClick={() => {
          if (provenance.redistribute && result.query) exportHistory(decisions, result.query, provenance, capitalReturnSource)
        }}>Download ranking history CSV</button>
      </>}
    </section>
  </details>
}
