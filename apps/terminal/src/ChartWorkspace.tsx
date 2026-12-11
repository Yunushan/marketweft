import { useMemo, useState } from 'react'
import type { FormEvent } from 'react'
import { Chart } from './Chart'
import type { ChartLine, StudyPanel } from './Chart'
import { chartKinds, defaultCharts } from './chart-settings'
import type { ChartKind, ChartSettings, Drawing, PaneSettings } from './chart-settings'
import type { Preferences } from './catalog'
import { intervalUnits, studyKinds } from './market-core'
import type { IntervalUnit, MarketCore, StudyKind, StudyPeriods } from './market-core'
import { price, timeLabel } from './workspace'
import type { Asset } from './workspace'

const studies: Record<StudyKind, { label: string; defaults: StudyPeriods; fields: string[] }> = {
  rsi: { label: 'RSI', defaults: [14, 1, 1], fields: ['Period'] },
  macd: { label: 'MACD', defaults: [12, 26, 9], fields: ['Fast', 'Slow', 'Signal'] },
  atr: { label: 'ATR', defaults: [14, 1, 1], fields: ['Period'] },
  bollinger: { label: 'Bollinger Bands', defaults: [20, 1, 1], fields: ['Period'] },
  vwap: { label: 'Session VWAP', defaults: [1, 1, 1], fields: [] },
}

export function StudySettings({ active, saving, save }: {
  active: ChartSettings['studies']
  saving: boolean
  save: (next: ChartSettings['studies']) => void
}) {
  const [error, setError] = useState('')
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = new FormData(event.currentTarget)
    const next: ChartSettings['studies'] = {}
    for (const kind of studyKinds) {
      if (!form.has(kind)) continue
      const periods = [...studies[kind].defaults] as StudyPeriods
      studies[kind].fields.forEach((_, i) => { periods[i] = Number(form.get(`${kind}-${i}`)) })
      if (kind === 'macd' && periods[0] >= periods[1]) {
        setError('MACD fast period must be below its slow period.')
        return
      }
      next[kind] = periods
    }
    setError('')
    save(next)
  }
  return (
    <form className="study-settings" onSubmit={submit}>
      <fieldset disabled={saving}>
        <legend>Additional studies</legend>
        {studyKinds.map(kind => {
          const { label, defaults, fields } = studies[kind]
          return (
            <div key={kind} className="study-setting">
              <label><input type="checkbox" name={kind} defaultChecked={Boolean(active[kind])} /> {label}</label>
              {fields.map((field, i) => (
                <label key={field}>{field}
                  <input type="number" aria-label={`${label} ${field.toLowerCase()}`} name={`${kind}-${i}`}
                    min="1" max="365" required defaultValue={(active[kind] ?? defaults)[i]} />
                </label>
              ))}
            </div>
          )
        })}
        <button className="outline" type="submit">Save studies</button>
      </fieldset>
      {error && <p role="alert" className="error">{error}</p>}
    </form>
  )
}

function prepare(core: MarketCore, asset: Asset, pane: PaneSettings, prefs: Preferences) {
  const calendar = pane.calendar?.symbol === asset.id ? pane.calendar.csv : ''
  const bars = pane.interval
    ? core.aggregate(asset.bars, pane.interval.unit, pane.interval.count, calendar)
    : asset.bars
  const display = pane.kind === 'Heikin Ashi' ? core.heikinAshi(bars) : bars
  const overlays: ChartLine[] = [], panels: StudyPanel[] = []
  const values: { label: string; values: (number | null | undefined)[] }[] = []
  for (const kind of studyKinds) {
    const periods = prefs.charts?.studies[kind]
    if (!periods) continue
    const label = studies[kind].label
    let series: (number | null)[][]
    if (kind === 'vwap') {
      const [source] = core.study(kind, periods, asset.bars, calendar)
      // Use the final contributing source bar without recomputing typical price on a merged candle.
      let i = 0
      series = [bars.map((_, j) => {
        const next = bars[j + 1]?.time ?? Infinity
        while (i + 1 < asset.bars.length && asset.bars[i + 1].time < next) i++
        return source[i]
      })]
    } else {
      series = core.study(kind, periods, bars)
    }
    if (kind === 'bollinger') {
      overlays.push(...series.map((values, i) => ({ values, color: i ? '#74aede' : '#e8ba70' })))
    } else if (kind === 'vwap') {
      overlays.push({ values: series[0], color: '#84dac8' })
    } else {
      panels.push({ label, bounds: kind === 'rsi' ? [0, 100] : undefined,
        lines: series.slice(0, kind === 'macd' ? 3 : 1).map((values, i) => ({
          values, color: ['#83bee8', '#e8ba70', '#b59be6'][i],
        })) })
    }
    values.push({ label, values: series.slice(0, kind === 'macd' || kind === 'bollinger' ? 3 : 1)
      .map(line => line.at(-1)) })
  }
  return {
    display: { ...asset, bars: display }, overlays, panels, values,
    sma: prefs.sma ? core.indicator('sma', 20, bars) : [],
    ema: prefs.ema ? core.indicator('ema', 9, bars) : [],
  }
}

function Pane({
  core, asset, pane, prefs, saving, compare, linkedTime, cursor, change, draw, remove, drawings,
}: {
  core: MarketCore; asset: Asset; pane: PaneSettings; prefs: Preferences; saving: boolean
  compare: boolean; linkedTime: number | null; cursor: (time: number | null) => void
  change: (next: PaneSettings) => void; draw: (drawing: Drawing) => void
  remove: (id: string) => void; drawings: Drawing[]
}) {
  const [error, setError] = useState('')
  const name = compare ? 'Comparison chart' : 'Primary chart'
  const result = useMemo(() => {
    try {
      return { data: prepare(core, asset, pane, prefs) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Unable to calculate this chart.' }
    }
  }, [core, asset, pane, prefs])
  const calendar = pane.calendar?.symbol === asset.id
  function interval(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const data = new FormData(event.currentTarget)
    const unit = data.get('unit')
    change({ ...pane, interval: unit === 'source' ? null : { count: Number(data.get('count')), unit: unit as IntervalUnit } })
  }
  async function attach(file: File) {
    try {
      if (file.size > 1024 * 1024) throw Error('Choose a session calendar of at most 1 MiB.')
      const csv = await file.text()
      if (!csv.trim()) throw Error('Choose a nonempty session calendar.')
      core.study('vwap', [1, 1, 1], asset.bars, csv)
      setError('')
      change({ ...pane, calendar: { symbol: asset.id, csv } })
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not read the calendar.')
    }
  }
  const data = result.data
  return (
    <section className="chart-pane" aria-label={name}>
      <div className="pane-heading">
        <strong>{asset.id}</strong>
        {linkedTime !== null && <time className="linked-cursor">{timeLabel(linkedTime)} UTC</time>}
      </div>
      <div className="chart-options">
        <label>Chart type
          <select value={pane.kind} disabled={saving}
            onChange={event => change({ ...pane, kind: event.target.value as ChartKind })}>
            {chartKinds.map(kind => <option key={kind}>{kind}</option>)}
          </select>
        </label>
        <form onSubmit={interval} key={pane.interval ? `${pane.interval.count}:${pane.interval.unit}` : 'source'}>
          <fieldset disabled={saving}>
            <legend>Bar interval</legend>
            <input name="count" aria-label="Interval size" type="number" min="1" max="365" defaultValue={pane.interval?.count ?? 1} required />
            <select name="unit" aria-label="Interval unit" defaultValue={pane.interval?.unit ?? 'source'}>
              <option value="source">Source bars</option>
              {intervalUnits.map(unit => <option key={unit}>{unit}</option>)}
            </select>
            <button type="submit">Apply interval</button>
          </fieldset>
        </form>
        <details>
          <summary>{calendar ? 'Session calendar loaded' : 'Session calendar'}</summary>
          <p>Import a dated session CSV to use exchange opens and trading dates. Without a calendar, buckets and VWAP reset using UTC dates.</p>
          <label>Session calendar CSV
            <input type="file" accept=".csv,text/csv" disabled={saving}
              onChange={event => {
                const file = event.target.files?.[0]
                if (file) void attach(file)
                event.target.value = ''
              }} />
          </label>
          {calendar && <button disabled={saving} onClick={() => change({ ...pane, calendar: null })}>Use UTC dates</button>}
        </details>
      </div>
      {(error || result.error) && <p role="alert" className="error">{error || result.error}</p>}
      {data && (
        <>
          <Chart key={`${asset.id}:${asset.bars.length}:${pane.interval?.count}:${pane.interval?.unit}:${data.display.bars.length}`}
            asset={data.display} kind={pane.kind} sma={data.sma} ema={data.ema}
            overlays={data.overlays} panels={data.panels}
            linkedTime={linkedTime} onCursor={cursor} drawings={drawings} saving={saving}
            onDrawing={draw} onDeleteDrawing={remove} />
          {data.values.length > 0 && <dl className="study-values" aria-label="Latest study values">
            {data.values.map(({ label, values }) => (
              <div key={label}><dt>{label}</dt><dd>{values.map(value => value == null ? '—' : price(value)).join(' / ')}</dd></div>
            ))}
          </dl>}
        </>
      )}
    </section>
  )
}

export function ChartWorkspace({ core, asset, assets, prefs, saving, save }: {
  core: MarketCore; asset: Asset; assets: Asset[]; prefs: Preferences; saving: boolean
  save: (charts: ChartSettings) => void
}) {
  const charts = prefs.charts ?? defaultCharts
  const second = assets.find(item => item.id === charts.secondary)
  const [cursor, setCursor] = useState<{ pane: 'primary' | 'secondary'; time: number } | null>(null)
  function renderPane(side: 'primary' | 'secondary', instrument: Asset, pane: PaneSettings) {
    const compare = side === 'secondary'
    return <Pane key={`${side}:${instrument.id}`} core={core} asset={instrument} prefs={prefs} saving={saving}
      pane={pane} compare={compare} linkedTime={second && cursor?.pane !== side ? cursor?.time ?? null : null}
      cursor={time => setCursor(time === null ? null : { pane: side, time })}
      change={next => {
        setCursor(null)
        save(compare ? { ...charts, comparison: next } : { ...charts, primary: next })
      }}
      drawings={charts.drawings.filter(d => d.pane === side && d.symbol === instrument.id)}
      draw={drawing => save({ ...charts, drawings: [
        ...charts.drawings.filter(d => d.id !== drawing.id), { ...drawing, pane: side, symbol: instrument.id },
      ] })}
      remove={id => save({ ...charts, drawings: charts.drawings.filter(d => d.id !== id) })} />
  }
  return (
    <>
      <label className="comparison-picker">Compare instrument
        <select disabled={saving} value={charts.secondary ?? ''}
          onChange={event => {
            setCursor(null)
            save({ ...charts, secondary: event.target.value || null })
          }}>
          <option value="">Single chart</option>
          {assets.map(item => <option key={item.id} value={item.id}>{item.id}</option>)}
        </select>
      </label>
      <div className={second ? 'chart-panes linked-charts' : 'chart-panes'}>
        {renderPane('primary', asset, charts.primary)}
        {second && renderPane('secondary', second, charts.comparison)}
      </div>
    </>
  )
}
