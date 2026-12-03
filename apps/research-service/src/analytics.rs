use crate::{
    proto::{
        AmericanOptionQuery, AmericanOptionResponse, AppliedDividend, CandlePatternMatch,
        CandlePatternPage, CandlePatternQuery, Close, DividendLedgerEvent, DividendLedgerMovement,
        DividendLedgerPage, DividendLedgerQuery, EquityConcentrationPage, EquityConcentrationQuery,
        EquityConcentrationRow, EquityTargetDriftPage, EquityTargetDriftQuery,
        EquityTargetDriftRow, EquityTargetEvidence, FormulaPage, FormulaQuery, FormulaRow,
        ListingDownsideRiskPage, ListingDownsideRiskQuery, ListingDownsideRiskRow,
        MacroCalendarPage, MacroCalendarQuery, MacroCalendarRow, MarketBreadthSeriesPage,
        MarketBreadthSeriesPoint, MarketBreadthSeriesQuery, MonthlyReturnsClose,
        MonthlyReturnsPage, MonthlyReturnsQuery, MonthlyReturnsRow, ObservedSessionTotalReturnLeg,
        ObservedSessionTotalReturnLegRow, ObservedSessionTotalReturnRow,
        ObservedSessionTotalReturnsPage, ObservedSessionTotalReturnsQuery, OptionModel, OptionPage,
        OptionQuery, OptionRow, OptionUnderlying, PortfolioAllocationListing,
        PortfolioAllocationQuery, PortfolioAllocationResponse, PortfolioAllocationSample,
        PortfolioFxPage, PortfolioFxQuery, PortfolioFxRate, PortfolioFxRow,
        PortfolioScenarioCoverage, PortfolioScenarioPath, PortfolioScenarioPercentiles,
        PortfolioScenariosPage, PortfolioScenariosQuery, RankComparisonLeg, RankComparisonPage,
        RankComparisonQuery, RankComparisonRow, RecordedMarkoutLevel, RecordedMarkoutQuote,
        RecordedNotionalBar, RecordedNotionalBarsPage, RecordedNotionalBarsQuery,
        RecordedPriceProfilePage, RecordedPriceProfileQuery, RecordedProfileArea,
        RecordedProfileLevel, RecordedTradeMarkoutRow, RecordedTradeMarkoutsPage,
        RecordedTradeMarkoutsQuery, RecordedTradePrint, RecordedTradePrintsPage,
        RecordedTradePrintsQuery, ReturnDistributionBin, ReturnDistributionPage,
        ReturnDistributionQuery, ScreenBreadth, ScreenPage, ScreenQuery, ScreenRow,
        SectorClassification, SectorHeatmapGroup, SectorHeatmapListing, SectorHeatmapPage,
        SectorHeatmapQuery, SectorTotalReturnComparisonPage, SectorTotalReturnComparisonQuery,
        SectorTotalReturnHeatmapGroup, SectorTotalReturnHeatmapListing,
        SectorTotalReturnHeatmapPage, SectorTotalReturnHeatmapQuery, SectorValuationGroup,
        SectorValuationListing, SectorValuationPage, SectorValuationQuery, SessionCloseObservation,
        SessionRelativeVolumePage, SessionRelativeVolumeQuery, SessionRelativeVolumeRow,
        SessionTotalReturnComparisonPage, SessionTotalReturnComparisonQuery,
        SessionTotalReturnComparisonRow, SessionTotalReturnRow, SessionTotalReturnsPage,
        SessionTotalReturnsQuery, SessionWeekdayDistribution, SessionWeekdayReturnRow,
        SessionWeekdayReturnsPage, SessionWeekdayReturnsQuery, SessionWeekdaySummary,
        UniverseReturnComparisonLeg, UniverseReturnComparisonMembership,
        UniverseReturnComparisonPage, UniverseReturnComparisonQuery, UniverseReturnComparisonRow,
        UniverseTotalReturnPage, UniverseTotalReturnRankRow, UniverseTotalReturnScreenQuery,
        UniverseTotalReturnWindow, UniverseValuationPage, UniverseValuationQuery,
        UniverseValuationRankRow, ValuationFiling, ValuationIssuerLink, ValuationMarketCap,
    },
    ApiError,
};
use axum::http::StatusCode;
use marketweft_core::{
    monthly_returns, observed_candle_patterns, observed_return_distribution, parse_csv,
    parse_dividend_positions, parse_dividends, parse_exact_utc, parse_replay_dividends,
    parse_sessions, parse_universe, screen_sector_valuation, screen_universe_valuation,
    session_relative_volume, AmericanValuationRequest, Bar, BestQuote, CashOptionError,
    Classification, DepthStatus, DepthTape, DividendKind, EquityTargetBook, ExerciseStyle,
    FinancialBook, Formula, FormulaFunctionDefinition, FormulaLibrary, FxAmount, FxBook,
    Instrument, ListingRiskQuery, MacroCalendar, MarketBreadth, MonthWindow, MonthlyClose,
    ObservedSessionTotalReturn, ObservedSessionTotalReturnSeries, OptionAnalytics, OptionBook,
    OptionSide, PortfolioBook, PortfolioScenarioConfig, PortfolioVarianceQuery, PriceBook,
    PriceObservation, ProfileArea, ProviderHistory, ReportKind, ScenarioAllocation, ScenarioConfig,
    ScreenComparisonLeg, ScreenCutoff, SectorTotalReturnGroup, SectorTotalReturnHeatmap,
    SessionReturnClose, SessionTotalReturn, SessionTotalReturnPriceSource, SessionTotalReturnQuery,
    SessionTotalReturnSeries, StampedDepthLevel, ThreeQuantiles, TradeClassificationConfig,
    TradeTape, UniverseAction, UniverseTotalReturnQuery, UniverseTotalReturnRow,
    UniverseValuationRow, ValuationScreenBasis, ValuationScreenMetric, ValuationScreenQuery,
    FORMULA_VERSION, MAX_AMERICAN_STEPS, MAX_BARS, MAX_CANDLE_PATTERN_HITS,
    MAX_MONTHLY_RETURN_YEARS,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use std::ops::Range;

const MAX_RESULTS: u64 = 1000;
const MAX_REPLAY_SESSIONS: u64 = 10_000;
const MAX_FX_CURRENCIES: usize = 26_usize.pow(3);

#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum ResearchPage {
    Formula(FormulaPage),
    MonthlyReturns(MonthlyReturnsPage),
    ReturnDistribution(ReturnDistributionPage),
    CandlePatterns(CandlePatternPage),
    MacroCalendar(MacroCalendarPage),
    Screen(ScreenPage),
    SectorHeatmap(SectorHeatmapPage),
    SectorTotalReturnHeatmap(SectorTotalReturnHeatmapPage),
    SectorTotalReturnComparison(SectorTotalReturnComparisonPage),
    MarketBreadthSeries(MarketBreadthSeriesPage),
    UniverseTotalReturn(UniverseTotalReturnPage),
    UniverseValuation(UniverseValuationPage),
    SectorValuation(SectorValuationPage),
    UniverseReturnComparison(UniverseReturnComparisonPage),
    RankComparison(RankComparisonPage),
    RecordedNotionalBars(RecordedNotionalBarsPage),
    RecordedTradePrints(RecordedTradePrintsPage),
    RecordedPriceProfile(RecordedPriceProfilePage),
    RecordedTradeMarkouts(RecordedTradeMarkoutsPage),
    DividendLedger(DividendLedgerPage),
    SessionRelativeVolume(SessionRelativeVolumePage),
    SessionTotalReturns(SessionTotalReturnsPage),
    SessionTotalReturnComparison(SessionTotalReturnComparisonPage),
    ObservedSessionTotalReturns(ObservedSessionTotalReturnsPage),
    SessionWeekdayReturns(SessionWeekdayReturnsPage),
    ListingDownsideRisk(ListingDownsideRiskPage),
    PortfolioAllocation(PortfolioAllocationResponse),
    PortfolioScenarios(PortfolioScenariosPage),
    PortfolioFx(PortfolioFxPage),
    EquityConcentration(EquityConcentrationPage),
    EquityTargetDrift(EquityTargetDriftPage),
    Options(OptionPage),
    AmericanOption(AmericanOptionResponse),
}

impl From<SessionReturnClose> for Close {
    fn from(close: SessionReturnClose) -> Self {
        Self {
            ticks: close.ticks.to_string(),
            observed_at: close.at,
        }
    }
}

impl From<&SessionTotalReturn> for SessionTotalReturnRow {
    fn from(row: &SessionTotalReturn) -> Self {
        Self {
            trading_date: row.trading_date,
            closed_at: row.closed_at,
            prior: row.prior.map(Close::from),
            current: row.current.map(Close::from),
            split_numerator: row.split_numerator.to_string(),
            split_denominator: row.split_denominator.to_string(),
            split_count: u32::from(row.split_count),
            dividend_count: u32::from(row.dividend_count),
            split_report_at: row.split_report_at,
            dividend_report_at: row.dividend_report_at,
            cash_ticks: row.cash_ticks.map(|value| value.to_string()),
            percent: row.percent.map(|value| value.to_string()),
            index_ticks: row.index_ticks.map(|value| value.to_string()),
            status: row.status.as_str().to_owned(),
        }
    }
}

impl From<marketweft_core::SessionCloseObservation> for SessionCloseObservation {
    fn from(observation: marketweft_core::SessionCloseObservation) -> Self {
        Self {
            bar_at: observation.bar_at,
            observed_at: observation.observed_at,
            action: if observation.withdrawn {
                "withdraw"
            } else {
                "upsert"
            }
            .into(),
        }
    }
}

impl From<&ObservedSessionTotalReturn> for ObservedSessionTotalReturnLegRow {
    fn from(row: &ObservedSessionTotalReturn) -> Self {
        Self {
            total_return: Some(SessionTotalReturnRow::from(&row.row)),
            prior_price_observation: row
                .prior_price_observation
                .map(SessionCloseObservation::from),
            current_price_observation: row
                .current_price_observation
                .map(SessionCloseObservation::from),
        }
    }
}

impl From<MonthlyClose> for MonthlyReturnsClose {
    fn from(close: MonthlyClose) -> Self {
        Self {
            at: close.at,
            ticks: close.ticks.to_string(),
        }
    }
}

pub(crate) fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    input: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(input).map(Some)
}

pub(crate) fn first_page<T>(
    run: impl FnOnce(&mut dyn FnMut(T) -> bool) -> Result<(), ApiError>,
) -> Result<T, ApiError> {
    let mut page = None;
    run(&mut |value| {
        page = Some(value);
        false
    })?;
    page.ok_or_else(|| {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Research returned no page.",
        )
    })
}

fn request<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, ApiError> {
    serde_json::from_slice(bytes).map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Invalid JSON or unexpected request fields.",
        )
    })
}

fn analytical_error(message: String) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, message)
}

fn pagination(
    offset: Option<u64>,
    limit: Option<u64>,
    max_offset: u64,
) -> Result<(usize, usize), ApiError> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(200);
    if offset > max_offset || !(1..=MAX_RESULTS).contains(&limit) {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Offset or page size is outside the supported range.",
        ));
    }
    Ok((offset as usize, limit as usize))
}

fn bounds(offset: usize, limit: usize, total: usize) -> (Range<usize>, Option<usize>) {
    let start = offset.min(total);
    let end = (start + limit).min(total);
    (start..end, (end < total).then_some(end))
}

fn pages<T>(
    offset: usize,
    limit: usize,
    total: usize,
    emit: &mut dyn FnMut(T) -> bool,
    render: impl Fn(u32, Range<usize>, Option<u32>) -> T,
) {
    let mut offset = offset;
    loop {
        let (range, next) = bounds(offset, limit, total);
        if !emit(render(offset as u32, range, next.map(|value| value as u32))) {
            break;
        }
        let Some(next) = next else { break };
        offset = next;
    }
}

pub(crate) fn formula(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_formula(request(bytes)?, &mut |page| {
        emit(ResearchPage::Formula(page))
    })
}

pub(crate) fn candle_patterns(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_candle_patterns(request(bytes)?, &mut |page| {
        emit(ResearchPage::CandlePatterns(page))
    })
}

pub(crate) fn evaluate_candle_patterns(
    query: CandlePatternQuery,
    emit: &mut dyn FnMut(CandlePatternPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_CANDLE_PATTERN_HITS as u64)?;
    let known = parse_exact_utc(&query.known_at).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.",
        )
    })?;
    let hits = observed_candle_patterns(
        &query.calendar_csv,
        &query.history_csv,
        &query.selection,
        query.interval_seconds,
        known,
    )
    .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        hits.len(),
        emit,
        |offset, range, next_offset| CandlePatternPage {
            selection: query.selection.clone(),
            interval_seconds: query.interval_seconds,
            known_at: query.known_at.clone(),
            total_hits: hits.len() as u32,
            offset,
            next_offset,
            hits: hits[range]
                .iter()
                .map(|hit| CandlePatternMatch {
                    kind: hit.kind.to_string(),
                    bar_index: hit.bar_index as u32,
                    context_start_index: hit.context_start_index as u32,
                    opened_at: hit.opened_at,
                    context_start_at: hit.context_start_at,
                    observed_at: hit.observed_at,
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn return_distribution(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_return_distribution(request(bytes)?, &mut |page| {
        emit(ResearchPage::ReturnDistribution(page))
    })
}

pub(crate) fn evaluate_return_distribution(
    query: ReturnDistributionQuery,
    emit: &mut dyn FnMut(ReturnDistributionPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_BARS as u64)?;
    let known = parse_exact_utc(&query.known_through).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.",
        )
    })?;
    let bars = parse_csv(&query.history_csv).map_err(analytical_error)?;
    let closes: Vec<_> = bars
        .iter()
        .take_while(|bar| bar.time <= known)
        .map(|bar| (bar.time, Some(bar.close)))
        .collect();
    let report = observed_return_distribution(query.width_basis_points, &closes)
        .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        report.bins.len(),
        emit,
        |offset, range, next_offset| ReturnDistributionPage {
            known_through: query.known_through.clone(),
            width_basis_points: query.width_basis_points,
            pairs: report.pairs,
            unavailable: report.unavailable,
            unchanged: report.unchanged,
            total_bins: report.bins.len() as u32,
            offset,
            next_offset,
            bins: report.bins[range]
                .iter()
                .map(|bin| ReturnDistributionBin {
                    lower: bin.lower.to_string(),
                    upper: bin.upper.to_string(),
                    count: bin.count,
                    first_at: bin.first_at,
                    last_at: bin.last_at,
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn monthly_return_page(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_monthly_returns(request(bytes)?, &mut |page| {
        emit(ResearchPage::MonthlyReturns(page))
    })
}

pub(crate) fn evaluate_monthly_returns(
    query: MonthlyReturnsQuery,
    emit: &mut dyn FnMut(MonthlyReturnsPage) -> bool,
) -> Result<(), ApiError> {
    let limit = query.limit.unwrap_or(60);
    if limit > 120 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Monthly returns page size must be 1–120.",
        ));
    }
    let (offset, limit) = pagination(
        query.offset,
        Some(limit),
        12 * u64::from(MAX_MONTHLY_RETURN_YEARS),
    )?;
    let through = parse_exact_utc(&query.observed_through).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.",
        )
    })?;
    let (first, last) = u16::try_from(query.first_year)
        .ok()
        .zip(u16::try_from(query.last_year).ok())
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::BAD_REQUEST,
                "Choose up to 30 consecutive UTC calendar years between 0001 and 9999.",
            )
        })?;
    let bars = parse_csv(&query.history_csv).map_err(analytical_error)?;
    let rows = monthly_returns(first, last, through, &bars).map_err(analytical_error)?;
    pages(
        offset,
        limit,
        rows.len(),
        emit,
        |offset, range, next_offset| MonthlyReturnsPage {
            first_year: query.first_year,
            last_year: query.last_year,
            observed_through: query.observed_through.clone(),
            total_rows: rows.len() as u32,
            offset,
            next_offset,
            rows: rows[range]
                .iter()
                .map(|row| MonthlyReturnsRow {
                    year: u32::from(row.year),
                    month: u32::from(row.month),
                    window: match row.window {
                        MonthWindow::Complete => "complete",
                        MonthWindow::MonthToDate => "month-to-date",
                        MonthWindow::Future => "future",
                    }
                    .into(),
                    prior: row.prior.map(Into::into),
                    current: row.current.map(Into::into),
                    percent_micros: row.percent.map(|value| value.to_string()),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn macro_calendar(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_macro_calendar(request(bytes)?, &mut |page| {
        emit(ResearchPage::MacroCalendar(page))
    })
}

pub(crate) fn evaluate_macro_calendar(
    query: MacroCalendarQuery,
    emit: &mut dyn FnMut(MacroCalendarPage) -> bool,
) -> Result<(), ApiError> {
    let limit = query.limit.unwrap_or(100);
    if !(1..=250).contains(&limit) {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Economic calendar page size must be 1–250.",
        ));
    }
    let (offset, limit) = pagination(query.offset, Some(limit), 10_000)?;
    let (published, known) = parse_exact_utc(&query.published_through)
        .zip(parse_exact_utc(&query.known_at))
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::BAD_REQUEST,
                "Use YYYY-MM-DDTHH:MM:SSZ publication and knowledge cutoffs.",
            )
        })?;
    let calendar = MacroCalendar::parse(&query.csv).map_err(analytical_error)?;
    let releases = calendar.as_of(published, known);
    let evidence: Vec<_> = releases
        .iter()
        .flat_map(|release| {
            release
                .schedule
                .into_iter()
                .chain(release.forecast)
                .chain(release.actual_history.iter().copied())
                .map(move |record| (release, record))
        })
        .collect();
    pages(
        offset,
        limit,
        evidence.len(),
        emit,
        |offset, range, next_offset| MacroCalendarPage {
            published_through: query.published_through.clone(),
            known_at: query.known_at.clone(),
            total_releases: releases.len() as u32,
            total_rows: evidence.len() as u32,
            offset,
            next_offset,
            rows: evidence[range]
                .iter()
                .map(|(release, record)| MacroCalendarRow {
                    release_id: release.release_id.into(),
                    series_id: release.series_id.into(),
                    reference_date: release.reference_date,
                    unit: release.unit.into(),
                    record_id: record.record_id.clone(),
                    kind: match record.kind {
                        ReportKind::Schedule => "schedule",
                        ReportKind::Forecast => "forecast",
                        ReportKind::Actual => "actual",
                        ReportKind::Revision => "revision",
                    }
                    .into(),
                    published_at: record.published_at,
                    observed_at: record.observed_at,
                    scheduled_at: record.scheduled_at,
                    value_ticks: record.value.map(|value| value.to_string()),
                    supersedes: record.supersedes.clone(),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn evaluate_formula(
    params: FormulaQuery,
    emit: &mut dyn FnMut(FormulaPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(params.offset, params.limit, 100_000)?;
    if params.functions.len() > 16 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply at most 16 formula functions.",
        ));
    }
    let compiled = if params.functions.is_empty() {
        Formula::compile(&params.formula)
    } else {
        let names: Vec<Vec<&str>> = params
            .functions
            .iter()
            .map(|definition| definition.parameters.iter().map(String::as_str).collect())
            .collect();
        let definitions: Vec<_> = params
            .functions
            .iter()
            .zip(&names)
            .map(|(definition, parameters)| FormulaFunctionDefinition {
                name: &definition.name,
                parameters,
                body: &definition.body,
            })
            .collect();
        FormulaLibrary::new(&definitions).and_then(|library| library.compile(&params.formula))
    }
    .map_err(analytical_error)?;
    let bars = parse_csv(&params.history_csv).map_err(analytical_error)?;
    let end = params.observed_through.map_or(bars.len(), |time| {
        bars.partition_point(|bar| bar.time <= time)
    });
    let visible = &bars[..end];
    let values = compiled.evaluate(visible).map_err(analytical_error)?;
    pages(offset, limit, end, emit, |offset, range, next_offset| {
        FormulaPage {
            language_version: FORMULA_VERSION,
            total_rows: end as u32,
            offset,
            next_offset,
            rows: visible[range.clone()]
                .iter()
                .zip(&values[range])
                .map(|(bar, value)| FormulaRow {
                    observed_at: bar.time,
                    value_ticks: value.map(|number| number.to_string()),
                })
                .collect(),
        }
    });
    Ok(())
}

fn membership_state(action: UniverseAction) -> &'static str {
    match action {
        UniverseAction::Add => "member",
        UniverseAction::Remove => "removed",
        UniverseAction::Delist => "delisted",
        UniverseAction::Cancel => "cancelled",
    }
}

impl From<&ScreenComparisonLeg<'_>> for RankComparisonLeg {
    fn from(leg: &ScreenComparisonLeg<'_>) -> Self {
        Self {
            status: leg
                .membership
                .map(|change| membership_state(change.action).to_owned()),
            change_id: leg.membership.map(|change| change.change_id.clone()),
            effective_at: leg.membership.map(|change| change.effective_at),
            observed_at: leg.membership.map(|change| change.observed_at),
            rank: leg.rank.map(|rank| rank as u32),
            return_units: leg.return_units.map(|units| units.to_string()),
            baseline: close(leg.baseline),
            current: close(leg.current),
            baseline_withdrawn_at: leg.baseline_withdrawn_at,
            current_withdrawn_at: leg.current_withdrawn_at,
        }
    }
}

pub(crate) fn universe_valuation(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_universe_valuation(request(bytes)?, &mut |page| {
        emit(ResearchPage::UniverseValuation(page))
    })
}

pub(crate) fn evaluate_universe_valuation(
    query: UniverseValuationQuery,
    emit: &mut dyn FnMut(UniverseValuationPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, 5000)?;
    let options = valuation_options(
        &query.effective_at,
        &query.known_at,
        &query.metric,
        &query.basis,
    )?;
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let book = FinancialBook::parse(&query.filings_csv, &query.capitalization_csv)
        .map_err(analytical_error)?;
    let rows = screen_universe_valuation(&universe, &book, &query.issuer_links_csv, options)
        .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        rows.len(),
        emit,
        |offset, range, next_offset| UniverseValuationPage {
            universe: universe.name().to_owned(),
            effective_at: query.effective_at.clone(),
            known_at: query.known_at.clone(),
            metric: query.metric.clone(),
            basis: query.basis.clone(),
            total_rows: rows.len() as u32,
            offset,
            next_offset,
            rows: rows[range]
                .iter()
                .map(UniverseValuationRankRow::from)
                .collect(),
        },
    );
    Ok(())
}

fn valuation_options(
    effective: &str,
    known: &str,
    metric: &str,
    basis: &str,
) -> Result<ValuationScreenQuery, ApiError> {
    let [Some(effective_at), Some(known_at)] = [effective, known].map(parse_exact_utc) else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ valuation and knowledge cutoffs.",
        ));
    };
    Ok(ValuationScreenQuery {
        effective_at,
        known_at,
        metric: ValuationScreenMetric::parse(metric).map_err(analytical_error)?,
        basis: ValuationScreenBasis::parse(basis).map_err(analytical_error)?,
    })
}

impl From<&UniverseValuationRow<'_>> for UniverseValuationRankRow {
    fn from(row: &UniverseValuationRow<'_>) -> Self {
        let amount = |ticks: Option<i128>| ticks.map(|ticks| ticks.to_string());
        Self {
            listing_id: row.membership.listing_id.clone(),
            instrument: row.membership.instrument.to_string(),
            membership_change_id: row.membership.change_id.clone(),
            membership_effective_at: row.membership.effective_at,
            membership_observed_at: row.membership.observed_at,
            issuer_link: row.issuer_link.map(|link| ValuationIssuerLink {
                issuer_id: link.issuer_id.map(str::to_owned),
                effective_at: link.effective_at,
                observed_at: link.observed_at,
            }),
            rank: row.rank.map(|rank| rank as u32),
            status: row.status.as_str().to_owned(),
            multiple_ticks: amount(row.multiple_ticks),
            denominator_ticks: amount(row.denominator_ticks),
            market_cap: row.market_cap.map(|cap| ValuationMarketCap {
                source_id: cap.source_id.clone(),
                at: cap.at,
                observed_at: cap.observed_at,
                currency: cap.currency.clone(),
                ticks: cap.ticks.to_string(),
            }),
            filings: row
                .filings
                .iter()
                .map(|filing| ValuationFiling {
                    source_id: filing.source_id.clone(),
                    fiscal_start: filing.fiscal_start,
                    fiscal_end: filing.fiscal_end,
                    published_at: filing.published_at,
                    observed_at: filing.observed_at,
                    currency: filing.currency.clone(),
                    revenue: amount(filing.revenue),
                    common_net_income: amount(filing.common_net_income),
                    common_equity: amount(filing.common_equity),
                    operating_cash_flow: amount(filing.operating_cash_flow),
                })
                .collect(),
        }
    }
}

pub(crate) fn sector_valuation(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_valuation(request(bytes)?, &mut |page| {
        emit(ResearchPage::SectorValuation(page))
    })
}

pub(crate) fn evaluate_sector_valuation(
    query: SectorValuationQuery,
    emit: &mut dyn FnMut(SectorValuationPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, 5000)?;
    let options = valuation_options(
        &query.effective_at,
        &query.known_at,
        &query.metric,
        &query.basis,
    )?;
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let book = FinancialBook::parse(&query.filings_csv, &query.capitalization_csv)
        .map_err(analytical_error)?;
    let report = screen_sector_valuation(
        &universe,
        &book,
        &query.issuer_links_csv,
        &query.sectors_csv,
        options,
    )
    .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        report.member_count,
        emit,
        |offset, range, next_offset| {
            let mut position = 0;
            let groups = report
                .groups
                .iter()
                .filter_map(|group| {
                    let start = position;
                    position += group.listings.len();
                    let from = range.start.max(start);
                    let to = range.end.min(position);
                    (from < to).then(|| SectorValuationGroup {
                        sector: group.sector.clone(),
                        member_count: group.listings.len() as u32,
                        covered_count: group.covered_count as u32,
                        median_ticks: group.median_ticks.map(|value| value.to_string()),
                        listings: group.listings[from - start..to - start]
                            .iter()
                            .map(|listing| SectorValuationListing {
                                ranking: Some(UniverseValuationRankRow::from(&listing.ranking)),
                                sector_rank: listing.sector_rank.map(|rank| rank as u32),
                                classification_effective_at: listing
                                    .classification
                                    .as_ref()
                                    .map(|row| row.effective_at),
                                classification_observed_at: listing
                                    .classification
                                    .as_ref()
                                    .map(|row| row.observed_at),
                            })
                            .collect(),
                    })
                })
                .collect();
            SectorValuationPage {
                universe: universe.name().to_owned(),
                effective_at: query.effective_at.clone(),
                known_at: query.known_at.clone(),
                metric: query.metric.clone(),
                basis: query.basis.clone(),
                total_rows: report.member_count as u32,
                covered_count: report.covered_count as u32,
                offset,
                next_offset,
                groups,
            }
        },
    );
    Ok(())
}

pub(crate) fn universe_total_return(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_universe_total_return(request(bytes)?, &mut |page| {
        emit(ResearchPage::UniverseTotalReturn(page))
    })
}

pub(crate) fn universe_net_total_return(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_universe_net_total_return(request(bytes)?, &mut |page| {
        emit(ResearchPage::UniverseTotalReturn(page))
    })
}

pub(crate) fn evaluate_universe_total_return(
    query: UniverseTotalReturnScreenQuery,
    emit: &mut dyn FnMut(UniverseTotalReturnPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_universe_returns(query, emit, false)
}

pub(crate) fn evaluate_universe_net_total_return(
    query: UniverseTotalReturnScreenQuery,
    emit: &mut dyn FnMut(UniverseTotalReturnPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_universe_returns(query, emit, true)
}

fn evaluate_universe_returns(
    query: UniverseTotalReturnScreenQuery,
    emit: &mut dyn FnMut(UniverseTotalReturnPage) -> bool,
    reported_net: bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, 5000)?;
    let params = universe_return_query(
        &query.calendar_csv,
        &query.currency,
        [&query.baseline_at, &query.effective_at, &query.known_at],
        query.splits_csv.as_deref(),
        query.dividends_csv.as_deref(),
    )?;
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &query.prices_csv).map_err(analytical_error)?;
    let rows = if reported_net {
        prices.net_total_return_screen(params)
    } else {
        prices.total_return_screen(params)
    }
    .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        rows.len(),
        emit,
        |offset, range, next_offset| UniverseTotalReturnPage {
            universe: universe.name().to_owned(),
            currency: query.currency.clone(),
            baseline_at: query.baseline_at.clone(),
            effective_at: query.effective_at.clone(),
            known_at: query.known_at.clone(),
            total_rows: rows.len() as u32,
            offset,
            next_offset,
            rows: rows[range]
                .iter()
                .map(UniverseTotalReturnRankRow::from)
                .collect(),
        },
    );
    Ok(())
}

fn universe_return_query<'a>(
    calendar_csv: &'a str,
    currency: &'a str,
    cutoffs: [&str; 3],
    splits_csv: Option<&'a str>,
    dividends_csv: Option<&'a str>,
) -> Result<UniverseTotalReturnQuery<'a>, ApiError> {
    let [Some(baseline_at), Some(effective_at), Some(known_at)] = cutoffs.map(parse_exact_utc)
    else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ baseline, effective and known cutoffs.",
        ));
    };
    Ok(UniverseTotalReturnQuery {
        calendar_csv,
        currency,
        baseline_at,
        effective_at,
        known_at,
        splits_csv: splits_csv.filter(|csv| !csv.is_empty()),
        dividends_csv: dividends_csv.filter(|csv| !csv.is_empty()),
    })
}

impl From<&UniverseTotalReturnRow<'_>> for UniverseTotalReturnRankRow {
    fn from(row: &UniverseTotalReturnRow<'_>) -> Self {
        Self {
            listing_id: row.listing.listing_id.clone(),
            instrument: row.listing.instrument.to_string(),
            membership_change_id: row.listing.change_id.clone(),
            membership_effective_at: row.listing.effective_at,
            membership_observed_at: row.listing.observed_at,
            rank: row.rank.map(|rank| rank as u32),
            status: row.status.as_str().to_owned(),
            missing_close_at: row.missing_close_at,
            missing_close_withdrawn_at: row.missing_close_withdrawn_at,
            missing_withholding_at: row.missing_withholding_at,
            baseline: close(row.baseline),
            current: close(row.current),
            window: row.window.as_ref().map(|window| UniverseTotalReturnWindow {
                index_ticks: window.index.to_string(),
                percent_ticks: window.percent.to_string(),
                split_count: window.split_count,
                dividend_count: window.dividend_count,
                split_report_at: window.split_report_at,
                dividend_report_at: window.dividend_report_at,
            }),
        }
    }
}

pub(crate) fn universe_total_return_comparison(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_universe_total_return_comparison(request(bytes)?, &mut |page| {
        emit(ResearchPage::UniverseReturnComparison(page))
    })
}

pub(crate) fn evaluate_universe_total_return_comparison(
    query: UniverseReturnComparisonQuery,
    emit: &mut dyn FnMut(UniverseReturnComparisonPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_universe_return_comparison(query, emit, false)
}

pub(crate) fn universe_net_total_return_comparison(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_universe_net_total_return_comparison(request(bytes)?, &mut |page| {
        emit(ResearchPage::UniverseReturnComparison(page))
    })
}

pub(crate) fn evaluate_universe_net_total_return_comparison(
    query: UniverseReturnComparisonQuery,
    emit: &mut dyn FnMut(UniverseReturnComparisonPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_universe_return_comparison(query, emit, true)
}

fn evaluate_universe_return_comparison(
    query: UniverseReturnComparisonQuery,
    emit: &mut dyn FnMut(UniverseReturnComparisonPage) -> bool,
    reported_net: bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, 5000)?;
    let before = universe_return_query(
        &query.calendar_csv,
        &query.currency,
        [
            &query.baseline_at,
            &query.before_effective_at,
            &query.before_known_at,
        ],
        query.splits_csv.as_deref(),
        query.dividends_csv.as_deref(),
    )?;
    let [Some(effective_at), Some(known_at)] =
        [&query.after_effective_at, &query.after_known_at].map(|cutoff| parse_exact_utc(cutoff))
    else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ after effective and known cutoffs.",
        ));
    };
    let after = ScreenCutoff {
        effective_at,
        known_at,
    };
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let book = PriceBook::parse(&universe, &query.prices_csv).map_err(analytical_error)?;
    let rows = if reported_net {
        book.compare_net_total_return_ranks(before, after)
    } else {
        book.compare_total_return_ranks(before, after)
    }
    .map_err(analytical_error)?;
    let leg = |entry: &marketweft_core::UniverseTotalReturnComparisonLeg<'_>| {
        UniverseReturnComparisonLeg {
            membership: entry
                .membership
                .map(|change| UniverseReturnComparisonMembership {
                    state: membership_state(change.action).to_owned(),
                    change_id: change.change_id.clone(),
                    effective_at: change.effective_at,
                    observed_at: change.observed_at,
                }),
            ranking: entry.ranking.as_ref().map(UniverseTotalReturnRankRow::from),
        }
    };
    pages(
        offset,
        limit,
        rows.len(),
        emit,
        |offset, range, next_offset| UniverseReturnComparisonPage {
            universe: universe.name().to_owned(),
            currency: query.currency.clone(),
            baseline_at: query.baseline_at.clone(),
            before_effective_at: query.before_effective_at.clone(),
            before_known_at: query.before_known_at.clone(),
            after_effective_at: query.after_effective_at.clone(),
            after_known_at: query.after_known_at.clone(),
            total_rows: rows.len() as u32,
            offset,
            next_offset,
            rows: rows[range]
                .iter()
                .map(|row| UniverseReturnComparisonRow {
                    listing_id: row.listing.listing_id.clone(),
                    instrument: row.listing.instrument.to_string(),
                    before: Some(leg(&row.before)),
                    after: Some(leg(&row.after)),
                    rank_move: row.rank_move,
                    return_change_ticks: row.return_change.map(|ticks| ticks.to_string()),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn rank_comparison(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_rank_comparison(request(bytes)?, &mut |page| {
        emit(ResearchPage::RankComparison(page))
    })
}

pub(crate) fn evaluate_rank_comparison(
    params: RankComparisonQuery,
    emit: &mut dyn FnMut(RankComparisonPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(params.offset, params.limit, 5000)?;
    let time = |input: &str| {
        parse_exact_utc(input).ok_or_else(|| {
            ApiError::new(
                StatusCode::BAD_REQUEST,
                "Supply exact baseline, before and after UTC times.",
            )
        })
    };
    let baseline = time(&params.baseline_at)?;
    let before = ScreenCutoff {
        effective_at: time(&params.before_effective_at)?,
        known_at: time(&params.before_known_at)?,
    };
    let after = ScreenCutoff {
        effective_at: time(&params.after_effective_at)?,
        known_at: time(&params.after_known_at)?,
    };
    let universe = parse_universe(&params.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &params.prices_csv).map_err(analytical_error)?;
    let rows = prices
        .compare_ranks(baseline, before, after)
        .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        rows.len(),
        emit,
        |offset, range, next_offset| RankComparisonPage {
            universe: universe.name().to_owned(),
            baseline_at: params.baseline_at.clone(),
            before_effective_at: params.before_effective_at.clone(),
            before_known_at: params.before_known_at.clone(),
            after_effective_at: params.after_effective_at.clone(),
            after_known_at: params.after_known_at.clone(),
            total_rows: rows.len() as u32,
            offset,
            next_offset,
            rows: rows[range]
                .iter()
                .map(|row| RankComparisonRow {
                    listing_id: row.listing.listing_id.clone(),
                    instrument: row.listing.instrument.to_string(),
                    before: Some(RankComparisonLeg::from(&row.before)),
                    after: Some(RankComparisonLeg::from(&row.after)),
                    rank_move: row.rank_move,
                })
                .collect(),
        },
    );
    Ok(())
}

fn close(price: Option<PriceObservation>) -> Option<Close> {
    price.map(|price| Close {
        ticks: price.ticks.to_string(),
        observed_at: price.observed_at,
    })
}

pub(crate) fn equity_concentration(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_equity_concentration(request(bytes)?, &mut |page| {
        emit(ResearchPage::EquityConcentration(page))
    })
}

pub(crate) fn evaluate_equity_concentration(
    query: EquityConcentrationQuery,
    emit: &mut dyn FnMut(EquityConcentrationPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, 1_000)?;
    let Some((effective, known)) =
        parse_exact_utc(&query.effective_at).zip(parse_exact_utc(&query.known_at))
    else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ equity concentration cutoffs.",
        ));
    };
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let book = PortfolioBook::parse(&universe, &query.holdings_csv, &query.prices_csv, "")
        .map_err(analytical_error)?;
    let groups = book.as_of(effective, known).equity_concentration();
    let rows: Vec<_> = groups
        .into_iter()
        .flat_map(|group| {
            let gross = group.gross_mark.map(|mark| mark.to_string());
            group
                .positions
                .into_iter()
                .map(move |row| EquityConcentrationRow {
                    currency: group.currency.map(str::to_owned),
                    gross_mark_ticks: gross.clone(),
                    listing_id: row.listing_id.to_owned(),
                    mark_ticks: row.mark.map(|mark| mark.to_string()),
                    rank: row.rank.map(|rank| rank as u32),
                    weight_micros: row.weight_micros.map(|weight| weight.to_string()),
                })
        })
        .collect();
    pages(
        offset,
        limit,
        rows.len(),
        emit,
        |offset, range, next_offset| EquityConcentrationPage {
            effective_at: query.effective_at.clone(),
            known_at: query.known_at.clone(),
            total_rows: rows.len() as u32,
            offset,
            next_offset,
            rows: rows[range].to_vec(),
        },
    );
    Ok(())
}

pub(crate) fn equity_target_drift(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_equity_target_drift(request(bytes)?, &mut |page| {
        emit(ResearchPage::EquityTargetDrift(page))
    })
}

pub(crate) fn evaluate_equity_target_drift(
    query: EquityTargetDriftQuery,
    emit: &mut dyn FnMut(EquityTargetDriftPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, 11_000)?;
    let Some((effective, known)) =
        parse_exact_utc(&query.effective_at).zip(parse_exact_utc(&query.known_at))
    else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ equity target cutoffs.",
        ));
    };
    let terms = query.terms_csv.as_deref().unwrap_or_default();
    if terms.len() > 1024 * 1024 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Equity target delisting terms exceed 1 MiB.",
        ));
    }
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let book = PortfolioBook::parse(&universe, &query.holdings_csv, &query.prices_csv, terms)
        .map_err(analytical_error)?;
    let targets =
        EquityTargetBook::parse(&universe, &query.targets_csv).map_err(analytical_error)?;
    let snapshot = book.as_of(effective, known);
    let rows = targets.drift_as_of(&snapshot).map_err(analytical_error)?;
    pages(
        offset,
        limit,
        rows.len(),
        emit,
        |offset, range, next_offset| EquityTargetDriftPage {
            effective_at: query.effective_at.clone(),
            known_at: query.known_at.clone(),
            total_rows: rows.len() as u32,
            offset,
            next_offset,
            rows: rows[range]
                .iter()
                .map(|row| EquityTargetDriftRow {
                    currency: row.currency.map(str::to_owned),
                    listing_id: row.listing_id.to_owned(),
                    in_equity: row.actual.is_some(),
                    actual_weight_micros: row
                        .actual
                        .and_then(|actual| actual.weight_micros)
                        .map(|weight| weight.to_string()),
                    target: row.target.map(|target| EquityTargetEvidence {
                        effective_at: target.effective_at,
                        observed_at: target.observed_at,
                        weight_micros: target.weight_micros.map(|weight| weight.to_string()),
                    }),
                    drift_micros: row.drift_micros.map(|drift| drift.to_string()),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn portfolio_fx(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_portfolio_fx(request(bytes)?, &mut |page| {
        emit(ResearchPage::PortfolioFx(page))
    })
}

pub(crate) fn evaluate_portfolio_fx(
    query: PortfolioFxQuery,
    emit: &mut dyn FnMut(PortfolioFxPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_FX_CURRENCIES as u64)?;
    let Some((effective, known)) =
        parse_exact_utc(&query.effective_at).zip(parse_exact_utc(&query.known_at))
    else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ portfolio FX cutoffs.",
        ));
    };
    if query.amounts.len() > MAX_FX_CURRENCIES {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply each source currency subtotal once.",
        ));
    }
    let amounts = query
        .amounts
        .iter()
        .map(|amount| {
            let subtotal = amount.subtotal_ticks.parse().map_err(|_| {
                ApiError::new(
                    StatusCode::BAD_REQUEST,
                    "Supply signed 128-bit subtotals in integer millionths as decimal text.",
                )
            })?;
            Ok(FxAmount {
                currency: &amount.currency,
                subtotal,
            })
        })
        .collect::<Result<Vec<_>, ApiError>>()?;
    let book = FxBook::parse(&query.rates_csv).map_err(analytical_error)?;
    let report = book
        .translate_as_of(&query.reporting_currency, effective, known, &amounts)
        .map_err(analytical_error)?;
    let known_subtotal_ticks = report.known_subtotal.map(|amount| amount.to_string());
    pages(
        offset,
        limit,
        report.rows.len(),
        emit,
        |offset, range, next_offset| PortfolioFxPage {
            effective_at: query.effective_at.clone(),
            known_at: query.known_at.clone(),
            reporting_currency: report.reporting_currency.clone(),
            known_subtotal_ticks: known_subtotal_ticks.clone(),
            total_rows: report.rows.len() as u32,
            offset,
            next_offset,
            rows: report.rows[range]
                .iter()
                .map(|row| PortfolioFxRow {
                    currency: row.currency.clone(),
                    subtotal_ticks: row.subtotal.to_string(),
                    converted_ticks: row.converted.map(|amount| amount.to_string()),
                    rate: row.rate.as_ref().map(|rate| PortfolioFxRate {
                        base_currency: rate.base_currency.clone(),
                        quote_currency: rate.quote_currency.clone(),
                        rate_at: rate.rate_at,
                        observed_at: rate.observed_at,
                        rate_ticks: rate.rate_ticks.to_string(),
                        inverted: rate.inverted,
                    }),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn recorded_notional_bars(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_recorded_notional_bars(request(bytes)?, &mut |page| {
        emit(ResearchPage::RecordedNotionalBars(page))
    })
}

fn recorded_history_settings(
    identity: &str,
    known_at: Option<&str>,
) -> Result<(Instrument, Option<i64>), ApiError> {
    let Some((venue, symbol)) = identity.split_once(':') else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use a canonical recorded instrument.",
        ));
    };
    let instrument = Instrument::new(venue, symbol).map_err(analytical_error)?;
    if instrument.to_string() != identity {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use a canonical recorded instrument.",
        ));
    }
    let cutoff = known_at
        .map(|time| {
            parse_exact_utc(time).ok_or_else(|| {
                ApiError::new(
                    StatusCode::BAD_REQUEST,
                    "Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.",
                )
            })
        })
        .transpose()?;
    Ok((instrument, cutoff))
}

pub(crate) fn evaluate_recorded_notional_bars(
    query: RecordedNotionalBarsQuery,
    emit: &mut dyn FnMut(RecordedNotionalBarsPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_BARS as u64)?;
    let (instrument, cutoff) =
        recorded_history_settings(&query.instrument, query.known_at.as_deref())?;
    let target = i64::try_from(query.target_notional_ticks)
        .map_err(|_| analytical_error("Use a positive six-place notional target.".into()))?;
    let bars = TradeTape::parse_execution(&query.trades_csv, &instrument)
        .and_then(|tape| tape.notional_bars(target, cutoff))
        .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        bars.len(),
        emit,
        |offset, range, next_offset| RecordedNotionalBarsPage {
            instrument: query.instrument.clone(),
            target_notional_ticks: query.target_notional_ticks,
            known_at: query.known_at.clone(),
            total_bars: bars.len() as u32,
            offset,
            next_offset,
            bars: bars[range]
                .iter()
                .map(|row| RecordedNotionalBar {
                    first_observed_at: row.bar.time,
                    available_at: row.available_at,
                    first_sequence: row.first_sequence.to_string(),
                    last_sequence: row.last_sequence.to_string(),
                    observed_trades: row.observed_trades,
                    complete: row.complete(),
                    gross_notional_trillionths: row.gross_notional.to_string(),
                    open_ticks: row.bar.open.to_string(),
                    high_ticks: row.bar.high.to_string(),
                    low_ticks: row.bar.low.to_string(),
                    close_ticks: row.bar.close.to_string(),
                    volume_ticks: row.bar.volume.to_string(),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn recorded_trade_prints(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_recorded_trade_prints(request(bytes)?, &mut |page| {
        emit(ResearchPage::RecordedTradePrints(page))
    })
}

pub(crate) fn evaluate_recorded_trade_prints(
    query: RecordedTradePrintsQuery,
    emit: &mut dyn FnMut(RecordedTradePrintsPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_BARS as u64)?;
    let (instrument, cutoff) =
        recorded_history_settings(&query.instrument, query.known_at.as_deref())?;
    let tape =
        TradeTape::parse_execution(&query.trades_csv, &instrument).map_err(analytical_error)?;
    let prints = tape
        .recorded_prints(cutoff)
        .map_err(analytical_error)?
        .collect::<Vec<_>>();
    pages(
        offset,
        limit,
        prints.len(),
        emit,
        |offset, range, next_offset| RecordedTradePrintsPage {
            instrument: query.instrument.clone(),
            known_at: query.known_at.clone(),
            total_prints: prints.len() as u32,
            offset,
            next_offset,
            prints: prints[range]
                .iter()
                .map(|row| RecordedTradePrint {
                    executed_at: row.executed_at,
                    observed_at: row.observed_at,
                    sequence: row.sequence.to_string(),
                    price_ticks: row.price_ticks.to_string(),
                    size_ticks: row.size_ticks.to_string(),
                    reported_side: row.reported_side.as_str().into(),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn recorded_price_profile(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_recorded_price_profile(request(bytes)?, &mut |page| {
        emit(ResearchPage::RecordedPriceProfile(page))
    })
}

pub(crate) fn evaluate_recorded_price_profile(
    query: RecordedPriceProfileQuery,
    emit: &mut dyn FnMut(RecordedPriceProfilePage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_BARS as u64)?;
    let (instrument, _) = recorded_history_settings(&query.instrument, None)?;
    let [Some(from_at), Some(through_at), Some(known_at)] =
        [&query.from_at, &query.through_at, &query.known_at].map(|time| parse_exact_utc(time))
    else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ price profile cutoffs.",
        ));
    };
    let width = i64::try_from(query.price_width_ticks)
        .map_err(|_| analytical_error("Price increment is outside the supported range.".into()))?;
    let target = u16::try_from(query.value_area_basis_points).map_err(|_| {
        analytical_error("Use a value-area target from 1 to 10,000 basis points.".into())
    })?;
    let tape =
        TradeTape::parse_aggressors(&query.trades_csv, &instrument).map_err(analytical_error)?;
    let profile = tape
        .price_profile(
            query.bracket_seconds,
            width,
            from_at,
            through_at,
            known_at,
            target,
        )
        .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        profile.levels.len(),
        emit,
        |offset, range, next_offset| RecordedPriceProfilePage {
            instrument: query.instrument.clone(),
            from_at: query.from_at.clone(),
            through_at: query.through_at.clone(),
            known_at: query.known_at.clone(),
            bracket_seconds: query.bracket_seconds,
            price_width_ticks: query.price_width_ticks,
            value_area_basis_points: query.value_area_basis_points,
            observed_brackets: profile.observed_brackets,
            volume: profile.volume.map(profile_area),
            time_opportunities: profile.time_opportunities.map(profile_area),
            total_levels: profile.levels.len() as u32,
            offset,
            next_offset,
            levels: profile.levels[range]
                .iter()
                .map(|row| RecordedProfileLevel {
                    price_from: row.price_from.to_string(),
                    price_to: row.price_to.to_string(),
                    buy: row.volume.buy.to_string(),
                    sell: row.volume.sell.to_string(),
                    unknown: row.volume.unknown.to_string(),
                    trades: row.volume.trades,
                    opportunities: row.opportunities,
                })
                .collect(),
        },
    );
    Ok(())
}

fn profile_area(area: ProfileArea) -> RecordedProfileArea {
    RecordedProfileArea {
        point_of_control_from: area.point_of_control_from.to_string(),
        point_of_control_to: area.point_of_control_to.to_string(),
        value_from: area.value_from.to_string(),
        value_to: area.value_to.to_string(),
        covered: area.covered.to_string(),
        total: area.total.to_string(),
    }
}

pub(crate) fn recorded_trade_markouts(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_recorded_trade_markouts(request(bytes)?, &mut |page| {
        emit(ResearchPage::RecordedTradeMarkouts(page))
    })
}

pub(crate) fn evaluate_recorded_trade_markouts(
    query: RecordedTradeMarkoutsQuery,
    emit: &mut dyn FnMut(RecordedTradeMarkoutsPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_BARS as u64)?;
    let (instrument, _) = recorded_history_settings(&query.instrument, None)?;
    let [Some(from_at), Some(through_at), Some(known_at)] =
        [&query.from_at, &query.through_at, &query.known_at].map(|time| parse_exact_utc(time))
    else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ trade markout cutoffs.",
        ));
    };
    let config = TradeClassificationConfig {
        from_at,
        through_at,
        known_at,
        quote_max_age_seconds: query.max_quote_age_seconds,
    };
    let trades =
        TradeTape::parse_execution(&query.trades_csv, &instrument).map_err(analytical_error)?;
    let depth = DepthTape::parse(&query.depth_csv, &instrument).map_err(analytical_error)?;
    let rows = trades
        .trade_markouts(&depth, config, query.horizon_seconds)
        .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        rows.len(),
        emit,
        |offset, range, next_offset| RecordedTradeMarkoutsPage {
            instrument: query.instrument.clone(),
            from_at: query.from_at.clone(),
            through_at: query.through_at.clone(),
            known_at: query.known_at.clone(),
            horizon_seconds: query.horizon_seconds,
            max_quote_age_seconds: query.max_quote_age_seconds,
            total_rows: rows.len() as u32,
            offset,
            next_offset,
            rows: rows[range]
                .iter()
                .map(|row| RecordedTradeMarkoutRow {
                    executed_at: row.trade.executed_at,
                    observed_at: row.trade.observed_at,
                    sequence: row.trade.sequence.to_string(),
                    price_ticks: row.trade.price.to_string(),
                    size_ticks: row.trade.size.to_string(),
                    side: row.trade.side.as_str().into(),
                    side_basis: row.trade.basis.as_str().into(),
                    classification_quote: row.trade.quote.map(markout_quote),
                    horizon_at: row.horizon_at,
                    status: row.status.as_str().into(),
                    markout_half_ticks: row.markout_half_ticks.map(|amount| amount.to_string()),
                    horizon_quote: row.horizon_quote.map(markout_quote),
                })
                .collect(),
        },
    );
    Ok(())
}

fn markout_quote(quote: BestQuote) -> RecordedMarkoutQuote {
    let (expected_sequence, failed_sequence) = match quote.status {
        DepthStatus::SequenceGap { expected, received } => (Some(expected), Some(received)),
        DepthStatus::Crossed { sequence } => (None, Some(sequence)),
        _ => (None, None),
    };
    let level = |value: StampedDepthLevel| RecordedMarkoutLevel {
        sequence: value.stamp.sequence.to_string(),
        event_at: value.stamp.event_at,
        observed_at: value.stamp.observed_at,
        price_ticks: value.price.to_string(),
    };
    RecordedMarkoutQuote {
        sequence: quote.stamp.sequence.to_string(),
        event_at: quote.stamp.event_at,
        observed_at: quote.stamp.observed_at,
        status: quote.status.as_str().into(),
        expected_sequence: expected_sequence.map(|value| value.to_string()),
        failed_sequence: failed_sequence.map(|value| value.to_string()),
        bid: quote.bid.map(level),
        ask: quote.ask.map(level),
    }
}

pub(crate) fn dividend_ledger(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_dividend_ledger(request(bytes)?, &mut |page| {
        emit(ResearchPage::DividendLedger(page))
    })
}

pub(crate) fn evaluate_dividend_ledger(
    query: DividendLedgerQuery,
    emit: &mut dyn FnMut(DividendLedgerPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, 50_000)?;
    let (instrument, cutoff) =
        recorded_history_settings(&query.instrument, query.known_at.as_deref())?;
    let book =
        parse_replay_dividends(&query.dividends_csv, &instrument).map_err(analytical_error)?;
    let events = match (query.shares, &query.positions_csv) {
        (Some(shares), None) => book.ledger(shares),
        (None, Some(csv)) => parse_dividend_positions(csv, &instrument)
            .and_then(|positions| book.position_ledger(&positions)),
        _ => {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "Supply fixed shares or a dated position CSV.",
            ))
        }
    }
    .map_err(analytical_error)?;
    let total = cutoff.map_or(events.len(), |known| {
        events.partition_point(|event| event.at <= known)
    });
    pages(offset, limit, total, emit, |offset, range, next_offset| {
        DividendLedgerPage {
            instrument: query.instrument.clone(),
            known_at: query.known_at.clone(),
            fixed_shares: query.shares,
            total_events: total as u32,
            offset,
            next_offset,
            events: events[range]
                .iter()
                .map(|event| {
                    let row = &event.revision;
                    let with_withholding = event.withholding_per_share.is_some();
                    DividendLedgerEvent {
                        at: event.at,
                        kind: match event.kind {
                            DividendKind::Report => "report",
                            DividendKind::Ex => "ex",
                            DividendKind::Pay => "pay",
                            DividendKind::Entitlement => "entitlement",
                        }
                        .into(),
                        dividend_id: row.id.clone(),
                        announced_at: row.announced_at,
                        ex_at: row.ex_at,
                        pay_at: row.pay_at,
                        observed_at: row.observed_at,
                        currency: row.currency.clone(),
                        amount_per_share: row.amount_per_share.to_string(),
                        entitled_shares: event.entitled_shares,
                        withholding_per_share: event
                            .withholding_per_share
                            .map(|value| value.to_string()),
                        movements: event
                            .movements
                            .iter()
                            .map(|movement| DividendLedgerMovement {
                                currency: movement.currency.clone(),
                                receivable_delta: movement.receivable_delta.to_string(),
                                cash_delta: movement.cash_delta.to_string(),
                                receivable: movement.receivable.to_string(),
                                cash: movement.cash.to_string(),
                                withholding_delta: with_withholding
                                    .then(|| movement.withholding_delta.to_string()),
                                withholding: with_withholding
                                    .then(|| movement.withholding.to_string()),
                            })
                            .collect(),
                    }
                })
                .collect(),
        }
    });
    Ok(())
}

pub(crate) fn session_volume(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_volume(request(bytes)?, &mut |page| {
        emit(ResearchPage::SessionRelativeVolume(page))
    })
}

pub(crate) fn evaluate_session_volume(
    query: SessionRelativeVolumeQuery,
    emit: &mut dyn FnMut(SessionRelativeVolumePage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_BARS as u64)?;
    let known = parse_exact_utc(&query.known_at).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use a YYYY-MM-DDTHH:MM:SSZ session volume observation cutoff.",
        )
    })?;
    let sessions = parse_sessions(&query.calendar_csv).map_err(analytical_error)?;
    let bars = parse_csv(&query.bars_csv).map_err(analytical_error)?;
    let points = session_relative_volume(
        &sessions,
        &bars,
        query.interval_seconds,
        query.lookback_sessions as usize,
        known,
    )
    .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        points.len(),
        emit,
        |offset, range, next_offset| SessionRelativeVolumePage {
            known_at: query.known_at.clone(),
            interval_seconds: query.interval_seconds,
            lookback_sessions: query.lookback_sessions,
            total_rows: points.len() as u32,
            offset,
            next_offset,
            rows: points[range]
                .iter()
                .map(|point| SessionRelativeVolumeRow {
                    bar_index: point.bar_index as u32,
                    observed_at: point.observed_at,
                    offset_seconds: point.offset_seconds,
                    duration_seconds: point.duration_seconds,
                    previous_sessions: point.previous_sessions,
                    contributing_sessions: point.contributing_sessions,
                    volume_ticks: point.volume_ticks.to_string(),
                    baseline_sum_ticks: point.baseline_sum_ticks.to_string(),
                    average_ticks: point.average_ticks.map(|value| value.to_string()),
                    relative_ticks: point.relative_ticks.map(|value| value.to_string()),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn session_total_returns(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_total_returns(request(bytes)?, &mut |page| {
        emit(ResearchPage::SessionTotalReturns(page))
    })
}

pub(crate) fn session_net_total_returns(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_net_total_returns(request(bytes)?, &mut |page| {
        emit(ResearchPage::SessionTotalReturns(page))
    })
}

pub(crate) fn evaluate_session_total_returns(
    query: SessionTotalReturnsQuery,
    emit: &mut dyn FnMut(SessionTotalReturnsPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_returns(query, emit, false)
}

pub(crate) fn evaluate_session_net_total_returns(
    query: SessionTotalReturnsQuery,
    emit: &mut dyn FnMut(SessionTotalReturnsPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_returns(query, emit, true)
}

fn evaluate_session_returns(
    query: SessionTotalReturnsQuery,
    emit: &mut dyn FnMut(SessionTotalReturnsPage) -> bool,
    reported_net: bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_REPLAY_SESSIONS)?;
    let known = total_return_cutoff(&query.known_at)?;
    let instrument = total_return_instrument(&query.instrument)?;
    let sessions = parse_sessions(&query.calendar_csv).map_err(analytical_error)?;
    let bars = parse_csv(&query.bars_csv).map_err(analytical_error)?;
    let params = SessionTotalReturnQuery {
        instrument: &instrument,
        currency: &query.currency,
        interval_seconds: query.interval_seconds,
        known_through: known,
        splits_csv: query.splits_csv.as_deref().filter(|csv| !csv.is_empty()),
        dividends_csv: query.dividends_csv.as_deref().filter(|csv| !csv.is_empty()),
    };
    let report = if reported_net {
        marketweft_core::session_net_total_returns(&sessions, &bars, params)
    } else {
        marketweft_core::session_total_returns(&sessions, &bars, params)
    }
    .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        report.len(),
        emit,
        |offset, range, next_offset| SessionTotalReturnsPage {
            instrument: query.instrument.clone(),
            currency: query.currency.clone(),
            known_at: query.known_at.clone(),
            interval_seconds: query.interval_seconds,
            total_rows: report.len() as u32,
            offset,
            next_offset,
            rows: report[range]
                .iter()
                .map(SessionTotalReturnRow::from)
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn compare_session_total_returns(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_total_return_comparison(request(bytes)?, &mut |page| {
        emit(ResearchPage::SessionTotalReturnComparison(page))
    })
}

pub(crate) fn compare_session_net_total_returns(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_net_total_return_comparison(request(bytes)?, &mut |page| {
        emit(ResearchPage::SessionTotalReturnComparison(page))
    })
}

pub(crate) fn evaluate_session_total_return_comparison(
    query: SessionTotalReturnComparisonQuery,
    emit: &mut dyn FnMut(SessionTotalReturnComparisonPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_return_comparison(query, emit, false)
}

pub(crate) fn evaluate_session_net_total_return_comparison(
    query: SessionTotalReturnComparisonQuery,
    emit: &mut dyn FnMut(SessionTotalReturnComparisonPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_return_comparison(query, emit, true)
}

fn evaluate_session_return_comparison(
    query: SessionTotalReturnComparisonQuery,
    emit: &mut dyn FnMut(SessionTotalReturnComparisonPage) -> bool,
    reported_net: bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_REPLAY_SESSIONS)?;
    let known = total_return_cutoff(&query.known_at)?;
    let (Some(series), Some(benchmark)) = (query.series, query.benchmark) else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Provide both the series and benchmark total-return inputs.",
        ));
    };
    let series_instrument = total_return_instrument(&series.instrument)?;
    let benchmark_instrument = total_return_instrument(&benchmark.instrument)?;
    let sessions = parse_sessions(&query.calendar_csv).map_err(analytical_error)?;
    let series_bars = parse_csv(&series.bars_csv).map_err(analytical_error)?;
    let benchmark_bars = parse_csv(&benchmark.bars_csv).map_err(analytical_error)?;
    let compare = if reported_net {
        marketweft_core::compare_session_net_total_returns
    } else {
        marketweft_core::compare_session_total_returns
    };
    let report = compare(
        &sessions,
        query.interval_seconds,
        known,
        &query.currency,
        SessionTotalReturnSeries {
            instrument: &series_instrument,
            bars: &series_bars,
            splits_csv: series.splits_csv.as_deref().filter(|csv| !csv.is_empty()),
            dividends_csv: series
                .dividends_csv
                .as_deref()
                .filter(|csv| !csv.is_empty()),
        },
        SessionTotalReturnSeries {
            instrument: &benchmark_instrument,
            bars: &benchmark_bars,
            splits_csv: benchmark
                .splits_csv
                .as_deref()
                .filter(|csv| !csv.is_empty()),
            dividends_csv: benchmark
                .dividends_csv
                .as_deref()
                .filter(|csv| !csv.is_empty()),
        },
    )
    .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        report.len(),
        emit,
        |offset, range, next_offset| SessionTotalReturnComparisonPage {
            series_instrument: series.instrument.clone(),
            benchmark_instrument: benchmark.instrument.clone(),
            currency: query.currency.clone(),
            known_at: query.known_at.clone(),
            interval_seconds: query.interval_seconds,
            total_rows: report.len() as u32,
            offset,
            next_offset,
            rows: report[range]
                .iter()
                .map(|row| SessionTotalReturnComparisonRow {
                    series: Some(SessionTotalReturnRow::from(&row.series)),
                    benchmark: Some(SessionTotalReturnRow::from(&row.benchmark)),
                    active_percent: row.active_percent.map(|value| value.to_string()),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn observed_session_total_returns(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_observed_session_total_returns(request(bytes)?, &mut |page| {
        emit(ResearchPage::ObservedSessionTotalReturns(page))
    })
}

pub(crate) fn evaluate_observed_session_total_returns(
    query: ObservedSessionTotalReturnsQuery,
    emit: &mut dyn FnMut(ObservedSessionTotalReturnsPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_observed_session_returns(query, emit, false)
}

pub(crate) fn observed_session_net_total_returns(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_observed_session_net_total_returns(request(bytes)?, &mut |page| {
        emit(ResearchPage::ObservedSessionTotalReturns(page))
    })
}

pub(crate) fn evaluate_observed_session_net_total_returns(
    query: ObservedSessionTotalReturnsQuery,
    emit: &mut dyn FnMut(ObservedSessionTotalReturnsPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_observed_session_returns(query, emit, true)
}

fn evaluate_observed_session_returns(
    query: ObservedSessionTotalReturnsQuery,
    emit: &mut dyn FnMut(ObservedSessionTotalReturnsPage) -> bool,
    reported_net: bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_REPLAY_SESSIONS)?;
    let known = total_return_cutoff(&query.known_at)?;
    let series = query.series.as_ref().ok_or_else(|| {
        ApiError::new(StatusCode::BAD_REQUEST, "Provide the series price history.")
    })?;
    let series = ParsedObservedReturnLeg::parse(series)?;
    let benchmark = query
        .benchmark
        .as_ref()
        .map(ParsedObservedReturnLeg::parse)
        .transpose()?;
    let sessions = parse_sessions(&query.calendar_csv).map_err(analytical_error)?;
    let primary = series.as_series();
    let report: Vec<_> = if let Some(benchmark) = &benchmark {
        let compare = if reported_net {
            marketweft_core::compare_observed_session_net_total_returns
        } else {
            marketweft_core::compare_observed_session_total_returns
        };
        compare(
            &sessions,
            query.interval_seconds,
            known,
            &query.currency,
            primary,
            benchmark.as_series(),
        )
        .map_err(analytical_error)?
        .into_iter()
        .map(|row| (row.series, Some(row.benchmark), row.active_percent))
        .collect()
    } else {
        let replay = if reported_net {
            marketweft_core::observed_session_net_total_returns
        } else {
            marketweft_core::observed_session_total_returns
        };
        replay(
            &sessions,
            primary.prices,
            SessionTotalReturnQuery {
                instrument: primary.instrument,
                currency: &query.currency,
                interval_seconds: query.interval_seconds,
                known_through: known,
                splits_csv: primary.splits_csv,
                dividends_csv: primary.dividends_csv,
            },
        )
        .map_err(analytical_error)?
        .into_iter()
        .map(|row| (row, None, None))
        .collect()
    };
    let series_instrument = series.instrument.to_string();
    let benchmark_instrument = benchmark.as_ref().map(|leg| leg.instrument.to_string());
    pages(
        offset,
        limit,
        report.len(),
        emit,
        |offset, range, next_offset| ObservedSessionTotalReturnsPage {
            series_instrument: series_instrument.clone(),
            benchmark_instrument: benchmark_instrument.clone(),
            currency: query.currency.clone(),
            known_at: query.known_at.clone(),
            interval_seconds: query.interval_seconds,
            total_rows: report.len() as u32,
            offset,
            next_offset,
            rows: report[range]
                .iter()
                .map(
                    |(series, benchmark, active_percent)| ObservedSessionTotalReturnRow {
                        series: Some(ObservedSessionTotalReturnLegRow::from(series)),
                        benchmark: benchmark
                            .as_ref()
                            .map(ObservedSessionTotalReturnLegRow::from),
                        active_percent: active_percent.map(|value| value.to_string()),
                    },
                )
                .collect(),
        },
    );
    Ok(())
}

enum ObservedReturnPrices {
    Raw(Vec<Bar>),
    Provider(ProviderHistory),
}

struct ParsedObservedReturnLeg<'a> {
    instrument: Instrument,
    prices: ObservedReturnPrices,
    source: &'a ObservedSessionTotalReturnLeg,
}

impl<'a> ParsedObservedReturnLeg<'a> {
    fn parse(source: &'a ObservedSessionTotalReturnLeg) -> Result<Self, ApiError> {
        let instrument = total_return_instrument(&source.instrument)?;
        let prices = match source.price_kind.as_str() {
            "raw" => {
                ObservedReturnPrices::Raw(parse_csv(&source.prices_csv).map_err(analytical_error)?)
            }
            "provider" => ObservedReturnPrices::Provider(
                ProviderHistory::parse(&source.prices_csv).map_err(analytical_error)?,
            ),
            _ => {
                return Err(ApiError::new(
                    StatusCode::BAD_REQUEST,
                    "Use raw or provider total-return prices.",
                ))
            }
        };
        Ok(Self {
            instrument,
            prices,
            source,
        })
    }

    fn as_series(&self) -> ObservedSessionTotalReturnSeries<'_> {
        ObservedSessionTotalReturnSeries {
            instrument: &self.instrument,
            prices: match &self.prices {
                ObservedReturnPrices::Raw(bars) => SessionTotalReturnPriceSource::Raw(bars),
                ObservedReturnPrices::Provider(history) => {
                    SessionTotalReturnPriceSource::Provider(history)
                }
            },
            splits_csv: self
                .source
                .splits_csv
                .as_deref()
                .filter(|csv| !csv.is_empty()),
            dividends_csv: self
                .source
                .dividends_csv
                .as_deref()
                .filter(|csv| !csv.is_empty()),
        }
    }
}

fn total_return_cutoff(value: &str) -> Result<i64, ApiError> {
    parse_exact_utc(value).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use an exact UTC total-return observation cutoff.",
        )
    })
}

fn total_return_instrument(value: &str) -> Result<Instrument, ApiError> {
    let identity_error = || {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use a canonical VENUE:SYMBOL total-return instrument.",
        )
    };
    let (venue, symbol) = value.split_once(':').ok_or_else(identity_error)?;
    let instrument = Instrument::new(venue, symbol).map_err(|_| identity_error())?;
    if instrument.to_string() != value {
        return Err(identity_error());
    }
    Ok(instrument)
}

pub(crate) fn session_weekday_returns(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_session_weekday_returns(request(bytes)?, &mut |page| {
        emit(ResearchPage::SessionWeekdayReturns(page))
    })
}

pub(crate) fn evaluate_session_weekday_returns(
    query: SessionWeekdayReturnsQuery,
    emit: &mut dyn FnMut(SessionWeekdayReturnsPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_REPLAY_SESSIONS)?;
    let known = parse_exact_utc(&query.known_at).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use a YYYY-MM-DDTHH:MM:SSZ session return observation cutoff.",
        )
    })?;
    let sessions = parse_sessions(&query.calendar_csv).map_err(analytical_error)?;
    let bars = parse_csv(&query.bars_csv).map_err(analytical_error)?;
    let report =
        marketweft_core::session_weekday_returns(&sessions, &bars, query.interval_seconds, known)
            .map_err(analytical_error)?;
    let weekdays: Vec<_> = report
        .weekdays
        .iter()
        .enumerate()
        .map(|(index, day)| SessionWeekdaySummary {
            weekday: index as u32 + 1,
            observed: day.observed,
            unavailable: day.unavailable,
            pending: day.pending,
            positive: day.positive,
            negative: day.negative,
            unchanged: day.unchanged,
            distribution: day.distribution.map(|value| SessionWeekdayDistribution {
                minimum: value.minimum.to_string(),
                lower_quartile: value.lower_quartile.to_string(),
                median: value.median.to_string(),
                upper_quartile: value.upper_quartile.to_string(),
                maximum: value.maximum.to_string(),
            }),
        })
        .collect();
    pages(
        offset,
        limit,
        report.sessions.len(),
        emit,
        |offset, range, next_offset| SessionWeekdayReturnsPage {
            known_at: query.known_at.clone(),
            interval_seconds: query.interval_seconds,
            total_rows: report.sessions.len() as u32,
            offset,
            next_offset,
            weekdays: weekdays.clone(),
            rows: report.sessions[range]
                .iter()
                .map(|row| SessionWeekdayReturnRow {
                    trading_date: row.trading_date,
                    closed_at: row.closed_at,
                    weekday: u32::from(row.weekday),
                    early_close: row.early_close,
                    prior: row.prior.map(Close::from),
                    current: row.current.map(Close::from),
                    percent: row.percent.map(|value| value.to_string()),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn listing_downside_risk(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_listing_downside_risk(request(bytes)?, &mut |page| {
        emit(ResearchPage::ListingDownsideRisk(page))
    })
}

pub(crate) fn evaluate_listing_downside_risk(
    query: ListingDownsideRiskQuery,
    emit: &mut dyn FnMut(ListingDownsideRiskPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, MAX_BARS as u64)?;
    let [Some(from_at), Some(through_at), Some(known_at)] =
        [&query.from_at, &query.through_at, &query.known_at].map(|time| parse_exact_utc(time))
    else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ listing risk cutoffs.",
        ));
    };
    let volatility_periods = query.volatility_periods.unwrap_or(1);
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &query.prices_csv).map_err(analytical_error)?;
    let rows = prices
        .listing_downside_risk(
            &query.left_listing_id,
            &query.right_listing_id,
            ListingRiskQuery {
                from_at,
                through_at,
                known_at,
                interval_seconds: query.interval_seconds,
                window_periods: query.window_periods,
                volatility_periods,
            },
        )
        .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        rows.len(),
        emit,
        |offset, range, next_offset| ListingDownsideRiskPage {
            left_listing_id: query.left_listing_id.clone(),
            right_listing_id: query.right_listing_id.clone(),
            from_at: query.from_at.clone(),
            through_at: query.through_at.clone(),
            known_at: query.known_at.clone(),
            interval_seconds: query.interval_seconds,
            window_periods: query.window_periods,
            volatility_periods,
            total_windows: rows.len() as u32,
            offset,
            next_offset,
            rows: rows[range]
                .iter()
                .map(|point| {
                    let risk = point.risk;
                    ListingDownsideRiskRow {
                        from_at: risk.from_at,
                        through_at: risk.through_at,
                        expected_returns: risk.expected_returns,
                        left_returns: risk.left_returns,
                        right_returns: risk.right_returns,
                        paired_returns: risk.paired_returns,
                        left_loss_returns: point.left_loss_returns,
                        right_loss_returns: point.right_loss_returns,
                        left_volatility: risk.left_volatility,
                        right_volatility: risk.right_volatility,
                        correlation: risk.correlation,
                        left_downside: point.left_downside,
                        right_downside: point.right_downside,
                    }
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn portfolio_allocation(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_portfolio_allocation(request(bytes)?, &mut |report| {
        emit(ResearchPage::PortfolioAllocation(report))
    })
}

pub(crate) fn evaluate_portfolio_allocation(
    query: PortfolioAllocationQuery,
    emit: &mut dyn FnMut(PortfolioAllocationResponse) -> bool,
) -> Result<(), ApiError> {
    let times =
        [&query.from_at, &query.through_at, &query.known_at].map(|time| parse_exact_utc(time));
    let [Some(from_at), Some(through_at), Some(known_at)] = times else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ portfolio allocation cutoffs.",
        ));
    };
    if !(2..=16).contains(&query.listing_ids.len()) || query.interval_seconds == 0 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply 2 to 16 listings and a positive price interval.",
        ));
    }
    let listings: Vec<_> = query.listing_ids.iter().map(String::as_str).collect();
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &query.prices_csv).map_err(analytical_error)?;
    let cutoffs = PortfolioVarianceQuery {
        from_at,
        through_at,
        known_at,
        interval_seconds: query.interval_seconds,
    };
    let maximum = query
        .maximum_weight_basis_points
        .map(u16::try_from)
        .transpose()
        .map_err(|_| {
            analytical_error("Use at most 10,000 basis points for the maximum weight.".into())
        })?;
    let report = match maximum {
        Some(maximum) => prices.portfolio_allocation_with_limit(&listings, cutoffs, maximum),
        None => prices.portfolio_allocation(&listings, cutoffs),
    }
    .map_err(analytical_error)?;
    let listings = report
        .listings
        .into_iter()
        .enumerate()
        .map(|(index, row)| PortfolioAllocationListing {
            listing_id: row.listing_id,
            known_returns: row.known_returns as u32,
            equal_basis_points: report
                .sample
                .as_ref()
                .map(|sample| u32::from(sample.equal.weights_basis_points[index])),
            optimized_basis_points: report
                .sample
                .as_ref()
                .map(|sample| u32::from(sample.optimized.weights_basis_points[index])),
        })
        .collect();
    let sample = report.sample.map(|sample| PortfolioAllocationSample {
        equal_mean: sample.equal.mean_return,
        equal_volatility: sample.equal.volatility,
        optimized_mean: sample.optimized.mean_return,
        optimized_volatility: sample.optimized.volatility,
        variance_gap: sample.variance_gap,
        iterations: sample.iterations,
    });
    emit(PortfolioAllocationResponse {
        from_at: query.from_at,
        through_at: query.through_at,
        known_at: query.known_at,
        interval_seconds: query.interval_seconds,
        maximum_weight_basis_points: query.maximum_weight_basis_points,
        expected_returns: report.expected_returns as u32,
        common_returns: report.common_returns as u32,
        listings,
        sample,
    });
    Ok(())
}

pub(crate) fn portfolio_scenarios(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_portfolio_scenarios(request(bytes)?, &mut |page| {
        emit(ResearchPage::PortfolioScenarios(page))
    })
}

pub(crate) fn evaluate_portfolio_scenarios(
    query: PortfolioScenariosQuery,
    emit: &mut dyn FnMut(PortfolioScenariosPage) -> bool,
) -> Result<(), ApiError> {
    let limit = query.limit.unwrap_or(100);
    if !(1..=250).contains(&limit) {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Portfolio scenario page size must be 1–250.",
        ));
    }
    let (offset, limit) = pagination(query.offset, Some(limit), 10_000)?;
    let cutoffs =
        [&query.from_at, &query.through_at, &query.known_at].map(|time| parse_exact_utc(time));
    let [Some(from_at), Some(through_at), Some(known_at)] = cutoffs else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ portfolio scenario cutoffs.",
        ));
    };
    let seed: u64 = query.seed.parse().map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply an unsigned 64-bit seed as decimal text.",
        )
    })?;
    let starting_value: i64 = query.starting_value_ticks.parse().map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply the starting value in integer millionths as decimal text.",
        )
    })?;
    let fee_basis_points = u16::try_from(query.fee_basis_points).map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply a fee of at most 10,000 basis points.",
        )
    })?;
    if !(2..=16).contains(&query.allocations.len()) {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply 2 to 16 portfolio allocations.",
        ));
    }
    let allocations = query
        .allocations
        .iter()
        .map(|entry| {
            let weight_basis_points = u16::try_from(entry.weight_basis_points).map_err(|_| {
                ApiError::new(
                    StatusCode::BAD_REQUEST,
                    "Supply portfolio weights in whole basis points.",
                )
            })?;
            Ok(ScenarioAllocation {
                listing_id: &entry.listing_id,
                weight_basis_points,
            })
        })
        .collect::<Result<Vec<_>, ApiError>>()?;
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &query.prices_csv).map_err(analytical_error)?;
    let result = prices
        .portfolio_scenarios_with_block_size(
            &allocations,
            PortfolioScenarioConfig {
                from_at,
                through_at,
                known_at,
                interval_seconds: query.interval_seconds,
                starting_value,
                fee_basis_points,
                scenario: ScenarioConfig {
                    seed,
                    paths: query.paths as usize,
                    horizon: query.horizon as usize,
                },
            },
            query.block_size.unwrap_or(1) as usize,
        )
        .map_err(analytical_error)?;
    let quantiles = |values: ThreeQuantiles| {
        [values.p05, values.p50, values.p95]
            .map(|value| value.to_string())
            .to_vec()
    };
    let percentiles = PortfolioScenarioPercentiles {
        ending_value: quantiles(result.ending_value),
        drawdown_millionths: quantiles(result.drawdown_millionths),
        fees: quantiles(result.fees),
    };
    let coverage: Vec<_> = result
        .listings
        .into_iter()
        .map(|listing| PortfolioScenarioCoverage {
            listing_id: listing.listing_id,
            weight_basis_points: u32::from(listing.weight_basis_points),
            known_returns: listing.known_returns as u32,
        })
        .collect();
    let seed = seed.to_string();
    pages(
        offset,
        limit,
        result.paths.len(),
        emit,
        |offset, range, next_offset| PortfolioScenariosPage {
            from_at: query.from_at.clone(),
            through_at: query.through_at.clone(),
            known_at: query.known_at.clone(),
            seed: seed.clone(),
            horizon: query.horizon,
            block_size: result.block_size as u32,
            expected_vectors: result.expected_vectors as u32,
            eligible_vectors: result.eligible_vectors as u32,
            eligible_blocks: result.eligible_blocks as u32,
            loss_paths: result.loss_paths as u32,
            total_paths: result.paths.len() as u32,
            offset,
            next_offset,
            coverage: coverage.clone(),
            percentiles: Some(percentiles.clone()),
            paths: result.paths[range.clone()]
                .iter()
                .enumerate()
                .map(|(index, path)| PortfolioScenarioPath {
                    path_number: (range.start + index + 1) as u32,
                    ending_value: path.ending_value.to_string(),
                    drawdown_millionths: path.drawdown_millionths.to_string(),
                    fees: path.fees.to_string(),
                })
                .collect(),
        },
    );
    Ok(())
}

pub(crate) fn screen(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_screen(request(bytes)?, &mut |page| {
        emit(ResearchPage::Screen(page))
    })
}

pub(crate) fn evaluate_screen(
    params: ScreenQuery,
    emit: &mut dyn FnMut(ScreenPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(params.offset, params.limit, 5000)?;
    let (Some(baseline), Some(effective), Some(known)) = (
        parse_exact_utc(&params.baseline_at),
        parse_exact_utc(&params.effective_at),
        parse_exact_utc(&params.known_at),
    ) else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply exact baseline, effective and known UTC times.",
        ));
    };
    let universe = parse_universe(&params.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &params.prices_csv).map_err(analytical_error)?;
    let ranked = prices
        .screen(baseline, effective, known)
        .map_err(analytical_error)?;
    let breadth = params
        .include_breadth
        .unwrap_or_default()
        .then(|| MarketBreadth::from_screen(&ranked));
    pages(
        offset,
        limit,
        ranked.len(),
        emit,
        |offset, range, next_offset| ScreenPage {
            universe: universe.name().to_owned(),
            total_rows: ranked.len() as u32,
            offset,
            next_offset,
            breadth: breadth.map(ScreenBreadth::from),
            rows: ranked[range].iter().map(screen_row).collect(),
        },
    );
    Ok(())
}

fn screen_row(row: &marketweft_core::ScreenRow<'_>) -> ScreenRow {
    ScreenRow {
        listing_id: row.listing.listing_id.clone(),
        instrument: row.listing.instrument.to_string(),
        membership_change_id: row.listing.change_id.clone(),
        membership_effective_at: row.listing.effective_at,
        membership_observed_at: row.listing.observed_at,
        rank: row.rank.map(|rank| rank as u32),
        return_units: row.return_units.map(|value| value.to_string()),
        baseline: close(row.baseline),
        current: close(row.current),
        baseline_withdrawn_at: row.baseline_withdrawn_at,
        current_withdrawn_at: row.current_withdrawn_at,
    }
}

impl From<MarketBreadth> for ScreenBreadth {
    fn from(counts: MarketBreadth) -> Self {
        Self {
            advancing: counts.advancing as u32,
            declining: counts.declining as u32,
            unchanged: counts.unchanged as u32,
            missing: counts.missing as u32,
            net_advances: counts.net_advances().map(|net| net as i32),
        }
    }
}

pub(crate) fn sector_heatmap(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_heatmap(request(bytes)?, &mut |page| {
        emit(ResearchPage::SectorHeatmap(page))
    })
}

pub(crate) fn evaluate_sector_heatmap(
    params: SectorHeatmapQuery,
    emit: &mut dyn FnMut(SectorHeatmapPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(params.offset, params.limit, 5000)?;
    let (Some(baseline), Some(effective), Some(known)) = (
        parse_exact_utc(&params.baseline_at),
        parse_exact_utc(&params.effective_at),
        parse_exact_utc(&params.known_at),
    ) else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply exact baseline, effective and known UTC times.",
        ));
    };
    let universe = parse_universe(&params.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &params.prices_csv).map_err(analytical_error)?;
    let heatmap = prices
        .heatmap(&params.sectors_csv, baseline, effective, known)
        .map_err(analytical_error)?;

    let (total, groups) = listing_ranges(&heatmap.groups, |group| group.listings.len());
    pages(offset, limit, total, emit, |offset, range, next_offset| {
        let groups_on_page = listing_groups_on_page(&groups, range)
            .map(|(group, listings)| SectorHeatmapGroup {
                sector: group.sector.clone(),
                breadth: Some(group.breadth.into()),
                known_weight: group.known_weight,
                covered_weight: group.covered_weight,
                weighted_return_units: group.weighted_return.map(|value| value.to_string()),
                contribution_units: group.contribution.map(|value| value.to_string()),
                listings: group.listings[listings]
                    .iter()
                    .map(|listing| SectorHeatmapListing {
                        ranking: Some(screen_row(&listing.ranking)),
                        classification: listing
                            .classification
                            .as_ref()
                            .map(SectorClassification::from),
                        contribution_units: listing.contribution.map(|value| value.to_string()),
                    })
                    .collect(),
            })
            .collect();
        SectorHeatmapPage {
            universe: universe.name().to_owned(),
            total_listings: total as u32,
            offset,
            next_offset,
            breadth: Some(heatmap.breadth.into()),
            known_weight: heatmap.known_weight,
            covered_weight: heatmap.covered_weight,
            contribution_units: heatmap.contribution.map(|value| value.to_string()),
            total_groups: groups.len() as u32,
            groups: groups_on_page,
        }
    });
    Ok(())
}

impl From<&Classification> for SectorClassification {
    fn from(report: &Classification) -> Self {
        Self {
            sector: report.sector.clone(),
            weight: report.weight,
            effective_at: report.effective_at,
            observed_at: report.observed_at,
        }
    }
}

fn listing_ranges<T>(
    groups: &[T],
    listing_count: impl Fn(&T) -> usize,
) -> (usize, Vec<(Range<usize>, &T)>) {
    let mut total = 0;
    let ranges = groups
        .iter()
        .map(|group| {
            let start = total;
            total += listing_count(group);
            (start..total, group)
        })
        .collect();
    (total, ranges)
}

fn listing_groups_on_page<'a, T>(
    groups: &'a [(Range<usize>, &'a T)],
    range: Range<usize>,
) -> impl Iterator<Item = (&'a T, Range<usize>)> {
    let first = groups.partition_point(|(group, _)| group.end <= range.start);
    let end = range.end;
    groups[first..]
        .iter()
        .take_while(move |(group, _)| group.start < end)
        .map(move |(group_range, group)| {
            let start = range.start.max(group_range.start) - group_range.start;
            let end = range.end.min(group_range.end) - group_range.start;
            (*group, start..end)
        })
}

pub(crate) fn sector_total_return_heatmap(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_total_return_heatmap(request(bytes)?, &mut |page| {
        emit(ResearchPage::SectorTotalReturnHeatmap(page))
    })
}

pub(crate) fn sector_net_total_return_heatmap(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_net_total_return_heatmap(request(bytes)?, &mut |page| {
        emit(ResearchPage::SectorTotalReturnHeatmap(page))
    })
}

pub(crate) fn evaluate_sector_total_return_heatmap(
    query: SectorTotalReturnHeatmapQuery,
    emit: &mut dyn FnMut(SectorTotalReturnHeatmapPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_returns(query, emit, false)
}

pub(crate) fn evaluate_sector_net_total_return_heatmap(
    query: SectorTotalReturnHeatmapQuery,
    emit: &mut dyn FnMut(SectorTotalReturnHeatmapPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_returns(query, emit, true)
}

fn evaluate_sector_returns(
    query: SectorTotalReturnHeatmapQuery,
    emit: &mut dyn FnMut(SectorTotalReturnHeatmapPage) -> bool,
    reported_net: bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, 5000)?;
    let params = universe_return_query(
        &query.calendar_csv,
        &query.currency,
        [&query.baseline_at, &query.effective_at, &query.known_at],
        query.splits_csv.as_deref(),
        query.dividends_csv.as_deref(),
    )?;
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &query.prices_csv).map_err(analytical_error)?;
    let heatmap = if reported_net {
        prices.sector_net_total_return_heatmap(&query.sectors_csv, params)
    } else {
        prices.sector_total_return_heatmap(&query.sectors_csv, params)
    }
    .map_err(analytical_error)?;
    let settings = SectorReturnSettings {
        universe: universe.name(),
        currency: &query.currency,
        baseline_at: &query.baseline_at,
    };
    let snapshot = SectorReturnSnapshot::new(&heatmap, [&query.effective_at, &query.known_at]);
    pages(offset, limit, snapshot.total, emit, |offset, _, _| {
        snapshot.page(&settings, offset, limit)
    });
    Ok(())
}

pub(crate) fn sector_total_return_comparison(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_total_return_comparison(request(bytes)?, &mut |page| {
        emit(ResearchPage::SectorTotalReturnComparison(page))
    })
}

pub(crate) fn sector_net_total_return_comparison(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_net_total_return_comparison(request(bytes)?, &mut |page| {
        emit(ResearchPage::SectorTotalReturnComparison(page))
    })
}

pub(crate) fn evaluate_sector_total_return_comparison(
    query: SectorTotalReturnComparisonQuery,
    emit: &mut dyn FnMut(SectorTotalReturnComparisonPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_return_comparison(query, emit, false)
}

pub(crate) fn evaluate_sector_net_total_return_comparison(
    query: SectorTotalReturnComparisonQuery,
    emit: &mut dyn FnMut(SectorTotalReturnComparisonPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_sector_return_comparison(query, emit, true)
}

fn evaluate_sector_return_comparison(
    query: SectorTotalReturnComparisonQuery,
    emit: &mut dyn FnMut(SectorTotalReturnComparisonPage) -> bool,
    reported_net: bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(query.offset, query.limit, 5000)?;
    let before = universe_return_query(
        &query.calendar_csv,
        &query.currency,
        [
            &query.baseline_at,
            &query.before_effective_at,
            &query.before_known_at,
        ],
        query.splits_csv.as_deref(),
        query.dividends_csv.as_deref(),
    )?;
    let after_times = [
        query.after_effective_at.as_str(),
        query.after_known_at.as_str(),
    ];
    let [Some(effective_at), Some(known_at)] = after_times.map(parse_exact_utc) else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use YYYY-MM-DDTHH:MM:SSZ after effective and known cutoffs.",
        ));
    };
    let universe = parse_universe(&query.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &query.prices_csv).map_err(analytical_error)?;
    let after = ScreenCutoff {
        effective_at,
        known_at,
    };
    let maps = if reported_net {
        prices.compare_sector_net_total_return_heatmaps(&query.sectors_csv, before, after)
    } else {
        prices.compare_sector_total_return_heatmaps(&query.sectors_csv, before, after)
    }
    .map_err(analytical_error)?;
    let settings = SectorReturnSettings {
        universe: universe.name(),
        currency: &query.currency,
        baseline_at: &query.baseline_at,
    };
    let before = SectorReturnSnapshot::new(
        &maps.before,
        [&query.before_effective_at, &query.before_known_at],
    );
    let after = SectorReturnSnapshot::new(&maps.after, after_times);
    pages(
        offset,
        limit,
        before.total.max(after.total),
        emit,
        |offset, _, next_offset| SectorTotalReturnComparisonPage {
            offset,
            next_offset,
            before: Some(before.page(&settings, offset, limit)),
            after: Some(after.page(&settings, offset, limit)),
        },
    );
    Ok(())
}

struct SectorReturnSettings<'a> {
    universe: &'a str,
    currency: &'a str,
    baseline_at: &'a str,
}

struct SectorReturnSnapshot<'a, 'u> {
    heatmap: &'a SectorTotalReturnHeatmap<'u>,
    times: [&'a str; 2],
    total: usize,
    groups: Vec<(Range<usize>, &'a SectorTotalReturnGroup<'u>)>,
}

impl<'a, 'u> SectorReturnSnapshot<'a, 'u> {
    fn new(heatmap: &'a SectorTotalReturnHeatmap<'u>, times: [&'a str; 2]) -> Self {
        let (total, groups) = listing_ranges(&heatmap.groups, |group| group.listings.len());
        Self {
            heatmap,
            times,
            total,
            groups,
        }
    }

    fn page(
        &self,
        settings: &SectorReturnSettings<'_>,
        offset: u32,
        limit: usize,
    ) -> SectorTotalReturnHeatmapPage {
        let (range, next_offset) = bounds(offset as usize, limit, self.total);
        let groups = listing_groups_on_page(&self.groups, range)
            .map(|(group, listings)| SectorTotalReturnHeatmapGroup {
                sector: group.sector.clone(),
                breadth: Some(group.breadth.into()),
                known_weight: group.known_weight,
                covered_weight: group.covered_weight,
                weighted_return_units: group.weighted_return.map(|value| value.to_string()),
                contribution_units: group.contribution.map(|value| value.to_string()),
                listings: group.listings[listings]
                    .iter()
                    .map(|listing| SectorTotalReturnHeatmapListing {
                        ranking: Some(UniverseTotalReturnRankRow::from(&listing.ranking)),
                        classification: listing
                            .classification
                            .as_ref()
                            .map(SectorClassification::from),
                        contribution_units: listing.contribution.map(|value| value.to_string()),
                    })
                    .collect(),
            })
            .collect();
        SectorTotalReturnHeatmapPage {
            universe: settings.universe.to_owned(),
            currency: settings.currency.to_owned(),
            baseline_at: settings.baseline_at.to_owned(),
            effective_at: self.times[0].to_owned(),
            known_at: self.times[1].to_owned(),
            total_listings: self.total as u32,
            offset,
            next_offset: next_offset.map(|value| value as u32),
            breadth: Some(self.heatmap.breadth.into()),
            known_weight: self.heatmap.known_weight,
            covered_weight: self.heatmap.covered_weight,
            contribution_units: self.heatmap.contribution.map(|value| value.to_string()),
            total_groups: self.groups.len() as u32,
            groups,
        }
    }
}

pub(crate) fn market_breadth_series(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_market_breadth_series(request(bytes)?, &mut |page| {
        emit(ResearchPage::MarketBreadthSeries(page))
    })
}

pub(crate) fn evaluate_market_breadth_series(
    params: MarketBreadthSeriesQuery,
    emit: &mut dyn FnMut(MarketBreadthSeriesPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(params.offset, params.limit, MAX_RESULTS)?;
    let (Some(from), Some(through), Some(known)) = (
        parse_exact_utc(&params.from_at),
        parse_exact_utc(&params.through_at),
        parse_exact_utc(&params.known_at),
    ) else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Supply exact start, end and known UTC times.",
        ));
    };
    let universe = parse_universe(&params.membership_csv).map_err(analytical_error)?;
    let prices = PriceBook::parse(&universe, &params.prices_csv).map_err(analytical_error)?;
    let points = prices
        .market_breadth_series(from, through, known, params.interval_seconds)
        .map_err(analytical_error)?;
    pages(
        offset,
        limit,
        points.len(),
        emit,
        |offset, range, next_offset| MarketBreadthSeriesPage {
            universe: universe.name().to_owned(),
            total_points: points.len() as u32,
            offset,
            next_offset,
            points: points[range]
                .iter()
                .map(|point| MarketBreadthSeriesPoint {
                    baseline_at: point.baseline_at,
                    effective_at: point.effective_at,
                    breadth: Some(point.breadth.into()),
                    cumulative_net_advances: point.cumulative_net_advances,
                })
                .collect(),
        },
    );
    Ok(())
}

const fn default_quote_age() -> u32 {
    300
}

impl From<OptionAnalytics> for OptionModel {
    fn from(value: OptionAnalytics) -> Self {
        Self {
            volatility: value.volatility,
            price: value.price,
            delta: value.delta,
            gamma: value.gamma,
            vega: value.vega,
            theta: value.theta,
            rho: value.rho,
        }
    }
}

pub(crate) fn option_snapshot(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_options(request(bytes)?, &mut |page| {
        emit(ResearchPage::Options(page))
    })
}

pub(crate) fn evaluate_options(
    params: OptionQuery,
    emit: &mut dyn FnMut(OptionPage) -> bool,
) -> Result<(), ApiError> {
    let (offset, limit) = pagination(params.offset, params.limit, 20_000)?;
    let (effective, known) = option_cutoffs(&params.effective_at, &params.known_at)?;
    let book = OptionBook::parse(&params.underlying_csv, &params.quotes_csv)
        .map_err(|error| analytical_error(error.to_string()))?;
    let source = book.underlying();
    let snapshot = book.snapshot(
        effective,
        known,
        params.max_age.unwrap_or_else(default_quote_age),
    );
    pages(
        offset,
        limit,
        snapshot.options.len(),
        emit,
        |offset, range, next_offset| {
            let rows = snapshot.options[range]
                .iter()
                .map(|row| OptionRow {
                    contract_id: row.contract.id.clone(),
                    expiration: row.contract.expiration,
                    strike_ticks: row.contract.strike.to_string(),
                    side: match row.contract.side {
                        OptionSide::Call => "call",
                        OptionSide::Put => "put",
                    }
                    .into(),
                    exercise_style: match row.contract.exercise_style {
                        ExerciseStyle::European => "european",
                        ExerciseStyle::American => "american",
                    }
                    .into(),
                    quote_at: row.quote.at,
                    observed_at: row.quote.observed_at,
                    bid_ticks: row.quote.bid.map(|ticks| ticks.to_string()),
                    ask_ticks: row.quote.ask.map(|ticks| ticks.to_string()),
                    status: row
                        .analytics
                        .as_ref()
                        .map_or_else(|error| error.code(), |_| "ok")
                        .into(),
                    analytics: row.analytics.ok().map(OptionModel::from),
                })
                .collect();
            OptionPage {
                instrument: source.instrument.to_string(),
                currency: source.currency.clone(),
                effective_at: params.effective_at.clone(),
                known_at: params.known_at.clone(),
                underlying: snapshot.underlying.map(|quote| OptionUnderlying {
                    quote_at: quote.at,
                    observed_at: quote.observed_at,
                    spot_ticks: quote.spot.to_string(),
                    rate_units: quote.rate.to_string(),
                    dividend_yield_units: quote.yield_rate.to_string(),
                }),
                total_rows: snapshot.options.len() as u32,
                offset,
                next_offset,
                rows,
            }
        },
    );
    Ok(())
}

fn option_cutoffs(effective: &str, known: &str) -> Result<(i64, i64), ApiError> {
    parse_exact_utc(effective)
        .zip(parse_exact_utc(known))
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::BAD_REQUEST,
                "Supply exact effective and known UTC times.",
            )
        })
}

pub(crate) fn american_option(
    bytes: &[u8],
    emit: &mut dyn FnMut(ResearchPage) -> bool,
) -> Result<(), ApiError> {
    evaluate_american(request(bytes)?, &mut |result| {
        emit(ResearchPage::AmericanOption(result))
    })
}

pub(crate) fn evaluate_american(
    params: AmericanOptionQuery,
    emit: &mut dyn FnMut(AmericanOptionResponse) -> bool,
) -> Result<(), ApiError> {
    let (effective_at, known_at) = option_cutoffs(&params.effective_at, &params.known_at)?;
    if !(1..=40).contains(&params.contract_id.len())
        || !params
            .contract_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Select a valid American contract ID.",
        ));
    }
    let steps = params.steps.unwrap_or(128);
    let steps = u16::try_from(steps)
        .ok()
        .filter(|steps| (1..=MAX_AMERICAN_STEPS).contains(steps))
        .ok_or_else(|| {
            ApiError::new(StatusCode::BAD_REQUEST, "Use 1 to 256 whole pricing steps.")
        })?;
    if params
        .volatility
        .is_some_and(|volatility| !(0.0..=10.0).contains(&volatility))
    {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Use annual volatility from 0 to 10.",
        ));
    }
    let book = OptionBook::parse(&params.underlying_csv, &params.quotes_csv)
        .map_err(|error| analytical_error(error.to_string()))?;
    let source = book.underlying();
    let cash = params
        .cash_dividends_csv
        .as_deref()
        .map(|reports| parse_dividends(reports, &source.instrument))
        .transpose()
        .map_err(analytical_error)?;
    let result = book.american_valuation(
        cash.as_ref(),
        AmericanValuationRequest {
            contract_id: &params.contract_id,
            effective_at,
            known_at,
            max_age: params.max_age.unwrap_or_else(default_quote_age),
            steps,
            volatility: params.volatility,
        },
    );
    let (status, price, volatility, dividends) = match result {
        Ok(result) => (
            "value",
            Some(result.model.price),
            Some(result.model.volatility),
            result
                .dividends
                .into_iter()
                .map(|row| AppliedDividend {
                    id: row.id.clone(),
                    announced_at: row.announced_at,
                    ex_at: row.ex_at,
                    pay_at: row.pay_at,
                    observed_at: row.observed_at,
                    currency: row.currency.clone(),
                    amount_per_share_ticks: row.amount_per_share.to_string(),
                })
                .collect(),
        ),
        Err(CashOptionError::Quote(status)) => (status.code(), None, None, Vec::new()),
        Err(CashOptionError::InstrumentMismatch) => {
            return Err(analytical_error(
                "Cash dividend instrument must match the option chain.".into(),
            ))
        }
        Err(CashOptionError::CurrencyMismatch) => {
            return Err(analytical_error(
                "Cash dividend currency must match the option chain.".into(),
            ))
        }
    };
    emit(AmericanOptionResponse {
        contract_id: params.contract_id,
        currency: source.currency.clone(),
        effective_at: params.effective_at,
        known_at: params.known_at,
        status: status.into(),
        price,
        volatility,
        dividends,
    });
    Ok(())
}
