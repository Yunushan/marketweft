use crate::{
    actions::{gcd, Ratio},
    delisting::valid_currency,
    dividend::parse_return_dividends,
    history::valid_second,
    session_weekday_returns::session_final_bars,
    wide_unsigned::WideUnsigned,
    Bar, Dividend, DividendBook, Instrument, ProviderHistory, Session, SessionReturnClose, Split,
    SCALE,
};

const PERCENT_SCALE: u128 = 100 * SCALE as u128;
const INDEX_SCALE: u128 = 1_000_000_000_000;
pub(crate) const INDEX_BASE: u128 = 100 * INDEX_SCALE;
const PRECISION_ERROR: &str = "Total return exceeds the supported fixed-point precision.";
const ONE: Ratio = Ratio {
    numerator: 1,
    denominator: 1,
};
const ZERO: Ratio = Ratio {
    numerator: 0,
    denominator: 1,
};

pub struct SessionTotalReturnQuery<'a> {
    pub instrument: &'a Instrument,
    pub currency: &'a str,
    pub interval_seconds: u32,
    pub known_through: i64,
    pub splits_csv: Option<&'a str>,
    pub dividends_csv: Option<&'a str>,
}

pub struct SessionTotalReturnSeries<'a> {
    pub instrument: &'a Instrument,
    pub bars: &'a [Bar],
    pub splits_csv: Option<&'a str>,
    pub dividends_csv: Option<&'a str>,
}

#[derive(Clone, Copy)]
pub enum SessionTotalReturnPriceSource<'a> {
    Raw(&'a [Bar]),
    Provider(&'a ProviderHistory),
}

pub struct ObservedSessionTotalReturnSeries<'a> {
    pub instrument: &'a Instrument,
    pub prices: SessionTotalReturnPriceSource<'a>,
    pub splits_csv: Option<&'a str>,
    pub dividends_csv: Option<&'a str>,
}

impl<'a> From<SessionTotalReturnSeries<'a>> for ObservedSessionTotalReturnSeries<'a> {
    fn from(series: SessionTotalReturnSeries<'a>) -> Self {
        Self {
            instrument: series.instrument,
            prices: SessionTotalReturnPriceSource::Raw(series.bars),
            splits_csv: series.splits_csv,
            dividends_csv: series.dividends_csv,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum TotalReturnStatus {
    Baseline,
    Complete,
    MissingClose,
    MissingPrior,
    NonpositiveClose,
    NonpositivePrior,
    CurrencyMismatch,
    MissingWithholding,
}

impl TotalReturnStatus {
    /// Stable research protocol status name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Complete => "complete",
            Self::MissingClose => "missing-close",
            Self::MissingPrior => "missing-prior",
            Self::NonpositiveClose => "nonpositive-close",
            Self::NonpositivePrior => "nonpositive-prior",
            Self::CurrencyMismatch => "currency-mismatch",
            Self::MissingWithholding => "missing-withholding",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionTotalReturn {
    pub trading_date: i64,
    pub closed_at: i64,
    pub prior: Option<SessionReturnClose>,
    pub current: Option<SessionReturnClose>,
    pub split_numerator: u128,
    pub split_denominator: u128,
    pub split_count: u16,
    pub dividend_count: u16,
    pub split_report_at: Option<i64>,
    pub dividend_report_at: Option<i64>,
    /// Cash per prior share in millionths, on the gross or reported net basis of the request.
    pub cash_ticks: Option<i128>,
    /// Session total return in millionths of a percentage point.
    pub percent: Option<i128>,
    /// Value of the continuously linked index in millionths of an index point.
    pub index_ticks: Option<i128>,
    pub status: TotalReturnStatus,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionTotalReturnComparison {
    pub series: SessionTotalReturn,
    pub benchmark: SessionTotalReturn,
    /// Series total return minus benchmark total return, in millionths of a percentage point.
    pub active_percent: Option<i128>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SessionCloseObservation {
    pub bar_at: i64,
    pub observed_at: i64,
    pub withdrawn: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservedSessionTotalReturn {
    pub row: SessionTotalReturn,
    pub prior_price_observation: Option<SessionCloseObservation>,
    pub current_price_observation: Option<SessionCloseObservation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservedSessionTotalReturnComparison {
    pub series: ObservedSessionTotalReturn,
    pub benchmark: ObservedSessionTotalReturn,
    pub active_percent: Option<i128>,
}

enum Event<'a> {
    Split(&'a Split),
    Cash(&'a Dividend, Option<i64>),
    CapitalReturn(&'a Dividend),
}

#[derive(Clone, Copy, Default)]
pub(crate) enum ReturnCashBasis {
    #[default]
    Gross,
    ReportedNet,
}

#[derive(Default)]
pub(crate) struct KnownReturnActions {
    splits: Vec<Split>,
    dividends: Option<std::sync::Arc<DividendBook>>,
    capital_returns: Option<std::sync::Arc<DividendBook>>,
    basis: ReturnCashBasis,
}

impl KnownReturnActions {
    pub(crate) fn parse(
        instrument: &Instrument,
        splits_csv: Option<&str>,
        dividends_csv: Option<&str>,
        known: i64,
        basis: ReturnCashBasis,
    ) -> Result<Self, String> {
        Ok(ReturnActionReports::parse(instrument, splits_csv, dividends_csv)?.known(known, basis))
    }
}

enum ReturnSplits {
    Original(crate::SplitBook),
    Revised(crate::SplitRevisionBook),
}

pub(crate) struct ReturnActionReports {
    splits: Option<ReturnSplits>,
    dividends: Option<std::sync::Arc<DividendBook>>,
    capital_returns: Option<std::sync::Arc<DividendBook>>,
}

impl ReturnActionReports {
    pub(crate) fn parse(
        instrument: &Instrument,
        splits: Option<&str>,
        dividends: Option<&str>,
    ) -> Result<Self, String> {
        let splits = splits
            .map(|csv| {
                let header = csv
                    .trim_start_matches('\u{feff}')
                    .lines()
                    .find(|line| !line.trim().is_empty());
                if header.is_some_and(|line| line.trim().starts_with("instrument,action_id,")) {
                    crate::parse_split_revisions(csv, instrument).map(ReturnSplits::Revised)
                } else {
                    crate::parse_splits(csv, instrument).map(ReturnSplits::Original)
                }
            })
            .transpose()?;
        let dividends = dividends
            .map(|csv| parse_return_dividends(csv, instrument).map(std::sync::Arc::new))
            .transpose()?;
        Ok(Self {
            splits,
            dividends,
            capital_returns: None,
        })
    }

    pub(crate) fn with_capital_returns(mut self, book: Option<&DividendBook>) -> Self {
        self.capital_returns = book.cloned().map(std::sync::Arc::new);
        self
    }

    pub(crate) fn known(&self, known: i64, basis: ReturnCashBasis) -> KnownReturnActions {
        let splits = match &self.splits {
            Some(ReturnSplits::Original(book)) => book.known_effective(known).copied().collect(),
            Some(ReturnSplits::Revised(book)) => book.known_effective(known),
            None => Vec::new(),
        };
        KnownReturnActions {
            splits,
            dividends: self.dividends.clone(),
            capital_returns: self.capital_returns.clone(),
            basis,
        }
    }
}

struct SessionReturnResult {
    observed: ObservedSessionTotalReturn,
    gross: Option<Ratio>,
    index: Option<u128>,
    capital_return_count: u16,
    capital_return_report_at: Option<i64>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct LinkedReturnWindow {
    pub index: u128,
    pub percent: i128,
    pub split_count: u32,
    pub dividend_count: u32,
    pub capital_return_count: u32,
    pub capital_return_report_at: Option<i64>,
    pub split_report_at: Option<i64>,
    pub dividend_report_at: Option<i64>,
}

pub(crate) enum LinkedReturnResult {
    Complete(LinkedReturnWindow),
    CurrencyMismatch,
    MissingWithholding(i64),
}

pub(crate) fn linked_return_window(
    sessions: &[Session],
    closes: &[i64],
    currency: &str,
    known: i64,
    reports: &KnownReturnActions,
) -> Result<LinkedReturnResult, String> {
    let rows = calculate_total_returns(
        sessions,
        closes.iter().copied().map(Some),
        None,
        currency,
        known,
        1,
        reports,
    )?;
    for result in &rows {
        let row = &result.observed.row;
        match row.status {
            TotalReturnStatus::CurrencyMismatch => return Ok(LinkedReturnResult::CurrencyMismatch),
            TotalReturnStatus::MissingWithholding => {
                return Ok(LinkedReturnResult::MissingWithholding(row.closed_at));
            }
            _ => {}
        }
    }
    let index = rows
        .last()
        .and_then(|row| row.index)
        .ok_or("The complete close window could not be linked.")?;
    let percent = percentage(Ratio {
        numerator: index,
        denominator: INDEX_BASE,
    })
    .ok_or(PRECISION_ERROR)?;
    let mut window = LinkedReturnWindow {
        index,
        percent,
        split_count: 0,
        dividend_count: 0,
        capital_return_count: 0,
        capital_return_report_at: None,
        split_report_at: None,
        dividend_report_at: None,
    };
    for result in rows {
        let row = result.observed.row;
        window.split_count += u32::from(row.split_count);
        window.dividend_count += u32::from(row.dividend_count);
        window.capital_return_count += u32::from(result.capital_return_count);
        window.capital_return_report_at = window
            .capital_return_report_at
            .max(result.capital_return_report_at);
        window.split_report_at = window.split_report_at.max(row.split_report_at);
        window.dividend_report_at = window.dividend_report_at.max(row.dividend_report_at);
    }
    Ok(LinkedReturnResult::Complete(window))
}

impl Event<'_> {
    fn key(&self) -> (i64, u8) {
        match self {
            Event::Split(split) => (split.effective_at, 0),
            Event::Cash(report, _) | Event::CapitalReturn(report) => (report.ex_at, 1),
        }
    }
}

/// Reconstruct gross close-to-close total returns from the reports visible at
/// the cutoff. Distributions use the share basis in force at their ex time.
pub fn session_total_returns(
    sessions: &[Session],
    bars: &[Bar],
    query: SessionTotalReturnQuery<'_>,
) -> Result<Vec<SessionTotalReturn>, String> {
    session_returns_at_basis(sessions, bars, query, ReturnCashBasis::Gross)
}

/// Reconstruct net session total returns from raw prices and reported withholding.
pub fn session_net_total_returns(
    sessions: &[Session],
    bars: &[Bar],
    query: SessionTotalReturnQuery<'_>,
) -> Result<Vec<SessionTotalReturn>, String> {
    session_returns_at_basis(sessions, bars, query, ReturnCashBasis::ReportedNet)
}

pub(crate) fn session_returns_at_basis(
    sessions: &[Session],
    bars: &[Bar],
    query: SessionTotalReturnQuery<'_>,
    basis: ReturnCashBasis,
) -> Result<Vec<SessionTotalReturn>, String> {
    Ok(observe_total_returns(
        sessions,
        SessionTotalReturnPriceSource::Raw(bars),
        query,
        basis,
    )?
    .into_iter()
    .map(|result| result.observed.row)
    .collect())
}

/// Use provider prices known by the cutoff and retain the evidence for each exact final bar.
pub fn observed_session_total_returns(
    sessions: &[Session],
    prices: SessionTotalReturnPriceSource<'_>,
    query: SessionTotalReturnQuery<'_>,
) -> Result<Vec<ObservedSessionTotalReturn>, String> {
    observed_session_total_returns_at_basis(sessions, prices, query, ReturnCashBasis::Gross)
}

/// Replay net session returns and preserve the provider reports for each close.
pub fn observed_session_net_total_returns(
    sessions: &[Session],
    prices: SessionTotalReturnPriceSource<'_>,
    query: SessionTotalReturnQuery<'_>,
) -> Result<Vec<ObservedSessionTotalReturn>, String> {
    observed_session_total_returns_at_basis(sessions, prices, query, ReturnCashBasis::ReportedNet)
}

pub(crate) fn observed_session_total_returns_at_basis(
    sessions: &[Session],
    prices: SessionTotalReturnPriceSource<'_>,
    query: SessionTotalReturnQuery<'_>,
    basis: ReturnCashBasis,
) -> Result<Vec<ObservedSessionTotalReturn>, String> {
    Ok(observe_total_returns(sessions, prices, query, basis)?
        .into_iter()
        .map(|result| result.observed)
        .collect())
}

/// Compare two histories in the same quote currency and on the same session calendar.
/// Both legs must have a valid return for the active percentage to be available.
pub fn compare_session_total_returns(
    sessions: &[Session],
    interval_seconds: u32,
    known_through: i64,
    currency: &str,
    series: SessionTotalReturnSeries<'_>,
    benchmark: SessionTotalReturnSeries<'_>,
) -> Result<Vec<SessionTotalReturnComparison>, String> {
    compare_session_total_returns_at_basis(
        sessions,
        interval_seconds,
        known_through,
        currency,
        series,
        benchmark,
        ReturnCashBasis::Gross,
    )
}

/// Compare two raw histories after the reported withholding for each leg.
pub fn compare_session_net_total_returns(
    sessions: &[Session],
    interval_seconds: u32,
    known_through: i64,
    currency: &str,
    series: SessionTotalReturnSeries<'_>,
    benchmark: SessionTotalReturnSeries<'_>,
) -> Result<Vec<SessionTotalReturnComparison>, String> {
    compare_session_total_returns_at_basis(
        sessions,
        interval_seconds,
        known_through,
        currency,
        series,
        benchmark,
        ReturnCashBasis::ReportedNet,
    )
}

pub(crate) fn compare_session_total_returns_at_basis(
    sessions: &[Session],
    interval_seconds: u32,
    known_through: i64,
    currency: &str,
    series: SessionTotalReturnSeries<'_>,
    benchmark: SessionTotalReturnSeries<'_>,
    basis: ReturnCashBasis,
) -> Result<Vec<SessionTotalReturnComparison>, String> {
    Ok(compare_observed_session_total_returns_at_basis(
        sessions,
        interval_seconds,
        known_through,
        currency,
        series.into(),
        benchmark.into(),
        basis,
    )?
    .into_iter()
    .map(|row| SessionTotalReturnComparison {
        series: row.series.row,
        benchmark: row.benchmark.row,
        active_percent: row.active_percent,
    })
    .collect())
}

/// Compare two independently observed price and corporate-action histories.
pub fn compare_observed_session_total_returns(
    sessions: &[Session],
    interval_seconds: u32,
    known_through: i64,
    currency: &str,
    series: ObservedSessionTotalReturnSeries<'_>,
    benchmark: ObservedSessionTotalReturnSeries<'_>,
) -> Result<Vec<ObservedSessionTotalReturnComparison>, String> {
    compare_observed_session_total_returns_at_basis(
        sessions,
        interval_seconds,
        known_through,
        currency,
        series,
        benchmark,
        ReturnCashBasis::Gross,
    )
}

/// Compare net returns with each leg's own observed prices and withholding.
pub fn compare_observed_session_net_total_returns(
    sessions: &[Session],
    interval_seconds: u32,
    known_through: i64,
    currency: &str,
    series: ObservedSessionTotalReturnSeries<'_>,
    benchmark: ObservedSessionTotalReturnSeries<'_>,
) -> Result<Vec<ObservedSessionTotalReturnComparison>, String> {
    compare_observed_session_total_returns_at_basis(
        sessions,
        interval_seconds,
        known_through,
        currency,
        series,
        benchmark,
        ReturnCashBasis::ReportedNet,
    )
}

pub(crate) fn compare_observed_session_total_returns_at_basis(
    sessions: &[Session],
    interval_seconds: u32,
    known_through: i64,
    currency: &str,
    series: ObservedSessionTotalReturnSeries<'_>,
    benchmark: ObservedSessionTotalReturnSeries<'_>,
    basis: ReturnCashBasis,
) -> Result<Vec<ObservedSessionTotalReturnComparison>, String> {
    if series.instrument == benchmark.instrument {
        return Err("Choose two different instruments for the total-return comparison.".into());
    }
    let observe = |input: ObservedSessionTotalReturnSeries<'_>| {
        observe_total_returns(
            sessions,
            input.prices,
            SessionTotalReturnQuery {
                instrument: input.instrument,
                currency,
                interval_seconds,
                known_through,
                splits_csv: input.splits_csv,
                dividends_csv: input.dividends_csv,
            },
            basis,
        )
    };
    let series = observe(series)?;
    let benchmark = observe(benchmark)?;
    series
        .into_iter()
        .zip(benchmark)
        .map(|(series, benchmark)| {
            let active_percent = series
                .gross
                .zip(benchmark.gross)
                .map(|(a, b)| active_percentage(a, b).ok_or(PRECISION_ERROR))
                .transpose()?;
            Ok(ObservedSessionTotalReturnComparison {
                series: series.observed,
                benchmark: benchmark.observed,
                active_percent,
            })
        })
        .collect()
}

fn observe_total_returns(
    sessions: &[Session],
    prices: SessionTotalReturnPriceSource<'_>,
    query: SessionTotalReturnQuery<'_>,
    basis: ReturnCashBasis,
) -> Result<Vec<SessionReturnResult>, String> {
    let SessionTotalReturnQuery {
        instrument,
        currency,
        interval_seconds,
        known_through,
        splits_csv,
        dividends_csv,
    } = query;
    if !valid_currency(currency) || !valid_second(known_through) {
        return Err("Use a three-letter uppercase quote currency and exact UTC cutoff.".into());
    }
    let reports =
        KnownReturnActions::parse(instrument, splits_csv, dividends_csv, known_through, basis)?;
    let (known_bars, provider) = match prices {
        SessionTotalReturnPriceSource::Raw(bars) => (
            session_final_bars(sessions, bars, interval_seconds, known_through)?,
            None,
        ),
        SessionTotalReturnPriceSource::Provider(history) => {
            if history.instrument() != instrument {
                return Err(
                    "Provider price observations must match the total-return instrument.".into(),
                );
            }
            let bars: Vec<_> = history
                .as_of(known_through, known_through)?
                .into_iter()
                .map(|price| price.bar)
                .collect();
            (
                session_final_bars(sessions, &bars, interval_seconds, known_through)?,
                Some(history),
            )
        }
    };
    calculate_total_returns(
        sessions,
        known_bars
            .into_iter()
            .map(|bar| bar.map(|value| value.close)),
        provider,
        currency,
        known_through,
        interval_seconds,
        &reports,
    )
}

fn calculate_total_returns(
    sessions: &[Session],
    closes: impl Iterator<Item = Option<i64>>,
    provider: Option<&ProviderHistory>,
    currency: &str,
    known_through: i64,
    interval_seconds: u32,
    reports: &KnownReturnActions,
) -> Result<Vec<SessionReturnResult>, String> {
    let mut events: Vec<_> = reports.splits.iter().map(Event::Split).collect();
    if let Some(book) = &reports.dividends {
        events.extend(
            book.known_reports(known_through)
                .filter(|report| report.ex_at <= known_through && report.amount_per_share > 0)
                .map(|report| {
                    let reinvested = match reports.basis {
                        ReturnCashBasis::Gross => Some(report.amount_per_share),
                        ReturnCashBasis::ReportedNet => book
                            .withholding_for(report)
                            .map(|withholding| report.amount_per_share - withholding),
                    };
                    Event::Cash(report, reinvested)
                }),
        );
    }
    if let Some(book) = &reports.capital_returns {
        events.extend(
            book.known_reports(known_through)
                .filter(|report| report.ex_at <= known_through)
                .map(Event::CapitalReturn),
        );
    }
    events.sort_by_key(Event::key);
    let interval = i64::from(interval_seconds);
    for split in &reports.splits {
        let t = split.effective_at;
        let candidate = sessions.partition_point(|session| session.close <= t);
        if sessions
            .get(candidate)
            .is_some_and(|session| t > session.open && (t - session.open) % interval != 0)
        {
            return Err(
                "A known split falls inside a session bar. Use a boundary-aligned calendar.".into(),
            );
        }
    }
    let mut rows = Vec::new();
    let mut prior: Option<SessionReturnClose> = None;
    let mut prior_price_observation = None;
    let mut base_seen = false;
    let mut index = None;
    let mut remaining = events.as_slice();
    for (session, close) in sessions
        .iter()
        .zip(closes)
        .take_while(|(session, _)| session.close <= known_through)
    {
        if !valid_second(session.open)
            || !valid_second(session.close)
            || !(-720..=840).contains(&session.utc_offset_minutes)
        {
            return Err("Supply valid UTC session boundaries and opening offsets.".into());
        }
        let trading_date =
            (session.open + i64::from(session.utc_offset_minutes) * 60).div_euclid(86_400) * 86_400;
        if !valid_second(trading_date) {
            return Err("Use a trading date within the supported calendar.".into());
        }
        let last_start = session.open + (session.close - session.open - 1) / interval * interval;
        let current_price_observation = provider
            .and_then(|history| history.latest_observation(last_start, known_through))
            .map(|report| SessionCloseObservation {
                bar_at: last_start,
                observed_at: report.observed_at,
                withdrawn: report.bar.is_none(),
            });
        let (actions, rest) =
            remaining.split_at(remaining.partition_point(|event| event.key().0 <= last_start));
        remaining = rest;
        let actions = if rows.is_empty() { &[] } else { actions };
        let adjustment = SessionAdjustments::calculate(actions, currency)?;
        let current = close.map(|ticks| SessionReturnClose {
            at: session.close,
            ticks,
        });

        let status = match (prior, current) {
            (_, None) => TotalReturnStatus::MissingClose,
            (_, Some(close)) if close.ticks <= 0 => TotalReturnStatus::NonpositiveClose,
            _ if !base_seen => TotalReturnStatus::Baseline,
            (None, _) => TotalReturnStatus::MissingPrior,
            (Some(close), _) if close.ticks <= 0 => TotalReturnStatus::NonpositivePrior,
            _ if adjustment.currency_mismatch => TotalReturnStatus::CurrencyMismatch,
            _ if adjustment.missing_withholding => TotalReturnStatus::MissingWithholding,
            _ => TotalReturnStatus::Complete,
        };
        let mut gross_ratio = None;
        let mut percent = None;
        match status {
            TotalReturnStatus::Baseline => {
                base_seen = true;
                index = Some(INDEX_BASE);
            }
            TotalReturnStatus::Complete => {
                let previous = prior.expect("a complete return has a prior close");
                let latest = current.expect("a complete return has a current close");
                let gross = adjustment.gross_ratio(previous.ticks as u128, latest.ticks as u128)?;
                percent = Some(percentage(gross).ok_or(PRECISION_ERROR)?);
                gross_ratio = Some(gross);
                if let Some(level) = index {
                    let linked = rounded_product(gross, level).ok_or(PRECISION_ERROR)?;
                    index = Some(linked);
                }
            }
            _ => index = None,
        }
        let display_index = index
            .map(|value| {
                rounded_product(
                    Ratio {
                        numerator: value,
                        denominator: INDEX_SCALE,
                    },
                    SCALE as u128,
                )
                .and_then(|value| i128::try_from(value).ok())
                .ok_or(PRECISION_ERROR)
            })
            .transpose()?;
        rows.push(SessionReturnResult {
            observed: ObservedSessionTotalReturn {
                prior_price_observation,
                current_price_observation,
                row: SessionTotalReturn {
                    trading_date,
                    closed_at: session.close,
                    prior,
                    current,
                    split_numerator: adjustment.split.numerator,
                    split_denominator: adjustment.split.denominator,
                    split_count: adjustment.split_count,
                    dividend_count: adjustment.dividend_count,
                    split_report_at: adjustment.split_report_at,
                    dividend_report_at: adjustment.dividend_report_at,
                    cash_ticks: if adjustment.currency_mismatch || adjustment.missing_withholding {
                        None
                    } else {
                        Some(
                            i128::try_from(rounded(adjustment.cash))
                                .map_err(|_| PRECISION_ERROR)?,
                        )
                    },
                    percent,
                    index_ticks: display_index,
                    status,
                },
            },
            gross: gross_ratio,
            index,
            capital_return_count: adjustment.capital_return_count,
            capital_return_report_at: adjustment.capital_return_report_at,
        });
        prior = current;
        prior_price_observation = current_price_observation;
    }
    Ok(rows)
}

fn active_percentage(series: Ratio, benchmark: Ratio) -> Option<i128> {
    let negative = WideUnsigned::product(series.numerator, benchmark.denominator)
        < WideUnsigned::product(benchmark.numerator, series.denominator);
    let (larger, smaller) = if negative {
        (benchmark, series)
    } else {
        (series, benchmark)
    };
    let (larger_whole, larger_remainder) = scaled_parts(larger)?;
    let (smaller_whole, smaller_remainder) = scaled_parts(smaller)?;
    let whole = larger_whole - smaller_whole;
    let left = WideUnsigned::product(larger_remainder, smaller.denominator);
    let right = WideUnsigned::product(smaller_remainder, larger.denominator);
    let divisor = WideUnsigned::product(larger.denominator, smaller.denominator);
    // Compare the signed fractional difference with half a tick without doubling it.
    let magnitude = if left >= right {
        let delta = left.subtract(right);
        whole.checked_add(u128::from(delta >= divisor.subtract(delta)))?
    } else {
        let delta = right.subtract(left);
        whole - u128::from(delta > divisor.subtract(delta))
    };
    let signed = i128::try_from(magnitude).ok()?;
    Some(if negative { -signed } else { signed })
}

fn scaled_parts(ratio: Ratio) -> Option<(u128, u128)> {
    let divisor = ratio.denominator;
    let whole = (ratio.numerator / divisor).checked_mul(PERCENT_SCALE)?;
    let fraction = ratio.numerator % divisor;
    let (quotient, remainder) = if let Some(scaled) = fraction.checked_mul(PERCENT_SCALE) {
        (scaled / divisor, scaled % divisor)
    } else {
        let scaled = WideUnsigned::product(fraction, PERCENT_SCALE);
        let (mut low, mut high) = (0, PERCENT_SCALE - 1);
        while low < high {
            let middle = low + (high - low).div_ceil(2);
            if WideUnsigned::product(middle, divisor) <= scaled {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        (
            low,
            scaled.subtract(WideUnsigned::product(low, divisor)).low,
        )
    };
    Some((whole.checked_add(quotient)?, remainder))
}

struct SessionAdjustments {
    split: Ratio,
    cash: Ratio,
    split_count: u16,
    dividend_count: u16,
    capital_return_count: u16,
    capital_return_report_at: Option<i64>,
    split_report_at: Option<i64>,
    dividend_report_at: Option<i64>,
    currency_mismatch: bool,
    missing_withholding: bool,
}

impl SessionAdjustments {
    fn calculate(actions: &[Event<'_>], currency: &str) -> Result<Self, String> {
        let mut result = Self {
            split: ONE,
            cash: ZERO,
            split_count: 0,
            dividend_count: 0,
            capital_return_count: 0,
            capital_return_report_at: None,
            split_report_at: None,
            dividend_report_at: None,
            currency_mismatch: false,
            missing_withholding: false,
        };
        // Work backwards into the prior close's share basis. Cash at a split
        // timestamp is in post-split terms and enters before undoing the split.
        for action in actions.iter().rev() {
            match action {
                Event::Split(split) => {
                    result.split_count += 1;
                    result.split_report_at = result.split_report_at.max(Some(split.observed_at));
                    result.split = result
                        .split
                        .multiply(split.new_shares.into(), split.old_shares.into())
                        .ok_or(PRECISION_ERROR)?;
                    result.cash = result
                        .cash
                        .multiply(split.new_shares.into(), split.old_shares.into())
                        .ok_or(PRECISION_ERROR)?;
                }
                Event::Cash(report, reinvested) => {
                    result.dividend_count += 1;
                    result.dividend_report_at =
                        result.dividend_report_at.max(Some(report.observed_at));
                    result.include_cash(report, *reinvested, currency)?;
                }
                Event::CapitalReturn(report) => {
                    result.capital_return_count += 1;
                    result.capital_return_report_at = result
                        .capital_return_report_at
                        .max(Some(report.observed_at));
                    result.include_cash(report, Some(report.amount_per_share), currency)?;
                }
            }
        }
        Ok(result)
    }

    fn include_cash(
        &mut self,
        report: &Dividend,
        reinvested: Option<i64>,
        currency: &str,
    ) -> Result<(), String> {
        if report.currency != currency && reinvested != Some(0) {
            self.currency_mismatch = true;
        } else if let Some(amount) = reinvested {
            self.cash = add(
                self.cash,
                Ratio {
                    numerator: amount as u128,
                    denominator: 1,
                },
            )
            .ok_or(PRECISION_ERROR)?;
        } else {
            self.missing_withholding = true;
        }
        Ok(())
    }

    fn gross_ratio(&self, prior: u128, current: u128) -> Result<Ratio, String> {
        self.split
            .multiply(current, 1)
            .and_then(|value| add(value, self.cash))
            .and_then(|value| value.multiply(1, prior))
            .ok_or_else(|| PRECISION_ERROR.into())
    }
}

fn add(left: Ratio, right: Ratio) -> Option<Ratio> {
    let common = gcd(left.denominator, right.denominator);
    let left_scale = right.denominator / common;
    let right_scale = left.denominator / common;
    let numerator = left
        .numerator
        .checked_mul(left_scale)?
        .checked_add(right.numerator.checked_mul(right_scale)?)?;
    let denominator = left.denominator.checked_mul(left_scale)?;
    let divisor = gcd(numerator, denominator);
    Some(Ratio {
        numerator: numerator / divisor,
        denominator: denominator / divisor,
    })
}

fn rounded(value: Ratio) -> u128 {
    value.numerator / value.denominator
        + u128::from(value.numerator % value.denominator >= value.denominator.div_ceil(2))
}

fn rounded_product(value: Ratio, scalar: u128) -> Option<u128> {
    value.multiply(scalar, 1).map(rounded)
}

fn percentage(gross: Ratio) -> Option<i128> {
    let delta = Ratio {
        numerator: gross.numerator.abs_diff(gross.denominator),
        denominator: gross.denominator,
    };
    let magnitude = i128::try_from(rounded_product(delta, PERCENT_SCALE)?).ok()?;
    Some(if gross.numerator < gross.denominator {
        -magnitude
    } else {
        magnitude
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_return_rounds_the_exact_signed_difference_once() {
        let ratio = |numerator, denominator| Ratio {
            numerator,
            denominator,
        };
        let a = ratio(10_000_000_049, 10_000_000_000);
        let b = ratio(9_999_999_951, 10_000_000_000);
        assert_eq!(percentage(a), Some(0));
        assert_eq!(percentage(b), Some(0));
        assert_eq!(active_percentage(a, b), Some(1));
        assert_eq!(active_percentage(b, a), Some(-1));
        let a = ratio(400_000_005, 400_000_000);
        let b = ratio(400_000_003, 400_000_000);
        assert_eq!(active_percentage(a, b), Some(1));
        assert_eq!(active_percentage(b, a), Some(-1));
        assert_eq!(active_percentage(a, a), Some(0));
    }

    #[test]
    fn active_return_supports_full_width_fractional_products() {
        let a = Ratio {
            numerator: u128::MAX - 1,
            denominator: u128::MAX,
        };
        let b = Ratio {
            numerator: 1,
            denominator: 2,
        };
        assert_eq!(active_percentage(a, b), Some(50_000_000));
        assert_eq!(active_percentage(b, a), Some(-50_000_000));
    }
}
