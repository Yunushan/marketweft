import { useEffect, useRef, useState } from 'react'
import type { FormEvent } from 'react'
import type { EconomicEvent, MarketCore } from './market-core'
import { fixed } from './fixed-point'
import { utc } from './workspace'
import { Mark } from './Icons'
import demo from '../../../crates/core/tests/fixtures/synthetic-economic-calendar.csv?raw'

const demoTimes = {
  from: '2025-04-03T00:00:00Z', through: '2025-04-03T23:59:59Z', known: '2025-04-03T13:59:00Z',
}
const amount = (n: bigint | null, unit: string) => n === null ? '—' : fixed(n, 6) + (unit === '%' ? '%' : ' ' + unit)

export function EconomicCalendar({ core, close }: { core: MarketCore; close: () => void }) {
  const title = useRef<HTMLHeadingElement>(null)
  useEffect(() => { title.current?.focus() }, [])
  const [source, setSource] = useState<{ csv: string; label: string } | null>(null)
  const [file, setFile] = useState<File | null>(null)
  const [query, setQuery] = useState(demoTimes)
  const [events, setEvents] = useState<EconomicEvent[]>([])
  const [country, setCountry] = useState('')
  const [search, setSearch] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  function run(csv: string, times: typeof demoTimes) {
    setEvents(core.economicCalendar(csv, times.from.trim(), times.through.trim(), times.known.trim()))
    setError('')
  }
  function open(csv: string, label: string, times: typeof demoTimes) {
    run(csv, times)
    setSource({ csv, label })
    setQuery(times)
    setCountry('')
    setSearch('')
  }
  async function upload(event: FormEvent) {
    event.preventDefault()
    if (!file) return
    setBusy(true)
    try {
      if (file.size > 1024 * 1024) throw Error('Calendar CSV exceeds 1 MiB.')
      const csv = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer())
      const now = utc(Math.floor(Date.now() / 1000))
      open(csv, file.name, { from: '0001-01-01T00:00:00Z', through: '9999-12-31T23:59:59Z', known: now })
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not read the calendar.')
    } finally { setBusy(false) }
  }
  const visible = events.filter(event => (!country || event.country === country) &&
    event.name.toLowerCase().includes(search.trim().toLowerCase()))
  return (
    <>
      <header className="app-header">
        <div className="app-brand"><Mark /><strong>MarketWeft</strong></div>
        <button className="outline" onClick={close}>Return to historical replay</button>
      </header>
      <main className="replay-page">
        <div className="page-head"><h1 tabIndex={-1} ref={title}>Economic calendar</h1></div>
        <section className="side-card replay-panel">
          <form className="universe-query" onSubmit={upload}>
            <label>Economic releases CSV
              <input type="file" accept=".csv,text/csv" disabled={busy} onChange={e => setFile(e.target.files?.[0] ?? null)} />
            </label>
            <button className="outline" disabled={!file || busy}>Load economic releases</button>
            <button type="button" className="outline" disabled={busy}
              onClick={() => open(demo, 'Synthetic economic releases', demoTimes)}>Load demo calendar</button>
          </form>
          {source && (
            <>
              <p>{source.label}</p>
              <form className="universe-query" onSubmit={event => {
                event.preventDefault()
                try { run(source.csv, query) } catch (cause) {
                  setError(cause instanceof Error ? cause.message : 'Could not query the calendar.')
                }
              }}>
                {([['from', 'Release from (UTC)'], ['through', 'Release through (UTC)'], ['known', 'Calendar known time (UTC)']] as const)
                  .map(([key, label]) => (
                    <label key={key}>{label}
                      <input required spellCheck={false} value={query[key]}
                        onChange={e => setQuery({ ...query, [key]: e.target.value })} />
                    </label>
                  ))}
                <button className="primary">Apply calendar dates</button>
              </form>
              <div className="universe-query">
                <label>Calendar country
                  <select value={country} onChange={e => setCountry(e.target.value)}>
                    <option value="">All countries</option>
                    {Array.from(new Set([country, ...events.map(event => event.country)])).filter(Boolean).sort()
                      .map(code => <option key={code}>{code}</option>)}
                  </select>
                </label>
                <label>Find economic event<input value={search} onChange={e => setSearch(e.target.value)} /></label>
              </div>
              <p role="status">{visible.length} known events</p>
              <div className="replay-table-scroll">
                <table className="universe-table" aria-label="Economic releases">
                  <thead><tr>{['Release UTC', 'Country', 'Event', 'Forecast', 'Actual', 'Previous', 'Last observed UTC']
                    .map(name => <th key={name} scope="col">{name}</th>)}</tr></thead>
                  <tbody>{visible.map(event => {
                    const latest = event.revisions.at(-1)!
                    return (
                      <tr key={event.id}>
                        <td>{utc(event.releaseAt)}</td><td>{event.country}</td>
                        <th scope="row" aria-label={event.name}>
                          <details><summary>{event.name}</summary>
                            <small>{event.id}</small>
                            <ul>{event.revisions.map(r => (
                              <li key={r.id}>{r.id} · {utc(r.observedAt)} · Forecast {amount(r.forecast, event.unit)}
                                {' · Actual '}{amount(r.actual, event.unit)} · Previous {amount(r.previous, event.unit)}</li>
                            ))}</ul>
                          </details>
                        </th>
                        <td>{amount(latest.forecast, event.unit)}</td>
                        <td>{amount(latest.actual, event.unit)}</td>
                        <td>{amount(latest.previous, event.unit)}</td>
                        <td>{utc(latest.observedAt)}</td>
                      </tr>
                    )
                  })}</tbody>
                </table>
              </div>
            </>
          )}
          {error && <p role="alert" className="warning">{error}</p>}
        </section>
      </main>
    </>
  )
}
