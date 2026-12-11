import { useEffect, useRef, useState } from 'react'
import type { FormEvent } from 'react'
import { Chart } from './Chart'
import { Mark } from './Icons'
import { fixed } from './fixed-point'
import { price, utc } from './workspace'
import type { Asset } from './workspace'
import type { MarketCore, ReplayEvent } from './market-core'

const calendarHeader = 'date,open_utc,close_utc,utc_offset_minutes,kind'
const barHeader = 'time,open,high,low,close,volume'
const lanes = ['First', 'Second'] as const
type Lane = {
  asset: Asset
  events: ReplayEvent[]
  eventTimes: number[]
  reveals: number[]
  returns: (bigint | null)[]
}
type Run = { lanes: Lane[]; times: number[] }

function prefix(times: number[], clock: number) {
  let start = 0, end = times.length
  while (start < end) {
    const mid = Math.floor((start + end) / 2)
    if (times[mid] <= clock) start = mid + 1
    else end = mid
  }
  return start
}

export function ComparisonReplay({ core, assets, close }: {
  core: MarketCore; assets: Asset[]; close: () => void
}) {
  const title = useRef<HTMLHeadingElement>(null)
  useEffect(() => { title.current?.focus() }, [])
  const [run, setRun] = useState<Run | null>(null)
  const [cursor, setCursor] = useState(-1)
  const [playing, setPlaying] = useState(false)
  const [delay, setDelay] = useState(500)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  useEffect(() => {
    if (!playing || !run) return
    if (cursor >= run.times.length - 1) return
    const timer = setTimeout(() => setCursor(cursor + 1), delay)
    return () => clearTimeout(timer)
  }, [run, cursor, delay, playing])

  function lane(asset: Asset, calendar: string, interval: number): Lane {
    const events = core.replay(calendar, interval, asset.bars)
    return {
      asset, events, eventTimes: events.map(event => event.observedAt),
      reveals: events.filter(event => event.kind === 'bar').map(event => event.observedAt),
      returns: core.rebasedReturns(asset.bars),
    }
  }
  function start(series: Lane[]) {
    const times = Array.from(new Set(series.flatMap(item => item.events.map(event => event.observedAt))))
      .sort((a, b) => a - b)
    setRun({ lanes: series, times })
    setCursor(-1)
    setPlaying(false)
    setError('')
  }
  function demo() {
    try {
      const make = (symbol: string, rows: string[]): Asset => ({
        id: core.instrument('DEMO', symbol), venue: 'DEMO', symbol, name: 'Synthetic comparison',
        source: 'sample', bars: core.parseCsv([barHeader, ...rows].join('\n')),
      })
      start([
        lane(make('ALFA', [
          '2025-03-07T14:30:00Z,10,10,10,10,5',
          '2025-03-07T15:30:00Z,12,12,12,12,6',
          '2025-03-10T13:30:00Z,15,15,15,15,7',
        ]), [calendarHeader,
          '2025-03-07,2025-03-07T14:30:00Z,2025-03-07T16:00:00Z,-300,early',
          '2025-03-10,2025-03-10T13:30:00Z,2025-03-10T14:00:00Z,-240,early',
        ].join('\n'), 1800),
        lane(make('BETA', [
          '2025-03-07T14:00:00Z,20,20,20,20,10',
          '2025-03-07T15:00:00Z,18,18,18,18,12',
        ]), [calendarHeader,
          '2025-03-07,2025-03-07T14:00:00Z,2025-03-07T16:00:00Z,0,early',
        ].join('\n'), 3600),
      ])
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not start comparison.')
    }
  }
  async function upload(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = new FormData(event.currentTarget)
    if (form.get('series0') === form.get('series1')) {
      setError('Select two distinct instruments.')
      return
    }
    setBusy(true)
    try {
      const series = await Promise.all(lanes.map(async (_, i) => {
        const asset = assets.find(item => item.id === form.get('series' + i))
        const file = form.get('calendar' + i)
        if (!asset || !(file instanceof File) || !file.size || file.size > 1024 * 1024) {
          throw Error('Select an instrument and a nonempty calendar of at most 1 MiB for both charts.')
        }
        const calendar = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer())
        return lane(asset, calendar, Number(form.get('interval' + i)))
      }))
      start(series)
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not start comparison.')
    } finally { setBusy(false) }
  }

  const clock = run?.times[cursor]
  const finished = Boolean(run && cursor === run.times.length - 1)
  function seek(index: number) {
    setPlaying(false)
    setCursor(index)
  }
  return (
    <>
      <header className="app-header">
        <div className="app-brand"><Mark /><strong>MarketWeft</strong></div>
        <button className="outline" onClick={close}>Return to historical replay</button>
      </header>
      <main className="replay-page">
        <div className="page-head"><h1 tabIndex={-1} ref={title}>Multi-symbol replay</h1></div>
        {!run ? (
          <section className="side-card replay-panel">
            <p>Compare two series on one UTC clock. Each chart uses its own session calendar and source interval.</p>
            <button className="primary" disabled={busy} onClick={demo}>Start comparison demo</button>
            {assets.length < 2 ? <p>Import two historical series in the workspace to compare your own files.</p> : (
              <form onSubmit={upload} className="comparison-setup">
                {lanes.map((label, i) => (
                  <fieldset key={label} disabled={busy}>
                    <legend>{label} series</legend>
                    <label>{label} instrument
                      <select name={'series' + i} defaultValue={assets[i].id}>
                        {assets.map(asset => <option key={asset.id}>{asset.id}</option>)}
                      </select>
                    </label>
                    <label>{label} bar interval (seconds)
                      <input name={'interval' + i} type="number" min="1" max="86400" defaultValue="1800" required />
                    </label>
                    <label>{label} session calendar
                      <input name={'calendar' + i} type="file" accept=".csv,text/csv" required />
                    </label>
                  </fieldset>
                ))}
                <button className="outline" disabled={busy}>Start imported comparison</button>
              </form>
            )}
          </section>
        ) : (
          <>
            <section className="side-card replay-panel">
              <div className="replay-controls" aria-label="Comparison replay controls">
                <button className="outline" onClick={() => { setRun(null); setPlaying(false) }}>Change comparison</button>
                <button className="outline" disabled={cursor < 0} onClick={() => seek(-1)}>Restart comparison</button>
                <button className="outline" disabled={cursor < 0} onClick={() => seek(cursor - 1)}>Previous observation</button>
                <button className="outline" disabled={finished} onClick={() => setPlaying(!playing)}>
                  {playing && !finished ? 'Pause comparison' : 'Play comparison'}
                </button>
                <button className="outline" disabled={finished} onClick={() => seek(cursor + 1)}>Next observation</button>
                <label>Comparison speed
                  <select value={delay} onChange={e => setDelay(Number(e.target.value))}>
                    <option value={1000}>1 event/s</option><option value={500}>2 events/s</option><option value={200}>5 events/s</option>
                  </select>
                </label>
                <label>Comparison position
                  <input type="range" min="-1" max={run.times.length - 1} value={cursor}
                    aria-valuetext={clock === undefined ? 'Before first observation' : utc(clock)}
                    onChange={e => seek(Number(e.target.value))} />
                </label>
              </div>
              <p role="status">{clock === undefined ? 'Before first observation' : 'Known through ' + utc(clock)}</p>
            </section>
            <div className="chart-panes linked-charts comparison-results">
              {run.lanes.map(({ asset, reveals, events, eventTimes, returns }) => {
                const count = clock === undefined ? 0 : prefix(reveals, clock)
                const bars = asset.bars.slice(0, count)
                const last = bars.at(-1)
                const value = returns[count - 1]
                const latest = clock === undefined ? undefined : events[prefix(eventTimes, clock) - 1]
                return (
                  <section key={asset.id} className="chart-pane side-card replay-panel" aria-label={asset.id}>
                    <h2>{asset.id}</h2>
                    <dl className="replay-times">
                      <div><dt>Observed bars</dt><dd>{count}</dd></div>
                      <div><dt>Latest close</dt><dd>{last ? price(last.close) : '—'}</dd></div>
                      <div><dt>Return from first observed close</dt><dd>{value == null ? '—' : fixed(value, 4) + '%'}</dd></div>
                      <div><dt>Last session event</dt><dd>{latest ? `${latest.kind} · ${utc(latest.eventTime)}` : '—'}</dd></div>
                    </dl>
                    {last && <Chart key={count} asset={{ ...asset, bars }} sma={[]} ema={[]} />}
                  </section>
                )
              })}
            </div>
          </>
        )}
        {error && <p role="alert" className="warning">{error}</p>}
      </main>
    </>
  )
}
