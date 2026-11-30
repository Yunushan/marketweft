use crate::{donchian::rolling_extrema, Bar, MAX_BARS, MAX_TICKS};
use std::f64::consts::{FRAC_1_SQRT_2, PI, SQRT_2, TAU};

/// The paired low-pass price overlay and signed high-pass response, in price ticks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DigitalCloseFilters {
    pub super_smoother: i64,
    pub high_pass: i64,
}

struct SuperSmoother {
    input_weight: f64,
    older_weight: f64,
    previous_input: f64,
    output: [f64; 2],
}

impl SuperSmoother {
    fn new(period: usize, first: f64, second: f64) -> Self {
        let angle = SQRT_2 * PI / period as f64;
        let radius = (-angle).exp();
        Self {
            input_weight: 1.0 - 2.0 * radius * angle.cos() + radius.powi(2),
            older_weight: -radius.powi(2),
            previous_input: second,
            output: [first, second],
        }
    }

    fn advance(&mut self, input: f64) -> f64 {
        let middle = (input + self.previous_input) / 2.0;
        let [older, previous] = self.output;
        let next = previous
            + self.input_weight * (middle - previous)
            + self.older_weight * (older - previous);
        self.previous_input = input;
        self.output = [previous, next];
        next
    }
}

struct HighPass {
    input_weight: f64,
    previous_weight: f64,
    older_weight: f64,
    output: [f64; 2],
}

impl HighPass {
    fn new(period: usize) -> Self {
        let angle = FRAC_1_SQRT_2 * TAU / period as f64;
        let pole = (1.0 - angle.sin()) / angle.cos();
        Self {
            input_weight: ((1.0 + pole) / 2.0).powi(2),
            previous_weight: 2.0 * pole,
            older_weight: -pole.powi(2),
            output: [0.0, 0.0],
        }
    }

    fn advance(&mut self, window: &[i64]) -> f64 {
        let difference = (window[2] - window[1]) - (window[1] - window[0]);
        let next = self.input_weight * difference as f64
            + self.previous_weight * self.output[1]
            + self.older_weight * self.output[0];
        self.output = [self.output[1], next];
        next
    }
}

/// Evaluate both two-pole filters over the observed close prefix.
/// Values appear once the configured period has been observed.
pub fn digital_close_filters(
    period: usize,
    closes: &[i64],
) -> Result<Vec<Option<DigitalCloseFilters>>, String> {
    validate_closes(period, closes)?;
    if closes.len() < period {
        return Ok(vec![None; closes.len()]);
    }
    let mut high_pass = HighPass::new(period);
    let mut smoother = SuperSmoother::new(period, closes[0] as f64, closes[1] as f64);
    let mut result = Vec::with_capacity(closes.len());
    result.extend([None, None]);
    for (index, window) in closes.windows(3).enumerate() {
        let high_pass = high_pass.advance(window);
        let smoothed = smoother.advance(window[2] as f64);
        result.push((index + 3 >= period).then(|| DigitalCloseFilters {
            super_smoother: smoothed.round() as i64,
            high_pass: high_pass.round() as i64,
        }));
    }
    Ok(result)
}

/// Pass closes through the high-pass stage, then smooth its unrounded output.
pub fn roofing_filter(
    low_period: usize,
    high_period: usize,
    closes: &[i64],
) -> Result<Vec<Option<i64>>, String> {
    validate_closes(high_period, closes)?;
    if !(3..high_period).contains(&low_period) {
        return Err(
            "Roofing Filter requires a low period of at least 3, shorter than the high period."
                .into(),
        );
    }
    let mut high_pass = HighPass::new(high_period);
    let mut smoother = SuperSmoother::new(low_period, 0.0, 0.0);
    let mut result = Vec::with_capacity(closes.len());
    result.resize(2.min(closes.len()), None);
    for (index, window) in closes.windows(3).enumerate() {
        let filtered = smoother.advance(high_pass.advance(window));
        result.push((index + 3 >= high_period).then_some(filtered.round() as i64));
    }
    Ok(result)
}

/// Adapt the average of observed high-low midpoints to the range in each half of the window.
pub fn fractal_adaptive_moving_average(
    period: usize,
    bars: &[Bar],
) -> Result<Vec<Option<i64>>, String> {
    if !(2..=MAX_BARS).contains(&period) || !period.is_multiple_of(2) || bars.len() > MAX_BARS {
        return Err("Fractal Adaptive Moving Average requires an even period of 2–100,000 and at most 100,000 bars.".into());
    }
    let half = period / 2;
    let extrema = rolling_extrema(half, bars, |_, high, low| (bars[high].high, bars[low].low))?;
    let mut alpha = 1.0;
    let mut average = 0.0;
    Ok(bars
        .iter()
        .enumerate()
        .map(|(index, bar)| {
            let midpoint = (bar.high + bar.low) as f64 / 2.0;
            if index + 1 < period {
                average = midpoint;
                return None;
            }
            let (recent_high, recent_low) = extrema[index].unwrap();
            let (earlier_high, earlier_low) = extrema[index - half].unwrap();
            let recent = recent_high - recent_low;
            let earlier = earlier_high - earlier_low;
            if recent > 0 && earlier > 0 {
                let total = recent_high.max(earlier_high) - recent_low.min(earlier_low);
                let dimension = (2.0 * (recent + earlier) as f64 / total as f64).log2();
                alpha = (-4.6 * (dimension - 1.0)).exp().clamp(0.01, 1.0);
            }
            average += alpha * (midpoint - average);
            Some(average.round() as i64)
        })
        .collect())
}

fn validate_closes(period: usize, closes: &[i64]) -> Result<(), String> {
    if !(3..=MAX_BARS).contains(&period) || closes.len() > MAX_BARS {
        return Err(
            "Digital filter periods must be 3–100,000 and histories at most 100,000 closes.".into(),
        );
    }
    if closes
        .iter()
        .any(|close| !(-MAX_TICKS..=MAX_TICKS).contains(close))
    {
        return Err("Digital filter closes exceed the supported price range.".into());
    }
    Ok(())
}
