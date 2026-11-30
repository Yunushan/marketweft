use std::collections::VecDeque;

use crate::{
    donchian::RollingExtrema,
    history::{validate_bar_time, validate_ohlcv},
    screen::rounded_div,
    Bar, MAX_BARS, MAX_TICKS,
};

// Fixed-point variance contributions keep sliding sums independent of earlier bars.
const LOG_SCALE: i128 = 1_000_000_000_000;
const VARIANCE_SCALE: i128 = LOG_SCALE.pow(2);
const VARIANCE_DIVISOR: i128 = VARIANCE_SCALE / 100_000_000_i128.pow(2);

/// Per-bar volatility estimates in millionths of a percentage point.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OhlcVolatility {
    pub garman_klass: i64,
    pub rogers_satchell: i64,
}

/// Square roots of the trailing mean intrabar variances for the two OHLC estimators.
/// A window is unavailable until full and while any of its prices are nonpositive.
pub fn rolling_ohlc_volatility(
    period: usize,
    bars: &[Bar],
) -> Result<Vec<Option<OhlcVolatility>>, String> {
    if !(1..=MAX_BARS).contains(&period) || bars.len() > MAX_BARS {
        return Err(
            "OHLC volatility requires a period of 1–100,000 and at most 100,000 bars.".into(),
        );
    }
    let mut window: VecDeque<Option<[i128; 2]>> = VecDeque::with_capacity(period.min(bars.len()));
    let mut sums = [0_i128; 2];
    let mut unavailable = 0;
    let divisor = period as i128 * VARIANCE_DIVISOR;
    let mut previous_time = None;

    bars.iter()
        .enumerate()
        .map(|(index, bar)| {
            validate_bar_time(bar.time, previous_time, index)?;
            validate_ohlcv(bar, index)?;
            previous_time = Some(bar.time);
            if window.len() == period {
                match window.pop_front().unwrap() {
                    Some([garman_klass, rogers_satchell]) => {
                        sums[0] -= garman_klass;
                        sums[1] -= rogers_satchell;
                    }
                    None => unavailable -= 1,
                }
            }
            let variance = intrabar_variance(bar);
            match variance {
                Some([garman_klass, rogers_satchell]) => {
                    sums[0] += garman_klass;
                    sums[1] += rogers_satchell;
                }
                None => unavailable += 1,
            }
            window.push_back(variance);
            Ok(
                (window.len() == period && unavailable == 0).then(|| OhlcVolatility {
                    garman_klass: rounded_volatility(sums[0], divisor),
                    rogers_satchell: rounded_volatility(sums[1], divisor),
                }),
            )
        })
        .collect()
}

fn intrabar_variance(bar: &Bar) -> Option<[i128; 2]> {
    if bar.low <= 0 {
        return None;
    }
    let range = log_ratio(bar.high, bar.low);
    let body = log_ratio(bar.close.max(bar.open), bar.close.min(bar.open));
    let garman_klass = 0.5 * range.powi(2) - (2.0 * std::f64::consts::LN_2 - 1.0) * body.powi(2);
    Some([garman_klass, rogers_satchell(bar)].map(variance_ticks))
}

fn rogers_satchell(bar: &Bar) -> f64 {
    log_ratio(bar.high, bar.open) * log_ratio(bar.high, bar.close)
        + log_ratio(bar.open, bar.low) * log_ratio(bar.close, bar.low)
}

fn variance_ticks(value: f64) -> i128 {
    (value * VARIANCE_SCALE as f64).round() as i128
}

fn log_ratio(high: i64, low: i64) -> f64 {
    // Subtract the integer prices first to retain one-tick moves at high prices.
    ((high - low) as f64 / low as f64).ln_1p()
}

fn rounded_volatility(sum: i128, divisor: i128) -> i64 {
    let floor = (sum / divisor).isqrt();
    let twice_midpoint = 2 * floor + 1;
    (floor + i128::from(4 * sum >= twice_midpoint.pow(2) * divisor)) as i64
}

/// Root-mean-square percentage drawdown from each close's trailing high.
/// Both trailing windows use the same period and require supported positive closes.
/// The result is in millionths of a percentage point.
pub fn ulcer_index(period: usize, closes: &[i64]) -> Result<Vec<Option<i64>>, String> {
    if !(1..=MAX_BARS).contains(&period) || closes.len() > MAX_BARS {
        return Err(
            "Ulcer Index periods must be 1–100,000 and histories at most 100,000 bars.".into(),
        );
    }
    if closes
        .iter()
        .any(|close| !(-MAX_TICKS..=MAX_TICKS).contains(close))
    {
        return Err("A close is outside the supported fixed-point range.".into());
    }

    // Scale drawdown ratios to 16 places before squaring. Even the widest
    // supported window keeps four times its squared sum inside i128.
    const DRAWDOWN_SCALE: i128 = 10_000_000_000_000_000;
    const OUTPUT_DIVISOR: i128 = (DRAWDOWN_SCALE / 100_000_000).pow(2);
    let divisor = period as i128 * OUTPUT_DIVISOR;
    let mut extrema = RollingExtrema::default();
    let mut squares = VecDeque::with_capacity(period.min(closes.len()));
    let mut sum = 0;

    Ok(closes
        .iter()
        .enumerate()
        .map(|(index, &close)| {
            let close_at = |at| closes[at];
            if let Some((high, _)) = extrema
                .advance(period, index, close_at, close_at)
                .filter(|&(_, low)| closes[low] > 0)
            {
                let peak = closes[high];
                let drawdown =
                    rounded_div(i128::from(peak - close) * DRAWDOWN_SCALE, i128::from(peak));
                let squared = drawdown * drawdown;
                if squares.len() == period {
                    sum -= squares.pop_front().unwrap();
                }
                squares.push_back(squared);
                sum += squared;
                return (squares.len() == period).then(|| rounded_volatility(sum, divisor));
            }
            squares.clear();
            sum = 0;
            None
        })
        .collect())
}

/// Per-observation volatility estimates in millionths of a percentage point.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LogVolatility {
    pub parkinson: Option<i64>,
    pub yang_zhang: Option<i64>,
    pub close_realized: Option<i64>,
    pub bipower: Option<i64>,
}

#[derive(Clone, Copy)]
struct OpenCloseLogs {
    gap: i128,
    body: i128,
    intrabar_variance: i128,
}

#[derive(Clone, Copy)]
struct LogObservation {
    range_variance: Option<i128>,
    open_close: Option<OpenCloseLogs>,
    close_return: Option<i128>,
    adjacent_product: i128,
}

#[derive(Default)]
struct LogWindow {
    range_count: i128,
    range_sum: i128,
    close_count: i128,
    close_squares: i128,
    open_close_count: i128,
    gap_sum: i128,
    gap_squares: i128,
    body_sum: i128,
    body_squares: i128,
    intrabar_sum: i128,
    bipower_sum: i128,
}

impl LogWindow {
    fn accumulate(&mut self, point: LogObservation, sign: i128) {
        if let Some(variance) = point.range_variance {
            self.range_count += sign;
            self.range_sum += sign * variance;
        }
        if let Some(value) = point.close_return {
            self.close_count += sign;
            self.close_squares += sign * value.pow(2);
        }
        if let Some(value) = point.open_close {
            self.open_close_count += sign;
            self.gap_sum += sign * value.gap;
            self.gap_squares += sign * value.gap.pow(2);
            self.body_sum += sign * value.body;
            self.body_squares += sign * value.body.pow(2);
            self.intrabar_sum += sign * value.intrabar_variance;
        }
        self.bipower_sum += sign * point.adjacent_product;
    }
}

/// Compare four volatility estimators at the same trailing window and original observation.
/// Parkinson uses high and low. Yang–Zhang needs a prior close and two or more OHLC bars.
/// The realized measures each need one close before their window of close-to-close returns.
pub fn rolling_log_volatility(period: usize, bars: &[Bar]) -> Result<Vec<LogVolatility>, String> {
    if !(1..=MAX_BARS).contains(&period) || bars.len() > MAX_BARS {
        return Err(
            "Log volatility requires a period of 1–100,000 and at most 100,000 bars.".into(),
        );
    }
    let length = period as i128;
    let mean_divisor = length * VARIANCE_DIVISOR;
    let mut window = VecDeque::<LogObservation>::with_capacity(period.min(bars.len()));
    let mut totals = LogWindow::default();
    let mut previous = None::<&Bar>;
    let weight = (period > 1).then(|| 0.34 / (1.34 + (length + 1) as f64 / (length - 1) as f64));

    bars.iter()
        .enumerate()
        .map(|(index, bar)| {
            validate_bar_time(bar.time, previous.map(|prior| prior.time), index)?;
            validate_ohlcv(bar, index)?;
            let previous_return = window.back().and_then(|prior| prior.close_return);
            let closing_base = previous.map(|prior| prior.close).filter(|close| *close > 0);
            let close_return = closing_base
                .filter(|_| bar.close > 0)
                .map(|base| signed_log_ticks(bar.close, base));
            let adjacent_product = close_return
                .zip(previous_return)
                .map_or(0, |(left, right)| (left * right).abs());
            let range_variance = (bar.low > 0).then(|| {
                variance_ticks(
                    log_ratio(bar.high, bar.low).powi(2) / (4.0 * std::f64::consts::LN_2),
                )
            });
            let open_close = closing_base
                .filter(|_| bar.low > 0)
                .map(|base| OpenCloseLogs {
                    gap: signed_log_ticks(bar.open, base),
                    body: signed_log_ticks(bar.close, bar.open),
                    intrabar_variance: variance_ticks(rogers_satchell(bar)),
                });
            previous = Some(bar);
            if window.len() == period {
                totals.accumulate(window.pop_front().unwrap(), -1);
            }
            let point = LogObservation {
                range_variance,
                open_close,
                close_return,
                adjacent_product,
            };
            totals.accumulate(point, 1);
            window.push_back(point);

            let yang_zhang = weight
                .filter(|_| totals.open_close_count == length)
                .map(|weight| {
                    let gap = sample_variance_ticks(length, totals.gap_sum, totals.gap_squares);
                    let body = sample_variance_ticks(length, totals.body_sum, totals.body_squares);
                    let intrabar = totals.intrabar_sum as f64 / length as f64;
                    let variance = gap as f64 + weight * body as f64 + (1.0 - weight) * intrabar;
                    rounded_volatility(variance.round() as i128, VARIANCE_DIVISOR)
                });
            let close_window = totals.close_count == length;
            let bipower = (period > 1 && close_window).then(|| {
                // Exclude the product that crosses the first boundary of the window.
                let internal = totals.bipower_sum - window.front().unwrap().adjacent_product;
                let weighted = (internal as f64 * std::f64::consts::FRAC_PI_2).round() as i128;
                rounded_volatility(weighted, (length - 1) * VARIANCE_DIVISOR)
            });
            Ok(LogVolatility {
                parkinson: (totals.range_count == length)
                    .then(|| rounded_volatility(totals.range_sum, mean_divisor)),
                yang_zhang,
                close_realized: close_window
                    .then(|| rounded_volatility(totals.close_squares, mean_divisor)),
                bipower,
            })
        })
        .collect()
}

fn signed_log_ticks(value: i64, base: i64) -> i128 {
    let magnitude = log_ratio(value.max(base), value.min(base));
    (magnitude * LOG_SCALE as f64).round() as i128 * i128::from((value - base).signum())
}

fn sample_variance_ticks(count: i128, sum: i128, squares: i128) -> i128 {
    // Center with exact integer sums before division so small variances survive large levels.
    rounded_div(count * squares - sum.pow(2), count * (count - 1))
}
