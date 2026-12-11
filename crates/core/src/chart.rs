use crate::{Bar, Session, MAX_BARS, MAX_TICKS, SCALE};

const DAY: i64 = 86_400;

#[derive(Clone, Copy, Debug)]
pub enum ChartInterval {
    Minutes(u32),
    Hours(u32),
    Days(u32),
    Weeks(u32),
}

fn validate_bars(bars: &[Bar]) -> Result<(), String> {
    if bars.len() > MAX_BARS || bars.windows(2).any(|pair| pair[0].time >= pair[1].time) {
        return Err("Supply up to 100,000 strictly ordered bars.".into());
    }
    if bars.iter().any(|bar| {
        !(-62_135_596_800..=253_402_300_799).contains(&bar.time)
            || !(0..=MAX_TICKS).contains(&bar.volume)
            || [bar.open, bar.high, bar.low, bar.close]
                .iter()
                .any(|value| !(-MAX_TICKS..=MAX_TICKS).contains(value))
            || bar.low > bar.open.min(bar.close)
            || bar.high < bar.open.max(bar.close)
    }) {
        return Err("Invalid OHLCV bar.".into());
    }
    Ok(())
}

fn session_starts(bars: &[Bar], sessions: &[Session]) -> Result<Vec<(i64, i64)>, String> {
    if sessions.iter().any(|session| {
        !(-62_135_596_800..=253_402_300_799).contains(&session.open)
            || !(-720..=840).contains(&session.utc_offset_minutes)
            || !matches!(session.close.checked_sub(session.open), Some(1..=DAY))
    }) || sessions.windows(2).any(|pair| pair[0].close > pair[1].open)
    {
        return Err("Supply an ordered, nonoverlapping session calendar.".into());
    }
    let mut next = 0;
    bars.iter()
        .map(|bar| {
            if sessions.is_empty() {
                let day = bar.time.div_euclid(DAY);
                return Ok((day * DAY, day));
            }
            while sessions.get(next).is_some_and(|s| bar.time >= s.close) {
                next += 1;
            }
            let session = sessions
                .get(next)
                .filter(|s| bar.time >= s.open)
                .ok_or_else(|| format!("Bar at {} is outside the supplied calendar.", bar.time))?;
            let day = (session.open + i64::from(session.utc_offset_minutes) * 60).div_euclid(DAY);
            Ok((session.open, day))
        })
        .collect()
}

/// Group interval-start bars by session or trading date. An absent bucket stays absent.
/// Weekly buckets begin on Monday. An empty calendar uses UTC dates and midnight opens.
pub fn aggregate_bars(
    bars: &[Bar],
    sessions: &[Session],
    interval: ChartInterval,
) -> Result<Vec<Bar>, String> {
    validate_bars(bars)?;
    let count = match interval {
        ChartInterval::Minutes(n)
        | ChartInterval::Hours(n)
        | ChartInterval::Days(n)
        | ChartInterval::Weeks(n) => n,
    };
    if !(1..=365).contains(&count) {
        return Err("Enter an interval of 1–365 units.".into());
    }
    let starts = session_starts(bars, sessions)?;
    let n = i64::from(count);
    let mut out: Vec<Bar> = Vec::new();
    let mut previous_bucket = None;
    for (&bar, (open, day)) in bars.iter().zip(starts) {
        let bucket = match interval {
            ChartInterval::Minutes(_) => (open, (bar.time - open) / (n * 60)),
            ChartInterval::Hours(_) => (open, (bar.time - open) / (n * 3600)),
            ChartInterval::Days(_) => (day.div_euclid(n), 0),
            ChartInterval::Weeks(_) => ((day + 3).div_euclid(n * 7), 0),
        };
        if let Some(last) = out.last_mut().filter(|_| previous_bucket == Some(bucket)) {
            last.high = last.high.max(bar.high);
            last.low = last.low.min(bar.low);
            last.close = bar.close;
            last.volume += bar.volume;
            if last.volume > MAX_TICKS {
                return Err("Aggregated volume exceeds the fixed-point limit.".into());
            }
        } else {
            // Use the first observed source time, even when the start of a bucket is missing.
            out.push(bar);
            previous_bucket = Some(bucket);
        }
    }
    Ok(out)
}

fn average(values: &[i64]) -> i64 {
    let sum: i64 = values.iter().sum();
    let count = values.len() as i64;
    sum.signum() * ((sum.abs() + count / 2) / count)
}

pub fn heikin_ashi(bars: &[Bar]) -> Result<Vec<Bar>, String> {
    validate_bars(bars)?;
    let mut out: Vec<Bar> = Vec::with_capacity(bars.len());
    for &bar in bars {
        let close = average(&[bar.open, bar.high, bar.low, bar.close]);
        let open = out.last().map_or_else(
            || average(&[bar.open, bar.close]),
            |last| average(&[last.open, last.close]),
        );
        out.push(Bar {
            open,
            close,
            high: bar.high.max(open).max(close),
            low: bar.low.min(open).min(close),
            ..bar
        });
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug)]
pub enum Study {
    Rsi,
    Macd,
    Atr,
    Bollinger,
    Vwap,
}

fn smooth(values: &[Option<f64>], period: usize, alpha: f64) -> Vec<Option<f64>> {
    let mut sum = 0.0;
    let mut count = 0;
    let mut previous = None;
    values
        .iter()
        .map(|value| {
            let value = (*value)?;
            if let Some(last) = previous {
                previous = Some(last + alpha * (value - last));
            } else {
                sum += value;
                count += 1;
                if count == period {
                    previous = Some(sum / period as f64);
                }
            }
            previous
        })
        .collect()
}

/// Return one value tuple per input bar. MACD uses line, signal and histogram;
/// Bollinger uses middle, upper and lower. Missing warm-up values stay absent.
pub fn chart_study(
    kind: Study,
    periods: [usize; 3],
    bars: &[Bar],
    sessions: &[Session],
) -> Result<Vec<[Option<f64>; 3]>, String> {
    validate_bars(bars)?;
    if periods.iter().any(|n| !(1..=365).contains(n))
        || matches!(kind, Study::Macd) && periods[0] >= periods[1]
    {
        return Err("Study periods must be 1–365 and MACD fast must be below slow.".into());
    }
    let [period, slow, signal] = periods;
    let unit = SCALE as f64;
    let line = |v| [v, None, None];
    let closes: Vec<f64> = bars.iter().map(|b| b.close as f64 / unit).collect();
    Ok(match kind {
        Study::Rsi => {
            let mut gains = vec![None; bars.len()];
            let mut losses = gains.clone();
            for (i, pair) in bars.windows(2).enumerate() {
                let delta = (pair[1].close - pair[0].close) as f64 / unit;
                gains[i + 1] = Some(delta.max(0.0));
                losses[i + 1] = Some((-delta).max(0.0));
            }
            let alpha = 1.0 / period as f64;
            smooth(&gains, period, alpha)
                .into_iter()
                .zip(smooth(&losses, period, alpha))
                .map(|(up, down)| {
                    line(up.zip(down).map(|(up, down)| {
                        if up + down == 0.0 {
                            50.0
                        } else {
                            100.0 * up / (up + down)
                        }
                    }))
                })
                .collect()
        }
        Study::Macd => {
            let inputs: Vec<_> = closes.into_iter().map(Some).collect();
            let macd: Vec<_> = smooth(&inputs, period, 2.0 / (period + 1) as f64)
                .into_iter()
                .zip(smooth(&inputs, slow, 2.0 / (slow + 1) as f64))
                .map(|(a, b)| a.zip(b).map(|(a, b)| a - b))
                .collect();
            let signals = smooth(&macd, signal, 2.0 / (signal + 1) as f64);
            macd.into_iter()
                .zip(signals)
                .map(|(m, s)| [m, s, m.zip(s).map(|(a, b)| a - b)])
                .collect()
        }
        Study::Atr => {
            let ranges: Vec<_> = bars
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let previous = i.checked_sub(1).map_or(b.close, |j| bars[j].close);
                    Some((b.high.max(previous) - b.low.min(previous)) as f64 / unit)
                })
                .collect();
            smooth(&ranges, period, 1.0 / period as f64)
                .into_iter()
                .map(line)
                .collect()
        }
        Study::Bollinger => {
            let mut out = vec![[None; 3]; bars.len()];
            for (i, window) in closes.windows(period).enumerate() {
                let mean = window.iter().sum::<f64>() / period as f64;
                let spread = 2.0
                    * (window.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / period as f64)
                        .sqrt();
                out[i + period - 1] = [Some(mean), Some(mean + spread), Some(mean - spread)];
            }
            out
        }
        Study::Vwap => {
            let starts = session_starts(bars, sessions)?;
            let mut previous = None;
            let (mut weighted, mut total) = (0.0, 0.0);
            bars.iter()
                .zip(starts)
                .map(|(b, (open, _))| {
                    if previous != Some(open) {
                        (weighted, total) = (0.0, 0.0);
                        previous = Some(open);
                    }
                    weighted += (b.high + b.low + b.close) as f64 * b.volume as f64;
                    total += b.volume as f64;
                    line((total > 0.0).then(|| weighted / (3.0 * unit * total)))
                })
                .collect()
        }
    })
}
