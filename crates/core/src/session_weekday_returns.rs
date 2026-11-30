use std::cmp::Ordering;

use crate::{
    history::{valid_second, validate_bar_time, validate_ohlcv},
    monthly_seasonality::seasonal_return_box,
    price_momentum::percent_change,
    replay,
    replay::MAX_SESSIONS,
    Bar, EventKind, SeasonalReturnBox, Session, MAX_BARS,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SessionReturnClose {
    pub at: i64,
    pub ticks: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionReturnPoint {
    /// Local trading date represented as a midnight epoch second.
    pub trading_date: i64,
    /// ISO weekday number, Monday as 1.
    pub weekday: u8,
    pub closed_at: i64,
    pub early_close: bool,
    pub prior: Option<SessionReturnClose>,
    pub current: Option<SessionReturnClose>,
    /// Millionths of a percentage point.
    pub percent: Option<i128>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SessionWeekday {
    pub observed: u32,
    pub unavailable: u32,
    pub pending: u32,
    pub positive: u32,
    pub negative: u32,
    pub unchanged: u32,
    pub distribution: Option<SeasonalReturnBox>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionWeekdayReturns {
    /// Monday through Sunday in trading-date order.
    pub weekdays: [SessionWeekday; 7],
    pub sessions: Vec<SessionReturnPoint>,
}

/// Group completed session returns by the local date of each session opening.
/// The final bar must be observable and present. A missing close breaks the
/// comparison with the next scheduled session.
pub fn session_weekday_returns(
    sessions: &[Session],
    bars: &[Bar],
    interval_seconds: u32,
    known_through: i64,
) -> Result<SessionWeekdayReturns, String> {
    if !valid_second(known_through) || bars.len() > MAX_BARS {
        return Err(
            "Session weekday returns require an exact UTC cutoff and up to 100,000 bars.".into(),
        );
    }
    if sessions.len() > MAX_SESSIONS {
        return Err("Session weekday returns support at most 10,000 sessions.".into());
    }
    let dates: Vec<_> = sessions
        .iter()
        .map(|session| {
            if !valid_second(session.open)
                || !valid_second(session.close)
                || !(-720..=840).contains(&session.utc_offset_minutes)
            {
                return Err("Supply valid UTC session boundaries and opening offsets.");
            }
            let day =
                (session.open + i64::from(session.utc_offset_minutes) * 60).div_euclid(86_400);
            let date = day * 86_400;
            if !valid_second(date) {
                return Err("Use a trading date within the supported calendar.");
            }
            Ok((date, (day + 3).rem_euclid(7) as usize))
        })
        .collect::<Result<_, _>>()?;
    let closes = session_final_bars(sessions, bars, interval_seconds, known_through)?;
    let mut result = SessionWeekdayReturns {
        weekdays: std::array::from_fn(|_| SessionWeekday::default()),
        sessions: Vec::new(),
    };
    let mut samples: [Vec<i128>; 7] = std::array::from_fn(|_| Vec::new());
    let mut prior: Option<SessionReturnClose> = None;
    for ((session, (date, weekday)), current) in sessions.iter().zip(dates).zip(closes) {
        let group = &mut result.weekdays[weekday];
        if session.close > known_through {
            group.pending += 1;
            continue;
        }
        let current = current.map(|bar| SessionReturnClose {
            at: session.close,
            ticks: bar.close,
        });
        let percent = prior.zip(current).and_then(|(base, close)| {
            let percent = percent_change(close.ticks, base.ticks)?;
            group.observed += 1;
            let change = (i128::from(close.ticks) - i128::from(base.ticks))
                * i128::from(base.ticks.signum());
            match change.cmp(&0) {
                Ordering::Greater => group.positive += 1,
                Ordering::Less => group.negative += 1,
                Ordering::Equal => group.unchanged += 1,
            }
            samples[weekday].push(percent);
            Some(percent)
        });
        if percent.is_none() {
            group.unavailable += 1;
        }
        result.sessions.push(SessionReturnPoint {
            trading_date: date,
            weekday: weekday as u8 + 1,
            closed_at: session.close,
            early_close: session.early_close,
            prior,
            current,
            percent,
        });
        prior = current;
    }
    for (weekday, mut values) in result.weekdays.iter_mut().zip(samples) {
        weekday.distribution = seasonal_return_box(&mut values);
    }
    Ok(result)
}

/// Reveal only bars ending at an exact scheduled session close.
pub(crate) fn session_final_bars(
    sessions: &[Session],
    bars: &[Bar],
    interval_seconds: u32,
    known_through: i64,
) -> Result<Vec<Option<Bar>>, String> {
    for (index, bar) in bars.iter().enumerate() {
        let previous = index.checked_sub(1).map(|before| bars[before].time);
        validate_bar_time(bar.time, previous, index)?;
        validate_ohlcv(bar, index)?;
    }

    let times: Vec<_> = bars.iter().map(|bar| bar.time).collect();
    let mut closes = vec![None; sessions.len()];
    for event in replay(sessions, &times, interval_seconds)?
        .into_iter()
        .take_while(|event| event.observed_at <= known_through)
    {
        if event.kind == EventKind::Bar && event.observed_at == sessions[event.session_index].close
        {
            let bar = &bars[event.bar_index.expect("a bar event has an index")];
            closes[event.session_index] = Some(*bar);
        }
    }
    Ok(closes)
}
