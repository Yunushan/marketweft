use std::collections::BTreeMap;

use crate::{history::validate_bar_time, MAX_BARS, MAX_TICKS};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReturnBin {
    pub lower: i128,
    pub upper: i128,
    pub first_at: i64,
    pub last_at: i64,
    pub count: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct ReturnDistribution {
    pub pairs: u32,
    pub unavailable: u32,
    pub unchanged: u32,
    pub bins: Vec<ReturnBin>,
}

/// Group adjacent positive-close returns into signed, half-open percentage bins.
/// Input is ordered UTC seconds and an optional close in price millionths.
/// Bin bounds are in millionths of a percentage point.
pub fn observed_return_distribution(
    width_basis_points: u32,
    closes: &[(i64, Option<i64>)],
) -> Result<ReturnDistribution, String> {
    if !(1..=10_000).contains(&width_basis_points) || closes.len() > MAX_BARS {
        return Err(
            "Use a return bin width of 1–10,000 basis points and at most 100,000 closes.".into(),
        );
    }
    let width = i128::from(width_basis_points) * 10_000;
    let mut bins = BTreeMap::new();
    let mut pairs = 0;
    let mut unavailable = 0;
    let mut unchanged = 0;
    let mut previous_at = None;
    let mut previous = None;
    for (index, &(at, close)) in closes.iter().enumerate() {
        validate_bar_time(at, previous_at, index)?;
        previous_at = Some(at);
        if close.is_some_and(|value| !(-MAX_TICKS..=MAX_TICKS).contains(&value)) {
            return Err("A close is outside the supported fixed-point range.".into());
        }
        let positive = close.filter(|value| *value > 0);
        if let (Some(prior), Some(current)) = (previous, positive) {
            let change = i128::from(current - prior);
            let lower = (change * 100_000_000).div_euclid(i128::from(prior) * width) * width;
            let bin = bins.entry(lower).or_insert(ReturnBin {
                lower,
                upper: lower + width,
                first_at: at,
                last_at: at,
                count: 0,
            });
            bin.count += 1;
            bin.last_at = at;
            pairs += 1;
            unchanged += u32::from(current == prior);
        } else if index > 0 {
            unavailable += 1;
        }
        previous = positive;
    }
    Ok(ReturnDistribution {
        pairs,
        unavailable,
        unchanged,
        bins: bins.into_values().collect(),
    })
}
