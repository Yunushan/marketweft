use crate::return_distribution::visit_observed_returns;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NormalQqPoint {
    pub quantile: i32,
    pub percent: i128,
    pub prior_at: i64,
    pub prior_close: i64,
    pub at: i64,
    pub close: i64,
}

#[derive(Debug, Eq, PartialEq)]
pub struct NormalQq {
    pub unavailable: u32,
    pub unchanged: u32,
    pub points: Vec<NormalQqPoint>,
}

/// Compare ordered adjacent positive-close returns against a standard normal distribution.
/// Quantiles are in millionths of a standard deviation and returns in millionths of a percentage point.
pub fn observed_normal_qq(closes: &[(i64, Option<i64>)]) -> Result<NormalQq, String> {
    let mut pairs = Vec::new();
    let coverage = visit_observed_returns(closes, |pair| pairs.push(pair))?;
    // Ordering by close/prior close is equivalent to ordering by return. The
    // products fit in i128 for the supported fixed-point inputs.
    pairs.sort_unstable_by(|a, b| {
        (i128::from(a.close) * i128::from(b.prior_close))
            .cmp(&(i128::from(b.close) * i128::from(a.prior_close)))
            .then_with(|| a.at.cmp(&b.at))
    });

    let samples = pairs.len();
    let half = samples.div_ceil(2);
    let quantiles: Vec<_> = (0..half)
        .map(|index| normal_order_quantile(index, samples))
        .collect();
    let points = pairs
        .into_iter()
        .enumerate()
        .map(|(index, pair)| {
            let quantile = if index < half {
                quantiles[index]
            } else {
                -quantiles[samples - index - 1]
            };
            let numerator = i128::from(pair.close - pair.prior_close) * 100_000_000;
            let denominator = i128::from(pair.prior_close);
            let percent = ((numerator.abs() + denominator / 2) / denominator) * numerator.signum();
            NormalQqPoint {
                quantile,
                percent,
                prior_at: pair.prior_at,
                prior_close: pair.prior_close,
                at: pair.at,
                close: pair.close,
            }
        })
        .collect();
    Ok(NormalQq {
        unavailable: coverage.unavailable,
        unchanged: coverage.unchanged,
        points,
    })
}

fn normal_order_quantile(index: usize, count: usize) -> i32 {
    if index == count / 2 {
        return 0;
    }
    // Filliben's approximate uniform order statistic medians.
    let count = count as f64;
    let lower_tail = if index == 0 {
        -(0.5_f64.ln() / count).exp_m1()
    } else {
        (index as f64 + 0.6825) / (count + 0.365)
    };
    let target = 0.5 - lower_tail;
    // At most 99,999 returns permit a finite bracket below five standard deviations.
    let (mut lower, mut upper) = (0.0, 5.0);
    for _ in 0..38 {
        let middle = (lower + upper) * 0.5;
        if normal_mass_from_zero(middle) < target {
            lower = middle;
        } else {
            upper = middle;
        }
    }
    (-500_000.0 * (lower + upper)).round() as i32
}

fn normal_mass_from_zero(x: f64) -> f64 {
    // Integrating the normal density and factoring out exp(-x*x/2) gives
    // x + x³/3 + x⁵/(3·5) + … . All terms have the same sign.
    let square = x * x;
    let (mut term, mut sum) = (x, x);
    let mut divisor = 3.0;
    loop {
        term *= square / divisor;
        if term <= sum * f64::EPSILON {
            return 0.398_942_280_401_432_7 * (-square * 0.5).exp() * sum;
        }
        sum += term;
        divisor += 2.0;
    }
}
