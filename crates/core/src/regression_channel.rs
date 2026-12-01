use std::collections::VecDeque;

use crate::{
    history::{valid_second, validate_bar_time, validate_ohlcv},
    price_momentum::validate_closes,
    screen::rounded_div,
    Bar, MAX_BARS, MAX_TICKS, SCALE,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegressionChannel {
    pub observations: usize,
    pub start_ticks: i64,
    pub end_ticks: i64,
    /// Symmetric half-width. Each fit defines how it measures residuals.
    pub residual_ticks: i64,
}

fn squared_centered_indexes(count: i128) -> i128 {
    // Sum of (2i - (count - 1))Â² for i from 0 through count - 1.
    count * (count * count - 1) / 3
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CloseRegressionValues {
    pub slope_ticks: i64,
    pub forecast_ticks: i64,
}

struct CloseRegressionWindow {
    count: i128,
    sum: i128,
    sum_z2: i128,
    sum_zy: i128,
    sum_squared: i128,
}

impl CloseRegressionWindow {
    fn price_numerator(&self, index: i128) -> i128 {
        let z = 2 * index - (self.count - 1);
        self.sum * self.sum_z2 + self.count * z * self.sum_zy
    }

    fn price_at(&self, index: i128) -> i64 {
        rounded_div(self.price_numerator(index), self.count * self.sum_z2) as i64
    }

    fn sums_of_squares(&self) -> (WideUnsigned, WideUnsigned) {
        let count = self.count as u128;
        let sum = self.sum.unsigned_abs();
        let variance = WideUnsigned::product(count, self.sum_squared as u128)
            .subtract(WideUnsigned::product(sum, sum));
        let covariance = self.sum_zy.unsigned_abs();
        // Both sums use the common denominator n * (n² − 1).
        let total = variance.times(count * count - 1);
        let explained = WideUnsigned::product(covariance, 3 * covariance);
        (total, explained)
    }
}

/// Fit closes to their observation index over a trailing window. Return the
/// signed slope in price ticks per observation and the next-index estimate
/// at the final observed bar. Each output rounds once.
pub fn rolling_close_regression(
    period: usize,
    closes: &[i64],
) -> Result<Vec<Option<CloseRegressionValues>>, String> {
    rolling_close_fits(period, closes, |_, window| CloseRegressionValues {
        slope_ticks: rounded_div(2 * window.sum_zy, window.sum_z2) as i64,
        forecast_ticks: window.price_at(window.count),
    })
}

/// Fit a least-squares line over each full trailing window of closes. Return
/// the fitted price at the last observed index, rounded once to whole ticks.
pub fn least_squares_moving_average(
    period: usize,
    closes: &[i64],
) -> Result<Vec<Option<i64>>, String> {
    rolling_close_fits(period, closes, |_, window| {
        window.price_at(window.count - 1)
    })
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CloseForecastErrors {
    pub fitted_residual_ticks: Option<i64>,
    pub forecast_error_ticks: Option<i64>,
    pub mean_absolute_error_ticks: Option<i64>,
}

/// Compare each observed close with its trailing fit and with the prior fit's
/// one-step forecast. Average absolute forecast errors across a full error window.
pub fn rolling_close_forecast_errors(
    period: usize,
    closes: &[i64],
) -> Result<Vec<CloseForecastErrors>, String> {
    let mut prior_forecast = None;
    let mut absolute_errors = VecDeque::new();
    let mut absolute_wholes = 0;
    let mut absolute_remainders = 0;
    let fitted = rolling_close_fits(period, closes, |index, window| {
        let divisor = window.count * window.sum_z2;
        let actual = i128::from(closes[index]) * divisor;
        let residual = actual - window.price_numerator(window.count - 1);
        let fitted_residual_ticks = Some(rounded_div(residual, divisor) as i64);
        let prior = prior_forecast.replace(window.price_numerator(window.count));
        let Some(prior) = prior else {
            return CloseForecastErrors {
                fitted_residual_ticks,
                ..CloseForecastErrors::default()
            };
        };

        let error = actual - prior;
        let absolute = error.abs();
        // Keep whole ticks and rational remainders separate so the full sum
        // cannot overflow even when its common-denominator numerator would.
        if absolute_errors.len() == period {
            let expired = absolute_errors.pop_front().unwrap();
            absolute_wholes -= expired / divisor;
            absolute_remainders -= expired % divisor;
        }
        absolute_errors.push_back(absolute);
        absolute_wholes += absolute / divisor;
        absolute_remainders += absolute % divisor;
        let mean_absolute_error_ticks = (absolute_errors.len() == period).then(|| {
            let fraction = (absolute_wholes % window.count) * divisor + absolute_remainders;
            let mean =
                absolute_wholes / window.count + rounded_div(fraction, window.count * divisor);
            mean as i64
        });
        CloseForecastErrors {
            fitted_residual_ticks,
            forecast_error_ticks: Some(rounded_div(error, divisor) as i64),
            mean_absolute_error_ticks,
        }
    })?;
    Ok(fitted.into_iter().map(Option::unwrap_or_default).collect())
}

/// Express the prior fit's one-step error as a percentage of the observed close.
/// A zero close leaves the output unavailable. Values are millionths of a percentage point.
pub fn rolling_forecast_oscillator(
    period: usize,
    closes: &[i64],
) -> Result<Vec<Option<i128>>, String> {
    let mut prior_forecast = None;
    let values = rolling_close_fits(period, closes, |index, window| {
        let prior = prior_forecast.replace(window.price_numerator(window.count))?;
        let actual = i128::from(closes[index]) * window.count * window.sum_z2;
        (actual != 0).then(|| forecast_error_percent(actual - prior, actual))
    })?;
    Ok(values.into_iter().map(Option::flatten).collect())
}

fn forecast_error_percent(error: i128, actual: i128) -> i128 {
    let scale = (100 * SCALE) as u64;
    let denominator = actual.unsigned_abs();
    let error_magnitude = error.unsigned_abs();
    let whole = error_magnitude / denominator;
    let remainder = error_magnitude % denominator;
    // The integral part is bounded by the supported prices. The fractional
    // numerator can exceed 128 bits when the regression window is large.
    let fraction = match remainder
        .checked_mul(u128::from(scale))
        .and_then(|n| n.checked_add(denominator / 2))
    {
        Some(scaled) => scaled / denominator,
        None => {
            let doubled = WideUnsigned::product(remainder, 2 * u128::from(scale));
            u128::from(largest_within(scale, |candidate| {
                WideUnsigned::product(denominator, 2 * u128::from(candidate) - 1) <= doubled
            }))
        }
    };
    ((whole * u128::from(scale) + fraction) as i128) * error.signum() * actual.signum()
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CloseRegressionDiagnostics {
    /// Explained variance in millionths of a percentage point.
    pub r_squared_percent_micros: Option<i64>,
    /// Sample residual standard deviation in price ticks.
    pub residual_standard_deviation_ticks: Option<i64>,
}

/// Measure the rolling close fit against the observed prices. Use observation
/// order and a least-squares line with an intercept. Round each result once.
pub fn rolling_close_regression_diagnostics(
    period: usize,
    closes: &[i64],
) -> Result<Vec<CloseRegressionDiagnostics>, String> {
    let windows = rolling_close_fits(period, closes, |_, window| {
        let count = window.count as u128;
        let (total, explained) = window.sums_of_squares();
        let residual = total.subtract(explained);
        let percent_scale = (100 * SCALE) as u64;
        let r_squared_percent_micros = if total == WideUnsigned::ZERO {
            None
        } else if explained == WideUnsigned::ZERO {
            Some(0)
        } else if residual == WideUnsigned::ZERO {
            Some(percent_scale as i64)
        } else {
            let scaled = explained.times(2 * u128::from(percent_scale));
            Some(largest_within(percent_scale, |ticks| {
                total.times(u128::from(2 * ticks - 1)) <= scaled
            }) as i64)
        };
        let residual_standard_deviation_ticks = (count > 2).then(|| {
            let divisor = count * (count * count - 1) * (count - 2);
            rounded_regression_error(residual, divisor)
        });
        CloseRegressionDiagnostics {
            r_squared_percent_micros,
            residual_standard_deviation_ticks,
        }
    })?;
    Ok(windows.into_iter().map(Option::unwrap_or_default).collect())
}

// Double-width products preserve exact half-tick thresholds when u128 is
// too small. The regression bounds keep every product within 256 bits.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct WideUnsigned {
    high: u128,
    low: u128,
}

impl WideUnsigned {
    const ZERO: Self = Self { high: 0, low: 0 };

    fn product(left: u128, right: u128) -> Self {
        let mask = u128::from(u64::MAX);
        let left_low = left & mask;
        let right_low = right & mask;
        let bottom = left_low * right_low;
        let cross_left = (left >> 64) * right_low;
        let cross_right = left_low * (right >> 64);
        let middle = (bottom >> 64) + (cross_left & mask) + (cross_right & mask);
        Self {
            high: (left >> 64) * (right >> 64)
                + (cross_left >> 64)
                + (cross_right >> 64)
                + (middle >> 64),
            low: (middle << 64) | (bottom & mask),
        }
    }

    fn subtract(self, other: Self) -> Self {
        let (low, borrow) = self.low.overflowing_sub(other.low);
        Self {
            high: self.high - other.high - u128::from(borrow),
            low,
        }
    }

    fn times(self, factor: u128) -> Self {
        let product = Self::product(self.low, factor);
        Self {
            high: self.high * factor + product.high,
            low: product.low,
        }
    }
}

fn rounded_regression_error(numerator: WideUnsigned, divisor: u128) -> i64 {
    if numerator == WideUnsigned::ZERO {
        return 0;
    }
    // Sample residual variance is at most 3 * MAX_TICKS² for n >= 3.
    // Prediction variance multiplies it by at most two because leverage is at most one.
    let scaled = numerator.times(4);
    largest_within(3 * MAX_TICKS as u64, |ticks| {
        let threshold = u128::from(2 * ticks - 1);
        WideUnsigned::product(threshold * threshold, divisor) <= scaled
    }) as i64
}

fn largest_within(bound: u64, at_least: impl Fn(u64) -> bool) -> u64 {
    let (mut lower, mut upper) = (0, bound);
    while lower < upper {
        let candidate = lower + (upper - lower).div_ceil(2);
        if at_least(candidate) {
            lower = candidate;
        } else {
            upper = candidate - 1;
        }
    }
    lower
}

fn rolling_close_fits<T>(
    period: usize,
    closes: &[i64],
    mut calculate: impl FnMut(usize, CloseRegressionWindow) -> T,
) -> Result<Vec<Option<T>>, String> {
    validate_closes(period, closes)?;
    if period < 2 {
        return Err("Regression studies need at least two bars per window.".into());
    }
    let count = period as i128;
    let sum_z2 = squared_centered_indexes(count);
    let mut sum = 0_i128;
    let mut weighted = 0_i128;
    let mut sum_squared = 0_i128;
    Ok(closes
        .iter()
        .enumerate()
        .map(|(index, &close)| {
            if let Some(expired) = index.checked_sub(period) {
                let expired = i128::from(closes[expired]);
                sum -= expired;
                sum_squared -= expired * expired;
                // Every remaining close moves one position toward index zero.
                weighted -= sum;
            }
            let price = i128::from(close);
            weighted += index.min(period - 1) as i128 * price;
            sum += price;
            sum_squared += price * price;
            (index + 1 >= period).then(|| {
                calculate(
                    index,
                    CloseRegressionWindow {
                        count,
                        sum,
                        sum_z2,
                        sum_zy: 2 * weighted - (count - 1) * sum,
                        sum_squared,
                    },
                )
            })
        })
        .collect())
}

/// Fit a least-squares line over closes between two exact observed UTC timestamps.
/// Samples are spaced by observation order. Gaps never introduce synthetic closes.
pub fn regression_channel(
    start_at: i64,
    end_at: i64,
    bars: &[Bar],
) -> Result<Option<RegressionChannel>, String> {
    fit_regression_channel(start_at, end_at, bars, |bar| (bar.close, bar.close))
}

/// Fit the closes over the selected range and enclose each observed high and low.
pub fn raff_regression_channel(
    start_at: i64,
    end_at: i64,
    bars: &[Bar],
) -> Result<Option<RegressionChannel>, String> {
    fit_regression_channel(start_at, end_at, bars, |bar| (bar.low, bar.high))
}

/// Fit closes by observation index using the median of all paired slopes and
/// the median intercept at that slope. The half-width is the median absolute
/// close residual. Up to 512 observed closes keeps pair selection bounded.
pub fn theil_sen_regression(
    start_at: i64,
    end_at: i64,
    bars: &[Bar],
) -> Result<Option<RegressionChannel>, String> {
    let Some(window) = regression_window(start_at, end_at, bars)? else {
        return Ok(None);
    };
    let observations = window.len();
    if observations > 512 {
        return Err(
            "Theil–Sen regression accepts up to 512 observed closes between the anchors.".into(),
        );
    }

    let mut slopes = Vec::with_capacity(observations * (observations - 1) / 2);
    for (left_index, left) in window.iter().enumerate() {
        for (offset, right) in window[left_index + 1..].iter().enumerate() {
            slopes.push((
                i128::from(right.close) - i128::from(left.close),
                (offset + 1) as i128,
            ));
        }
    }
    let compare = |&(rise_a, run_a): &(i128, i128), &(rise_b, run_b): &(i128, i128)| {
        (rise_a * run_b).cmp(&(rise_b * run_a))
    };
    let even = slopes.len().is_multiple_of(2);
    let middle = slopes.len() / 2;
    let (lower, &mut (upper_rise, upper_run), _) = slopes.select_nth_unstable_by(middle, compare);
    let (rise, run) = if even {
        let &(lower_rise, lower_run) = lower.iter().max_by(|a, b| compare(a, b)).unwrap();
        (
            lower_rise * upper_run + upper_rise * lower_run,
            2 * lower_run * upper_run,
        )
    } else {
        (upper_rise, upper_run)
    };

    // Keep both medians and both fitted prices rational until final tick rounding.
    let mut intercepts: Vec<i128> = window
        .iter()
        .enumerate()
        .map(|(index, bar)| i128::from(bar.close) * run - rise * index as i128)
        .collect();
    let start = doubled_median(&mut intercepts);
    let end = start + 2 * rise * (observations - 1) as i128;
    for intercept in &mut intercepts {
        *intercept = (2 * *intercept - start).abs();
    }
    Ok(Some(RegressionChannel {
        observations,
        start_ticks: rounded_div(start, 2 * run) as i64,
        end_ticks: rounded_div(end, 2 * run) as i64,
        residual_ticks: rounded_div(doubled_median(&mut intercepts), 4 * run) as i64,
    }))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuadraticRegressionChannel {
    /// Rounded fitted prices in the order of observed closes.
    pub fitted_ticks: Vec<i64>,
    /// Largest absolute close residual from the rounded fit.
    pub residual_ticks: i64,
}

/// Fit a quadratic by least squares over the inclusive range of observed closes.
/// The channel covers all selected closes at their exact observation indexes.
pub fn quadratic_regression_channel(
    start_at: i64,
    end_at: i64,
    bars: &[Bar],
) -> Result<Option<QuadraticRegressionChannel>, String> {
    let Some(window) = regression_window(start_at, end_at, bars)? else {
        return Ok(None);
    };
    if window.len() < 3 {
        return Err("Quadratic Regression Channel needs at least three observed closes.".into());
    }
    let count = window.len() as i128;
    let span = count - 1;
    let squared_span = count * count - 1;
    let quadratic_factor = count * count - 4;
    let linear_divisor = count * squared_span;
    let divisor = 4 * linear_divisor * quadratic_factor;
    // At z = 2i - (n - 1), the columns 1, z and 3z² - (n² - 1) are
    // orthogonal. Their squared sums are n, n(n² - 1)/3 and
    // 4n(n² - 1)(n² - 4)/5 respectively.
    let basis = |index: usize| {
        let z = 2 * index as i128 - span;
        (z, 3 * z * z - squared_span)
    };
    let mut sum = 0;
    let mut linear = 0;
    let mut quadratic = 0;
    for (index, bar) in window.iter().enumerate() {
        let (z, curve) = basis(index);
        let close = i128::from(bar.close);
        sum += close;
        linear += close * z;
        quadratic += close * curve;
    }
    let base = sum / count;
    let base_remainder = (sum % count) * (divisor / count);
    let curvature = 5 * quadratic;
    let curvature_whole = curvature / divisor;
    let curvature_remainder = curvature % divisor;
    let mut residual_ticks = 0;
    let fitted_ticks = window
        .iter()
        .enumerate()
        .map(|(index, bar)| {
            let (z, curve) = basis(index);
            let slope = 3 * linear * z;
            // Split whole ticks from the common remainder to keep exact products
            // within i128 even for the largest supported price and history.
            let whole = base + slope / linear_divisor + curvature_whole * curve;
            let remainder = base_remainder
                + (slope % linear_divisor) * (divisor / linear_divisor)
                + curvature_remainder * curve;
            let floor = whole + remainder.div_euclid(divisor);
            let fraction_twice = 2 * remainder.rem_euclid(divisor);
            let rounds_up = fraction_twice > divisor || (fraction_twice == divisor && floor >= 0);
            let ticks = (floor + i128::from(rounds_up)) as i64;
            residual_ticks = residual_ticks.max((bar.close - ticks).abs());
            ticks
        })
        .collect();
    Ok(Some(QuadraticRegressionChannel {
        fitted_ticks,
        residual_ticks,
    }))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegressionMeanErrorBand {
    /// Fitted close and one standard error of its mean at each observed index.
    pub points: Vec<(i64, i64)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegressionPredictionErrorBand {
    /// Fitted close and one prediction standard error at each observed index.
    pub points: Vec<(i64, i64)>,
}

/// Fit an intercept and slope to exact observed closes. The band's half-width
/// is one fitted-mean standard error, with each output rounded to price ticks.
pub fn regression_mean_error_band(
    start_at: i64,
    end_at: i64,
    bars: &[Bar],
) -> Result<Option<RegressionMeanErrorBand>, String> {
    Ok(regression_error_band(start_at, end_at, bars, false)?
        .map(|points| RegressionMeanErrorBand { points }))
}

/// Include residual variation in the uncertainty of a single close. Each
/// half-width is one prediction standard error, rounded once to price ticks.
pub fn regression_prediction_error_band(
    start_at: i64,
    end_at: i64,
    bars: &[Bar],
) -> Result<Option<RegressionPredictionErrorBand>, String> {
    Ok(regression_error_band(start_at, end_at, bars, true)?
        .map(|points| RegressionPredictionErrorBand { points }))
}

fn regression_error_band(
    start_at: i64,
    end_at: i64,
    bars: &[Bar],
    include_residual_variance: bool,
) -> Result<Option<Vec<(i64, i64)>>, String> {
    let Some(bars) = regression_window(start_at, end_at, bars)? else {
        return Ok(None);
    };
    if bars.len() < 3 {
        let drawing = if include_residual_variance {
            "Regression Prediction Error Band"
        } else {
            "Regression Mean Error Band"
        };
        return Err(format!("{drawing} needs at least three observed closes."));
    }
    let count = bars.len() as i128;
    let mut fit = CloseRegressionWindow {
        count,
        sum: 0,
        sum_z2: squared_centered_indexes(count),
        sum_zy: 0,
        sum_squared: 0,
    };
    for (index, bar) in bars.iter().enumerate() {
        let z = 2 * index as i128 - (count - 1);
        let close = i128::from(bar.close);
        fit.sum += close;
        fit.sum_zy += z * close;
        fit.sum_squared += close * close;
    }
    let (total, explained) = fit.sums_of_squares();
    let residual = total.subtract(explained);
    let n = count as u128;
    let span_squared = n * n - 1;
    let divisor = n * n * (n - 2) * span_squared * span_squared;
    let base = if include_residual_variance {
        (n + 1) * span_squared
    } else {
        span_squared
    };
    let points = (0..count)
        .map(|index| {
            let z = 2 * index - (count - 1);
            // The prediction also includes a full unit of residual variance.
            let leverage_numerator = base + 3 * (z * z) as u128;
            let width = rounded_regression_error(residual.times(leverage_numerator), divisor);
            (fit.price_at(index), width)
        })
        .collect();
    Ok(Some(points))
}

fn doubled_median(values: &mut [i128]) -> i128 {
    let even = values.len().is_multiple_of(2);
    let middle = values.len() / 2;
    let (lower, &mut upper, _) = values.select_nth_unstable(middle);
    upper
        + if even {
            *lower.iter().max().unwrap()
        } else {
            upper
        }
}

fn regression_window(start_at: i64, end_at: i64, bars: &[Bar]) -> Result<Option<&[Bar]>, String> {
    if !valid_second(start_at)
        || !valid_second(end_at)
        || end_at <= start_at
        || bars.len() > MAX_BARS
    {
        return Err(
            "A regression channel needs increasing UTC anchors and up to 100,000 bars.".into(),
        );
    }
    let mut prior = None;
    for (index, bar) in bars.iter().enumerate() {
        validate_bar_time(bar.time, prior, index)?;
        validate_ohlcv(bar, index)?;
        prior = Some(bar.time);
    }
    let Ok(first) = bars.binary_search_by_key(&start_at, |bar| bar.time) else {
        return Ok(None);
    };
    let Ok(last) = bars.binary_search_by_key(&end_at, |bar| bar.time) else {
        return Ok(None);
    };
    Ok(Some(&bars[first..=last]))
}

fn fit_regression_channel(
    start_at: i64,
    end_at: i64,
    bars: &[Bar],
    bounds: impl Fn(&Bar) -> (i64, i64),
) -> Result<Option<RegressionChannel>, String> {
    let Some(window) = regression_window(start_at, end_at, bars)? else {
        return Ok(None);
    };
    let observations = window.len();
    let count = observations as i128;
    let span = count - 1;
    let mut sum = 0;
    let sum_z2 = squared_centered_indexes(count);
    let mut sum_zy = 0;
    for (index, bar) in window.iter().enumerate() {
        // A zero-sum, integer x coordinate avoids large UTC products and fractional means.
        let z = 2 * index as i128 - span;
        let price = i128::from(bar.close);
        sum += price;
        sum_zy += z * price;
    }
    let divisor = count * sum_z2;
    let center = sum * sum_z2;
    let offset = count * span * sum_zy;
    let start = rounded_div(center - offset, divisor);
    let end = rounded_div(center + offset, divisor);

    let largest = window
        .iter()
        .enumerate()
        .map(|(index, bar)| {
            let index = index as i128;
            let predicted = (span - index) * start + index * end;
            let (low, high) = bounds(bar);
            let below = predicted - i128::from(low) * span;
            let above = i128::from(high) * span - predicted;
            below.max(above)
        })
        .max()
        .unwrap_or(0);
    let residual = (largest + span - 1) / span;
    Ok(Some(RegressionChannel {
        observations,
        start_ticks: start as i64,
        end_ticks: end as i64,
        residual_ticks: residual as i64,
    }))
}
