use std::collections::VecDeque;

use crate::{price_momentum::validate_closes, SCALE};

/// Standardize the count of runs of consecutive rising or falling closes
/// in each complete trailing window. Unchanged moves do not break a run.
/// Return signed millionths of a Z-score without a continuity correction.
pub fn rolling_close_direction_runs(
    period: usize,
    closes: &[i64],
) -> Result<Vec<Option<i64>>, String> {
    validate_closes(period, closes)?;
    if period < 4 {
        return Err("Close Direction Runs needs at least four closes per window.".into());
    }

    let mut output = vec![None; closes.len()];
    let mut signs = VecDeque::new();
    let mut rising = 0;
    let mut runs = 0;
    for (offset, pair) in closes.windows(2).enumerate() {
        let index = offset + 1;
        if signs
            .front()
            .is_some_and(|&(end, _)| index - end >= period - 1)
        {
            let (_, rose) = signs.pop_front().unwrap();
            rising -= usize::from(rose);
            runs -= usize::from(signs.front().is_none_or(|&(_, next)| next != rose));
        }
        if pair[0] != pair[1] {
            let rose = pair[0] < pair[1];
            rising += usize::from(rose);
            runs += usize::from(signs.back().is_none_or(|&(_, previous)| previous != rose));
            signs.push_back((index, rose));
        }
        if index + 1 >= period {
            output[index] = z_score(runs, rising, signs.len());
        }
    }
    Ok(output)
}

fn z_score(runs: usize, rising: usize, count: usize) -> Option<i64> {
    let n = count as i128;
    let pairs = 2 * rising as i128 * (n - rising as i128);
    if pairs <= n {
        return None;
    }

    // The factors of n cancel between the centered run count and its
    // standard deviation. The 100,000-close limit bounds the squared
    // and scaled comparisons below 4.1e37, which fits u128.
    let centered = (runs as i128 - 1) * n - pairs;
    let denominator = (pairs * (pairs - n)) as u128;
    let numerator = centered.unsigned_abs().pow(2) * (n - 1) as u128 * (SCALE as u128).pow(2);
    let floor = (numerator / denominator).isqrt();
    let midpoint = 2 * floor + 1;
    let rounded = floor + u128::from(4 * numerator >= midpoint * midpoint * denominator);
    Some(centered.signum() as i64 * rounded as i64)
}
