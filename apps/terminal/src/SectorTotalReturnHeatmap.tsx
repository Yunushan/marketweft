import { useMemo, useState } from 'react'
import type { CSSProperties, FormEvent } from 'react'
import type { GrossSectorHeatmap, MarketCore, NetSectorHeatmap, ScreenPrice, UniverseTotalReturnQuery } from './market-core'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import { utc } from './workspace'
import { SectorBreadth } from './SectorBreadth'
import { SectorTotalReturnComparison } from './SectorTotalReturnComparison'
import type { SectorComparisonSources, SectorReturnProvenance } from './SectorTotalReturnComparison'
import { sectorTone, sectorIntensity } from './SectorHeatmap'
import { universeReturnStatuses } from './universe-return-evidence'
import demoSectors from '../../../crates/core/tests/fixtures/synthetic-universe-sectors.csv?raw'

const percent = (value: bigint | null) => value === null ? '—' : fixed(value, 6) + '%'
const weight = (value: number | null) => value === null ? 'Missing' : fixed(BigInt(value), 4) + '%'
const close = (price: ScreenPrice | null) => price ? fixed(price.ticks, 6) + ' · ' + utc(price.observedAt) : '—'

function exportNetSectorHeatmap(map: GrossSectorHeatmap | NetSectorHeatmap, query: UniverseTotalReturnQuery,
  sectorSource: string, provenance: SectorReturnProvenance) {
  const columns = [
    'scope', 'baseline_at', 'effective_at', 'known_at', 'currency', 'sector', 'listing_id', 'instrument',
    'known_weight_units', 'covered_weight_units', 'reported_weight_units', 'contribution_ticks',
    'weighted_net_return_ticks', 'advancing', 'declining', 'unchanged', 'missing', 'net_advances', 'rank',
    'status', 'missing_close_at', 'missing_withholding_at', 'linked_index_ticks', 'net_return_ticks',
    'membership_change_id', 'membership_effective_at', 'membership_observed_at', 'classification_effective_at',
    'classification_observed_at', 'baseline_close_ticks', 'baseline_report_at', 'target_close_ticks',
    'target_report_at', 'split_count', 'dividend_count', 'latest_split_report_at', 'latest_dividend_report_at',
    'membership_source', 'price_source', 'sector_source', 'calendar_source', 'split_source', 'dividend_source', 'missing_close_withdrawn_at',
  ] as const
  type Fields = Partial<Record<typeof columns[number], string | number | bigint | null>>
  const time = (value: number | null | undefined) => value == null ? null : utc(value)
  const common: Fields = {
    baseline_at: query.baselineAt, effective_at: query.effectiveAt, known_at: query.knownAt, currency: query.currency,
    membership_source: provenance.membership, price_source: provenance.prices, sector_source: sectorSource,
    calendar_source: provenance.calendar, split_source: provenance.splits, dividend_source: provenance.dividends,
  }
  const totals = (item: Pick<GrossSectorHeatmap, 'knownWeight' | 'coveredWeight' | 'contribution' | 'breadth'>): Fields => ({
    known_weight_units: item.knownWeight, covered_weight_units: item.coveredWeight, contribution_ticks: item.contribution,
    advancing: item.breadth.advancing, declining: item.breadth.declining, unchanged: item.breadth.unchanged,
    missing: item.breadth.missing, net_advances: item.breadth.netAdvances,
  })
  const includeWithdrawal = map.groups.some(group => group.listings.some(({ ranking }) => ranking.missingCloseWithdrawnAt !== undefined))
  const outputColumns = includeWithdrawal ? columns : columns.filter(column => column !== 'missing_close_withdrawn_at')
  const rows = [outputColumns.join(',')]
  const append = (fields: Fields) => {
    const row = { ...common, ...fields }
    rows.push(outputColumns.map(key => {
      const value = row[key]
      return value == null ? '' : typeof value === 'string' ? quoteText(value) : String(value)
    }).join(','))
  }
  append({ scope: 'universe', ...totals(map) })
  for (const group of map.groups) {
    append({ scope: 'sector', sector: group.sector, ...totals(group), weighted_net_return_ticks: group.weightedReturn })
    for (const { ranking, weight, effectiveAt, observedAt, contribution } of group.listings) {
      const { window, baseline, current } = ranking
      append({
        scope: 'listing', sector: group.sector, listing_id: ranking.listingId, instrument: ranking.instrument,
        reported_weight_units: weight, contribution_ticks: contribution, rank: ranking.rank, status: ranking.status,
        missing_close_at: time(ranking.missingCloseAt),
        missing_close_withdrawn_at: time(ranking.missingCloseWithdrawnAt),
        missing_withholding_at: time('missingWithholdingAt' in ranking ? ranking.missingWithholdingAt : null),
        linked_index_ticks: window?.indexTicks, net_return_ticks: window?.percentTicks,
        membership_change_id: ranking.changeId, membership_effective_at: utc(ranking.membershipEffectiveAt),
        membership_observed_at: utc(ranking.membershipObservedAt),
        classification_effective_at: time(effectiveAt), classification_observed_at: time(observedAt),
        baseline_close_ticks: baseline?.ticks, baseline_report_at: time(baseline?.observedAt),
        target_close_ticks: current?.ticks, target_report_at: time(current?.observedAt),
        split_count: window?.splitCount, dividend_count: window?.dividendCount,
        latest_split_report_at: time(window?.splitReportAt), latest_dividend_report_at: time(window?.dividendReportAt),
      })
    }
  }
  downloadFile('net-sector-heatmap.csv', new Blob([rows.join('\r\n') + '\r\n'], { type: 'text/csv;charset=utf-8' }))
}

export function SectorTotalReturnHeatmap({ core, membership, prices, query, demo, active, provenance }: {
  core: MarketCore
  membership: string
  prices: string
  query: UniverseTotalReturnQuery
  demo: boolean
  active: boolean
  provenance: SectorReturnProvenance
}) {
  const [open, setOpen] = useState(false)
  const [net, setNet] = useState(false)
  const basis = net ? 'net' : 'gross'
  const heading = net ? 'Net total-return sector heatmap' : 'Gross total-return sector heatmap'
  const evaluate = net ? core.sectorNetTotalReturnHeatmap : core.sectorTotalReturnHeatmap
  const [source, setSource] = useState<{ csv: string; name: string; redistribute: boolean }>()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const result = useMemo(() => {
    if (!active || !open || !source) return null
    try {
      return { map: evaluate(membership, prices, source.csv, query) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not build the sector heatmap.' }
    }
  }, [active, evaluate, membership, open, prices, query, source])

  const { baselineAt, currency, calendarCsv, splitsCsv, dividendsCsv } = query
  const comparisonSources = useMemo<SectorComparisonSources | undefined>(() => source && ({
    membership, prices, sectors: source.csv, sectorName: source.name,
    redistributeSectors: source.redistribute, provenance,
    query: { baselineAt, currency, calendarCsv, splitsCsv, dividendsCsv },
  }), [baselineAt, calendarCsv, currency, dividendsCsv, membership, prices, provenance, source, splitsCsv])

  function apply(csv: string, name: string, redistribute: boolean) {
    evaluate(membership, prices, csv, query)
    setSource({ csv, name, redistribute })
  }

  async function upload(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const fields = new FormData(event.currentTarget)
    setBusy(true)
    setError('')
    try {
      const file = fields.get('sectors')
      if (!(file instanceof File) || !file.size || file.size > 1024 * 1024) {
        throw new Error('Supply a nonempty sector CSV of at most 1 MiB.')
      }
      if (!fields.has('authorized')) throw new Error('Confirm permission to display and analyze the sector reports.')
      const csv = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer())
      apply(csv, file.name, fields.has('redistribute'))
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not load the sector reports.')
    } finally {
      setBusy(false)
    }
  }

  const map = result?.map
  const missingWeights = map?.groups.reduce(
    (count, group) => count + group.listings.filter(listing => listing.weight === null).length, 0,
  )
  return <details className="replay-panel" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>{heading}</summary>
    {open && <section aria-label={heading}>
      <label>Sector return basis <select value={basis} onChange={event => setNet(event.target.value === 'net')}>
        <option value="gross">Gross total return</option><option value="net">Net total return</option>
      </select></label>
      {demo && <button className="outline" type="button" disabled={busy} onClick={() => {
        setError('')
        try {
          apply(demoSectors, 'Synthetic sector and weight reports', true)
        } catch (cause) {
          setError(cause instanceof Error ? cause.message : 'Could not load demo sector reports.')
        }
      }}>Load demo total-return sectors</button>}
      <form className="universe-query" onSubmit={upload}>
        <label>Total-return sector and weight CSV <input name="sectors" type="file" accept=".csv,text/csv" required disabled={busy} /></label>
        <label><input name="authorized" type="checkbox" required disabled={busy} /> I may display and analyze these sector reports.</label>
        <label><input name="redistribute" type="checkbox" disabled={busy} /> I may redistribute evidence from these sector reports.</label>
        <button className="outline" disabled={busy}>Apply total-return sector reports</button>
      </form>
      {(error || result?.error) && <p className="warning" role="alert">{error || result?.error}</p>}
      {map && <>
        <p>{source?.name}</p>
        {net && source && <button className="outline" type="button" disabled={!provenance.redistribute || !source.redistribute}
          onClick={() => {
            if (provenance.redistribute && source.redistribute) exportNetSectorHeatmap(map, query, source.name, provenance)
          }}>Download net sector heatmap CSV</button>}
        <p className="heatmap-totals" role="status">
          <span>Known weight <strong>{weight(map.knownWeight)}</strong></span>
          <span>Covered weight <strong>{weight(map.coveredWeight)}</strong></span>
          <span>Listings missing weight <strong>{missingWeights}</strong></span>
          <span>Observed contribution <strong>{percent(map.contribution)}</strong></span>
          <SectorBreadth {...map.breadth} />
        </p>
        {map.groups.length === 0 && <p>No members at these cutoffs.</p>}
        {map.groups.map(group => <section className="sector-group" key={group.sector ?? ''} aria-label={group.sector ?? 'Unclassified'}>
          <header className="sector-group-heading">
            <h4>{group.sector ?? 'Unclassified'}</h4>
            <p>{weight(group.coveredWeight)} of {weight(group.knownWeight)} weight covered</p>
            <p>Weighted {basis} total return <strong>{percent(group.weightedReturn)}</strong></p>
            <p>Contribution <strong>{percent(group.contribution)}</strong></p>
            <p><SectorBreadth {...group.breadth} /></p>
          </header>
          <ul className="sector-tiles">
            {group.listings.map(({ ranking, weight: reportedWeight, effectiveAt, observedAt, contribution }) => {
              const value = ranking.window?.percentTicks ?? null
              const gap = ranking.missingCloseAt ?? ('missingWithholdingAt' in ranking ? ranking.missingWithholdingAt : null)
              return <li key={ranking.listingId} className="sector-tile" data-return={sectorTone(value)}
                style={{ '--tile-weight': reportedWeight ?? 0, '--tile-intensity': sectorIntensity(value, 10_000_000n) } as CSSProperties}>
                <details>
                  <summary>
                    <strong>{ranking.instrument}</strong>
                    <span>{value === null ? 'Return unavailable' : percent(value) + ' ' + basis + ' return'}</span>
                    <span>{ranking.listingId} · {weight(reportedWeight)} weight</span>
                  </summary>
                  <dl>
                    <div><dt>Screen rank</dt><dd>{ranking.rank ?? 'Unranked'}</dd></div>
                    <div><dt>Contribution</dt><dd>{percent(contribution)}</dd></div>
                    <div><dt>Coverage</dt><dd>{universeReturnStatuses[ranking.status]}{gap !== null && ' · ' + utc(gap)}
                      {ranking.missingCloseWithdrawnAt !== undefined && ' · Withdrawn ' + utc(ranking.missingCloseWithdrawnAt)}
                    </dd></div>
                    <div><dt>Baseline close and report</dt><dd>{close(ranking.baseline)}</dd></div>
                    <div><dt>Target close and report</dt><dd>{close(ranking.current)}</dd></div>
                    {ranking.window && <>
                      <div><dt>Linked index</dt><dd>{fixed(ranking.window.indexTicks, 12)}</dd></div>
                      <div><dt>Applied splits</dt><dd>{ranking.window.splitCount}{ranking.window.splitReportAt !== null && ' · ' + utc(ranking.window.splitReportAt)}</dd></div>
                      <div><dt>Applied dividends</dt><dd>{ranking.window.dividendCount}{ranking.window.dividendReportAt !== null && ' · ' + utc(ranking.window.dividendReportAt)}</dd></div>
                    </>}
                    {effectiveAt !== null && observedAt !== null && <>
                      <div><dt>Classification effective</dt><dd>{utc(effectiveAt)}</dd></div>
                      <div><dt>Classification known</dt><dd>{utc(observedAt)}</dd></div>
                    </>}
                  </dl>
                </details>
              </li>
            })}
          </ul>
        </section>)}
      </>}
      {active && comparisonSources && <SectorTotalReturnComparison key={basis} core={core} sources={comparisonSources}
        current={{ effective: query.effectiveAt, known: query.knownAt }} basis={basis} />}
    </section>}
  </details>
}
