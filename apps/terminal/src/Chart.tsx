import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import type { PointerEvent as ReactPointerEvent } from 'react'
import { Icon } from './Icons'
import { fixed, MAX_CHART_PRICE_TICKS, tickPrice } from './fixed-point'
import { ChartAnnotations } from './ChartAnnotations'
import type { AnnotationPicker } from './ChartAnnotations'
import { EMPTY_ANNOTATIONS, bezierCurve, cyclicTimeLines, fibonacciArcLevels, fibonacciExtensions, fibonacciFanLevels, fibonacciRetracements, fibonacciTimeZones, formatAnnotationAnchor, isRegressionAnnotation, markerColumn, markerTimeWindow, sineLineCurve } from './chart-annotations'
import type { ChartAnnotation, RegressionDrawingKind, TimeColumn } from './chart-annotations'
import { ICHIMOKU_DISPLACEMENT_BARS, isPriceStudy, studyOverlays, STUDIES } from './studies'
import type { PanelLine, PanelStudy, StudyValue, StudyValues } from './studies'
import { kagiLayout, kagiSegmentAt } from './kagi-chart'
import type { KagiLayout } from './kagi-chart'
import { pointFigureBoxAt, pointFigureLayout } from './point-figure-chart'
import type { PointFigureLayout } from './point-figure-chart'
import { fanRays, fibonacciChannelRays, pitchforkRays } from './annotation-rays'
import { equivolumeLayout, volumeOffsets } from './equivolume'
import { drawPriceVolumeScatter, priceVolumeScatter } from './price-volume-scatter'
import { ChartExport } from './ChartExport'
import type { AnchoredTwapSeries, AnchoredVwapSeries, CandleRangeSeries, CloseChangeSeries, CloseDistributionSeries, DrawdownSeries, GapAndBodySeries, OpeningGapSeries, RebasedReturnSeries, SwingSeries, TimeframeView, TimeUnderwaterSeries, TrueRangeSeries } from './chart-export'
import { DrawingEditor, MeasurementReadout, endpointFields, parseEndpoint } from './DrawingEditor'
import type { DrawingFields, EndpointName } from './DrawingEditor'
import { dateLabel, price, timeLabel, utc, volume } from './workspace'
import type { Asset } from './workspace'
import type { Bar, DrawingEndpoint, FibonacciChannelLevel, FibonacciCircleLevel, GannFanLevel, KagiSegment, MarketCore, MeasuredDrawing, NotionalBar, PointFigureBox, PriceMovement, QuadraticRegressionChannel, RangeBar, RegressionChannel, RegressionMeanErrorBand, TickBar, VolumeBar } from './market-core'
import type { ChartType, OverlayPeriods, SeriesMetadata } from './catalog-schema'

export type RegressionDrawingView = {
  id: string
  kind: RegressionDrawingKind
  fit: RegressionChannel | QuadraticRegressionChannel | RegressionMeanErrorBand | null
  error?: string
  values: (number | null)[]
  widths?: (number | null)[]
}

const regressionStyles = {
  'regression-channel': { name: 'Regression channel', width: 'Maximum residual', center: '#decb86', band: '#a18e60' },
  'raff-regression-channel': { name: 'Raff Regression Channel', width: 'Maximum high or low distance', center: '#86b8e8', band: '#698daf' },
  'theil-sen-regression': { name: 'Theil–Sen Regression', width: 'Median absolute residual', center: '#85d4ac', band: '#5ba285' },
  'quadratic-regression-channel': { name: 'Quadratic Regression Channel', width: 'Maximum residual', center: '#d0a6e5', band: '#a681b8' },
  'regression-mean-error-band': { name: 'Regression Mean Error Band', width: 'Maximum standard error', center: '#e4bca0', band: '#af856e' },
  'regression-prediction-error-band': { name: 'Regression Prediction Error Band', width: 'Maximum standard error', center: '#b2c873', band: '#879953' },
} satisfies Record<RegressionDrawingKind, { name: string; width: string; center: string; band: string }>

type View = { end: number; count: number }
type Series = (number | null)[]
type PlottedPriceLine = { color: string; series: Series; stepped?: boolean; dots?: boolean }
const NO_STUDIES: StudyValues[] = []
type PlottedStudy = Omit<PanelStudy, 'lines'> & {
  lines: (Omit<PanelLine, 'series'> & { series: Series })[]
}
type FixedStudyScale = { ticks: number[]; guides: number[]; format: (value: number) => string }
const asPercent = (value: number) => value + '%'
const STOCHASTIC_SCALE = { ticks: [0, 20, 80, 100], guides: [20, 80], format: asPercent }
const MOMENTUM_SCALE = { ticks: [0, 30, 70, 100], guides: [30, 70], format: asPercent }
const SIGNED_OSCILLATOR_SCALE = { ticks: [-100, -50, 0, 50, 100], guides: [0], format: asPercent }
const FIXED_STUDY_SCALES: Partial<Record<PanelStudy['kind'], FixedStudyScale>> = {
  rsi: { ticks: [0, 30, 70, 100], guides: [30, 70], format: String },
  stochastic: STOCHASTIC_SCALE,
  stochastic_rsi: STOCHASTIC_SCALE,
  ultimate: MOMENTUM_SCALE,
  mfi: STOCHASTIC_SCALE,
  dmi: { ticks: [0, 25, 50, 75, 100], guides: [25], format: asPercent },
  aroon: { ticks: [0, 50, 100], guides: [50], format: asPercent },
  regression_r_squared: { ticks: [0, 50, 100], guides: [], format: asPercent },
  aroon_oscillator: SIGNED_OSCILLATOR_SCALE,
  bop: { ticks: [-1, -0.5, 0, 0.5, 1], guides: [0], format: String },
  cmo: SIGNED_OSCILLATOR_SCALE,
  demarker: MOMENTUM_SCALE,
  relative_vigor: SIGNED_OSCILLATOR_SCALE,
  williams_r: { ticks: [-100, -80, -20, 0], guides: [-80, -20], format: asPercent },
}

function plotValue(value: StudyValue): number | null {
  return typeof value === 'bigint' ? tickPrice(value) : value
}
type ChartObservation = KagiSegment | PointFigureBox
type Plot = {
  left: number; right: number; top: number; bottom: number; high: number; low: number
  observedRight?: number
  barAt?: (x: number) => number
  pointAt?: (x: number, y: number) => number | null
}
type DrawingTools = {
  core: MarketCore
  saved?: MeasuredDrawing
  annotations: readonly ChartAnnotation[]
  busy: boolean
  save: (drawing: MeasuredDrawing | null) => Promise<void>
  saveAnnotation: (before: ChartAnnotation | undefined, after: ChartAnnotation | undefined) => Promise<void>
}
const UP = '#68d7b1',
  DOWN = '#ec817e',
  UNCHANGED = '#93a19e',
  GOLD = '#e8ba70',
  LILAC = '#b59be6',
  CLOSE_LINE = '#55b5ee'
const chartNames: Record<ChartType, string> = {
  candles: 'candlestick',
  'hollow-candles': 'hollow candlestick',
  'volume-candles': 'volume-weighted candlestick',
  equivolume: 'EquiVolume',
  'volume-price-scatter': 'Close–volume scatter',
  line: 'close line',
  area: 'close area',
  'step-line': 'step line',
  baseline: 'baseline',
  'close-change': 'close-change histogram',
  'close-waterfall': 'close waterfall',
  'true-range': 'True Range histogram',
  'candle-range-breakdown': 'Candle range breakdown',
  'opening-gap': 'Opening gaps',
  'gap-and-body': 'Gap and body contributions',
  'high-low-band': 'high-low band',
  'rebased-percent': 'rebased percent change',
  drawdown: 'peak-to-trough drawdown',
  'drawdown-episodes': 'drawdown episodes',
  'time-underwater': 'Time Underwater',
  'confirmed-swings': 'confirmed close swing',
  'close-distribution': 'close distribution',
  'return-distribution': 'return distribution',
  'return-ecdf': 'cumulative return distribution',
  'return-lag': 'return lag scatter',
  'return-lag-correlation': 'return lag correlation',
  'monthly-seasonality': 'monthly seasonality',
  'annual-return-paths': 'annual return paths',
  'normal-qq': 'Normal Q–Q',
  ohlc: 'OHLC bar',
  'heikin-ashi': 'Heikin-Ashi',
  renko: 'Renko',
  'three-line-break': 'Three Line Break',
  kagi: 'Kagi',
  'point-and-figure': 'Point and Figure',
}
const DISPLACED_STUDY_CHART_TYPES = new Set<ChartType>([
  'candles', 'hollow-candles', 'volume-candles', 'line', 'area', 'step-line',
  'baseline', 'high-low-band', 'ohlc', 'heikin-ashi',
])

function hollowCandleColor(close: number, previousClose: number | undefined) {
  if (previousClose === undefined || close === previousClose) return UNCHANGED
  return close > previousClose ? UP : DOWN
}
function priceMoveColor(difference?: bigint) {
  if (difference === undefined || difference === 0n) return UNCHANGED
  return difference > 0n ? UP : DOWN
}
const defaultView = (n: number) => ({ end: n, count: Math.min(n, 60) })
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

function visibleBarAt(bars: Bar[], timestamp: number, start: number, end: number, latest = false) {
  let low = start
  let high = end
  while (low < high) {
    const mid = (low + high) >>> 1
    const time = bars[mid].time
    if (time < timestamp || (latest && time === timestamp)) low = mid + 1
    else high = mid
  }
  const index = latest ? low - 1 : low
  return index >= start && index < end && bars[index].time === timestamp ? index : null
}

function sameDrawing(first?: MeasuredDrawing, second?: MeasuredDrawing) {
  if (!first || !second) return first === second
  return first.start.time === second.start.time && first.start.ticks === second.start.ticks &&
    first.end.time === second.end.time && first.end.ticks === second.end.ticks
}
function drawStudyLine(
  ctx: CanvasRenderingContext2D, series: Series, start: number, end: number,
  x: (index: number) => number, y: (value: number) => number, color: string, radius: number,
  stepped = false,
) {
  ctx.beginPath()
  ctx.lineWidth = 1.5
  ctx.strokeStyle = color
  const isolated: [number, number][] = []
  let points = 0
  for (let index = start; index <= end; index++) {
    const value = index === end ? null : series[index]
    if (value == null) {
      if (points === 1) isolated.push([x(index - 1), y(series[index - 1]!)])
      points = 0
    } else {
      if (points === 0) ctx.moveTo(x(index), y(value))
      else {
        if (stepped && series[index - 1] !== value) ctx.lineTo(x(index), y(series[index - 1]!))
        ctx.lineTo(x(index), y(value))
      }
      points++
    }
  }
  ctx.stroke()
  if (isolated.length) {
    ctx.beginPath()
    ctx.fillStyle = color
    for (const [cx, cy] of isolated) {
      ctx.moveTo(cx + radius, cy)
      ctx.arc(cx, cy, radius, 0, Math.PI * 2)
    }
    ctx.fill()
  }
}

function projectStudyLine(
  series: StudyValue[], sourceIndices: number[] | undefined, displayedIndices?: (number | null)[],
): Series {
  if (displayedIndices) {
    const plotted: Series = Array(series.length).fill(null)
    displayedIndices.forEach((displayedIndex, sourceIndex) => {
      if (displayedIndex !== null) plotted[displayedIndex] = plotValue(series[sourceIndex])
    })
    return plotted
  }
  return sourceIndices ? sourceIndices.map(index => plotValue(series[index])) : series.map(plotValue)
}

function drawCloud(
  ctx: CanvasRenderingContext2D, lines: readonly PlottedPriceLine[], start: number, end: number,
  x: (index: number) => number, y: (value: number) => number,
) {
  const [a, b] = lines
  const rising = new Path2D(), falling = new Path2D()
  function band(path: Path2D, left: number, right: number, a0: number, a1: number, b0: number, b1: number) {
    path.moveTo(left, y(a0))
    path.lineTo(right, y(a1))
    path.lineTo(right, y(b1))
    path.lineTo(left, y(b0))
    path.closePath()
  }
  for (let i = start + 1; i < end; i++) {
    const a0 = a.series[i - 1], a1 = a.series[i], b0 = b.series[i - 1], b1 = b.series[i]
    if (a0 == null || a1 == null || b0 == null || b1 == null) continue
    const first = a0 - b0, last = a1 - b1
    const left = x(i - 1), right = x(i)
    if (first * last < 0) {
      const fraction = first / (first - last)
      const cross = left + fraction * (right - left)
      const value = a0 + fraction * (a1 - a0)
      band(first > 0 ? rising : falling, left, cross, a0, value, b0, value)
      band(last > 0 ? rising : falling, cross, right, value, a1, value, b1)
    } else {
      band(first + last >= 0 ? rising : falling, left, right, a0, a1, b0, b1)
    }
  }
  ctx.fillStyle = 'rgba(120, 204, 179, 0.22)'
  ctx.fill(rising)
  ctx.fillStyle = 'rgba(236, 154, 147, 0.22)'
  ctx.fill(falling)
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
  drawing: MeasuredDrawing | undefined,
  annotations: readonly ChartAnnotation[],
  markerTimeline: readonly TimeColumn[],
  drawingLevels: {
    fans: ReadonlyMap<string, readonly GannFanLevel[]>
    boxes: ReadonlyMap<string, readonly DrawingEndpoint[]>
    fibonacciChannels: ReadonlyMap<string, readonly FibonacciChannelLevel[]>
    fibonacciRadial: ReadonlyMap<string, readonly FibonacciCircleLevel[]>
  },
  type: ChartType,
  equivolumeOffsets: readonly bigint[] | undefined,
  baselineTicks: number,
  closeChanges: CloseChangeSeries | undefined,
  openingGaps: OpeningGapSeries | undefined,
  gapAndBody: GapAndBodySeries | undefined,
  trueRanges: TrueRangeSeries | undefined,
  candleRanges: CandleRangeSeries | undefined,
  derivedPlot: Series | undefined,
  swings: SwingSeries | undefined,
  closeDistributions: CloseDistributionSeries | undefined,
  bandSeconds: number | undefined,
  timeframe: TimeframeView | undefined,
  kagi: KagiLayout | undefined,
  pointFigure: PointFigureLayout | undefined,
  activePrice: number | undefined,
  studies: PlottedStudy[],
  priceLines: readonly PlottedPriceLine[],
  cloudLines: readonly PlottedPriceLine[] | undefined,
  activeStudyValues: (number | null)[][],
  scatter: ReturnType<typeof priceVolumeScatter>,
): Plot | undefined {
  const ctx = canvas.getContext('2d')
  if (!ctx || width < 80 || height < 100) return
  const dpr = Math.min(window.devicePixelRatio || 1, 3)
  canvas.width = Math.round(width * dpr)
  canvas.height = Math.round(height * dpr)
  ctx.scale(dpr, dpr)
  if (type === 'volume-price-scatter') {
    drawPriceVolumeScatter(ctx, scatter, active)
    return scatter
  }
  const baseline = type === 'baseline' ? baselineTicks / 1e6 : undefined
  const rangeHistogram = type === 'true-range'
  const histogram = type === 'close-change' || rangeHistogram
  const waterfall = type === 'close-waterfall'
  const histogramTicks = (index: number) =>
    rangeHistogram ? trueRanges?.values[index]?.rangeTicks : closeChanges?.values[index]
  const openingGapChart = type === 'opening-gap'
  const percentAxis = type === 'rebased-percent' || type === 'drawdown'
  const durationAxis = type === 'time-underwater'
  const candleRangeChart = type === 'candle-range-breakdown'
  const gapBodyChart = type === 'gap-and-body'
  const derivedAxis = histogram || percentAxis || durationAxis || candleRangeChart || gapBodyChart
  const derivedValue = (index: number) => {
    if (histogram) return plotValue(histogramTicks(index) ?? null)
    if (candleRangeChart) return plotValue(candleRanges?.values[index]?.total ?? null)
    if (gapBodyChart) return plotValue(gapAndBody?.values[index]?.total ?? null)
    return derivedPlot?.[index] ?? null
  }
  const volumeWeighted = type === 'volume-candles'
  const hollowCandles = type === 'hollow-candles'
  const rangeBand = type === 'high-low-band'
  const swingChart = type === 'confirmed-swings'
  const distributionChart = type === 'close-distribution'
  const continuitySeconds = swings?.seconds ?? bandSeconds
  function consecutive(index: number) {
    if (continuitySeconds === undefined || bars[index].time - bars[index - 1].time !== continuitySeconds) return false
    if (!timeframe) return true
    const previous = timeframe.buckets[index - 1]
    const current = timeframe.buckets[index]
    return previous.expectedBars === previous.observedBars && current.expectedBars === current.observedBars
  }
  const closeTrace = type === 'line' || type === 'area' || type === 'step-line' || baseline !== undefined
  const isPriceMovement = type === 'renko' || type === 'three-line-break'
  const closeBased = isPriceMovement || kagi !== undefined || pointFigure !== undefined
  const left = 10,
    top = 19,
    bottom = height - 28 - 110 * studies.length,
    volTop = top + (bottom - top) * 0.8,
    priceBottom = closeBased || equivolumeOffsets ? bottom : volTop - 13
  const start = view.end - view.count
  const projectedSlots = cloudLines && view.end === bars.length ? ICHIMOKU_DISPLACEMENT_BARS : 0
  const cloudEnd = view.end + projectedSlots
  let low = derivedAxis ? 0 : Infinity,
    high = derivedAxis ? 0 : -Infinity,
    maxVol = 0
  for (let i = start; i < view.end; i++) {
    if (derivedAxis) {
      const value = derivedValue(i)
      if (value !== null) {
        low = Math.min(low, value)
        high = Math.max(high, value)
      }
      const gap = gapAndBody?.values[i]?.gap
      if (gap !== undefined) {
        const intermediate = tickPrice(gap)
        low = Math.min(low, intermediate)
        high = Math.max(high, intermediate)
      }
      continue
    }
    const b = bars[i]
    const prior = openingGaps?.values[i]?.priorClose
    if (prior !== undefined) {
      low = Math.min(low, tickPrice(prior))
      high = Math.max(high, tickPrice(prior))
    }
    if (waterfall && closeChanges?.values[i] != null) {
      low = Math.min(low, bars[i - 1].close)
      high = Math.max(high, bars[i - 1].close)
    }
    const pivot = swings?.values[i]
    if (pivot) {
      low = Math.min(low, tickPrice(pivot.close))
      high = Math.max(high, tickPrice(pivot.close))
    }
    const distribution = closeDistributions?.values[i]
    if (distribution) {
      low = Math.min(low, tickPrice(distribution.minimum))
      high = Math.max(high, tickPrice(distribution.maximum))
    }
    const closeBounds = closeTrace || distributionChart || waterfall
    low = Math.min(low, openingGapChart ? b.open : closeBounds ? b.close : b.low, sma[i] ?? Infinity, ema[i] ?? Infinity)
    high = Math.max(high, openingGapChart ? b.open : closeBounds ? b.close : b.high, sma[i] ?? -Infinity, ema[i] ?? -Infinity)
    for (const { series } of priceLines) {
      const value = series[i]
      if (value != null) {
        low = Math.min(low, value)
        high = Math.max(high, value)
      }
    }
  }
  for (const { series } of cloudLines ?? []) {
    for (let index = start; index < cloudEnd; index++) {
      const value = series[index]
      if (value != null) {
        low = Math.min(low, value)
        high = Math.max(high, value)
      }
    }
  }
  if (baseline !== undefined) {
    low = Math.min(low, baseline)
    high = Math.max(high, baseline)
  }
  const delta =
    high === low
      ? Math.max(Math.abs(high) * 0.00001, 0.000001)
      : (high - low) * 0.07
  if (durationAxis) {
    high = Math.max(1, high + delta)
    low = 0
  } else if (candleRangeChart) {
    high += delta
  } else {
    high += delta
    low -= delta
  }
  ctx.font = '10px "IBM Plex Mono", Consolas, monospace'
  const tickDigits = clamp(Math.ceil(-Math.log10((high - low) / 5)), 2, 7)
  const tickFormat = new Intl.NumberFormat('en-US', {
    minimumFractionDigits: 2,
    maximumFractionDigits: tickDigits,
  })
  const ticksY = Array.from({ length: 6 }, (_, t) =>
    tickFormat.format(high - ((high - low) * t) / 5) + (percentAxis ? '%' : durationAxis ? ' s' : ''),
  )
  const studyPanels = studies.map(study => {
    const fixedScale = FIXED_STUDY_SCALES[study.kind]
    if (fixedScale) return { ...study, ...fixedScale, low: fixedScale.ticks[0], high: fixedScale.ticks.at(-1)! }
    const guides = study.guides ?? (study.kind === 'bb_percent_b' ? [0, 100] : study.zeroLine ? [0] : [])
    let low = Math.min(0, ...guides)
    let high = Math.max(0, ...guides)
    for (const { series } of study.lines) {
      for (let index = start; index < view.end; index++) {
        const value = series[index]
        if (value == null) continue
        low = Math.min(low, value)
        high = Math.max(high, value)
      }
    }
    if (low === high) {
      high = 1
      if (study.zeroLine) low = -1
    }
    const ticks = guides.length ? [low, ...guides, high] : [low, (low + high) / 2, 0, high]
    const format = study.unit === 'volume' ? volume : study.unit ? price : (value: number) => price(value) + '%'
    return { ...study, low, high, ticks: [...new Set(ticks)].sort((a, b) => a - b), format, guides }
  })
  const studyLabels = studyPanels.flatMap(panel => panel.ticks.map(panel.format))
  const closeLabel = percentAxis ? '0%' : durationAxis ? '0 s' : histogram || candleRangeChart || gapBodyChart ? '0' :
    price(openingGapChart ? bars[view.end - 1].open : bars[view.end - 1].close)
  const axisWidth = Math.max(
    64,
    ...[closeLabel, ...ticksY, ...studyLabels].map(
      (label) => Math.ceil(ctx.measureText(label).width) + 14,
    ),
  )
  const right = width - Math.min(axisWidth, width / 2),
    dx = (right - left) / (view.count + projectedSlots)
  const observedRight = projectedSlots ? left + view.count * dx : undefined
  const y = (v: number) =>
    top + ((high - v) / (high - low)) * (priceBottom - top)
  const equi = equivolumeOffsets && equivolumeLayout(equivolumeOffsets, start, view.end, left, right)
  const x = equi?.center ?? ((i: number) => left + (i - start + 0.5) * dx)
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
  let lastTickTime: number | undefined
  for (let j = 0; j < ticks; j++) {
    const i = equi ? equi.barAt(left + (right - left) * (j + 0.5) / ticks)
      : start + Math.floor(((view.count - 1) * j) / Math.max(1, ticks - 1))
    const at = x(i)
    const tickTime = bars[i].time
    if (!equi || tickTime !== lastTickTime) line(at, top, at, bottom, '#232b2e')
    if (tickTime === lastTickTime) continue
    lastTickTime = tickTime
    const date = new Date(tickTime * 1000)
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
    ctx.fillText(label, clamp(at - span / 2, left, right - span), bottom + 15)
  }
  if (cloudLines) drawCloud(ctx, cloudLines, start, cloudEnd, x, y)
  if (observedRight !== undefined) {
    ctx.setLineDash([3, 4])
    line(observedRight, top, observedRight, bottom, '#576663')
    ctx.setLineDash([])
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
    lowestClose: number
    highestClose: number
  }[] = []
  if (kagi) {
    function kagiLine(x1: number, y1: number, x2: number, y2: number, thick: boolean) {
      ctx!.lineWidth = thick ? 3 : 1.2
      line(x1, y1, x2, y2, thick ? UP : DOWN)
    }
    for (let index = start; index < view.end; index++) {
      const { segments, change } = kagi.columns[index]
      const first = segments[0]
      const last = segments[segments.length - 1]
      const at = x(index), from = y(tickPrice(first.fromTicks)), to = y(tickPrice(last.toTicks))
      if (index > start) kagiLine(x(index - 1), from, at, from, first.thickBefore)
      if (change?.weightChangeTicks != null) {
        const level = y(tickPrice(change.weightChangeTicks))
        kagiLine(at, from, at, level, first.thickBefore)
        kagiLine(at, level, at, to, !first.thickBefore)
      } else {
        kagiLine(at, from, at, to, first.thickBefore)
      }
    }
    ctx.lineWidth = 1
  }
  if (pointFigure) {
    const radius = Math.min(8, dx * 0.35, Math.abs(y(pointFigure.size) - y(0)) * 0.35)
    for (let index = start; index < view.end; index++) {
      const axis = x(index)
      for (const box of pointFigure.columns[index]) {
        const level = y(tickPrice(box.levelTicks))
        const rising = box.mark === 'X'
        const color = rising ? UP : DOWN
        if (radius < 1.5) {
          ctx.fillStyle = color
          ctx.fillRect(axis, level, 1, 1)
        } else if (rising) {
          line(axis - radius, level - radius, axis + radius, level + radius, color)
          line(axis - radius, level + radius, axis + radius, level - radius, color)
        } else {
          ctx.strokeStyle = color
          ctx.beginPath()
          ctx.arc(axis, level, radius, 0, 2 * Math.PI)
          ctx.stroke()
        }
      }
    }
  }
  if (isPriceMovement) {
    // At dense zoom levels show the last complete price movement in each plotted column.
    for (let first = start; first < view.end; first += stride) {
      const index = Math.min(first + stride, view.end) - 1
      const brick = bars[index]
      const open = y(brick.open)
      const close = y(brick.close)
      const width = Math.max(1, dx * 0.88)
      ctx.fillStyle = brick.close > brick.open ? UP : DOWN
      ctx.fillRect(x(index) - width / 2, Math.min(open, close), width, Math.max(1, Math.abs(open - close)))
    }
  }
  if (equi) {
    // Merge subpixel boxes sharing a column and retain the contributing price extremes.
    for (let first = start; first < view.end;) {
      const left = equi.edge(first)
      let right = equi.edge(first + 1)
      if (right === left) {
        first++
        continue
      }
      const pixel = Math.floor((left + right) / 2)
      let high = bars[first].high
      let low = bars[first].low
      let close = bars[first].close
      let next = first + 1
      for (; next < view.end; next++) {
        const edge = equi.edge(next + 1)
        if (Math.floor((right + edge) / 2) !== pixel) break
        if (edge > right) {
          high = Math.max(high, bars[next].high)
          low = Math.min(low, bars[next].low)
          close = bars[next].close
        }
        right = edge
      }
      ctx.fillStyle = hollowCandleColor(close, bars[first - 1]?.close)
      ctx.fillRect(left, y(high), right - left, Math.max(1, y(low) - y(high)))
      first = next
    }
  }
  for (let first = start; !closeBased && !equi && first < view.end;) {
    const end = Math.min(first + stride, view.end)
    let last = end - 1
    if (rangeBand) {
      last = first
      while (last + 1 < end && consecutive(last + 1)) last++
    }
    let hi = bars[first].high,
      lo = bars[first].low,
      vol = 0,
      lowestClose = first,
      highestClose = first
    for (let i = first; i <= last; i++) {
      hi = Math.max(hi, bars[i].high)
      lo = Math.min(lo, bars[i].low)
      vol += bars[i].volume
      if (bars[i].close < bars[lowestClose].close) lowestClose = i
      if (bars[i].close > bars[highestClose].close) highestClose = i
    }
    groups.push({
      first,
      last,
      open: bars[first].open,
      close: bars[last].close,
      high: hi,
      low: lo,
      volume: vol,
      lowestClose,
      highestClose,
    })
    maxVol = Math.max(maxVol, vol)
    first = last + 1
  }
  for (const b of groups) {
    const axis = (x(b.first) + x(b.last)) / 2,
      w = Math.max(1, dx * (b.last - b.first + 1) * 0.68)
    const col = hollowCandles ? hollowCandleColor(b.close, bars[b.first - 1]?.close)
      : b.close >= b.open ? UP : DOWN
    ctx.fillStyle = col
    if (hollowCandles) {
      const bodyTop = y(Math.max(b.open, b.close))
      const bodyBottom = y(Math.min(b.open, b.close))
      const bodyLeft = axis - w / 2
      line(axis, y(b.high), axis, bodyTop, col)
      line(axis, bodyBottom, axis, y(b.low), col)
      if (b.close > b.open) {
        ctx.strokeRect(bodyLeft, bodyTop, w, bodyBottom - bodyTop)
      } else if (b.close < b.open) {
        ctx.fillRect(bodyLeft, bodyTop, w, bodyBottom - bodyTop)
      } else {
        line(bodyLeft, bodyTop, axis + w / 2, bodyTop, col)
      }
    } else if (!closeTrace && !derivedAxis && !rangeBand && !swingChart && !distributionChart && !openingGapChart && !waterfall) {
      line(axis, y(b.high), axis, y(b.low), col)
      const open = y(b.open), close = y(b.close)
      if (type === 'ohlc') {
        line(axis - w / 2, open, axis, open, col)
        line(axis, close, axis + w / 2, close, col)
      } else if (!volumeWeighted || b.volume > 0) {
        const bodyWidth = volumeWeighted ? w * (b.volume / maxVol) : w
        ctx.fillRect(axis - bodyWidth / 2, Math.min(open, close), bodyWidth,
          Math.max(1.2, Math.abs(open - close)))
      }
    }
    const h = maxVol > 0 ? (b.volume / maxVol) * (bottom - volTop) : 0
    ctx.globalAlpha = 0.46
    ctx.fillRect(axis - w / 2, bottom - h, w, h)
    ctx.globalAlpha = 1
  }
  if (openingGapChart) {
    const cap = Math.max(2, Math.min(8, dx * 0.35))
    ctx.lineWidth = 1.5
    for (let first = start; first < view.end; first += stride) {
      const index = Math.min(first + stride, view.end) - 1
      const axis = x(index)
      const open = y(bars[index].open)
      const gap = openingGaps?.values[index]
      const color = priceMoveColor(gap?.difference)
      if (!gap) {
        ctx.fillStyle = color
        ctx.beginPath()
        ctx.arc(axis, open, 2, 0, Math.PI * 2)
        ctx.fill()
        continue
      }
      if (gap.difference !== 0n) {
        const prior = y(tickPrice(gap.priorClose))
        line(Math.max(left, axis - cap), prior, axis, prior, color)
        line(axis, prior, axis, open, color)
      }
      line(axis, open, Math.min(right, axis + cap), open, color)
    }
  }
  if (closeDistributions) {
    const width = Math.max(2, Math.min(14, dx * 0.7))
    for (let index = start; index < view.end; index++) {
      const distribution = closeDistributions.values[index]
      if (!distribution) continue
      const center = x(index)
      const left = center - width / 2
      const right = center + width / 2
      const maximum = y(tickPrice(distribution.maximum))
      const upper = y(tickPrice(distribution.upperQuartile))
      const median = y(tickPrice(distribution.median))
      const lower = y(tickPrice(distribution.lowerQuartile))
      const minimum = y(tickPrice(distribution.minimum))
      const cap = width / 3
      line(center, maximum, center, upper, LILAC)
      line(center, lower, center, minimum, LILAC)
      line(center - cap, maximum, center + cap, maximum, LILAC)
      line(center - cap, minimum, center + cap, minimum, LILAC)
      const height = Math.max(1, lower - upper)
      ctx.fillStyle = 'rgba(181, 155, 230, 0.25)'
      ctx.fillRect(left, upper, width, height)
      ctx.strokeRect(left, upper, width, height)
      line(left, median, right, median, GOLD)
    }
  }
  if (rangeBand) {
    const center = (group: typeof groups[number]) => (x(group.first) + x(group.last)) / 2
    for (let first = 0; first < groups.length;) {
      let end = first + 1
      while (end < groups.length && consecutive(groups[end].first)) end++
      const initial = groups[first]
      const leftmost = center(initial)
      ctx.fillStyle = 'rgba(85, 181, 238, 0.2)'
      if (end === first + 1) {
        const width = Math.max(1, dx * (initial.last - initial.first + 1) * 0.5)
        ctx.fillRect(leftmost - width / 2, y(initial.high), width,
          Math.max(1, y(initial.low) - y(initial.high)))
      } else {
        ctx.beginPath()
        ctx.moveTo(x(initial.first), y(initial.high))
        for (let index = first; index < end; index++) {
          const group = groups[index]
          if (index !== first) ctx.lineTo(x(group.first), y(group.high))
          if (group.first !== group.last) ctx.lineTo(x(group.last), y(group.high))
        }
        for (let index = end - 1; index >= first; index--) {
          const group = groups[index]
          ctx.lineTo(x(group.last), y(group.low))
          if (group.first !== group.last) ctx.lineTo(x(group.first), y(group.low))
        }
        ctx.closePath()
        ctx.fill()
      }
      if (initial.first === groups[end - 1].last) {
        ctx.fillStyle = CLOSE_LINE
        ctx.beginPath()
        ctx.arc(leftmost, y(initial.close), 2, 0, Math.PI * 2)
        ctx.fill()
      } else {
        // A dense group can hold multiple observed closes on the same display pixel.
        ctx.beginPath()
        ctx.strokeStyle = CLOSE_LINE
        ctx.lineWidth = 2
        ctx.moveTo(x(initial.first), y(bars[initial.first].close))
        for (let index = first; index < end; index++) {
          const group = groups[index]
          const closes = [...new Set([group.first, group.lowestClose, group.highestClose, group.last])].sort((a, b) => a - b)
          for (const position of closes) ctx.lineTo(x(position), y(bars[position].close))
        }
        ctx.stroke()
      }
      first = end
    }
  }
  if (swingChart) {
    ctx.beginPath()
    ctx.strokeStyle = '#54616a'
    ctx.lineWidth = 1
    for (let index = start; index < view.end; index++) {
      const px = x(index)
      const py = y(bars[index].close)
      if (index === start || !consecutive(index)) ctx.moveTo(px, py)
      else ctx.lineTo(px, py)
    }
    ctx.stroke()
    let previous: [number, number] | undefined
    for (let index = start; index < view.end; index++) {
      if (index === start || !consecutive(index)) previous = undefined
      const pivot = swings?.values[index]
      if (!pivot) continue
      const px = x(index)
      const py = y(tickPrice(pivot.close))
      if (previous) line(previous[0], previous[1], px, py, CLOSE_LINE)
      ctx.beginPath()
      ctx.fillStyle = pivot.side === 'high' ? UP : DOWN
      ctx.arc(px, py, 4, 0, Math.PI * 2)
      ctx.fill()
      previous = [px, py]
    }
  }
  if (derivedAxis) {
    const zero = y(0)
    line(left, zero, right, zero, '#899eb0')
    ctx.fillStyle = '#a2b4af'
    ctx.fillText(closeLabel, right + 7, zero)
  }
  if (derivedPlot) {
    if (type === 'drawdown') {
      const zero = y(0)
      ctx.fillStyle = 'rgba(236, 129, 126, 0.18)'
      let open = false
      for (let index = start; index <= view.end; index++) {
        const value = index === view.end ? null : derivedPlot[index]
        if (value != null) {
          if (!open) {
            ctx.beginPath()
            ctx.moveTo(x(index), zero)
            open = true
          }
          ctx.lineTo(x(index), y(value))
        } else if (open) {
          ctx.lineTo(x(index - 1), zero)
          ctx.closePath()
          ctx.fill()
          open = false
        }
      }
    }
    drawStudyLine(ctx, derivedPlot, start, view.end, x, y, type === 'drawdown' || durationAxis ? DOWN : CLOSE_LINE, 3)
  }
  if (histogram) {
    const zero = y(0)
    const barWidth = Math.max(1, dx * 0.68)
    for (let index = start; index < view.end; index++) {
      const ticks = histogramTicks(index)
      if (ticks == null) continue
      const level = y(tickPrice(ticks))
      ctx.fillStyle = ticks > 0n ? (rangeHistogram ? CLOSE_LINE : UP) : ticks < 0n ? DOWN : '#a2b4af'
      ctx.fillRect(x(index) - barWidth / 2, ticks === 0n ? zero - 0.5 : Math.min(level, zero),
        barWidth, Math.max(1, Math.abs(level - zero)))
    }
  }
  if (candleRangeChart && candleRanges) {
    const barWidth = Math.max(1, dx * 0.68)
    for (let index = start; index < view.end; index++) {
      const range = candleRanges.values[index]
      if (!range) continue
      const xLeft = x(index) - barWidth / 2
      if (range.total === 0n) {
        ctx.fillStyle = '#a2b4af'
        ctx.fillRect(xLeft, y(0) - 0.5, barWidth, 1)
        continue
      }
      const bodyHeight = range.body < 0n ? -range.body : range.body
      const segments = [
        [range.lowerWick, '#829bd6'],
        [bodyHeight, range.body < 0n ? DOWN : UP],
        [range.upperWick, '#c2a3db'],
      ] as const
      let bottomTicks = 0n
      for (const [size, color] of segments) {
        const bottom = y(tickPrice(bottomTicks))
        bottomTicks += size
        const top = y(tickPrice(bottomTicks))
        ctx.fillStyle = color
        ctx.fillRect(xLeft, top, barWidth, bottom - top)
      }
    }
  }
  if (waterfall && closeChanges) {
    const half = Math.max(1, dx * 0.68) / 2
    for (let index = Math.max(start, 1); index < view.end; index++) {
      const change = closeChanges.values[index]
      if (change == null) continue
      const from = y(bars[index - 1].close)
      const to = y(bars[index].close)
      const left = x(index) - half
      if (index > start && closeChanges.values[index - 1] != null)
        line(x(index - 1) + half, from, left, from, UNCHANGED)
      ctx.fillStyle = priceMoveColor(change)
      ctx.fillRect(left, change === 0n ? from - 0.5 : Math.min(from, to), half * 2, Math.max(1, Math.abs(from - to)))
    }
  }
  if (gapBodyChart && gapAndBody) {
    const width = Math.max(1, dx * 0.34)
    const zero = y(0)
    for (let index = start; index < view.end; index++) {
      const value = gapAndBody.values[index]
      if (!value) continue
      const axis = x(index)
      const gap = y(tickPrice(value.gap))
      const total = y(tickPrice(value.total))
      ctx.fillStyle = '#8bb8eb'
      ctx.fillRect(axis - width, value.gap === 0n ? zero - 0.5 : Math.min(zero, gap),
        width, Math.max(1, Math.abs(zero - gap)))
      ctx.fillStyle = '#f3b17a'
      ctx.fillRect(axis, value.body === 0n ? gap - 0.5 : Math.min(gap, total),
        width, Math.max(1, Math.abs(gap - total)))
    }
  }
  if (closeTrace) {
    ctx.beginPath()
    ctx.strokeStyle = CLOSE_LINE
    ctx.lineWidth = 2
    let prior = y(bars[start].close)
    const fill = baseline === undefined ? undefined : new Path2D()
    fill?.moveTo(x(start), prior)
    ctx.moveTo(x(start), prior)
    for (const { first, last, lowestClose, highestClose } of groups) {
      const indices = first === last ? [first] :
        [...new Set([first, lowestClose, highestClose, last])].sort((a, b) => a - b)
      for (const index of indices) {
        if (index === start) continue
        const axis = x(index)
        if (type === 'step-line') ctx.lineTo(axis, prior)
        prior = y(bars[index].close)
        ctx.lineTo(axis, prior)
        fill?.lineTo(axis, prior)
      }
    }
    if (fill && baseline !== undefined) {
      const reference = y(baseline)
      fill.lineTo(x(view.end - 1), reference)
      fill.lineTo(x(start), reference)
      fill.closePath()
      // Draw the line first, then clip the same fill path to both sides of the reference.
      ctx.stroke()
      for (const [from, to, color] of [
        [top, reference, 'rgba(104, 215, 177, 0.20)'],
        [reference, priceBottom, 'rgba(236, 129, 126, 0.20)'],
      ] as const) {
        ctx.save()
        ctx.beginPath()
        ctx.rect(left, from, right - left, to - from)
        ctx.clip()
        ctx.fillStyle = color
        ctx.fill(fill)
        ctx.restore()
      }
      ctx.lineWidth = 1
      line(left, reference, right, reference, '#899eb0')
    } else {
      ctx.stroke()
    }
    if (type === 'area' && view.count > 1) {
      ctx.lineTo(x(view.end - 1), priceBottom)
      ctx.lineTo(x(start), priceBottom)
      ctx.closePath()
      ctx.fillStyle = 'rgba(85, 181, 238, 0.18)'
      ctx.fill()
    }
    if (view.count === 1) {
      ctx.fillStyle = CLOSE_LINE
      ctx.beginPath()
      ctx.arc(x(start), y(bars[start].close), 3, 0, Math.PI * 2)
      ctx.fill()
    }
  }
  for (const [values, color] of derivedAxis ? [] : [[sma, GOLD], [ema, LILAC]] as const) {
    ctx.beginPath()
    ctx.strokeStyle = color
    ctx.lineWidth = 1.5
    let begun = false
    for (const group of groups) {
      const i = group.last,
        val = values[i]
      if (val == null) continue
      if (begun) ctx.lineTo(x(i), y(val))
      else ctx.moveTo(x(i), y(val))
      begun = true
    }
    ctx.stroke()
  }
  for (const { color, series } of cloudLines ?? []) {
    drawStudyLine(ctx, series, start, cloudEnd, x, y, color, 1.5)
  }
  for (const { color, series, stepped, dots } of derivedAxis ? [] : priceLines) {
    if (!dots) {
      drawStudyLine(ctx, series, start, view.end, x, y, color, 2, stepped)
      continue
    }
    ctx.beginPath()
    ctx.fillStyle = color
    const radius = 2.5
    for (let index = start; index < view.end; index++) {
      const value = series[index]
      if (value == null) continue
      const column = x(index), row = y(value)
      ctx.moveTo(column + radius, row)
      ctx.arc(column, row, radius, 0, 2 * Math.PI)
    }
    ctx.fill()
  }
  if (!derivedAxis) {
    const last = bars[view.end - 1]
    const at = y(openingGapChart ? last.open : last.close)
    let tag = last.close >= last.open ? UP : DOWN
    const lastGroup = groups.at(-1)
    if (hollowCandles && lastGroup) tag = hollowCandleColor(last.close, bars[lastGroup.first - 1]?.close)
    if (equi) tag = hollowCandleColor(last.close, bars[view.end - 2]?.close)
    if (openingGapChart) tag = priceMoveColor(openingGaps?.values[view.end - 1]?.difference)
    if (waterfall) tag = priceMoveColor(closeChanges?.values[view.end - 1] ?? undefined)
    ctx.setLineDash([3, 4])
    ctx.lineWidth = 0.8
    line(left, at, right, at, tag)
    ctx.setLineDash([])
    ctx.fillStyle = tag
    ctx.fillRect(right, at - 9, width - right, 18)
    ctx.fillStyle = '#0e1915'
    ctx.fillText(closeLabel, right + 6, at)
  }
  if (annotations.length) {
    ctx.save()
    ctx.beginPath()
    ctx.rect(left, top, right - left, priceBottom - top)
    ctx.clip()
    ctx.lineWidth = 1.25
    for (const annotation of annotations) {
      if (annotation.kind === 'price') {
        const price = annotation.ticks / 1e6
        if (price < low || price > high) continue
        const level = y(price)
        line(left, level, right, level, '#e4b96a')
      } else if (annotation.kind === 'anchored-vwap' || annotation.kind === 'anchored-twap' ||
        isRegressionAnnotation(annotation)) {
        // These data-derived drawings share the price-line projection.
        continue
      } else if (annotation.kind === 'time') {
        const column = markerColumn(markerTimeline, annotation.time)
        if (column === null || column < start - 0.5 || column > view.end - 0.5) continue
        const axis = x(column)
        line(axis, top, axis, priceBottom, '#ad9df5')
      } else if (annotation.kind === 'fibonacci-time-zones') {
        ctx.fillStyle = '#829bd6'
        for (const { multiplier, time } of fibonacciTimeZones(annotation.lower, annotation.upper)) {
          const column = markerColumn(markerTimeline, time)
          if (column === null || column < start - 0.5 || column > view.end - 0.5) continue
          const axis = x(column)
          line(axis, top, axis, priceBottom, '#829bd6')
          ctx.fillText(String(multiplier), Math.min(axis + 3, right - 15), top + 10)
        }
      } else if (annotation.kind === 'cyclic-lines') {
        const window = markerTimeWindow(markerTimeline, start - 0.5, view.end - 0.5)
        if (!window) continue
        for (const { time } of cyclicTimeLines(annotation.lower, annotation.upper, window.from, window.through)) {
          const column = markerColumn(markerTimeline, time)
          if (column === null || column < start - 0.5 || column > view.end - 0.5) continue
          const axis = x(column)
          line(axis, top, axis, priceBottom, '#70c0ab')
        }
      } else if (annotation.kind === 'sine-line' || annotation.kind === 'quadratic-curve' || annotation.kind === 'cubic-curve') {
        const window = markerTimeWindow(markerTimeline, start - 0.5, view.end - 0.5)
        if (!window) continue
        const points = annotation.kind === 'sine-line' ?
          sineLineCurve(annotation.start, annotation.end, window.from, window.through) :
          bezierCurve(annotation.points, window.from, window.through)
        let started = false
        ctx.beginPath()
        for (const point of points) {
          const column = markerColumn(markerTimeline, point.time)
          if (column === null) continue
          const axis = x(column)
          const value = y(point.ticks / 1e6)
          if (started) ctx.lineTo(axis, value)
          else ctx.moveTo(axis, value)
          started = true
        }
        if (started) {
          ctx.strokeStyle = annotation.kind === 'quadratic-curve' ? '#83cdbc' :
            annotation.kind === 'cubic-curve' ? '#aaa7ec' : '#da9eb9'
          ctx.stroke()
        }
      } else if (annotation.kind === 'price-range') {
        const upper = y(annotation.upper / 1e6)
        const lower = y(annotation.lower / 1e6)
        const first = Math.max(upper, top)
        const last = Math.min(lower, priceBottom)
        if (first >= last) continue
        ctx.fillStyle = 'rgba(224, 177, 102, 0.15)'
        ctx.fillRect(left, first, right - left, last - first)
        if (upper >= top) line(left, upper, right, upper, '#e0b166')
        if (lower <= priceBottom) line(left, lower, right, lower, '#e0b166')
      } else if (annotation.kind === 'time-range') {
        const first = markerTimeline[0]
        const last = markerTimeline.at(-1)
        if (!first || !last || annotation.upper < first.time || annotation.lower > last.time) continue
        const from = markerColumn(markerTimeline, annotation.lower)
        const to = markerColumn(markerTimeline, annotation.upper)
        const lower = from === null ? left : x(from)
        const upper = to === null ? right : x(to)
        const begin = Math.max(lower, left)
        const end = Math.min(upper, right)
        if (begin >= end) continue
        ctx.fillStyle = 'rgba(150, 161, 230, 0.15)'
        ctx.fillRect(begin, top, end - begin, priceBottom - top)
        if (from !== null && lower >= left) line(lower, top, lower, priceBottom, '#96a1e6')
        if (to !== null && upper <= right) line(upper, top, upper, priceBottom, '#96a1e6')
      } else if (annotation.kind === 'polyline') {
        ctx.strokeStyle = '#9aaef0'
        ctx.beginPath()
        let connected = false
        for (const point of annotation.points) {
          const column = markerColumn(markerTimeline, point.time)
          if (column === null) {
            connected = false
          } else {
            const price = y(point.ticks / 1e6)
            if (connected) ctx.lineTo(x(column), price)
            else ctx.moveTo(x(column), price)
            connected = true
          }
        }
        ctx.stroke()
      } else if (annotation.kind === 'triangle') {
        const [first, second, third] = annotation.points.map(point => markerColumn(markerTimeline, point.time))
        if (first === null || second === null || third === null) continue
        ctx.fillStyle = 'rgba(185, 153, 105, 0.15)'
        ctx.strokeStyle = '#b99969'
        ctx.beginPath()
        ctx.moveTo(x(first), y(annotation.points[0].ticks / 1e6))
        ctx.lineTo(x(second), y(annotation.points[1].ticks / 1e6))
        ctx.lineTo(x(third), y(annotation.points[2].ticks / 1e6))
        ctx.closePath()
        ctx.fill()
        ctx.stroke()
      } else if (annotation.kind === 'fibonacci-extension') {
        const anchor = annotation.points[2]
        const column = markerColumn(markerTimeline, anchor.time)
        const beforeHistory = markerTimeline.length > 0 && anchor.time < markerTimeline[0].time
        const from = beforeHistory ? left : column === null ? right : Math.max(left, x(column))
        if (from >= right) continue
        ctx.fillStyle = '#cbbce8'
        for (const { ticks, label } of fibonacciExtensions(annotation.points)) {
          const level = y(Number(ticks) / 1e6)
          if (level < top || level > priceBottom) continue
          line(from, level, right, level, '#cbbce8')
          ctx.fillText(label + ' ' + fixed(ticks, 6), from + 4, level - 7)
        }
      } else if (annotation.kind === 'fibonacci-fan' || annotation.kind === 'gann-fan') {
        const crossings = annotation.kind === 'fibonacci-fan' ? fibonacciFanLevels(annotation.start.ticks, annotation.end.ticks) : drawingLevels.fans.get(annotation.id)
        if (!crossings) continue
        const rays = fanRays(annotation.start, annotation.end, crossings, markerTimeline, x, y, { left, right, top, bottom: priceBottom })
        rays.forEach((ray, index) => {
          if (!ray) return
          const [[startX, startY], [endX, endY]] = ray
          const color = annotation.kind === 'fibonacci-fan' ? '#64c7b6' : index === 4 ? '#ecc877' : '#bbaee6'
          line(startX, startY, endX, endY, color)
        })
      } else if (annotation.kind === 'gann-box') {
        const levels = drawingLevels.boxes.get(annotation.id)
        const first = markerTimeline[0]
        const last = markerTimeline.at(-1)
        if (!levels || !first || !last || annotation.end.time < first.time || annotation.start.time > last.time) continue
        const from = markerColumn(markerTimeline, annotation.start.time)
        const to = markerColumn(markerTimeline, annotation.end.time)
        const begin = from === null ? left : Math.max(left, x(from))
        const end = to === null ? right : Math.min(right, x(to))
        const corners = [y(annotation.start.ticks / 1e6), y(annotation.end.ticks / 1e6)]
        const upper = Math.max(top, Math.min(...corners))
        const lower = Math.min(priceBottom, Math.max(...corners))
        if (begin >= end || upper >= lower) continue
        for (const [index, { time, ticks }] of levels.entries()) {
          const color = index === 0 || index === annotation.divisions ? '#7cbaad' : '#5c8d84'
          const column = markerColumn(markerTimeline, time)
          const level = y(ticks / 1e6)
          if (level >= upper && level <= lower) line(begin, level, end, level, color)
          if (column === null) continue
          const axis = x(column)
          if (axis >= begin && axis <= end) line(axis, upper, axis, lower, color)
        }
      } else if (annotation.kind === 'fibonacci-channel') {
        const levels = drawingLevels.fibonacciChannels.get(annotation.id)
        if (!levels) continue
        const [start, end] = annotation.points
        const rays = fibonacciChannelRays(start, end, levels, markerTimeline, x, y, { left, right, top, bottom: priceBottom })
        rays.forEach((ray, index) => {
          if (!ray) return
          const [[startX, startY], [endX, endY]] = ray
          line(startX, startY, endX, endY, index === 0 ? '#69b7c7' : '#978dc2')
        })
      } else if (annotation.kind === 'pitchfork' || annotation.kind === 'schiff-pitchfork' || annotation.kind === 'modified-schiff-pitchfork') {
        const rays = pitchforkRays(annotation.kind, annotation.points, markerTimeline, x, y, { left, right, top, bottom: priceBottom })
        const colors = {
          pitchfork: ['#bea2f2', '#8874af'],
          'schiff-pitchfork': ['#e8c076', '#b28c53'],
          'modified-schiff-pitchfork': ['#63cbc1', '#428e8c'],
        }[annotation.kind]
        rays.forEach((ray, index) => {
          if (!ray) return
          const [[startX, startY], [endX, endY]] = ray
          line(startX, startY, endX, endY, colors[index === 0 ? 0 : 1])
        })
      } else {
        const from = markerColumn(markerTimeline, annotation.start.time)
        const level = y(annotation.start.ticks / 1e6)
        if (annotation.kind === 'ray') {
          if (level < top || level > priceBottom) continue
          const beforeHistory = markerTimeline.length > 0 && annotation.start.time < markerTimeline[0].time
          const begin = beforeHistory ? left : from === null ? right : Math.max(left, x(from))
          if (begin < right) line(begin, level, right, level, '#83d1ef')
        } else if (annotation.kind === 'note') {
          if (from === null || level < top || level > priceBottom) continue
          const anchor = x(from)
          if (anchor < left || anchor > right) continue
          const labelWidth = Math.min(right - left - 12, Math.ceil(ctx.measureText(annotation.text).width))
          const labelStart = Math.min(anchor + 8, right - labelWidth - 6)
          const labelY = clamp(level, top + 9, priceBottom - 9)
          ctx.fillStyle = '#1e2834'
          ctx.fillRect(labelStart - 5, labelY - 8, labelWidth + 10, 16)
          ctx.fillStyle = '#f2dcad'
          ctx.beginPath()
          ctx.arc(anchor, level, 2, 0, Math.PI * 2)
          ctx.fill()
          ctx.fillText(annotation.text, labelStart, labelY, labelWidth)
        } else {
          const to = markerColumn(markerTimeline, annotation.end.time)
          if (from === null || to === null) continue
          const x1 = x(from)
          const x2 = x(to)
          const y2 = y(annotation.end.ticks / 1e6)
          if (annotation.kind === 'rectangle') {
            const box = [Math.min(x1, x2), Math.min(level, y2), Math.abs(x2 - x1), Math.abs(y2 - level)] as const
            ctx.fillStyle = 'rgba(126, 180, 226, 0.15)'
            ctx.fillRect(...box)
            ctx.strokeStyle = '#7eb4e2'
            ctx.strokeRect(...box)
          } else if (annotation.kind === 'risk-reward') {
            const stop = y(annotation.stopTicks / 1e6)
            ctx.fillStyle = 'rgba(104, 215, 177, 0.19)'
            ctx.fillRect(x1, Math.min(level, y2), x2 - x1, Math.abs(level - y2))
            ctx.fillStyle = 'rgba(236, 129, 126, 0.19)'
            ctx.fillRect(x1, Math.min(level, stop), x2 - x1, Math.abs(level - stop))
            line(x1, level, x2, level, '#d9d0bd')
          } else if (annotation.kind === 'ellipse') {
            ctx.fillStyle = 'rgba(119, 192, 162, 0.15)'
            ctx.strokeStyle = '#77c0a2'
            ctx.beginPath()
            ctx.ellipse((x1 + x2) / 2, (level + y2) / 2, Math.abs(x1 - x2) / 2, Math.abs(level - y2) / 2,
              0, 0, 2 * Math.PI)
            ctx.fill()
            ctx.stroke()
          } else if (annotation.kind === 'fibonacci-circles' || annotation.kind === 'fibonacci-arcs') {
            const levels = drawingLevels.fibonacciRadial.get(annotation.id)
            const radius = Math.hypot(x2 - x1, y2 - level)
            if (!levels || radius === 0) continue
            const circles = annotation.kind === 'fibonacci-circles'
            const [cx, cy] = circles ? [x1, level] : [x2, y2]
            const belowEnd = annotation.end.ticks > annotation.start.ticks
            const fromAngle = !circles && !belowEnd ? Math.PI : 0
            const toAngle = !circles && belowEnd ? Math.PI : 2 * Math.PI
            line(x1, level, x2, y2, circles ? '#679aab' : '#7196c8')
            for (const { ratioThousandths } of levels) {
              ctx.strokeStyle = circles ? (ratioThousandths === 1000 ? '#86d2c9' : '#629db1') : '#86b4e9'
              ctx.beginPath()
              ctx.arc(cx, cy, radius * ratioThousandths / 1000, fromAngle, toAngle)
              ctx.stroke()
            }
          } else if (annotation.kind === 'arrow') {
            const length = Math.hypot(x2 - x1, y2 - level)
            if (length === 0) continue
            const angle = Math.atan2(y2 - level, x2 - x1)
            const head = Math.min(10, length * 0.5)
            ctx.strokeStyle = '#f2aa82'
            ctx.beginPath()
            ctx.moveTo(x1, level)
            ctx.lineTo(x2, y2)
            ctx.moveTo(x2 - head * Math.cos(angle - Math.PI / 6), y2 - head * Math.sin(angle - Math.PI / 6))
            ctx.lineTo(x2, y2)
            ctx.lineTo(x2 - head * Math.cos(angle + Math.PI / 6), y2 - head * Math.sin(angle + Math.PI / 6))
            ctx.stroke()
          } else if (annotation.kind === 'fibonacci') {
            const first = Math.min(x1, x2)
            const last = Math.max(x1, x2)
            if (last < left || first > right) continue
            ctx.fillStyle = '#cbbce8'
            for (const { ticks, label } of fibonacciRetracements(annotation.start.ticks, annotation.end.ticks)) {
              const position = y(ticks / 1e6)
              if (position < top || position > priceBottom) continue
              line(first, position, last, position, '#cbbce8')
              ctx.fillText(label + ' ' + formatAnnotationAnchor('price', ticks), Math.max(first, left) + 4, position - 7)
            }
          } else if (annotation.kind === 'channel') {
            const offset1 = y((annotation.start.ticks + annotation.offsetTicks) / 1e6)
            const offset2 = y((annotation.end.ticks + annotation.offsetTicks) / 1e6)
            ctx.fillStyle = 'rgba(195, 166, 98, 0.15)'
            ctx.beginPath()
            ctx.moveTo(x1, level)
            ctx.lineTo(x2, y2)
            ctx.lineTo(x2, offset2)
            ctx.lineTo(x1, offset1)
            ctx.closePath()
            ctx.fill()
            line(x1, level, x2, y2, '#c3a662')
            line(x1, offset1, x2, offset2, '#c3a662')
          } else {
            line(x1, level, x2, y2, '#ee9dbd')
          }
        }
      }
    }
    ctx.restore()
  }
  if (drawing) {
    const columns = kagi?.byTime ?? pointFigure?.byTime
    const first = columns ? columns.get(drawing.start.time)?.column ?? null :
      visibleBarAt(bars, drawing.start.time, 0, bars.length, isPriceMovement)
    const last = columns ? columns.get(drawing.end.time)?.column ?? null :
      visibleBarAt(bars, drawing.end.time, 0, bars.length, isPriceMovement)
    if (first !== null && last !== null) {
      const endpoints = [[x(first), y(drawing.start.ticks / 1e6)], [x(last), y(drawing.end.ticks / 1e6)]]
      ctx.save()
      ctx.beginPath()
      ctx.rect(left, top, right - left, priceBottom - top)
      ctx.clip()
      ctx.lineWidth = 2
      line(endpoints[0][0], endpoints[0][1], endpoints[1][0], endpoints[1][1], '#8bc9ff')
      ctx.fillStyle = '#8bc9ff'
      for (const [cx, cy] of endpoints) {
        ctx.beginPath()
        ctx.arc(cx, cy, 4, 0, Math.PI * 2)
        ctx.fill()
      }
      ctx.restore()
    }
  }
  if (active !== null && active >= start && active < view.end) {
    const axis = x(active)
    const pivot = swings?.values[active]
    const value = derivedAxis ? derivedValue(active) :
      pivot ? tickPrice(pivot.close) : openingGapChart ? bars[active].open : activePrice ?? bars[active].close
    ctx.setLineDash([3, 4])
    line(axis, top, axis, bottom, '#bdc9c7')
    if (value !== null) line(left, y(value), right, y(value), '#a2b4af')
    ctx.setLineDash([])
    if (value !== null) {
      ctx.fillStyle = '#e3ece8'
      ctx.beginPath()
      ctx.arc(axis, y(value), 3, 0, Math.PI * 2)
      ctx.fill()
    }
  }
  for (const [panelIndex, panel] of studyPanels.entries()) {
    const panelTop = bottom + 30 + 110 * panelIndex
    const panelBottom = panelTop + 97
    const studyY = (value: number) => panelBottom - (value - panel.low) / (panel.high - panel.low) * (panelBottom - panelTop)
    ctx.lineWidth = 1
    for (const tick of panel.ticks) {
      const level = studyY(tick)
      line(left, level, right, level, panel.guides.includes(tick) ? '#3e4c6a' : '#293036')
      ctx.fillStyle = '#93a19e'
      ctx.fillText(panel.format(tick), right + 7, level)
    }
    for (const { color, series, histogram } of panel.lines) {
      if (!histogram) continue
      const baseline = studyY(0)
      const width = Math.max(1, Math.min(10, dx * 0.64))
      for (let index = start; index < view.end; index++) {
        const value = series[index]
        if (value == null || value === 0) continue
        const level = studyY(value)
        ctx.fillStyle = value < 0 ? histogram.negativeColor : color
        ctx.fillRect(x(index) - width / 2, Math.min(level, baseline), width, Math.abs(level - baseline))
      }
    }
    for (const { color, series, histogram } of panel.lines) {
      if (histogram) continue
      drawStudyLine(ctx, series, start, view.end, x, studyY, color, 2.5)
    }
    if (active !== null && active >= start && active < view.end) {
      const axis = x(active)
      ctx.lineWidth = 1
      ctx.setLineDash([3, 4])
      line(axis, panelTop, axis, panelBottom, '#bdc9c7')
      ctx.setLineDash([])
      for (const [lineIndex, { color, histogram }] of panel.lines.entries()) {
        const selected = activeStudyValues[panelIndex][lineIndex]
        if (selected == null) continue
        ctx.beginPath()
        ctx.fillStyle = selected < 0 && histogram ? histogram.negativeColor : color
        ctx.arc(axis, studyY(selected), 3, 0, Math.PI * 2)
        ctx.fill()
      }
    }
  }
  return { left, right, top, bottom: priceBottom, high, low, observedRight, barAt: equi?.barAt }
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
  studies = NO_STUDIES,
  linkedTimestamp,
  onTimestamp,
  drawingTools,
  periods,
  exportOptions,
  type = 'candles',
  baselineTicks = 0,
  closeChanges,
  openingGaps,
  gapAndBody,
  trueRanges,
  candleRanges,
  rebasedReturns,
  drawdowns,
  timeUnderwater,
  swings,
  closeDistributions,
  anchoredVwaps,
  anchoredTwaps,
  sourceObservationTimes,
  regressionDrawings,
  bandSeconds,
  timeframe,
  ticks,
  ranges,
  volumes,
  notionals,
  observedAt,
  displayBars,
  priceMovements,
  kagiSegments,
  pointFigureBoxes,
  pointFigureSize = 1,
}: {
  asset: Asset
  sma: Series
  ema: Series
  studies?: StudyValues[]
  linkedTimestamp?: number | null
  onTimestamp?: (timestamp: number | null) => void
  drawingTools?: DrawingTools
  periods?: OverlayPeriods
  exportOptions?: { metadata?: SeriesMetadata }
  type?: ChartType
  baselineTicks?: number
  closeChanges?: CloseChangeSeries
  openingGaps?: OpeningGapSeries
  gapAndBody?: GapAndBodySeries
  trueRanges?: TrueRangeSeries
  candleRanges?: CandleRangeSeries
  rebasedReturns?: RebasedReturnSeries
  drawdowns?: DrawdownSeries
  timeUnderwater?: TimeUnderwaterSeries
  swings?: SwingSeries
  closeDistributions?: CloseDistributionSeries
  anchoredVwaps?: readonly AnchoredVwapSeries[]
  anchoredTwaps?: readonly AnchoredTwapSeries[]
  sourceObservationTimes?: readonly number[]
  regressionDrawings?: readonly RegressionDrawingView[]
  bandSeconds?: number
  timeframe?: TimeframeView
  ticks?: TickBar[]
  ranges?: RangeBar[]
  volumes?: VolumeBar[]
  notionals?: NotionalBar[]
  observedAt?: readonly number[]
  displayBars?: Bar[]
  priceMovements?: PriceMovement[]
  kagiSegments?: KagiSegment[]
  pointFigureBoxes?: PointFigureBox[]
  pointFigureSize?: number
}) {
  const scatterChart = type === 'volume-price-scatter'
  const kagi = useMemo(() => kagiSegments && kagiLayout(kagiSegments), [kagiSegments])
  const pointFigure = useMemo(() => pointFigureBoxes && pointFigureLayout(pointFigureBoxes, pointFigureSize),
    [pointFigureBoxes, pointFigureSize])
  const bars = useMemo(() => kagi?.bars ?? pointFigure?.bars ?? priceMovements?.map(movement => {
    const open = Number(movement.openTicks) / 1e6
    const close = Number(movement.closeTicks) / 1e6
    return { time: movement.sourceTime, open, close, high: Math.max(open, close),
      low: Math.min(open, close), volume: 0 }
  }) ?? asset.bars, [asset.bars, kagi, pointFigure, priceMovements])
  const sourceIndices = useMemo(() => kagi?.columns.map(({ segments }) => segments.at(-1)!.sourceIndex) ??
    pointFigure?.columns.map(boxes => boxes.at(-1)!.sourceIndex) ??
    priceMovements?.map(movement => movement.sourceIndex), [kagi, pointFigure, priceMovements])
  const plottedSma = useMemo(() => sourceIndices && sma.length ?
    sourceIndices.map(index => sma[index]) : sma, [sourceIndices, sma])
  const plottedEma = useMemo(() => sourceIndices && ema.length ?
    sourceIndices.map(index => ema[index]) : ema, [sourceIndices, ema])
  const panels = useMemo(() => scatterChart ? [] : studies.filter(study => !isPriceStudy(study)), [studies, scatterChart])
  const priceStudies = useMemo(() => scatterChart ? [] : studies.filter(isPriceStudy), [studies, scatterChart])
  const cloud = priceStudies.find(study => study.kind === 'ichimoku_cloud')
  const canPlotDisplacedStudies = DISPLACED_STUDY_CHART_TYPES.has(type) && sourceIndices === undefined
  const plottedCloud = useMemo<PlottedPriceLine[] | undefined>(() => {
    if (!canPlotDisplacedStudies || !cloud?.lines.some(line => line.series.at(-1) != null)) return
    const prefix: Series = Array(ICHIMOKU_DISPLACEMENT_BARS).fill(null)
    return cloud.lines.map(line => ({ color: line.color, series: prefix.concat(projectStudyLine(line.series, undefined)) }))
  }, [canPlotDisplacedStudies, cloud])
  const plottedPriceLines = useMemo(() => [
    ...priceStudies.flatMap(study => {
      if (study.kind === 'ichimoku_cloud' || (study.displayedIndices && !canPlotDisplacedStudies)) return []
      return study.lines.map(line => ({
        color: line.color,
        series: projectStudyLine(line.series, sourceIndices, study.displayedIndices),
        stepped: line.stepped,
        dots: line.dots,
      }))
    }),
    ...(anchoredVwaps ?? []).map(line => ({
      color: '#73d4db', series: projectStudyLine(line.values.map(point => point?.price ?? null), sourceIndices),
    })),
    ...(anchoredTwaps ?? []).map(line => ({
      color: '#c9a9ed', series: projectStudyLine(line.values.map(point => point?.price ?? null), sourceIndices),
    })),
    ...(regressionDrawings ?? []).flatMap(({ kind, fit, values, widths }) => {
      if (!fit) return []
      const style = regressionStyles[kind]
      const center = { color: style.center, series: projectStudyLine(values, sourceIndices) }
      const maximum = 'maxStandardErrorTicks' in fit ? fit.maxStandardErrorTicks : fit.residualTicks
      if (maximum === 0n) return [center]
      const fallback = tickPrice(maximum)
      return [center, ...[-1, 1].map(direction => ({
        color: style.band,
        series: projectStudyLine(values.map((value, index) =>
          value === null ? null : value + direction * (widths?.[index] ?? fallback)), sourceIndices),
      }))]
    }),
  ], [sourceIndices, priceStudies, canPlotDisplacedStudies, anchoredVwaps, anchoredTwaps, regressionDrawings])
  const plottedStudies = useMemo<PlottedStudy[]>(() => panels.map(study => ({
    ...study,
    lines: study.lines.map(line => ({
      ...line,
      series: projectStudyLine(line.series, sourceIndices),
    })),
  })), [sourceIndices, panels])
  const exportStudies = useMemo(() => studyOverlays(studies), [studies])
  const n = bars.length
  const [view, setView] = useState<View>(() => defaultView(n)),
    [pointerIndex, setPointerIndex] = useState<number | null>(null)
  const [pointerObservation, setPointerObservation] = useState<ChartObservation | undefined>(undefined)
  const [size, setSize] = useState({ width: 800, height: 360 })
  const ref = useRef<HTMLCanvasElement>(null),
    zone = useRef<HTMLDivElement>(null)
  const plot = useRef<Plot | undefined>(undefined)
  const drag = useRef<{ x: number; end: number } | null>(null)
  const [drawingFields, setDrawingFields] = useState<DrawingFields | null>(null)
  const drawingBeforeEdit = useRef<MeasuredDrawing | undefined>(undefined)
  const [picking, setPicking] = useState<EndpointName | null>(null)
  const [annotationPicker, setAnnotationPicker] = useState<AnnotationPicker | null>(null)
  const [drawingError, setDrawingError] = useState('')
  const drawing = drawingTools?.saved
  const drawingCore = drawingTools?.core
  const measurement = useMemo(() => drawing && drawingCore?.measureDrawing(drawing), [drawing, drawingCore])
  const start = view.end - view.count
  const observationsByTime = kagi?.byTime ?? pointFigure?.byTime
  const annotations = drawingTools?.annotations ?? EMPTY_ANNOTATIONS
  const drawingLevels = useMemo(() => {
    const fans = new Map<string, GannFanLevel[]>()
    const boxes = new Map<string, DrawingEndpoint[]>()
    const fibonacciChannels = new Map<string, FibonacciChannelLevel[]>()
    const fibonacciRadial = new Map<string, FibonacciCircleLevel[]>()
    if (drawingCore) for (const entry of annotations) {
      if (entry.kind === 'gann-fan') fans.set(entry.id, drawingCore.gannFanLevels(entry))
      if (entry.kind === 'gann-box') boxes.set(entry.id, drawingCore.gannBoxLevels(entry))
      if (entry.kind === 'fibonacci-channel') fibonacciChannels.set(entry.id, drawingCore.fibonacciChannelLevels(entry.points))
      if (entry.kind === 'fibonacci-circles') fibonacciRadial.set(entry.id, drawingCore.fibonacciCircleLevels(entry))
      if (entry.kind === 'fibonacci-arcs') fibonacciRadial.set(entry.id, fibonacciArcLevels(drawingCore, entry))
    }
    return { fans, boxes, fibonacciChannels, fibonacciRadial }
  }, [annotations, drawingCore])
  const needsTimeline = annotations.some(annotation => annotation.kind !== 'price' && annotation.kind !== 'price-range' && annotation.kind !== 'anchored-vwap' && annotation.kind !== 'anchored-twap' &&
    !isRegressionAnnotation(annotation))
  const markerTimeline = useMemo(() => {
    if (!needsTimeline) return []
    const columns = new Map<number, number>()
    if (observationsByTime) {
      for (const [time, observation] of observationsByTime) columns.set(time, observation.column)
    } else {
      bars.forEach((bar, index) => columns.set(bar.time, index))
    }
    return Array.from(columns, ([time, column]) => ({ time, column }))
  }, [bars, needsTimeline, observationsByTime])
  const linkedObservation = linkedTimestamp == null ? undefined : observationsByTime?.get(linkedTimestamp)
  const linkedIndex = observationsByTime ?
    linkedObservation && linkedObservation.column >= start && linkedObservation.column < view.end ? linkedObservation.column : null :
    linkedTimestamp == null ? null : visibleBarAt(bars, linkedTimestamp, start, view.end, Boolean(priceMovements))
  const active = pointerIndex ?? linkedIndex
  const readoutIndex = active ?? view.end - 1
  const plotted = displayBars ?? bars
  const equivolumeOffsets = useMemo(() => type === 'equivolume' ? volumeOffsets(plotted) : undefined, [type, plotted])
  const scatter = useMemo(() => scatterChart ? priceVolumeScatter(plotted, start, view.end, size.width, size.height) : undefined,
    [scatterChart, plotted, start, view.end, size.width, size.height])
  const b = plotted[readoutIndex]
  const movement = priceMovements?.[readoutIndex]
  const selectedObservation = (pointerIndex !== null ? pointerObservation : linkedIndex !== null ? linkedObservation : undefined) ??
    kagi?.columns[readoutIndex].segments.at(-1) ?? pointFigure?.columns[readoutIndex].at(-1)
  const segment = selectedObservation && 'toTicks' in selectedObservation ? selectedObservation : undefined
  const box = selectedObservation && 'mark' in selectedObservation ? selectedObservation : undefined
  const isRenko = type === 'renko'
  const closeBased = Boolean(observationsByTime || priceMovements)
  const sourceIndex = selectedObservation?.sourceIndex ?? movement?.sourceIndex ?? readoutIndex
  const time = selectedObservation?.sourceTime ?? b.time
  const prior = asset.bars[Math.max(0, sourceIndex - 1)]
  const preceding = asset.bars[Math.max(0, sourceIndex - 2)]
  const studyValues = useMemo(() => panels.map(study => study.lines.map(line => line.series[sourceIndex])),
    [panels, sourceIndex])
  const activeStudyPlotValues = useMemo(() => studyValues.map(values => values.map(plotValue)), [studyValues])
  const crosshairPrice = segment ? tickPrice(segment.toTicks) : box ? tickPrice(box.levelTicks) : undefined
  const firstObservation = kagi?.columns[start].segments[0] ?? pointFigure?.columns[start][0]
  const sourceStart = firstObservation?.sourceIndex ?? priceMovements?.[start].sourceIndex ?? start
  const sourceEnd = (sourceIndices?.[view.end - 1] ?? view.end - 1) + 1
  const coverage = timeframe?.buckets[sourceIndex]
  const session = timeframe?.mode === 'session' ? timeframe.buckets[sourceIndex] : undefined
  const tick = ticks?.[sourceIndex]
  const range = ranges?.[sourceIndex]
  const volumeBar = volumes?.[sourceIndex]
  const notional = notionals?.[sourceIndex]
  const observation = observedAt?.[sourceIndex]
  const derivedPlot = useMemo(() => {
    if (timeUnderwater) return timeUnderwater.values.map(point => point?.elapsedSeconds ?? null)
    if (drawdowns) return drawdowns.map(point => plotValue(point?.percent ?? null))
    return rebasedReturns?.values.map(plotValue)
  }, [drawdowns, rebasedReturns, timeUnderwater])
  const drawdown = type === 'drawdown'
  const point = drawdowns?.[sourceIndex]
  const percentChange = point?.percent ?? rebasedReturns?.values[sourceIndex]
  const baseAt = point?.peakAt ?? rebasedReturns?.anchorAt
  const baseClose = point ? fixed(point.peakClose, 6) : rebasedReturns?.baseClose === undefined ? undefined :
    fixed(BigInt(Math.round(rebasedReturns.baseClose * 1e6)), 6)
  const percentAxis = drawdown || type === 'rebased-percent'
  const durationAxis = type === 'time-underwater'
  const underwaterPoint = timeUnderwater?.values[sourceIndex]
  const swingChart = type === 'confirmed-swings'
  const swingPoint = swings?.values[sourceIndex]
  const distributionChart = type === 'close-distribution'
  let distribution = closeDistributions?.values[sourceIndex]
  if (active === null && closeDistributions) {
    for (let index = sourceIndex - 1; !distribution && index >= start; index--) {
      distribution = closeDistributions.values[index]
    }
  }
  const change = closeChanges?.values[sourceIndex]
  const histogram = type === 'close-change'
  const waterfall = type === 'close-waterfall'
  const rangeHistogram = type === 'true-range'
  const trueRange = trueRanges?.values[sourceIndex]
  const candleRangeChart = type === 'candle-range-breakdown'
  const candleRange = candleRanges?.values[sourceIndex]
  const openingGapChart = type === 'opening-gap'
  const openingGap = openingGaps?.values[sourceIndex]
  const gapBodyChart = type === 'gap-and-body'
  const gapBodyPoint = gapAndBody?.values[sourceIndex]
  const indicatorValues = sma.length > 0 || ema.length > 0
  function stopEditing() {
    setDrawingFields(null)
    setPicking(null)
    setDrawingError('')
  }
  function editDrawing() {
    const lastIndex = sourceEnd - 1
    const firstIndex = closeBased ? Math.max(0, lastIndex - 1) : Math.max(start, view.end - 2)
    const before = asset.bars[firstIndex]
    const after = asset.bars[lastIndex]
    drawingBeforeEdit.current = drawing
    setDrawingFields({
      start: endpointFields(drawing?.start ?? { time: before.time, ticks: Math.round(before.close * 1e6) }),
      end: endpointFields(drawing?.end ?? { time: after.time, ticks: Math.round(after.close * 1e6) }),
    })
    setDrawingError('')
  }
  async function saveDrawing(remove = false) {
    if (!drawingTools || drawingTools.busy) return
    try {
      let next = null
      if (!remove && drawingFields) {
        if (!sameDrawing(drawing, drawingBeforeEdit.current)) {
          throw Error('This measurement changed while you were editing. Cancel and reopen it.')
        }
        next = { start: parseEndpoint(drawingFields.start), end: parseEndpoint(drawingFields.end) }
        drawingTools.core.measureDrawing(next)
        if ([next.start, next.end].some(point => visibleBarAt(asset.bars, point.time, 0, asset.bars.length) === null)) {
          throw Error('Each drawing endpoint needs the UTC time of an existing bar.')
        }
      }
      await drawingTools.save(next)
      stopEditing()
    } catch (error) {
      setDrawingError(error instanceof Error ? error.message : 'Could not save the measurement.')
    }
  }
  function hover(index: number | null, observation?: ChartObservation) {
    setPointerIndex(index)
    setPointerObservation(observation)
    onTimestamp?.(index === null ? null : observation?.sourceTime ?? bars[index].time)
  }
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
          plotted,
          view,
          plottedSma,
          plottedEma,
          active,
          drawing,
          annotations,
          markerTimeline,
          drawingLevels,
          type,
          equivolumeOffsets,
          baselineTicks,
          closeChanges,
          openingGaps,
          gapAndBody,
          trueRanges,
          candleRanges,
          derivedPlot,
          swings,
          closeDistributions,
          bandSeconds,
          timeframe,
          kagi,
          pointFigure,
          crosshairPrice,
          plottedStudies,
          plottedPriceLines,
          plottedCloud,
          activeStudyPlotValues,
          scatter,
        )
  }, [plotted, view, plottedSma, plottedEma, active, size, drawing, annotations, markerTimeline, drawingLevels, type, equivolumeOffsets, baselineTicks, closeChanges, openingGaps, gapAndBody, trueRanges, candleRanges, derivedPlot, swings, closeDistributions, bandSeconds, timeframe, kagi, pointFigure, crosshairPrice, plottedStudies, plottedPriceLines, plottedCloud, activeStudyPlotValues, scatter])
  function pan(amount: number) {
    hover(null)
    setView((v) => changeView(v, n, v.count, amount))
  }
  function zoom(factor: number) {
    hover(null)
    setView((v) => changeView(v, n, v.count * factor, 0))
  }
  useEffect(() => {
    const el = ref.current
    if (!el) return
    function wheel(e: WheelEvent) {
      e.preventDefault()
      setPointerIndex(null)
      onTimestamp?.(null)
      setView((v) => changeView(v, n, v.count * (e.deltaY < 0 ? 0.8 : 1.25), 0))
    }
    el.addEventListener('wheel', wheel, { passive: false })
    return () => el.removeEventListener('wheel', wheel)
  }, [n, onTimestamp])
  function barIndexAt(x: number, bounds: Plot) {
    const right = bounds.observedRight ?? bounds.right
    return x < bounds.left || x > right ? null :
      bounds.barAt?.(x) ?? clamp(start + Math.floor((x - bounds.left) / (right - bounds.left) * view.count),
        start, view.end - 1)
  }
  function move(e: ReactPointerEvent<HTMLCanvasElement>) {
    const bounds = plot.current
    if (!bounds) return
    if (drag.current) {
      const shift = Math.round(
        ((drag.current.x - e.clientX) / ((bounds.observedRight ?? bounds.right) - bounds.left)) * view.count,
      )
      hover(null)
      setView({ ...view, end: clamp(drag.current.end + shift, view.count, n) })
      return
    }
    const rect = e.currentTarget.getBoundingClientRect()
    const x = e.clientX - rect.left
    const y = e.clientY - rect.top
    const index = bounds.pointAt ? bounds.pointAt(x, y) : barIndexAt(x, bounds)
    const observation = index === null || !observationsByTime || (panels.length && y > bounds.bottom) ?
      undefined : observationAt(index, priceTicksAt(y, bounds))
    hover(index, observation)
  }
  function observationAt(index: number, ticks: number) {
    if (kagi) return kagiSegmentAt(kagi.columns[index].segments, BigInt(ticks))
    if (pointFigure) return pointFigureBoxAt(pointFigure.columns[index], BigInt(ticks))
  }
  function priceTicksAt(y: number, bounds: Plot) {
    return Math.round(1e6 * (bounds.high - (bounds.high - bounds.low) * (y - bounds.top) /
      (bounds.bottom - bounds.top)))
  }
  function pickEndpoint(e: ReactPointerEvent<HTMLCanvasElement>, point: EndpointName) {
    const bounds = plot.current
    if (!bounds || !drawingFields) return
    const rect = e.currentTarget.getBoundingClientRect()
    const index = barIndexAt(e.clientX - rect.left, bounds)
    const y = e.clientY - rect.top
    if (index === null || y < bounds.top || y > bounds.bottom) return
    const ticks = priceTicksAt(y, bounds)
    const observation = observationsByTime ? observationAt(index, ticks) : undefined
    setDrawingFields({ ...drawingFields,
      [point]: endpointFields({ time: observation?.sourceTime ?? bars[index].time, ticks }) })
    setPicking(null)
    setDrawingError('')
  }
  function pickAnnotation(event: ReactPointerEvent<HTMLCanvasElement>, picker: AnnotationPicker) {
    const bounds = plot.current
    if (!bounds) return
    const rect = event.currentTarget.getBoundingClientRect()
    const index = barIndexAt(event.clientX - rect.left, bounds)
    const y = event.clientY - rect.top
    if (index === null || y < bounds.top || y > bounds.bottom) return
    const ticks = clamp(priceTicksAt(y, bounds), -MAX_CHART_PRICE_TICKS, MAX_CHART_PRICE_TICKS)
    const observed = observationAt(index, ticks)
    const sourceIndex = observed?.sourceIndex ?? sourceIndices?.[index] ?? index
    const original = picker.sourceTime ? sourceObservationTimes?.[sourceIndex] : undefined
    picker.accept({ ticks, time: original ?? observed?.sourceTime ?? bars[index].time })
    setAnnotationPicker(null)
  }
  const priceReadout = !swingChart && !distributionChart && !percentAxis && !durationAxis && !histogram && !waterfall && !rangeHistogram && !candleRangeChart && !openingGapChart && !gapBodyChart && !box && !segment && !movement && !displayBars
    ? `${asset.symbol} OHLCV. Open ${price(b.open)}, high ${price(b.high)}, low ${price(b.low)}, close ${price(b.close)}, volume ${volume(b.volume)}`
    : undefined
  return (
    <section className="plot" aria-label={closeBased || scatterChart || histogram || waterfall || rangeHistogram || candleRangeChart || percentAxis || durationAxis || swingChart || distributionChart || openingGapChart || gapBodyChart || type === 'equivolume' ? chartNames[type] + ' chart' : 'Price and volume chart'}
      data-crosshair-time={active === null ? undefined : time}>
      <div className="ohlc" role={scatterChart || displayBars || movement || selectedObservation || priceReadout || distributionChart || openingGapChart || gapBodyChart || rangeHistogram || candleRangeChart || durationAxis || waterfall ? 'group' : undefined}
        aria-label={scatterChart ? 'Close and volume point' : openingGapChart ? 'Opening gap prices' : gapBodyChart ? 'Gap and body evidence' : candleRangeChart ? 'Candle range evidence' : rangeHistogram ? 'True Range evidence' : waterfall ? 'Close waterfall evidence' : durationAxis ? 'Time Underwater evidence' : distributionChart ? 'Close distribution values' : box ? 'Point and Figure box' : segment ? 'Kagi line' : movement ? (isRenko ? 'Renko brick' : 'Three Line Break line') :
          displayBars ? 'Heikin-Ashi prices' : priceReadout}>
        <time>{timeLabel(time)} UTC</time>
        {scatterChart ? <>
          <span><small>Close</small> {fixed(BigInt(Math.round(b.close * 1e6)), 6)}</span>
          <span><small>Volume</small> {fixed(BigInt(Math.round(b.volume * 1e6)), 6)}</span>
        </> : distributionChart ? <>
          {distribution ? <>
            <span><small>First close</small> {timeLabel(distribution.firstAt)} UTC</span>
            <span><small>Last close</small> {timeLabel(distribution.lastAt)} UTC</span>
            <span><small>Minimum</small> {fixed(distribution.minimum, 6)}</span>
            <span><small>Q1</small> {fixed(distribution.lowerQuartile, 6)}</span>
            <span><small>Median</small> {fixed(distribution.median, 6)}</span>
            <span><small>Q3</small> {fixed(distribution.upperQuartile, 6)}</span>
            <span><small>Maximum</small> {fixed(distribution.maximum, 6)}</span>
          </> : <span>No completed box at this bar.</span>}
          <span className="ohlc-vol"><small>Vol</small> {volume(b.volume)}</span>
        </> : openingGapChart ? <>
          <span><small>Open</small> {fixed(BigInt(Math.round(b.open * 1e6)), 6)}</span>
          {openingGap ? <>
            <span><small>Prior close</small> {fixed(openingGap.priorClose, 6)}</span>
            <span><small>Prior UTC</small> {utc(openingGap.priorAt)}</span>
            <span><small>Gap</small> {openingGap.difference > 0n ? '+' : ''}{fixed(openingGap.difference, 6)}</span>
          </> : <span>No eligible prior close.</span>}
          <span className="ohlc-vol"><small>Vol</small> {volume(b.volume)}</span>
        </> : swingChart ? <>
          <span><small>Observed close</small> {fixed(BigInt(Math.round(b.close * 1e6)), 6)}</span>
          <span><small>Swing</small> {swingPoint ? (swingPoint.side === 'high' ? 'High' : 'Low') : 'None'}</span>
          {swingPoint && <>
            <span><small>Pivot close</small> {fixed(swingPoint.close, 6)}</span>
            <span><small>Pivot at</small> {timeLabel(swingPoint.pivotAt)} UTC</span>
            <span><small>Confirmed at</small> {timeLabel(swingPoint.confirmedAt)} UTC</span>
          </>}
          <span className="ohlc-vol"><small>Vol</small> {volume(b.volume)}</span>
        </> : percentAxis ? <>
          <span><small>{drawdown ? 'Drawdown' : 'Percent change'}</small> {percentChange == null ? 'Missing' : fixed(percentChange, 6) + '%'}</span>
          <span><small>Observed close</small> {fixed(BigInt(Math.round(b.close * 1e6)), 6)}</span>
          {baseAt !== undefined && baseClose !== undefined && time >= baseAt &&
            <span><small>{drawdown ? 'Peak close' : 'Base close'}</small> {baseClose} · {timeLabel(baseAt)} UTC</span>}
          <span className="ohlc-vol"><small>Vol</small> {volume(b.volume)}</span>
        </> : durationAxis ? <>
          <span><small>Time underwater</small> {underwaterPoint ? underwaterPoint.elapsedSeconds + ' s' : 'Missing'}</span>
          <span><small>Observed close</small> {fixed(BigInt(Math.round(b.close * 1e6)), 6)}</span>
          {underwaterPoint && <>
            <span><small>Peak close</small> {fixed(underwaterPoint.peakClose, 6)}</span>
            <span><small>Peak UTC</small> {utc(underwaterPoint.peakAt)}</span>
          </>}
        </> : gapBodyChart ? (gapBodyPoint ? <>
          <span><small>Opening gap</small> {fixed(gapBodyPoint.gap, 6)}</span>
          <span><small>Signed body</small> {fixed(gapBodyPoint.body, 6)}</span>
          <span><small>Close change</small> {fixed(gapBodyPoint.total, 6)}</span>
          <span><small>Prior close</small> {fixed(gapBodyPoint.priorClose, 6)}</span>
          <span><small>Prior UTC</small> {utc(gapBodyPoint.priorAt)}</span>
        </> : <span>Gap and body unavailable</span>) : candleRangeChart ? (candleRange ? <>
          <span><small>Range</small> {fixed(candleRange.total, 6)}</span>
          <span><small>Lower wick</small> {fixed(candleRange.lowerWick, 6)}</span>
          <span><small>Signed body</small> {fixed(candleRange.body, 6)}</span>
          <span><small>Upper wick</small> {fixed(candleRange.upperWick, 6)}</span>
        </> : <span>Candle range unavailable</span>) : rangeHistogram ? <>
          <span><small>True Range</small> {trueRange ? fixed(trueRange.rangeTicks, 6) : 'Missing'}</span>
          <span><small>High</small> {fixed(BigInt(Math.round(b.high * 1e6)), 6)}</span>
          <span><small>Low</small> {fixed(BigInt(Math.round(b.low * 1e6)), 6)}</span>
          {trueRange?.prior && <>
            <span><small>Prior close</small> {fixed(trueRange.prior.close, 6)}</span>
            <span><small>Prior UTC</small> {utc(trueRange.prior.at)}</span>
          </>}
          <span className="ohlc-vol"><small>Vol</small> {volume(b.volume)}</span>
        </> : histogram || waterfall ? <>
          <span><small>Close change</small> {change == null ? 'Missing' : fixed(change, 6)}</span>
          <span><small>Observed close</small> {fixed(BigInt(Math.round(b.close * 1e6)), 6)}</span>
          {change != null && <span><small>Previous close</small> {fixed(BigInt(Math.round(prior.close * 1e6)), 6)}
            {' · '}{timeLabel(prior.time)} UTC</span>}
          <span className="ohlc-vol"><small>Vol</small> {volume(b.volume)}</span>
        </> : box ? <>
          <span><small>Column</small> {readoutIndex + 1}</span>
          <span><small>Box</small> {box.mark}</span>
          <span><small>Level</small> {fixed(box.levelTicks, 6)}</span>
          <span><small>Observed close</small> {fixed(box.sourceCloseTicks, 6)}</span>
        </> : segment ? <>
          <span><small>Line</small> {readoutIndex + 1}</span>
          <span><small>From</small> {fixed(segment.fromTicks, 6)}</span>
          <span><small>Close</small> {fixed(segment.toTicks, 6)}</span>
          <span><small>Weight</small> {(segment.thickBefore !== (segment.weightChangeTicks !== null)) ? 'Thick' : 'Thin'}</span>
        </> : movement ? <>
          <span><small>{isRenko ? 'Brick' : 'Line'}</small> {readoutIndex + 1}</span>
          <span><small>Open</small> {fixed(movement.openTicks, 6)}</span>
          <span><small>Close</small> {fixed(movement.closeTicks, 6)}</span>
          {isRenko && <span><small>Observed close</small> {fixed(movement.sourceCloseTicks, 6)}</span>}
        </> : <>
          {(['open', 'high', 'low', 'close'] as const).map((k) => (
            <span key={k}>
              <small>{k[0].toUpperCase()}</small> {price(b[k])}
            </span>
          ))}
          {displayBars && <span><small>Observed close</small> {price(bars[readoutIndex].close)}</span>}
          <span className="ohlc-vol">
            <small>Vol</small> {volume(b.volume)}
          </span>
        </>}
        {observation !== undefined && <span className="timeframe-coverage">
          Observed at {timeLabel(observation)} UTC
        </span>}
        {coverage && <span className="timeframe-coverage">
          {coverage.observedBars}/{coverage.expectedBars} source bars
        </span>}
        {session && <span className="timeframe-coverage">
          Closes {timeLabel(session.closeTime)} UTC{session.earlyClose ? ' · Early session' : ''}
        </span>}
        {tick && <span className="timeframe-coverage">
          {tick.observedTrades}/{tick.targetTrades} trades · {tick.observedTrades < tick.targetTrades ? 'Provisional' : 'Complete'}
          {' · '}Observed through {timeLabel(tick.availableAt)} UTC
          {' · '}Capture sequence {tick.firstSequence.toString()}–{tick.lastSequence.toString()}
        </span>}
        {range && <span className="timeframe-coverage">
          Range {fixed(range.observedRangeTicks, 6)} / {fixed(range.targetRangeTicks, 6)}
          {' · '}{range.complete ? 'Complete' : 'Provisional'} · {range.observedTrades} trades
          {' · '}Observed through {timeLabel(range.availableAt)} UTC
          {' · '}Capture sequence {range.firstSequence.toString()}–{range.lastSequence.toString()}
        </span>}
        {volumeBar && <span className="timeframe-coverage">
          Volume {fixed(volumeBar.volumeTicks, 6)} / {fixed(volumeBar.targetVolumeTicks, 6)}
          {' · '}{volumeBar.complete ? 'Complete' : 'Provisional'} · {volumeBar.contributingTrades} contributing trades
          {' · '}Observed through {timeLabel(volumeBar.availableAt)} UTC
          {' · '}Capture sequence {volumeBar.firstSequence.toString()}–{volumeBar.lastSequence.toString()}
        </span>}
        {notional && <span className="timeframe-coverage">
          Notional {fixed(notional.grossNotionalTrillionths, 12)} / {fixed(notional.targetNotionalTicks, 6)}
          {' · '}{notional.complete ? 'Complete' : 'Provisional'} · {notional.observedTrades} {notional.observedTrades === 1 ? 'trade' : 'trades'}
          {' · '}Observed through {timeLabel(notional.availableAt)} UTC
          {' · '}Capture sequence {notional.firstSequence.toString()}–{notional.lastSequence.toString()}
        </span>}
      </div>
      {!scatterChart && anchoredVwaps?.map(line => {
        const point = line.values[sourceIndex]
        return <div key={line.id} className="ohlc chart-overlay-values" role="group" aria-label="Anchored VWAP values">
          <span><small>Anchored VWAP</small> {point ? fixed(point.price, 6) : 'Missing'}</span>
          <span><small>Anchor</small> {formatAnnotationAnchor('time', line.anchorAt)}</span>
          {point && <span><small>Cumulative volume</small> {fixed(point.cumulativeVolume, 6)}</span>}
          {point && point.observedAt !== time && <span><small>Observed through</small> {timeLabel(point.observedAt)} UTC</span>}
        </div>
      })}
      {!scatterChart && anchoredTwaps?.map(line => {
        const point = line.values[sourceIndex]
        return <div key={line.id} className="ohlc chart-overlay-values" role="group" aria-label="Anchored TWAP values">
          <span><small>Anchored TWAP</small> {point ? fixed(point.price, 6) : 'Missing'}</span>
          <span><small>Anchor</small> {formatAnnotationAnchor('time', line.anchorAt)}</span>
          {point && <span><small>Elapsed seconds</small> {point.elapsedSeconds}</span>}
          {point && point.observedAt !== time && <span><small>Observed through</small> {timeLabel(point.observedAt)} UTC</span>}
        </div>
      })}
      {!scatterChart && regressionDrawings?.map(({ id, kind, fit, error }) =>
        <div key={id} className="ohlc chart-overlay-values" role="group"
          aria-label={regressionStyles[kind].name + ' values'}>
          {fit ? <>
            <span><small>Fitted start</small> {fixed(fit.startTicks, 6)}</span>
            <span><small>Fitted end</small> {fixed(fit.endTicks, 6)}</span>
            {'minimumTicks' in fit && <span><small>Minimum fitted price</small> {fixed(fit.minimumTicks, 6)}</span>}
            {'minStandardErrorTicks' in fit &&
              <span><small>Minimum standard error</small> {fixed(fit.minStandardErrorTicks, 6)}</span>}
            <span><small>{regressionStyles[kind].width}</small> {fixed(
              'maxStandardErrorTicks' in fit ? fit.maxStandardErrorTicks : fit.residualTicks, 6)}</span>
            <span><small>Observations</small> {fit.observations}</span>
          </> : <span>{error ?? 'Waiting for both source anchors'}</span>}
        </div>)}
      {periods && !scatterChart && (
        <div className="ohlc chart-overlay-values" role={indicatorValues ? 'group' : undefined}
          aria-label={indicatorValues ? 'Moving average values' : undefined}>
          {([['sma', sma], ['ema', ema]] as const).map(([kind, series]) => {
            if (!series.length) return null
            const value = series[sourceIndex]
            return <span key={kind}>
              <small>{kind.toUpperCase()} {periods[kind]}</small> {value == null ? '—' : price(value)}
            </span>
          })}
        </div>
      )}
      {panels.map(({ kind, periods, lines, unit }, index) => {
        const { name, label } = STUDIES[kind]
        const heading = periods.length ? name + ' ' + periods.join('/') : name
        return <div key={kind} className="ohlc chart-overlay-values" role="group" aria-label={label}>
          {lines.length > 1 && <span><small>{heading}</small></span>}
          {lines.map((line, lineIndex) => {
            const value = studyValues[index][lineIndex]
            return <span key={line.key ?? kind}><small>{line.label ?? heading}</small> {
              value == null ? '—' : typeof value === 'bigint' ?
                fixed(value, 6) + (unit ? '' : '%') : fixed(BigInt(Math.round(value * 1e6)), 6)
            }</span>
          })}
        </div>
      })}
      {priceStudies.map(({ kind, heading, periods, lines, sourceAt, displayedAt }) => {
        const title = periods.length ? heading + ' ' + periods.join('/') : heading
        const priorCloseAt = sourceAt?.[sourceIndex]
        const displayTime = displayedAt?.[sourceIndex]
        return <div key={kind} className="ohlc chart-overlay-values" role="group" aria-label={STUDIES[kind].label}>
          {(lines.length > 1 || displayedAt) && <span><small>{title}</small></span>}
          {lines.map(({ key, label, series }) => {
            const value = series[sourceIndex]
            return <span key={key ?? kind}><small>{label ?? title}</small> {value == null ? '—' : fixed(value, 6)}</span>
          })}
          {kind === 'ichimoku_cloud' && <span><small>
            {canPlotDisplacedStudies ? 'Calculated here, plotted ' + ICHIMOKU_DISPLACEMENT_BARS + ' bars forward' : 'Calculated here. Cloud draws on time-based price charts.'}
          </small></span>}
          {displayedAt && <span><small>Displayed at UTC</small> {displayTime == null ? '—' : utc(displayTime)}</span>}
          {sourceAt && <span><small>Prior close UTC</small> {priorCloseAt == null ? '—' : utc(priorCloseAt)}</span>}
        </div>
      })}
      <div ref={zone} className={!scatterChart && (picking || annotationPicker) ? 'canvas-zone picking-endpoint' : 'canvas-zone'}
        style={panels.length ? { height: `calc(var(--price-chart-height) + ${110 * panels.length}px)` } : undefined}>
        <canvas
          tabIndex={0}
          aria-label={asset.symbol + ' interactive ' + chartNames[type] + (closeBased || scatterChart || durationAxis || type === 'equivolume' ? ' chart' : ' and volume chart')}
          ref={ref}
          onPointerDown={(e) => {
            if (e.button !== 0) return
            if (!scatterChart && picking) {
              pickEndpoint(e, picking)
              return
            }
            if (!scatterChart && annotationPicker) {
              pickAnnotation(e, annotationPicker)
              return
            }
            drag.current = { x: e.clientX, end: view.end }
            e.currentTarget.setPointerCapture(e.pointerId)
          }}
          onPointerUp={(e) => {
            drag.current = null
            if (e.currentTarget.hasPointerCapture(e.pointerId))
              e.currentTarget.releasePointerCapture(e.pointerId)
            move(e)
          }}
          onPointerCancel={() => {
            drag.current = null
            hover(null)
          }}
          onPointerLeave={() => {
            if (!drag.current) hover(null)
          }}
          onPointerMove={move}
          onKeyDown={(e) => {
            if (scatterChart && (e.key === 'ArrowUp' || e.key === 'ArrowDown'))
              hover(clamp(readoutIndex + (e.key === 'ArrowUp' ? -1 : 1), start, view.end - 1))
            else if (e.key === 'ArrowLeft') pan(-1)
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
          <span>{scatterChart ? 'Points' : pointFigure ? 'Columns' : isRenko ? 'Bricks' : closeBased ? 'Lines' : 'Bars'}</span>
          {([30, 60, 120, 'All'] as const).map((r) => (
            <button
              key={r}
              aria-pressed={view.count === (r === 'All' ? n : r)}
              onClick={() => {
                hover(null)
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
              hover(null)
              setView(defaultView(n))
            }}
          >
            <Icon name="reset" />
          </button>
        </div>
      </div>
      {drawingTools && !scatterChart && (
        <div className="drawing-tools">
          {measurement && <MeasurementReadout measurement={measurement} />}
          {drawingFields ? (
            <DrawingEditor fields={drawingFields} picking={picking} error={drawingError}
              saving={drawingTools.busy}
              onChange={(point, fields) => {
                setDrawingFields({ ...drawingFields, [point]: fields })
                setDrawingError('')
              }}
              onPick={point => {
                setAnnotationPicker(null)
                setPicking(picking === point ? null : point)
              }}
              onSave={() => void saveDrawing()} onCancel={stopEditing} />
          ) : (
            <div className="drawing-buttons">
              <button type="button" disabled={drawingTools.busy} onClick={editDrawing}>
                {drawing ? 'Edit measurement' : 'Draw measurement'}
              </button>
              {drawing && <button type="button" disabled={drawingTools.busy}
                onClick={() => void saveDrawing(true)}>Remove measurement</button>}
              {drawingError && <p role="alert">{drawingError}</p>}
            </div>
          )}
          <ChartAnnotations entries={annotations} busy={drawingTools.busy} picking={annotationPicker?.point ?? null}
            setPicker={picker => {
              if (picker) setPicking(null)
              setAnnotationPicker(picker)
            }}
            defaults={{
              prior: { ticks: Math.round(preceding.close * 1e6), time: preceding.time },
              start: { ticks: Math.round(prior.close * 1e6), time: prior.time },
              end: { ticks: Math.round(asset.bars[sourceIndex].close * 1e6), time },
            }}
            sourceDefaults={{
              start: sourceObservationTimes?.[Math.max(0, sourceIndex - 1)] ?? prior.time,
              end: sourceObservationTimes?.[sourceIndex] ?? time,
            }}
            core={drawingTools.core}
            save={drawingTools.saveAnnotation} />
        </div>
      )}
      {exportOptions && (
        <ChartExport asset={asset} visible={{ start: sourceStart, end: sourceEnd }} metadata={exportOptions.metadata}
          timeframe={timeframe} closeChanges={closeChanges} openingGaps={openingGaps} gapAndBody={gapAndBody}
          trueRanges={trueRanges} candleRanges={candleRanges}
          rebasedReturns={rebasedReturns} drawdowns={drawdowns} timeUnderwater={timeUnderwater} swings={swings}
          closeDistributions={closeDistributions} anchoredVwaps={anchoredVwaps} anchoredTwaps={anchoredTwaps}
          overlays={[
            ...(periods ? [
              { name: 'sma_' + periods.sma, series: sma },
              { name: 'ema_' + periods.ema, series: ema },
            ].filter(overlay => overlay.series.length > 0) : []),
            ...exportStudies,
          ]} />
      )}
      <span className="sr-only">
        Data from {dateLabel(firstObservation?.sourceTime ?? bars[start].time)} through{' '}
        {dateLabel(bars[view.end - 1].time)}. Focus the chart and use arrow keys
        {scatterChart ? ' left and right to pan, up and down to select points, and plus and minus to zoom.' :
          ' to pan, plus and minus to zoom.'}
      </span>
    </section>
  )
}
