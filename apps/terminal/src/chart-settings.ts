import { intervalUnits, studyKinds } from './market-core'
import type { IntervalUnit, StudyKind, StudyPeriods } from './market-core'

export const chartKinds = ['Candles', 'Line', 'Area', 'Heikin Ashi'] as const
export type ChartKind = typeof chartKinds[number]
export const drawingKinds = ['Trend line', 'Horizontal level', 'Measurement'] as const
export type DrawingKind = typeof drawingKinds[number]
export type Point = { time: number; priceTicks: number }
export type Drawing = { id: string; kind: DrawingKind; start: Point; end: Point }
type SavedDrawing = Drawing & { pane: 'primary' | 'secondary'; symbol: string }
export type PaneSettings = {
  kind: ChartKind
  interval: { count: number; unit: IntervalUnit } | null
  calendar: { symbol: string; csv: string } | null
}
export type ChartSettings = {
  version: 1
  secondary: string | null
  primary: PaneSettings
  comparison: PaneSettings
  drawings: SavedDrawing[]
  studies: Partial<Record<StudyKind, StudyPeriods>>
}

const defaultPane: PaneSettings = { kind: 'Candles', interval: null, calendar: null }
export const defaultCharts: ChartSettings = {
  version: 1, secondary: null, primary: defaultPane, comparison: defaultPane, drawings: [], studies: {},
}

function record(value: unknown, keys?: string[]): Record<string, unknown> {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw Error('Invalid chart settings.')
  const data = value as Record<string, unknown>
  if (keys && (Object.keys(data).length !== keys.length || keys.some(key => !Object.hasOwn(data, key)))) {
    throw Error('Invalid chart setting fields.')
  }
  return data
}

function choice<T extends string>(value: unknown, options: readonly T[]): T {
  if (!options.includes(value as T)) throw Error('Unknown chart option.')
  return value as T
}

function integer(value: unknown, min: number, max: number): number {
  if (typeof value !== 'number' || !Number.isInteger(value) || value < min || value > max) {
    throw Error('Invalid numeric chart setting.')
  }
  return value
}

export function chartSettings(value: unknown, ids: Set<string>): ChartSettings {
  const data = record(value, ['version', 'secondary', 'primary', 'comparison', 'drawings', 'studies'])
  const symbol = (value: unknown) => {
    if (typeof value !== 'string' || !ids.has(value)) throw Error('Unknown chart instrument.')
    return value
  }
  function pane(value: unknown): PaneSettings {
    const p = record(value, ['kind', 'interval', 'calendar'])
    const interval = p.interval === null ? null : record(p.interval, ['count', 'unit'])
    const calendar = p.calendar === null ? null : record(p.calendar, ['symbol', 'csv'])
    if (calendar && (typeof calendar.csv !== 'string' || !calendar.csv.trim() ||
      new TextEncoder().encode(calendar.csv).length > 1024 * 1024)) {
      throw Error('Invalid session calendar file.')
    }
    return {
      kind: choice(p.kind, chartKinds),
      interval: interval && { count: integer(interval.count, 1, 365), unit: choice(interval.unit, intervalUnits) },
      calendar: calendar && { symbol: symbol(calendar.symbol), csv: calendar.csv as string },
    }
  }
  function point(value: unknown): Point {
    const { time, priceTicks } = record(value, ['time', 'priceTicks'])
    return {
      time: integer(time, -62_135_596_800, 253_402_300_799),
      priceTicks: integer(priceTicks, -3_000_000_000_000_000, 3_000_000_000_000_000),
    }
  }
  if (data.version !== 1 || !Array.isArray(data.drawings) || data.drawings.length > 250) {
    throw Error('Invalid drawings or chart settings version.')
  }
  const seen = new Set<string>()
  const drawings = data.drawings.map((entry): SavedDrawing => {
    const { id, kind, start, end, pane, symbol: instrument } =
      record(entry, ['id', 'kind', 'start', 'end', 'pane', 'symbol'])
    if (typeof id !== 'string' || !/^[\w-]{1,64}$/.test(id) || seen.has(id)) throw Error('Invalid drawing ID.')
    seen.add(id)
    return { id, kind: choice(kind, drawingKinds), start: point(start), end: point(end),
      pane: choice(pane, ['primary', 'secondary']), symbol: symbol(instrument) }
  })
  const studies: ChartSettings['studies'] = {}
  for (const [name, periods] of Object.entries(record(data.studies))) {
    const kind = choice(name, studyKinds)
    if (!Array.isArray(periods) || periods.length !== 3) throw Error('Invalid study periods.')
    const [first, slow, signal] = periods.map(n => integer(n, 1, 365))
    if (kind === 'macd' && first >= slow) throw Error('MACD fast period must be below its slow period.')
    studies[kind] = [first, slow, signal]
  }
  return { version: 1, secondary: data.secondary === null ? null : symbol(data.secondary),
    primary: pane(data.primary), comparison: pane(data.comparison), drawings, studies }
}
