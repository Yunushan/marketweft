import { validIndicatorPeriod } from './market-core'
import type { AroonValue, Bar, BollingerMeasures, CloseForecastErrors, CloseOrderStatistics, CloseRegressionDiagnostics, CloseRegressionValues, CumulativeVolume, DigitalCloseFilters, FloorPivotLevels, LogVolatility, MarketCore, OhlcVolatility, PriceBand } from './market-core'
import type { ExportOverlay } from './chart-export'

export const STUDIES = {
  rsi: { name: 'RSI', label: 'Relative Strength Index', minPeriod: 2, defaultPeriod: 14, color: '#8eb3fa' },
  atr: { name: 'ATR', label: 'Average True Range', minPeriod: 1, defaultPeriod: 14, color: '#e6ab66' },
  natr: { name: 'Normalized ATR', label: 'Normalized Average True Range', minPeriod: 1, defaultPeriod: 14, color: '#bdb1ef' },
  parabolic_sar: { name: 'Parabolic SAR', label: 'Parabolic SAR' },
  supertrend: { name: 'Supertrend', label: 'Supertrend', minPeriod: 1, defaultPeriod: 10 },
  chandelier_exit: { name: 'Chandelier Exit', label: 'Chandelier Exit', minPeriod: 1, defaultPeriod: 22 },
  choppiness: { name: 'Choppiness Index', label: 'Choppiness Index', minPeriod: 2, defaultPeriod: 14, color: '#a2b4e7' },
  mass_index: { name: 'Mass Index', label: 'Mass Index', minPeriod: 1, defaultPeriod: 9,
    periodLabel: 'Mass Index EMA', color: '#dfbb91' },
  detrended_price: { name: 'Detrended Price Oscillator', label: 'Detrended Price Oscillator',
    minPeriod: 2, defaultPeriod: 20, color: '#8ccfa9' },
  bb: { name: 'Bollinger Bands', label: 'Bollinger Bands', minPeriod: 1, defaultPeriod: 20 },
  close_stddev: { name: 'Close Standard Deviation', label: 'Close Standard Deviation',
    minPeriod: 1, defaultPeriod: 20, color: '#acbdf0' },
  forecast_oscillator: { name: 'Forecast Oscillator', label: 'Forecast Oscillator',
    minPeriod: 2, defaultPeriod: 5, color: '#e6ad94' },
  mann_kendall_trend: { name: 'Mann–Kendall Trend Z-score', label: 'Mann–Kendall Trend Z-score',
    minPeriod: 3, defaultPeriod: 20, color: '#b5c78f' },
  close_direction_runs: { name: 'Close Direction Runs Z-score', label: 'Close Direction Runs Z-score',
    minPeriod: 4, defaultPeriod: 20, color: '#9ac4d7' },
  close_iqr: { name: 'Close Interquartile Range', label: 'Close Interquartile Range',
    minPeriod: 1, defaultPeriod: 20, color: '#87bfdf' },
  close_mad: { name: 'Close Median Absolute Deviation', label: 'Close Median Absolute Deviation',
    minPeriod: 1, defaultPeriod: 20, color: '#d0abde' },
  ulcer_index: { name: 'Ulcer Index', label: 'Ulcer Index', minPeriod: 1, defaultPeriod: 14, color: '#b4ca86' },
  garman_klass: { name: 'Garman–Klass Volatility', label: 'Garman–Klass Volatility',
    minPeriod: 1, defaultPeriod: 20, color: '#92cbd6' },
  rogers_satchell: { name: 'Rogers–Satchell Volatility', label: 'Rogers–Satchell Volatility',
    minPeriod: 1, defaultPeriod: 20, color: '#deae98' },
  parkinson: { name: 'Parkinson Volatility', label: 'Parkinson Volatility',
    minPeriod: 1, defaultPeriod: 20, color: '#80c7bd' },
  yang_zhang: { name: 'Yang–Zhang Volatility', label: 'Yang–Zhang Volatility',
    minPeriod: 2, defaultPeriod: 20, color: '#b7adf1' },
  realized_volatility: { name: 'Realized Volatility', label: 'Realized Volatility',
    minPeriod: 1, defaultPeriod: 20, color: '#d8bc83' },
  bipower_volatility: { name: 'Bipower Volatility', label: 'Bipower Volatility',
    minPeriod: 2, defaultPeriod: 20, color: '#8eb6e7' },
  rolling_median: { name: 'Rolling Median', label: 'Rolling Median', minPeriod: 2, defaultPeriod: 20, color: '#6fcac9' },
  close_percentile_rank: { name: 'Close Percentile Rank', label: 'Close Percentile Rank',
    minPeriod: 2, defaultPeriod: 20, color: '#d5ad87' },
  bb_percent_b: { name: 'Bollinger %B', label: 'Bollinger %B', minPeriod: 1, defaultPeriod: 20, color: '#e797c7' },
  bb_bandwidth: { name: 'BandWidth', label: 'Bollinger BandWidth', minPeriod: 1, defaultPeriod: 20, color: '#6acec6' },
  donchian: { name: 'Donchian Channels', label: 'Donchian Channels', minPeriod: 1, defaultPeriod: 20 },
  ichimoku_midpoints: { name: 'Ichimoku Conversion and Base', label: 'Ichimoku Conversion and Base',
    minPeriod: 1, defaultPeriod: 9, periodLabel: 'Ichimoku conversion' },
  ichimoku_lagging: { name: 'Ichimoku Lagging Span', label: 'Ichimoku Lagging Span' },
  ichimoku_cloud: { name: 'Ichimoku Cloud', label: 'Ichimoku Cloud',
    minPeriod: 1, defaultPeriod: 9, periodLabel: 'Ichimoku conversion' },
  acceleration_bands: { name: 'Acceleration Bands', label: 'Acceleration Bands', minPeriod: 2, defaultPeriod: 20 },
  keltner: { name: 'Keltner Channels', label: 'Keltner Channels', minPeriod: 1, defaultPeriod: 20, periodLabel: 'Keltner EMA' },
  stochastic: { name: 'Stochastic Oscillator', label: 'Stochastic Oscillator', minPeriod: 1, defaultPeriod: 14, periodLabel: 'Stochastic lookback', color: '#a6c9f8' },
  stochastic_rsi: { name: 'Stochastic RSI', label: 'Stochastic RSI', minPeriod: 2, defaultPeriod: 14, periodLabel: 'Stochastic RSI Wilder RSI', color: '#aca8f2' },
  stochastic_momentum: { name: 'Stochastic Momentum Index', label: 'Stochastic Momentum Index', minPeriod: 1,
    defaultPeriod: 13, periodLabel: 'SMI lookback', color: '#96d1e4' },
  ultimate: { name: 'Ultimate Oscillator', label: 'Ultimate Oscillator', minPeriod: 1, defaultPeriod: 7, periodLabel: 'Ultimate Oscillator short', color: '#79cdb5' },
  williams_r: { name: 'Williams %R', label: 'Williams %R', minPeriod: 1, defaultPeriod: 14, color: '#ceaeec' },
  macd: { name: 'MACD', label: 'Moving Average Convergence Divergence', minPeriod: 1, defaultPeriod: 12, periodLabel: 'MACD fast', color: '#9abdfd' },
  qstick: { name: 'Qstick', label: 'Qstick', minPeriod: 1, defaultPeriod: 10, color: '#d6a68f' },
  williams_ad: { name: 'Williams Accumulation/Distribution', label: 'Williams Accumulation/Distribution', color: '#a2c79e' },
  center_of_gravity: { name: 'Center of Gravity', label: 'Center of Gravity Oscillator',
    minPeriod: 2, defaultPeriod: 10, color: '#a9ade9' },
  tsi: { name: 'True Strength Index', label: 'True Strength Index',
    minPeriod: 1, defaultPeriod: 13, periodLabel: 'TSI fast', color: '#a4bdf5' },
  klinger: { name: 'Klinger Oscillator', label: 'Klinger Oscillator',
    minPeriod: 1, defaultPeriod: 34, periodLabel: 'Klinger fast', color: '#84c8bc' },
  ppo: { name: 'PPO', label: 'Percentage Price Oscillator', minPeriod: 1, defaultPeriod: 12, periodLabel: 'PPO fast', color: '#a1e4c5' },
  obv: { name: 'On-Balance Volume', label: 'On-Balance Volume', color: '#79c9b2' },
  adl: { name: 'Accumulation/Distribution Line', label: 'Accumulation/Distribution Line', color: '#e4ac7f' },
  pvt: { name: 'Price Volume Trend', label: 'Price Volume Trend', color: '#c4ac78' },
  ease_of_movement: { name: 'Ease of Movement', label: 'Ease of Movement',
    minPeriod: 1, defaultPeriod: 14, color: '#7ad0b7' },
  negative_volume_index: { name: 'Negative Volume Index', label: 'Negative Volume Index', color: '#d1aceb' },
  vroc: { name: 'Volume Rate of Change', label: 'Volume Rate of Change', minPeriod: 1,
    defaultPeriod: 14, color: '#9fbbd9' },
  volume_oscillator: { name: 'Volume Oscillator', label: 'Volume Oscillator', minPeriod: 1,
    defaultPeriod: 5, periodLabel: 'Volume Oscillator fast', color: '#9ecfb8' },
  chaikin_money_flow: { name: 'Chaikin Money Flow', label: 'Chaikin Money Flow', minPeriod: 1, defaultPeriod: 20, color: '#7ed2ca' },
  chaikin_oscillator: { name: 'Chaikin Oscillator', label: 'Chaikin Oscillator', minPeriod: 1, defaultPeriod: 3,
    periodLabel: 'Chaikin fast', color: '#d39ce1' },
  mfi: { name: 'MFI', label: 'Money Flow Index', minPeriod: 1, defaultPeriod: 14, color: '#a9cc89' },
  vwma: { name: 'VWMA', label: 'Volume-Weighted Moving Average', minPeriod: 1, defaultPeriod: 20, color: '#f1c177' },
  wma: { name: 'WMA', label: 'Weighted Moving Average', minPeriod: 1, defaultPeriod: 20, color: '#79a9ed' },
  dema: { name: 'DEMA', label: 'Double Exponential Moving Average', minPeriod: 1, defaultPeriod: 20, color: '#9bd5b1' },
  tema: { name: 'TEMA', label: 'Triple Exponential Moving Average', minPeriod: 1, defaultPeriod: 20, color: '#efac94' },
  hma: { name: 'HMA', label: 'Hull Moving Average', minPeriod: 1, defaultPeriod: 20, color: '#c0abf3' },
  trima: { name: 'TRIMA', label: 'Triangular Moving Average', minPeriod: 1, defaultPeriod: 20, color: '#a3d0b1' },
  t3: { name: 'T3', label: 'Tillson T3', minPeriod: 1, defaultPeriod: 5, color: '#dbb3df' },
  kama: { name: 'KAMA', label: 'Kaufman Adaptive Moving Average', minPeriod: 1, defaultPeriod: 10, color: '#e2b764' },
  frama: { name: 'Fractal Adaptive Moving Average', label: 'Fractal Adaptive Moving Average',
    minPeriod: 2, defaultPeriod: 16, color: '#9ccfc8' },
  super_smoother: { name: 'SuperSmoother', label: 'SuperSmoother',
    minPeriod: 3, defaultPeriod: 10, color: '#dbbb87' },
  high_pass_filter: { name: 'Two-Pole High-Pass Filter', label: 'Two-Pole High-Pass Filter',
    minPeriod: 3, defaultPeriod: 48, color: '#8bb8eb' },
  roofing_filter: { name: 'Roofing Filter', label: 'Roofing Filter', periodLabel: 'Roofing smoothing',
    minPeriod: 3, defaultPeriod: 10, color: '#c9adf0' },
  kaufman_efficiency: { name: 'Kaufman Efficiency Ratio', label: 'Kaufman Efficiency Ratio',
    minPeriod: 1, defaultPeriod: 10, color: '#81d2c0' },
  dmi: { name: 'DMI', label: 'Directional Movement System', minPeriod: 1, defaultPeriod: 14, periodLabel: 'DI', color: '#aaa3f0' },
  adxr: { name: 'ADX Rating', label: 'Average Directional Movement Index Rating',
    minPeriod: 1, defaultPeriod: 14, periodLabel: 'ADXR DI', color: '#9bc9a7' },
  cci: { name: 'CCI', label: 'Commodity Channel Index', minPeriod: 1, defaultPeriod: 20, color: '#c5adf1' },
  roc: { name: 'ROC', label: 'Rate of Change', minPeriod: 1, defaultPeriod: 12, color: '#73c3e4' },
  linear_regression_slope: { name: 'Linear Regression Slope', label: 'Linear Regression Slope',
    minPeriod: 2, defaultPeriod: 14, color: '#efab82' },
  time_series_forecast: { name: 'Time Series Forecast', label: 'Time Series Forecast',
    minPeriod: 2, defaultPeriod: 14, color: '#8bbacf' },
  regression_r_squared: { name: 'Regression R²', label: 'Regression R²',
    minPeriod: 2, defaultPeriod: 14, color: '#b3c8ef' },
  regression_residual_stddev: { name: 'Regression Residual Standard Deviation', label: 'Regression Residual Standard Deviation',
    minPeriod: 3, defaultPeriod: 14, color: '#d5a5c8' },
  regression_residual: { name: 'Regression Residual', label: 'Regression Residual',
    minPeriod: 2, defaultPeriod: 14, color: '#9dc7eb' },
  forecast_error: { name: 'One-Step Forecast Error', label: 'One-Step Forecast Error',
    minPeriod: 2, defaultPeriod: 14, color: '#edae94' },
  forecast_mae: { name: 'Mean Absolute Forecast Error', label: 'Mean Absolute Forecast Error',
    minPeriod: 2, defaultPeriod: 14, color: '#aac9a3' },
  lsma: { name: 'Least Squares Moving Average', label: 'Least Squares Moving Average',
    minPeriod: 2, defaultPeriod: 14, color: '#d4b6e8' },
  coppock: { name: 'Coppock Curve', label: 'Coppock Curve', minPeriod: 1, defaultPeriod: 10,
    periodLabel: 'Coppock smoothing', color: '#e8b185' },
  cmo: { name: 'CMO', label: 'Chande Momentum Oscillator', minPeriod: 2, defaultPeriod: 20, color: '#82c4e8' },
  vhf: { name: 'Vertical Horizontal Filter', label: 'Vertical Horizontal Filter', minPeriod: 2, defaultPeriod: 28, color: '#bfc18a' },
  psychological_line: { name: 'Psychological Line', label: 'Psychological Line', minPeriod: 1, defaultPeriod: 12, color: '#a2cbe9' },
  trix: { name: 'TRIX', label: 'TRIX', minPeriod: 1, defaultPeriod: 30, color: '#dfba79' },
  vortex: { name: 'Vortex', label: 'Vortex Indicator', minPeriod: 1, defaultPeriod: 14 },
  bop: { name: 'Balance of Power', label: 'Balance of Power', color: '#b5a2e5' },
  daily_pivots: { name: 'Daily Floor Pivots', label: 'Daily Floor Pivots' },
  elder_force: { name: 'Elder Force Index', label: 'Elder Force Index', minPeriod: 1, defaultPeriod: 13, color: '#e5b57f' },
  elder_ray: { name: 'Elder-Ray Index', label: 'Elder-Ray Index', minPeriod: 1, defaultPeriod: 13 },
  demarker: { name: 'DeMarker', label: 'DeMarker', minPeriod: 1, defaultPeriod: 14, color: '#87cbe0' },
  relative_vigor: { name: 'Relative Vigor Index', label: 'Relative Vigor Index', minPeriod: 1, defaultPeriod: 10, color: '#88d6b5' },
  chaikin_volatility: { name: 'Chaikin Volatility', label: 'Chaikin Volatility', minPeriod: 1, defaultPeriod: 10,
    periodLabel: 'Chaikin Volatility smoothing', color: '#a2cee5' },
  aroon: { name: 'Aroon', label: 'Aroon', minPeriod: 1, defaultPeriod: 25 },
  aroon_oscillator: { name: 'Aroon Oscillator', label: 'Aroon Oscillator', minPeriod: 1, defaultPeriod: 25, color: '#98c9ef' },
} as const
export type StudyKind = keyof typeof STUDIES
export const STUDY_KINDS = Object.keys(STUDIES) as StudyKind[]
export const EXTRA_STUDY_PERIODS = {
  atrPeriod: { label: 'Keltner ATR', defaultPeriod: 10 },
  ichimokuBasePeriod: { label: 'Ichimoku base', defaultPeriod: 26 },
  ichimokuLongPeriod: { label: 'Ichimoku long range', defaultPeriod: 52 },
  smoothPeriod: { label: 'Stochastic %K smoothing', defaultPeriod: 3 },
  signalPeriod: { label: 'Stochastic %D', defaultPeriod: 3 },
  stochRsiLookback: { label: 'Stochastic RSI lookback', defaultPeriod: 14 },
  stochRsiSmoothing: { label: 'Stochastic RSI %K smoothing', defaultPeriod: 3 },
  stochRsiSignal: { label: 'Stochastic RSI %D', defaultPeriod: 3 },
  smiFirstPeriod: { label: 'SMI first EMA', defaultPeriod: 25 },
  smiSecondPeriod: { label: 'SMI second EMA', defaultPeriod: 2 },
  smiSignalPeriod: { label: 'SMI signal EMA', defaultPeriod: 9 },
  massSumPeriod: { label: 'Mass Index sum', defaultPeriod: 25 },
  ultimateMiddlePeriod: { label: 'Ultimate Oscillator medium', defaultPeriod: 14 },
  ultimateLongPeriod: { label: 'Ultimate Oscillator long', defaultPeriod: 28 },
  slowPeriod: { label: 'MACD slow', defaultPeriod: 26 },
  macdSignalPeriod: { label: 'MACD signal', defaultPeriod: 9 },
  ppoSlowPeriod: { label: 'PPO slow', defaultPeriod: 26 },
  ppoSignalPeriod: { label: 'PPO signal', defaultPeriod: 9 },
  tsiSlowPeriod: { label: 'TSI slow', defaultPeriod: 25 },
  tsiSignalPeriod: { label: 'TSI signal', defaultPeriod: 7 },
  klingerSlowPeriod: { label: 'Klinger slow', defaultPeriod: 55 },
  klingerSignalPeriod: { label: 'Klinger signal', defaultPeriod: 13 },
  chaikinSlowPeriod: { label: 'Chaikin slow', defaultPeriod: 10 },
  volatilityLookback: { label: 'Chaikin Volatility comparison', defaultPeriod: 10 },
  volumeOscillatorSlowPeriod: { label: 'Volume Oscillator slow', defaultPeriod: 10 },
  coppockFirstPeriod: { label: 'Coppock first change', defaultPeriod: 11 },
  coppockSecondPeriod: { label: 'Coppock second change', defaultPeriod: 14 },
  adxPeriod: { label: 'ADX smoothing', defaultPeriod: 14 },
  roofingHighPeriod: { label: 'Roofing high-pass', defaultPeriod: 48 },
} as const
type ExtraStudyPeriod = keyof typeof EXTRA_STUDY_PERIODS
const EXTRA_PERIODS_BY_STUDY: Partial<Record<StudyKind, readonly ExtraStudyPeriod[]>> = {
  keltner: ['atrPeriod'],
  ichimoku_midpoints: ['ichimokuBasePeriod'],
  ichimoku_cloud: ['ichimokuBasePeriod', 'ichimokuLongPeriod'],
  stochastic: ['smoothPeriod', 'signalPeriod'],
  stochastic_rsi: ['stochRsiLookback', 'stochRsiSmoothing', 'stochRsiSignal'],
  stochastic_momentum: ['smiFirstPeriod', 'smiSecondPeriod', 'smiSignalPeriod'],
  mass_index: ['massSumPeriod'],
  ultimate: ['ultimateMiddlePeriod', 'ultimateLongPeriod'],
  macd: ['slowPeriod', 'macdSignalPeriod'],
  ppo: ['ppoSlowPeriod', 'ppoSignalPeriod'],
  tsi: ['tsiSlowPeriod', 'tsiSignalPeriod'],
  klinger: ['klingerSlowPeriod', 'klingerSignalPeriod'],
  chaikin_oscillator: ['chaikinSlowPeriod'],
  chaikin_volatility: ['volatilityLookback'],
  volume_oscillator: ['volumeOscillatorSlowPeriod'],
  coppock: ['coppockFirstPeriod', 'coppockSecondPeriod'],
  dmi: ['adxPeriod'],
  adxr: ['adxPeriod'],
  roofing_filter: ['roofingHighPeriod'],
}
export function extraStudyPeriods(kind: StudyKind): readonly ExtraStudyPeriod[] {
  return EXTRA_PERIODS_BY_STUDY[kind] ?? []
}
export const ICHIMOKU_DISPLACEMENT_BARS = 26
export const DEFAULT_T3_FACTOR = 7000
export function validT3Factor(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= 10_000
}
export type StudySettings = { enabled: boolean; period?: number; t3FactorBasisPoints?: number } &
  Partial<Record<ExtraStudyPeriod, number>>
export function hasStudyPeriod(kind: StudyKind): boolean {
  return 'defaultPeriod' in STUDIES[kind]
}
export function defaultStudySettings(kind: StudyKind): StudySettings {
  const description = STUDIES[kind]
  const settings: StudySettings = { enabled: false }
  if ('defaultPeriod' in description) settings.period = description.defaultPeriod
  if (kind === 't3') settings.t3FactorBasisPoints = DEFAULT_T3_FACTOR
  for (const key of extraStudyPeriods(kind)) settings[key] = EXTRA_STUDY_PERIODS[key].defaultPeriod
  return settings
}
export type StudySet = Partial<Record<StudyKind, StudySettings>>
export type StudyValue = number | bigint | null
type BandKind = 'bb' | 'donchian' | 'keltner' | 'acceleration_bands'
const PRICE_AVERAGES = {
  vwma: 'volumeWeightedAverage',
  wma: 'linearlyWeightedAverage',
  dema: 'doubleExponentialMovingAverage',
  tema: 'tripleExponentialMovingAverage',
  hma: 'hullMovingAverage',
  trima: 'triangularMovingAverage',
  lsma: 'leastSquaresMovingAverage',
  kama: 'kaufmanAdaptiveMovingAverage',
} as const
type PriceAverageKind = keyof typeof PRICE_AVERAGES
type PriceStudyKind = BandKind | PriceAverageKind | 't3' | 'daily_pivots' | 'rolling_median' |
  'time_series_forecast' | 'parabolic_sar' | 'supertrend' | 'chandelier_exit' | 'frama' | 'super_smoother' | 'ichimoku_midpoints' | 'ichimoku_cloud' | 'ichimoku_lagging'
function isPriceAverage(kind: StudyKind): kind is PriceAverageKind {
  return Object.hasOwn(PRICE_AVERAGES, kind)
}
type StudyLine<Value> = {
  label?: string
  key?: string
  color: string
  series: Value[]
  stepped?: boolean
  dots?: boolean
}
export type PanelLine = StudyLine<StudyValue> & { histogram?: { negativeColor: string } }
export type PanelStudy = {
  kind: Exclude<StudyKind, PriceStudyKind>
  periods: number[]
  unit?: 'price' | 'volume' | 'index'
  guides?: number[]
  zeroLine?: boolean
  lines: PanelLine[]
}
export type PriceStudy = {
  kind: PriceStudyKind
  periods: number[]
  heading: string
  priceOverlay: true
  lines: StudyLine<bigint | null>[]
  sourceAt?: (number | null)[]
  displayedAt?: (number | null)[]
  displayedIndices?: (number | null)[]
}
export type StudyValues = PanelStudy | PriceStudy
const BAND_LINES = [
  { key: 'lower', label: 'Lower' },
  { key: 'middle', label: 'Middle' },
  { key: 'upper', label: 'Upper' },
] as const
const BAND_STYLE = {
  bb: { name: 'BB', lower: '#8393e1', middle: '#bcb9f2', upper: '#8393e1' },
  donchian: { name: 'Donchian', lower: '#6fc290', middle: '#c0d481', upper: '#6fc290' },
  acceleration_bands: { name: 'Acceleration Bands', lower: '#65b4b8', middle: '#a0d9da', upper: '#65b4b8' },
  keltner: { name: 'Keltner', lower: '#d99970', middle: '#f4cba4', upper: '#d99970' },
} as const

export function isPriceStudy(study: StudyValues): study is PriceStudy {
  return 'priceOverlay' in study
}

function priceBands(kind: BandKind, periods: number[], bands: (PriceBand | null)[]): PriceStudy {
  return {
    kind, periods, heading: BAND_STYLE[kind].name, priceOverlay: true,
    lines: BAND_LINES.map(({ key, label }) => ({
      key, label, color: BAND_STYLE[kind][key], series: bands.map(band => band?.[key] ?? null),
    })),
  }
}

const PIVOT_LINES: readonly { field: Exclude<keyof FloorPivotLevels, 'priorCloseAt'>; key: string; label: string; color: string }[] = [
  { field: 'pivot', key: 'pivot', label: 'P', color: '#e6bb76' },
  { field: 'supportOne', key: 'support_1', label: 'S1', color: '#7dbaa9' },
  { field: 'supportTwo', key: 'support_2', label: 'S2', color: '#56a08b' },
  { field: 'resistanceOne', key: 'resistance_1', label: 'R1', color: '#d7909f' },
  { field: 'resistanceTwo', key: 'resistance_2', label: 'R2', color: '#b9778d' },
]

const LOG_VOLATILITY_FIELDS = {
  parkinson: 'parkinson', yang_zhang: 'yangZhang',
  realized_volatility: 'closeRealized', bipower_volatility: 'bipower',
} as const

export function computeStudies(core: MarketCore, settings: StudySet | undefined, bars: readonly Bar[], sourceBars = bars): StudyValues[] {
  const measuresByPeriod = new Map<number, BollingerMeasures[]>()
  const aroonByPeriod = new Map<number, (AroonValue | null)[]>()
  const regressionByPeriod = new Map<number, CloseRegressionValues[]>()
  const diagnosticsByPeriod = new Map<number, CloseRegressionDiagnostics[]>()
  const forecastErrorsByPeriod = new Map<number, CloseForecastErrors[]>()
  const orderStatsByPeriod = new Map<number, CloseOrderStatistics[]>()
  const volatilityByPeriod = new Map<number, OhlcVolatility[]>()
  const logVolatilityByPeriod = new Map<number, LogVolatility[]>()
  const digitalFiltersByPeriod = new Map<number, DigitalCloseFilters[]>()
  let cumulative: CumulativeVolume[] | undefined
  return STUDY_KINDS.flatMap<StudyValues>(kind => {
    const study = settings?.[kind]
    if (!study?.enabled) return []
    if (kind === 'obv' || kind === 'adl') {
      cumulative ??= core.cumulativeVolume(bars)
      const key = kind === 'obv' ? 'onBalance' : 'accumulationDistribution'
      return [{ kind, periods: [], unit: 'volume', lines: [
        { color: STUDIES[kind].color, series: cumulative.map(row => row[key]) },
      ] }]
    }
    if (kind === 'pvt') return [{ kind, periods: [], unit: 'volume', zeroLine: true, lines: [
      { color: STUDIES.pvt.color, series: core.priceVolumeTrend(bars) },
    ] }]
    if (kind === 'negative_volume_index') return [{ kind, periods: [], unit: 'index', guides: [1000], lines: [
      { color: STUDIES[kind].color, series: core.negativeVolumeIndex(bars) },
    ] }]
    if (kind === 'parabolic_sar') {
      const values = core.parabolicSar(bars)
      return [{ kind, periods: [], heading: STUDIES[kind].name, priceOverlay: true, lines: [
        { key: 'up', label: 'Up', color: '#7bd4b0', series: values.map(point => point.up), dots: true },
        { key: 'down', label: 'Down', color: '#f0a18d', series: values.map(point => point.down), dots: true },
      ] }]
    }
    if (kind === 'ichimoku_lagging') {
      const values = core.ichimokuLaggingSpan(bars)
      return [{
        kind, periods: [ICHIMOKU_DISPLACEMENT_BARS], heading: STUDIES[kind].name, priceOverlay: true,
        displayedAt: values.map(row => row?.displayedAt ?? null),
        displayedIndices: values.map(row => row?.displayedIndex ?? null),
        lines: [{ key: 'source_close', label: 'Source close', color: '#a4a2f0', series: values.map(row => row?.close ?? null) }],
      }]
    }
    if (kind === 'bop') return [{ kind, periods: [], unit: 'index', lines: [
      { color: STUDIES.bop.color, series: core.balanceOfPower(bars) },
    ] }]
    if (kind === 'daily_pivots') {
      const levels = core.dailyFloorPivots(sourceBars, bars.map(bar => bar.time))
      return [{ kind, periods: [], heading: STUDIES[kind].name, priceOverlay: true,
        sourceAt: levels.map(level => level?.priorCloseAt ?? null),
        lines: PIVOT_LINES.map(({ field, key, label, color }) => ({ key, label, color, stepped: true,
          series: levels.map(level => level?.[field] ?? null) })),
      }]
    }
    if (kind === 'williams_ad') return [{ kind, periods: [], unit: 'price', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.williamsAccumulationDistribution(bars) },
    ] }]
    const { period = STUDIES[kind].defaultPeriod } = study
    if (kind === 'ease_of_movement') return [{ kind, periods: [period], unit: 'index', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.easeOfMovement(period, bars) },
    ] }]
    if (kind === 'bb') return [priceBands(kind, [period], core.bollingerBands(period, bars))]
    if (kind === 'close_stddev') return [{ kind, periods: [period], unit: 'price', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.rollingCloseStandardDeviation(period, bars) },
    ] }]
    if (kind === 'forecast_oscillator') return [{ kind, periods: [period], zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.rollingForecastOscillator(period, bars) },
    ] }]
    if (kind === 'mann_kendall_trend') return [{ kind, periods: [period], unit: 'index', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.rollingMannKendallTrend(period, bars) },
    ] }]
    if (kind === 'close_direction_runs') return [{ kind, periods: [period], unit: 'index', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.rollingCloseDirectionRuns(period, bars) },
    ] }]
    if (kind === 'close_iqr') return [{ kind, periods: [period], unit: 'price', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.rollingCloseInterquartileRange(period, bars) },
    ] }]
    if (kind === 'close_mad') return [{ kind, periods: [period], unit: 'price', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.rollingCloseMedianAbsoluteDeviation(period, bars) },
    ] }]
    if (kind === 'ulcer_index') return [{ kind, periods: [period], zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.ulcerIndex(period, bars) },
    ] }]
    if (kind === 'garman_klass' || kind === 'rogers_satchell') {
      let values = volatilityByPeriod.get(period)
      if (!values) {
        values = core.rollingOhlcVolatility(period, bars)
        volatilityByPeriod.set(period, values)
      }
      const key = kind === 'garman_klass' ? 'garmanKlass' : 'rogersSatchell'
      return [{ kind, periods: [period], zeroLine: true, lines: [
        { color: STUDIES[kind].color, series: values.map(row => row[key]) },
      ] }]
    }
    if (kind === 'parkinson' || kind === 'yang_zhang' || kind === 'realized_volatility' || kind === 'bipower_volatility') {
      let values = logVolatilityByPeriod.get(period)
      if (!values) {
        values = core.rollingLogVolatility(period, bars)
        logVolatilityByPeriod.set(period, values)
      }
      const key = LOG_VOLATILITY_FIELDS[kind]
      return [{ kind, periods: [period], zeroLine: true, lines: [
        { color: STUDIES[kind].color, series: values.map(row => row[key]) },
      ] }]
    }
    if (kind === 'rolling_median' || kind === 'close_percentile_rank') {
      let values = orderStatsByPeriod.get(period)
      if (!values) {
        values = core.rollingCloseOrderStatistics(period, bars)
        orderStatsByPeriod.set(period, values)
      }
      if (kind === 'rolling_median') return [{ kind, periods: [period], heading: STUDIES[kind].name, priceOverlay: true,
        lines: [{ color: STUDIES[kind].color, series: values.map(row => row.median) }],
      }]
      return [{ kind, periods: [period], guides: [0, 50, 100], lines: [
        { color: STUDIES[kind].color, series: values.map(row => row.percentileRank) },
      ] }]
    }
    if (kind === 'donchian') return [priceBands(kind, [period], core.donchianChannels(period, bars))]
    if (kind === 'ichimoku_midpoints') {
      const base = study.ichimokuBasePeriod ?? EXTRA_STUDY_PERIODS.ichimokuBasePeriod.defaultPeriod
      const values = core.ichimokuMidpoints(period, base, bars)
      return [{ kind, periods: [period, base], heading: STUDIES[kind].name, priceOverlay: true, lines: [
        { key: 'conversion', label: 'Conversion', color: '#8eb9f0', series: values.map(row => row.conversion) },
        { key: 'base', label: 'Base', color: '#e3ac72', series: values.map(row => row.base) },
      ] }]
    }
    if (kind === 'ichimoku_cloud') {
      const base = study.ichimokuBasePeriod ?? EXTRA_STUDY_PERIODS.ichimokuBasePeriod.defaultPeriod
      const long = study.ichimokuLongPeriod ?? EXTRA_STUDY_PERIODS.ichimokuLongPeriod.defaultPeriod
      const values = core.ichimokuLeadingSpans(period, base, long, bars)
      return [{ kind, periods: [period, base, long], heading: STUDIES[kind].name, priceOverlay: true, lines: [
        { key: 'span_a', label: 'Leading A', color: '#78ccb3', series: values.map(row => row.spanA) },
        { key: 'span_b', label: 'Leading B', color: '#ec9a93', series: values.map(row => row.spanB) },
      ] }]
    }
    if (kind === 'acceleration_bands') return [priceBands(kind, [period], core.accelerationBands(period, bars))]
    if (kind === 'keltner') {
      const atrPeriod = study.atrPeriod ?? EXTRA_STUDY_PERIODS.atrPeriod.defaultPeriod
      return [priceBands(kind, [period, atrPeriod], core.keltnerChannels(period, atrPeriod, bars))]
    }
    if (isPriceAverage(kind)) {
      return [{ kind, periods: [period], heading: STUDIES[kind].name, priceOverlay: true,
        lines: [{ color: STUDIES[kind].color, series: core[PRICE_AVERAGES[kind]](period, bars) }],
      }]
    }
    if (kind === 'frama') return [{ kind, periods: [period], heading: STUDIES[kind].name, priceOverlay: true,
      lines: [{ color: STUDIES[kind].color, series: core.fractalAdaptiveMovingAverage(period, bars) }],
    }]
    if (kind === 'super_smoother' || kind === 'high_pass_filter') {
      let values = digitalFiltersByPeriod.get(period)
      if (!values) {
        values = core.digitalCloseFilters(period, bars)
        digitalFiltersByPeriod.set(period, values)
      }
      if (kind === 'super_smoother') return [{ kind, periods: [period], heading: STUDIES[kind].name,
        priceOverlay: true, lines: [{ color: STUDIES[kind].color, series: values.map(row => row.superSmoother) }],
      }]
      return [{ kind, periods: [period], unit: 'price', zeroLine: true,
        lines: [{ color: STUDIES[kind].color, series: values.map(row => row.highPass) }],
      }]
    }
    if (kind === 'roofing_filter') {
      const high = study.roofingHighPeriod ?? EXTRA_STUDY_PERIODS.roofingHighPeriod.defaultPeriod
      return [{ kind, periods: [period, high], unit: 'price', zeroLine: true,
        lines: [{ color: STUDIES[kind].color, series: core.roofingFilter(period, high, bars) }],
      }]
    }
    if (kind === 't3') {
      const factor = study.t3FactorBasisPoints ?? DEFAULT_T3_FACTOR
      return [{ kind, periods: [period], heading: STUDIES.t3.name, priceOverlay: true, lines: [{
        key: 'factor_' + factor, label: 'T3 ' + period + ' · ' + factor + ' bp',
        color: STUDIES.t3.color, series: core.tillsonT3(period, factor, bars),
      }] }]
    }
    if (kind === 'dmi') {
      const adx = study.adxPeriod ?? EXTRA_STUDY_PERIODS.adxPeriod.defaultPeriod
      const rows = core.directionalMovement(period, adx, bars)
      return [{ kind, periods: [period, adx], lines: [
        { key: 'plus_di', label: '+DI', color: '#6ecb99', series: rows.map(row => row.plusDi) },
        { key: 'minus_di', label: '−DI', color: '#e68a88', series: rows.map(row => row.minusDi) },
        { key: 'adx', label: 'ADX', color: STUDIES.dmi.color, series: rows.map(row => row.adx) },
      ] }]
    }
    if (kind === 'adxr') {
      const adx = study.adxPeriod ?? EXTRA_STUDY_PERIODS.adxPeriod.defaultPeriod
      return [{ kind, periods: [period, adx], guides: [0, 25, 100], lines: [
        { color: STUDIES.adxr.color, series: core.adxRating(period, adx, bars) },
      ] }]
    }
    if (kind === 'vortex') {
      const rows = core.vortexIndicator(period, bars)
      return [{ kind, periods: [period], unit: 'index', guides: [1], lines: [
        { key: 'positive', label: 'VI+', color: '#83ceae', series: rows.map(row => row?.positive ?? null) },
        { key: 'negative', label: 'VI−', color: '#eaa1a2', series: rows.map(row => row?.negative ?? null) },
      ] }]
    }
    if (kind === 'stochastic' || kind === 'stochastic_rsi') {
      const periods = [period, ...extraStudyPeriods(kind).map(key => study[key] ?? EXTRA_STUDY_PERIODS[key].defaultPeriod)]
      const rows = kind === 'stochastic'
        ? core.stochasticOscillator(period, periods[1], periods[2], bars)
        : core.stochasticRsi(period, periods[1], periods[2], periods[3], bars)
      return [{ kind, periods, lines: [
        { key: 'k', label: '%K', color: STUDIES[kind].color, series: rows.map(row => row.percentK) },
        { key: 'd', label: '%D', color: '#f1a98a', series: rows.map(row => row.percentD) },
      ] }]
    }
    if (kind === 'ultimate') {
      const medium = study.ultimateMiddlePeriod ?? EXTRA_STUDY_PERIODS.ultimateMiddlePeriod.defaultPeriod
      const long = study.ultimateLongPeriod ?? EXTRA_STUDY_PERIODS.ultimateLongPeriod.defaultPeriod
      return [{ kind, periods: [period, medium, long], lines: [
        { color: STUDIES[kind].color, series: core.ultimateOscillator(period, medium, long, bars) },
      ] }]
    }
    if (kind === 'stochastic_momentum') {
      const [first, second, signal] = extraStudyPeriods(kind).map(key => study[key] ?? EXTRA_STUDY_PERIODS[key].defaultPeriod)
      const values = core.stochasticMomentumIndex(period, first, second, signal, bars)
      return [{ kind, periods: [period, first, second, signal], guides: [-100, 0, 100], lines: [
        { key: 'line', label: 'Line', color: STUDIES[kind].color, series: values.map(row => row.line) },
        { key: 'signal', label: 'Signal', color: '#f4ba85', series: values.map(row => row.signal) },
      ] }]
    }
    if (kind === 'qstick') return [{ kind, periods: [period], unit: 'price', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.qstick(period, bars) },
    ] }]
    if (kind === 'center_of_gravity') {
      const rows = core.centerOfGravity(period, bars)
      return [{ kind, periods: [period], unit: 'index', zeroLine: true, lines: [
        { key: 'line', label: 'Line', color: STUDIES[kind].color, series: rows.map(row => row.line) },
        { key: 'signal', label: 'Signal', color: '#edbf92', series: rows.map(row => row.signal) },
      ] }]
    }
    if (kind === 'tsi' || kind === 'klinger') {
      const [slow, signal] = extraStudyPeriods(kind).map(key => study[key] ?? EXTRA_STUDY_PERIODS[key].defaultPeriod)
      const rows = kind === 'tsi' ? core.trueStrengthIndex(period, slow, signal, bars) : core.klingerOscillator(period, slow, signal, bars)
      return [{ kind, periods: [period, slow, signal], unit: kind === 'klinger' ? 'volume' : undefined,
        guides: kind === 'tsi' ? [-100, 0, 100] : undefined, zeroLine: kind === 'klinger', lines: [
          { key: 'line', label: 'Line', color: STUDIES[kind].color, series: rows.map(row => row.line) },
          { key: 'signal', label: 'Signal', color: '#efbc84', series: rows.map(row => row.signal) },
        ] }]
    }
    if (kind === 'macd' || kind === 'ppo') {
      const [slow, signal] = extraStudyPeriods(kind).map(key => study[key] ?? EXTRA_STUDY_PERIODS[key].defaultPeriod)
      const rows = kind === 'macd' ? core.macd(period, slow, signal, bars) : core.percentagePriceOscillator(period, slow, signal, bars)
      return [{ kind, periods: [period, slow, signal], unit: kind === 'macd' ? 'price' : undefined, zeroLine: true, lines: [
        { key: 'line', label: 'Line', color: STUDIES[kind].color, series: rows.map(row => row.line) },
        { key: 'signal', label: 'Signal', color: '#f4c384', series: rows.map(row => row.signal) },
        { key: 'histogram', label: 'Histogram', color: '#458b77', series: rows.map(row => row.histogram),
          histogram: { negativeColor: '#a3687f' } },
      ] }]
    }
    if (kind === 'natr') return [{ kind, periods: [period], zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.normalizedAverageTrueRange(period, bars) },
    ] }]
    if (kind === 'choppiness') return [{ kind, periods: [period], unit: 'index', guides: [0, 100], lines: [
      { color: STUDIES[kind].color, series: core.choppinessIndex(period, bars) },
    ] }]
    if (kind === 'mass_index') {
      const sum = study.massSumPeriod ?? EXTRA_STUDY_PERIODS.massSumPeriod.defaultPeriod
      return [{ kind, periods: [period, sum], unit: 'index',
        guides: period === STUDIES[kind].defaultPeriod && sum === EXTRA_STUDY_PERIODS.massSumPeriod.defaultPeriod ? [26.5, 27] : undefined,
        lines: [{ color: STUDIES[kind].color, series: core.massIndex(period, sum, bars) }] }]
    }
    if (kind === 'detrended_price') return [{ kind, periods: [period], unit: 'price', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.detrendedPriceOscillator(period, bars) },
    ] }]
    if (kind === 'chaikin_oscillator') {
      const slow = study.chaikinSlowPeriod ?? EXTRA_STUDY_PERIODS.chaikinSlowPeriod.defaultPeriod
      return [{ kind, periods: [period, slow], unit: 'volume', zeroLine: true, lines: [
        { color: STUDIES[kind].color, series: core.chaikinOscillator(period, slow, bars) },
      ] }]
    }
    if (kind === 'chaikin_money_flow') {
      return [{ kind, periods: [period], zeroLine: true, lines: [
        { color: STUDIES[kind].color, series: core.chaikinMoneyFlow(period, bars) },
      ] }]
    }
    if (kind === 'elder_force') return [{ kind, periods: [period], unit: 'index', zeroLine: true, lines: [
      { color: STUDIES[kind].color, series: core.elderForceIndex(period, bars) },
    ] }]
    if (kind === 'elder_ray') {
      const rows = core.elderRayIndex(period, bars)
      return [{ kind, periods: [period], unit: 'price', zeroLine: true, lines: [
        { key: 'bull', label: 'Bull Power', color: '#77cba5', series: rows.map(row => row?.bull ?? null) },
        { key: 'bear', label: 'Bear Power', color: '#e397a2', series: rows.map(row => row?.bear ?? null) },
      ] }]
    }
    if (kind === 'demarker') return [{ kind, periods: [period], lines: [
      { color: STUDIES[kind].color, series: core.demarker(period, bars) },
    ] }]
    if (kind === 'relative_vigor') {
      const rows = core.relativeVigor(period, bars)
      return [{ kind, periods: [period], lines: [
        { key: 'value', label: 'Vigor', color: STUDIES[kind].color, series: rows.map(row => row.vigor) },
        { key: 'signal', label: 'Signal', color: '#e9b879', series: rows.map(row => row.signal) },
      ] }]
    }
    if (kind === 'chaikin_volatility') {
      const comparison = study.volatilityLookback ?? EXTRA_STUDY_PERIODS.volatilityLookback.defaultPeriod
      return [{ kind, periods: [period, comparison], zeroLine: true, lines: [
        { color: STUDIES[kind].color, series: core.chaikinVolatility(period, comparison, bars) },
      ] }]
    }
    if (kind === 'aroon' || kind === 'aroon_oscillator') {
      let rows = aroonByPeriod.get(period)
      if (!rows) {
        rows = core.aroon(period, bars)
        aroonByPeriod.set(period, rows)
      }
      const lines = kind === 'aroon' ? [
        { key: 'up', label: 'Up', color: '#87cb8d', series: rows.map(row => row?.up ?? null) },
        { key: 'down', label: 'Down', color: '#e39386', series: rows.map(row => row?.down ?? null) },
      ] : [
        { color: STUDIES.aroon_oscillator.color, series: rows.map(row => row?.oscillator ?? null) },
      ]
      return [{ kind, periods: [period], lines }]
    }
    if (kind === 'cci') {
      return [{ kind, periods: [period], unit: 'index', guides: [-100, 0, 100], lines: [
        { color: STUDIES.cci.color, series: core.commodityChannelIndex(period, bars) },
      ] }]
    }
    if (kind === 'roc') {
      return [{ kind, periods: [period], zeroLine: true, lines: [
        { color: STUDIES.roc.color, series: core.rateOfChange(period, bars) },
      ] }]
    }
    if (kind === 'linear_regression_slope' || kind === 'time_series_forecast') {
      let values = regressionByPeriod.get(period)
      if (!values) {
        values = core.rollingCloseRegression(period, bars)
        regressionByPeriod.set(period, values)
      }
      if (kind === 'time_series_forecast') return [{ kind, periods: [period], heading: STUDIES[kind].name,
        priceOverlay: true, lines: [{ color: STUDIES[kind].color, series: values.map(point => point.forecast) }],
      }]
      return [{ kind, periods: [period], unit: 'price', zeroLine: true, lines: [
        { color: STUDIES[kind].color, series: values.map(point => point.slope) },
      ] }]
    }
    if (kind === 'regression_r_squared' || kind === 'regression_residual_stddev') {
      let values = diagnosticsByPeriod.get(period)
      if (!values) {
        values = core.rollingCloseRegressionDiagnostics(period, bars)
        diagnosticsByPeriod.set(period, values)
      }
      const isRSquared = kind === 'regression_r_squared'
      return [{ kind, periods: [period], unit: isRSquared ? undefined : 'price', zeroLine: true, lines: [
        { color: STUDIES[kind].color, series: values.map(point =>
          isRSquared ? point.rSquared : point.residualStandardDeviation) },
      ] }]
    }
    if (kind === 'regression_residual' || kind === 'forecast_error' || kind === 'forecast_mae') {
      let values = forecastErrorsByPeriod.get(period)
      if (!values) {
        values = core.rollingCloseForecastErrors(period, bars)
        forecastErrorsByPeriod.set(period, values)
      }
      const field = kind === 'regression_residual' ? 'fittedResidual' :
        kind === 'forecast_error' ? 'forecastError' : 'meanAbsoluteError'
      return [{ kind, periods: [period], unit: 'price', zeroLine: true,
        lines: [{ color: STUDIES[kind].color, series: values.map(point => point[field]) }],
      }]
    }
    if (kind === 'supertrend') {
      const values = core.supertrend(period, bars)
      return [{ kind, periods: [period], heading: STUDIES[kind].name, priceOverlay: true, lines: [
        { key: 'up', label: 'Up', color: '#72c8a6', series: values.map(point => point.up) },
        { key: 'down', label: 'Down', color: '#e18d99', series: values.map(point => point.down) },
      ] }]
    }
    if (kind === 'chandelier_exit') {
      const values = core.chandelierExit(period, bars)
      return [{ kind, periods: [period], heading: STUDIES[kind].name, priceOverlay: true, lines: [
        { key: 'long', label: 'Long', color: '#91bcec', series: values.map(point => point.long) },
        { key: 'short', label: 'Short', color: '#e9bb8a', series: values.map(point => point.short) },
      ] }]
    }
    if (kind === 'vroc') return [{ kind, periods: [period], zeroLine: true, lines: [
      { color: STUDIES.vroc.color, series: core.volumeRateOfChange(period, bars) },
    ] }]
    if (kind === 'volume_oscillator') {
      const slow = study.volumeOscillatorSlowPeriod ?? EXTRA_STUDY_PERIODS.volumeOscillatorSlowPeriod.defaultPeriod
      return [{ kind, periods: [period, slow], unit: 'volume', zeroLine: true, lines: [
        { color: STUDIES.volume_oscillator.color, series: core.volumeOscillator(period, slow, bars) },
      ] }]
    }
    if (kind === 'coppock') {
      const first = study.coppockFirstPeriod ?? EXTRA_STUDY_PERIODS.coppockFirstPeriod.defaultPeriod
      const second = study.coppockSecondPeriod ?? EXTRA_STUDY_PERIODS.coppockSecondPeriod.defaultPeriod
      return [{ kind, periods: [period, first, second], zeroLine: true, lines: [
        { color: STUDIES[kind].color, series: core.coppockCurve(period, first, second, bars) },
      ] }]
    }
    if (kind === 'cmo' || kind === 'trix') {
      const series = kind === 'cmo' ? core.chandeMomentumOscillator(period, bars) : core.trix(period, bars)
      return [{ kind, periods: [period], zeroLine: true, lines: [{ color: STUDIES[kind].color, series }] }]
    }
    if (kind === 'vhf') return [{ kind, periods: [period], unit: 'index', guides: [0, 1], lines: [
      { color: STUDIES.vhf.color, series: core.verticalHorizontalFilter(period, bars) },
    ] }]
    if (kind === 'psychological_line') return [{ kind, periods: [period], guides: [0, 50, 100], lines: [
      { color: STUDIES.psychological_line.color, series: core.psychologicalLine(period, bars) },
    ] }]
    if (kind === 'kaufman_efficiency') return [{ kind, periods: [period], guides: [0, 50, 100], lines: [
      { color: STUDIES[kind].color, series: core.kaufmanEfficiencyRatio(period, bars) },
    ] }]
    let series: StudyValue[]
    if (kind === 'bb_percent_b' || kind === 'bb_bandwidth') {
      let measures = measuresByPeriod.get(period)
      if (!measures) {
        measures = core.bollingerMeasures(period, bars)
        measuresByPeriod.set(period, measures)
      }
      const key = kind === 'bb_percent_b' ? 'percentB' : 'bandwidth'
      series = measures.map(row => row[key])
    } else if (kind === 'williams_r') {
      series = core.williamsPercentR(period, bars)
    } else if (kind === 'mfi') {
      series = core.moneyFlowIndex(period, bars)
    } else {
      series = core.indicator(kind, period, bars)
    }
    return [{ kind, periods: [period], ...(kind === 'atr' && { unit: 'price' }),
      lines: [{ color: STUDIES[kind].color, series }],
    }]
  })
}

export function studyOverlays(studies: StudyValues[]): ExportOverlay[] {
  return studies.flatMap<ExportOverlay>(study => {
    const overlays: ExportOverlay[] = study.lines.map(line => ({
      name: [study.kind, ...(line.key ? [line.key] : []), ...study.periods].join('_'),
      series: line.series,
    }))
    if (isPriceStudy(study) && study.displayedAt) overlays.push({
      name: [study.kind, 'displayed_utc_seconds', ...study.periods].join('_'),
      series: study.displayedAt.map(time => time === null ? null : BigInt(time) * 1_000_000n),
    })
    return overlays
  })
}

export function isStudyKind(key: string): key is StudyKind {
  return Object.hasOwn(STUDIES, key)
}
const ORDERED_SLOW_PERIODS: Partial<Record<StudyKind, ExtraStudyPeriod>> = {
  macd: 'slowPeriod',
  ppo: 'ppoSlowPeriod',
  tsi: 'tsiSlowPeriod',
  klinger: 'klingerSlowPeriod',
  chaikin_oscillator: 'chaikinSlowPeriod',
  volume_oscillator: 'volumeOscillatorSlowPeriod',
}
export function studyPeriodOrderError(kind: StudyKind, settings: StudySettings): string | undefined {
  if (kind === 'ichimoku_midpoints' || kind === 'ichimoku_cloud') {
    const { period: conversion, ichimokuBasePeriod: base, ichimokuLongPeriod: long } = settings
    if (conversion === undefined || base === undefined || conversion >= base)
      return 'The Ichimoku conversion period must be shorter than the base period.'
    if (kind === 'ichimoku_cloud' && (long === undefined || base >= long))
      return 'The Ichimoku base period must be shorter than the long range.'
    return
  }
  if (kind === 'roofing_filter') {
    if (settings.period === undefined || settings.roofingHighPeriod === undefined || settings.period >= settings.roofingHighPeriod)
      return 'The Roofing Filter smoothing period must be shorter than its high-pass period.'
    return
  }
  if (kind === 'ultimate') {
    const { period, ultimateMiddlePeriod: medium, ultimateLongPeriod: long } = settings
    if (period === undefined || medium === undefined || long === undefined || period >= medium || medium >= long)
      return 'The Ultimate Oscillator short, medium and long periods must increase in that order.'
    return
  }
  const slowKey = ORDERED_SLOW_PERIODS[kind]
  if (slowKey === undefined) return
  const slow = settings[slowKey]
  if (settings.period === undefined || slow === undefined || settings.period >= slow)
    return `The ${STUDIES[kind].name} fast period must be shorter than the slow period.`
}

export function validStudyPeriod(kind: StudyKind, period: unknown): period is number {
  const description = STUDIES[kind]
  return 'minPeriod' in description && validIndicatorPeriod(period) &&
    period >= description.minPeriod && (kind !== 'frama' || period % 2 === 0)
}
