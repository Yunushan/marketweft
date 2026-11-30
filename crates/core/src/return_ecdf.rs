use crate::return_distribution::rank_observed_returns;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReturnEcdfStep {
    /// Exact return as the price change divided by the positive prior close.
    pub change: i64,
    pub prior_close: i64,
    /// Display return in millionths of a percentage point.
    pub percent: i128,
    pub first_at: i64,
    pub last_at: i64,
    pub count: u32,
    /// Eligible returns at or below this exact ratio.
    pub cumulative: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct ReturnEcdf {
    pub pairs: u32,
    pub unavailable: u32,
    pub unchanged: u32,
    pub steps: Vec<ReturnEcdfStep>,
}

/// Summarize the empirical cumulative distribution of adjacent positive-close returns.
pub fn observed_return_ecdf(closes: &[(i64, Option<i64>)]) -> Result<ReturnEcdf, String> {
    let (pairs, coverage) = rank_observed_returns(closes)?;
    let mut steps: Vec<ReturnEcdfStep> = Vec::new();
    for (index, pair) in pairs.into_iter().enumerate() {
        let cumulative = index as u32 + 1;
        let change = pair.change();
        if let Some(step) = steps.last_mut().filter(|step| {
            i128::from(change) * i128::from(step.prior_close)
                == i128::from(step.change) * i128::from(pair.prior_close)
        }) {
            step.last_at = pair.at;
            step.count += 1;
            step.cumulative = cumulative;
        } else {
            steps.push(ReturnEcdfStep {
                change,
                prior_close: pair.prior_close,
                percent: pair.percent_millionths(),
                first_at: pair.at,
                last_at: pair.at,
                count: 1,
                cumulative,
            });
        }
    }
    Ok(ReturnEcdf {
        pairs: coverage.pairs,
        unavailable: coverage.unavailable,
        unchanged: coverage.unchanged,
        steps,
    })
}
