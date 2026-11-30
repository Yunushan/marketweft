use std::collections::VecDeque;

use crate::return_distribution::{visit_observed_returns, ObservedReturn};

pub(crate) const MAX_RETURN_LAG: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LagReturn {
    /// Signed return in millionths of a percentage point.
    pub percent: i128,
    pub prior_at: i64,
    pub prior_close: i64,
    pub at: i64,
    pub close: i64,
}

impl From<ObservedReturn> for LagReturn {
    fn from(pair: ObservedReturn) -> Self {
        Self {
            percent: pair.percent_millionths(),
            prior_at: pair.prior_at,
            prior_close: pair.prior_close,
            at: pair.at,
            close: pair.close,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReturnLagPoint {
    pub earlier: LagReturn,
    pub later: LagReturn,
}

#[derive(Debug, Eq, PartialEq)]
pub struct ReturnLag {
    pub unavailable: u32,
    pub points: Vec<ReturnLagPoint>,
}

/// Pair adjacent positive-close returns separated by the requested number of return observations.
/// An unavailable return interrupts the sequence and windows that cross it are unavailable.
pub fn observed_return_lag(lag: usize, closes: &[(i64, Option<i64>)]) -> Result<ReturnLag, String> {
    if !(1..=MAX_RETURN_LAG).contains(&lag) {
        return Err("Choose a lag from 1 to 32 returns.".into());
    }
    let mut recent = VecDeque::<LagReturn>::with_capacity(lag);
    let mut points = Vec::new();
    visit_observed_returns(closes, |pair| {
        if recent.back().is_some_and(|last| last.at != pair.prior_at) {
            recent.clear();
        }
        let later = pair.into();
        if recent.len() == lag {
            let earlier = recent
                .pop_front()
                .expect("the positive lag ensures at least one return");
            points.push(ReturnLagPoint { earlier, later });
        }
        recent.push_back(later);
    })?;
    let candidates = closes.len().saturating_sub(lag + 1);
    Ok(ReturnLag {
        unavailable: (candidates - points.len()) as u32,
        points,
    })
}
