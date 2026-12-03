"""Read-only research backed by the local MarketWeft Rust engine."""

from dataclasses import dataclass, field
from datetime import date, datetime
import math
from pathlib import Path
import re
import subprocess
from typing import Literal, Sequence, cast

__all__ = [
    "AmericanOptionValuation", "OptionCashDividend",
    "CandlePatternHit", "CandlePatternScan",
    "DividendLedgerEvent", "DividendLedgerMovement", "DividendLedgerSnapshot",
    "EquityConcentration", "EquityConcentrationPosition", "EquityConcentrationSnapshot",
    "EquityTargetDrift", "EquityTargetReport", "EquityTargetSnapshot",
    "FinancialFiling", "FinancialMarketCap", "FinancialMultiple", "FinancialMultiples",
    "FinancialSnapshot", "FinancialTrailing",
    "FormulaFunction", "FormulaResult", "FormulaRow",
    "FxAmount", "FxCurrencyValue", "FxRateEvidence", "FxTranslation",
    "ListingDownsideRiskPoint", "ListingDownsideRiskSnapshot",
    "MacroRecord", "MacroRelease",
    "MonthlyClose", "MonthlyReturn", "NormalQq", "NormalQqPoint",
    "NotionalBar", "NotionalBarsSnapshot",
    "OptionChainAnalytics", "OptionChainQuote", "OptionChainSnapshot", "OptionUnderlyingQuote",
    "PortfolioAllocationListing", "PortfolioAllocationSample", "PortfolioAllocationSnapshot",
    "PortfolioScenarioCoverage", "PortfolioScenarioPath", "PortfolioScenarioResult", "ScenarioAllocation",
    "RecordedMarkoutLevel", "RecordedMarkoutQuote", "RecordedPriceProfile",
    "RecordedProfileArea", "RecordedProfileLevel", "RecordedTradeMarkout",
    "RecordedTradeMarkoutsSnapshot", "RecordedTradePrint", "RecordedTradePrintsSnapshot",
    "ResearchEngine", "ResearchError", "ReturnDistribution", "ReturnDistributionBin", "ScalarPluginPoint",
    "MarketBreadth", "MarketBreadthPoint", "MarketBreadthSeries",
    "ScreenPrice", "ScreenReport", "ScreenResult", "ScreenRow",
    "SectorHeatmap", "SectorHeatmapComparison", "SectorHeatmapGroup", "SectorHeatmapListing",
    "SessionReturnClose", "SessionReturnPoint", "SessionWeekday", "SessionWeekdayDistribution",
    "SessionTotalReturnComparisonPoint", "SessionTotalReturnComparisonSnapshot", "SessionTotalReturnLeg",
    "SessionTotalReturnPoint", "SessionTotalReturnSnapshot",
    "ObservedSessionTotalReturnLeg", "ObservedSessionTotalReturnPoint", "ObservedSessionTotalReturnSnapshot",
    "ObservedSessionTotalReturnComparisonPoint", "ObservedSessionTotalReturnComparisonSnapshot", "SessionCloseObservation",
    "GrossHeatmapListing", "GrossSectorGroup", "GrossSectorHeatmap", "GrossSectorHeatmapComparison",
    "NetHeatmapListing", "NetSectorGroup", "NetSectorHeatmap", "NetSectorHeatmapComparison",
    "UniverseTotalReturnScreen", "UniverseTotalReturnRow", "UniverseNetTotalReturnRow", "UniverseNetTotalReturnScreen", "UniverseTotalReturnWindow",
    "SessionWeekdayReturns",
    "SessionRelativeVolumePoint", "SessionRelativeVolumeSnapshot",
]

_NAME = re.compile(r"[A-Za-z_][A-Za-z0-9_]{0,31}\Z")
_IDENTITY = re.compile(r"[A-Za-z0-9._-]{1,40}\Z")
_INSTRUMENT = re.compile(r"[A-Z0-9._/-]{1,32}:[A-Z0-9._/-]{1,32}\Z")
_CURRENCY = re.compile(r"[A-Z]{3}\Z")
_UTC = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z\Z")
_WHOLE = re.compile(r"-?(?:0|[1-9][0-9]{0,18})\Z")
_WIDE = re.compile(r"-?(?:0|[1-9][0-9]{0,38})\Z")
_MIN_I64 = -(1 << 63)
_MAX_I64 = (1 << 63) - 1
_MAX_SOURCE = 2048
_MAX_CSV = 8 * 1024 * 1024
_MAX_SCALAR_PLUGIN = 64 * 1024
_MAX_SCALAR_SERIES = 256
_SCREEN_PROTOCOL = "marketweft-screen"
_SCREEN_REPORT_PROTOCOL = "marketweft-screen-report"
_UNIVERSE_TOTAL_RETURN_PROTOCOL = "marketweft-universe-total-return"
_GROSS_RANK_COMPARISON_PROTOCOL = "marketweft-universe-total-return-comparison"
_NET_RANK_COMPARISON_PROTOCOL = "marketweft-universe-net-total-return-comparison"
_UNIVERSE_NET_TOTAL_RETURN_PROTOCOL = "marketweft-universe-net-total-return"
_GROSS_SECTORS_PROTOCOL = "marketweft-sector-total-return"
_NET_SECTORS_PROTOCOL = "marketweft-sector-net-total-return"
_GROSS_SECTOR_COMPARISON_PROTOCOL = "marketweft-sector-total-return-comparison"
_NET_SECTOR_COMPARISON_PROTOCOL = "marketweft-sector-net-total-return-comparison"
_GROSS_INDEX_BASE = 100 * 10**12
_UNIVERSE_TOTAL_RETURN_STATUSES = ("complete", "missing-baseline", "missing-target",
                                   "missing-interior", "currency-mismatch")
_BREADTH_SERIES_PROTOCOL = "marketweft-breadth-series"
_SECTOR_HEATMAP_PROTOCOL = "marketweft-sector-heatmap"
_SECTOR_COMPARISON_PROTOCOL = "marketweft-sector-comparison"
_SECTOR_LABEL = re.compile(r"[A-Za-z0-9 ._/&-]{1,40}\Z")
_MONTHLY_PROTOCOL = "marketweft-monthly-returns"
_RETURN_DISTRIBUTION_PROTOCOL = "marketweft-return-distribution"
_NORMAL_QQ_PROTOCOL = "marketweft-normal-qq"
_CANDLE_PATTERN_PROTOCOL = "marketweft-candle-patterns"
_MAX_CANDLE_PATTERN_HITS = 300_000
_CANDLE_CONTEXT = {
    "classic": {
        "doji": 0,
        **dict.fromkeys(("bullish-engulfing", "bearish-engulfing", "piercing", "dark-cloud-cover",
                         "bullish-harami", "bearish-harami", "bullish-harami-cross", "bearish-harami-cross"), 1),
        **dict.fromkeys(("morning-star", "evening-star", "morning-doji-star", "evening-doji-star"), 2),
    },
    "range": dict.fromkeys(("inside-bar", "outside-bar"), 1),
    "long-shadow": dict.fromkeys(("hammer", "hanging-man", "inverted-hammer", "shooting-star"), 3),
}
_MACRO_PROTOCOL = "marketweft-macro-calendar"
_NOTIONAL_BARS_PROTOCOL = "marketweft-notional-bars"
_TRADE_PRINTS_PROTOCOL = "marketweft-recorded-trade-prints"
_PRICE_PROFILE_PROTOCOL = "marketweft-recorded-price-profile"
_TRADE_MARKOUTS_PROTOCOL = "marketweft-recorded-trade-markouts"
_DIVIDEND_LEDGER_PROTOCOL = "marketweft-dividend-ledger"
_SESSION_RELATIVE_VOLUME_PROTOCOL = "marketweft-session-relative-volume"
_SESSION_TOTAL_RETURN_PROTOCOL = "marketweft-session-total-returns"
_SESSION_NET_TOTAL_RETURN_PROTOCOL = "marketweft-session-net-total-returns"
_SESSION_TOTAL_RETURN_COMPARISON_PROTOCOL = "marketweft-session-total-return-comparison"
_SESSION_NET_TOTAL_RETURN_COMPARISON_PROTOCOL = "marketweft-session-net-total-return-comparison"
_OBSERVED_SESSION_TOTAL_RETURN_PROTOCOL = "marketweft-observed-session-total-returns"
_OBSERVED_SESSION_NET_TOTAL_RETURN_PROTOCOL = "marketweft-observed-session-net-total-returns"
_TOTAL_RETURN_STATUSES = (
    "baseline", "complete", "missing-close", "missing-prior",
    "nonpositive-close", "nonpositive-prior", "currency-mismatch",
)
_SESSION_WEEKDAY_RETURNS_PROTOCOL = "marketweft-session-weekday-returns"
_MAX_WEEKDAY_SESSIONS = 10_000
_MAX_SESSION_CALENDAR_BYTES = 1024 * 1024
_DIVIDEND_EVENT_KINDS = ("report", "ex", "pay", "entitlement")
_MAX_DIVIDEND_CSV = 1024 * 1024
_MAX_DIVIDEND_SHARES = 1_000_000
_LISTING_DOWNSIDE_RISK_PROTOCOL = "marketweft-listing-downside-risk"
_ALLOCATION_PROTOCOL = "marketweft-portfolio-allocation"
_PORTFOLIO_PROTOCOL = "marketweft-portfolio-scenarios"
_FX_PROTOCOL = "marketweft-portfolio-fx"
_CONCENTRATION_PROTOCOL = "marketweft-equity-concentration"
_EQUITY_TARGET_PROTOCOL = "marketweft-equity-target-drift"
_MAX_CONCENTRATION_POSITIONS = 1_000
_MAX_EQUITY_TARGET_ROWS = 10_000 + _MAX_CONCENTRATION_POSITIONS
_FULL_WEIGHT_MICROS = 100_000_000
_I128_LIMIT = 1 << 127
_MAX_FX_CURRENCIES = 26 ** 3
_PORTFOLIO_START = r"[0-9]{1,20}(?:\.[0-9]{1,6})?"
_MAX_MACRO_CSV = 1024 * 1024
_MAX_MACRO_REPORTS = 10_000
_MAX_MACRO_TICKS = 10 ** 27
_MAX_MONTHLY_YEARS = 30
_MAX_PRICE_TICKS = 2_000_000_000_000_000
_EPOCH_ORDINAL = date(1970, 1, 1).toordinal()
_MIN_UTC_SECOND = (date.min.toordinal() - _EPOCH_ORDINAL) * 86400
_MAX_UTC_SECOND = (date.max.toordinal() - _EPOCH_ORDINAL + 1) * 86400 - 1
_MAX_FINANCIAL_CSV = 1024 * 1024
_MAX_OPTION_CSV = 2 * 1024 * 1024
_MAX_OPTION_ROWS = 20_000
_MAX_OPTION_DIVIDEND_CSV = 1024 * 1024
_OPTION_STATUSES = {
    "expired", "stale-option", "missing-bid-ask", "crossed", "missing-underlying",
    "stale-underlying", "american-volatility-required", "model-range", "price-bounds",
    "unresolved-vol",
}
_CAPITALIZATION_HEADER = "issuer_id,source_id,valuation_at,observed_at,currency,market_cap"


class ResearchError(Exception):
    """The native engine rejected the request or could not return a valid result."""


@dataclass(frozen=True)
class FormulaFunction:
    name: str
    parameters: tuple[str, ...]
    body: str


@dataclass(frozen=True)
class FormulaRow:
    observed_at: int
    value: int | None


@dataclass(frozen=True)
class FormulaResult:
    version: int
    rows: tuple[FormulaRow, ...]


@dataclass(frozen=True)
class ScalarPluginPoint:
    time: int
    close: int
    value: int


@dataclass(frozen=True)
class CandlePatternHit:
    kind: str
    bar_index: int
    context_start_index: int
    opened_at: int
    context_start_at: int
    observed_at: int


@dataclass(frozen=True)
class CandlePatternScan:
    selection: str
    interval_seconds: int
    known_at: int
    hits: tuple[CandlePatternHit, ...]


@dataclass(frozen=True)
class NormalQqPoint:
    quantile: int
    percent: int
    prior_at: int
    prior_close: int
    at: int
    close: int


@dataclass(frozen=True)
class NormalQq:
    known_through: int
    unavailable: int
    unchanged: int
    points: tuple[NormalQqPoint, ...]


@dataclass(frozen=True)
class ReturnDistributionBin:
    lower: int
    upper: int
    count: int
    first_at: int
    last_at: int


@dataclass(frozen=True)
class ReturnDistribution:
    known_through: int
    width_basis_points: int
    pairs: int
    unavailable: int
    unchanged: int
    bins: tuple[ReturnDistributionBin, ...]


@dataclass(frozen=True)
class MonthlyClose:
    at: int
    ticks: int


@dataclass(frozen=True)
class MonthlyReturn:
    year: int
    month: int
    window: str
    prior: MonthlyClose | None
    current: MonthlyClose | None
    percent_micros: int | None


@dataclass(frozen=True)
class MacroRecord:
    record_id: str
    published_at: int
    observed_at: int
    scheduled_at: int | None
    value: int | None
    supersedes: str | None


@dataclass(frozen=True)
class MacroRelease:
    release_id: str
    series_id: str
    reference_date: int
    unit: str
    schedule: MacroRecord | None
    forecast: MacroRecord | None
    actual_history: tuple[MacroRecord, ...]


@dataclass(frozen=True)
class ScreenPrice:
    ticks: int
    observed_at: int


@dataclass(frozen=True)
class ScreenRow:
    listing_id: str
    instrument: str
    membership_change_id: str
    membership_effective_at: int
    membership_observed_at: int
    rank: int | None
    return_units: int | None
    baseline: ScreenPrice | None
    current: ScreenPrice | None
    baseline_withdrawn_at: int | None = None
    current_withdrawn_at: int | None = None


@dataclass(frozen=True)
class ScreenResult:
    universe: str
    rows: tuple[ScreenRow, ...]


@dataclass(frozen=True)
class UniverseTotalReturnWindow:
    index_ticks: int
    percent_ticks: int
    split_count: int
    dividend_count: int
    split_report_at: int | None
    dividend_report_at: int | None


@dataclass(frozen=True)
class UniverseTotalReturnRow:
    listing_id: str
    instrument: str
    membership_change_id: str
    membership_effective_at: int
    membership_observed_at: int
    rank: int | None
    status: str
    missing_close_at: int | None
    baseline: ScreenPrice | None
    current: ScreenPrice | None
    window: UniverseTotalReturnWindow | None
    missing_close_withdrawn_at: int | None = field(default=None, kw_only=True)


@dataclass(frozen=True)
class UniverseTotalReturnScreen:
    universe: str
    baseline_at: int
    effective_at: int
    known_at: int
    currency: str
    rows: tuple[UniverseTotalReturnRow, ...]


@dataclass(frozen=True)
class UniverseNetTotalReturnRow(UniverseTotalReturnRow):
    missing_withholding_at: int | None


@dataclass(frozen=True)
class UniverseNetTotalReturnScreen(UniverseTotalReturnScreen):
    rows: tuple[UniverseNetTotalReturnRow, ...]


@dataclass(frozen=True)
class MarketBreadth:
    advancing: int
    declining: int
    unchanged: int
    missing: int
    net_advances: int | None


@dataclass(frozen=True)
class ScreenReport(ScreenResult):
    breadth: MarketBreadth


@dataclass(frozen=True)
class GrossHeatmapListing:
    ranking: UniverseTotalReturnRow
    weight: int | None
    classification_effective_at: int | None
    classification_observed_at: int | None
    contribution: int | None


@dataclass(frozen=True)
class GrossSectorGroup:
    sector: str | None
    known_weight: int
    covered_weight: int
    weighted_return: int | None
    contribution: int | None
    breadth: MarketBreadth
    listings: tuple[GrossHeatmapListing, ...]


@dataclass(frozen=True)
class GrossSectorHeatmap:
    universe: str
    baseline_at: int
    effective_at: int
    known_at: int
    currency: str
    known_weight: int
    covered_weight: int
    contribution: int | None
    breadth: MarketBreadth
    groups: tuple[GrossSectorGroup, ...]


@dataclass(frozen=True)
class NetHeatmapListing(GrossHeatmapListing):
    ranking: UniverseNetTotalReturnRow


@dataclass(frozen=True)
class NetSectorGroup(GrossSectorGroup):
    listings: tuple[NetHeatmapListing, ...]


@dataclass(frozen=True)
class NetSectorHeatmap(GrossSectorHeatmap):
    groups: tuple[NetSectorGroup, ...]


@dataclass(frozen=True)
class GrossSectorHeatmapComparison:
    before: GrossSectorHeatmap
    after: GrossSectorHeatmap


@dataclass(frozen=True)
class NetSectorHeatmapComparison(GrossSectorHeatmapComparison):
    before: NetSectorHeatmap
    after: NetSectorHeatmap


@dataclass(frozen=True)
class SectorHeatmapListing:
    listing_id: str
    instrument: str
    rank: int | None
    return_units: int | None
    weight: int | None
    classification_effective_at: int | None
    classification_observed_at: int | None
    contribution: int | None


@dataclass(frozen=True)
class SectorHeatmapGroup:
    sector: str | None
    known_weight: int
    covered_weight: int
    weighted_return: int | None
    contribution: int | None
    breadth: MarketBreadth
    listings: tuple[SectorHeatmapListing, ...]


@dataclass(frozen=True)
class SectorHeatmap:
    universe: str
    known_weight: int
    covered_weight: int
    contribution: int | None
    breadth: MarketBreadth
    groups: tuple[SectorHeatmapGroup, ...]


@dataclass(frozen=True)
class SectorHeatmapComparison:
    before: SectorHeatmap
    after: SectorHeatmap


@dataclass(frozen=True)
class MarketBreadthPoint:
    baseline_at: int
    effective_at: int
    breadth: MarketBreadth
    cumulative_net_advances: int | None


@dataclass(frozen=True)
class MarketBreadthSeries:
    universe: str
    points: tuple[MarketBreadthPoint, ...]


@dataclass(frozen=True)
class ScenarioAllocation:
    listing_id: str
    weight_basis_points: int


@dataclass(frozen=True)
class PortfolioAllocationListing:
    listing_id: str
    known_returns: int
    equal_basis_points: int | None
    optimized_basis_points: int | None


@dataclass(frozen=True)
class PortfolioAllocationSample:
    equal_mean: float
    equal_volatility: float
    optimized_mean: float
    optimized_volatility: float
    variance_gap: float
    iterations: int


@dataclass(frozen=True)
class PortfolioAllocationSnapshot:
    from_at: int
    through_at: int
    known_at: int
    interval_seconds: int
    expected_returns: int
    common_returns: int
    listings: tuple[PortfolioAllocationListing, ...]
    sample: PortfolioAllocationSample | None
    maximum_weight_basis_points: int | None = None


@dataclass(frozen=True)
class NotionalBar:
    first_observed_at: int
    available_at: int
    first_sequence: int
    last_sequence: int
    observed_trades: int
    complete: bool
    gross_notional_trillionths: int
    open_ticks: int
    high_ticks: int
    low_ticks: int
    close_ticks: int
    volume_ticks: int


@dataclass(frozen=True)
class NotionalBarsSnapshot:
    instrument: str
    target_notional_ticks: int
    known_at: int | None
    bars: tuple[NotionalBar, ...]


@dataclass(frozen=True)
class RecordedProfileLevel:
    price_from: int
    price_to: int
    buy: int
    sell: int
    unknown: int
    trades: int
    opportunities: int


@dataclass(frozen=True)
class RecordedProfileArea:
    point_of_control_from: int
    point_of_control_to: int
    value_from: int
    value_to: int
    covered: int
    total: int


@dataclass(frozen=True)
class RecordedPriceProfile:
    instrument: str
    from_at: int
    through_at: int
    known_at: int
    bracket_seconds: int
    price_width_ticks: int
    value_area_basis_points: int
    observed_brackets: int
    volume: RecordedProfileArea | None
    time_opportunities: RecordedProfileArea | None
    levels: tuple[RecordedProfileLevel, ...]


@dataclass(frozen=True)
class RecordedTradePrint:
    executed_at: int
    observed_at: int
    sequence: int
    price_ticks: int
    size_ticks: int
    reported_side: str


@dataclass(frozen=True)
class RecordedTradePrintsSnapshot:
    instrument: str
    known_at: int | None
    prints: tuple[RecordedTradePrint, ...]


@dataclass(frozen=True)
class RecordedMarkoutLevel:
    sequence: int
    event_at: int
    observed_at: int
    price_ticks: int


@dataclass(frozen=True)
class RecordedMarkoutQuote:
    sequence: int
    event_at: int
    observed_at: int
    status: str
    expected_sequence: int | None
    failed_sequence: int | None
    bid: RecordedMarkoutLevel | None
    ask: RecordedMarkoutLevel | None


@dataclass(frozen=True)
class RecordedTradeMarkout:
    executed_at: int
    observed_at: int
    sequence: int
    price_ticks: int
    size_ticks: int
    side: str
    side_basis: str
    classification_quote: RecordedMarkoutQuote | None
    horizon_at: int
    status: str
    markout_half_ticks: int | None
    horizon_quote: RecordedMarkoutQuote | None


@dataclass(frozen=True)
class RecordedTradeMarkoutsSnapshot:
    instrument: str
    from_at: int
    through_at: int
    known_at: int
    horizon_seconds: int
    max_quote_age_seconds: int
    rows: tuple[RecordedTradeMarkout, ...]


@dataclass(frozen=True)
class DividendLedgerMovement:
    currency: str
    receivable_delta: int
    cash_delta: int
    receivable: int
    cash: int
    withholding_delta: int | None
    withholding: int | None


@dataclass(frozen=True)
class DividendLedgerEvent:
    at: int
    kind: str
    dividend_id: str
    announced_at: int
    ex_at: int
    pay_at: int
    observed_at: int
    currency: str
    amount_per_share: int
    entitled_shares: int | None
    withholding_per_share: int | None
    movements: tuple[DividendLedgerMovement, ...]


@dataclass(frozen=True)
class DividendLedgerSnapshot:
    instrument: str
    known_at: int | None
    fixed_shares: int | None
    events: tuple[DividendLedgerEvent, ...]


@dataclass(frozen=True)
class SessionRelativeVolumePoint:
    bar_index: int
    observed_at: int
    offset_seconds: int
    duration_seconds: int
    previous_sessions: int
    contributing_sessions: int
    volume_ticks: int
    baseline_sum_ticks: int
    average_ticks: int | None
    relative_ticks: int | None


@dataclass(frozen=True)
class SessionRelativeVolumeSnapshot:
    known_at: int
    interval_seconds: int
    lookback_sessions: int
    rows: tuple[SessionRelativeVolumePoint, ...]


@dataclass(frozen=True)
class SessionReturnClose:
    at: int
    ticks: int


@dataclass(frozen=True)
class SessionTotalReturnPoint:
    trading_date: date
    closed_at: int
    prior: SessionReturnClose | None
    current: SessionReturnClose | None
    split_numerator: int
    split_denominator: int
    split_count: int
    dividend_count: int
    split_report_at: int | None
    dividend_report_at: int | None
    cash_ticks: int | None
    percent: int | None
    index_ticks: int | None
    status: str


@dataclass(frozen=True)
class SessionTotalReturnSnapshot:
    instrument: str
    currency: str
    interval_seconds: int
    known_at: int
    sessions: tuple[SessionTotalReturnPoint, ...]


@dataclass(frozen=True)
class SessionTotalReturnLeg:
    instrument: str
    bars_csv: str
    splits_csv: str | None = None
    dividends_csv: str | None = None


@dataclass(frozen=True)
class SessionTotalReturnComparisonPoint:
    series: SessionTotalReturnPoint
    benchmark: SessionTotalReturnPoint
    active_percent: int | None


@dataclass(frozen=True)
class SessionTotalReturnComparisonSnapshot:
    instrument: str
    benchmark: str
    currency: str
    interval_seconds: int
    known_at: int
    sessions: tuple[SessionTotalReturnComparisonPoint, ...]

@dataclass(frozen=True)
class ObservedSessionTotalReturnLeg:
    instrument: str
    price_kind: Literal["raw", "provider"]
    prices_csv: str
    splits_csv: str | None = None
    dividends_csv: str | None = None


@dataclass(frozen=True)
class SessionCloseObservation:
    bar_at: int
    observed_at: int
    action: Literal["upsert", "withdraw"]


@dataclass(frozen=True)
class ObservedSessionTotalReturnPoint(SessionTotalReturnPoint):
    prior_price_observation: SessionCloseObservation | None
    current_price_observation: SessionCloseObservation | None


@dataclass(frozen=True)
class ObservedSessionTotalReturnSnapshot:
    instrument: str
    currency: str
    interval_seconds: int
    known_at: int
    sessions: tuple[ObservedSessionTotalReturnPoint, ...]


@dataclass(frozen=True)
class ObservedSessionTotalReturnComparisonPoint:
    series: ObservedSessionTotalReturnPoint
    benchmark: ObservedSessionTotalReturnPoint
    active_percent: int | None


@dataclass(frozen=True)
class ObservedSessionTotalReturnComparisonSnapshot:
    instrument: str
    benchmark: str
    currency: str
    interval_seconds: int
    known_at: int
    sessions: tuple[ObservedSessionTotalReturnComparisonPoint, ...]


@dataclass(frozen=True)
class SessionReturnPoint:
    trading_date: date
    weekday: int
    closed_at: int
    early_close: bool
    prior: SessionReturnClose | None
    current: SessionReturnClose | None
    percent: int | None


@dataclass(frozen=True)
class SessionWeekdayDistribution:
    minimum: int
    lower_quartile: int
    median: int
    upper_quartile: int
    maximum: int


@dataclass(frozen=True)
class SessionWeekday:
    weekday: int
    observed: int
    unavailable: int
    pending: int
    positive: int
    negative: int
    unchanged: int
    distribution: SessionWeekdayDistribution | None


@dataclass(frozen=True)
class SessionWeekdayReturns:
    known_at: int
    interval_seconds: int
    weekdays: tuple[SessionWeekday, ...]
    sessions: tuple[SessionReturnPoint, ...]


@dataclass(frozen=True)
class ListingDownsideRiskPoint:
    from_at: int
    through_at: int
    expected_returns: int
    left_returns: int
    right_returns: int
    paired_returns: int
    left_loss_returns: int
    right_loss_returns: int
    left_volatility: float | None
    right_volatility: float | None
    correlation: float | None
    left_downside: float | None
    right_downside: float | None


@dataclass(frozen=True)
class ListingDownsideRiskSnapshot:
    left_listing_id: str
    right_listing_id: str
    from_at: int
    through_at: int
    known_at: int
    interval_seconds: int
    window_periods: int
    volatility_periods: int
    rows: tuple[ListingDownsideRiskPoint, ...]


@dataclass(frozen=True)
class PortfolioScenarioCoverage:
    listing_id: str
    weight_basis_points: int
    known_returns: int


@dataclass(frozen=True)
class PortfolioScenarioPath:
    ending_value: int
    drawdown_millionths: int
    fees: int


@dataclass(frozen=True)
class PortfolioScenarioResult:
    expected_vectors: int
    eligible_vectors: int
    block_size: int
    eligible_blocks: int
    loss_paths: int
    coverage: tuple[PortfolioScenarioCoverage, ...]
    ending_value: tuple[int, int, int]
    drawdown_millionths: tuple[int, int, int]
    fees: tuple[int, int, int]
    paths: tuple[PortfolioScenarioPath, ...]


@dataclass(frozen=True)
class FxAmount:
    currency: str
    subtotal: int


@dataclass(frozen=True)
class FxRateEvidence:
    base_currency: str
    quote_currency: str
    rate_at: int
    observed_at: int
    rate_ticks: int
    inverted: bool


@dataclass(frozen=True)
class FxCurrencyValue:
    currency: str
    subtotal: int
    converted: int | None
    rate: FxRateEvidence | None


@dataclass(frozen=True)
class FxTranslation:
    reporting_currency: str
    known_subtotal: int | None
    rows: tuple[FxCurrencyValue, ...]


@dataclass(frozen=True)
class EquityConcentrationPosition:
    listing_id: str
    mark: int | None
    rank: int | None
    weight_micros: int | None


@dataclass(frozen=True)
class EquityConcentration:
    currency: str | None
    gross_mark: int | None
    positions: tuple[EquityConcentrationPosition, ...]


@dataclass(frozen=True)
class EquityConcentrationSnapshot:
    effective_at: int
    known_at: int
    groups: tuple[EquityConcentration, ...]


@dataclass(frozen=True)
class EquityTargetReport:
    effective_at: int
    observed_at: int
    weight_micros: int | None


@dataclass(frozen=True)
class EquityTargetDrift:
    currency: str | None
    listing_id: str
    in_equity: bool
    actual_weight_micros: int | None
    target: EquityTargetReport | None
    drift_micros: int | None


@dataclass(frozen=True)
class EquityTargetSnapshot:
    effective_at: int
    known_at: int
    rows: tuple[EquityTargetDrift, ...]


@dataclass(frozen=True)
class FinancialFiling:
    source_id: str
    fiscal_start: int
    fiscal_end: int
    published_at: int
    observed_at: int
    currency: str
    revenue: int | None
    common_net_income: int | None
    common_equity: int | None
    operating_cash_flow: int | None


@dataclass(frozen=True)
class FinancialMarketCap:
    source_id: str
    at: int
    observed_at: int
    currency: str
    ticks: int


@dataclass(frozen=True)
class ValuationIssuerLink:
    issuer_id: str | None
    effective_at: int
    observed_at: int


@dataclass(frozen=True)
class UniverseValuationRow:
    listing_id: str
    instrument: str
    membership_change_id: str
    membership_effective_at: int
    membership_observed_at: int
    issuer_link: ValuationIssuerLink | None
    rank: int | None
    status: str
    multiple_ticks: int | None
    denominator_ticks: int | None
    market_cap: FinancialMarketCap | None
    filings: tuple[FinancialFiling, ...]


@dataclass(frozen=True)
class UniverseValuationReport:
    universe: str
    effective_at: int
    known_at: int
    metric: str
    basis: str
    rows: tuple[UniverseValuationRow, ...]


@dataclass(frozen=True)
class SectorValuationListing:
    ranking: UniverseValuationRow
    sector_rank: int | None
    classification_effective_at: int | None
    classification_observed_at: int | None


@dataclass(frozen=True)
class SectorValuationGroup:
    sector: str | None
    member_count: int
    covered_count: int
    median_ticks: int | None
    listings: tuple[SectorValuationListing, ...]


@dataclass(frozen=True)
class SectorValuationReport:
    universe: str
    effective_at: int
    known_at: int
    metric: str
    basis: str
    member_count: int
    covered_count: int
    groups: tuple[SectorValuationGroup, ...]


@dataclass(frozen=True)
class FinancialMultiple:
    kind: str
    units: int | None = None


@dataclass(frozen=True)
class FinancialMultiples:
    price_earnings: FinancialMultiple | None
    price_sales: FinancialMultiple | None
    price_book: FinancialMultiple


@dataclass(frozen=True)
class FinancialTrailing:
    kind: str
    currency: str | None = None
    revenue: int | None = None
    common_net_income: int | None = None
    operating_cash_flow: int | None = None


@dataclass(frozen=True)
class FinancialSnapshot:
    issuer: str
    filing: FinancialFiling | None
    market_cap: FinancialMarketCap | None
    annual_valuation: FinancialMultiples
    quarters: tuple[FinancialFiling, ...]
    trailing: FinancialTrailing
    quarterly_valuation: FinancialMultiples


@dataclass(frozen=True)
class OptionChainAnalytics:
    volatility: float
    price: float
    delta: float
    gamma: float
    vega: float
    theta: float
    rho: float


@dataclass(frozen=True)
class OptionUnderlyingQuote:
    quote_at: int
    observed_at: int
    spot_ticks: int
    rate_units: int
    dividend_yield_units: int


@dataclass(frozen=True)
class OptionChainQuote:
    contract_id: str
    expiration: int
    strike_ticks: int
    side: str
    exercise_style: str
    quote_at: int
    observed_at: int
    bid_ticks: int | None
    ask_ticks: int | None
    status: str
    analytics: OptionChainAnalytics | None


@dataclass(frozen=True)
class OptionChainSnapshot:
    instrument: str
    currency: str
    underlying: OptionUnderlyingQuote | None
    options: tuple[OptionChainQuote, ...]


@dataclass(frozen=True)
class OptionCashDividend:
    id: str
    announced_at: int
    ex_at: int
    pay_at: int
    observed_at: int
    currency: str
    amount_per_share_ticks: int


@dataclass(frozen=True)
class AmericanOptionValuation:
    contract_id: str
    currency: str
    status: str
    price: float | None
    volatility: float | None
    dividends: tuple[OptionCashDividend, ...]


def _definitions(functions: Sequence[FormulaFunction]) -> bytes:
    if len(functions) > 16:
        raise ValueError("Supply at most 16 custom formula functions.")
    chunks = []
    for function in functions:
        if not _NAME.fullmatch(function.name) or not 1 <= len(function.parameters) <= 4 or any(
            not _NAME.fullmatch(parameter) for parameter in function.parameters
        ):
            raise ValueError("Use a function name and one to four ASCII parameter names.")
        body = function.body.encode("utf-8")
        if len(body) > _MAX_SOURCE:
            raise ValueError("Formula function body exceeds 2,048 source bytes.")
        chunks.append(f"{function.name}\t{','.join(function.parameters)}\t{len(body)}\n".encode("ascii"))
        chunks.append(body)
    return b"".join(chunks)


def _whole(text: str) -> int:
    if not _WHOLE.fullmatch(text):
        raise ResearchError("Invalid integer in research response.")
    value = int(text)
    if not _MIN_I64 <= value <= _MAX_I64:
        raise ResearchError("Research response integer exceeds the signed 64-bit range.")
    return value


def _validate_scalar_module(module: bytes) -> None:
    if not isinstance(module, bytes):
        raise TypeError("Provide the scalar plugin as bytes.")
    if len(module) > _MAX_SCALAR_PLUGIN:
        raise ValueError("Scalar plugin exceeds 64 KiB.")


def _response(output: bytes, protocol: str, version: str = "1") -> tuple[str, list[str]]:
    try:
        response = output.decode("ascii")
    except UnicodeDecodeError as exc:
        raise ResearchError("Research response is not ASCII.") from exc
    header, newline, body = response.partition("\n")
    fields = header.split("\t")
    if not newline or len(fields) != 3 or fields[:2] != [protocol, version]:
        raise ResearchError("Invalid research response or protocol version.")
    if body and not body.endswith("\n"):
        raise ResearchError("Incomplete research result.")
    return fields[2], body[:-1].split("\n") if body else []


def _scenario_values(row: str, tag: str) -> tuple[int, int, int]:
    fields = row.split("\t")
    if len(fields) != 4 or fields[0] != tag:
        raise ResearchError("Invalid portfolio scenario result row.")
    values = (_whole(fields[1]), _whole(fields[2]), _whole(fields[3]))
    if any(value < 0 for value in values):
        raise ResearchError("Portfolio scenario values must be nonnegative.")
    return values


def _i128(text: str) -> int:
    if not _WIDE.fullmatch(text):
        raise ResearchError("Invalid fixed-point value in research response.")
    value = int(text)
    if not -_I128_LIMIT <= value < _I128_LIMIT:
        raise ResearchError("Research value exceeds the signed 128-bit range.")
    return value


def _concentration_group(currency: str, gross: str, rows: list[EquityConcentrationPosition]) -> EquityConcentration:
    ordered = sorted(rows, key=lambda row: (row.mark is None, -abs(row.mark or 0), row.listing_id))
    marks = [abs(row.mark) for row in rows if row.mark is not None]
    total = _i128(gross) if gross else None
    if not rows or ordered != rows or total != (sum(marks) if marks else None) or (not currency and marks):
        raise ResearchError("Invalid or inconsistent equity concentration group.")
    for index, row in enumerate(rows, 1):
        rank = weight = None
        if total and row.mark is not None:
            rank = index
            weight = (abs(row.mark) * 100_000_000 + total // 2) // total
        if (row.rank, row.weight_micros) != (rank, weight):
            raise ResearchError("Equity concentration weights do not match the known gross mark.")
    return EquityConcentration(currency or None, total, tuple(rows))


def _equity_concentration(output: bytes, effective: int, known: int) -> EquityConcentrationSnapshot:
    count, lines = _response(output, _CONCENTRATION_PROTOCOL)
    if not lines or len(lines) > 1 + 2 * _MAX_CONCENTRATION_POSITIONS:
        raise ResearchError("Invalid equity concentration row count.")
    header = lines[0].split("\t")
    if len(header) != 3 or header[0] != "H" or tuple(map(_whole, header[1:])) != (effective, known):
        raise ResearchError("Equity concentration cutoffs do not match the request.")
    blocks: list[tuple[str, str, list[EquityConcentrationPosition]]] = []
    listings: set[str] = set()
    for line in lines[1:]:
        fields = line.split("\t")
        if fields[0] == "G" and len(fields) == 3:
            _, currency, gross = fields
            if (currency and not _CURRENCY.fullmatch(currency)) or (blocks and currency <= blocks[-1][0]):
                raise ResearchError("Invalid equity concentration currencies.")
            blocks.append((currency, gross, []))
        elif fields[0] == "E" and len(fields) == 5 and blocks:
            _, listing, mark, rank, weight = fields
            if not _IDENTITY.fullmatch(listing) or listing in listings:
                raise ResearchError("Invalid or repeated holding in equity concentration response.")
            listings.add(listing)
            blocks[-1][2].append(EquityConcentrationPosition(
                listing, _i128(mark) if mark else None, _whole(rank) if rank else None,
                _whole(weight) if weight else None,
            ))
        else:
            raise ResearchError("Invalid equity concentration response row.")
    if len(blocks) != _whole(count) or len(listings) > _MAX_CONCENTRATION_POSITIONS:
        raise ResearchError("Invalid equity concentration row count.")
    return EquityConcentrationSnapshot(effective, known, tuple(_concentration_group(*block) for block in blocks))


def _target_report(
    effective: str, observed: str, weight: str, cutoff: int, known: int,
) -> EquityTargetReport | None:
    if not effective and not observed and not weight:
        return None
    at, since = _whole(effective), _whole(observed)
    amount = _whole(weight) if weight else None
    if (not _MIN_UTC_SECOND <= at <= cutoff or not _MIN_UTC_SECOND <= since <= known
            or (amount is not None and not 0 <= amount <= _FULL_WEIGHT_MICROS)):
        raise ResearchError("Invalid equity target report evidence.")
    return EquityTargetReport(at, since, amount)


def _equity_target_snapshot(output: bytes, effective: int, known: int) -> EquityTargetSnapshot:
    count, lines = _response(output, _EQUITY_TARGET_PROTOCOL)
    if not lines or not 0 <= _whole(count) == len(lines) - 1 <= _MAX_EQUITY_TARGET_ROWS:
        raise ResearchError("Invalid equity target row count.")
    header = lines[0].split("\t")
    if len(header) != 3 or header[0] != "H" or tuple(map(_whole, header[1:])) != (effective, known):
        raise ResearchError("Equity target cutoffs do not match the request.")
    rows = []
    previous = None
    totals: dict[str, int] = {}
    for line in lines[1:]:
        fields = line.split("\t")
        if len(fields) != 8:
            raise ResearchError("Invalid equity target response row.")
        currency, listing, status, actual, at, since, weight, drift = fields
        key = (currency, listing)
        if ((currency and not _CURRENCY.fullmatch(currency)) or not _IDENTITY.fullmatch(listing)
                or status not in ("0", "1") or (previous is not None and key <= previous)):
            raise ResearchError("Invalid or unordered equity target response row.")
        previous = key
        target = _target_report(at, since, weight, effective, known)
        in_equity = status == "1"
        actual_weight = _whole(actual) if actual else None
        target_weight = target.weight_micros if target else None
        if ((not in_equity and target is None) or (target is not None and not currency)
                or (actual_weight is not None
                    and (not in_equity or not currency or not 0 <= actual_weight <= _FULL_WEIGHT_MICROS))):
            raise ResearchError("Invalid equity weight evidence.")
        difference = _whole(drift) if drift else None
        expected = actual_weight - target_weight if actual_weight is not None and target_weight is not None else None
        if difference != expected:
            raise ResearchError("Equity target drift does not match the reported weights.")
        if target_weight is not None:
            totals[currency] = totals.get(currency, 0) + target_weight
            if totals[currency] > _FULL_WEIGHT_MICROS:
                raise ResearchError("Equity target weights exceed 100% in the response.")
        rows.append(EquityTargetDrift(currency or None, listing, in_equity, actual_weight, target, difference))
    return EquityTargetSnapshot(effective, known, tuple(rows))


def _fx_translation(
    output: bytes, reporting: str, effective: int, known: int, amounts: dict[str, int],
) -> FxTranslation:
    count, rows = _response(output, _FX_PROTOCOL)
    if _whole(count) != len(amounts) or len(rows) != len(amounts) + 1:
        raise ResearchError("Invalid portfolio FX currency count.")
    header = rows[0].split("\t")
    if len(header) != 3 or header[:2] != ["H", reporting]:
        raise ResearchError("Invalid portfolio FX reporting currency.")
    subtotal = _i128(header[2]) if header[2] else None
    values = []
    converted_amounts = []
    for (currency, source), row in zip(sorted(amounts.items()), rows[1:]):
        fields = row.split("\t")
        if len(fields) not in (4, 10) or fields[:2] != ["R", currency] or _i128(fields[2]) != source:
            raise ResearchError("Portfolio FX source evidence does not match the request.")
        converted = _i128(fields[3]) if fields[3] else None
        rate = None
        if len(fields) == 10:
            base, quote, at, observed, ticks, orientation = fields[4:]
            invert = orientation == "1"
            if (orientation not in ("0", "1") or (base, quote) != ((reporting, currency) if invert else (currency, reporting))
                    or currency == reporting or converted is None):
                raise ResearchError("Invalid portfolio FX quote orientation.")
            rate_at, observed_at, rate_ticks = map(_whole, (at, observed, ticks))
            if (not _MIN_UTC_SECOND <= rate_at <= effective or not rate_at <= observed_at <= known
                    or not 1 <= rate_ticks <= _MAX_PRICE_TICKS):
                raise ResearchError("Portfolio FX rate evidence falls outside the applied cutoffs or price range.")
            rate = FxRateEvidence(base, quote, rate_at, observed_at, rate_ticks, invert)
        elif converted != (source if currency == reporting else None):
            raise ResearchError("Invalid identity or missing FX currency amount.")
        if converted is not None:
            converted_amounts.append(converted)
        values.append(FxCurrencyValue(currency, source, converted, rate))
    if subtotal != (sum(converted_amounts) if converted_amounts else None):
        raise ResearchError("Portfolio FX subtotal does not match the converted currency amounts.")
    return FxTranslation(reporting, subtotal, tuple(values))


def _notional_bars(output: bytes, instrument: str, target: int, cutoff: int | None) -> NotionalBarsSnapshot:
    count, rows = _response(output, _NOTIONAL_BARS_PROTOCOL)
    count = _whole(count)
    if not 0 <= count <= 100_000 or len(rows) != count + 1:
        raise ResearchError("Invalid notional bars row count.")
    if rows[0].split("\t") != ["T", instrument, str(target), "" if cutoff is None else str(cutoff)]:
        raise ResearchError("Notional bar settings differ from the request.")
    bars = []
    previous_time, previous_sequence, total_trades = _MIN_UTC_SECOND, 0, 0
    for index, row in enumerate(rows[1:]):
        fields = row.split("\t")
        if len(fields) != 12:
            raise ResearchError("Invalid notional bar row.")
        start, available = map(_whole, fields[:2])
        first, last = map(_i128, fields[2:4])
        trades, complete = map(_whole, fields[4:6])
        gross = _i128(fields[6])
        opened, high, low, closed, volume = map(_whole, fields[7:])
        total_trades += trades
        if (not previous_time <= start <= available <= (_MAX_UTC_SECOND if cutoff is None else cutoff)
                or not previous_sequence < first <= last < 1 << 64
                or not 1 <= trades <= last - first + 1 or total_trades > 100_000
                or not -_MAX_PRICE_TICKS <= low <= min(opened, closed)
                or not max(opened, closed) <= high <= _MAX_PRICE_TICKS
                or not 1 <= volume <= _MAX_PRICE_TICKS
                or not 0 <= gross <= max(abs(low), abs(high)) * volume
                or complete != int(gross >= target * 1_000_000)
                or not complete and index < count - 1):
            raise ResearchError("Invalid or inconsistent notional bar evidence.")
        bars.append(NotionalBar(start, available, first, last, trades, bool(complete), gross,
                                opened, high, low, closed, volume))
        previous_time, previous_sequence = available, last
    return NotionalBarsSnapshot(instrument, target, cutoff, tuple(bars))


def _recorded_trade_prints(output: bytes, instrument: str, cutoff: int | None) -> RecordedTradePrintsSnapshot:
    count, rows = _response(output, _TRADE_PRINTS_PROTOCOL)
    total = _whole(count)
    if not 0 <= total <= 100_000 or len(rows) != total + 1:
        raise ResearchError("Invalid trade print count.")
    if rows[0].split("\t") != ["T", instrument, "" if cutoff is None else str(cutoff)]:
        raise ResearchError("Trade print settings differ from the request.")
    last_observed, last_sequence = _MIN_UTC_SECOND, 0
    latest = _MAX_UTC_SECOND if cutoff is None else cutoff
    prints = []
    for row in rows[1:]:
        fields = row.split("\t")
        if len(fields) != 6:
            raise ResearchError("Invalid trade print row.")
        executed, observed = map(_whole, fields[:2])
        sequence = _i128(fields[2])
        price, size = map(_whole, fields[3:5])
        side = fields[5]
        if (not _MIN_UTC_SECOND <= executed <= observed <= latest or observed < last_observed
                or not last_sequence < sequence < 1 << 64
                or not -_MAX_PRICE_TICKS <= price <= _MAX_PRICE_TICKS or not 1 <= size <= _MAX_PRICE_TICKS
                or side not in ("buy", "sell", "unknown")):
            raise ResearchError("Trade print evidence is inconsistent with the capture or cutoff.")
        prints.append(RecordedTradePrint(executed, observed, sequence, price, size, side))
        last_observed, last_sequence = observed, sequence
    return RecordedTradePrintsSnapshot(instrument, cutoff, tuple(prints))


def _markout_quote(
    group: dict[str, list[str]], tags: str, cutoff: int,
) -> RecordedMarkoutQuote | None:
    header_tag, bid_tag, ask_tag = tags
    header = group.get(header_tag)
    if header is None:
        if bid_tag in group or ask_tag in group:
            raise ResearchError("Trade markout levels lack a parent quote.")
        return None
    if len(header) < 4:
        raise ResearchError("Invalid trade markout quote.")

    sequence, event, observed = _i128(header[0]), _whole(header[1]), _whole(header[2])
    if not (0 < sequence < 1 << 64 and _MIN_UTC_SECOND <= event <= observed <= cutoff):
        raise ResearchError("Trade markout quote is outside its observation cutoff.")
    status, details = header[3], header[4:]
    expected, failed = None, None
    if status == "sequence-gap" and len(details) == 2:
        expected, failed = map(_i128, details)
        if not 0 < expected < 1 << 64:
            raise ResearchError("Invalid expected trade markout quote sequence.")
    elif status == "crossed" and len(details) == 1:
        failed = _i128(details[0])
    elif status not in ("no-observation", "awaiting-snapshot", "synchronized") or details:
        raise ResearchError("Invalid trade markout quote status.")
    if failed is not None and not 0 < failed <= sequence:
        raise ResearchError("Invalid failed trade markout quote sequence.")

    def level(tag: str) -> RecordedMarkoutLevel | None:
        row = group.get(tag)
        if row is None:
            return None
        if len(row) != 4:
            raise ResearchError("Invalid trade markout quote level.")
        level_sequence = _i128(row[0])
        level_event, level_observed, price = map(_whole, row[1:])
        if (not 0 < level_sequence <= sequence or not _MIN_UTC_SECOND <= level_event <= level_observed <= observed
                or abs(price) > _MAX_PRICE_TICKS):
            raise ResearchError("Trade markout quote level conflicts with the reported book.")
        return RecordedMarkoutLevel(level_sequence, level_event, level_observed, price)

    bid, ask = level(bid_tag), level(ask_tag)
    if status == "synchronized" and bid is not None and ask is not None and bid.price_ticks > ask.price_ticks:
        raise ResearchError("Synchronized trade markout quotes are crossed.")
    return RecordedMarkoutQuote(sequence, event, observed, status, expected, failed, bid, ask)


def _markout_midpoint(
    quote: RecordedMarkoutQuote | None, at: int, max_age: int,
) -> tuple[str, int | None]:
    if quote is None:
        return "no-depth", None
    if quote.status != "synchronized":
        return "unsynchronized-depth", None
    if quote.bid is None or quote.ask is None:
        return "incomplete-quote", None
    if at - min(quote.bid.event_at, quote.ask.event_at) > max_age:
        return "stale-quote", None
    if quote.bid.price_ticks == quote.ask.price_ticks:
        return "locked-quote", None
    return "available", quote.bid.price_ticks + quote.ask.price_ticks


def _trade_markout_row(
    group: dict[str, list[str]], settings: tuple[int, int, int, int, int],
) -> RecordedTradeMarkout:
    start, end, known, horizon, max_age = settings
    trade, metric = group.get("T", []), group.get("M", [])
    if len(trade) != 7 or len(metric) != 3:
        raise ResearchError("Invalid trade markout row.")
    executed, observed = map(_whole, trade[:2])
    sequence = _i128(trade[2])
    price, size = map(_whole, trade[3:5])
    side, basis = trade[5:]
    due = _whole(metric[0])
    amount = _whole(metric[2]) if metric[2] else None
    if (not start <= executed <= end or not executed <= observed <= known
            or not 0 < sequence < 1 << 64 or abs(price) > _MAX_PRICE_TICKS
            or not 1 <= size <= _MAX_PRICE_TICKS or due != executed + horizon or due > _MAX_UTC_SECOND):
        raise ResearchError("Trade markout evidence conflicts with the execution or horizon cutoffs.")

    classified = _markout_quote(group, "QBA", executed - 1)
    if basis == "reported":
        if classified is not None or side not in ("buy", "sell"):
            raise ResearchError("Invalid reported trade side evidence.")
    else:
        expected_basis, midpoint = _markout_midpoint(classified, executed, max_age)
        expected_side = "unknown"
        if midpoint is not None:
            difference = 2 * price - midpoint
            expected_side = "buy" if difference > 0 else "sell" if difference < 0 else "unknown"
            expected_basis = "quote-midpoint" if difference else "at-midpoint"
        if (side, basis) != (expected_side, expected_basis):
            raise ResearchError("Trade classification does not reconcile with its quote.")

    quoted = _markout_quote(group, "HIJ", min(due, known))
    expected_amount = None
    if due > known:
        if quoted is not None:
            raise ResearchError("A pending trade markout supplies a future quote.")
        expected_status = "pending"
    else:
        expected_status, midpoint = _markout_midpoint(quoted, due, max_age)
        if midpoint is not None:
            if side == "unknown":
                expected_status = "unknown-side"
            else:
                expected_amount = (midpoint - 2 * price) * (1 if side == "buy" else -1)
    if (metric[1], amount) != (expected_status, expected_amount):
        raise ResearchError("Trade markout does not reconcile with its horizon quote.")
    return RecordedTradeMarkout(executed, observed, sequence, price, size, side, basis, classified,
                                due, metric[1], amount, quoted)


def _recorded_profile_area(row: str, tag: str, width: int, total: int) -> RecordedProfileArea:
    fields = row.split("\t")
    if len(fields) != 7 or fields[0] != tag:
        raise ResearchError("Invalid recorded price profile area.")
    poc_from, poc_to, value_from, value_to = map(_whole, fields[1:5])
    covered, reported_total = map(_i128, fields[5:])
    if (poc_to - poc_from != width or not value_from <= poc_from < poc_to <= value_to
            or value_from % width or value_to % width or poc_from % width
            or reported_total != total or not 0 < covered <= total):
        raise ResearchError("Recorded price profile area does not reconcile with its bins.")
    return RecordedProfileArea(poc_from, poc_to, value_from, value_to, covered, total)


def _recorded_price_profile(
    output: bytes, instrument: str, settings: tuple[int, int, int, int, int], target: int,
) -> RecordedPriceProfile:
    count, lines = _response(output, _PRICE_PROFILE_PROTOCOL)
    size = _whole(count)
    if not 0 <= size <= 100_000 or len(lines) != size + (4 if size else 2):
        raise ResearchError("Invalid recorded price profile bin count.")
    if lines[0].split("\t") != ["Q", instrument, *map(str, settings)]:
        raise ResearchError("Recorded price profile settings differ from the request.")
    summary = lines[1].split("\t")
    if len(summary) != 3 or summary[0] != "H" or _whole(summary[2]) != target:
        raise ResearchError("Invalid recorded price profile summary.")
    brackets = _whole(summary[1])
    if not (1 <= brackets <= 100_000 if size else brackets == 0):
        raise ResearchError("Invalid recorded price profile bracket count.")
    width = settings[-1]
    levels = []
    for row in lines[4:]:
        fields = row.split("\t")
        if len(fields) != 8 or fields[0] != "L":
            raise ResearchError("Invalid recorded price profile bin.")
        price_from, price_to = map(_whole, fields[1:3])
        buy, sell, unknown = map(_i128, fields[3:6])
        trades, opportunities = map(_whole, fields[6:])
        if (price_to - price_from != width or price_from % width
                or (levels and price_from < levels[-1].price_to)
                or min(buy, sell, unknown) < 0 or buy + sell + unknown <= 0
                or not 1 <= opportunities <= min(brackets, trades) or trades > 100_000):
            raise ResearchError("Invalid recorded price profile bin evidence.")
        levels.append(RecordedProfileLevel(price_from, price_to, buy, sell, unknown, trades, opportunities))
    volume = _recorded_profile_area(lines[2], "V", width, sum(
        level.buy + level.sell + level.unknown for level in levels)) if size else None
    time = _recorded_profile_area(lines[3], "T", width, sum(
        level.opportunities for level in levels)) if size else None
    return RecordedPriceProfile(instrument, *settings, target, brackets, volume, time, tuple(levels))


def _recorded_trade_markouts(
    output: bytes, instrument: str, settings: tuple[int, int, int, int, int],
) -> RecordedTradeMarkoutsSnapshot:
    count, lines = _response(output, _TRADE_MARKOUTS_PROTOCOL)
    total = _whole(count)
    if not 0 <= total <= 100_000 or not total + 1 <= len(lines) <= 8 * total + 1:
        raise ResearchError("Invalid recorded trade markout count.")
    if lines[0].split("\t") != ["C", instrument, *map(str, settings)]:
        raise ResearchError("Trade markout settings differ from the request.")
    rows = []
    group: dict[str, list[str]] = {}
    tag_order = "TQBAMHIJ"
    last_tag = -1
    for line in lines[1:]:
        tag, *fields = line.split("\t")
        if tag == "T":
            if group:
                rows.append(_trade_markout_row(group, settings))
            group = {}
            last_tag = -1
        index = tag_order.find(tag) if len(tag) == 1 else -1
        if index <= last_tag or (index != 0 and not group):
            raise ResearchError("Invalid trade markout row order.")
        group[tag] = fields
        last_tag = index
    if group:
        rows.append(_trade_markout_row(group, settings))
    if len(rows) != total or any(
        last.sequence >= row.sequence or last.observed_at > row.observed_at for last, row in zip(rows, rows[1:])
    ):
        raise ResearchError("Trade markout rows conflict with capture order or count.")
    return RecordedTradeMarkoutsSnapshot(instrument, *settings, tuple(rows))


def _dividend_ledger(output: bytes, instrument: str, cutoff: int | None, fixed: int | None) -> DividendLedgerSnapshot:
    count, rows = _response(output, _DIVIDEND_LEDGER_PROTOCOL)
    total = _whole(count)
    if not 0 <= total <= 50_000 or len(rows) != total + 1:
        raise ResearchError("Invalid dividend event count.")
    mode = "dated" if fixed is None else "fixed"
    fields = ["D", instrument, "" if cutoff is None else str(cutoff), mode, "" if fixed is None else str(fixed)]
    if rows[0].split("\t") != fields:
        raise ResearchError("Dividend ledger settings differ from the request.")

    latest = _MAX_UTC_SECOND if cutoff is None else cutoff
    prior = (_MIN_UTC_SECOND, "")
    reported = None
    balances: dict[str, tuple[int, int, int]] = {}
    events = []
    for row in rows[1:]:
        fields = row.split("\t")
        if len(fields) < 10:
            raise ResearchError("Invalid dividend event row.")
        at, kind_index = map(_whole, fields[:2])
        dividend_id, currency = fields[2], fields[7]
        announced, ex, pay, observed = map(_whole, fields[3:7])
        amount = _whole(fields[8])
        shares = _whole(fields[9]) if fields[9] else None
        if (not 0 <= kind_index < len(_DIVIDEND_EVENT_KINDS) or not _IDENTITY.fullmatch(dividend_id)
                or not _CURRENCY.fullmatch(currency) or not _MIN_UTC_SECOND <= announced <= observed <= at <= latest
                or not _MIN_UTC_SECOND <= ex <= pay <= _MAX_UTC_SECOND or not 0 <= amount <= _MAX_PRICE_TICKS
                or (at, dividend_id) < prior or shares is not None and not 0 <= shares <= _MAX_DIVIDEND_SHARES
                or fixed is not None and shares != fixed):
            raise ResearchError("Dividend evidence is inconsistent with the cutoff or requested entitlement.")
        kind = _DIVIDEND_EVENT_KINDS[kind_index]
        if (kind == "report" and at != observed or kind == "ex" and (at != ex or at <= observed or ex == pay)
                or kind == "pay" and (at != pay or at <= observed)
                or kind == "entitlement" and (at < ex or fixed is not None)):
            raise ResearchError("Dividend evidence has an invalid event time.")
        movements = fields[10:]
        withholding = _whole(movements.pop(0)[2:]) if movements and movements[0].startswith("W=") else None
        has_withholding = withholding is not None
        if (has_withholding and not 0 <= withholding <= amount
                or reported is not None and reported != has_withholding or len(movements) > 2):
            raise ResearchError("Invalid dividend withholding or currency movements.")
        reported = has_withholding
        changes = []
        seen = set()
        for movement in movements:
            components = movement.split(",")
            code = components[0]
            if len(components) != (7 if has_withholding else 5) or not _CURRENCY.fullmatch(code) or code in seen:
                raise ResearchError("Invalid dividend movement fields.")
            receivable_delta, cash_delta, receivable, cash, *withheld = map(_i128, components[1:])
            withholding_delta, withheld_balance = withheld if has_withholding else (None, None)
            old_receivable, old_cash, old_withheld = balances.get(code, (0, 0, 0))
            new_withheld = 0 if withheld_balance is None else withheld_balance
            if (min(receivable, cash, new_withheld) < 0 or receivable != old_receivable + receivable_delta
                    or cash != old_cash + cash_delta or new_withheld != old_withheld + (withholding_delta or 0)):
                raise ResearchError("Dividend movement does not reconcile with its prior balance.")
            seen.add(code)
            balances[code] = (receivable, cash, new_withheld)
            changes.append(DividendLedgerMovement(code, receivable_delta, cash_delta, receivable, cash,
                                                   withholding_delta, withheld_balance))
        events.append(DividendLedgerEvent(at, kind, dividend_id, announced, ex, pay, observed, currency,
                                          amount, shares, withholding, tuple(changes)))
        prior = (at, dividend_id)
    return DividendLedgerSnapshot(instrument, cutoff, fixed, tuple(events))


def _session_relative_volume(
    output: bytes, cutoff: int, interval: int, lookback: int,
) -> SessionRelativeVolumeSnapshot:
    count, rows = _response(output, _SESSION_RELATIVE_VOLUME_PROTOCOL)
    total = _whole(count)
    if not 0 <= total <= 100_000 or len(rows) != total + 1:
        raise ResearchError("Invalid session relative volume row count.")
    if rows[0].split("\t") != ["S", str(interval), str(lookback), str(cutoff)]:
        raise ResearchError("Session relative volume settings differ from the request.")

    previous_observed = _MIN_UTC_SECOND - 1
    previous_sessions = 0
    points = []
    for row in rows[1:]:
        fields = row.split("\t")
        if len(fields) != 10:
            raise ResearchError("Invalid session relative volume row.")
        index, observed, offset, duration, prior, contributors, volume = map(_whole, fields[:7])
        baseline = _i128(fields[7])
        average = _whole(fields[8]) if fields[8] else None
        relative = _i128(fields[9]) if fields[9] else None
        if (index != len(points) or not previous_observed < observed <= cutoff
                or not 0 <= offset < 86_400 or offset % interval
                or not 1 <= duration <= interval or offset + duration > 86_400
                or not previous_sessions <= prior <= lookback or not 0 <= contributors <= prior
                or not 0 <= volume <= _MAX_PRICE_TICKS or not 0 <= baseline <= contributors * _MAX_PRICE_TICKS):
            raise ResearchError("Session relative volume evidence is inconsistent with the request.")
        expected_average = (baseline + contributors // 2) // contributors if contributors else None
        expected_relative = (volume * contributors * 1_000_000 + baseline // 2) // baseline if baseline else None
        if average != expected_average or relative != expected_relative:
            raise ResearchError("Session relative volume evidence does not reconcile with its baseline.")
        points.append(SessionRelativeVolumePoint(index, observed, offset, duration, prior, contributors,
                                                 volume, baseline, average, relative))
        previous_observed, previous_sessions = observed, prior
    return SessionRelativeVolumeSnapshot(cutoff, interval, lookback, tuple(points))


def _session_return_close(at: str, ticks: str) -> SessionReturnClose | None:
    if not at and not ticks:
        return None
    observed, price = _whole(at), _whole(ticks)
    if not _MIN_UTC_SECOND <= observed <= _MAX_UTC_SECOND or abs(price) > _MAX_PRICE_TICKS:
        raise ResearchError("Session return close evidence exceeds its bounds.")
    return SessionReturnClose(observed, price)


def _positive_u128(text: str) -> int:
    if not _WIDE.fullmatch(text):
        raise ResearchError("Invalid split factor in research response.")
    value = int(text)
    if not 1 <= value < 1 << 128:
        raise ResearchError("Split factor exceeds the supported unsigned 128-bit range.")
    return value


def _session_total_returns(
    output: bytes, instrument: str, currency: str, cutoff: int, interval: int, *, reported_net: bool = False,
) -> SessionTotalReturnSnapshot:
    protocol = _SESSION_NET_TOTAL_RETURN_PROTOCOL if reported_net else _SESSION_TOTAL_RETURN_PROTOCOL
    count, lines = _response(output, protocol)
    count = _whole(count)
    if not 0 <= count <= _MAX_WEEKDAY_SESSIONS or len(lines) != count + 1:
        raise ResearchError("Invalid session total-return row count.")
    if lines[0].split("\t") != ["S", instrument, currency, str(interval), str(cutoff)]:
        raise ResearchError("Session total-return settings differ from the request.")
    points = _session_total_return_points(lines[1:], cutoff, reported_net=reported_net)
    return SessionTotalReturnSnapshot(instrument, currency, interval, cutoff, points)


def _session_total_return_points(
    lines: list[str], cutoff: int, *, reported_net: bool = False,
) -> tuple[SessionTotalReturnPoint, ...]:
    statuses = (*_TOTAL_RETURN_STATUSES, "missing-withholding") if reported_net else _TOTAL_RETURN_STATUSES
    previous_time, previous_close = _MIN_UTC_SECOND - 1, None
    baseline_seen, index_linked = False, False
    sessions = []
    for line in lines:
        fields = line.split("\t")
        if len(fields) != 17 or fields[0] != "R" or fields[16] not in statuses:
            raise ResearchError("Invalid session total-return row.")
        midnight, closed_at = map(_whole, fields[1:3])
        if (not _MIN_UTC_SECOND <= midnight <= _MAX_UTC_SECOND or midnight % 86_400
                or not previous_time < closed_at <= cutoff):
            raise ResearchError("Invalid total-return trading date or observation cutoff.")
        trading_date = date.fromordinal(_EPOCH_ORDINAL + midnight // 86_400)
        prior = _session_return_close(*fields[3:5])
        current = _session_return_close(*fields[5:7])
        if prior != previous_close or (current is not None and current.at != closed_at):
            raise ResearchError("Total-return evidence does not match the scheduled closes.")
        numerator, denominator = map(_positive_u128, fields[7:9])
        split_count, dividend_count = map(_whole, fields[9:11])
        split_report_at, dividend_report_at = (_whole(value) if value else None for value in fields[11:13])
        for total, observed in ((split_count, split_report_at), (dividend_count, dividend_report_at)):
            if (not 0 <= total <= 1000 or (total == 0) != (observed is None)
                    or observed is not None and not _MIN_UTC_SECOND <= observed <= cutoff):
                raise ResearchError("Invalid total-return corporate action evidence.")
        cash, percent, index = (_i128(value) if value else None for value in fields[13:16])
        if (math.gcd(numerator, denominator) != 1 or not split_count and (numerator, denominator) != (1, 1)
                or not dividend_count and cash != 0 or cash is not None and cash < 0):
            raise ResearchError("Invalid split factor or cash evidence.")

        if current is None:
            expected_status = "missing-close"
        elif current.ticks <= 0:
            expected_status = "nonpositive-close"
        elif not baseline_seen:
            expected_status = "baseline"
        elif prior is None:
            expected_status = "missing-prior"
        elif prior.ticks <= 0:
            expected_status = "nonpositive-prior"
        elif cash is not None:
            expected_status = "complete"
        elif reported_net and fields[16] == "missing-withholding":
            expected_status = "missing-withholding"
        else:
            expected_status = "currency-mismatch"
        if fields[16] != expected_status or (percent is not None) != (expected_status == "complete"):
            raise ResearchError("Total-return status does not match its available evidence.")
        if percent is not None and percent < -100_000_000:
            raise ResearchError("A session return is outside its supported range.")
        if expected_status == "baseline":
            if index != 100_000_000:
                raise ResearchError("The linked total-return index must start at 100.")
            baseline_seen = index_linked = True
        else:
            index_linked = index_linked and expected_status == "complete"
            if index_linked != (index is not None) or index is not None and index < 0:
                raise ResearchError("Invalid linked total-return index after a session gap.")
        sessions.append(SessionTotalReturnPoint(
            trading_date, closed_at, prior, current, numerator, denominator, split_count,
            dividend_count, split_report_at, dividend_report_at, cash, percent, index, expected_status,
        ))
        previous_time, previous_close = closed_at, current
    return tuple(sessions)


def _session_total_return_comparison(
    output: bytes, series: str, benchmark: str, currency: str, cutoff: int, interval: int,
    *, reported_net: bool = False,
) -> SessionTotalReturnComparisonSnapshot:
    protocol = _SESSION_NET_TOTAL_RETURN_COMPARISON_PROTOCOL if reported_net else _SESSION_TOTAL_RETURN_COMPARISON_PROTOCOL
    count, lines = _response(output, protocol)
    count = _whole(count)
    if not 0 <= count <= _MAX_WEEKDAY_SESSIONS or len(lines) != count * 3 + 1:
        raise ResearchError("Invalid total-return comparison row count.")
    if lines[0].split("\t") != ["S", series, benchmark, currency, str(interval), str(cutoff)]:
        raise ResearchError("Total-return comparison settings differ from the request.")
    a = _session_total_return_points(lines[1::3], cutoff, reported_net=reported_net)
    b = _session_total_return_points(lines[2::3], cutoff, reported_net=reported_net)
    sessions = []
    for primary, reference, line in zip(a, b, lines[3::3]):
        sessions.append(SessionTotalReturnComparisonPoint(primary, reference, _active_total_return(primary, reference, line)))
    return SessionTotalReturnComparisonSnapshot(series, benchmark, currency, interval, cutoff, tuple(sessions))

def _active_total_return(primary: SessionTotalReturnPoint, reference: SessionTotalReturnPoint, line: str) -> int | None:
    if (primary.trading_date, primary.closed_at) != (reference.trading_date, reference.closed_at):
        raise ResearchError("The comparison legs have different scheduled closes.")
    tag, separator, value = line.partition("\t")
    if not separator or tag != "A":
        raise ResearchError("Invalid active-return row.")
    active = _i128(value) if value else None
    left, right = primary.percent, reference.percent
    if left is None or right is None:
        if active is not None:
            raise ResearchError("An active return requires both leg returns.")
    elif active is None or abs(left - right - active) > 1:
        raise ResearchError("The active return differs from the leg evidence.")
    return active


def _price_observation(fields: list[str], cutoff: int) -> SessionCloseObservation | None:
    if not any(fields):
        return None
    bar, observed, action = fields
    if not bar or not observed or action not in ("upsert", "withdraw"):
        raise ResearchError("Invalid provider price observation.")
    at, known = _whole(bar), _whole(observed)
    if not _MIN_UTC_SECOND <= at <= known <= cutoff:
        raise ResearchError("Provider price observation exceeds the cutoff or precedes its bar.")
    return SessionCloseObservation(at, known, action)


def _observed_total_return_points(
    returns: list[str], evidence: list[str], cutoff: int, interval: int, price_kind: str,
    *, reported_net: bool,
) -> tuple[ObservedSessionTotalReturnPoint, ...]:
    result = []
    previous = None
    for point, line in zip(_session_total_return_points(returns, cutoff, reported_net=reported_net), evidence):
        fields = line.split("\t")
        if len(fields) != 7 or fields[0] != "P":
            raise ResearchError("Invalid total-return price evidence row.")
        prior = _price_observation(fields[1:4], cutoff)
        current = _price_observation(fields[4:7], cutoff)
        if prior != previous or (price_kind == "raw" and current is not None):
            raise ResearchError("Total-return price evidence differs from the requested history.")
        if price_kind == "provider":
            if ((point.current is not None) != (current is not None and current.action == "upsert")
                    or current is not None and not 0 < point.closed_at - current.bar_at <= interval):
                raise ResearchError("Provider evidence does not match the final session bar.")
        result.append(ObservedSessionTotalReturnPoint(
            **vars(point), prior_price_observation=prior, current_price_observation=current,
        ))
        previous = current
    return tuple(result)


def _observed_total_returns(
    output: bytes, series: ObservedSessionTotalReturnLeg, benchmark: ObservedSessionTotalReturnLeg | None,
    currency: str, cutoff: int, interval: int, *, reported_net: bool,
) -> ObservedSessionTotalReturnSnapshot | ObservedSessionTotalReturnComparisonSnapshot:
    protocol = _OBSERVED_SESSION_NET_TOTAL_RETURN_PROTOCOL if reported_net else _OBSERVED_SESSION_TOTAL_RETURN_PROTOCOL
    count, lines = _response(output, protocol)
    count = _whole(count)
    stride = 2 if benchmark is None else 5
    if not 0 <= count <= _MAX_WEEKDAY_SESSIONS or len(lines) != count * stride + 1:
        raise ResearchError("Invalid observed total-return row count.")
    benchmark_id = benchmark.instrument if benchmark is not None else ""
    if lines[0].split("\t") != ["S", series.instrument, benchmark_id, currency, str(interval), str(cutoff)]:
        raise ResearchError("Observed total-return settings differ from the request.")
    primary = _observed_total_return_points(lines[1::stride], lines[2::stride], cutoff, interval, series.price_kind,
                                            reported_net=reported_net)
    if benchmark is None:
        return ObservedSessionTotalReturnSnapshot(series.instrument, currency, interval, cutoff, primary)
    reference = _observed_total_return_points(lines[3::stride], lines[4::stride], cutoff, interval, benchmark.price_kind,
                                              reported_net=reported_net)
    rows = tuple(
        ObservedSessionTotalReturnComparisonPoint(left, right, _active_total_return(left, right, line))
        for left, right, line in zip(primary, reference, lines[5::stride])
    )
    return ObservedSessionTotalReturnComparisonSnapshot(series.instrument, benchmark_id, currency, interval, cutoff, rows)


def _total_return_cutoff(currency: str, interval_seconds: int, known_at: str) -> int:
    if not isinstance(currency, str) or not _CURRENCY.fullmatch(currency):
        raise ValueError("Use a three-letter uppercase quote currency.")
    if type(interval_seconds) is not int or not 1 <= interval_seconds <= 86_400:
        raise ValueError("Use a bar interval of 1–86,400 whole seconds.")
    if not isinstance(known_at, str) or not _UTC.fullmatch(known_at):
        raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
    try:
        return _epoch_second(datetime.fromisoformat(known_at[:-1]))
    except ValueError as error:
        raise ValueError("Use a valid UTC observation cutoff.") from error


def _total_return_leg_bytes(leg: SessionTotalReturnLeg) -> tuple[bytes, bytes, bytes]:
    if not isinstance(leg, SessionTotalReturnLeg):
        raise TypeError("Supply each leg as a SessionTotalReturnLeg with OHLCV CSV contents as text.")
    return _total_return_source_bytes(leg.instrument, leg.bars_csv, leg.splits_csv, leg.dividends_csv)


def _total_return_source_bytes(
    instrument: str, prices_csv: str, splits_csv: str | None, dividends_csv: str | None,
) -> tuple[bytes, bytes, bytes]:
    if not isinstance(instrument, str) or not _INSTRUMENT.fullmatch(instrument):
        raise ValueError("Use a canonical VENUE:SYMBOL for total returns.")
    if not isinstance(prices_csv, str):
        raise TypeError("Supply the price history CSV contents as text.")
    if any(value is not None and not isinstance(value, str) for value in (splits_csv, dividends_csv)):
        raise TypeError("Supply the optional split and dividend CSV contents as text.")
    splits = (splits_csv or "").encode("utf-8")
    dividends = (dividends_csv or "").encode("utf-8")
    bars = prices_csv.encode("utf-8")
    if max(len(splits), len(dividends)) > _MAX_SESSION_CALENDAR_BYTES or len(bars) > _MAX_CSV:
        raise ValueError("Use up to 1 MiB per split or dividend CSV and 8 MiB of price history per instrument.")
    return splits, dividends, bars

def _observed_return_leg_bytes(leg: ObservedSessionTotalReturnLeg) -> tuple[bytes, bytes, bytes]:
    if not isinstance(leg, ObservedSessionTotalReturnLeg):
        raise TypeError("Supply price histories as ObservedSessionTotalReturnLeg values.")
    if leg.price_kind not in ("raw", "provider"):
        raise ValueError("Use raw or provider total-return prices.")
    return _total_return_source_bytes(leg.instrument, leg.prices_csv, leg.splits_csv, leg.dividends_csv)

def _session_weekday_returns(output: bytes, cutoff: int, interval: int) -> SessionWeekdayReturns:
    count, rows = _response(output, _SESSION_WEEKDAY_RETURNS_PROTOCOL)
    count = _whole(count)
    if not 0 <= count <= _MAX_WEEKDAY_SESSIONS or len(rows) != count + 8:
        raise ResearchError("Invalid session weekday return row count.")
    if rows[0].split("\t") != ["S", str(interval), str(cutoff)]:
        raise ResearchError("Session weekday return settings differ from the request.")

    points = []
    samples: list[list[int]] = [[] for _ in range(7)]
    unavailable = [0] * 7
    directions = [[0, 0, 0] for _ in range(7)]
    previous_close = _MIN_UTC_SECOND - 1
    previous_evidence = None
    for row in rows[8:]:
        fields = row.split("\t")
        if len(fields) != 10 or fields[0] != "R" or fields[4] not in ("0", "1"):
            raise ResearchError("Invalid completed session return row.")
        midnight, closed_at, weekday = map(_whole, fields[1:4])
        if (not _MIN_UTC_SECOND <= midnight <= _MAX_UTC_SECOND or midnight % 86_400
                or not previous_close < closed_at <= cutoff):
            raise ResearchError("Invalid completed session return date or cutoff.")
        trading_date = date.fromordinal(_EPOCH_ORDINAL + midnight // 86_400)
        if weekday != trading_date.isoweekday():
            raise ResearchError("Session return weekday differs from the trading date.")
        prior = _session_return_close(*fields[5:7])
        current = _session_return_close(*fields[7:9])
        if prior != previous_evidence or (current is not None and current.at != closed_at):
            raise ResearchError("Session return evidence does not match the scheduled closes.")
        percent = _i128(fields[9]) if fields[9] else None
        bucket = weekday - 1
        if prior is not None and current is not None and prior.ticks:
            change = current.ticks - prior.ticks
            if prior.ticks < 0:
                change = -change
            denominator = abs(prior.ticks)
            magnitude = (abs(change) * 100_000_000 + denominator // 2) // denominator
            if percent != (-magnitude if change < 0 else magnitude):
                raise ResearchError("Session return does not reconcile with its closes.")
            directions[bucket][0 if change > 0 else 1 if change < 0 else 2] += 1
            samples[bucket].append(percent)
        else:
            if percent is not None:
                raise ResearchError("Session return is present without a usable pair of closes.")
            unavailable[bucket] += 1
        points.append(SessionReturnPoint(trading_date, weekday, closed_at, fields[4] == "1", prior, current, percent))
        previous_close, previous_evidence = closed_at, current

    weekdays = []
    total_pending = 0
    for index, row in enumerate(rows[1:8]):
        fields = row.split("\t")
        if len(fields) != 13 or fields[:2] != ["W", str(index + 1)]:
            raise ResearchError("Invalid weekday distribution row.")
        observed, missing, pending, positive, negative, unchanged = map(_whole, fields[2:8])
        if (observed != len(samples[index]) or missing != unavailable[index] or pending < 0
                or [positive, negative, unchanged] != directions[index]):
            raise ResearchError("Weekday return counts do not reconcile with completed sessions.")
        distribution = None
        if observed:
            values = tuple(map(_i128, fields[8:]))
            if (list(values) != sorted(values)
                    or values[0] != min(samples[index]) or values[-1] != max(samples[index])):
                raise ResearchError("Invalid weekday return distribution.")
            distribution = SessionWeekdayDistribution(*values)
        elif any(fields[8:]):
            raise ResearchError("Weekday distribution is present without observed returns.")
        weekdays.append(SessionWeekday(index + 1, observed, missing, pending, positive, negative, unchanged, distribution))
        total_pending += pending
    if total_pending + count > _MAX_WEEKDAY_SESSIONS:
        raise ResearchError("Weekday return calendar exceeds the session limit.")
    return SessionWeekdayReturns(cutoff, interval, tuple(weekdays), tuple(points))


def _listing_downside_risk(
    output: bytes, listings: tuple[str, str], times: tuple[int, int, int], settings: tuple[int, int, int],
) -> ListingDownsideRiskSnapshot:
    count, rows = _response(output, _LISTING_DOWNSIDE_RISK_PROTOCOL)
    start, end, _ = times
    interval, window, _ = settings
    expected_count = max(0, (end - start) // interval - window + 1)
    if _whole(count) != expected_count or len(rows) != expected_count + 1:
        raise ResearchError("Invalid listing risk row count.")
    if rows[0].split("\t") != ["H", *map(str, times), *listings, *map(str, settings)]:
        raise ResearchError("Listing risk evidence differs from the requested cutoffs or settings.")

    results = []
    for index, row in enumerate(rows[1:]):
        fields = row.split("\t")
        if len(fields) != 14 or fields[0] != "R":
            raise ResearchError("Invalid listing risk row.")
        beginning, through, expected, left, right, paired, left_losses, right_losses = map(_whole, fields[1:9])
        if (beginning != start + index * interval or through != beginning + window * interval
                or expected != window or not 0 <= paired <= min(left, right) <= max(left, right) <= expected
                or not 0 <= left_losses <= left or not 0 <= right_losses <= right):
            raise ResearchError("Listing risk evidence is outside the requested window bounds.")
        try:
            left_vol, right_vol, correlation, left_down, right_down = (
                float(value) if value else None for value in fields[9:]
            )
        except ValueError as error:
            raise ResearchError("Invalid listing risk statistics.") from error
        for metric, available, minimum in ((left_vol, left, 2), (right_vol, right, 2),
                                           (left_down, left, 1), (right_down, right, 1)):
            if (metric is None) != (available < minimum) or (
                metric is not None and (not math.isfinite(metric) or metric < 0.0)
            ):
                raise ResearchError("Listing risk statistics do not match the available returns.")
        if (correlation is not None and (paired < 2 or not -1.0 <= correlation <= 1.0)
                or left_down is not None and (left_down == 0.0) != (left_losses == 0)
                or right_down is not None and (right_down == 0.0) != (right_losses == 0)):
            raise ResearchError("Listing risk statistics do not match the available losses or pairs.")
        results.append(ListingDownsideRiskPoint(
            beginning, through, expected, left, right, paired, left_losses, right_losses,
            left_vol, right_vol, correlation, left_down, right_down,
        ))
    return ListingDownsideRiskSnapshot(*listings, *times, *settings, tuple(results))


def _portfolio_allocation(
    output: bytes, listing_ids: tuple[str, ...], times: tuple[int, int, int], interval: int,
    maximum: int | None = None,
) -> PortfolioAllocationSnapshot:
    count, rows = _response(output, _ALLOCATION_PROTOCOL, "1" if maximum is None else "2")
    if _whole(count) != len(listing_ids) or len(rows) != len(listing_ids) + 3:
        raise ResearchError("Invalid portfolio allocation row count.")
    settings = ["T", *map(str, times), str(interval)]
    if maximum is not None:
        settings.append(str(maximum))
    if rows[0].split("\t") != settings:
        raise ResearchError("Portfolio allocation cutoffs or maximum weight differ from the request.")
    coverage = rows[1].split("\t")
    if len(coverage) != 2:
        raise ResearchError("Invalid portfolio allocation coverage.")
    expected, common = map(_whole, coverage)
    if not 0 <= common <= expected == (times[1] - times[0]) // interval <= 100_000:
        raise ResearchError("Portfolio allocation coverage is outside its requested bounds.")

    sample = None
    if common < 2:
        if rows[2]:
            raise ResearchError("Portfolio estimates require two common returns.")
    else:
        metrics = rows[2].split("\t")
        if len(metrics) != 6:
            raise ResearchError("Invalid portfolio allocation statistics.")
        try:
            numeric = [float(value) for value in metrics[:-1]]
        except ValueError as error:
            raise ResearchError("Invalid portfolio allocation statistics.") from error
        iteration_count = _whole(metrics[-1])
        if (any(not math.isfinite(value) for value in numeric)
                or not 0.0 <= numeric[3] <= numeric[1] or numeric[4] < 0.0
                or not 0 <= iteration_count <= 20_000):
            raise ResearchError("Portfolio allocation statistics are outside their valid bounds.")
        sample = PortfolioAllocationSample(*numeric, iteration_count)

    listings = []
    for listing, row in zip(sorted(listing_ids), rows[3:]):
        fields = row.split("\t")
        if len(fields) != 4 or fields[0] != listing:
            raise ResearchError("Portfolio allocation evidence must match the requested listings.")
        known = _whole(fields[1])
        if not common <= known <= expected:
            raise ResearchError("Invalid portfolio allocation listing coverage.")
        weights = (None, None)
        if sample is None:
            if any(fields[2:]):
                raise ResearchError("Portfolio weights require two common returns.")
        else:
            weights = tuple(map(_whole, fields[2:]))
            if any(not 0 <= weight <= (10_000 if maximum is None else maximum) for weight in weights):
                raise ResearchError("Invalid portfolio allocation weights.")
        listings.append(PortfolioAllocationListing(listing, known, *weights))
    if sample is not None:
        equal, optimized = zip(*[(row.equal_basis_points, row.optimized_basis_points) for row in listings])
        if sum(equal) != 10_000 or sum(optimized) != 10_000 or max(equal) - min(equal) > 1:
            raise ResearchError("Portfolio allocation weights must sum to 10,000 basis points.")
    return PortfolioAllocationSnapshot(*times, interval, expected, common, tuple(listings), sample, maximum)


def _portfolio_scenarios(
    output: bytes, allocations: tuple[ScenarioAllocation, ...], paths: int, block_size: int,
) -> PortfolioScenarioResult:
    count, rows = _response(output, _PORTFOLIO_PROTOCOL)
    if _whole(count) != paths or len(rows) != 4 + len(allocations) + paths:
        raise ResearchError("Invalid portfolio scenario path or result count.")
    header = rows[0].split("\t")
    if header[0] != "H" or len(header) != (4 if block_size == 1 else 6):
        raise ResearchError("Invalid portfolio scenario summary.")
    expected, eligible, losses = map(_whole, header[1:4])
    size, blocks = (1, eligible) if block_size == 1 else tuple(map(_whole, header[4:]))
    if not (1 <= blocks <= eligible <= expected <= 100_000 and size == block_size and 0 <= losses <= paths):
        raise ResearchError("Portfolio scenario coverage is outside its requested bounds.")

    end_coverage = 1 + len(allocations)
    coverage = []
    for allocation, row in zip(sorted(allocations, key=lambda entry: entry.listing_id), rows[1:end_coverage]):
        fields = row.split("\t")
        if len(fields) != 4 or fields[:3] != ["A", allocation.listing_id, str(allocation.weight_basis_points)]:
            raise ResearchError("Portfolio scenario coverage must match the requested allocations.")
        known = _whole(fields[3])
        if not eligible <= known <= expected:
            raise ResearchError("Invalid portfolio scenario listing coverage.")
        coverage.append(PortfolioScenarioCoverage(allocation.listing_id, allocation.weight_basis_points, known))

    ending, drawdown, fees = (_scenario_values(row, tag)
                              for row, tag in zip(rows[end_coverage:end_coverage + 3], "VDF"))
    outcomes = tuple(PortfolioScenarioPath(*_scenario_values(row, "P")) for row in rows[end_coverage + 3:])
    return PortfolioScenarioResult(expected, eligible, size, blocks, losses, tuple(coverage),
                                   ending, drawdown, fees, outcomes)


def _result(output: bytes) -> FormulaResult:
    version, lines = _response(output, "marketweft-research")
    version_number = _whole(version)
    if not 1 <= version_number <= 0xFFFFFFFF:
        raise ResearchError("Invalid research formula language version.")
    rows: list[FormulaRow] = []
    for line in lines:
        instant, tab, value = line.partition("\t")
        if not tab or len(rows) == 100_000:
            raise ResearchError("Invalid research result row or row limit.")
        timestamp = _whole(instant)
        if rows and timestamp <= rows[-1].observed_at:
            raise ResearchError("Research rows are not in observed order.")
        rows.append(FormulaRow(timestamp, _whole(value) if value else None))
    return FormulaResult(version_number, tuple(rows))


def _month_second(index: int) -> int:
    year, month = divmod(index, 12)
    ordinal = date.max.toordinal() + 1 if year == 9999 else date(year + 1, month + 1, 1).toordinal()
    return (ordinal - _EPOCH_ORDINAL) * 86400


def _epoch_second(instant: datetime) -> int:
    return ((instant.toordinal() - _EPOCH_ORDINAL) * 86400
            + instant.hour * 3600 + instant.minute * 60 + instant.second)


def _candle_patterns(output: bytes, selection: str, interval: int, known: int) -> CandlePatternScan:
    count, lines = _response(output, _CANDLE_PATTERN_PROTOCOL)
    size = _whole(count)
    if not 0 <= size <= _MAX_CANDLE_PATTERN_HITS or len(lines) != size + 1:
        raise ResearchError("Invalid candle pattern match count.")
    if lines[0].split("\t") != ["Q", selection, str(interval), str(known)]:
        raise ResearchError("Candle pattern settings differ from the request.")
    prior_bars = _CANDLE_CONTEXT[selection]
    hits = []
    same_bar = set()
    for line in lines[1:]:
        fields = line.split("\t")
        if len(fields) != 7 or fields[0] != "C" or fields[1] not in prior_bars:
            raise ResearchError("Invalid candle pattern match.")
        kind = fields[1]
        index, context, opened, context_at, observed = map(_whole, fields[2:])
        prior = prior_bars[kind]
        if (not 0 <= context <= index < 100_000 or index - context != prior
                or not _MIN_UTC_SECOND <= context_at <= opened < observed <= known
                or observed - opened > interval or opened - context_at != prior * interval):
            raise ResearchError("Invalid candle pattern evidence.")
        if hits:
            last = hits[-1]
            if index < last.bar_index or observed < last.observed_at:
                raise ResearchError("Candle pattern matches are out of order.")
            if index == last.bar_index and (opened, observed) != (last.opened_at, last.observed_at):
                raise ResearchError("Candle pattern matches disagree on the same bar.")
            if index != last.bar_index:
                if opened < last.observed_at:
                    raise ResearchError("Candle pattern matches are out of order.")
                same_bar.clear()
        if kind in same_bar:
            raise ResearchError("Duplicate candle pattern match.")
        same_bar.add(kind)
        hits.append(CandlePatternHit(kind, index, context, opened, context_at, observed))
    return CandlePatternScan(selection, interval, known, tuple(hits))


def _normal_qq(output: bytes, through: int) -> NormalQq:
    count, lines = _response(output, _NORMAL_QQ_PROTOCOL)
    size = _whole(count)
    if not 0 <= size < 100_000 or len(lines) != size + 2:
        raise ResearchError("Invalid Normal Q–Q point count.")
    if lines[0].split("\t") != ["Q", str(through)]:
        raise ResearchError("Normal Q–Q cutoff differs from the request.")
    summary = lines[1].split("\t")
    if len(summary) != 3 or summary[0] != "H":
        raise ResearchError("Invalid Normal Q–Q summary.")
    unavailable, unchanged = map(_whole, summary[1:])
    if not 0 <= unchanged <= size or not 0 <= unavailable < 100_000 - size:
        raise ResearchError("Invalid Normal Q–Q coverage.")

    points: list[NormalQqPoint] = []
    seen_times: set[int] = set()
    maximum = (_MAX_PRICE_TICKS - 1) * 100_000_000
    for line in lines[2:]:
        fields = line.split("\t")
        if len(fields) != 7 or fields[0] != "P":
            raise ResearchError("Invalid Normal Q–Q point.")
        quantile = _whole(fields[1])
        percent = _i128(fields[2])
        prior_at, prior_close, at, close = map(_whole, fields[3:])
        if (not -5_000_000 <= quantile <= 5_000_000 or not -100_000_000 <= percent <= maximum
                or not _MIN_UTC_SECOND <= prior_at < at <= through or at in seen_times
                or not 0 < close <= _MAX_PRICE_TICKS or not 0 < prior_close <= _MAX_PRICE_TICKS
                or (close - prior_close) * percent < 0 or (close == prior_close and percent != 0)):
            raise ResearchError("Invalid Normal Q–Q price or UTC evidence.")
        if points:
            previous = points[-1]
            order = close * previous.prior_close - previous.close * prior_close
            if (quantile <= previous.quantile or percent < previous.percent or order < 0
                    or (order == 0 and at <= previous.at)):
                raise ResearchError("Normal Q–Q points are out of rank order.")
        seen_times.add(at)
        points.append(NormalQqPoint(quantile, percent, prior_at, prior_close, at, close))
    if (sum(point.close == point.prior_close for point in points) != unchanged
            or any(points[index].quantile != -points[-index - 1].quantile for index in range((size + 1) // 2))):
        raise ResearchError("Normal Q–Q points do not reconcile.")
    return NormalQq(through, unavailable, unchanged, tuple(points))


def _return_distribution(output: bytes, through: int, width_basis_points: int) -> ReturnDistribution:
    count, lines = _response(output, _RETURN_DISTRIBUTION_PROTOCOL)
    size = _whole(count)
    if not 0 <= size < 100_000 or len(lines) != size + 2:
        raise ResearchError("Invalid return distribution bin count.")
    if lines[0].split("\t") != ["Q", str(through), str(width_basis_points)]:
        raise ResearchError("Return distribution settings differ from the request.")
    summary = lines[1].split("\t")
    if len(summary) != 4 or summary[0] != "H":
        raise ResearchError("Invalid return distribution summary.")
    pairs, unavailable, unchanged = map(_whole, summary[1:])
    if not 0 <= size <= pairs or not 0 <= unchanged <= pairs or not 0 <= unavailable < 100_000 - pairs:
        raise ResearchError("Invalid return distribution coverage.")
    width = width_basis_points * 10_000
    minimum = -100_000_000 // width * width
    maximum = (_MAX_PRICE_TICKS - 1) * 100_000_000
    bins = []
    unchanged_capacity = 0
    for line in lines[2:]:
        fields = line.split("\t")
        if len(fields) != 6 or fields[0] != "B":
            raise ResearchError("Invalid return distribution bin.")
        lower, upper = map(_i128, fields[1:3])
        count, first, last = map(_whole, fields[3:])
        if (not minimum <= lower <= maximum or lower % width or upper - lower != width
                or (bins and bins[-1].upper > lower) or not 1 <= count <= pairs
                or not _MIN_UTC_SECOND <= first <= last <= through or (first == last) != (count == 1)):
            raise ResearchError("Invalid return distribution bin evidence.")
        bins.append(ReturnDistributionBin(lower, upper, count, first, last))
        if lower == 0:
            unchanged_capacity = count
    if sum(bin.count for bin in bins) != pairs or unchanged > unchanged_capacity:
        raise ResearchError("Return distribution bins do not reconcile.")
    return ReturnDistribution(through, width_basis_points, pairs, unavailable, unchanged, tuple(bins))


def _monthly_close(at: str, ticks: str, start: int, end: int, through: int) -> MonthlyClose | None:
    if not at and not ticks:
        return None
    second, amount = _whole(at), _whole(ticks)
    if not start <= second < end or second > through or abs(amount) > _MAX_PRICE_TICKS:
        raise ResearchError("Monthly return close lies outside its price or UTC bounds.")
    return MonthlyClose(second, amount)


def _monthly_returns(output: bytes, first_year: int, last_year: int, through: int) -> tuple[MonthlyReturn, ...]:
    count, lines = _response(output, _MONTHLY_PROTOCOL)
    if len(lines) != 12 * (last_year - first_year + 1) or _whole(count) != len(lines):
        raise ResearchError("Invalid monthly returns row count.")
    results: list[MonthlyReturn] = []
    for index, line in enumerate(lines, start=(first_year - 1) * 12):
        fields = line.split("\t")
        if len(fields) != 8:
            raise ResearchError("Invalid monthly return response row.")
        year_text, month_text, window, prior_at, prior_ticks, close_at, close_ticks, percent = fields
        year, month = _whole(year_text), _whole(month_text)
        start, end = _month_second(index), _month_second(index + 1)
        expected = "future" if through < start else "month-to-date" if through < end - 1 else "complete"
        if (year, month, window) != (index // 12 + 1, index % 12 + 1, expected):
            raise ResearchError("Invalid monthly return date or window.")
        prior = _monthly_close(prior_at, prior_ticks, _month_second(max(0, index - 1)), start, through)
        current = _monthly_close(close_at, close_ticks, start, end, through)
        if (window == "future" and prior is not None) or (window != "future" and results and prior != results[-1].current):
            raise ResearchError("Inconsistent prior close in monthly returns response.")
        available = prior is not None and prior.ticks != 0 and current is not None
        if bool(percent) != available or (percent and not _WIDE.fullmatch(percent)):
            raise ResearchError("Invalid percentage in monthly returns response.")
        value = int(percent) if percent else None
        if value is not None and not -(1 << 127) <= value < (1 << 127):
            raise ResearchError("Invalid percentage in monthly returns response.")
        results.append(MonthlyReturn(year, month, window, prior, current, value))
    return tuple(results)


def _macro_release(group: list[list[str]], published_limit: int, known_limit: int) -> MacroRelease:
    _, release_id, series_id, reference, unit = group[0]
    reference_date = _whole(reference)
    if (not all(_IDENTITY.fullmatch(key) for key in (release_id, series_id, unit))
            or reference_date % 86400 or not _MIN_UTC_SECOND <= reference_date <= _MAX_UTC_SECOND):
        raise ResearchError("Invalid macro release identity or reference date.")

    schedule = forecast = None
    history: list[MacroRecord] = []
    ids: set[str] = set()
    for row in group[1:]:
        if len(row) != 7:
            raise ResearchError("Invalid macro calendar evidence row.")
        kind, record_id, published, observed, scheduled, amount, supersedes = row
        published_at, observed_at = _whole(published), _whole(observed)
        if (not _IDENTITY.fullmatch(record_id) or record_id in ids
                or not _MIN_UTC_SECOND <= published_at <= min(observed_at, published_limit)
                or observed_at > known_limit):
            raise ResearchError("Invalid macro report identity or cutoff evidence.")
        ids.add(record_id)
        if kind == "S":
            scheduled_at = _whole(scheduled)
            if (schedule or forecast or history or not published_at <= scheduled_at <= _MAX_UTC_SECOND
                    or amount or supersedes):
                raise ResearchError("Invalid visible macro schedule.")
            schedule = MacroRecord(record_id, published_at, observed_at, scheduled_at, None, None)
            continue
        if scheduled or not _WIDE.fullmatch(amount) or abs(int(amount)) > _MAX_MACRO_TICKS:
            raise ResearchError("Invalid macro report value.")
        report = MacroRecord(record_id, published_at, observed_at, None, int(amount), supersedes or None)
        if kind == "F" and not forecast and not history and not supersedes:
            forecast = report
        elif kind == "A" and not history and not supersedes and (not forecast or forecast.observed_at < published_at):
            history.append(report)
        elif (kind == "R" and history and supersedes == history[-1].record_id
              and published_at > history[-1].published_at):
            history.append(report)
        else:
            raise ResearchError("Invalid macro report order or revision chain.")
    return MacroRelease(release_id, series_id, reference_date, unit, schedule, forecast, tuple(history))


def _macro_as_of(output: bytes, published: int, known: int) -> tuple[MacroRelease, ...]:
    count, lines = _response(output, _MACRO_PROTOCOL)
    groups: list[list[list[str]]] = []
    records = 0
    for line in lines:
        row = line.split("\t")
        if row[0] == "H":
            if len(row) != 5 or (groups and len(groups[-1]) == 1):
                raise ResearchError("Invalid macro release header.")
            groups.append([row])
        elif not groups:
            raise ResearchError("Missing macro release header.")
        else:
            groups[-1].append(row)
            records += 1
    if (_whole(count) != len(groups) or records > _MAX_MACRO_REPORTS
            or (groups and len(groups[-1]) == 1)):
        raise ResearchError("Invalid macro calendar row count.")
    releases = tuple(_macro_release(group, published, known) for group in groups)
    if len(releases) != len({row.release_id for row in releases}):
        raise ResearchError("Repeated macro release identity.")
    return releases


def _price(ticks: str, observed: str) -> ScreenPrice | None:
    if not ticks and not observed:
        return None
    amount = _whole(ticks)
    if amount < 1:
        raise ResearchError("Invalid close in universe screen response.")
    return ScreenPrice(amount, _whole(observed))


def _close_withdrawal(close: ScreenPrice | None, value: str) -> int | None:
    if not value:
        return None
    time = _whole(value)
    if close is not None or not _MIN_UTC_SECOND <= time <= _MAX_UTC_SECOND:
        raise ResearchError("Invalid close withdrawal in screen evidence.")
    return time


def _screen_rows(universe: str, lines: list[str]) -> tuple[ScreenRow, ...]:
    if not _IDENTITY.fullmatch(universe) or len(lines) > 5000:
        raise ResearchError("Invalid universe identity or row limit in screen response.")
    rows = []
    for line in lines:
        fields = line.split("\t")
        if len(fields) not in (11, 13):
            raise ResearchError("Invalid universe screen response row.")
        listing, instrument, change, effective, observed, rank, units, *prices = fields
        if not _IDENTITY.fullmatch(listing) or not _IDENTITY.fullmatch(change):
            raise ResearchError("Invalid membership identity in universe screen response.")
        baseline, current = _price(*prices[:2]), _price(*prices[2:4])
        baseline_withdrawn = current_withdrawn = None
        if len(prices) == 6:
            if not any(prices[4:]):
                raise ResearchError("Invalid close withdrawal in universe screen response.")
            baseline_withdrawn = _close_withdrawal(baseline, prices[4])
            current_withdrawn = _close_withdrawal(current, prices[5])
        if (bool(rank) != bool(units) or bool(rank) != (baseline is not None and current is not None)
                or (units and not _WIDE.fullmatch(units))):
            raise ResearchError("Inconsistent rank or close in universe screen response.")
        rank_value = _whole(rank) if rank else None
        return_units = int(units) if units else None
        if (rank_value is not None and not 1 <= rank_value <= 5000
                or return_units is not None and not -(1 << 127) <= return_units < (1 << 127)):
            raise ResearchError("Rank or return exceeds the universe screen range.")
        rows.append(ScreenRow(listing, instrument, change, _whole(effective), _whole(observed),
                              rank_value, return_units, baseline, current, baseline_withdrawn, current_withdrawn))
    return tuple(rows)


def _screen_result(output: bytes) -> ScreenResult:
    universe, lines = _response(output, _SCREEN_PROTOCOL)
    return ScreenResult(universe, _screen_rows(universe, lines))


def _universe_rank_close(text: str, price_at: int, known: int) -> ScreenPrice | None:
    if not text:
        return None
    ticks, _, observed = text.partition(",")
    price = _price(ticks, observed)
    if price is None or not price_at <= price.observed_at <= known or price.ticks > _MAX_PRICE_TICKS:
        raise ResearchError("Invalid universe total-return close evidence.")
    return price


def _universe_rank_window(fields: list[str], known: int) -> UniverseTotalReturnWindow:
    index, percent, split, dividend, split_at, dividend_at = fields
    if not _WIDE.fullmatch(index) or not 0 <= int(index) < 1 << 128:
        raise ResearchError("Invalid linked universe total-return index.")
    dates = tuple(_whole(at) if at else None for at in (split_at, dividend_at))
    counts = (_whole(split), _whole(dividend))
    if any(not 0 <= count < 1 << 32 or bool(count) != (at is not None)
           or (at is not None and not _MIN_UTC_SECOND <= at <= known)
           for count, at in zip(counts, dates)):
        raise ResearchError("Invalid universe total-return corporate report evidence.")
    ticks = int(index)
    percent_ticks = _i128(percent)
    delta = ticks - _GROSS_INDEX_BASE
    magnitude = (abs(delta) + 500_000) // 1_000_000
    if percent_ticks != (-magnitude if delta < 0 else magnitude):
        raise ResearchError("Universe total-return percent does not match the linked index.")
    return UniverseTotalReturnWindow(ticks, percent_ticks, *counts, *dates)


def _universe_rank_row(
    fields: list[str], times: tuple[int, int, int], *, missing_withholding_at: int | None = None,
) -> UniverseTotalReturnRow:
    baseline_at, effective_at, known_at = times
    if len(fields) not in (16, 17):
        raise ResearchError("Invalid universe total-return response row.")
    listing, instrument, change, member_at, observed_at, rank_text, status, missing_text, base, target, *window = fields[:16]
    member, observed = _whole(member_at), _whole(observed_at)
    if (not _IDENTITY.fullmatch(listing) or not _IDENTITY.fullmatch(change)
            or not _INSTRUMENT.fullmatch(instrument) or not _MIN_UTC_SECOND <= member <= effective_at
            or not _MIN_UTC_SECOND <= observed <= known_at):
        raise ResearchError("Invalid universe total-return membership evidence.")
    baseline = _universe_rank_close(base, baseline_at, known_at)
    current = _universe_rank_close(target, effective_at, known_at)
    missing = _whole(missing_text) if missing_text else None
    withdrawal = None
    if len(fields) == 17:
        if not fields[16] or missing is None:
            raise ResearchError("Invalid total-return close withdrawal evidence.")
        withdrawal = _whole(fields[16])
        if not missing <= withdrawal <= known_at:
            raise ResearchError("Invalid total-return close withdrawal evidence.")
    rank = _whole(rank_text) if rank_text else None
    linked = _universe_rank_window(window, known_at) if status == "complete" else None
    if baseline is None:
        expected_status, expected_gap = "missing-baseline", baseline_at
    elif current is None:
        expected_status, expected_gap = "missing-target", effective_at
    elif missing is not None and baseline_at < missing < effective_at:
        expected_status, expected_gap = "missing-interior", missing
    else:
        if missing_withholding_at is not None:
            expected_status = "missing-withholding"
        else:
            expected_status = "complete" if linked is not None else "currency-mismatch"
        expected_gap = None
    if (status != expected_status or missing != expected_gap
            or (missing_withholding_at is not None and (
                status != "missing-withholding" or not baseline_at < missing_withholding_at <= min(effective_at, known_at)
            ))
            or (linked is None and (rank is not None or any(window)))):
        raise ResearchError("Inconsistent universe total-return row coverage.")
    return UniverseTotalReturnRow(listing, instrument, change, member, observed, rank, status,
                                  missing, baseline, current, linked, missing_close_withdrawn_at=withdrawal)


def _universe_rank_order(row: UniverseTotalReturnRow) -> tuple[bool, int, str]:
    return row.window is None, -row.window.index_ticks if row.window is not None else 0, row.listing_id


def _validate_universe_ranks(rows: Sequence[UniverseTotalReturnRow]) -> None:
    if len(rows) > 5000 or len({row.listing_id for row in rows}) != len(rows):
        raise ResearchError("Invalid or repeated universe total-return listing.")
    previous_order = None
    previous_index = None
    previous_rank = None
    for position, row in enumerate(rows, 1):
        index = row.window.index_ticks if row.window is not None else None
        order = _universe_rank_order(row)
        expected_rank = None if index is None else previous_rank if previous_index == index else position
        if row.rank != expected_rank or (previous_order is not None and order <= previous_order):
            raise ResearchError("Inconsistent universe total-return rank order.")
        previous_order, previous_index, previous_rank = order, index, row.rank


def _universe_return_response(
    output: bytes, protocol: str, times: tuple[int, ...], currency: str, tag: str = "H",
) -> tuple[str, list[str]]:
    universe, lines = _response(output, protocol)
    header = "\t".join((tag, *(str(at) for at in times), currency))
    if not _IDENTITY.fullmatch(universe) or not lines or lines[0] != header:
        raise ResearchError("Invalid universe total-return response identity or cutoff.")
    return universe, lines[1:]


def _universe_total_return_result(
    output: bytes, times: tuple[int, int, int], currency: str,
) -> UniverseTotalReturnScreen:
    universe, lines = _universe_return_response(output, _UNIVERSE_TOTAL_RETURN_PROTOCOL, times, currency)
    if len(lines) > 5000:
        raise ResearchError("Invalid universe total-return response row count.")
    rows = tuple(_universe_rank_row(line.split("\t"), times) for line in lines)
    _validate_universe_ranks(rows)
    return UniverseTotalReturnScreen(universe, *times, currency, rows)


def _universe_net_total_return_result(
    output: bytes, times: tuple[int, int, int], currency: str,
) -> UniverseNetTotalReturnScreen:
    universe, lines = _universe_return_response(output, _UNIVERSE_NET_TOTAL_RETURN_PROTOCOL, times, currency)
    if len(lines) > 5000:
        raise ResearchError("Invalid universe total-return response row count.")
    rows = tuple(_universe_net_rank_row(line.split("\t"), times) for line in lines)
    _validate_universe_ranks(rows)
    return UniverseNetTotalReturnScreen(universe, *times, currency, rows)


def _universe_net_rank_row(fields: list[str], times: tuple[int, int, int]) -> UniverseNetTotalReturnRow:
    if len(fields) not in (17, 18):
        raise ResearchError("Invalid universe net total-return response row.")
    missing = _whole(fields[16]) if fields[16] else None
    row = _universe_rank_row(fields[:16] + fields[17:], times, missing_withholding_at=missing)
    return UniverseNetTotalReturnRow(**vars(row), missing_withholding_at=missing)


def _sector_weighted_delta(listing: GrossHeatmapListing) -> int | None:
    window = listing.ranking.window
    if listing.weight is None or window is None:
        return None
    return listing.weight * (window.index_ticks - _GROSS_INDEX_BASE)


def _sector_return_attribution(listings: Sequence[GrossHeatmapListing]) -> tuple[int, int, MarketBreadth, int]:
    known = covered = advancing = declining = unchanged = missing = numerator = 0
    for listing in listings:
        known += listing.weight or 0
        window = listing.ranking.window
        if window is None:
            missing += 1
            continue
        delta = window.index_ticks - _GROSS_INDEX_BASE
        advancing += delta > 0
        declining += delta < 0
        unchanged += delta == 0
        covered += listing.weight or 0
        numerator += _sector_weighted_delta(listing) or 0
    breadth = MarketBreadth(advancing, declining, unchanged, missing,
                            advancing - declining if advancing + declining + unchanged else None)
    return known, covered, breadth, numerator


def _sector_return_percent(numerator: int, weight: int) -> int:
    divisor = weight * 1_000_000
    magnitude = (abs(numerator) + divisor // 2) // divisor
    return -magnitude if numerator < 0 else magnitude


def _sector_return_listing(
    fields: list[str], times: tuple[int, int, int], sector: str | None, reported_net: bool,
) -> GrossHeatmapListing:
    basis = "net" if reported_net else "gross"
    width = 22 if reported_net else 21
    if len(fields) not in (width, width + 1) or fields[0] != "L":
        raise ResearchError(f"Invalid {basis} sector listing response.")
    weight, effective, observed = (_whole(field) if field else None for field in fields[1:4])
    if (weight is not None and not 0 <= weight <= 1_000_000
            or (effective is None) != (observed is None)
            or (effective is None and (sector is not None or weight is not None))
            or (effective is not None and not _MIN_UTC_SECOND <= effective <= times[1])
            or (observed is not None and not _MIN_UTC_SECOND <= observed <= times[2])):
        raise ResearchError(f"Invalid {basis} sector classification evidence.")
    contribution = _i128(fields[4]) if fields[4] else None
    if reported_net:
        return NetHeatmapListing(_universe_net_rank_row(fields[5:], times), weight, effective, observed, contribution)
    return GrossHeatmapListing(_universe_rank_row(fields[5:], times), weight, effective, observed, contribution)


def _gross_sector_heatmap_result(
    output: bytes, times: tuple[int, int, int], currency: str,
) -> GrossSectorHeatmap:
    universe, lines = _universe_return_response(output, _GROSS_SECTORS_PROTOCOL, times, currency)
    return _sector_return_snapshot(universe, lines, times, currency)


def _net_sector_heatmap_result(
    output: bytes, times: tuple[int, int, int], currency: str,
) -> NetSectorHeatmap:
    universe, lines = _universe_return_response(output, _NET_SECTORS_PROTOCOL, times, currency)
    return cast(NetSectorHeatmap, _sector_return_snapshot(universe, lines, times, currency, reported_net=True))


def _sector_comparison_result(
    output: bytes, times: tuple[int, ...], currency: str, *, reported_net: bool = False,
) -> GrossSectorHeatmapComparison:
    protocol = _NET_SECTOR_COMPARISON_PROTOCOL if reported_net else _GROSS_SECTOR_COMPARISON_PROTOCOL
    universe, lines = _universe_return_response(output, protocol, times, currency, "C")
    boundaries = [index for index, line in enumerate(lines) if not line]
    if len(boundaries) != 1:
        raise ResearchError("Invalid sector comparison snapshot boundary.")
    split, = boundaries
    baseline, before_at, before_known, after_at, after_known = times
    before = _sector_return_snapshot(universe, lines[:split], (baseline, before_at, before_known),
                                     currency, reported_net=reported_net)
    after = _sector_return_snapshot(universe, lines[split + 1:], (baseline, after_at, after_known),
                                    currency, reported_net=reported_net)
    if reported_net:
        return NetSectorHeatmapComparison(cast(NetSectorHeatmap, before), cast(NetSectorHeatmap, after))
    return GrossSectorHeatmapComparison(before, after)


def _sector_return_snapshot(
    universe: str, lines: list[str], times: tuple[int, int, int], currency: str, *, reported_net: bool = False,
) -> GrossSectorHeatmap:
    group_type = NetSectorGroup if reported_net else GrossSectorGroup
    snapshot_type = NetSectorHeatmap if reported_net else GrossSectorHeatmap
    basis = "net" if reported_net else "gross"
    summary = lines[0].split("\t") if lines else []
    if len(summary) != 9 or summary[0] != "H" or len(lines) > 10001:
        raise ResearchError(f"Invalid {basis} sector heatmap summary or row count.")
    known, covered = map(_whole, summary[1:3])
    contribution = _i128(summary[3]) if summary[3] else None
    breadth = _breadth_counts(summary[4:])
    groups = []
    sector_ids = set()
    group_header = []
    listings = []

    def finish_group() -> None:
        _, label, weight, coverage, weighted, net, *counts = group_header
        group_known, group_covered = map(_whole, (weight, coverage))
        group_breadth = _breadth_counts(counts)
        weighted_return = _i128(weighted) if weighted else None
        group_contribution = _i128(net) if net else None
        observed_known, observed_covered, observed_breadth, numerator = _sector_return_attribution(listings)
        expected_return = _sector_return_percent(numerator, observed_covered) if observed_covered else None
        expected_contribution = _sector_return_percent(numerator, known) if observed_covered and known > 0 else None
        if (not listings or (group_known, group_covered, group_breadth)
                != (observed_known, observed_covered, observed_breadth)
                or (weighted_return, group_contribution) != (expected_return, expected_contribution)):
            raise ResearchError(f"{basis.capitalize()} sector totals do not reconcile with the listings.")
        if sorted(listings, key=lambda item: _universe_rank_order(item.ranking)) != listings:
            raise ResearchError(f"Invalid {basis} sector listing order.")
        groups.append(group_type(label or None, group_known, group_covered, weighted_return,
                                       group_contribution, group_breadth, tuple(listings)))

    for line in lines[1:]:
        fields = line.split("\t")
        if fields[0] == "S":
            if group_header:
                finish_group()
            label = fields[1] if len(fields) == 11 else None
            if (label is None or label in sector_ids or label and (
                    not _SECTOR_LABEL.fullmatch(label) or not any(char.isalnum() for char in label))):
                raise ResearchError(f"Invalid or duplicate {basis} sector record.")
            sector_ids.add(label)
            group_header, listings = fields, []
        elif group_header:
            listings.append(_sector_return_listing(fields, times, group_header[1] or None, reported_net))
        else:
            raise ResearchError(f"{basis.capitalize()} sector result lists a member before its sector.")
    if group_header:
        finish_group()
    if sorted(groups, key=lambda group: (-group.known_weight, group.sector is None, group.sector or "")) != groups:
        raise ResearchError(f"Invalid {basis} sector group order.")

    all_listings = [listing for group in groups for listing in group.listings]
    _validate_universe_ranks(sorted((item.ranking for item in all_listings), key=_universe_rank_order))
    expected_known, expected_covered, expected_breadth, numerator = _sector_return_attribution(all_listings)
    expected_total = _sector_return_percent(numerator, expected_known) if expected_covered else None
    if (known, covered, breadth, contribution) != (expected_known, expected_covered, expected_breadth, expected_total):
        raise ResearchError(f"{basis.capitalize()} sector heatmap totals do not reconcile.")
    for listing in all_listings:
        value = _sector_weighted_delta(listing)
        expected = _sector_return_percent(value, known) if value is not None and known else None
        if listing.contribution != expected:
            raise ResearchError(f"Invalid {basis} sector listing contribution.")
    return snapshot_type(universe, *times, currency, known, covered, contribution, breadth, tuple(groups))


def _breadth_counts(fields: list[str]) -> MarketBreadth:
    if len(fields) != 5:
        raise ResearchError("Missing or invalid market breadth counts.")
    advancing, declining, unchanged, missing = map(_whole, fields[:4])
    net = _whole(fields[4]) if fields[4] else None
    compared = advancing + declining + unchanged
    if (min(advancing, declining, unchanged, missing) < 0 or compared + missing > 5000
            or net != (advancing - declining if compared else None)):
        raise ResearchError("Invalid market breadth counts or net advances.")
    return MarketBreadth(advancing, declining, unchanged, missing, net)


def _screen_report_result(output: bytes) -> ScreenReport:
    universe, lines = _response(output, _SCREEN_REPORT_PROTOCOL)
    breadth = _breadth_counts(lines[0].split("\t") if lines else [])
    rows = _screen_rows(universe, lines[1:])
    total = breadth.advancing + breadth.declining + breadth.unchanged + breadth.missing
    if total != len(rows) or breadth.missing != sum(row.rank is None for row in rows):
        raise ResearchError("Market breadth counts do not reconcile with the screen rows.")
    return ScreenReport(universe, rows, breadth)


def _breadth_series_result(output: bytes, start: int, end: int, interval: int) -> MarketBreadthSeries:
    universe, lines = _response(output, _BREADTH_SERIES_PROTOCOL)
    if not _IDENTITY.fullmatch(universe) or len(lines) > 1000 or len(lines) != (end - start) // interval:
        raise ResearchError("Invalid market breadth series identity or interval count.")
    points = []
    running = 0
    for index, line in enumerate(lines):
        fields = line.split("\t")
        if len(fields) != 8:
            raise ResearchError("Invalid market breadth interval row.")
        baseline, effective = map(_whole, fields[:2])
        if baseline != start + index * interval or effective != baseline + interval:
            raise ResearchError("Market breadth intervals do not match the requested UTC schedule.")
        breadth = _breadth_counts(fields[2:7])
        cumulative = _whole(fields[7]) if fields[7] else None
        if breadth.net_advances is not None:
            running += breadth.net_advances
        if cumulative != (running if breadth.net_advances is not None else None):
            raise ResearchError("Market breadth cumulative advances do not reconcile.")
        points.append(MarketBreadthPoint(baseline, effective, breadth, cumulative))
    return MarketBreadthSeries(universe, tuple(points))


def _screen_wire(
    membership_csv: str, prices_csv: str, times: tuple[str, str, str], protocol: str, *options: str,
) -> bytes:
    if any(not isinstance(timestamp, str) or not _UTC.fullmatch(timestamp) for timestamp in times):
        raise ValueError("Screen times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.")
    membership = membership_csv.encode("utf-8")
    prices = prices_csv.encode("utf-8")
    if len(membership) > 1024 * 1024 or len(prices) > 2 * 1024 * 1024:
        raise ValueError("Membership and prices CSV exceed the screen input limits.")
    header = "\t".join((protocol, "1", str(len(membership)), *times, *options)).encode("ascii") + b"\n"
    return header + membership + prices


def _universe_return_wire(
    protocol: str, times: tuple[str, ...], currency: str, texts: tuple,
) -> tuple[bytes, tuple[int, ...]]:
    if any(not isinstance(value, str) or not _UTC.fullmatch(value) for value in times):
        raise ValueError("Screen times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.")
    seconds = tuple(_epoch_second(datetime.fromisoformat(value[:-1])) for value in times)
    if not isinstance(currency, str) or not _CURRENCY.fullmatch(currency):
        raise ValueError("Provide a three-letter uppercase quote currency.")
    if any(not isinstance(text, str) for text in texts):
        raise ValueError("Provide membership, prices, calendar and optional sector and corporate reports as CSV text.")
    csvs = tuple(text.encode("utf-8") for text in texts)
    rank_protocols = (_UNIVERSE_TOTAL_RETURN_PROTOCOL, _UNIVERSE_NET_TOTAL_RETURN_PROTOCOL,
                      _GROSS_RANK_COMPARISON_PROTOCOL, _NET_RANK_COMPARISON_PROTOCOL)
    limits = (1, 2, 1, 1, 1) if protocol in rank_protocols else (1, 1, 2, 1, 1, 1)
    if any(len(data) > limit * 1024 * 1024 for data, limit in zip(csvs, limits)):
        raise ValueError("Universe total-return CSVs exceed the input limits.")
    header = "\t".join((protocol, "1", *(str(len(data)) for data in csvs), *times, currency)).encode("ascii")
    return b"\n".join((header, b"".join(csvs))), seconds


def _sector_wire(
    membership_csv: str, prices_csv: str, sectors_csv: str, times: tuple[str, ...], protocol: str,
) -> bytes:
    if any(not isinstance(timestamp, str) or not _UTC.fullmatch(timestamp) for timestamp in times):
        raise ValueError("Sector times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.")
    membership, prices, sectors = (text.encode("utf-8") for text in (membership_csv, prices_csv, sectors_csv))
    if len(membership) > 1024 * 1024 or len(prices) > 2 * 1024 * 1024 or len(sectors) > 1024 * 1024:
        raise ValueError("Membership, price or sector CSV exceeds its input limit.")
    header = "\t".join((protocol, "1", str(len(membership)), str(len(prices)), *times))
    return header.encode("ascii") + b"\n" + membership + prices + sectors


def _sector_snapshot(universe: str, lines: list[str], effective: int, known: int) -> SectorHeatmap:
    header = lines[0].split("\t") if lines else []
    if not _IDENTITY.fullmatch(universe) or len(header) != 9 or header[0] != "H":
        raise ResearchError("Invalid sector heatmap summary.")
    total_known, total_covered = map(_whole, header[1:3])
    total_contribution = _i128(header[3]) if header[3] else None
    breadth = _breadth_counts(header[4:])
    groups = []
    sectors: set[str | None] = set()
    identities: set[str] = set()
    ranks: set[int] = set()
    position = 1
    while position < len(lines):
        fields = lines[position].split("\t")
        if len(fields) != 11 or fields[0] != "S":
            raise ResearchError("Invalid sector heatmap group.")
        _, label, group_known, group_covered, weighted, contribution, *counts = fields
        sector = label or None
        if (sector in sectors or (sector is not None and
                (not _SECTOR_LABEL.fullmatch(sector) or not any(char.isalnum() for char in sector)))):
            raise ResearchError("Invalid or repeated sector label.")
        sectors.add(sector)
        group_breadth = _breadth_counts(counts)
        group_known, group_covered = _whole(group_known), _whole(group_covered)
        listings = []
        position += 1
        while position < len(lines) and lines[position].startswith("L\t"):
            listing = _sector_listing(lines[position], sector, effective, known)
            if listing.listing_id in identities or (listing.rank is not None and listing.rank in ranks):
                raise ResearchError("Repeated listing or rank in the sector heatmap.")
            identities.add(listing.listing_id)
            if listing.rank is not None:
                ranks.add(listing.rank)
            listings.append(listing)
            position += 1
        missing = sum(listing.rank is None for listing in listings)
        comparable = group_breadth.advancing + group_breadth.declining + group_breadth.unchanged
        if (not listings or missing != group_breadth.missing or comparable + missing != len(listings)
                or group_known != sum(listing.weight or 0 for listing in listings)
                or group_covered != sum(listing.weight or 0 for listing in listings if listing.rank is not None)):
            raise ResearchError("Sector breadth or weights do not reconcile with listing evidence.")
        groups.append(SectorHeatmapGroup(
            sector, group_known, group_covered, _i128(weighted) if weighted else None,
            _i128(contribution) if contribution else None, group_breadth, tuple(listings),
        ))
    counts = ("advancing", "declining", "unchanged", "missing")
    if (total_known != sum(group.known_weight for group in groups)
            or total_covered != sum(group.covered_weight for group in groups)
            or any(sum(getattr(group.breadth, name) for group in groups) != getattr(breadth, name) for name in counts)
            or ranks != set(range(1, len(ranks) + 1))):
        raise ResearchError("Universe breadth, weights or ranks do not reconcile with sectors.")
    return SectorHeatmap(universe, total_known, total_covered, total_contribution, breadth, tuple(groups))


def _sector_listing(line: str, sector: str | None, effective: int, known: int) -> SectorHeatmapListing:
    fields = line.split("\t")
    if len(fields) != 9:
        raise ResearchError("Invalid sector listing evidence.")
    _, listing, instrument, rank, change, weight, classified, observed, contribution = fields
    if not _IDENTITY.fullmatch(listing) or not _INSTRUMENT.fullmatch(instrument):
        raise ResearchError("Invalid sector listing identity.")
    rank = _whole(rank) if rank else None
    price_return = _i128(change) if change else None
    weight = _whole(weight) if weight else None
    at, seen = (_whole(value) if value else None for value in (classified, observed))
    if ((rank is None) != (price_return is None) or (rank is not None and not 1 <= rank <= 5000)
            or (weight is not None and not 0 <= weight <= 1_000_000)
            or (at is None) != (seen is None)
            or (at is None and (sector is not None or weight is not None))
            or (at is not None and not _MIN_UTC_SECOND <= at <= effective)
            or (seen is not None and not _MIN_UTC_SECOND <= seen <= known)):
        raise ResearchError("Sector listing evidence falls outside its cutoff or value range.")
    return SectorHeatmapListing(
        listing, instrument, rank, price_return, weight, at, seen, _i128(contribution) if contribution else None,
    )


@dataclass(frozen=True)
class ScreenComparisonLeg:
    status: str | None
    change_id: str | None
    effective_at: int | None
    observed_at: int | None
    rank: int | None
    return_units: int | None
    baseline: ScreenPrice | None
    current: ScreenPrice | None
    baseline_withdrawn_at: int | None = None
    current_withdrawn_at: int | None = None


@dataclass(frozen=True)
class ScreenComparisonRow:
    listing_id: str
    instrument: str
    before: ScreenComparisonLeg
    after: ScreenComparisonLeg
    rank_move: int | None


@dataclass(frozen=True)
class ScreenComparison:
    universe: str
    rows: tuple[ScreenComparisonRow, ...]


@dataclass(frozen=True)
class UniverseReturnComparisonLeg:
    state: str | None
    change_id: str | None
    effective_at: int | None
    observed_at: int | None
    ranking: UniverseTotalReturnRow | None


@dataclass(frozen=True)
class UniverseReturnComparisonRow:
    listing_id: str
    instrument: str
    before: UniverseReturnComparisonLeg
    after: UniverseReturnComparisonLeg
    rank_move: int | None
    return_change_ticks: int | None


@dataclass(frozen=True)
class UniverseReturnComparison:
    universe: str
    baseline_at: int
    before_effective_at: int
    before_known_at: int
    after_effective_at: int
    after_known_at: int
    currency: str
    rows: tuple[UniverseReturnComparisonRow, ...]


def _comparison_membership(field: str) -> tuple[str | None, str | None, int | None, int | None]:
    if not field:
        return None, None, None, None
    parts = field.split(",")
    states = {"0": "member", "1": "removed", "2": "delisted"}
    if len(parts) != 4 or not _IDENTITY.fullmatch(parts[1]) or parts[0] not in states:
        raise ResearchError("Invalid membership evidence in rank comparison.")
    return states[parts[0]], parts[1], _whole(parts[2]), _whole(parts[3])


def _linked_rank_comparison_result(
    output: bytes, times: tuple[int, ...], currency: str, *, net: bool,
) -> UniverseReturnComparison:
    protocol = _NET_RANK_COMPARISON_PROTOCOL if net else _GROSS_RANK_COMPARISON_PROTOCOL
    universe, lines = _response(output, protocol)
    expected = ["C", *(str(time) for time in times), currency]
    if (not _IDENTITY.fullmatch(universe) or not lines or lines[0].split("\t") != expected
            or (len(lines) - 1) % 3 or len(lines) - 1 > 3 * 5000):
        raise ResearchError("Invalid linked rank comparison cutoffs or framing.")
    rows = []
    decode_rank = _universe_net_rank_row if net else _universe_rank_row

    for index in range(1, len(lines), 3):
        row = lines[index].split("\t")
        if (len(row) != 5 or row[0] != "R" or not _IDENTITY.fullmatch(row[1])
                or not _INSTRUMENT.fullmatch(row[2]) or (rows and rows[-1].listing_id >= row[1])):
            raise ResearchError("Invalid linked rank comparison row or order.")
        legs = []
        for line, (effective, known) in zip(lines[index + 1:index + 3], (times[1:3], times[3:5])):
            change, *fields = line.split("\t")
            state, change_id, at, seen = _comparison_membership(change)
            ranking = decode_rank(fields, (times[0], effective, known)) if fields else None
            if ((state == "member") != (ranking is not None)
                    or (state is not None and not (_MIN_UTC_SECOND <= at <= effective
                                                  and _MIN_UTC_SECOND <= seen <= known))
                    or (ranking and (ranking.listing_id, ranking.instrument, ranking.membership_change_id,
                                    ranking.membership_effective_at, ranking.membership_observed_at)
                        != (row[1], row[2], change_id, at, seen))):
                raise ResearchError("Inconsistent linked rank membership or cutoff evidence.")
            legs.append(UniverseReturnComparisonLeg(state, change_id, at, seen, ranking))
        before, after = legs
        starts, ends = before.ranking, after.ranking
        rank_move = _whole(row[3]) if row[3] else None
        change_ticks = _i128(row[4]) if row[4] else None
        expected_move = (starts.rank - ends.rank
                         if starts and ends and starts.rank is not None and ends.rank is not None else None)
        expected_change = (ends.window.percent_ticks - starts.window.percent_ticks
                           if starts and ends and starts.window and ends.window else None)
        if (starts is None and ends is None) or (rank_move, change_ticks) != (expected_move, expected_change):
            raise ResearchError("Inconsistent linked rank comparison movement.")
        rows.append(UniverseReturnComparisonRow(row[1], row[2], before, after, rank_move, change_ticks))
    return UniverseReturnComparison(universe, *times, currency, tuple(rows))


def _rank_comparison_result(output: bytes) -> ScreenComparison:
    universe, lines = _response(output, "marketweft-rank-comparison")
    if not _IDENTITY.fullmatch(universe) or len(lines) > 5000:
        raise ResearchError("Invalid universe identity or row limit in rank comparison response.")

    def close(field: str) -> ScreenPrice | None:
        parts = field.split(",") if field else ["", ""]
        if len(parts) != 2:
            raise ResearchError("Invalid price evidence in rank comparison.")
        return _price(*parts)

    def decode_leg(fields: list[str], withdrawals: list[str]) -> ScreenComparisonLeg:
        membership, rank, units, baseline, current = fields
        status, change, effective, observed = _comparison_membership(membership)
        first, last = close(baseline), close(current)
        if (bool(rank) != bool(units) or (units and not _WIDE.fullmatch(units))
                or bool(rank) != (status == "member" and first is not None and last is not None)
                or (status != "member" and (first is not None or last is not None or any(withdrawals)))):
            raise ResearchError("Inconsistent rank or close in rank comparison.")
        rank_value = _whole(rank) if rank else None
        units_value = int(units) if units else None
        if (rank_value is not None and not 1 <= rank_value <= 5000
                or units_value is not None and not -(1 << 127) <= units_value < (1 << 127)):
            raise ResearchError("Rank or return exceeds the rank comparison range.")
        return ScreenComparisonLeg(status, change, effective, observed, rank_value, units_value, first, last,
                                   _close_withdrawal(first, withdrawals[0]), _close_withdrawal(last, withdrawals[1]))

    rows = []
    for line in lines:
        fields = line.split("\t")
        if (len(fields) not in (13, 17) or not _IDENTITY.fullmatch(fields[0])
                or (len(fields) == 17 and not any(fields[13:]))):
            raise ResearchError("Invalid row in rank comparison.")
        withdrawals = fields[13:] or [""] * 4
        before, after = decode_leg(fields[2:7], withdrawals[:2]), decode_leg(fields[7:12], withdrawals[2:])
        delta = _whole(fields[12]) if fields[12] else None
        expected = None if before.rank is None or after.rank is None else before.rank - after.rank
        if delta != expected or (before.status != "member" and after.status != "member"):
            raise ResearchError("Inconsistent membership or movement in rank comparison.")
        if rows and fields[0] <= rows[-1].listing_id:
            raise ResearchError("Rank comparison rows are out of listing ID order.")
        rows.append(ScreenComparisonRow(fields[0], fields[1], before, after, delta))
    return ScreenComparison(universe, tuple(rows))


def _financial_amount(text: str) -> int:
    if not _WIDE.fullmatch(text):
        raise ResearchError("Invalid fixed-point amount in financial response.")
    value = int(text)
    if not -(1 << 127) <= value < (1 << 127):
        raise ResearchError("Invalid fixed-point amount in financial response.")
    return value


def _financial_filing(fields: list[str]) -> FinancialFiling:
    if len(fields) != 10:
        raise ResearchError("Invalid filing row in financial response.")
    source, start, end, published, observed, currency, *amounts = fields
    if not _IDENTITY.fullmatch(source) or not _CURRENCY.fullmatch(currency):
        raise ResearchError("Invalid filing identity or currency in financial response.")
    return FinancialFiling(source, _whole(start), _whole(end), _whole(published), _whole(observed),
                           currency, *(_financial_amount(value) if value else None for value in amounts))


def _financial_market_cap(fields: list[str]) -> FinancialMarketCap:
    source, at, observed, currency, amount = fields
    ticks = _financial_amount(amount)
    if not _IDENTITY.fullmatch(source) or not _CURRENCY.fullmatch(currency) or ticks <= 0:
        raise ResearchError("Invalid capitalization row in financial response.")
    return FinancialMarketCap(source, _whole(at), _whole(observed), currency, ticks)


def _financial_multiple(fields: list[str]) -> FinancialMultiple | None:
    if len(fields) == 2 and fields[0] == "value":
        return FinancialMultiple("value", _financial_amount(fields[1]))
    if len(fields) == 1:
        kind, = fields
        if kind == "missing-quarters":
            return None
        if kind in {"missing-filing", "missing-cap", "currency",
                    "missing-denominator", "nonpositive-denominator"}:
            return FinancialMultiple(kind)
    raise ResearchError("Invalid multiple row in financial response.")


def _financial_trailing(fields: list[str]) -> FinancialTrailing:
    if len(fields) == 1 and fields[0] in {"insufficient-quarters", "noncontiguous", "currency"}:
        return FinancialTrailing(fields[0])
    if len(fields) == 5 and fields[0] == "available" and _CURRENCY.fullmatch(fields[1]):
        kind, currency, *amounts = fields
        return FinancialTrailing(kind, currency,
                                 *(_financial_amount(value) if value else None for value in amounts))
    raise ResearchError("Invalid trailing coverage row in financial response.")


_VALUATION_METRICS = ("price-earnings", "price-sales", "price-book")
_VALUATION_BASES = ("annual", "trailing")
_VALUATION_STATUSES = ("complete", "missing-issuer", "missing-filing", "missing-cap", "currency",
                       "missing-denominator", "nonpositive-denominator", "insufficient-quarters", "noncontiguous-quarters")


def _universe_valuation_result(
    output: bytes, effective: int, known: int, metric: str, basis: str,
) -> UniverseValuationReport:
    universe, lines = _response(output, "marketweft-universe-valuation")
    return _valuation_rows(universe, lines, effective, known, metric, basis)


def _valuation_rows(
    universe: str, lines: list[str], effective: int, known: int, metric: str, basis: str,
) -> UniverseValuationReport:
    if (not _IDENTITY.fullmatch(universe) or not lines or len(lines) > 25001
            or lines[0].split("\t") != ["H", str(effective), str(known), metric, basis]):
        raise ResearchError("Invalid universe valuation response or cutoffs.")
    index = 1
    rows = []
    seen = set()
    prior_ratio = prior_rank = None
    prior_unranked = ""
    while index < len(lines):
        fields = lines[index].split("\t")
        index += 1
        if len(fields) != 19 or fields[0] != "R":
            raise ResearchError("Invalid universe valuation row.")
        (_, listing, instrument, change, member_at, member_seen, issuer, link_at, link_seen,
         place, status, multiple, denominator, *tail) = fields
        at, observed, count = _whole(member_at), _whole(member_seen), _whole(tail[5])
        max_filings = 1 if basis == "annual" or metric == "price-book" else 4
        if (len(rows) >= 5000 or not _IDENTITY.fullmatch(listing) or listing in seen
                or not _IDENTITY.fullmatch(change) or not _INSTRUMENT.fullmatch(instrument)
                or not (_MIN_UTC_SECOND <= at <= effective and _MIN_UTC_SECOND <= observed <= known)
                or status not in _VALUATION_STATUSES or not 0 <= count <= max_filings or index + count > len(lines)
                or bool(link_at) != bool(link_seen) or (issuer and (not link_at or not _IDENTITY.fullmatch(issuer)))):
            raise ResearchError("Invalid universe valuation identity, evidence or cutoff.")
        seen.add(listing)
        link = ValuationIssuerLink(issuer or None, _whole(link_at), _whole(link_seen)) if link_at else None
        if link is not None and not (_MIN_UTC_SECOND <= link.effective_at <= effective
                                     and _MIN_UTC_SECOND <= link.observed_at <= known):
            raise ResearchError("Issuer link lies outside its cutoffs.")
        cap = _financial_market_cap(tail[:5]) if tail[0] else None
        if (cap is not None and (cap.at != effective or not effective <= cap.observed_at <= known)
                or cap is None and any(tail[:5])):
            raise ResearchError("Capitalization lies outside its cutoffs.")
        filings = []
        for line in lines[index:index + count]:
            tag, *filing_fields = line.split("\t")
            filing = _financial_filing(filing_fields)
            if (tag != "F" or filing.fiscal_end + 86400 > effective
                    or not filing.fiscal_end < filing.published_at <= filing.observed_at <= known
                    or (filings and filing.fiscal_end <= filings[-1].fiscal_end)):
                raise ResearchError("Unexpected universe valuation filing evidence.")
            filings.append(filing)
        index += count
        rank = _whole(place) if place else None
        value = _financial_amount(multiple) if multiple else None
        amount = _financial_amount(denominator) if denominator else None
        if status == "complete":
            if (rank is None or value is None or cap is None or amount is None or amount <= 0
                    or not filings or not issuer or prior_unranked or any(f.currency != cap.currency for f in filings)):
                raise ResearchError("Incomplete ranked valuation evidence.")
            rounded, remainder = divmod(cap.ticks * 1000000, amount)
            if value != rounded + (2 * remainder >= amount):
                raise ResearchError("Valuation multiple does not match its evidence.")
            ratio = (cap.ticks, amount)
            expected = len(rows) + 1
            if prior_ratio is not None:
                left, right = prior_ratio[0] * ratio[1], ratio[0] * prior_ratio[1]
                if left > right or (left == right and rows[-1].listing_id >= listing):
                    raise ResearchError("Valuation rows are out of rank order.")
                if left == right:
                    expected = prior_rank
            if rank != expected:
                raise ResearchError("Unexpected valuation competition rank.")
            prior_ratio, prior_rank = ratio, rank
        elif (rank is not None or value is not None or prior_unranked >= listing
              or (status == "missing-issuer") != (not issuer)
              or not issuer and (cap is not None or filings or amount is not None)):
            raise ResearchError("Inconsistent unranked valuation evidence.")
        else:
            prior_unranked = listing
        rows.append(UniverseValuationRow(listing, instrument, change, at, observed, link, rank, status,
                                         value, amount, cap, tuple(filings)))
    return UniverseValuationReport(universe, effective, known, metric, basis, tuple(rows))


def _valuation_wire(protocol: str, sources: tuple[str, ...], times: tuple[str, str], metric: str, basis: str):
    if metric not in _VALUATION_METRICS or basis not in _VALUATION_BASES:
        raise ValueError("Choose a supported valuation metric and basis.")
    if any(not isinstance(at, str) or not _UTC.fullmatch(at) for at in times):
        raise ValueError("Use exact UTC valuation and knowledge cutoffs.")
    seconds = tuple(_epoch_second(datetime.fromisoformat(at[:-1])) for at in times)
    if any(not isinstance(source, str) for source in sources):
        raise ValueError("Provide valuation sources as CSV text.")
    csvs = tuple(source.encode("utf-8") for source in sources)
    if any(len(source) > _MAX_FINANCIAL_CSV for source in csvs):
        raise ValueError("Each valuation CSV accepts at most 1 MiB.")
    header = "\t".join((protocol, "1", *(str(len(source)) for source in csvs), *times, metric, basis)).encode("ascii")
    return header + b"\n" + b"".join(csvs), seconds


def _sector_valuation_result(
    raw: bytes, effective: int, known: int, metric: str, basis: str,
) -> SectorValuationReport:
    universe, lines = _response(raw, "marketweft-sector-valuation")
    if not lines or len(lines) > 35001:
        raise ResearchError("Invalid sector valuation response length.")
    summaries = {}
    valuation_lines = [lines[0]]
    classifications = []
    index = 1
    while index < len(lines) and lines[index].startswith("G\t"):
        fields = lines[index].split("\t")
        if len(fields) != 5:
            raise ResearchError("Invalid sector valuation group.")
        _, name, members, covered, median = fields
        member_count, covered_count = _whole(members), _whole(covered)
        sector = name or None
        if (sector in summaries or not 0 <= covered_count <= member_count <= 5000 or member_count == 0
                or sector and not re.fullmatch(r"[A-Za-z0-9 ._\-/&]{1,40}", sector)
                or bool(median) != bool(sector and covered_count)):
            raise ResearchError("Invalid sector valuation totals or name.")
        summaries[sector] = (member_count, covered_count, _financial_amount(median) if median else None)
        index += 1
    expected_sectors = sorted(summaries, key=lambda name: (name is None, name or ""))
    if list(summaries) != expected_sectors:
        raise ResearchError("Unexpected sector valuation group order.")
    while index < len(lines):
        fields = lines[index].split("\t")
        if len(fields) != 5 or fields[0] != "S" or index + 1 >= len(lines):
            raise ResearchError("Invalid sector valuation classification.")
        _, name, place, effective_at, observed_at = fields
        sector = name or None
        rank = _whole(place) if place else None
        classified = _whole(effective_at) if effective_at else None
        observed = _whole(observed_at) if observed_at else None
        if (sector not in summaries or (classified is None) != (observed is None)
                or sector is not None and classified is None
                or classified is not None and not (_MIN_UTC_SECOND <= classified <= effective
                                                    and _MIN_UTC_SECOND <= observed <= known)
                or sector is None and rank is not None):
            raise ResearchError("Sector classification lies outside its cutoff or group.")
        ranked = lines[index + 1].split("\t")
        if len(ranked) != 19 or ranked[0] != "R":
            raise ResearchError("Missing underlying sector valuation ranking.")
        count = _whole(ranked[18])
        if not 0 <= count <= 4 or index + 2 + count > len(lines):
            raise ResearchError("Invalid sector valuation filing count.")
        classifications.append((sector, rank, classified, observed))
        valuation_lines.extend(lines[index + 1:index + 2 + count])
        index += count + 2
    report = _valuation_rows(universe, valuation_lines, effective, known, metric, basis)
    listings = {name: [] for name in summaries}
    for ranking, (sector, rank, classified, observed) in zip(report.rows, classifications):
        listings[sector].append(SectorValuationListing(ranking, rank, classified, observed))
    groups = []
    for sector, (member_count, covered_count, median) in summaries.items():
        members = listings[sector]
        ranked = [item for item in members if item.ranking.rank is not None]
        if len(members) != member_count or len(ranked) != covered_count:
            raise ResearchError("Sector valuation coverage does not match the listing rows.")
        if sector is not None:
            prior = peer_rank = None
            for position, listing in enumerate(ranked, 1):
                if listing.ranking.rank != prior:
                    prior, peer_rank = listing.ranking.rank, position
                if listing.sector_rank != peer_rank:
                    raise ResearchError("Unexpected sector competition rank.")
            if any(item.sector_rank is not None for item in members[covered_count:]):
                raise ResearchError("An unvalued member received a sector rank.")
            if ranked and median != _sector_median_ticks(ranked):
                raise ResearchError("Sector median does not match exact constituent valuations.")
        groups.append(SectorValuationGroup(sector, member_count, covered_count, median, tuple(members)))
    return SectorValuationReport(universe, effective, known, metric, basis, len(report.rows),
                                 sum(group.covered_count for group in groups), tuple(groups))


def _sector_median_ticks(ranked: list[SectorValuationListing]) -> int:
    middle = len(ranked) // 2
    right = ranked[middle].ranking
    if len(ranked) % 2:
        return right.multiple_ticks
    left = ranked[middle - 1].ranking
    numerator = (left.market_cap.ticks * right.denominator_ticks
                 + right.market_cap.ticks * left.denominator_ticks) * 1000000
    denominator = 2 * left.denominator_ticks * right.denominator_ticks
    whole, rest = divmod(numerator, denominator)
    return whole + (2 * rest >= denominator)


def _financial_result(output: bytes, requested_issuer: str) -> FinancialSnapshot:
    issuer, lines = _response(output, "marketweft-financial")
    if issuer != requested_issuer or len(lines) > 13:
        raise ResearchError("Unexpected issuer or row count in financial response.")
    filing = market_cap = trailing = None
    quarters: list[FinancialFiling] = []
    annual_multiples: list[FinancialMultiple | None] = []
    quarter_multiples: list[FinancialMultiple | None] = []
    for line in lines:
        tag, *fields = line.split("\t")
        if tag == "F" and filing is None:
            filing = _financial_filing(fields)
        elif tag == "Q" and len(quarters) < 4:
            quarter = _financial_filing(fields)
            if quarters and quarter.fiscal_end <= quarters[-1].fiscal_end:
                raise ResearchError("Quarter rows are not in fiscal order.")
            quarters.append(quarter)
        elif tag == "C" and len(fields) == 5 and market_cap is None:
            market_cap = _financial_market_cap(fields)
        elif tag == "T" and trailing is None:
            trailing = _financial_trailing(fields)
        elif tag == "R" and len(annual_multiples) < 3:
            annual_multiples.append(_financial_multiple(fields))
        elif tag == "U" and len(quarter_multiples) < 3:
            quarter_multiples.append(_financial_multiple(fields))
        else:
            raise ResearchError("Unexpected or repeated row in financial response.")
    if (trailing is None or len(annual_multiples) != 3 or any(item is None for item in annual_multiples)
            or len(quarter_multiples) != 3 or quarter_multiples[2] is None):
        raise ResearchError("Incomplete financial response.")
    complete = trailing.kind == "available"
    if ((len(quarters) < 4) != (trailing.kind == "insufficient-quarters")
            or any((item is not None) != complete for item in quarter_multiples[:2])):
        raise ResearchError("Inconsistent trailing coverage in financial response.")
    return FinancialSnapshot(issuer, filing, market_cap, FinancialMultiples(*annual_multiples),
                             tuple(quarters), trailing, FinancialMultiples(*quarter_multiples))


def _option_analytics(status: str, fields: list[str]) -> OptionChainAnalytics | None:
    if status in _OPTION_STATUSES and not fields:
        return None
    if status != "ok" or len(fields) != 7:
        raise ResearchError("Invalid model status or analytics in option response.")
    try:
        values = [float(value) for value in fields]
    except ValueError as exc:
        raise ResearchError("Invalid option analytics in research response.") from exc
    if any(not math.isfinite(value) for value in values):
        raise ResearchError("Nonfinite option analytics in research response.")
    return OptionChainAnalytics(*values)


def _option_snapshot(output: bytes) -> OptionChainSnapshot:
    identity, lines = _response(output, "marketweft-options")
    instrument, separator, currency = identity.partition(",")
    if not separator or not _INSTRUMENT.fullmatch(instrument) or not _CURRENCY.fullmatch(currency):
        raise ResearchError("Invalid option underlying identity in research response.")
    if len(lines) > _MAX_OPTION_ROWS + 1:
        raise ResearchError("Too many rows in option snapshot response.")
    underlying = None
    options: list[OptionChainQuote] = []
    ids: set[str] = set()
    for line in lines:
        tag, *fields = line.split("\t")
        if tag == "U" and len(fields) == 5 and underlying is None and not options:
            underlying = OptionUnderlyingQuote(*(_whole(field) for field in fields))
            continue
        if tag != "Q" or len(fields) not in {10, 17}:
            raise ResearchError("Invalid option quote row in research response.")
        contract, expiration, strike, side, at, observed, bid, ask, status, *model, style = fields
        if (not _IDENTITY.fullmatch(contract) or contract in ids or side not in {"call", "put"}
                or style not in {"american", "european"}):
            raise ResearchError("Invalid or repeated option contract in research response.")
        ids.add(contract)
        options.append(OptionChainQuote(
            contract, _whole(expiration), _whole(strike), side, style, _whole(at), _whole(observed),
            _whole(bid) if bid else None, _whole(ask) if ask else None, status,
            _option_analytics(status, model),
        ))
    return OptionChainSnapshot(instrument, currency, underlying, tuple(options))


def _option_inputs(
    underlying_csv: str, quotes_csv: str, effective_at: str, known_at: str, max_age: int,
) -> tuple[bytes, bytes]:
    times = (effective_at, known_at)
    if any(not isinstance(timestamp, str) or not _UTC.fullmatch(timestamp) for timestamp in times):
        raise ValueError("Options times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.")
    if type(max_age) is not int or not 0 <= max_age <= 0xFFFFFFFF:
        raise ValueError("Use a whole maximum quote age from 0 to 4,294,967,295 seconds.")
    underlying, quotes = underlying_csv.encode("utf-8"), quotes_csv.encode("utf-8")
    if max(len(underlying), len(quotes)) > _MAX_OPTION_CSV:
        raise ValueError("Each option input CSV must fit within 2 MiB.")
    return underlying, quotes


def _american_option_valuation(output: bytes, requested_contract: str) -> AmericanOptionValuation:
    identity, lines = _response(output, "marketweft-american-option")
    contract, separator, currency = identity.partition(",")
    if not separator or contract != requested_contract or not _CURRENCY.fullmatch(currency):
        raise ResearchError("Invalid identity in American option response.")
    if not lines or len(lines) > 1001:
        raise ResearchError("Invalid row count in American option response.")
    status, *values = lines[0].split("\t")
    if status in _OPTION_STATUSES | {"missing-contract", "european-contract"} and not values and len(lines) == 1:
        return AmericanOptionValuation(contract, currency, status, None, None, ())
    if status != "value" or len(values) != 2:
        raise ResearchError("Invalid status in American option response.")
    try:
        price, volatility = map(float, values)
    except ValueError as exc:
        raise ResearchError("Invalid model values in American option response.") from exc
    if not math.isfinite(price) or price < 0 or not 0 <= volatility <= 10:
        raise ResearchError("Invalid model values in American option response.")
    reports = []
    ids = set()
    for line in lines[1:]:
        fields = line.split("\t")
        if len(fields) != 8:
            raise ResearchError("Invalid dividend report in American option response.")
        tag, identifier, announced, ex_at, pay_at, observed, unit, amount = fields
        ticks = _whole(amount)
        if (tag != "D" or not _IDENTITY.fullmatch(identifier) or identifier in ids
                or unit != currency or ticks <= 0):
            raise ResearchError("Invalid dividend report in American option response.")
        ids.add(identifier)
        reports.append(OptionCashDividend(identifier, _whole(announced), _whole(ex_at), _whole(pay_at),
                                          _whole(observed), unit, ticks))
    return AmericanOptionValuation(contract, currency, status, price, volatility, tuple(reports))


class ResearchEngine:
    """Run read-only analytics using a caller-selected native executable."""

    def __init__(self, executable: str | Path, *, timeout: float = 15.0):
        if not math.isfinite(timeout) or timeout <= 0:
            raise ValueError("Use a positive finite research timeout.")
        self._executable = Path(executable).expanduser().resolve(strict=True)
        if not self._executable.is_file():
            raise ValueError("Supply the MarketWeft research executable.")
        self._timeout = timeout

    def evaluate_formula(
        self,
        formula: str,
        csv: str,
        *,
        observed_through: int | None = None,
        functions: Sequence[FormulaFunction] = (),
    ) -> FormulaResult:
        """Return exact ticks or missing values along an observed OHLCV prefix."""
        if observed_through is not None and (
            type(observed_through) is not int or not _MIN_I64 <= observed_through <= _MAX_I64
        ):
            raise ValueError("Use a whole signed UTC second for the observed cutoff.")
        source = formula.encode("utf-8")
        history = csv.encode("utf-8")
        if len(source) > _MAX_SOURCE:
            raise ValueError("Formula exceeds 2,048 source bytes.")
        if len(history) > _MAX_CSV:
            raise ValueError("CSV exceeds 8 MiB.")
        library = _definitions(functions)
        cutoff = "" if observed_through is None else str(observed_through)
        header = f"marketweft-research\t1\t{len(source)}\t{len(library)}\t{cutoff}\n".encode("ascii")
        return _result(self._invoke(header + source + library + history))

    def evaluate_scalar_plugin(self, module: bytes, ticks: int) -> int:
        """Run a binary Wasm module on one signed millionth value."""
        _validate_scalar_module(module)
        if type(ticks) is not int or not _MIN_I64 <= ticks <= _MAX_I64:
            raise ValueError("Scalar plugin input must fit a signed 64-bit integer.")
        header = f"marketweft-scalar-plugin\t1\t{ticks}\n".encode("ascii")
        value, rows = _response(self._invoke(header + module, "scalar-plugin"), "marketweft-scalar-plugin")
        if rows:
            raise ResearchError("Unexpected rows in the scalar plugin response.")
        return _whole(value)

    def evaluate_scalar_plugin_series(
        self, module: bytes, csv: str, *, from_second: int, through_second: int,
    ) -> tuple[ScalarPluginPoint, ...]:
        """Evaluate observed closes independently in an inclusive UTC range."""
        _validate_scalar_module(module)
        if any(type(value) is not int or not _MIN_I64 <= value <= _MAX_I64
               for value in (from_second, through_second)) or from_second > through_second:
            raise ValueError("Use an ordered UTC range in whole seconds for scalar plugin closes.")
        history = csv.encode("utf-8")
        if len(history) > _MAX_CSV:
            raise ValueError("CSV exceeds 8 MiB.")
        protocol = "marketweft-scalar-series"
        header = f"{protocol}\t1\t{len(module)}\t{from_second}\t{through_second}\n".encode("ascii")
        output = self._invoke(header + module + history, "scalar-plugin-series")
        count, rows = _response(output, protocol)
        if _whole(count) != len(rows) or len(rows) > _MAX_SCALAR_SERIES:
            raise ResearchError("Invalid scalar plugin series row count.")
        points = []
        for row in rows:
            fields = row.split("\t")
            if len(fields) != 3:
                raise ResearchError("Invalid scalar plugin series row.")
            point = ScalarPluginPoint(*map(_whole, fields))
            if (not from_second <= point.time <= through_second
                    or (points and point.time <= points[-1].time)):
                raise ResearchError("Scalar plugin series rows must be ordered within the requested UTC range.")
            points.append(point)
        return tuple(points)

    def replay_candle_patterns(
        self, calendar_csv: str, history_csv: str, *, interval_seconds: int, known_at: str,
        selection: str = "classic",
    ) -> CandlePatternScan:
        """Scan completed candles and return their original context indexes and UTC evidence."""
        if not isinstance(selection, str) or selection not in _CANDLE_CONTEXT:
            raise ValueError("Choose classic, range or long-shadow patterns.")
        if type(interval_seconds) is not int or not 1 <= interval_seconds <= 0xffffffff:
            raise ValueError("Use a positive whole bar interval in seconds.")
        if not isinstance(known_at, str) or not _UTC.fullmatch(known_at):
            raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
        try:
            known = _epoch_second(datetime.fromisoformat(known_at[:-1]))
        except ValueError as exc:
            raise ValueError("Use a valid UTC observation cutoff.") from exc
        calendar, history = calendar_csv.encode("utf-8"), history_csv.encode("utf-8")
        if len(calendar) > _MAX_SESSION_CALENDAR_BYTES or len(history) > _MAX_CSV:
            raise ValueError("Use a session calendar up to 1 MiB and OHLCV history up to 8 MiB.")
        header = (
            f"{_CANDLE_PATTERN_PROTOCOL}\t1\t{selection}\t{interval_seconds}\t{known_at}\t{len(calendar)}\n"
        ).encode("ascii")
        output = self._invoke(header + calendar + history, "candle-patterns")
        return _candle_patterns(output, selection, interval_seconds, known)

    def normal_qq(self, csv: str, *, known_through: str) -> NormalQq:
        """Rank adjacent positive-close returns through an inclusive UTC cutoff."""
        if not isinstance(known_through, str) or not _UTC.fullmatch(known_through):
            raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
        try:
            through = _epoch_second(datetime.fromisoformat(known_through[:-1]))
        except ValueError as exc:
            raise ValueError("Use a valid UTC observation cutoff.") from exc
        history = csv.encode("utf-8")
        if len(history) > _MAX_CSV:
            raise ValueError("CSV exceeds 8 MiB.")
        header = f"{_NORMAL_QQ_PROTOCOL}\t1\t{known_through}\n".encode("ascii")
        return _normal_qq(self._invoke(header + history, "normal-qq"), through)

    def return_distribution(
        self, csv: str, *, known_through: str, width_basis_points: int = 100,
    ) -> ReturnDistribution:
        """Return exact adjacent-close return bins through an inclusive UTC cutoff."""
        if type(width_basis_points) is not int or not 1 <= width_basis_points <= 10_000:
            raise ValueError("Use a return bin width of 1–10,000 basis points.")
        if not isinstance(known_through, str) or not _UTC.fullmatch(known_through):
            raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
        try:
            through = _epoch_second(datetime.fromisoformat(known_through[:-1]))
        except ValueError as exc:
            raise ValueError("Use a valid UTC observation cutoff.") from exc
        history = csv.encode("utf-8")
        if len(history) > _MAX_CSV:
            raise ValueError("CSV exceeds 8 MiB.")
        header = f"{_RETURN_DISTRIBUTION_PROTOCOL}\t1\t{known_through}\t{width_basis_points}\n".encode("ascii")
        output = self._invoke(header + history, "return-distribution")
        return _return_distribution(output, through, width_basis_points)

    def monthly_returns(
        self, csv: str, *, first_year: int, last_year: int, observed_through: str,
    ) -> tuple[MonthlyReturn, ...]:
        """Return ordered UTC months with price and cutoff evidence from the supplied OHLCV."""
        if (type(first_year) is not int or type(last_year) is not int
                or not 1 <= first_year <= last_year <= 9999 or last_year - first_year >= _MAX_MONTHLY_YEARS):
            raise ValueError("Choose up to 30 consecutive UTC calendar years between 0001 and 9999.")
        if not isinstance(observed_through, str) or not _UTC.fullmatch(observed_through):
            raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
        try:
            cutoff = datetime.fromisoformat(observed_through[:-1])
        except ValueError as exc:
            raise ValueError("Use a valid UTC observation cutoff.") from exc
        through = _epoch_second(cutoff)
        history = csv.encode("utf-8")
        if len(history) > _MAX_CSV:
            raise ValueError("CSV exceeds 8 MiB.")
        header = f"{_MONTHLY_PROTOCOL}\t1\t{first_year}\t{last_year}\t{observed_through}\n".encode("ascii")
        output = self._invoke(header + history, "monthly-returns")
        return _monthly_returns(output, first_year, last_year, through)

    def macro_as_of(
        self, csv: str, *, published_through: str, known_at: str,
    ) -> tuple[MacroRelease, ...]:
        """Replay authorized release records visible at both inclusive UTC cutoffs."""
        times = (published_through, known_at)
        if any(not isinstance(value, str) or not _UTC.fullmatch(value) for value in times):
            raise ValueError("Calendar times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.")
        try:
            published, known = (_epoch_second(datetime.fromisoformat(value[:-1])) for value in times)
        except ValueError as exc:
            raise ValueError("Use valid UTC macro calendar cutoffs.") from exc
        history = csv.encode("utf-8")
        if len(history) > _MAX_MACRO_CSV:
            raise ValueError("Macro calendar CSV exceeds 1 MiB.")
        header = f"{_MACRO_PROTOCOL}\t1\t{published_through}\t{known_at}\n".encode("ascii")
        output = self._invoke(header + history, "macro-calendar")
        return _macro_as_of(output, published, known)

    def screen_universe(
        self,
        membership_csv: str,
        prices_csv: str,
        *,
        baseline_at: str,
        effective_at: str,
        known_at: str,
    ) -> ScreenResult:
        """Rank the effective universe using closes observed by the inclusive knowledge cutoff."""
        times = (baseline_at, effective_at, known_at)
        request = _screen_wire(membership_csv, prices_csv, times, _SCREEN_PROTOCOL)
        return _screen_result(self._invoke(request, "screen"))

    def screen_universe_report(
        self,
        membership_csv: str,
        prices_csv: str,
        *,
        baseline_at: str,
        effective_at: str,
        known_at: str,
    ) -> ScreenReport:
        """Return exact market breadth with the same point-in-time evidence as the universe screen."""
        times = (baseline_at, effective_at, known_at)
        request = _screen_wire(membership_csv, prices_csv, times, _SCREEN_REPORT_PROTOCOL)
        return _screen_report_result(self._invoke(request, "screen-report"))

    def screen_universe_total_return(
        self,
        membership_csv: str,
        prices_csv: str,
        calendar_csv: str,
        *,
        currency: str,
        baseline_at: str,
        effective_at: str,
        known_at: str,
        splits_csv: str | None = None,
        dividends_csv: str | None = None,
    ) -> UniverseTotalReturnScreen:
        """Rank effective members by linked gross return using reports at the knowledge cutoff."""
        request, times = _universe_return_wire(
            _UNIVERSE_TOTAL_RETURN_PROTOCOL, (baseline_at, effective_at, known_at), currency,
            (membership_csv, prices_csv, calendar_csv,
             "" if splits_csv is None else splits_csv, "" if dividends_csv is None else dividends_csv),
        )
        return _universe_total_return_result(self._invoke(request, "universe-total-return"), times, currency)

    def screen_universe_net_total_return(
        self, membership_csv: str, prices_csv: str, calendar_csv: str, *, currency: str,
        baseline_at: str, effective_at: str, known_at: str,
        splits_csv: str | None = None, dividends_csv: str | None = None,
    ) -> UniverseNetTotalReturnScreen:
        """Rank effective members using dividend cash after reported withholding."""
        request, times = _universe_return_wire(
            _UNIVERSE_NET_TOTAL_RETURN_PROTOCOL, (baseline_at, effective_at, known_at), currency,
            (membership_csv, prices_csv, calendar_csv,
             "" if splits_csv is None else splits_csv, "" if dividends_csv is None else dividends_csv),
        )
        return _universe_net_total_return_result(self._invoke(request, "universe-net-total-return"), times, currency)

    def compare_universe_total_return_ranks(
        self, membership_csv: str, prices_csv: str, calendar_csv: str, *,
        currency: str, baseline_at: str, before_effective_at: str, before_known_at: str,
        after_effective_at: str, after_known_at: str,
        splits_csv: str | None = None, dividends_csv: str | None = None,
        net: bool = False,
    ) -> UniverseReturnComparison:
        """Compare linked gross ranks, or net ranks using reported withholding with net=True."""
        if not isinstance(net, bool):
            raise ValueError("Choose gross or net return with a boolean net argument.")
        protocol = _NET_RANK_COMPARISON_PROTOCOL if net else _GROSS_RANK_COMPARISON_PROTOCOL
        command = "universe-net-total-return-compare" if net else "universe-total-return-compare"
        request, times = _universe_return_wire(
            protocol, (baseline_at, before_effective_at, before_known_at, after_effective_at, after_known_at),
            currency, (membership_csv, prices_csv, calendar_csv,
                       "" if splits_csv is None else splits_csv, "" if dividends_csv is None else dividends_csv),
        )
        return _linked_rank_comparison_result(self._invoke(request, command), times, currency, net=net)

    def sector_total_return_heatmap(
        self, membership_csv: str, prices_csv: str, sectors_csv: str, calendar_csv: str, *,
        currency: str, baseline_at: str, effective_at: str, known_at: str,
        splits_csv: str | None = None, dividends_csv: str | None = None,
    ) -> GrossSectorHeatmap:
        """Attribute observed gross return windows to known sectors and weights."""
        request, times = _universe_return_wire(
            _GROSS_SECTORS_PROTOCOL, (baseline_at, effective_at, known_at), currency,
            (sectors_csv, membership_csv, prices_csv, calendar_csv,
             "" if splits_csv is None else splits_csv, "" if dividends_csv is None else dividends_csv),
        )
        return _gross_sector_heatmap_result(self._invoke(request, "sector-total-return"), times, currency)

    def sector_net_total_return_heatmap(
        self, membership_csv: str, prices_csv: str, sectors_csv: str, calendar_csv: str, *,
        currency: str, baseline_at: str, effective_at: str, known_at: str,
        splits_csv: str | None = None, dividends_csv: str | None = None,
    ) -> NetSectorHeatmap:
        """Attribute observed return windows after reported withholding to known sectors and weights."""
        request, times = _universe_return_wire(
            _NET_SECTORS_PROTOCOL, (baseline_at, effective_at, known_at), currency,
            (sectors_csv, membership_csv, prices_csv, calendar_csv,
             "" if splits_csv is None else splits_csv, "" if dividends_csv is None else dividends_csv),
        )
        return _net_sector_heatmap_result(self._invoke(request, "sector-net-total-return"), times, currency)

    def compare_sector_total_return_heatmaps(
        self, membership_csv: str, prices_csv: str, sectors_csv: str, calendar_csv: str, *,
        currency: str, baseline_at: str, before_effective_at: str, before_known_at: str,
        after_effective_at: str, after_known_at: str,
        splits_csv: str | None = None, dividends_csv: str | None = None,
    ) -> GrossSectorHeatmapComparison:
        """Compare gross sector attribution using a shared baseline and independent cutoffs."""
        request, times = _universe_return_wire(
            _GROSS_SECTOR_COMPARISON_PROTOCOL,
            (baseline_at, before_effective_at, before_known_at, after_effective_at, after_known_at),
            currency, (sectors_csv, membership_csv, prices_csv, calendar_csv,
                       "" if splits_csv is None else splits_csv, "" if dividends_csv is None else dividends_csv),
        )
        return _sector_comparison_result(
            self._invoke(request, "sector-total-return-compare"), times, currency,
        )

    def compare_sector_net_total_return_heatmaps(
        self, membership_csv: str, prices_csv: str, sectors_csv: str, calendar_csv: str, *,
        currency: str, baseline_at: str, before_effective_at: str, before_known_at: str,
        after_effective_at: str, after_known_at: str,
        splits_csv: str | None = None, dividends_csv: str | None = None,
    ) -> NetSectorHeatmapComparison:
        """Compare net sector attribution using reported withholding at independent cutoffs."""
        request, times = _universe_return_wire(
            _NET_SECTOR_COMPARISON_PROTOCOL,
            (baseline_at, before_effective_at, before_known_at, after_effective_at, after_known_at),
            currency, (sectors_csv, membership_csv, prices_csv, calendar_csv,
                       "" if splits_csv is None else splits_csv, "" if dividends_csv is None else dividends_csv),
        )
        return cast(NetSectorHeatmapComparison, _sector_comparison_result(
            self._invoke(request, "sector-net-total-return-compare"), times, currency, reported_net=True,
        ))

    def market_breadth_series(
        self,
        membership_csv: str,
        prices_csv: str,
        *,
        from_at: str,
        through_at: str,
        known_at: str,
        interval_seconds: int,
    ) -> MarketBreadthSeries:
        """Return cumulative breadth and coverage on a regular UTC grid known at one cutoff."""
        if type(interval_seconds) is not int or not 1 <= interval_seconds <= 0xffffffff:
            raise ValueError("Use a positive whole number for the breadth interval.")
        times = (from_at, through_at, known_at)
        request = _screen_wire(membership_csv, prices_csv, times, _BREADTH_SERIES_PROTOCOL, str(interval_seconds))
        output = self._invoke(request, "breadth-series")
        start, end = (_epoch_second(datetime.fromisoformat(value[:-1])) for value in times[:2])
        return _breadth_series_result(output, start, end, interval_seconds)

    def sector_heatmap(
        self, membership_csv: str, prices_csv: str, sectors_csv: str, *,
        baseline_at: str, effective_at: str, known_at: str,
    ) -> SectorHeatmap:
        """Return exact sector breadth, weights and classification evidence at a cutoff."""
        times = (baseline_at, effective_at, known_at)
        request = _sector_wire(membership_csv, prices_csv, sectors_csv, times, _SECTOR_HEATMAP_PROTOCOL)
        effective, known = (_epoch_second(datetime.fromisoformat(value[:-1])) for value in times[1:])
        universe, lines = _response(self._invoke(request, "sector-heatmap"), _SECTOR_HEATMAP_PROTOCOL)
        return _sector_snapshot(universe, lines, effective, known)

    def compare_sector_heatmaps(
        self, membership_csv: str, prices_csv: str, sectors_csv: str, *, baseline_at: str,
        before_effective_at: str, before_known_at: str, after_effective_at: str, after_known_at: str,
    ) -> SectorHeatmapComparison:
        """Compare sector snapshots under two independent effective and knowledge cutoffs."""
        times = (baseline_at, before_effective_at, before_known_at, after_effective_at, after_known_at)
        request = _sector_wire(membership_csv, prices_csv, sectors_csv, times, _SECTOR_COMPARISON_PROTOCOL)
        before_at, before_known, after_at, after_known = (
            _epoch_second(datetime.fromisoformat(value[:-1])) for value in times[1:]
        )
        universe, lines = _response(self._invoke(request, "sector-compare"), _SECTOR_COMPARISON_PROTOCOL)
        separators = [index for index, line in enumerate(lines) if line == ""]
        if len(separators) != 1:
            raise ResearchError("Invalid sector comparison snapshot boundary.")
        split = separators[0]
        return SectorHeatmapComparison(
            _sector_snapshot(universe, lines[:split], before_at, before_known),
            _sector_snapshot(universe, lines[split + 1:], after_at, after_known),
        )

    def compare_universe_ranks(
        self,
        membership_csv: str,
        prices_csv: str,
        *,
        baseline_at: str,
        before_effective_at: str,
        before_known_at: str,
        after_effective_at: str,
        after_known_at: str,
    ) -> ScreenComparison:
        """Compare independent as-of rank snapshots using the same baseline timestamp."""
        times = (baseline_at, before_effective_at, before_known_at, after_effective_at, after_known_at)
        if any(not isinstance(timestamp, str) or not _UTC.fullmatch(timestamp) for timestamp in times):
            raise ValueError("Screen times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.")
        membership, prices = membership_csv.encode("utf-8"), prices_csv.encode("utf-8")
        if len(membership) > 1024 * 1024 or len(prices) > 2 * 1024 * 1024:
            raise ValueError("Membership and prices CSV exceed the screen input limits.")
        header = "\t".join(("marketweft-rank-comparison", "1", str(len(membership)), *times)).encode("ascii") + b"\n"
        return _rank_comparison_result(self._invoke(header + membership + prices, "rank-compare"))

    def recorded_notional_bars(
        self, instrument: str, trades_csv: str, target_notional_ticks: int, *, known_at: str | None = None,
    ) -> NotionalBarsSnapshot:
        """Group observed whole trades by their exact gross quote notional."""
        if not isinstance(instrument, str) or not _INSTRUMENT.fullmatch(instrument):
            raise ValueError("Use a canonical recorded instrument.")
        if type(target_notional_ticks) is not int or not 1 <= target_notional_ticks <= _MAX_PRICE_TICKS:
            raise ValueError("Use a positive notional target in whole millionths.")
        cutoff = None
        if known_at is not None:
            if not isinstance(known_at, str) or not _UTC.fullmatch(known_at):
                raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
            try:
                cutoff = _epoch_second(datetime.fromisoformat(known_at[:-1]))
            except ValueError as error:
                raise ValueError("Use a valid UTC observation cutoff.") from error
        source = trades_csv.encode("utf-8")
        if len(source) > _MAX_CSV:
            raise ValueError("Trade CSV exceeds 8 MiB.")
        header = "\n".join((_NOTIONAL_BARS_PROTOCOL + "\t1", instrument, str(target_notional_ticks), known_at or "", ""))
        output = self._invoke(header.encode("ascii") + source, "notional-bars")
        return _notional_bars(output, instrument, target_notional_ticks, cutoff)

    def recorded_trade_prints(
        self, instrument: str, trades_csv: str, *, known_at: str | None = None,
    ) -> RecordedTradePrintsSnapshot:
        """Return exact trade prints in observation order up to an inclusive cutoff."""
        if not isinstance(instrument, str) or not _INSTRUMENT.fullmatch(instrument):
            raise ValueError("Use a canonical recorded instrument.")
        cutoff = None
        if known_at is not None:
            if not isinstance(known_at, str) or not _UTC.fullmatch(known_at):
                raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
            try:
                cutoff = _epoch_second(datetime.fromisoformat(known_at[:-1]))
            except ValueError as error:
                raise ValueError("Use a valid UTC observation cutoff.") from error
        if not isinstance(trades_csv, str):
            raise TypeError("Supply trade CSV contents as text.")
        capture = trades_csv.encode("utf-8")
        if len(capture) > _MAX_CSV:
            raise ValueError("Trade CSV exceeds 8 MiB.")
        header = "\n".join((_TRADE_PRINTS_PROTOCOL + "\t1", instrument, known_at or "", "")).encode("ascii")
        output = self._invoke(header + capture, "trade-prints")
        return _recorded_trade_prints(output, instrument, cutoff)

    def recorded_price_profile(
        self, instrument: str, trades_csv: str, *, from_at: str, through_at: str, known_at: str,
        bracket_seconds: int, price_width: str, value_area_basis_points: int = 7000,
    ) -> RecordedPriceProfile:
        """Return exact recorded volume and occupied time-price bins through one cutoff."""
        if not isinstance(instrument, str) or not _INSTRUMENT.fullmatch(instrument):
            raise ValueError("Use a canonical recorded instrument.")
        timestamps = (from_at, through_at, known_at)
        if any(not isinstance(value, str) or not _UTC.fullmatch(value) for value in timestamps):
            raise ValueError("Use YYYY-MM-DDTHH:MM:SSZ price profile cutoffs.")
        try:
            start, end, known = (_epoch_second(datetime.fromisoformat(value[:-1])) for value in timestamps)
        except ValueError as error:
            raise ValueError("Use valid UTC price profile cutoffs.") from error
        if start > end:
            raise ValueError("Use an ordered trade execution window.")
        if type(bracket_seconds) is not int or not 1 <= bracket_seconds <= 0xffffffff:
            raise ValueError("Use a positive whole-second price profile bracket.")
        if type(value_area_basis_points) is not int or not 1 <= value_area_basis_points <= 10_000:
            raise ValueError("Use a value-area target from 1 to 10,000 basis points.")
        if not isinstance(price_width, str) or not re.fullmatch(r"[0-9]{1,16}(?:\.[0-9]{1,6})?", price_width):
            raise ValueError("Use a positive decimal price increment with up to six fractional digits.")
        whole, _, fractional = price_width.partition(".")
        width = int(whole) * 1_000_000 + int(fractional.ljust(6, "0"))
        if not 1 <= width <= _MAX_PRICE_TICKS:
            raise ValueError("Use a price profile increment within the supported range.")
        if not isinstance(trades_csv, str):
            raise TypeError("Supply trade CSV contents as text.")
        capture = trades_csv.encode("utf-8")
        if len(capture) > _MAX_CSV:
            raise ValueError("Trade CSV exceeds 8 MiB.")
        header = "\t".join((_PRICE_PROFILE_PROTOCOL, "1", instrument, *timestamps,
                            str(bracket_seconds), price_width, str(value_area_basis_points)))
        output = self._invoke(header.encode("ascii") + b"\n" + capture, "price-profile")
        return _recorded_price_profile(output, instrument, (start, end, known, bracket_seconds, width),
                                       value_area_basis_points)

    def recorded_trade_markouts(
        self, instrument: str, trades_csv: str, depth_csv: str, *,
        from_at: str, through_at: str, known_at: str, horizon_seconds: int, max_quote_age_seconds: int,
    ) -> RecordedTradeMarkoutsSnapshot:
        """Return signed execution-to-quote markouts with their original horizon evidence."""
        if not isinstance(instrument, str) or not _INSTRUMENT.fullmatch(instrument):
            raise ValueError("Use a canonical recorded instrument.")
        timestamps = (from_at, through_at, known_at)
        if any(not isinstance(value, str) or not _UTC.fullmatch(value) for value in timestamps):
            raise ValueError("Use YYYY-MM-DDTHH:MM:SSZ trade markout cutoffs.")
        try:
            start, end, known = (_epoch_second(datetime.fromisoformat(value[:-1])) for value in timestamps)
        except ValueError as error:
            raise ValueError("Use valid UTC trade markout cutoffs.") from error
        if (type(horizon_seconds) is not int or not 1 <= horizon_seconds <= 86_400
                or end + horizon_seconds > _MAX_UTC_SECOND):
            raise ValueError("Use a markout horizon of 1–86,400 whole seconds in the supported UTC range.")
        if type(max_quote_age_seconds) is not int or not 1 <= max_quote_age_seconds <= 0xFFFFFFFF:
            raise ValueError("Use a positive whole-second maximum quote age.")
        if start > end:
            raise ValueError("Use an ordered trade execution window.")
        if not isinstance(trades_csv, str) or not isinstance(depth_csv, str):
            raise TypeError("Supply trade and depth CSV contents as text.")
        trades, depth = trades_csv.encode("utf-8"), depth_csv.encode("utf-8")
        if len(trades) > _MAX_CSV or len(depth) > _MAX_CSV:
            raise ValueError("Trade and depth CSVs may each use up to 8 MiB.")
        header = "\t".join((_TRADE_MARKOUTS_PROTOCOL, "1", str(len(trades)),
                            str(horizon_seconds), str(max_quote_age_seconds)))
        prefix = "\n".join((header, instrument, *timestamps, "")).encode("ascii")
        result = self._invoke(prefix + trades + depth, "trade-markouts")
        return _recorded_trade_markouts(result, instrument, (start, end, known, horizon_seconds, max_quote_age_seconds))

    def dividend_ledger(
        self, instrument: str, dividends_csv: str, *, shares: int | None = None,
        positions_csv: str | None = None, known_at: str | None = None,
    ) -> DividendLedgerSnapshot:
        """Replay cash dividend evidence through an inclusive UTC observation cutoff."""
        if not isinstance(instrument, str) or not _INSTRUMENT.fullmatch(instrument):
            raise ValueError("Use a canonical dividend instrument.")
        if (shares is None) == (positions_csv is None):
            raise ValueError("Supply fixed shares or a dated position CSV.")
        if shares is not None and (type(shares) is not int or not 0 <= shares <= _MAX_DIVIDEND_SHARES):
            raise ValueError("Supply 0–1,000,000 whole entitled shares.")
        if not isinstance(dividends_csv, str) or positions_csv is not None and not isinstance(positions_csv, str):
            raise TypeError("Supply dividend and dated position CSV contents as text.")
        dividend_bytes = dividends_csv.encode("utf-8")
        position_bytes = b"" if positions_csv is None else positions_csv.encode("utf-8")
        if max(len(dividend_bytes), len(position_bytes)) > _MAX_DIVIDEND_CSV:
            raise ValueError("Each dividend and position CSV must be at most 1 MiB.")
        cutoff = None
        if known_at is not None:
            if not isinstance(known_at, str) or not _UTC.fullmatch(known_at):
                raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
            try:
                cutoff = _epoch_second(datetime.fromisoformat(known_at[:-1]))
            except ValueError as error:
                raise ValueError("Use a valid UTC observation cutoff.") from error
        mode = "dated" if shares is None else "fixed"
        prefix = "\t".join((_DIVIDEND_LEDGER_PROTOCOL, "1", mode, str(len(dividend_bytes))))
        header = "\n".join((prefix, instrument, known_at or "", "" if shares is None else str(shares), "")).encode("ascii")
        output = self._invoke(header + dividend_bytes + position_bytes, "dividend-ledger")
        return _dividend_ledger(output, instrument, cutoff, shares)

    def session_relative_volume(
        self, calendar_csv: str, bars_csv: str, *, interval_seconds: int,
        lookback_sessions: int, known_at: str,
    ) -> SessionRelativeVolumeSnapshot:
        """Compare observed bar volumes with prior sessions at an inclusive UTC cutoff."""
        if not isinstance(calendar_csv, str) or not isinstance(bars_csv, str):
            raise TypeError("Supply the session calendar and OHLCV CSV contents as text.")
        if type(interval_seconds) is not int or not 1 <= interval_seconds <= 86_400:
            raise ValueError("Use a bar interval of 1–86,400 whole seconds.")
        if type(lookback_sessions) is not int or not 1 <= lookback_sessions <= 10_000:
            raise ValueError("Use a whole lookback of 1–10,000 prior sessions.")
        if not isinstance(known_at, str) or not _UTC.fullmatch(known_at):
            raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
        try:
            cutoff = _epoch_second(datetime.fromisoformat(known_at[:-1]))
        except ValueError as error:
            raise ValueError("Use a valid UTC observation cutoff.") from error
        calendar, bars = calendar_csv.encode("utf-8"), bars_csv.encode("utf-8")
        if len(calendar) > _MAX_SESSION_CALENDAR_BYTES or len(bars) > _MAX_CSV:
            raise ValueError("The session calendar must be at most 1 MiB and the OHLCV CSV at most 8 MiB.")
        header = "\t".join((_SESSION_RELATIVE_VOLUME_PROTOCOL, "1", str(len(calendar)),
                            str(interval_seconds), str(lookback_sessions), known_at))
        output = self._invoke(header.encode("ascii") + b"\n" + calendar + bars, "session-relative-volume")
        return _session_relative_volume(output, cutoff, interval_seconds, lookback_sessions)

    def session_total_returns(
        self, calendar_csv: str, bars_csv: str, *, instrument: str, currency: str,
        interval_seconds: int, known_at: str, splits_csv: str | None = None, dividends_csv: str | None = None,
    ) -> SessionTotalReturnSnapshot:
        """Reconstruct linked gross session returns from raw prices and observed corporate actions."""
        return self._session_returns(calendar_csv, bars_csv, instrument, currency, interval_seconds, known_at,
                                     splits_csv, dividends_csv, reported_net=False)

    def session_net_total_returns(
        self, calendar_csv: str, bars_csv: str, *, instrument: str, currency: str,
        interval_seconds: int, known_at: str, splits_csv: str | None = None, dividends_csv: str | None = None,
    ) -> SessionTotalReturnSnapshot:
        """Reconstruct linked session returns using cash after reported dividend withholding."""
        return self._session_returns(calendar_csv, bars_csv, instrument, currency, interval_seconds, known_at,
                                     splits_csv, dividends_csv, reported_net=True)

    def _session_returns(
        self, calendar_csv: str, bars_csv: str, instrument: str, currency: str,
        interval_seconds: int, known_at: str, splits_csv: str | None, dividends_csv: str | None, *,
        reported_net: bool,
    ) -> SessionTotalReturnSnapshot:
        if not isinstance(calendar_csv, str) or not isinstance(bars_csv, str):
            raise TypeError("Supply the session calendar and OHLCV CSV contents as text.")
        if any(value is not None and not isinstance(value, str) for value in (splits_csv, dividends_csv)):
            raise TypeError("Supply the optional split and dividend CSV contents as text.")
        if not isinstance(instrument, str) or not _INSTRUMENT.fullmatch(instrument):
            raise ValueError("Use a canonical VENUE:SYMBOL for total returns.")
        cutoff = _total_return_cutoff(currency, interval_seconds, known_at)
        calendar, splits, dividends, bars = (
            value.encode("utf-8") for value in (calendar_csv, splits_csv or "", dividends_csv or "", bars_csv)
        )
        if max(len(calendar), len(splits), len(dividends)) > _MAX_SESSION_CALENDAR_BYTES or len(bars) > _MAX_CSV:
            raise ValueError("Use up to 1 MiB per calendar, split or dividend CSV and 8 MiB of OHLCV.")
        protocol = _SESSION_NET_TOTAL_RETURN_PROTOCOL if reported_net else _SESSION_TOTAL_RETURN_PROTOCOL
        command = "session-net-total-returns" if reported_net else "session-total-returns"
        header = "\t".join((protocol, "1", *map(str, (len(calendar), len(splits), len(dividends))),
                            str(interval_seconds), instrument, currency, known_at))
        output = self._invoke(header.encode("ascii") + b"\n" + calendar + splits + dividends + bars, command)
        return _session_total_returns(output, instrument, currency, cutoff, interval_seconds, reported_net=reported_net)

    def compare_session_total_returns(
        self, calendar_csv: str, *, series: SessionTotalReturnLeg, benchmark: SessionTotalReturnLeg,
        currency: str, interval_seconds: int, known_at: str,
    ) -> SessionTotalReturnComparisonSnapshot:
        """Compare two raw histories on one session grid and one observation cutoff."""
        return self._compare_session_returns(calendar_csv, series, benchmark, currency, interval_seconds,
                                             known_at, reported_net=False)

    def compare_session_net_total_returns(
        self, calendar_csv: str, *, series: SessionTotalReturnLeg, benchmark: SessionTotalReturnLeg,
        currency: str, interval_seconds: int, known_at: str,
    ) -> SessionTotalReturnComparisonSnapshot:
        """Compare net session returns using independent withholding reports for the two raw histories."""
        return self._compare_session_returns(calendar_csv, series, benchmark, currency, interval_seconds,
                                             known_at, reported_net=True)

    def _compare_session_returns(
        self, calendar_csv: str, series: SessionTotalReturnLeg, benchmark: SessionTotalReturnLeg,
        currency: str, interval_seconds: int, known_at: str, *, reported_net: bool,
    ) -> SessionTotalReturnComparisonSnapshot:
        if not isinstance(calendar_csv, str):
            raise TypeError("Supply the session calendar CSV contents as text.")
        cutoff = _total_return_cutoff(currency, interval_seconds, known_at)
        calendar = calendar_csv.encode("utf-8")
        if len(calendar) > _MAX_SESSION_CALENDAR_BYTES:
            raise ValueError("Use up to 1 MiB of session calendar CSV.")
        source, reference = _total_return_leg_bytes(series), _total_return_leg_bytes(benchmark)
        if series.instrument == benchmark.instrument:
            raise ValueError("Choose two different instruments for the total-return comparison.")
        protocol = _SESSION_NET_TOTAL_RETURN_COMPARISON_PROTOCOL if reported_net else _SESSION_TOTAL_RETURN_COMPARISON_PROTOCOL
        command = "session-net-total-return-comparison" if reported_net else "session-total-return-comparison"
        header = "\t".join((
            protocol, "1", str(len(calendar)), str(interval_seconds),
            known_at, currency, series.instrument, *map(str, map(len, source)),
            benchmark.instrument, *map(str, map(len, reference)),
        ))
        output = self._invoke(b"".join((header.encode("ascii"), b"\n", calendar, *source, *reference)), command)
        return _session_total_return_comparison(output, series.instrument, benchmark.instrument,
                                                currency, cutoff, interval_seconds, reported_net=reported_net)

    def observed_session_total_returns(
        self, calendar_csv: str, *, series: ObservedSessionTotalReturnLeg,
        currency: str, interval_seconds: int, known_at: str,
        benchmark: ObservedSessionTotalReturnLeg | None = None,
    ) -> ObservedSessionTotalReturnSnapshot | ObservedSessionTotalReturnComparisonSnapshot:
        """Replay raw or provider price histories and retain each known final-bar report."""
        return self._observed_session_returns(calendar_csv, series, benchmark, currency, interval_seconds, known_at,
                                              reported_net=False)

    def observed_session_net_total_returns(
        self, calendar_csv: str, *, series: ObservedSessionTotalReturnLeg,
        currency: str, interval_seconds: int, known_at: str,
        benchmark: ObservedSessionTotalReturnLeg | None = None,
    ) -> ObservedSessionTotalReturnSnapshot | ObservedSessionTotalReturnComparisonSnapshot:
        """Replay net returns with the latest price and withholding evidence known at the cutoff."""
        return self._observed_session_returns(calendar_csv, series, benchmark, currency, interval_seconds, known_at,
                                              reported_net=True)

    def _observed_session_returns(
        self, calendar_csv: str, series: ObservedSessionTotalReturnLeg,
        benchmark: ObservedSessionTotalReturnLeg | None, currency: str, interval_seconds: int,
        known_at: str, *, reported_net: bool,
    ) -> ObservedSessionTotalReturnSnapshot | ObservedSessionTotalReturnComparisonSnapshot:
        if not isinstance(calendar_csv, str):
            raise TypeError("Supply the session calendar CSV contents as text.")
        cutoff = _total_return_cutoff(currency, interval_seconds, known_at)
        calendar = calendar_csv.encode("utf-8")
        if len(calendar) > _MAX_SESSION_CALENDAR_BYTES:
            raise ValueError("Use up to 1 MiB of session calendar CSV.")
        protocol = _OBSERVED_SESSION_NET_TOTAL_RETURN_PROTOCOL if reported_net else _OBSERVED_SESSION_TOTAL_RETURN_PROTOCOL
        command = "observed-session-net-total-returns" if reported_net else "observed-session-total-returns"
        fields = [protocol, "1", str(len(calendar)), str(interval_seconds), known_at, currency]
        payload = [calendar]
        legs = (series,) if benchmark is None else (series, benchmark)
        for leg in legs:
            blocks = _observed_return_leg_bytes(leg)
            fields.extend((leg.instrument, leg.price_kind, *map(str, map(len, blocks))))
            payload.extend(blocks)
        if benchmark is not None and series.instrument == benchmark.instrument:
            raise ValueError("Choose two different instruments for the total-return comparison.")
        header = "\t".join(fields).encode("ascii")
        output = self._invoke(b"".join((header, b"\n", *payload)), command)
        return _observed_total_returns(output, series, benchmark, currency, cutoff, interval_seconds,
                                       reported_net=reported_net)

    def session_weekday_returns(
        self, calendar_csv: str, bars_csv: str, *, interval_seconds: int, known_at: str,
    ) -> SessionWeekdayReturns:
        """Group observed raw session returns by local trading weekday at a UTC cutoff."""
        if not isinstance(calendar_csv, str) or not isinstance(bars_csv, str):
            raise TypeError("Supply the session calendar and OHLCV CSV contents as text.")
        if type(interval_seconds) is not int or not 1 <= interval_seconds <= 86_400:
            raise ValueError("Use a bar interval of 1–86,400 whole seconds.")
        if not isinstance(known_at, str) or not _UTC.fullmatch(known_at):
            raise ValueError("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")
        try:
            cutoff = _epoch_second(datetime.fromisoformat(known_at[:-1]))
        except ValueError as error:
            raise ValueError("Use a valid UTC observation cutoff.") from error
        calendar, bars = calendar_csv.encode("utf-8"), bars_csv.encode("utf-8")
        if len(calendar) > _MAX_SESSION_CALENDAR_BYTES or len(bars) > _MAX_CSV:
            raise ValueError("The session calendar must be at most 1 MiB and the OHLCV CSV at most 8 MiB.")
        header = "\t".join((_SESSION_WEEKDAY_RETURNS_PROTOCOL, "1", str(len(calendar)),
                            str(interval_seconds), known_at))
        output = self._invoke(header.encode("ascii") + b"\n" + calendar + bars, "session-weekday-returns")
        return _session_weekday_returns(output, cutoff, interval_seconds)

    def listing_downside_risk_as_of(
        self, membership_csv: str, prices_csv: str, left_listing_id: str, right_listing_id: str, *,
        from_at: str, through_at: str, known_at: str, interval_seconds: int, window_periods: int,
        volatility_periods: int = 1,
    ) -> ListingDownsideRiskSnapshot:
        """Calculate listing risk and downside deviation over observed return windows."""
        timestamps = (from_at, through_at, known_at)
        if any(not isinstance(value, str) or not _UTC.fullmatch(value) for value in timestamps):
            raise ValueError("Use YYYY-MM-DDTHH:MM:SSZ listing risk cutoffs.")
        try:
            start, end, known = (_epoch_second(datetime.fromisoformat(value[:-1])) for value in timestamps)
        except ValueError as error:
            raise ValueError("Use valid UTC listing risk cutoffs.") from error
        settings = (interval_seconds, window_periods, volatility_periods)
        if (any(type(value) is not int or not 1 <= value <= 0xFFFFFFFF for value in settings)
                or not 2 <= window_periods <= 100_000):
            raise ValueError("Use a positive interval and scale, and a window of 2 to 100,000 returns.")
        if start > end or (end - start) % interval_seconds or (end - start) // interval_seconds > 100_000:
            raise ValueError("Use at most 100,000 intervals with the UTC end on the selected grid.")
        listings = (left_listing_id, right_listing_id)
        if (any(not isinstance(value, str) or not _IDENTITY.fullmatch(value) for value in listings)
                or left_listing_id == right_listing_id):
            raise ValueError("Use two distinct listing IDs.")
        membership, prices = membership_csv.encode("utf-8"), prices_csv.encode("utf-8")
        if len(membership) > 1024 * 1024 or len(prices) > 2 * 1024 * 1024:
            raise ValueError("Membership and prices CSV exceed the listing risk input limits.")
        header = "\t".join((_LISTING_DOWNSIDE_RISK_PROTOCOL, "1", str(len(membership))))
        request = "\n".join((header, *timestamps, "\t".join(listings), "\t".join(map(str, settings)), "")).encode("ascii")
        output = self._invoke(request + membership + prices, "listing-downside-risk")
        return _listing_downside_risk(output, listings, (start, end, known), settings)

    def portfolio_allocation_as_of(
        self, membership_csv: str, prices_csv: str, listing_ids: Sequence[str], *,
        from_at: str, through_at: str, known_at: str, interval_seconds: int,
        maximum_weight_basis_points: int | None = None,
    ) -> PortfolioAllocationSnapshot:
        """Estimate long-only portfolio weights using common returns at the supplied cutoffs."""
        times = (from_at, through_at, known_at)
        if any(not isinstance(value, str) or not _UTC.fullmatch(value) for value in times):
            raise ValueError("Use YYYY-MM-DDTHH:MM:SSZ portfolio allocation cutoffs.")
        try:
            start, end, known = (_epoch_second(datetime.fromisoformat(instant[:-1])) for instant in times)
        except ValueError as error:
            raise ValueError("Use valid UTC portfolio allocation cutoffs.") from error
        if type(interval_seconds) is not int or not 1 <= interval_seconds <= 0xFFFFFFFF:
            raise ValueError("Use a positive whole number for the price interval.")
        if start > end or (end - start) % interval_seconds or (end - start) // interval_seconds > 100_000:
            raise ValueError("Use at most 100,000 intervals with the UTC end on the selected grid.")
        if isinstance(listing_ids, (str, bytes)):
            raise ValueError("Supply a sequence of portfolio listing IDs.")
        listings = tuple(listing_ids)
        if (not 2 <= len(listings) <= 16
                or any(not isinstance(listing, str) or not _IDENTITY.fullmatch(listing) for listing in listings)
                or len(set(listings)) != len(listings)):
            raise ValueError("Use 2 to 16 distinct portfolio listing IDs.")
        maximum = maximum_weight_basis_points
        if maximum is not None and (type(maximum) is not int or not 1 <= maximum <= 10_000
                                    or maximum * len(listings) < 10_000):
            raise ValueError("Use a whole basis-point maximum that allows a fully allocated portfolio.")
        membership, prices = membership_csv.encode("utf-8"), prices_csv.encode("utf-8")
        if len(membership) > 1024 * 1024 or len(prices) > 2 * 1024 * 1024:
            raise ValueError("Membership and prices CSV exceed the portfolio allocation input limits.")
        command = (_ALLOCATION_PROTOCOL, "1", str(len(membership))) if maximum is None else (
            _ALLOCATION_PROTOCOL, "2", str(len(membership)), str(maximum),
        )
        header = "\t".join(command)
        request = "\n".join((header, *times, str(interval_seconds), "\t".join(listings), "")).encode("ascii")
        output = self._invoke(request + membership + prices, "portfolio-allocation")
        return _portfolio_allocation(output, listings, (start, end, known), interval_seconds, maximum)

    def portfolio_scenarios(
        self, membership_csv: str, prices_csv: str, allocations: Sequence[ScenarioAllocation], *,
        from_at: str, through_at: str, known_at: str, interval_seconds: int, starting_value: str,
        fee_basis_points: int, seed: int, paths: int, horizon: int, block_size: int = 1,
    ) -> PortfolioScenarioResult:
        """Sample joint return vectors or contiguous blocks using independent UTC cutoffs."""
        times = (from_at, through_at, known_at)
        if any(not isinstance(value, str) or not _UTC.fullmatch(value) for value in times):
            raise ValueError("Scenario times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.")
        if type(seed) is not int or not 0 <= seed < 1 << 64:
            raise ValueError("Use an unsigned 64-bit seed.")
        settings = (interval_seconds, fee_basis_points, paths, horizon, block_size)
        if (any(type(value) is not int or not 0 <= value <= 0xFFFFFFFF for value in settings)
                or not isinstance(starting_value, str)
                or not re.fullmatch(_PORTFOLIO_START, starting_value)):
            raise ValueError("Use whole scenario settings and a starting value with up to six fractional digits.")
        weights = tuple(allocations)
        if not 2 <= len(weights) <= 16 or any(
                not isinstance(entry, ScenarioAllocation) or not isinstance(entry.listing_id, str)
                or not _IDENTITY.fullmatch(entry.listing_id) or type(entry.weight_basis_points) is not int
                or not 1 <= entry.weight_basis_points <= 10_000 for entry in weights):
            raise ValueError("Choose 2 to 16 stable listing IDs with positive whole weights in basis points.")
        membership, prices = membership_csv.encode("utf-8"), prices_csv.encode("utf-8")
        if len(membership) > 1024 * 1024 or len(prices) > 2 * 1024 * 1024:
            raise ValueError("Membership and prices CSV exceed the scenario input limits.")
        sampling = str(horizon) if block_size == 1 else f"{horizon}:{block_size}"
        weight_field = "\t".join(f"{entry.listing_id}={entry.weight_basis_points}" for entry in weights)
        settings_header = "\t".join((_PORTFOLIO_PROTOCOL, "1", str(len(membership))))
        request = "\n".join((settings_header, *times, str(interval_seconds), starting_value,
                             str(fee_basis_points), str(seed), str(paths), sampling, weight_field, ""))
        output = self._invoke(request.encode("ascii") + membership + prices, "portfolio-scenarios")
        return _portfolio_scenarios(output, weights, paths, block_size)

    def equity_concentration_as_of(
        self, membership_csv: str, holdings_csv: str, prices_csv: str, *, effective_at: str, known_at: str,
    ) -> EquityConcentrationSnapshot:
        """Rank known share marks within quote currencies at independent UTC cutoffs."""
        times = (effective_at, known_at)
        if any(not isinstance(instant, str) or not _UTC.fullmatch(instant) for instant in times):
            raise ValueError("Use YYYY-MM-DDTHH:MM:SSZ UTC portfolio cutoffs.")
        try:
            effective, known = (_epoch_second(datetime.fromisoformat(instant[:-1])) for instant in times)
        except ValueError as error:
            raise ValueError("Use valid UTC equity concentration cutoffs.") from error
        reports = tuple(csv.encode("utf-8") for csv in (membership_csv, holdings_csv, prices_csv))
        if any(len(csv) > limit * 1024 * 1024 for csv, limit in zip(reports, (1, 2, 2))):
            raise ValueError("Equity concentration CSV exceeds its byte limit.")
        header = "\n".join((f"{_CONCENTRATION_PROTOCOL}\t1\t{len(reports[0])}\t{len(reports[1])}", *times, ""))
        output = self._invoke(header.encode("ascii") + b"".join(reports), "equity-concentration")
        return _equity_concentration(output, effective, known)

    def equity_target_drift_as_of(
        self, membership_csv: str, holdings_csv: str, prices_csv: str, terms_csv: str, targets_csv: str,
        *, effective_at: str, known_at: str,
    ) -> EquityTargetSnapshot:
        """Compare marked equity weights with the latest known allocation targets."""
        times = (effective_at, known_at)
        if any(not isinstance(instant, str) or not _UTC.fullmatch(instant) for instant in times):
            raise ValueError("Use YYYY-MM-DDTHH:MM:SSZ UTC portfolio cutoffs.")
        try:
            effective, known = (_epoch_second(datetime.fromisoformat(instant[:-1])) for instant in times)
        except ValueError as error:
            raise ValueError("Use valid UTC equity target cutoffs.") from error
        sources = (membership_csv, holdings_csv, prices_csv, terms_csv, targets_csv)
        if any(not isinstance(csv, str) for csv in sources):
            raise TypeError("Supply equity target source reports as text.")
        reports = tuple(csv.encode("utf-8") for csv in sources)
        if any(len(csv) > limit * 1024 * 1024 for csv, limit in zip(reports, (1, 2, 2, 1, 2))):
            raise ValueError("An equity target CSV exceeds its byte limit.")
        frame = "\t".join((_EQUITY_TARGET_PROTOCOL, "1", *(str(len(report)) for report in reports[:-1])))
        header = "\n".join((frame, *times, "")).encode("ascii")
        output = self._invoke(header + b"".join(reports), "equity-target-drift")
        return _equity_target_snapshot(output, effective, known)

    def portfolio_fx_as_of(
        self, rates_csv: str, amounts: Sequence[FxAmount], *, reporting_currency: str,
        effective_at: str, known_at: str,
    ) -> FxTranslation:
        """Translate source currency subtotals at separate effective and observed UTC times."""
        if not isinstance(reporting_currency, str) or not _CURRENCY.fullmatch(reporting_currency):
            raise ValueError("Use a three-letter uppercase reporting currency.")
        times = (effective_at, known_at)
        if any(not isinstance(instant, str) or not _UTC.fullmatch(instant) for instant in times):
            raise ValueError("Use YYYY-MM-DDTHH:MM:SSZ UTC portfolio cutoffs.")
        try:
            effective, known = (_epoch_second(datetime.fromisoformat(instant[:-1])) for instant in times)
        except ValueError as error:
            raise ValueError("Use valid UTC portfolio FX cutoffs.") from error
        if len(amounts) > _MAX_FX_CURRENCIES:
            raise ValueError("Supply each source currency subtotal once.")
        subtotals = {}
        for amount in amounts:
            if (not isinstance(amount, FxAmount) or not isinstance(amount.currency, str)
                    or not _CURRENCY.fullmatch(amount.currency) or amount.currency in subtotals
                    or type(amount.subtotal) is not int or not -_I128_LIMIT <= amount.subtotal < _I128_LIMIT):
                raise ValueError("Supply distinct source currencies and exact signed 128-bit subtotals.")
            subtotals[amount.currency] = amount.subtotal
        rates = rates_csv.encode("utf-8")
        if len(rates) > 1024 * 1024:
            raise ValueError("FX rates CSV exceeds 1 MiB.")
        currency_line = "\t".join(f"{currency}={subtotal}" for currency, subtotal in subtotals.items())
        header = "\n".join((f"{_FX_PROTOCOL}\t1", *times, reporting_currency, currency_line, ""))
        output = self._invoke(header.encode("ascii") + rates, "portfolio-fx")
        return _fx_translation(output, reporting_currency, effective, known, subtotals)

    def screen_universe_valuation(
        self, membership_csv: str, issuer_links_csv: str, filings_csv: str, capitalization_csv: str, *,
        effective_at: str, known_at: str, metric: str, basis: str,
    ) -> UniverseValuationReport:
        """Rank active listings by an annual or trailing valuation multiple."""
        request, (effective, known) = _valuation_wire(
            "marketweft-universe-valuation", (membership_csv, issuer_links_csv, filings_csv, capitalization_csv),
            (effective_at, known_at), metric, basis,
        )
        return _universe_valuation_result(self._invoke(request, "universe-valuation"), effective, known, metric, basis)

    def screen_sector_valuation(
        self, membership_csv: str, issuer_links_csv: str, filings_csv: str, capitalization_csv: str, sectors_csv: str, *,
        effective_at: str, known_at: str, metric: str, basis: str,
    ) -> SectorValuationReport:
        """Group independently known listings and valuation evidence by sector."""
        request, (effective, known) = _valuation_wire(
            "marketweft-sector-valuation", (sectors_csv, membership_csv, issuer_links_csv, filings_csv, capitalization_csv),
            (effective_at, known_at), metric, basis,
        )
        return _sector_valuation_result(self._invoke(request, "sector-valuation"), effective, known, metric, basis)

    def financial_snapshot(
        self,
        filings_csv: str,
        capitalization_csv: str | None = None,
        *,
        issuer: str,
        valuation_at: str,
        known_at: str,
    ) -> FinancialSnapshot:
        """Replay annual and quarterly vintages and trailing multiples at two UTC cutoffs."""
        if not isinstance(issuer, str) or not _IDENTITY.fullmatch(issuer):
            raise ValueError("Use a stable ASCII issuer ID.")
        times = (valuation_at, known_at)
        if any(not isinstance(timestamp, str) or not _UTC.fullmatch(timestamp) for timestamp in times):
            raise ValueError("Use YYYY-MM-DDTHH:MM:SSZ UTC timestamps for valuation and knowledge.")
        filings = filings_csv.encode("utf-8")
        caps = (_CAPITALIZATION_HEADER if capitalization_csv is None else capitalization_csv).encode("utf-8")
        if len(filings) > _MAX_FINANCIAL_CSV or len(caps) > _MAX_FINANCIAL_CSV:
            raise ValueError("Each financial report CSV must fit within 1 MiB.")
        header = "\t".join(("marketweft-financial", "1", str(len(filings)), issuer, *times)).encode("ascii") + b"\n"
        return _financial_result(self._invoke(header + filings + caps, "financial"), issuer)

    def option_snapshot(
        self,
        underlying_csv: str,
        quotes_csv: str,
        *,
        effective_at: str,
        known_at: str,
        max_age: int = 300,
    ) -> OptionChainSnapshot:
        """Return the eligible option quotes and model results at both inclusive UTC cutoffs."""
        underlying, quotes = _option_inputs(underlying_csv, quotes_csv, effective_at, known_at, max_age)
        header = "\t".join(("marketweft-options", "1", str(len(underlying)), effective_at, known_at, str(max_age)))
        return _option_snapshot(self._invoke(header.encode("ascii") + b"\n" + underlying + quotes, "options"))

    def american_option_valuation(
        self,
        underlying_csv: str,
        quotes_csv: str,
        *,
        contract_id: str,
        effective_at: str,
        known_at: str,
        max_age: int = 300,
        steps: int = 128,
        volatility: float | None = None,
        cash_dividends_csv: str | None = None,
    ) -> AmericanOptionValuation:
        """Price at the specified annual volatility or solve the observed bid–ask midpoint."""
        underlying, quotes = _option_inputs(underlying_csv, quotes_csv, effective_at, known_at, max_age)
        if not isinstance(contract_id, str) or not _IDENTITY.fullmatch(contract_id):
            raise ValueError("Select a valid American contract ID.")
        if type(steps) is not int or not 1 <= steps <= 256:
            raise ValueError("Use 1 to 256 whole pricing steps.")
        if volatility is not None and (type(volatility) not in {float, int} or not 0 <= volatility <= 10):
            raise ValueError("Use annual volatility from 0 to 10.")
        mode = "continuous" if cash_dividends_csv is None else "cash"
        cash = b"" if cash_dividends_csv is None else cash_dividends_csv.encode("utf-8")
        if len(cash) > _MAX_OPTION_DIVIDEND_CSV:
            raise ValueError("Cash dividends CSV must fit within 1 MiB.")
        header = "\t".join(("marketweft-american-option", "1", str(len(underlying)), str(len(quotes)),
                            contract_id, effective_at, known_at, str(max_age), str(steps),
                            "" if volatility is None else str(volatility), mode))
        response = self._invoke(header.encode("ascii") + b"\n" + underlying + quotes + cash, "american-option")
        return _american_option_valuation(response, contract_id)

    def _invoke(self, request: bytes, *arguments: str) -> bytes:
        try:
            process = subprocess.run(
                [self._executable, *arguments], input=request,
                capture_output=True, timeout=self._timeout, check=False,
            )
        except subprocess.TimeoutExpired as exc:
            raise ResearchError("MarketWeft research evaluation timed out.") from exc
        except OSError as exc:
            raise ResearchError("Could not start the MarketWeft research executable.") from exc
        if process.returncode:
            details = process.stderr.decode("utf-8", errors="replace").strip()
            raise ResearchError(details or "MarketWeft research evaluation exited unsuccessfully.")
        return process.stdout
