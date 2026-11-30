use crate::{
    history::{validate_bar_time, validate_ohlcv},
    screen::rounded_div,
    Bar, MAX_BARS,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParabolicSarPoint {
    pub ticks: i64,
    pub rising: bool,
}

// One step is 1/50 (0.02). Ten steps cap the acceleration at 0.20.
const ACCELERATION_DENOMINATOR: i128 = 50;
const MAX_ACCELERATION_STEPS: i128 = 10;

/// Follow the prior trend extreme using Wilder's standard acceleration values.
/// The first two bars seed direction and the initial stop. A touch reverses the
/// trend. Each next stop rounds to a tick and is clamped to the last two bars.
pub fn parabolic_sar(bars: &[Bar]) -> Result<Vec<Option<ParabolicSarPoint>>, String> {
    if bars.len() > MAX_BARS {
        return Err("Parabolic SAR requires at most 100,000 observed bars.".into());
    }
    let mut previous = None;
    for (index, bar) in bars.iter().enumerate() {
        validate_bar_time(bar.time, previous, index)?;
        validate_ohlcv(bar, index)?;
        previous = Some(bar.time);
    }
    let [first, second, ..] = bars else {
        return Ok(vec![None; bars.len()]);
    };

    let up_move = (second.high - first.high).max(0);
    let down_move = (first.low - second.low).max(0);
    let mut rising = up_move >= down_move;
    let mut stop = if rising { first.low } else { first.high };
    let mut extreme = if rising { second.high } else { second.low };
    let mut acceleration = 1;
    let mut results = Vec::with_capacity(bars.len());
    results.push(None);
    for window in bars.windows(2) {
        let [previous, bar] = [window[0], window[1]];
        let touches = if rising {
            bar.low <= stop
        } else {
            bar.high >= stop
        };
        if touches {
            stop = if rising {
                extreme.max(previous.high).max(bar.high)
            } else {
                extreme.min(previous.low).min(bar.low)
            };
            rising = !rising;
            acceleration = 1;
            extreme = if rising { bar.high } else { bar.low };
        } else if (rising && bar.high > extreme) || (!rising && bar.low < extreme) {
            extreme = if rising { bar.high } else { bar.low };
            acceleration = (acceleration + 1).min(MAX_ACCELERATION_STEPS);
        }
        results.push(Some(ParabolicSarPoint {
            ticks: stop,
            rising,
        }));
        let next = rounded_div(
            i128::from(stop) * (ACCELERATION_DENOMINATOR - acceleration)
                + i128::from(extreme) * acceleration,
            ACCELERATION_DENOMINATOR,
        ) as i64;
        stop = if rising {
            next.min(previous.low).min(bar.low)
        } else {
            next.max(previous.high).max(bar.high)
        };
    }
    Ok(results)
}
