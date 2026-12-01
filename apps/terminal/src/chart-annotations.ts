import { fixed, MAX_CHART_PRICE_TICKS, parsePriceSize } from './fixed-point'
import type { DrawingEndpoint, MarketCore, RiskRewardSide } from './market-core'
import { pitchforkOrigin } from './pitchfork-geometry'
import { utc } from './workspace'

type TrianglePoints = [DrawingEndpoint, DrawingEndpoint, DrawingEndpoint]
type BezierKind = 'quadratic-curve' | 'cubic-curve'
export type AnnotationCoordinate = 'price' | 'time'
export type ChartAnnotation = { id: string } & (
  { kind: 'price'; ticks: number } | { kind: 'time'; time: number } |
  { kind: 'anchored-vwap'; time: number } |
  { kind: 'anchored-twap'; time: number } |
  { kind: 'ray'; start: DrawingEndpoint } |
  { kind: 'trend'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'rectangle'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'channel'; start: DrawingEndpoint; end: DrawingEndpoint; offsetTicks: number } |
  { kind: 'polyline'; points: DrawingEndpoint[] } |
  { kind: 'quadratic-curve'; points: DrawingEndpoint[] } |
  { kind: 'cubic-curve'; points: DrawingEndpoint[] } |
  { kind: 'fibonacci'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'fibonacci-fan'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'fibonacci-circles'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'fibonacci-arcs'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'sine-line'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'gann-fan'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'gann-box'; start: DrawingEndpoint; end: DrawingEndpoint; divisions: number } |
  { kind: 'fibonacci-extension'; points: TrianglePoints } |
  { kind: 'fibonacci-channel'; points: TrianglePoints } |
  { kind: 'ellipse'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'triangle'; points: TrianglePoints } |
  { kind: 'pitchfork'; points: TrianglePoints } |
  { kind: 'schiff-pitchfork'; points: TrianglePoints } |
  { kind: 'modified-schiff-pitchfork'; points: TrianglePoints } |
  { kind: 'note'; start: DrawingEndpoint; text: string } |
  { kind: 'arrow'; start: DrawingEndpoint; end: DrawingEndpoint } |
  { kind: 'risk-reward'; side: RiskRewardSide; start: DrawingEndpoint; end: DrawingEndpoint; stopTicks: number } |
  { kind: 'price-range'; lower: number; upper: number } |
  { kind: 'time-range'; lower: number; upper: number } |
  { kind: 'regression-channel'; lower: number; upper: number } |
  { kind: 'raff-regression-channel'; lower: number; upper: number } |
  { kind: 'theil-sen-regression'; lower: number; upper: number } |
  { kind: 'quadratic-regression-channel'; lower: number; upper: number } |
  { kind: 'regression-mean-error-band'; lower: number; upper: number } |
  { kind: 'regression-prediction-error-band'; lower: number; upper: number } |
  { kind: 'fibonacci-time-zones'; lower: number; upper: number } |
  { kind: 'cyclic-lines'; lower: number; upper: number }
)
type TwoPointAnnotation = Extract<ChartAnnotation, { end: DrawingEndpoint }>
type ThreePointKind = Extract<ChartAnnotation, { points: TrianglePoints }>['kind']
export type AnnotationKind = ChartAnnotation['kind']
export type TimeColumn = { time: number; column: number }

export const EMPTY_ANNOTATIONS: readonly ChartAnnotation[] = []

export const ANNOTATION_NAMES = {
  price: 'Price line',
  time: 'Time marker',
  'anchored-vwap': 'Anchored VWAP',
  'anchored-twap': 'Anchored TWAP',
  ray: 'Horizontal ray',
  trend: 'Trend line',
  rectangle: 'Rectangle',
  channel: 'Parallel channel',
  polyline: 'Polyline',
  'quadratic-curve': 'Quadratic Bézier curve',
  'cubic-curve': 'Cubic Bézier curve',
  fibonacci: 'Fibonacci retracement',
  'fibonacci-fan': 'Fibonacci fan',
  'fibonacci-circles': 'Fibonacci circles',
  'fibonacci-arcs': 'Fibonacci arcs',
  'gann-fan': 'Gann fan',
  'gann-box': 'Gann box',
  'fibonacci-extension': 'Fibonacci price extension',
  'fibonacci-channel': 'Fibonacci channel',
  'fibonacci-time-zones': 'Fibonacci time zones',
  'cyclic-lines': 'Cyclic lines',
  'sine-line': 'Sine line',
  ellipse: 'Ellipse',
  triangle: 'Triangle',
  pitchfork: 'Pitchfork',
  'schiff-pitchfork': 'Schiff pitchfork',
  'modified-schiff-pitchfork': 'Modified Schiff pitchfork',
  note: 'Chart note',
  arrow: 'Directional arrow',
  'risk-reward': 'Risk/reward',
  'price-range': 'Price range',
  'time-range': 'Time range',
  'regression-channel': 'Regression channel',
  'raff-regression-channel': 'Raff Regression Channel',
  'theil-sen-regression': 'Theil–Sen Regression',
  'quadratic-regression-channel': 'Quadratic Regression Channel',
  'regression-mean-error-band': 'Regression Mean Error Band',
  'regression-prediction-error-band': 'Regression Prediction Error Band',
} as const

export function sameEndpoint(first: DrawingEndpoint, second: DrawingEndpoint): boolean {
  return first.ticks === second.ticks && first.time === second.time
}

export function sameAnnotation(first: ChartAnnotation, second: ChartAnnotation): boolean {
  switch (first.kind) {
    case 'price': return second.kind === 'price' && first.ticks === second.ticks
    case 'time':
    case 'anchored-vwap':
    case 'anchored-twap':
      return second.kind === first.kind && first.time === second.time
    case 'ray': return second.kind === 'ray' && sameEndpoint(first.start, second.start)
    case 'price-range':
    case 'time-range':
    case 'regression-channel':
    case 'raff-regression-channel':
    case 'theil-sen-regression':
    case 'quadratic-regression-channel':
    case 'regression-mean-error-band':
    case 'regression-prediction-error-band':
    case 'fibonacci-time-zones':
    case 'cyclic-lines':
      return second.kind === first.kind && first.lower === second.lower && first.upper === second.upper
    case 'trend':
    case 'rectangle':
    case 'ellipse':
    case 'fibonacci':
    case 'fibonacci-fan':
    case 'fibonacci-circles':
    case 'fibonacci-arcs':
    case 'sine-line':
    case 'gann-fan':
    case 'arrow':
      return second.kind === first.kind && sameEndpoint(first.start, second.start) && sameEndpoint(first.end, second.end)
    case 'note':
      return second.kind === 'note' && first.text === second.text && sameEndpoint(first.start, second.start)
    case 'polyline':
    case 'quadratic-curve':
    case 'cubic-curve':
    case 'triangle':
    case 'pitchfork':
    case 'schiff-pitchfork':
    case 'modified-schiff-pitchfork':
    case 'fibonacci-extension':
    case 'fibonacci-channel':
      return second.kind === first.kind && first.points.length === second.points.length &&
        first.points.every((point, index) => sameEndpoint(point, second.points[index]))
    case 'risk-reward':
      return second.kind === first.kind && first.side === second.side && first.stopTicks === second.stopTicks &&
        sameEndpoint(first.start, second.start) && sameEndpoint(first.end, second.end)
    case 'gann-box':
      return second.kind === first.kind && first.divisions === second.divisions &&
        sameEndpoint(first.start, second.start) && sameEndpoint(first.end, second.end)
    case 'channel':
      return second.kind === 'channel' && first.offsetTicks === second.offsetTicks &&
        sameEndpoint(first.start, second.start) && sameEndpoint(first.end, second.end)
  }
}

export function isBezier(kind: AnnotationKind): kind is BezierKind {
  return kind === 'quadratic-curve' || kind === 'cubic-curve'
}

export function hasPointList(kind: AnnotationKind): kind is 'polyline' | ThreePointKind | BezierKind {
  return kind === 'polyline' || isBezier(kind) || kind === 'triangle' || kind === 'pitchfork' ||
    kind === 'schiff-pitchfork' || kind === 'modified-schiff-pitchfork' ||
    kind === 'fibonacci-extension' || kind === 'fibonacci-channel'
}

export function fibonacciArcLevels(core: Pick<MarketCore, 'fibonacciCircleLevels'>, { start, end }: TwoPointAnnotation) {
  return core.fibonacciCircleLevels({ start: end, end: start }).filter(level => level.ratioThousandths <= 618)
}

export function hasTwoPoints(kind: AnnotationKind): kind is TwoPointAnnotation['kind'] {
  return kind === 'trend' || kind === 'rectangle' || kind === 'channel' || kind === 'fibonacci' ||
    kind === 'fibonacci-fan' || kind === 'fibonacci-circles' || kind === 'fibonacci-arcs' || kind === 'gann-fan' || kind === 'gann-box' ||
    kind === 'ellipse' || kind === 'arrow' || kind === 'risk-reward' || kind === 'sine-line'
}

export function validateAnnotationGeometry(annotation: TwoPointAnnotation): void {
  const { kind, start, end } = annotation
  if (kind === 'risk-reward' && end.time <= start.time)
    throw Error('The target time must be later than the entry time.')
  if (kind === 'trend' && sameEndpoint(start, end))
    throw Error('A trend line must have two different points.')
  if (kind === 'arrow' && sameEndpoint(start, end))
    throw Error('A directional arrow needs two different points.')
  if (kind === 'rectangle' && (start.time === end.time || start.ticks === end.ticks))
    throw Error('A rectangle needs two different times and two different prices.')
  if (kind === 'ellipse' && (start.time === end.time || start.ticks === end.ticks))
    throw Error('An ellipse needs two different times and two different prices.')
  if (kind === 'fibonacci' && (start.time === end.time || start.ticks === end.ticks))
    throw Error('A Fibonacci retracement needs two different times and two different prices.')
  if (kind === 'fibonacci-fan' && (end.time <= start.time || start.ticks === end.ticks))
    throw Error('A Fibonacci fan needs a later end time and two different prices.')
  if (kind === 'fibonacci-circles' && sameEndpoint(start, end))
    throw Error('Fibonacci circles need two different anchor points.')
  if (kind === 'fibonacci-arcs' && (end.time <= start.time || start.ticks === end.ticks))
    throw Error('Fibonacci arcs need a later ending extreme and two different prices.')
  if (kind === 'sine-line') {
    if (end.time <= start.time || start.ticks === end.ticks)
      throw Error('A sine line needs a later extremum and two different prices.')
    const { finishAt, oppositeTicks } = sineLineLevels(start, end)
    if (!validAnnotationAnchor('time', finishAt) || !validAnnotationAnchor('price', oppositeTicks))
      throw Error('The full cycle must stay within the chart time and price bounds.')
  }
  if (kind === 'gann-fan' && (end.time <= start.time || start.ticks === end.ticks))
    throw Error('A Gann fan needs a later end time and two different prices.')
  if (kind === 'channel') {
    const offset = annotation.offsetTicks
    if (start.time === end.time || offset === 0)
      throw Error('A parallel channel needs two different times and a nonzero price offset.')
    if (!validAnnotationAnchor('price', start.ticks + offset) || !validAnnotationAnchor('price', end.ticks + offset))
      throw Error('Both shifted channel prices must stay within the chart price bounds.')
  }
}

type RangeKind = Extract<ChartAnnotation, { lower: number }>['kind']

export type RegressionDrawingKind = 'regression-channel' | 'raff-regression-channel' |
  'theil-sen-regression' | 'quadratic-regression-channel' | 'regression-mean-error-band' | 'regression-prediction-error-band'

export function isRegressionDrawing(kind: AnnotationKind): kind is RegressionDrawingKind {
  return kind === 'regression-channel' || kind === 'raff-regression-channel' ||
    kind === 'theil-sen-regression' || kind === 'quadratic-regression-channel' || kind === 'regression-mean-error-band' ||
    kind === 'regression-prediction-error-band'
}

export function isRegressionAnnotation(annotation: ChartAnnotation):
  annotation is Extract<ChartAnnotation, { kind: RegressionDrawingKind }> {
  return isRegressionDrawing(annotation.kind)
}

export function hasRange(kind: AnnotationKind): kind is RangeKind {
  return kind === 'price-range' || kind === 'time-range' || isRegressionDrawing(kind) ||
    kind === 'fibonacci-time-zones' || kind === 'cyclic-lines'
}

export function rangeCoordinate(kind: RangeKind): AnnotationCoordinate {
  return kind === 'price-range' ? 'price' : 'time'
}

export function rangeBounds(kind: RangeKind, lower: unknown, upper: unknown) {
  const coordinate = rangeCoordinate(kind)
  if (!validAnnotationAnchor(coordinate, lower) || !validAnnotationAnchor(coordinate, upper) || lower >= upper) {
    if (kind === 'fibonacci-time-zones') throw Error('The second Fibonacci time must follow the first.')
    if (kind === 'cyclic-lines') throw Error('The second cycle time must follow the first.')
    throw Error('A ' + ANNOTATION_NAMES[kind].toLowerCase() + ' needs two different ' + (coordinate === 'price' ? 'prices.' : 'UTC times.'))
  }
  return { lower, upper }
}

export function validateNoteText(text: unknown): asserts text is string {
  if (typeof text !== 'string' || !text.trim() || /[\r\n\u2028\u2029]/.test(text))
    throw Error('Enter a note on one line.')
}

export function validatePolyline(points: readonly DrawingEndpoint[]): void {
  if (points.length < 3) throw Error('A polyline needs at least three points.')
  if (points.some((point, index) => index > 0 && sameEndpoint(points[index - 1], point)))
    throw Error('Consecutive polyline points must differ.')
}

export function validateBezier(points: readonly DrawingEndpoint[], kind: BezierKind): void {
  const count = kind === 'quadratic-curve' ? 3 : 4
  if (points.length !== count) throw Error(ANNOTATION_NAMES[kind] + ' needs exactly ' + count + ' points.')
  if (points[0].time >= points[count - 1].time ||
      points.some((point, index) => index > 0 && point.time < points[index - 1].time))
    throw Error('Curve control times must run from start to end, with the end later than the start.')
}

export function bezierMidpoint(points: readonly DrawingEndpoint[]) {
  const weights = points.length === 3 ? [1n, 2n, 1n] : [1n, 3n, 3n, 1n]
  const scale = points.length === 3 ? 250n : 125n
  const timeMilliseconds = points.reduce((sum, point, index) => sum + BigInt(point.time) * weights[index], 0n) * scale
  const priceBillionths = points.reduce((sum, point, index) => sum + BigInt(point.ticks) * weights[index], 0n) * scale
  return { time: new Date(Number(timeMilliseconds)).toISOString().replace('.000Z', 'Z'), price: fixed(priceBillionths, 9) }
}

export function bezierCurve(points: readonly DrawingEndpoint[], from: number, through: number): DrawingEndpoint[] {
  const start = points[0].time
  const end = points[points.length - 1].time
  if (through < start || from > end || through <= from) return []

  const times = points.map(point => point.time - start)
  const prices = points.map(point => point.ticks)
  const coordinate = (values: number[], t: number) => {
    const mix = (a: number, b: number) => a + t * (b - a)
    const first = mix(values[0], values[1])
    const second = mix(values[1], values[2])
    if (values.length === 3) return mix(first, second)
    return mix(mix(first, second), mix(second, mix(values[2], values[3])))
  }
  const parameter = (time: number) => {
    if (time <= start) return 0
    if (time >= end) return 1
    let lower = 0
    let upper = 1
    for (let step = 0; step < 44; step++) {
      const middle = (lower + upper) / 2
      if (coordinate(times, middle) < time - start) lower = middle
      else upper = middle
    }
    return (lower + upper) / 2
  }
  const first = parameter(from)
  const last = parameter(through)
  const segments = 96
  return Array.from({ length: segments + 1 }, (_, index) => {
    const t = index === segments ? last : first + (last - first) * index / segments
    const time = Math.max(from, Math.min(through, start + coordinate(times, t)))
    return { time, ticks: coordinate(prices, t) }
  })
}

export function validateThreePoints(points: DrawingEndpoint[], kind: ThreePointKind, core: MarketCore): asserts points is TrianglePoints {
  if (points.length !== 3) throw Error('A ' + kind.replace('-', ' ') + ' needs exactly three points.')
  const [origin, second, third] = points
  if (kind === 'fibonacci-channel') {
    core.fibonacciChannelLevels([origin, second, third])
    return
  }
  if (kind === 'fibonacci-extension') {
    if (origin.time >= second.time || second.time >= third.time)
      throw Error('Fibonacci price extension times must run from earliest to latest.')
    if (origin.ticks === second.ticks)
      throw Error('The first two Fibonacci prices must differ.')
    return
  }
  const firstProduct = BigInt(second.time - origin.time) * BigInt(third.ticks - origin.ticks)
  const secondProduct = BigInt(third.time - origin.time) * BigInt(second.ticks - origin.ticks)
  if (firstProduct === secondProduct) throw Error(ANNOTATION_NAMES[kind] + ' points must enclose a nonzero area.')
  if (kind === 'schiff-pitchfork') {
    const shifted = pitchforkOrigin(kind, origin, second)
    if (shifted.time === (second.time + third.time) / 2 && shifted.ticks === (second.ticks + third.ticks) / 2)
      throw Error('Schiff pitchfork needs a distinct median origin and midpoint.')
  }
}

const RETRACEMENT_LEVELS = [
  [0n, '0%'], [236n, '23.6%'], [382n, '38.2%'], [500n, '50%'],
  [618n, '61.8%'], [786n, '78.6%'], [1000n, '100%'],
] as const

function roundFibonacciTicks(scaled: bigint) {
  return (scaled + (scaled < 0n ? -500n : 500n)) / 1000n
}

export function fibonacciRetracements(start: number, end: number): { ticks: number; label: string }[] {
  const initial = BigInt(start)
  const final = BigInt(end)
  return RETRACEMENT_LEVELS.map(([ratio, label]) => {
    const scaled = final * 1000n + (initial - final) * ratio
    return { ticks: Number(roundFibonacciTicks(scaled)), label }
  })
}

const EXTENSION_LEVELS = [
  [0n, '0%'], [382n, '38.2%'], [618n, '61.8%'], [1000n, '100%'],
  [1272n, '127.2%'], [1618n, '161.8%'], [2000n, '200%'], [2618n, '261.8%'],
] as const

export function fibonacciExtensions(points: Readonly<TrianglePoints>) {
  const [start, end, anchor] = points
  const change = BigInt(end.ticks) - BigInt(start.ticks)
  const origin = BigInt(anchor.ticks) * 1000n
  return EXTENSION_LEVELS.map(([ratio, label]) => {
    const scaled = origin + change * ratio
    return { ticks: roundFibonacciTicks(scaled), label }
  })
}

const FAN_LEVELS = [[382n, '38.2%'], [500n, '50%'], [618n, '61.8%']] as const

export function fibonacciFanLevels(start: number, end: number) {
  const initial = BigInt(start)
  const move = BigInt(end) - initial
  return FAN_LEVELS.map(([ratio, label]) => ({
    ticks: roundFibonacciTicks(initial * 1000n + move * ratio), label,
  }))
}

const TIME_ZONE_MULTIPLIERS = [0, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89] as const

export function fibonacciTimeZones(start: number, end: number) {
  const interval = end - start
  return TIME_ZONE_MULTIPLIERS.map(multiplier => ({ multiplier, time: start + multiplier * interval }))
    .filter(({ time }) => validAnnotationAnchor('time', time))
}

export function cyclicTimeLines(first: number, second: number, from: number, through: number) {
  const interval = second - first
  if (interval <= 0) return []
  const earliest = Math.max(0, Math.ceil((from - first) / interval))
  const latest = Math.floor((through - first) / interval)
  if (latest < earliest) return []
  // Preserve whole cycle numbers when the viewport contains many more lines
  // than it can display individually.
  const stride = Math.ceil((latest - earliest + 1) / 96)
  const lines = []
  for (let cycle = Math.ceil(earliest / stride) * stride; cycle <= latest; cycle += stride) {
    const time = first + cycle * interval
    if (validAnnotationAnchor('time', time)) lines.push({ cycle, time })
  }
  return lines
}

export function sineLineLevels(start: DrawingEndpoint, end: DrawingEndpoint) {
  const amplitude = end.ticks - start.ticks
  const periodSeconds = 4 * (end.time - start.time)
  return { amplitude, periodSeconds, finishAt: start.time + periodSeconds, oppositeTicks: start.ticks - amplitude }
}

export function sineLineCurve(start: DrawingEndpoint, end: DrawingEndpoint, from: number, through: number) {
  const { amplitude, periodSeconds, oppositeTicks } = sineLineLevels(start, end)
  const quarter = periodSeconds / 4
  const control = [start.ticks, end.ticks, start.ticks, oppositeTicks, start.ticks]
  const points: { time: number; ticks: number }[] = []
  const segments = 24
  for (let leg = 0; leg < 4; leg++) {
    const left = start.time + leg * quarter
    const right = left + quarter
    const first = Math.max(left, from)
    const last = Math.min(right, through)
    if (last <= first) continue
    for (let step = 0; step <= segments; step++) {
      const time = step === segments ? last : first + (last - first) * step / segments
      if (points.at(-1)?.time === time) continue
      const ticks = time === left ? control[leg] : time === right ? control[leg + 1] :
        start.ticks + amplitude * Math.sin(Math.PI * (time - start.time) / (2 * quarter))
      points.push({ time, ticks })
    }
  }
  return points
}

export function markerTimeWindow(timeline: readonly TimeColumn[], left: number, right: number) {
  if (!timeline.length) return null
  function firstAtOrAfter(column: number) {
    let lower = 0
    let upper = timeline.length
    while (lower < upper) {
      const mid = (lower + upper) >>> 1
      if (timeline[mid].column < column) lower = mid + 1
      else upper = mid
    }
    return lower
  }
  // Include the neighboring observations so an interpolated line can land on
  // either edge of the visible columns.
  const from = Math.max(0, firstAtOrAfter(left) - 1)
  const through = Math.min(timeline.length - 1, firstAtOrAfter(right))
  return { from: timeline[from].time, through: timeline[through].time }
}

export function formatAnnotationAnchor(kind: AnnotationCoordinate, anchor: number): string {
  return kind === 'price' ? fixed(BigInt(anchor), 6) : utc(anchor)
}

export function validAnnotationAnchor(kind: AnnotationCoordinate, anchor: unknown): anchor is number {
  if (typeof anchor !== 'number' || !Number.isSafeInteger(anchor)) return false
  return kind === 'price' ? Math.abs(anchor) <= MAX_CHART_PRICE_TICKS :
    anchor >= -62_135_596_800 && anchor <= 253_402_300_799
}

export function parseAnnotationAnchor(kind: AnnotationCoordinate, value: string): number {
  const text = value.trim()
  if (kind === 'price') {
    const negative = text.startsWith('-')
    const magnitude = parsePriceSize(negative ? text.slice(1) : text)
    if (magnitude === null || magnitude > BigInt(MAX_CHART_PRICE_TICKS))
      throw Error('Enter a price from −2,000,000,000 to 2,000,000,000 with up to six decimal places.')
    return Number(negative ? -magnitude : magnitude)
  }
  const time = Date.parse(text) / 1000
  if (!/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(text) ||
      !validAnnotationAnchor('time', time) || utc(time) !== text)
    throw Error('Enter a time as YYYY-MM-DDTHH:MM:SSZ in UTC.')
  return time
}

export function markerColumn(timeline: readonly TimeColumn[], time: number): number | null {
  let low = 0
  let high = timeline.length
  while (low < high) {
    const mid = (low + high) >>> 1
    if (timeline[mid].time <= time) low = mid + 1
    else high = mid
  }
  const prior = timeline[low - 1]
  if (prior?.time === time) return prior.column
  const next = timeline[low]
  if (!prior || !next) return null
  return prior.column + (next.column - prior.column) * (time - prior.time) / (next.time - prior.time)
}
