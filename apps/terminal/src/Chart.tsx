import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import type { PointerEvent as ReactPointerEvent } from 'react'
import { Icon } from './Icons'
import { dateLabel, price, timeLabel, volume } from './workspace'
import type { Asset } from './workspace'
import type { Bar } from './market-core'
import { drawingKinds } from './chart-settings'
import type { ChartKind, Drawing, DrawingKind, Point } from './chart-settings'

type View = { end: number; count: number }
type Series = (number | null)[]
export type ChartLine = { values: Series; color: string }
export type StudyPanel = { label: string; lines: ChartLine[]; bounds?: [number, number] }
type Plot = {
  width: number; left: number; right: number; top: number; priceBottom: number
  x: (index: number) => number; y: (price: number) => number
  point: (x: number, y: number) => Point
}
const UP = '#68d7b1',
  DOWN = '#ec817e',
  GOLD = '#e8ba70',
  LILAC = '#b59be6'
const defaultView = (n: number) => ({ end: n, count: Math.min(n, 60) })
const drawingPrice = (point: Point) => point.priceTicks / 1_000_000
const empty: never[] = []
const clamp = (x: number, min: number, max: number) =>
  Math.min(max, Math.max(min, x))
function changeView(
  view: View,
  total: number,
  count: number,
  shift: number,
): View {
  count = clamp(Math.round(count), Math.min(5, total), total)
  return { count, end: clamp(view.end + shift, count, total) }
}
function indexAt(bars: Bar[], time: number): number {
  let low = 0, high = bars.length
  while (low < high) {
    const mid = Math.floor((low + high) / 2)
    if (bars[mid].time <= time) low = mid + 1
    else high = mid
  }
  return low - 1
}

function timeIndex(bars: Bar[], time: number): number {
  if (bars.length === 1) return time === bars[0].time ? 0 : time < bars[0].time ? -1 : 1
  const i = clamp(indexAt(bars, time), 0, bars.length - 2)
  return i + (time - bars[i].time) / (bars[i + 1].time - bars[i].time)
}

function draw(
  canvas: HTMLCanvasElement,
  width: number,
  height: number,
  bars: Bar[],
  view: View,
  sma: Series,
  ema: Series,
  active: number | null,
  kind: ChartKind,
  overlays: ChartLine[],
  panels: StudyPanel[],
  drawings: Drawing[],
  linkedTime: number | null,
): Plot | undefined {
  const ctx = canvas.getContext('2d')
  if (!ctx || width < 80 || height < 100) return
  const dpr = Math.min(window.devicePixelRatio || 1, 3)
  canvas.width = Math.round(width * dpr)
  canvas.height = Math.round(height * dpr)
  ctx.scale(dpr, dpr)
  const left = 10,
    top = 19,
    bottom = height - 28 - panels.length * 75,
    volTop = top + (bottom - top) * 0.8,
    priceBottom = volTop - 13
  const start = view.end - view.count
  let low = Infinity,
    high = -Infinity,
    maxVol = 0
  for (let i = start; i < view.end; i++) {
    const b = bars[i]
    low = Math.min(low, b.low, sma[i] ?? Infinity, ema[i] ?? Infinity)
    high = Math.max(high, b.high, sma[i] ?? -Infinity, ema[i] ?? -Infinity)
    for (const { values } of overlays) {
      if (values[i] == null) continue
      low = Math.min(low, values[i]!)
      high = Math.max(high, values[i]!)
    }
  }
  const delta =
    high === low
      ? Math.max(Math.abs(high) * 0.00001, 0.000001)
      : (high - low) * 0.07
  high += delta
  low -= delta
  ctx.font = '10px "IBM Plex Mono", Consolas, monospace'
  const tickDigits = clamp(Math.ceil(-Math.log10((high - low) / 5)), 2, 7)
  const tickFormat = new Intl.NumberFormat('en-US', {
    minimumFractionDigits: 2,
    maximumFractionDigits: tickDigits,
  })
  const ticksY = Array.from({ length: 6 }, (_, t) =>
    tickFormat.format(high - ((high - low) * t) / 5),
  )
  const closeLabel = price(bars[view.end - 1].close)
  const axisWidth = Math.max(
    64,
    ...[closeLabel, ...ticksY].map(
      (label) => Math.ceil(ctx.measureText(label).width) + 14,
    ),
  )
  const right = width - Math.min(axisWidth, width / 2),
    dx = (right - left) / view.count
  const y = (v: number) =>
    top + ((high - v) / (high - low)) * (priceBottom - top)
  const x = (i: number) => left + (i - start + 0.5) * dx
  function line(x1: number, y1: number, x2: number, y2: number, color: string) {
    ctx!.strokeStyle = color
    ctx!.beginPath()
    ctx!.moveTo(x1, y1)
    ctx!.lineTo(x2, y2)
    ctx!.stroke()
  }
  ctx.textBaseline = 'middle'
  ctx.lineWidth = 1
  for (let t = 0; t <= 5; t++) {
    const val = high - ((high - low) * t) / 5,
      at = y(val)
    line(left, at, right, at, '#293036')
    ctx.fillStyle = '#93a19e'
    ctx.fillText(ticksY[t], right + 7, at)
  }
  const ticks = Math.min(
    view.count,
    Math.max(2, Math.floor((right - left) / 113)),
  )
  for (let j = 0; j < ticks; j++) {
    const i =
        start + Math.floor(((view.count - 1) * j) / Math.max(1, ticks - 1)),
      at = x(i)
    line(at, top, at, bottom, '#232b2e')
    const date = new Date(bars[i].time * 1000)
    const intraday = bars[view.end - 1].time - bars[start].time < 86400
    const label = intraday
      ? date.toISOString().slice(11, 19)
      : date.toLocaleDateString('en-US', {
          month: 'short',
          day: 'numeric',
          timeZone: 'UTC',
        })
    ctx.fillStyle = '#93a19e'
    const span = ctx.measureText(label).width
    ctx.fillText(label, clamp(at - span / 2, left, right - span), height - 13)
  }
  // Combine bars that share a pixel column, preserving visible OHLC extrema and summed volume.
  const stride = Math.max(1, Math.ceil(1.65 / dx))
  const groups: {
    first: number
    last: number
    open: number
    close: number
    low: number
    high: number
    volume: number
  }[] = []
  for (let first = start; first < view.end; first += stride) {
    const last = Math.min(first + stride, view.end) - 1
    let hi = bars[first].high,
      lo = bars[first].low,
      vol = 0
    for (let i = first; i <= last; i++) {
      hi = Math.max(hi, bars[i].high)
      lo = Math.min(lo, bars[i].low)
      vol += bars[i].volume
    }
    groups.push({
      first,
      last,
      open: bars[first].open,
      close: bars[last].close,
      high: hi,
      low: lo,
      volume: vol,
    })
    maxVol = Math.max(maxVol, vol)
  }
  for (const b of groups) {
    const axis = (x(b.first) + x(b.last)) / 2,
      w = Math.max(1, dx * (b.last - b.first + 1) * 0.68)
    const col = b.close >= b.open ? UP : DOWN
    ctx.fillStyle = col
    if (kind === 'Candles' || kind === 'Heikin Ashi') {
      line(axis, y(b.high), axis, y(b.low), col)
      ctx.fillRect(axis - w / 2, Math.min(y(b.open), y(b.close)), w,
        Math.max(1.2, Math.abs(y(b.open) - y(b.close))))
    }
    const h = maxVol > 0 ? (b.volume / maxVol) * (bottom - volTop) : 0
    ctx.globalAlpha = 0.46
    ctx.fillRect(axis - w / 2, bottom - h, w, h)
    ctx.globalAlpha = 1
  }
  if (kind === 'Line' || kind === 'Area') {
    ctx.beginPath()
    const last = view.end - 1
    ctx.moveTo(x(start), y(bars[start].close))
    for (const group of groups) ctx.lineTo(x(group.last), y(group.close))
    ctx.strokeStyle = UP
    ctx.lineWidth = 1.6
    ctx.stroke()
    if (kind === 'Area') {
      ctx.lineTo(x(last), priceBottom)
      ctx.lineTo(x(start), priceBottom)
      ctx.closePath()
      ctx.fillStyle = '#68d7b12b'
      ctx.fill()
    }
  }
  function trace({ values, color }: ChartLine, ordinate: (value: number) => number) {
    if (!ctx) return
    ctx.beginPath()
    ctx.strokeStyle = color
    ctx.lineWidth = 1.5
    let begun = false
    for (const group of groups) {
      const i = group.last,
        val = values[i]
      if (val == null) {
        begun = false
        continue
      }
      if (begun) ctx.lineTo(x(i), ordinate(val))
      else ctx.moveTo(x(i), ordinate(val))
      begun = true
    }
    ctx.stroke()
  }
  for (const series of [{ values: sma, color: GOLD }, { values: ema, color: LILAC }, ...overlays]) trace(series, y)
  panels.forEach(({ label, lines, bounds }, index) => {
    const panelTop = bottom + index * 75 + 7
    const panelBottom = panelTop + 62
    let min = bounds?.[0] ?? Infinity, max = bounds?.[1] ?? -Infinity
    if (!bounds) for (const { values } of lines) {
      for (let i = start; i < view.end; i++) {
        const value = values[i]
        if (value == null) continue
        min = Math.min(min, value)
        max = Math.max(max, value)
      }
    }
    line(left, panelTop, right, panelTop, '#394541')
    ctx.fillStyle = '#c6d1ca'
    ctx.fillText(label, left + 3, panelTop + 9)
    if (min <= max) {
      const ordinate = (value: number) => panelBottom - (value - min) / (max - min || 1) * 44
      for (const series of lines) trace(series, ordinate)
      ctx.fillStyle = '#93a19e'
      ctx.fillText(tickFormat.format(max), right + 7, panelTop + 19)
      ctx.fillText(tickFormat.format(min), right + 7, panelBottom)
    }
  })
  ctx.save()
  ctx.beginPath()
  ctx.rect(left, top, right - left, priceBottom - top)
  ctx.clip()
  for (const drawing of drawings) {
    const a = x(timeIndex(bars, drawing.start.time)), b = x(timeIndex(bars, drawing.end.time))
    const ya = y(drawingPrice(drawing.start)), yb = y(drawingPrice(drawing.end))
    const horizontal = drawing.kind === 'Horizontal level'
    if (drawing.kind === 'Measurement') ctx.setLineDash([5, 4])
    line(horizontal ? left : a, ya, horizontal ? right : b, horizontal ? ya : yb, '#83bee8')
    ctx.setLineDash([])
    ctx.fillStyle = '#83bee8'
    ctx.fillRect(a - 3, ya - 3, 6, 6)
    if (!horizontal) ctx.fillRect(b - 3, yb - 3, 6, 6)
    if (drawing.kind === 'Measurement') {
      const change = (drawing.end.priceTicks - drawing.start.priceTicks) / 1_000_000
      const duration = Math.abs(drawing.end.time - drawing.start.time)
      ctx.fillText(`Δ ${price(change)} · ${duration.toLocaleString('en-US')} s`,
        clamp(Math.min(a, b) + 5, left + 5, right - 125), Math.max(top + 10, Math.min(ya, yb) - 8))
    }
  }
  ctx.restore()
  const close = bars[view.end - 1].close,
    at = y(close)
  const tag = bars[view.end - 1].close >= bars[view.end - 1].open ? UP : DOWN
  ctx.setLineDash([3, 4])
  ctx.lineWidth = 0.8
  line(left, at, right, at, tag)
  ctx.setLineDash([])
  ctx.fillStyle = tag
  ctx.fillRect(right, at - 9, width - right, 18)
  ctx.fillStyle = '#0e1915'
  ctx.fillText(closeLabel, right + 6, at)
  const cursor = active ?? (linkedTime === null ? null : timeIndex(bars, linkedTime))
  if (cursor !== null && cursor >= start - 0.5 && cursor <= view.end - 0.5) {
    const axis = x(cursor)
    ctx.setLineDash([3, 4])
    line(axis, top, axis, bottom + panels.length * 75, '#bdc9c7')
    const pos = active === null ? null : y(bars[active].close)
    if (pos !== null) line(left, pos, right, pos, '#a2b4af')
    ctx.setLineDash([])
    if (pos !== null) {
      ctx.fillStyle = '#e3ece8'
      ctx.beginPath()
      ctx.arc(axis, pos, 3, 0, Math.PI * 2)
      ctx.fill()
    }
  }
  return {
    width: right - left, left, right, top, priceBottom, x, y,
    point: (px, py) => ({
      time: bars[clamp(start + Math.floor((px - left) / dx), start, view.end - 1)].time,
      priceTicks: Math.round((high - (clamp(py, top, priceBottom) - top) / (priceBottom - top) * (high - low)) * 1_000_000),
    }),
  }
}

export function Spark({ bars }: { bars: Bar[] }) {
  const ref = useRef<HTMLCanvasElement>(null)
  useEffect(() => {
    const ctx = ref.current?.getContext('2d')
    if (!ctx) return
    const data = bars.slice(-24).map((b) => b.close),
      low = Math.min(...data),
      high = Math.max(...data)
    const { width, height } = ctx.canvas
    ctx.clearRect(0, 0, width, height)
    ctx.strokeStyle = data.at(-1)! >= data[0] ? UP : DOWN
    ctx.lineWidth = 2
    ctx.beginPath()
    data.forEach((v, i) => {
      const x = (i * (width - 2)) / Math.max(1, data.length - 1) + 1,
        y = height - 3 - ((v - low) / (high - low || 1)) * (height - 6)
      if (i) ctx.lineTo(x, y)
      else ctx.moveTo(x, y)
    })
    ctx.stroke()
  }, [bars])
  return (
    <canvas
      ref={ref}
      width="84"
      height="32"
      className="spark"
      aria-hidden="true"
    />
  )
}

export function Chart({
  asset,
  sma,
  ema,
  kind = 'Candles',
  overlays = empty,
  panels = empty,
  linkedTime = null,
  onCursor,
  drawings = empty,
  onDrawing,
  onDeleteDrawing,
  saving = false,
}: {
  asset: Asset
  sma: Series
  ema: Series
  kind?: ChartKind
  overlays?: ChartLine[]
  panels?: StudyPanel[]
  linkedTime?: number | null
  onCursor?: (time: number | null) => void
  drawings?: Drawing[]
  onDrawing?: (drawing: Drawing) => void
  onDeleteDrawing?: (id: string) => void
  saving?: boolean
}) {
  const { bars } = asset,
    n = bars.length
  const [view, setView] = useState<View>(() => defaultView(n)),
    [active, setActive] = useState<number | null>(null)
  const [size, setSize] = useState({ width: 800, height: 360 })
  const ref = useRef<HTMLCanvasElement>(null),
    zone = useRef<HTMLDivElement>(null)
  const plot = useRef<Plot | undefined>(undefined)
  const drag = useRef<{ x: number; end: number } | null>(null)
  const [tool, setTool] = useState<DrawingKind | ''>('')
  const [draft, setDraft] = useState<Drawing | null>(null)
  const gesture = useRef<{ drawing: Drawing; handle: 'start' | 'end'; fresh: boolean } | null>(null)
  const start = view.end - view.count,
    b = bars[active ?? view.end - 1]
  useLayoutEffect(() => {
    const obs = new ResizeObserver((entries) => {
      const { width, height } = entries[0].contentRect
      setSize({ width, height })
    })
    if (zone.current) obs.observe(zone.current)
    return () => obs.disconnect()
  }, [])
  useLayoutEffect(() => {
    if (ref.current)
      plot.current =
        draw(
          ref.current,
          size.width,
          size.height,
          bars,
          view,
          sma,
          ema,
          active,
          kind, overlays, panels,
          draft ? [...drawings.filter(drawing => drawing.id !== draft.id), draft] : drawings,
          linkedTime,
        )
  }, [bars, view, sma, ema, active, size, kind, overlays, panels, drawings, draft, linkedTime])
  function cursor(index: number | null) {
    setActive(index)
    onCursor?.(index === null ? null : bars[index].time)
  }
  function pan(amount: number) {
    cursor(null)
    setView((v) => changeView(v, n, v.count, amount))
  }
  function zoom(factor: number) {
    cursor(null)
    setView((v) => changeView(v, n, v.count * factor, 0))
  }
  useEffect(() => {
    const el = ref.current
    if (!el) return
    function wheel(e: WheelEvent) {
      e.preventDefault()
      setActive(null)
      setView((v) => changeView(v, n, v.count * (e.deltaY < 0 ? 0.8 : 1.25), 0))
    }
    el.addEventListener('wheel', wheel, { passive: false })
    return () => el.removeEventListener('wheel', wheel)
  }, [n])
  function coordinates(e: ReactPointerEvent<HTMLCanvasElement>) {
    const bounds = e.currentTarget.getBoundingClientRect()
    return { x: e.clientX - bounds.left, y: e.clientY - bounds.top }
  }
  function edit(e: ReactPointerEvent<HTMLCanvasElement>) {
    const p = plot.current
    const editing = gesture.current
    if (!p || !editing) return null
    const { x, y } = coordinates(e)
    const point = p.point(x, y)
    const drawing = editing.drawing
    return drawing.kind === 'Horizontal level'
      ? { ...drawing, start: point, end: point }
      : { ...drawing, [editing.handle]: point }
  }
  function begin(e: ReactPointerEvent<HTMLCanvasElement>) {
    const p = plot.current
    if (!onDrawing || saving || !p) return false
    const { x, y } = coordinates(e)
    if (x < p.left || x > p.right || y < p.top || y > p.priceBottom) return false
    if (tool) {
      const point = p.point(x, y)
      const drawing = { id: crypto.randomUUID(), kind: tool, start: point, end: point }
      gesture.current = { drawing, handle: 'end', fresh: true }
    } else {
      for (const drawing of drawings.slice().reverse()) {
        const handles = drawing.kind === 'Horizontal level' ? ['start'] as const : ['start', 'end'] as const
        const hit = handles.find(handle => {
          const point = drawing[handle]
          return Math.hypot(x - p.x(timeIndex(bars, point.time)), y - p.y(drawingPrice(point))) <= 9
        })
        if (!hit) continue
        gesture.current = { drawing, handle: hit, fresh: false }
        break
      }
    }
    if (!gesture.current) return false
    cursor(null)
    setDraft(gesture.current.drawing)
    return true
  }
  function move(e: ReactPointerEvent<HTMLCanvasElement>) {
    if (gesture.current) {
      setDraft(edit(e))
      return
    }
    const plotWidth = Math.max(1, plot.current?.width ?? 1)
    if (drag.current) {
      const shift = Math.round(
        ((drag.current.x - e.clientX) / plotWidth) * view.count,
      )
      cursor(null)
      setView({ ...view, end: clamp(drag.current.end + shift, view.count, n) })
      return
    }
    const x = e.clientX - e.currentTarget.getBoundingClientRect().left - 10
    cursor(
      x < 0 || x > plotWidth
        ? null
        : clamp(
            start + Math.floor((x / plotWidth) * view.count),
            start,
            view.end - 1,
          ),
    )
  }
  return (
    <section className="plot" aria-label="Price and volume chart" data-linked-time={linkedTime ?? undefined}>
      <div className="ohlc">
        <time>{timeLabel(b.time)} UTC</time>
        {(['open', 'high', 'low', 'close'] as const).map((k) => (
          <span key={k}>
            <small>{k[0].toUpperCase()}</small> {price(b[k])}
          </span>
        ))}
        <span className="ohlc-vol">
          <small>Vol</small> {volume(b.volume)}
        </span>
      </div>
      {onDrawing && (
        <div className="drawing-tools">
          <label>
            Drawing tool
            <select value={tool} onChange={e => setTool(e.target.value as DrawingKind | '')} disabled={saving}>
              <option value="">Pointer</option>
              {drawingKinds.map(kind => <option key={kind}>{kind}</option>)}
            </select>
          </label>
          {tool && <span>{tool === 'Horizontal level' ? 'Select a price.' : 'Drag between two chart points.'}</span>}
          {drawings.length > 0 && (
            <details>
              <summary>Drawings ({drawings.length})</summary>
              <ul>
                {drawings.map(drawing => (
                  <li key={drawing.id}>
                    <span>{drawing.kind} · {timeLabel(drawing.start.time)} · {price(drawingPrice(drawing.start))}
                      {drawing.kind !== 'Horizontal level' && ` → ${timeLabel(drawing.end.time)} · ${price(drawingPrice(drawing.end))}`}</span>
                    <button disabled={saving} onClick={() => onDeleteDrawing?.(drawing.id)}>Remove {drawing.kind.toLowerCase()}</button>
                  </li>
                ))}
              </ul>
            </details>
          )}
        </div>
      )}
      <div ref={zone} className="canvas-zone" style={panels.length ? { minHeight: 275 + panels.length * 75 } : undefined}>
        <canvas
          tabIndex={0}
          aria-label={
            asset.symbol + ' interactive ' + (kind === 'Candles' ? 'candlestick' : kind) + ' and volume chart'
          }
          ref={ref}
          onPointerDown={(e) => {
            if (e.button !== 0) return
            if (!begin(e)) drag.current = { x: e.clientX, end: view.end }
            e.currentTarget.setPointerCapture(e.pointerId)
          }}
          onPointerUp={(e) => {
            if (gesture.current) {
              const drawing = edit(e)
              const { fresh } = gesture.current
              gesture.current = null
              setDraft(null)
              setTool('')
              if (drawing && (!fresh || drawing.kind === 'Horizontal level' ||
                drawing.start.time !== drawing.end.time || drawing.start.priceTicks !== drawing.end.priceTicks)) {
                onDrawing?.(drawing)
              }
              e.currentTarget.releasePointerCapture(e.pointerId)
              return
            }
            drag.current = null
            e.currentTarget.releasePointerCapture(e.pointerId)
            move(e)
          }}
          onPointerCancel={() => {
            drag.current = null
            gesture.current = null
            setDraft(null)
            cursor(null)
          }}
          onPointerLeave={() => {
            if (!drag.current && !gesture.current) cursor(null)
          }}
          onPointerMove={move}
          onKeyDown={(e) => {
            if (e.key === 'Escape' && (tool || gesture.current)) {
              gesture.current = null
              setDraft(null)
              setTool('')
            } else if (e.key === 'ArrowLeft') pan(-1)
            else if (e.key === 'ArrowRight') pan(1)
            else if (e.key === '+') zoom(0.8)
            else if (e.key === '-') zoom(1.25)
            else return
            e.preventDefault()
          }}
        />
      </div>
      <div className="chart-foot">
        <div className="range">
          <span>Bars</span>
          {([30, 60, 120, 'All'] as const).map((r) => (
            <button
              key={r}
              aria-pressed={view.count === (r === 'All' ? n : r)}
              onClick={() => {
                cursor(null)
                setView({ end: n, count: r === 'All' ? n : Math.min(r, n) })
              }}
            >
              {r}
            </button>
          ))}
        </div>
        <span className="viewport" data-testid="viewport">
          {start + 1}–{view.end} of {n}
        </span>
        <div className="tools">
          <button
            title="Earlier bars"
            aria-label="Earlier bars"
            disabled={start === 0}
            onClick={() => pan(-Math.max(1, Math.floor(view.count / 5)))}
          >
            <Icon name="left" />
          </button>
          <button
            title="Later bars"
            aria-label="Later bars"
            disabled={view.end === n}
            onClick={() => pan(Math.max(1, Math.floor(view.count / 5)))}
          >
            <Icon name="right" />
          </button>
          <button
            title="Zoom out"
            aria-label="Zoom out"
            disabled={view.count === n}
            onClick={() => zoom(1.25)}
          >
            <Icon name="minus" />
          </button>
          <button
            title="Zoom in"
            aria-label="Zoom in"
            disabled={view.count <= Math.min(5, n)}
            onClick={() => zoom(0.8)}
          >
            <Icon name="plus" />
          </button>
          <button
            title="Reset chart view"
            aria-label="Reset chart view"
            onClick={() => {
              cursor(null)
              setView(defaultView(n))
            }}
          >
            <Icon name="reset" />
          </button>
        </div>
      </div>
      <span className="sr-only">
        Data from {dateLabel(bars[start].time)} through{' '}
        {dateLabel(bars[view.end - 1].time)}. Focus the chart and use arrow keys
        to pan, plus and minus to zoom.
      </span>
    </section>
  )
}
