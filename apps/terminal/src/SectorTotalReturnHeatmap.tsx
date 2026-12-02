import { useMemo, useState } from 'react'
import type { CSSProperties, FormEvent } from 'react'
import type { MarketCore, ScreenPrice, UniverseTotalReturnQuery } from './market-core'
import { fixed } from './fixed-point'
import { utc } from './workspace'
import { SectorBreadth } from './SectorBreadth'
import { SectorTotalReturnComparison } from './SectorTotalReturnComparison'
import type { GrossSectorComparisonSources, GrossSectorProvenance } from './SectorTotalReturnComparison'
import { sectorTone, sectorIntensity } from './SectorHeatmap'
import { universeReturnStatuses } from './universe-return-evidence'
import demoSectors from '../../../crates/core/tests/fixtures/synthetic-universe-sectors.csv?raw'

const percent = (value: bigint | null) => value === null ? '—' : fixed(value, 6) + '%'
const weight = (value: number | null) => value === null ? 'Missing' : fixed(BigInt(value), 4) + '%'
const close = (price: ScreenPrice | null) => price ? fixed(price.ticks, 6) + ' · ' + utc(price.observedAt) : '—'

export function SectorTotalReturnHeatmap({ core, membership, prices, query, demo, active, provenance }: {
  core: MarketCore
  membership: string
  prices: string
  query: UniverseTotalReturnQuery
  demo: boolean
  active: boolean
  provenance: GrossSectorProvenance
}) {
  const [open, setOpen] = useState(false)
  const [source, setSource] = useState<{ csv: string; name: string; redistribute: boolean }>()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const result = useMemo(() => {
    if (!active || !open || !source) return null
    try {
      return { map: core.sectorTotalReturnHeatmap(membership, prices, source.csv, query) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not build the sector heatmap.' }
    }
  }, [active, core, membership, open, prices, query, source])

  const { baselineAt, currency, calendarCsv, splitsCsv, dividendsCsv } = query
  const comparisonSources = useMemo<GrossSectorComparisonSources | undefined>(() => source && ({
    membership, prices, sectors: source.csv, sectorName: source.name,
    redistributeSectors: source.redistribute, provenance,
    query: { baselineAt, currency, calendarCsv, splitsCsv, dividendsCsv },
  }), [baselineAt, calendarCsv, currency, dividendsCsv, membership, prices, provenance, source, splitsCsv])

  function apply(csv: string, name: string, redistribute: boolean) {
    core.sectorTotalReturnHeatmap(membership, prices, csv, query)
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
    <summary>Gross total-return sector heatmap</summary>
    {open && <section aria-label="Gross total-return sector heatmap">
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
            <p>Weighted gross total return <strong>{percent(group.weightedReturn)}</strong></p>
            <p>Contribution <strong>{percent(group.contribution)}</strong></p>
            <p><SectorBreadth {...group.breadth} /></p>
          </header>
          <ul className="sector-tiles">
            {group.listings.map(({ ranking, weight: reportedWeight, effectiveAt, observedAt, contribution }) => {
              const value = ranking.window?.percentTicks ?? null
              return <li key={ranking.listingId} className="sector-tile" data-return={sectorTone(value)}
                style={{ '--tile-weight': reportedWeight ?? 0, '--tile-intensity': sectorIntensity(value, 10_000_000n) } as CSSProperties}>
                <details>
                  <summary>
                    <strong>{ranking.instrument}</strong>
                    <span>{value === null ? 'Return unavailable' : percent(value) + ' gross return'}</span>
                    <span>{ranking.listingId} · {weight(reportedWeight)} weight</span>
                  </summary>
                  <dl>
                    <div><dt>Screen rank</dt><dd>{ranking.rank ?? 'Unranked'}</dd></div>
                    <div><dt>Contribution</dt><dd>{percent(contribution)}</dd></div>
                    <div><dt>Coverage</dt><dd>{universeReturnStatuses[ranking.status]}{ranking.missingCloseAt !== null && ' · ' + utc(ranking.missingCloseAt)}</dd></div>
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
      {active && comparisonSources && <SectorTotalReturnComparison core={core} sources={comparisonSources}
        current={{ effective: query.effectiveAt, known: query.knownAt }} />}
    </section>}
  </details>
}
