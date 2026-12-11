export const numericFilters = [
  ['minPrice', 'Minimum close', 6],
  ['maxPrice', 'Maximum close', 6],
  ['minReturn', 'Minimum return (%)', 4],
  ['minVolume', 'Minimum volume', 6],
] as const

export type ScreenFilters = Record<typeof numericFilters[number][0] | 'sector', string>
export type ScreenPreferences = {
  saved?: ScreenFilters
  saving: boolean
  saveError: string
  save: (filters: ScreenFilters) => void
}
export const emptyScreen: ScreenFilters = { minPrice: '', maxPrice: '', minReturn: '', minVolume: '', sector: '' }

export function screenThresholds(filters: ScreenFilters) {
  function ticks(text: string, places: number, signed: boolean): bigint | null {
    if (!text) return null
    if (!/^-?\d{1,18}(\.\d{1,6})?$/.test(text) || (!signed && text.startsWith('-'))) {
      throw Error('Use decimal filter values. Close and volume must be nonnegative.')
    }
    const [whole, fraction = ''] = text.split('.')
    if (fraction.length > places) throw Error(`Use at most ${places} decimal places for this filter.`)
    const units = BigInt(whole.replace('-', '') + fraction.padEnd(places, '0'))
    return whole.startsWith('-') ? -units : units
  }
  const min = ticks(filters.minPrice, 6, false)
  const max = ticks(filters.maxPrice, 6, false)
  if (min !== null && max !== null && min > max) throw Error('Minimum close must be at or below maximum close.')
  return { min, max, change: ticks(filters.minReturn, 4, true), volume: ticks(filters.minVolume, 6, false) }
}

export function validateScreenFilters(value: unknown): ScreenFilters {
  if (!value || typeof value !== 'object' || Array.isArray(value) || Object.keys(value).length !== 5) {
    throw Error('Invalid saved screen.')
  }
  const entries = value as Record<string, unknown>
  for (const key of Object.keys(emptyScreen)) {
    const field = entries[key]
    if (typeof field !== 'string' || field.length > 80 || /[\u0000-\u001f\u007f]/.test(field)) {
      throw Error('Invalid saved screen filter.')
    }
  }
  const filters = { ...entries } as ScreenFilters
  screenThresholds(filters)
  return filters
}
