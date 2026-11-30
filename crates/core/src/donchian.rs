use std::collections::VecDeque;

use crate::{
    history::{validate_bar_time, validate_ohlcv},
    Bar, PriceBand, MAX_BARS,
};

/// The highest high, lowest low, and their midpoint over the latest complete
/// window of observed bars. Midpoints at half a tick round away from zero.
pub fn donchian_channels(period: usize, bars: &[Bar]) -> Result<Vec<Option<PriceBand>>, String> {
    if !(1..=MAX_BARS).contains(&period) || bars.len() > MAX_BARS {
        return Err(
            "Donchian periods must be 1–100,000 and histories at most 100,000 bars.".into(),
        );
    }
    rolling_extrema(period, bars, |_, high, low| {
        let lower = bars[low].low;
        let upper = bars[high].high;
        PriceBand {
            lower,
            middle: round_half(lower + upper),
            upper,
        }
    })
}

fn round_half(sum: i64) -> i64 {
    sum / 2 + sum % 2
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IchimokuMidpoints {
    pub conversion: Option<i64>,
    pub base: Option<i64>,
}

/// Conversion and base lines from trailing observed ranges, with independent warm-up.
pub fn ichimoku_midpoints(
    conversion_period: usize,
    base_period: usize,
    bars: &[Bar],
) -> Result<Vec<IchimokuMidpoints>, String> {
    if conversion_period == 0
        || conversion_period >= base_period
        || base_period > MAX_BARS
        || bars.len() > MAX_BARS
    {
        return Err("Use a positive Ichimoku conversion period shorter than the base period and at most 100,000 bars.".into());
    }
    let conversion = rolling_range_sums(conversion_period, bars)?;
    let base = rolling_range_sums(base_period, bars)?;
    Ok(conversion
        .into_iter()
        .zip(base)
        .map(|(conversion, base)| IchimokuMidpoints {
            conversion: conversion.map(round_half),
            base: base.map(round_half),
        })
        .collect())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IchimokuLeadingSpans {
    pub span_a: Option<i64>,
    pub span_b: Option<i64>,
}

/// Leading span values at the source bar where they become available.
/// The chart applies the forward display displacement separately.
pub fn ichimoku_leading_spans(
    conversion_period: usize,
    base_period: usize,
    long_period: usize,
    bars: &[Bar],
) -> Result<Vec<IchimokuLeadingSpans>, String> {
    if conversion_period == 0
        || conversion_period >= base_period
        || base_period >= long_period
        || long_period > MAX_BARS
        || bars.len() > MAX_BARS
    {
        return Err("Use positive Ichimoku conversion, base and long periods in increasing order and at most 100,000 bars.".into());
    }
    let conversion = rolling_range_sums(conversion_period, bars)?;
    let base = rolling_range_sums(base_period, bars)?;
    let long = rolling_range_sums(long_period, bars)?;
    Ok(conversion
        .into_iter()
        .zip(base)
        .zip(long)
        .map(|((conversion, base), long)| IchimokuLeadingSpans {
            span_a: conversion.zip(base).map(|(conversion, base)| {
                // Average both unrounded midpoints before rounding to the nearest tick.
                let sum = conversion + base;
                (sum + 2 * sum.signum()) / 4
            }),
            span_b: long.map(round_half),
        })
        .collect())
}

const ICHIMOKU_DISPLACEMENT_BARS: usize = 26;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IchimokuLaggingPoint {
    pub close: i64,
    pub source_at: i64,
    pub displayed_at: i64,
    pub displayed_index: usize,
}

/// One result per source bar. A close can be drawn once its earlier
/// position exists. Display displacement counts bars, including across UTC gaps.
pub fn ichimoku_lagging_span(bars: &[Bar]) -> Result<Vec<Option<IchimokuLaggingPoint>>, String> {
    if bars.len() > MAX_BARS {
        return Err("Ichimoku Lagging Span supports at most 100,000 bars.".into());
    }
    let mut previous_time = None;
    bars.iter()
        .enumerate()
        .map(|(index, bar)| {
            validate_ohlcv(bar, index)?;
            validate_bar_time(bar.time, previous_time, index)?;
            previous_time = Some(bar.time);
            Ok(index
                .checked_sub(ICHIMOKU_DISPLACEMENT_BARS)
                .map(|displayed_index| IchimokuLaggingPoint {
                    close: bar.close,
                    source_at: bar.time,
                    displayed_at: bars[displayed_index].time,
                    displayed_index,
                }))
        })
        .collect()
}

fn rolling_range_sums(period: usize, bars: &[Bar]) -> Result<Vec<Option<i64>>, String> {
    rolling_extrema(period, bars, |_, high, low| bars[high].high + bars[low].low)
}

pub(crate) fn rolling_extrema<T>(
    window: usize,
    bars: &[Bar],
    mut measure: impl FnMut(usize, usize, usize) -> T,
) -> Result<Vec<Option<T>>, String> {
    let mut extrema = RollingExtrema::default();
    let mut result = Vec::with_capacity(bars.len());
    let mut previous_time = None;
    for (index, bar) in bars.iter().enumerate() {
        validate_ohlcv(bar, index)?;
        validate_bar_time(bar.time, previous_time, index)?;
        previous_time = Some(bar.time);

        result.push(
            extrema
                .advance(window, index, |at| bars[at].high, |at| bars[at].low)
                .map(|(high, low)| measure(index, high, low)),
        );
    }
    Ok(result)
}

#[derive(Default)]
pub(crate) struct RollingExtrema {
    highs: VecDeque<usize>,
    lows: VecDeque<usize>,
}

impl RollingExtrema {
    pub(crate) fn advance(
        &mut self,
        window: usize,
        index: usize,
        high: impl Fn(usize) -> i64,
        low: impl Fn(usize) -> i64,
    ) -> Option<(usize, usize)> {
        let start = (index + 1).saturating_sub(window);
        // Keep only possible extrema in the current window. An equal newer
        // extreme replaces an older one because it expires later.
        if self.highs.front().is_some_and(|&front| front < start) {
            self.highs.pop_front();
        }
        if self.lows.front().is_some_and(|&front| front < start) {
            self.lows.pop_front();
        }
        let latest_high = high(index);
        let latest_low = low(index);
        while self
            .highs
            .back()
            .is_some_and(|&back| high(back) <= latest_high)
        {
            self.highs.pop_back();
        }
        while self
            .lows
            .back()
            .is_some_and(|&back| low(back) >= latest_low)
        {
            self.lows.pop_back();
        }
        self.highs.push_back(index);
        self.lows.push_back(index);

        (index + 1 >= window).then(|| (self.highs[0], self.lows[0]))
    }
}
