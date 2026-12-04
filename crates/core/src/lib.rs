//! Fixed-point, bar-close calculations shared by native consumers and WebAssembly.

mod acceleration_bands;
mod actions;
mod alerts;
mod anchored_twap;
mod anchored_vwap;
mod annual_return_paths;
mod aroon;
mod atr;
mod atr_overlays;
mod backtest;
mod bollinger;
mod bollinger_measures;
mod candle_patterns;
mod candle_range;
mod chaikin;
mod chart_movement;
mod choppiness_and_smi;
mod close_change;
mod close_distribution;
mod close_swings;
mod cross_section;
mod cross_section_liquidity;
mod cumulative_volume;
mod delisting;
mod depth;
mod digital_filters;
mod direction_runs;
mod directional;
mod displaced_price_and_mass;
mod dividend;
mod donchian;
mod drawdown_episodes;
mod drawing;
mod financial_wire;
mod floor_pivots;
mod force_and_volatility;
mod formula;
mod formula_walk;
mod fundamentals;
mod fx;
mod fx_wire;
mod heikin_ashi;
mod history;
mod indicator;
mod kagi;
mod keltner;
mod line_break;
mod macd;
mod macro_calendar;
mod macro_wire;
mod monthly_returns;
mod monthly_seasonality;
mod moving_averages;
mod normal_qq;
mod normalized_indicators;
mod notional_bars;
mod ohlc_volatility;
mod option_cash;
mod option_chain;
mod option_price;
mod option_wire;
mod paired_moments;
mod paper;
mod paper_replay;
mod parabolic_sar;
mod point_figure;
mod portfolio;
mod portfolio_allocation_wire;
mod portfolio_scenario_wire;
mod price_body_studies;
mod price_momentum;
mod provider_history;
mod range_bars;
mod range_oscillators;
mod range_position;
mod recorded_trade_wire;
mod regression_channel;
mod renko;
mod replay;
pub mod research;
mod return_distribution;
mod return_ecdf;
mod return_lag;
mod return_lag_correlation;
mod rsi;
mod scalar_plugin;
mod scenarios;
mod screen;
mod sector;
mod sector_total_return;
mod sector_valuation;
mod sector_wire;
mod session_relative_volume;
mod session_total_return;
mod session_weekday_returns;
mod stochastic;
mod strength_and_volume;
mod tick_bars;
mod timeframe;
mod ultimate;
mod universe;
mod universe_total_return;
mod universe_valuation;
mod vigor_and_demarker;
mod volume_bars;
mod volume_movement;
mod walk_forward;
#[cfg(target_arch = "wasm32")]
mod wasm;
mod weighted_volume;
mod wide_unsigned;
mod wilder;

pub use acceleration_bands::acceleration_bands;
pub use actions::{
    parse_split_revisions, parse_splits, ShareRatio, Split, SplitBook, SplitRevision,
    SplitRevisionBook, MAX_SPLIT_ROWS,
};
pub use alerts::{
    AlertBook, AlertDirection, AlertNotification, AlertRule, Comparator, Observation,
};
pub use anchored_twap::{anchored_twap, AnchoredTwapPoint};
pub use anchored_vwap::{anchored_vwap, AnchoredVwapPoint};
pub use annual_return_paths::{annual_return_paths, AnnualReturnPoint};
pub use aroon::{aroon, AroonValue};
pub use atr::{average_true_range, observed_true_ranges, TrueRangePoint};
pub use atr_overlays::{chandelier_exit, supertrend, ChandelierExit, SupertrendPoint};
pub use backtest::{
    backtest, backtest_with_formulas, backtest_with_trades, validate_formula_strategy,
    validate_formula_strategy_with_library, BacktestConfig, BacktestMark, BacktestReport,
    BacktestSignal, FormulaBacktestConfig, FormulaBacktestReport, FormulaBacktestSignal,
    RecordedBacktestCutoffs,
};
pub use bollinger::PriceBand as BollingerBand;
pub use bollinger::{bollinger_bands, rolling_close_standard_deviation, PriceBand};
pub use bollinger_measures::{bollinger_measures, BollingerMeasures};
pub use candle_patterns::{
    observed_candle_patterns, replay_candle_patterns, replay_candle_range_patterns,
    replay_long_shadow_patterns, CandlePattern, CandlePatternHit, ObservedCandlePattern,
    MAX_CANDLE_PATTERN_HITS,
};
pub use candle_range::{candle_ranges, CandleRange};
pub use chaikin::{chaikin_money_flow, chaikin_oscillator};
pub use chart_movement::PriceMovement;
pub use choppiness_and_smi::{
    choppiness_index, stochastic_momentum_index, StochasticMomentumValue,
};
pub use close_change::{close_changes, gap_and_body, opening_gaps, GapAndBody, OpeningGap};
pub use close_distribution::{observed_close_distributions, CloseDistribution};
pub use close_swings::{confirmed_close_swings, ConfirmedSwing, SwingSide};
pub use cross_section::{
    CrossSectionActionSources, CrossSectionCandidate, CrossSectionCapitalReturnClaim,
    CrossSectionCapitalReturnPosting, CrossSectionConfig, CrossSectionDelistingClaim,
    CrossSectionDelistingPosting, CrossSectionDistributionSources, CrossSectionDividendPosting,
    CrossSectionEvent, CrossSectionFold, CrossSectionFractionMovement, CrossSectionPosition,
    CrossSectionReport, CrossSectionScore, CrossSectionSplitPosting, CrossSectionSuccessorClaim,
    CrossSectionSuccessorPosting, CrossSectionTotalReturnActions, CrossSectionTotalReturnReport,
    CrossSectionTotalReturnSources, CrossSectionValuationCandidate, CrossSectionValuationReport,
    CrossSectionValuationSelection, CrossSectionValuationSources, CrossSectionValuationWalkConfig,
    CrossSectionWalkConfig, RankingDecision,
};
pub use cross_section_liquidity::{LiquidityTape, ReplayLiquidity};
pub use cumulative_volume::{cumulative_volume, price_volume_trend, CumulativeVolume};
pub use delisting::{
    parse_delistings, CashOffer, DelistingBook, DelistingCashPosting, DelistingState,
    DelistingTerms, DelistingValuation, ReferenceClose,
};
pub use depth::{
    BestQuote, DepthExecution, DepthLevel, DepthStamp, DepthStatus, DepthSweep, DepthTape,
    DepthView, PaperDepthReplay, PaperDepthReport, StampedDepthLevel,
};
pub use digital_filters::{
    digital_close_filters, fractal_adaptive_moving_average, roofing_filter, DigitalCloseFilters,
};
pub use direction_runs::rolling_close_direction_runs;
pub use directional::{adx_rating, directional_movement, DirectionalMovement};
pub use displaced_price_and_mass::{detrended_price_oscillator, mass_index};
pub use dividend::{
    parse_dividend_positions, parse_dividends, parse_replay_dividends, Dividend, DividendBook,
    DividendEvent, DividendKind, DividendMovement, DividendPositions, PositionObservation,
};
pub use donchian::{
    donchian_channels, ichimoku_lagging_span, ichimoku_leading_spans, ichimoku_midpoints,
    IchimokuLaggingPoint, IchimokuLeadingSpans, IchimokuMidpoints,
};
pub use drawdown_episodes::{
    observed_drawdown_episodes, DrawdownClose, DrawdownEpisode, DrawdownEpisodes, DrawdownStatus,
};
pub use drawing::{
    fibonacci_channel_levels, fibonacci_circle_levels, gann_box_levels, gann_fan_levels,
    measure_drawing, measure_risk_reward, DrawingEndpoint, DrawingMeasurement,
    FibonacciChannelLevel, FibonacciCircleLevel, GannFanLevel, RiskRewardMeasurement,
    RiskRewardSide,
};
pub use floor_pivots::{daily_floor_pivots, FloorPivotLevels};
pub use force_and_volatility::{
    chaikin_volatility, elder_force_index, elder_ray_index, ElderRayValue,
};
pub use formula::{Formula, FormulaFunctionDefinition, FormulaLibrary, FORMULA_VERSION};
pub use formula_walk::{
    walk_forward_formulas, walk_forward_formulas_ranked, FormulaWalkCandidate, FormulaWalkConfig,
    FormulaWalkFold, FormulaWalkObjective, FormulaWalkScore,
};
pub use fundamentals::{
    Filing, FinancialBook, MarketCap, Multiple, QuarterlyFinancials, QuarterlyValuation,
    TrailingFourQuarters, Valuation,
};
pub use fx::{FxAmount, FxBook, FxCurrencyValue, FxRateEvidence, FxTranslation};
pub use heikin_ashi::heikin_ashi;
pub use history::{exact_utc as parse_exact_utc, parse_csv, Bar};
pub use indicator::{indicator, Average};
pub use kagi::{kagi, KagiSegment, KagiWeight};
pub use keltner::keltner_channels;
pub use line_break::three_line_break;
pub use macd::{macd, MacdValue};
pub use macro_calendar::{MacroCalendar, ReleaseRecord, ReleaseSnapshot, ReportKind};
pub use monthly_returns::{
    monthly_returns, MonthWindow, MonthlyClose, MonthlyReturn, MAX_MONTHLY_RETURN_YEARS,
};
pub use monthly_seasonality::{monthly_seasonality, MonthlySeasonality, SeasonalReturnBox};
pub use moving_averages::{
    double_exponential_moving_average, hull_moving_average, kaufman_adaptive_moving_average,
    kaufman_efficiency_ratio, linearly_weighted_average, tillson_t3, triangular_moving_average,
    triple_exponential_moving_average,
};
pub use normal_qq::{observed_normal_qq, NormalQq, NormalQqPoint};
pub use normalized_indicators::{
    normalized_average_true_range, percentage_price_oscillator, PpoValue,
};
pub use notional_bars::NotionalBar;
pub use option_cash::CashOptionDividend;
pub use option_chain::{
    AmericanCashImpliedRequest, AmericanCashImpliedValuation, AmericanCashRequest,
    AmericanCashValuation, AmericanValuation, AmericanValuationRequest, CashOptionError,
    ChainSnapshot, Contract, ExerciseStyle, OptionBook, OptionBookError, OptionQuote, OptionRow,
    QuoteStatus, Underlying, UnderlyingQuote,
};
pub use option_price::{
    AmericanImplied, EuropeanOption, ModelError, OptionAnalytics, OptionSide, OptionTerms,
    MAX_AMERICAN_STEPS,
};
pub use paper::{
    Action as PaperAction, Apply as PaperApply, LedgerError as PaperError, Order as PaperOrder,
    OrderStatus as PaperOrderStatus, PaperAccount, PaperConfig, PaperEvent, PaperReceipt,
    Position as PaperPosition, Rejection as PaperRejection, Side as PaperSide,
    SplitPosting as PaperSplitPosting, SplitSettlement as PaperSplitSettlement,
};
pub use paper_replay::{parse_paper_config, PaperReplay};
pub use parabolic_sar::{parabolic_sar, ParabolicSarPoint};
pub use point_figure::{point_and_figure, PointFigureBox, PointFigureMark};
pub use portfolio::{
    compare_portfolio_capital_returns, portfolio_capital_returns_as_of, portfolio_rights_as_of,
    portfolio_rights_exercises_as_of, portfolio_rights_settlement_journal,
    portfolio_spin_off_basis_as_of, portfolio_spin_off_cash_as_of, portfolio_spin_offs_as_of,
    portfolio_successor_delivery_ledger, portfolio_successor_shares_as_of, CapitalReturnAmounts,
    CapitalReturnBasis, CapitalReturnComparison, CapitalReturnCutoff, CapitalReturnMovement,
    ChildShares, EquityConcentration, EquityConcentrationChange, EquityConcentrationPosition,
    EquityTargetBook, EquityTargetChange, EquityTargetDrift, EquityTargetReport, PortfolioBook,
    PortfolioCapitalReturn, PortfolioCurrency, PortfolioDividendRow, PortfolioDividendState,
    PortfolioIncomeCurrency, PortfolioIncomeSnapshot, PortfolioRow, PortfolioSnapshot,
    PortfolioSpinOffReport, PortfolioSpinOffRow, PortfolioSpinOffState, PortfolioState,
    RightsEntitlement, RightsExerciseAllocation, RightsExerciseRow, RightsExerciseSettlement,
    RightsExerciseStage, RightsFractionPolicy, RightsOfferingPhase, RightsOfferingRow,
    RightsOfferingTerms, RightsRequestAssessment, RightsSettlementAsset, RightsSettlementPosting,
    SpinOffBasisAllocation, SpinOffBasisRow, SpinOffBasisState, SpinOffBasisTerms, SpinOffCashRow,
    SpinOffCashState, SpinOffCashTerms, SuccessorDeliveryPosting, SuccessorShareDelta,
    SuccessorShareRow, SuccessorShareState, SuccessorShareTerms,
};
pub use price_body_studies::{
    center_of_gravity, qstick, williams_accumulation_distribution, CenterOfGravityValue,
};
pub use price_momentum::{
    chande_momentum_oscillator, commodity_channel_index, coppock_curve, observed_drawdown,
    observed_time_underwater, psychological_line, rate_of_change, rebased_percent_changes,
    rolling_close_interquartile_range, rolling_close_median_absolute_deviation,
    rolling_close_order_statistics, rolling_mann_kendall_trend, trix, vertical_horizontal_filter,
    CloseOrderStatistic, DrawdownPoint, TimeUnderwaterPoint,
};
pub use provider_history::{ProviderBar, ProviderHistory, ProviderObservation};
pub use range_bars::RangeBar;
pub use range_oscillators::{balance_of_power, vortex_indicator, VortexValue};
pub use range_position::williams_percent_r;
pub use regression_channel::{
    least_squares_moving_average, quadratic_regression_channel, raff_regression_channel,
    regression_channel, regression_mean_error_band, regression_prediction_error_band,
    rolling_close_forecast_errors, rolling_close_regression, rolling_close_regression_diagnostics,
    rolling_forecast_oscillator, theil_sen_regression, CloseForecastErrors,
    CloseRegressionDiagnostics, CloseRegressionValues, QuadraticRegressionChannel,
    RegressionChannel, RegressionMeanErrorBand, RegressionPredictionErrorBand,
};
pub use renko::renko;
pub use return_distribution::{observed_return_distribution, ReturnBin, ReturnDistribution};
pub use return_ecdf::{observed_return_ecdf, ReturnEcdf, ReturnEcdfStep};
pub use return_lag::{observed_return_lag, LagReturn, ReturnLag, ReturnLagPoint};
pub use return_lag_correlation::{observed_return_lag_correlation, ReturnLagCorrelation};
pub use scalar_plugin::{
    evaluate_scalar_plugin, evaluate_scalar_plugin_series, ScalarPluginPoint,
    MAX_SCALAR_PLUGIN_BYTES, MAX_SCALAR_PLUGIN_SERIES_BARS,
};
pub use weighted_volume::{
    money_flow_index, volume_oscillator, volume_rate_of_change, volume_weighted_average,
};
pub type RenkoBrick = PriceMovement;
pub use ohlc_volatility::{
    rolling_log_volatility, rolling_ohlc_volatility, ulcer_index, LogVolatility, OhlcVolatility,
};
pub use replay::{parse_sessions, replay, EventKind, ReplayEvent, Session};
pub use rsi::relative_strength_index;
pub use scenarios::{run_scenarios, ScenarioConfig, ScenarioReport, ScenarioStats, ThreeQuantiles};
pub use screen::{
    HistoricalAllocation, ListingDownsideRiskPoint, ListingRiskPoint, ListingRiskQuery,
    MarketBreadth, MarketBreadthPoint, PortfolioAllocationListing, PortfolioAllocationReport,
    PortfolioAllocationSample, PortfolioScenarioConfig, PortfolioScenarioPath,
    PortfolioScenarioReport, PortfolioVarianceAllocation, PortfolioVarianceQuery,
    PortfolioVarianceReport, PortfolioVarianceSample, PriceBook, PriceObservation,
    RelativeLegPoint, RelativePoint, ScenarioAllocation, ScenarioCoverage, ScreenComparisonLeg,
    ScreenComparisonRow, ScreenCutoff, ScreenRow,
};
pub use sector::{Classification, Heatmap, HeatmapComparison, HeatmapListing, SectorGroup};
pub use sector_total_return::{
    GrossHeatmapListing, GrossSectorGroup, GrossSectorHeatmap, GrossSectorHeatmapComparison,
    SectorTotalReturnGroup, SectorTotalReturnHeatmap, SectorTotalReturnHeatmapComparison,
    SectorTotalReturnListing,
};
pub use sector_valuation::{
    screen_sector_valuation, SectorValuationGroup, SectorValuationListing, SectorValuationReport,
};
pub use session_relative_volume::{session_relative_volume, SessionRelativeVolumePoint};
pub use session_total_return::{
    compare_observed_session_net_total_returns, compare_observed_session_total_returns,
    compare_session_net_total_returns, compare_session_total_returns,
    observed_session_net_total_returns, observed_session_total_returns, session_net_total_returns,
    session_total_returns, LinkedReturnWindow, ObservedSessionTotalReturn,
    ObservedSessionTotalReturnComparison, ObservedSessionTotalReturnSeries,
    SessionCloseObservation, SessionTotalReturn, SessionTotalReturnComparison,
    SessionTotalReturnPriceSource, SessionTotalReturnQuery, SessionTotalReturnSeries,
    TotalReturnStatus,
};
pub use session_weekday_returns::{
    session_weekday_returns, SessionReturnClose, SessionReturnPoint, SessionWeekday,
    SessionWeekdayReturns,
};
pub use stochastic::{stochastic_oscillator, stochastic_rsi, StochasticValue};
pub use strength_and_volume::{klinger_oscillator, true_strength_index, OscillatorSignal};
pub use tick_bars::{
    AggressorSide, FlowVolume, FootprintBar, FootprintLevel, PriceProfile, ProfileArea,
    ProfileLevel, RecordedTradePrint, TickBar, TradeClassification, TradeClassificationConfig,
    TradeMarkout, TradeMarkoutStatus, TradeSideBasis, TradeTape, TradeWindow,
};
pub use timeframe::{
    aggregate_session_timeframe, aggregate_timeframe, SessionTimeframeBar, TimeframeBar,
};
pub use ultimate::ultimate_oscillator;
pub use universe::{parse_universe, UniverseAction, UniverseBook, UniverseChange};
pub use universe_total_return::{
    UniverseReturnDecision, UniverseReturnHistoryQuery, UniverseTotalReturnComparisonLeg,
    UniverseTotalReturnComparisonRow, UniverseTotalReturnQuery, UniverseTotalReturnRow,
    UniverseTotalReturnStatus,
};
pub use universe_valuation::{
    screen_universe_valuation, ListingIssuerLink, UniverseValuationRow, ValuationScreenBasis,
    ValuationScreenMetric, ValuationScreenQuery, ValuationScreenStatus,
};
pub use vigor_and_demarker::{demarker, relative_vigor, RelativeVigorValue};
pub use volume_bars::VolumeBar;
pub use volume_movement::{ease_of_movement, negative_volume_index};
pub use walk_forward::{
    walk_forward, CandidateScore, SmaCandidate, WalkForwardConfig, WalkForwardFold,
};

pub const SCALE: i64 = 1_000_000;
/// Bound keeps each six-place tick distinguishable through the browser number boundary.
pub const MAX_TICKS: i64 = 2_000_000_000 * SCALE;
pub const MAX_BARS: usize = 100_000;
pub const MAX_INPUT_BYTES: usize = 8 * 1024 * 1024;

/// The same ticker on different venues is a different instrument.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Instrument {
    pub venue: String,
    pub symbol: String,
}

impl Instrument {
    pub fn new(venue: &str, symbol: &str) -> Result<Self, String> {
        fn component(value: &str) -> Result<String, String> {
            let value = value.trim();
            if !(1..=32).contains(&value.len())
                || !value
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-/".contains(&c))
            {
                return Err("Use 1–32 ASCII letters, digits, dots, underscores, hyphens or slashes for each instrument component.".into());
            }
            Ok(value.to_ascii_uppercase())
        }
        Ok(Self {
            venue: component(venue)?,
            symbol: component(symbol)?,
        })
    }
}

impl std::fmt::Display for Instrument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.venue, self.symbol)
    }
}
