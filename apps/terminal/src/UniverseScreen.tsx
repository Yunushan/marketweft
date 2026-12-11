import { useMemo, useState } from 'react'
import type { FormEvent } from 'react'
import type { MarketCore, ScreenPrice } from './market-core'
import { utc } from './workspace'
import { fixed } from './fixed-point'
import { SectorHeatmap } from './SectorHeatmap'
import { emptyScreen, numericFilters, screenThresholds } from './screen-filters'
import type { ScreenFilters } from './screen-filters'
import demoPrices from '../../../crates/core/tests/fixtures/synthetic-universe-prices.csv?raw'

function PriceCell({ price }: { price: ScreenPrice | null }) {
  return price === null ? 'Missing' : (
    <>
      {fixed(price.ticks, 6)}
      <br />
      <small>Known {utc(price.observedAt)}</small>
    </>
  )
}

export function UniverseScreen({
  core, membership, demo, firstCutoff, effective, known, saved, saving, saveError, save,
}: {
  core: MarketCore
  membership: string
  demo: boolean
  firstCutoff: string
  effective: string
  known: string
  saved?: ScreenFilters
  saving: boolean
  saveError: string
  save: (filters: ScreenFilters) => void
}) {
  const [prices, setPrices] = useState<{ csv: string; source: string } | null>(null)
  const [file, setFile] = useState<File | null>(null)
  const [busy, setBusy] = useState(false)
  const [baseline, setBaseline] = useState(firstCutoff)
  const [draft, setDraft] = useState(firstCutoff)
  const [error, setError] = useState('')
  const [metadata, setMetadata] = useState<{ csv: string; source: string } | null>(null)
  const [filterDraft, setFilterDraft] = useState(saved ?? emptyScreen)
  const [applied, setApplied] = useState(saved ?? emptyScreen)

  const report = useMemo(() => {
    if (!prices) return null
    try {
      return { rows: core.universeScreen(membership, prices.csv, baseline, effective, known) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not rank this universe.' }
    }
  }, [core, prices, membership, baseline, effective, known])
  const sectors = useMemo(() => {
    if (!prices || !metadata) return null
    try {
      return { map: core.sectorHeatmap(membership, prices.csv, metadata.csv, baseline, effective, known) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not build the sector heatmap.' }
    }
  }, [core, prices, metadata, membership, baseline, effective, known])
  const classifications = new Map(sectors?.map?.groups.flatMap(group =>
    group.listings.map(listing => [listing.listingId, group.sector] as const)))
  const sectorChoices = Array.from(new Set([...classifications.values(), filterDraft.sector]))
    .filter((sector): sector is string => Boolean(sector)).sort()
  const thresholds = screenThresholds(applied)
  const rows = report?.rows?.filter(row => {
    const close = row.current?.ticks
    const volume = row.current?.volume
    return (thresholds.min === null || close !== undefined && close >= thresholds.min) &&
      (thresholds.max === null || close !== undefined && close <= thresholds.max) &&
      (thresholds.change === null || row.returnUnits !== null && row.returnUnits >= thresholds.change) &&
      (thresholds.volume === null || volume !== undefined && volume >= thresholds.volume) &&
      (!applied.sector || classifications.get(row.listingId) === applied.sector)
  })

  function applyFilters(remember: boolean) {
    try {
      const next = { ...filterDraft }
      for (const [key] of numericFilters) next[key] = next[key].trim()
      screenThresholds(next)
      setApplied(next)
      setError('')
      if (remember) save(next)
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not apply the screen.')
    }
  }

  function attach(csv: string, source: string) {
    // Validate the complete file even if the current view has no members or a later baseline.
    core.universeScreen(membership, csv, effective, effective, known)
    setPrices({ csv, source })
    setError('')
  }

  function loadDemo() {
    try {
      attach(demoPrices, 'Synthetic close prices')
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not load demo prices.')
    }
  }

  async function load(event: FormEvent) {
    event.preventDefault()
    if (!file) return
    setBusy(true)
    setError('')
    try {
      if (file.size > 2 * 1024 * 1024) throw new Error('Universe prices CSV exceeds 2 MiB.')
      const csv = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer())
      attach(csv, file.name)
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not load price reports.')
    } finally {
      setBusy(false)
    }
  }

  function setBase(event: FormEvent) {
    event.preventDefault()
    if (!prices) return
    const value = draft.trim()
    try {
      core.universeScreen(membership, prices.csv, value, effective, known)
      setBaseline(value)
      setError('')
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not set the screen baseline.')
    }
  }

  const ranked = rows?.filter((row) => row.rank !== null).length
  return (
    <section className="side-card replay-panel replay-results" aria-labelledby="universe-screen">
      <div className="replay-heading">
        <div>
          <h2 id="universe-screen">Universe screen</h2>
          <p>Rank current members by price return between two exact UTC closes.</p>
        </div>
        {demo && (
          <button className="outline" disabled={busy} onClick={loadDemo}>Load demo prices</button>
        )}
      </div>
      <form className="universe-query" onSubmit={load}>
        <label>
          Universe prices CSV
          <input type="file" accept=".csv,text/csv" disabled={busy}
            onChange={(event) => setFile(event.target.files?.[0] ?? null)} />
        </label>
        <button className="outline" disabled={!file || busy}>Load prices</button>
      </form>
      {prices && (
        <>
          <form className="universe-query" onSubmit={setBase}>
            <label>
              Baseline time (UTC)
              <input required value={draft} spellCheck={false} autoComplete="off"
                onChange={(event) => setDraft(event.target.value)} />
            </label>
            <button className="outline">Set baseline</button>
          </form>
          <form className="universe-query" onSubmit={event => {
            event.preventDefault()
            applyFilters(false)
          }}>
            {numericFilters.map(([key, label]) => (
              <label key={key}>{label}
                <input inputMode="decimal" maxLength={26} value={filterDraft[key]}
                  onChange={event => setFilterDraft({ ...filterDraft, [key]: event.target.value })} />
              </label>
            ))}
            <label>Screen sector
              <select value={filterDraft.sector}
                onChange={event => setFilterDraft({ ...filterDraft, sector: event.target.value })}>
                <option value="">All sectors</option>
                {sectorChoices.map(sector => <option key={sector}>{sector}</option>)}
              </select>
            </label>
            <button className="outline">Apply screen filters</button>
            <button className="outline" type="button" disabled={saving} onClick={() => applyFilters(true)}>Save screen filters</button>
            <button className="outline" type="button" disabled={!saved || saving} onClick={() => {
              if (!saved) return
              setFilterDraft(saved)
              setApplied(saved)
              setError('')
            }}>Run saved screen</button>
          </form>
          {applied.sector && !metadata && <p>Load sector reports to match the saved sector filter.</p>}
          {saving && <p role="status">Saving screen…</p>}
          {rows && (
            <>
              <p role="status">{ranked} ranked · {rows.length - (ranked ?? 0)} unranked</p>
              <p>{prices.source} · Baseline {baseline}</p>
              {rows.length === 0 ? <p>{report?.rows?.length ? 'No listings match the screen filters.' : 'No members at these cutoffs.'}</p> : (
                <div className="replay-table-scroll">
                  <table aria-label="Universe price rankings" className="universe-table">
                    <thead>
                      <tr>
                        <th scope="col">Rank</th>
                        <th scope="col">Listing</th>
                        <th scope="col">Instrument</th>
                        <th scope="col">Price return</th>
                        <th scope="col">Baseline close</th>
                        <th scope="col">Target close</th>
                        <th scope="col">Volume</th>
                        <th scope="col">Sector</th>
                      </tr>
                    </thead>
                    <tbody>
                      {rows.map((row) => (
                        <tr key={row.listingId}>
                          <td>{row.rank ?? 'Unranked'}</td>
                          <th scope="row">{row.listingId}</th>
                          <td>{row.instrument}</td>
                          <td>{row.returnUnits === null ? '—' : fixed(row.returnUnits, 4) + '%'}</td>
                          <td><PriceCell price={row.baseline} /></td>
                          <td><PriceCell price={row.current} /></td>
                          <td>{row.current?.volume === undefined ? '—' : fixed(row.current.volume, 6)}</td>
                          <td>{classifications.get(row.listingId) ?? '—'}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </>
          )}
        </>
      )}
      {(report?.error || error || saveError) && (
        <p className="warning" role="alert">{report?.error || error || saveError}</p>
      )}
      {prices && <SectorHeatmap source={metadata?.source} result={sectors} demo={demo} attach={(csv, source) => {
        core.sectorHeatmap(membership, prices.csv, csv, effective, effective, known)
        setMetadata({ csv, source })
      }} />}
    </section>
  )
}
