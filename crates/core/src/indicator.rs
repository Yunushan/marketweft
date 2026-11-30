use crate::{MAX_BARS, MAX_TICKS, SCALE};

#[derive(Clone, Copy, Debug)]
pub enum Average {
    Simple,
    Exponential,
}

/// Round ties away from zero. i128 keeps the running sums and EMA weights exact.
fn rounded_ratio(n: i128, d: i128) -> i128 {
    n.signum() * ((n.abs() + d / 2) / d)
}

/// Round a signed standardized statistic to millionths using exact squared
/// half-tick comparisons. The caller bounds the products to u128.
pub(crate) fn standardized_score(
    difference: i128,
    numerator_factor: u128,
    denominator: u128,
) -> Option<i64> {
    if denominator == 0 {
        return None;
    }
    let numerator = difference.unsigned_abs().pow(2) * numerator_factor * (SCALE as u128).pow(2);
    let floor = (numerator / denominator).isqrt();
    let midpoint = 2 * floor + 1;
    let rounded = floor + u128::from(4 * numerator >= midpoint * midpoint * denominator);
    Some(difference.signum() as i64 * rounded as i64)
}

pub(crate) fn advance_ema(previous: i128, current: i128, weight: i128) -> i128 {
    rounded_ratio(2 * current + (weight - 1) * previous, weight + 1)
}

/// EMA for a stream that starts with a full-window simple average.
#[derive(Default)]
pub(crate) struct WindowEma {
    count: usize,
    seed: i128,
    average: Option<i128>,
}

impl WindowEma {
    pub(crate) fn push(&mut self, value: i128, period: usize) -> Option<i128> {
        let weight = period as i128;
        if let Some(previous) = self.average {
            self.average = Some(advance_ema(previous, value, weight));
        } else {
            self.seed += value;
            self.count += 1;
            if self.count == period {
                self.average = Some(rounded_ratio(self.seed, weight));
            }
        }
        self.average
    }
}

/// SMA uses an exact rolling sum. EMA starts at the first full-window SMA and
/// uses alpha=2/(period+1), rounding to one millionth after each new close.
pub fn indicator(kind: Average, period: usize, closes: &[i64]) -> Result<Vec<Option<i64>>, String> {
    validate_close_window(period, closes)?;
    Ok(average_values(kind, period, closes))
}

pub(crate) fn validate_close_window(period: usize, closes: &[i64]) -> Result<(), String> {
    if !(1..=MAX_BARS).contains(&period) || closes.len() > MAX_BARS {
        return Err(
            "Indicator periods must be 1–100,000 and histories at most 100,000 bars.".into(),
        );
    }
    if closes.iter().any(|c| !(-MAX_TICKS..=MAX_TICKS).contains(c)) {
        return Err("A close is outside the supported fixed-point range.".into());
    }
    Ok(())
}

pub(crate) fn exponential_tail(period: usize, closes: &[i64]) -> Vec<i64> {
    average_values(Average::Exponential, period, closes)
        .into_iter()
        .flatten()
        .collect()
}

pub(crate) fn average_values(kind: Average, period: usize, closes: &[i64]) -> Vec<Option<i64>> {
    let mut out = vec![None; closes.len()];
    if period > closes.len() {
        return out;
    }
    let mut sum: i128 = closes[..period].iter().map(|&x| i128::from(x)).sum();
    let weight = period as i128;
    let mut last = rounded_ratio(sum, weight) as i64;
    out[period - 1] = Some(last);
    for i in period..closes.len() {
        let current = i128::from(closes[i]);
        last = match kind {
            Average::Simple => {
                sum += current - i128::from(closes[i - period]);
                rounded_ratio(sum, weight) as i64
            }
            Average::Exponential => advance_ema(i128::from(last), current, weight) as i64,
        };
        out[i] = Some(last);
    }
    out
}
