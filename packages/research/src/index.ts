import { instantiateMarketCore } from './core.js'
import type { Bar, EquityConcentration, EquityTargetDrift, FormulaFunction, FormulaResult, ListingDownsideRiskPoint, ListingRiskQuery, MarketCore, PortfolioAllocationQuery, PortfolioAllocationReport } from './core.js'

export type {
  AmericanCashImpliedPrice, AmericanCashPrice, AmericanImplied, BacktestConfig, Bar, CandlePatternHit, CandlePatternSet, CandleRange, CloseForecastErrors, CloseOrderStatistics, CloseRegressionDiagnostics, DepthLevel, DepthStamp, DepthStatus, DepthSweep,
  DigitalCloseFilters, DividendEvent, DividendMovement, GapAndBody,
  CrossSectionFractionMovement, CrossSectionSplitSettlements, CrossSectionTotalReturnSources, CrossSectionTotalReturnReport, CrossSectionTotalReturnSelection,
  CrossSectionActions, CrossSectionConfig, CrossSectionDividendPosting, CrossSectionReport,
  CrossSectionValuationReport, CrossSectionValuationSelection, CrossSectionValuationSources, CrossSectionValuationScore, CrossSectionWalkConfig, CrossSectionFold, CrossSectionScore,
  EquityConcentration, EquityTargetDrift, Filing, FinancialIssuer, FinancialSnapshot,
  SectorValuationGroup, SectorValuationListing, SectorValuationReport,
  UniverseValuationBasis, UniverseValuationMetric, UniverseValuationQuery, UniverseValuationReport, UniverseValuationRow,
  FormulaFunction, FormulaResult, FormulaWalkFold, FormulaWalkObjective, FormulaWalkQuery, FormulaWalkScore, MacroRecord, MacroRelease, MonthlyClose, MonthlyReturn, NotionalBar, OptionAnalytics, OptionCashDividendReport, OptionReport, OptionSnapshot, OptionSource,
  JointScenarioPath, JointScenarioQuery, JointScenarioReport, PortfolioAllocationQuery, PortfolioAllocationReport, PortfolioVarianceQuery, ScenarioAllocation,
  ListingDownsideRiskPoint, ListingRiskQuery, LogVolatility, OhlcVolatility,
  FootprintLevel, FootprintQuery, FxAmount, FxCurrencyValue, FxTranslation, PriceProfile, PriceProfileArea, TradeFlowVolume, IchimokuLaggingPoint, IchimokuLeadingSpans, IchimokuMidpoints,
  PortfolioSnapshot,
  OptionUnavailable, OptionUnderlying, PaperConfig, PaperDepthSnapshot, PaperSnapshot, PaperSplitPosting, QuarterlyValuation,
  ScreenComparisonLeg, ScreenComparisonRow, ScreenCutoff,
  UniverseReturnComparisonLeg, UniverseReturnComparisonQuery, UniverseReturnComparisonRow,
  UniverseReturnDecision, UniverseReturnHistoryQuery, UniverseTotalReturnQuery, UniverseTotalReturnRow, UniverseTotalReturnWindow, UniverseNetTotalReturnRow, GrossHeatmapListing, GrossSectorHeatmap,
  NetHeatmapListing, NetSectorHeatmap, NetSectorHeatmapComparison, SectorReturnComparisonQuery,
  GrossSectorComparisonQuery, GrossSectorHeatmapComparison, Heatmap, HeatmapComparison, HeatmapListing, SectorGroup, MarketBreadth, MarketBreadthPoint, UniverseScreenReport, ScalarPluginPoint, ScreenPrice, ScreenRow, TradeClassification, TradeClassificationQuery, TradeSideBasis, TrailingFourQuarters,
  RecordedTradeMarkout, RecordedTradeMarkoutQuery, RecordedTradePrint, TradeMarkoutStatus,
  SessionTotalReturn, NetSessionTotalReturn, SessionTotalReturnComparison, NetSessionTotalReturnComparison,
  SessionTotalReturnLeg, SessionTotalReturnSources,
  ObservedSessionTotalReturn, ObservedSessionTotalReturnComparison, ObservedSessionTotalReturnLeg,
  ObservedSessionNetTotalReturn, ObservedSessionNetTotalReturnComparison,
  SessionCloseObservation, SessionTotalReturnPriceSource,
  RegressionPredictionErrorBand,
  AnnualReturnPoint, MonthlySeasonality, SeasonalReturnBox, DrawdownEpisode, DrawdownEpisodeClose, DrawdownEpisodes, LagReturn, NormalQq, NormalQqPoint, QuadraticRegressionChannel, RegressionChannel, RegressionMeanErrorBand, ReturnDistribution, ReturnDistributionBin, ReturnDistributionObservation, ReturnEcdf, ReturnEcdfStep, ReturnLag, ReturnLagCorrelation, ReturnLagPoint, SessionRelativeVolumePoint, SessionReturnClose, SessionReturnPoint, SessionWeekday, SessionWeekdayReturns,
  TimeUnderwaterPoint,
} from './core.js'

export const RESEARCH_SDK_VERSION = 1
export const MARKET_CORE_WASM_URL = new URL('./marketweft_core.wasm', import.meta.url).href

export interface EquityConcentrationSnapshot {
  effectiveAt: number
  knownAt: number
  groups: EquityConcentration[]
}

export interface EquityTargetSnapshot {
  effectiveAt: number
  knownAt: number
  rows: EquityTargetDrift[]
}

export interface PortfolioAllocationSnapshot extends PortfolioAllocationReport {
  fromAt: number
  throughAt: number
  knownAt: number
  intervalSeconds: number
  maximumWeightBasisPoints?: number
}

export interface ListingDownsideRiskSnapshot {
  leftListingId: string
  rightListingId: string
  fromAt: number
  throughAt: number
  knownAt: number
  intervalSeconds: number
  windowPeriods: number
  volatilityPeriods: number
  rows: ListingDownsideRiskPoint[]
}

export interface MarketResearch {
  readonly version: typeof RESEARCH_SDK_VERSION
  parseBars(csv: string): Bar[]
  evaluateFormula(source: string, bars: readonly Bar[], functions?: readonly FormulaFunction[]): FormulaResult
  evaluateScalarPlugin: MarketCore['evaluateScalarPlugin']
  evaluateScalarPluginSeries: MarketCore['evaluateScalarPluginSeries']
  annualReturnPaths: MarketCore['annualReturnPaths']
  monthlySeasonality: MarketCore['monthlySeasonality']
  monthlyReturns: MarketCore['monthlyReturns']
  macroIndex: MarketCore['macroIndex']
  macroAsOf: MarketCore['macroAsOf']
  universeScreen: MarketCore['universeScreen']
  universeScreenReport: MarketCore['universeScreenReport']
  universeTotalReturnHistory: MarketCore['universeTotalReturnHistory']
  universeTotalReturnScreen: MarketCore['universeTotalReturnScreen']
  universeNetTotalReturnScreen: MarketCore['universeNetTotalReturnScreen']
  compareUniverseTotalReturnRanks: MarketCore['compareUniverseTotalReturnRanks']
  compareUniverseNetTotalReturnRanks: MarketCore['compareUniverseNetTotalReturnRanks']
  sectorTotalReturnHeatmap: MarketCore['sectorTotalReturnHeatmap']
  sectorNetTotalReturnHeatmap: MarketCore['sectorNetTotalReturnHeatmap']
  compareSectorTotalReturnHeatmaps: MarketCore['compareSectorTotalReturnHeatmaps']
  compareSectorNetTotalReturnHeatmaps: MarketCore['compareSectorNetTotalReturnHeatmaps']
  marketBreadthSeries: MarketCore['marketBreadthSeries']
  sectorHeatmap: MarketCore['sectorHeatmap']
  compareSectorHeatmaps: MarketCore['compareSectorHeatmaps']
  compareUniverseRanks: MarketCore['compareUniverseRanks']
  listingDownsideRiskAsOf(membership: string, closes: string, leftListingId: string, rightListingId: string,
    query: ListingRiskQuery): ListingDownsideRiskSnapshot
  portfolioAllocationAsOf(membership: string, closes: string, listingIds: readonly string[],
    query: PortfolioAllocationQuery): PortfolioAllocationSnapshot
  portfolioScenarios: MarketCore['portfolioScenarios']
  portfolioFxAsOf: MarketCore['portfolioFxAsOf']
  portfolioAsOf: MarketCore['portfolioAsOf']
  crossSectionTotalReturnReplay: MarketCore['crossSectionTotalReturnReplay']
  crossSectionSplitReplay: MarketCore['crossSectionSplitReplay']
  crossSectionReplay: MarketCore['crossSectionReplay']
  crossSectionValuationWalk: MarketCore['crossSectionValuationWalk']
  crossSectionValuationReplay: MarketCore['crossSectionValuationReplay']
  equityConcentrationAsOf(membership: string, holdings: string, closes: string,
    effectiveAt: string, knownAt: string): EquityConcentrationSnapshot
  equityTargetDriftAsOf(membership: string, holdings: string, closes: string, terms: string, targets: string,
    effectiveAt: string, knownAt: string): EquityTargetSnapshot
  recordedDepthSweep: MarketCore['recordedDepthSweep']
  recordedNotionalBars: MarketCore['recordedNotionalBars']
  recordedTradePrints: MarketCore['recordedTradePrints']
  recordedPriceProfile: MarketCore['recordedPriceProfile']
  rollingCloseStandardDeviation: MarketCore['rollingCloseStandardDeviation']
  rollingCloseOrderStatistics: MarketCore['rollingCloseOrderStatistics']
  rollingForecastOscillator: MarketCore['rollingForecastOscillator']
  rollingMannKendallTrend: MarketCore['rollingMannKendallTrend']
  rollingCloseDirectionRuns: MarketCore['rollingCloseDirectionRuns']
  rollingCloseInterquartileRange: MarketCore['rollingCloseInterquartileRange']
  rollingCloseMedianAbsoluteDeviation: MarketCore['rollingCloseMedianAbsoluteDeviation']
  ulcerIndex: MarketCore['ulcerIndex']
  observedDrawdownEpisodes: MarketCore['observedDrawdownEpisodes']
  observedReturnLagCorrelation: MarketCore['observedReturnLagCorrelation']
  observedReturnLag: MarketCore['observedReturnLag']
  observedReturnEcdf: MarketCore['observedReturnEcdf']
  observedNormalQq: MarketCore['observedNormalQq']
  observedReturnDistribution: MarketCore['observedReturnDistribution']
  rollingOhlcVolatility: MarketCore['rollingOhlcVolatility']
  rollingLogVolatility: MarketCore['rollingLogVolatility']
  digitalCloseFilters: MarketCore['digitalCloseFilters']
  roofingFilter: MarketCore['roofingFilter']
  candleRanges: MarketCore['candleRanges']
  gapAndBody: MarketCore['gapAndBody']
  rollingCloseRegressionDiagnostics: MarketCore['rollingCloseRegressionDiagnostics']
  formulaWalk: MarketCore['formulaWalk']
  rollingCloseForecastErrors: MarketCore['rollingCloseForecastErrors']
  raffRegressionChannel: MarketCore['raffRegressionChannel']
  theilSenRegression: MarketCore['theilSenRegression']
  regressionMeanErrorBand: MarketCore['regressionMeanErrorBand']
  regressionPredictionErrorBand: MarketCore['regressionPredictionErrorBand']
  quadraticRegressionChannel: MarketCore['quadraticRegressionChannel']
  parabolicSar: MarketCore['parabolicSar']
  ichimokuLaggingSpan: MarketCore['ichimokuLaggingSpan']
  ichimokuMidpoints: MarketCore['ichimokuMidpoints']
  ichimokuLeadingSpans: MarketCore['ichimokuLeadingSpans']
  fractalAdaptiveMovingAverage: MarketCore['fractalAdaptiveMovingAverage']
  easeOfMovement: MarketCore['easeOfMovement']
  negativeVolumeIndex: MarketCore['negativeVolumeIndex']
  leastSquaresMovingAverage: MarketCore['leastSquaresMovingAverage']
  replayCandlePatterns: MarketCore['replayCandlePatterns']
  sessionTotalReturns: MarketCore['sessionTotalReturns']
  sessionNetTotalReturns: MarketCore['sessionNetTotalReturns']
  compareSessionTotalReturns: MarketCore['compareSessionTotalReturns']
  compareSessionNetTotalReturns: MarketCore['compareSessionNetTotalReturns']
  observedSessionTotalReturns: MarketCore['observedSessionTotalReturns']
  compareObservedSessionTotalReturns: MarketCore['compareObservedSessionTotalReturns']
  observedSessionNetTotalReturns: MarketCore['observedSessionNetTotalReturns']
  compareObservedSessionNetTotalReturns: MarketCore['compareObservedSessionNetTotalReturns']
  sessionWeekdayReturns: MarketCore['sessionWeekdayReturns']
  sessionRelativeVolume: MarketCore['sessionRelativeVolume']
  observedTimeUnderwater: MarketCore['observedTimeUnderwater']
  dividendLedger: MarketCore['dividendLedger']
  dividendPositionLedger: MarketCore['dividendPositionLedger']
  classifyRecordedTrades: MarketCore['classifyRecordedTrades']
  recordedTradeMarkouts: MarketCore['recordedTradeMarkouts']
  paperIndex: MarketCore['paperIndex']
  paperReplay: MarketCore['paperReplay']
  paperDepthIndex: MarketCore['paperDepthIndex']
  paperDepthReplay: MarketCore['paperDepthReplay']
  financialIndex: MarketCore['financialIndex']
  financialSnapshot: MarketCore['financialSnapshot']
  universeValuationScreen: MarketCore['universeValuationScreen']
  sectorValuationScreen: MarketCore['sectorValuationScreen']
  optionIndex: MarketCore['optionIndex']
  optionSnapshot: MarketCore['optionSnapshot']
  americanOptionPrice: MarketCore['americanOptionPrice']
  americanOptionImplied: MarketCore['americanOptionImplied']
  americanOptionCashPrice: MarketCore['americanOptionCashPrice']
  americanOptionCashImplied: MarketCore['americanOptionCashImplied']
}

export async function createResearchEngine(wasm: ArrayBuffer | Uint8Array): Promise<MarketResearch> {
  const input = ArrayBuffer.isView(wasm) ? Uint8Array.from(wasm).buffer : wasm
  const core = await instantiateMarketCore(input)
  return {
    version: RESEARCH_SDK_VERSION,
    parseBars: core.parseCsv,
    evaluateFormula: core.evaluateFormula,
    evaluateScalarPlugin: core.evaluateScalarPlugin,
    evaluateScalarPluginSeries: core.evaluateScalarPluginSeries,
    monthlyReturns: core.monthlyReturns,
    monthlySeasonality: core.monthlySeasonality,
    annualReturnPaths: core.annualReturnPaths,
    macroIndex: core.macroIndex,
    macroAsOf: core.macroAsOf,
    universeScreen: core.universeScreen,
    universeScreenReport: core.universeScreenReport,
    universeTotalReturnHistory: core.universeTotalReturnHistory,
    universeTotalReturnScreen: core.universeTotalReturnScreen,
    universeNetTotalReturnScreen: core.universeNetTotalReturnScreen,
    compareUniverseTotalReturnRanks: core.compareUniverseTotalReturnRanks,
    compareUniverseNetTotalReturnRanks: core.compareUniverseNetTotalReturnRanks,
    sectorTotalReturnHeatmap: core.sectorTotalReturnHeatmap,
    sectorNetTotalReturnHeatmap: core.sectorNetTotalReturnHeatmap,
    compareSectorTotalReturnHeatmaps: core.compareSectorTotalReturnHeatmaps,
    compareSectorNetTotalReturnHeatmaps: core.compareSectorNetTotalReturnHeatmaps,
    marketBreadthSeries: core.marketBreadthSeries,
    sectorHeatmap: core.sectorHeatmap,
    compareSectorHeatmaps: core.compareSectorHeatmaps,
    compareUniverseRanks: core.compareUniverseRanks,
    listingDownsideRiskAsOf(membership, closes, leftListingId, rightListingId, query) {
      const rows = core.listingDownsideRisk(membership, closes, leftListingId, rightListingId, query)
      return {
        leftListingId, rightListingId, rows,
        fromAt: Date.parse(query.from) / 1000, throughAt: Date.parse(query.through) / 1000,
        knownAt: Date.parse(query.known) / 1000, intervalSeconds: query.intervalSeconds,
        windowPeriods: query.windowPeriods, volatilityPeriods: query.volatilityPeriods,
      }
    },
    portfolioAllocationAsOf(membership, closes, listingIds, query) {
      const report = core.portfolioAllocation(membership, closes, listingIds, query)
      return { ...report, fromAt: Date.parse(query.from) / 1000, throughAt: Date.parse(query.through) / 1000,
        knownAt: Date.parse(query.known) / 1000, intervalSeconds: query.intervalSeconds,
        ...(query.maximumWeightBasisPoints === undefined ? {} : { maximumWeightBasisPoints: query.maximumWeightBasisPoints }) }
    },
    portfolioScenarios: core.portfolioScenarios,
    portfolioFxAsOf: core.portfolioFxAsOf,
    portfolioAsOf: core.portfolioAsOf,
    crossSectionTotalReturnReplay: core.crossSectionTotalReturnReplay,
    crossSectionSplitReplay: core.crossSectionSplitReplay,
    crossSectionReplay: core.crossSectionReplay,
    crossSectionValuationReplay: core.crossSectionValuationReplay,
    crossSectionValuationWalk: core.crossSectionValuationWalk,
    equityConcentrationAsOf(membership, holdings, closes, effectiveAt, knownAt) {
      const report = core.portfolioAsOf(membership, holdings, closes, '', effectiveAt, knownAt)
      return { effectiveAt: report.effectiveAt, knownAt: report.knownAt, groups: report.equityConcentration }
    },
    equityTargetDriftAsOf(membership, holdings, closes, terms, targets, effectiveAt, knownAt) {
      if (new TextEncoder().encode(terms).length > 1024 * 1024) throw new Error('Equity target delisting terms exceed 1 MiB.')
      const rows = core.equityTargetDriftAsOf(membership, holdings, closes, terms, targets, effectiveAt, knownAt)
      return { effectiveAt: Date.parse(effectiveAt) / 1000, knownAt: Date.parse(knownAt) / 1000, rows }
    },
    recordedDepthSweep: core.recordedDepthSweep,
    recordedNotionalBars: core.recordedNotionalBars,
    recordedTradePrints: core.recordedTradePrints,
    recordedPriceProfile: core.recordedPriceProfile,
    rollingCloseStandardDeviation: core.rollingCloseStandardDeviation,
    rollingCloseOrderStatistics: core.rollingCloseOrderStatistics,
    rollingForecastOscillator: core.rollingForecastOscillator,
    rollingMannKendallTrend: core.rollingMannKendallTrend,
    rollingCloseDirectionRuns: core.rollingCloseDirectionRuns,
    rollingCloseInterquartileRange: core.rollingCloseInterquartileRange,
    rollingCloseMedianAbsoluteDeviation: core.rollingCloseMedianAbsoluteDeviation,
    ulcerIndex: core.ulcerIndex,
    observedNormalQq: core.observedNormalQq,
    observedReturnEcdf: core.observedReturnEcdf,
    observedReturnLag: core.observedReturnLag,
    observedReturnLagCorrelation: core.observedReturnLagCorrelation,
    observedDrawdownEpisodes: core.observedDrawdownEpisodes,
    observedReturnDistribution: core.observedReturnDistribution,
    rollingOhlcVolatility: core.rollingOhlcVolatility,
    rollingLogVolatility: core.rollingLogVolatility,
    digitalCloseFilters: core.digitalCloseFilters,
    roofingFilter: core.roofingFilter,
    candleRanges: core.candleRanges,
    gapAndBody: core.gapAndBody,
    rollingCloseRegressionDiagnostics: core.rollingCloseRegressionDiagnostics,
    formulaWalk: core.formulaWalk,
    rollingCloseForecastErrors: core.rollingCloseForecastErrors,
    raffRegressionChannel: core.raffRegressionChannel,
    theilSenRegression: core.theilSenRegression,
    regressionMeanErrorBand: core.regressionMeanErrorBand,
    regressionPredictionErrorBand: core.regressionPredictionErrorBand,
    quadraticRegressionChannel: core.quadraticRegressionChannel,
    parabolicSar: core.parabolicSar,
    ichimokuLaggingSpan: core.ichimokuLaggingSpan,
    ichimokuMidpoints: core.ichimokuMidpoints,
    ichimokuLeadingSpans: core.ichimokuLeadingSpans,
    fractalAdaptiveMovingAverage: core.fractalAdaptiveMovingAverage,
    easeOfMovement: core.easeOfMovement,
    negativeVolumeIndex: core.negativeVolumeIndex,
    leastSquaresMovingAverage: core.leastSquaresMovingAverage,
    replayCandlePatterns: core.replayCandlePatterns,
    sessionTotalReturns: core.sessionTotalReturns,
    sessionNetTotalReturns: core.sessionNetTotalReturns,
    compareSessionTotalReturns: core.compareSessionTotalReturns,
    compareSessionNetTotalReturns: core.compareSessionNetTotalReturns,
    observedSessionTotalReturns: core.observedSessionTotalReturns,
    compareObservedSessionTotalReturns: core.compareObservedSessionTotalReturns,
    observedSessionNetTotalReturns: core.observedSessionNetTotalReturns,
    compareObservedSessionNetTotalReturns: core.compareObservedSessionNetTotalReturns,
    sessionWeekdayReturns: core.sessionWeekdayReturns,
    sessionRelativeVolume: core.sessionRelativeVolume,
    observedTimeUnderwater: core.observedTimeUnderwater,
    dividendLedger: core.dividendLedger,
    dividendPositionLedger: core.dividendPositionLedger,
    classifyRecordedTrades: core.classifyRecordedTrades,
    recordedTradeMarkouts: core.recordedTradeMarkouts,
    paperIndex: core.paperIndex,
    paperReplay: core.paperReplay,
    paperDepthIndex: core.paperDepthIndex,
    paperDepthReplay: core.paperDepthReplay,
    financialIndex: core.financialIndex,
    financialSnapshot: core.financialSnapshot,
    universeValuationScreen: core.universeValuationScreen,
    sectorValuationScreen: core.sectorValuationScreen,
    optionIndex: core.optionIndex,
    optionSnapshot: core.optionSnapshot,
    americanOptionPrice: core.americanOptionPrice,
    americanOptionImplied: core.americanOptionImplied,
    americanOptionCashPrice: core.americanOptionCashPrice,
    americanOptionCashImplied: core.americanOptionCashImplied,
  }
}
