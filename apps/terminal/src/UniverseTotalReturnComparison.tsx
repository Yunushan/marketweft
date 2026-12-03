import { useState } from 'react'
import type { FormEvent } from 'react'
import type {
  MarketCore, ScreenCutoff, ScreenPrice, UniverseNetTotalReturnRow, UniverseReturnComparisonLeg,
  UniverseReturnComparisonQuery, UniverseReturnComparisonRow, UniverseTotalReturnRow,
} from './market-core'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import type { SectorReturnProvenance } from './SectorTotalReturnComparison'
import { universeReturnStatuses } from './universe-return-evidence'
import { utc } from './workspace'

type ReturnRow = UniverseTotalReturnRow | UniverseNetTotalReturnRow
type Leg = UniverseReturnComparisonLeg<ReturnRow>
type Side = 'before' | 'after'
type Basis = 'gross' | 'net'
type Cutoffs = Record<Side, ScreenCutoff>
type Sources = { membership: string; prices: string; query: UniverseReturnComparisonQuery; provenance: SectorReturnProvenance }
type Comparison = { sources: Sources; basis: Basis; cutoffs: Cutoffs; rows: UniverseReturnComparisonRow<ReturnRow>[] }

const sides = ['before', 'after'] as const
const clocks = ['effective', 'known'] as const
const stateLabels = { member: 'Member', removed: 'Removed', delisted: 'Delisted' }
const time = (value: number | null | undefined) => value == null ? '' : utc(value)
const price = (value: ScreenPrice | null | undefined) => value ? [fixed(value.ticks, 6), utc(value.observedAt)] : ['', '']
const withholding = (row: ReturnRow) => 'missingWithholdingAt' in row ? row.missingWithholdingAt : null

function transition(before: Leg, after: Leg) {
  if (!before.ranking) return 'Added'
  if (after.ranking) return 'Retained'
  return after.membership?.state === 'delisted' ? 'Delisted' : 'Removed'
}

function RankEvidence({ leg }: { leg: Leg }) {
  const ranked = leg.ranking
  if (!ranked) return leg.membership ? stateLabels[leg.membership.state] : 'Out of universe'
  const gap = ranked.missingCloseAt ?? withholding(ranked)
  return <>
    {ranked.rank === null ? 'Unranked' : 'Rank ' + ranked.rank}
    {ranked.window && <> · {fixed(ranked.window.percentTicks, 6)}%</>}
    {ranked.status !== 'complete' && <><br />{universeReturnStatuses[ranked.status]}{gap !== null && ' · ' + utc(gap)}</>}
    {ranked.missingCloseWithdrawnAt !== undefined && <><br />Withdrawn {utc(ranked.missingCloseWithdrawnAt)}</>}
  </>
}

function exportComparison({ basis, cutoffs, rows, sources: { query, provenance } }: Comparison) {
  const header = [
    'listing_id', 'instrument', 'side', 'transition', 'basis', 'currency', 'baseline_at', 'effective_at', 'known_at',
    'rank_move', 'return_change_ticks', 'membership_state', 'membership_change_id', 'membership_effective_at',
    'membership_observed_at', 'rank', 'status', 'return_ticks', 'linked_index_ticks', 'missing_close_at',
    'missing_close_withdrawn_at', 'missing_withholding_at', 'baseline_close', 'baseline_report_at', 'target_close',
    'target_report_at', 'split_count', 'dividend_count', 'latest_split_report_at', 'latest_dividend_report_at',
    'membership_source', 'price_source', 'calendar_source', 'split_source', 'dividend_source',
  ]
  const sourceNames = [provenance.membership, provenance.prices, provenance.calendar, provenance.splits, provenance.dividends].map(quoteText)
  const lines = rows.flatMap(row => sides.map(side => {
    const { ranking, membership } = row[side]
    const window = ranking?.window
    return [
      quoteText(row.listingId), quoteText(row.instrument), side, transition(row.before, row.after).toLowerCase(),
      basis, query.currency, query.baselineAt, cutoffs[side].effective, cutoffs[side].known,
      row.rankMove ?? '', row.returnChangeTicks ?? '', membership?.state ?? '', quoteText(membership?.changeId ?? ''),
      time(membership?.effectiveAt), time(membership?.observedAt), ranking?.rank ?? '', ranking?.status ?? '',
      window?.percentTicks ?? '', window?.indexTicks ?? '', time(ranking?.missingCloseAt), time(ranking?.missingCloseWithdrawnAt),
      time(ranking ? withholding(ranking) : null), ...price(ranking?.baseline), ...price(ranking?.current),
      window?.splitCount ?? '', window?.dividendCount ?? '', time(window?.splitReportAt), time(window?.dividendReportAt),
      ...sourceNames,
    ].join(',')
  }))
  downloadFile('universe-' + basis + '-total-return-comparison.csv', new Blob([
    [header.join(','), ...lines].join('\r\n') + '\r\n',
  ], { type: 'text/csv;charset=utf-8' }))
}

export function UniverseTotalReturnComparison({ core, sources, current }: {
  core: MarketCore; sources: Sources; current: ScreenCutoff
}) {
  const [draft, setDraft] = useState<Cutoffs>(() => ({ before: current, after: current }))
  const [basis, setBasis] = useState<Basis>('gross')
  const [result, setResult] = useState<Comparison | null>(null)
  const [error, setError] = useState('')
  const report = result?.sources === sources && result.basis === basis ? result : null

  function compare(event: FormEvent) {
    event.preventDefault()
    const cutoffs = {
      before: { effective: draft.before.effective.trim(), known: draft.before.known.trim() },
      after: { effective: draft.after.effective.trim(), known: draft.after.known.trim() },
    }
    try {
      const { membership, prices, query } = sources
      const rows = basis === 'gross'
        ? core.compareUniverseTotalReturnRanks(membership, prices, query, cutoffs.before, cutoffs.after)
        : core.compareUniverseNetTotalReturnRanks(membership, prices, query, cutoffs.before, cutoffs.after)
      setResult({ sources, basis, cutoffs, rows })
      setError('')
    } catch (cause) {
      setResult(null)
      setError(cause instanceof Error ? cause.message : 'Could not compare the total-return rankings.')
    }
  }

  return <details className="research-details">
    <summary>Compare total-return ranks at two cutoffs</summary>
    <section aria-label="Total-return rank comparison">
      <form className="universe-query" onSubmit={compare}>
        <label>Rank comparison return basis
          <select value={basis} onChange={event => { setBasis(event.target.value === 'net' ? 'net' : 'gross'); setError('') }}>
            <option value="gross">Gross total return</option>
            <option value="net">Net total return</option>
          </select>
        </label>
        {sides.map(side => {
          const label = side === 'before' ? 'Before' : 'After'
          return <fieldset key={side}>
            <legend>{label}</legend>
            {clocks.map(clock => <label key={clock}>{label} {clock} (UTC)
              <input required value={draft[side][clock]} spellCheck={false} autoComplete="off"
                onChange={event => setDraft({ ...draft, [side]: { ...draft[side], [clock]: event.target.value } })} />
            </label>)}
            <button className="outline" type="button" onClick={() => setDraft({ ...draft, [side]: current })}>
              Use current as {side}
            </button>
          </fieldset>
        })}
        <button className="outline">Compare total-return ranks</button>
      </form>
      {error && <p className="warning" role="alert">{error}</p>}
      {result && !report && <p role="status">Sources or return basis changed. Run the comparison again.</p>}
      {report && <>
        <p>Baseline {report.sources.query.baselineAt}</p>
        <p>Before {report.cutoffs.before.effective} · Known {report.cutoffs.before.known}</p>
        <p>After {report.cutoffs.after.effective} · Known {report.cutoffs.after.known}</p>
        {report.rows.length ? <div className="replay-table-scroll">
          <table className="universe-table" aria-label="Universe total-return rank comparison">
            <thead><tr>{['Listing', 'Instrument', 'Transition', 'Before', 'After', 'Places gained', 'Return change'].map(label =>
              <th scope="col" key={label}>{label}</th>)}</tr></thead>
            <tbody>{report.rows.map(row => <tr key={row.listingId}>
              <th scope="row">{row.listingId}</th><td>{row.instrument}</td>
              <td>{transition(row.before, row.after)}</td>
              <td><RankEvidence leg={row.before} /></td><td><RankEvidence leg={row.after} /></td>
              <td>{row.rankMove === null ? '—' : (row.rankMove > 0 ? '+' : '') + row.rankMove}</td>
              <td>{row.returnChangeTicks === null ? '—' :
                (row.returnChangeTicks > 0n ? '+' : '') + fixed(row.returnChangeTicks, 6) + ' pp'}</td>
            </tr>)}</tbody>
          </table>
        </div> : <p role="status">No members at either cutoff.</p>}
        <button className="outline" type="button" disabled={!sources.provenance.redistribute}
          onClick={() => { if (sources.provenance.redistribute) exportComparison(report) }}>Download total-return comparison CSV</button>
      </>}
    </section>
  </details>
}
