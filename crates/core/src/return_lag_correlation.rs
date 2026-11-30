use std::collections::VecDeque;

use crate::{
    paired_moments::PairMoments, return_distribution::visit_observed_returns,
    return_lag::MAX_RETURN_LAG,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReturnLagCorrelation {
    pub lag: u32,
    pub pairs: u32,
    pub unavailable: u32,
    /// Pearson coefficient in millionths. A constant or insufficient sample has no coefficient.
    pub coefficient: Option<i32>,
    pub first_at: Option<i64>,
    pub last_at: Option<i64>,
}

#[derive(Clone, Copy, Default)]
struct LagMoments {
    origin: Option<(i128, i128)>,
    moments: PairMoments,
    first_at: Option<i64>,
    last_at: Option<i64>,
}

impl LagMoments {
    fn add(&mut self, x: i128, y: i128, at: i64) {
        // Shift the exact inputs before float conversion so small changes around
        // a large shared value retain their precision.
        let (origin_x, origin_y) = *self.origin.get_or_insert((x, y));
        let sample = PairMoments::sample((x - origin_x) as f64, (y - origin_y) as f64);
        self.moments = self.moments.merge(sample);
        self.first_at.get_or_insert(at);
        self.last_at = Some(at);
    }
}

/// Calculate Pearson correlation separately for each requested lag of rounded close returns.
pub fn observed_return_lag_correlation(
    max_lag: usize,
    closes: &[(i64, Option<i64>)],
) -> Result<Vec<ReturnLagCorrelation>, String> {
    if !(1..=MAX_RETURN_LAG).contains(&max_lag) {
        return Err("Choose a maximum lag from 1 to 32 returns.".into());
    }
    let mut windows = vec![LagMoments::default(); max_lag];
    let mut recent = VecDeque::<(i64, i128)>::with_capacity(max_lag);

    visit_observed_returns(closes, |pair| {
        if recent.back().is_some_and(|(at, _)| *at != pair.prior_at) {
            recent.clear();
        }
        let later = pair.percent_millionths();
        for (window, &(_, earlier)) in windows.iter_mut().zip(recent.iter().rev()) {
            window.add(earlier, later, pair.at);
        }
        if recent.len() == max_lag {
            recent.pop_front();
        }
        recent.push_back((pair.at, later));
    })?;

    Ok(windows
        .into_iter()
        .enumerate()
        .map(|(index, window)| {
            let lag = index + 1;
            let pairs = window.moments.count;
            let candidates = closes.len().saturating_sub(lag + 1) as u32;
            ReturnLagCorrelation {
                lag: lag as u32,
                pairs,
                unavailable: candidates - pairs,
                coefficient: window
                    .moments
                    .correlation()
                    .map(|r| (r * 1_000_000.0).round() as i32),
                first_at: window.first_at,
                last_at: window.last_at,
            }
        })
        .collect())
}
