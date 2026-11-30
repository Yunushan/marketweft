use crate::{
    history::validate_ohlcv, parse_csv, parse_sessions, replay, Bar, EventKind, Session, MAX_BARS,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum CandlePattern {
    Doji = 0,
    BullishEngulfing = 1,
    BearishEngulfing = 2,
    Piercing = 3,
    DarkCloudCover = 4,
    BullishHarami = 5,
    BearishHarami = 6,
    BullishHaramiCross = 7,
    BearishHaramiCross = 8,
    MorningStar = 9,
    EveningStar = 10,
    MorningDojiStar = 11,
    EveningDojiStar = 12,
    InsideBar = 13,
    OutsideBar = 14,
    Hammer = 15,
    HangingMan = 16,
    InvertedHammer = 17,
    ShootingStar = 18,
}

impl CandlePattern {
    fn wire(self) -> (&'static str, usize) {
        match self {
            Self::Doji => ("doji", 0),
            Self::BullishEngulfing => ("bullish-engulfing", 1),
            Self::BearishEngulfing => ("bearish-engulfing", 1),
            Self::Piercing => ("piercing", 1),
            Self::DarkCloudCover => ("dark-cloud-cover", 1),
            Self::BullishHarami => ("bullish-harami", 1),
            Self::BearishHarami => ("bearish-harami", 1),
            Self::BullishHaramiCross => ("bullish-harami-cross", 1),
            Self::BearishHaramiCross => ("bearish-harami-cross", 1),
            Self::MorningStar => ("morning-star", 2),
            Self::EveningStar => ("evening-star", 2),
            Self::MorningDojiStar => ("morning-doji-star", 2),
            Self::EveningDojiStar => ("evening-doji-star", 2),
            Self::InsideBar => ("inside-bar", 1),
            Self::OutsideBar => ("outside-bar", 1),
            Self::Hammer => ("hammer", 3),
            Self::HangingMan => ("hanging-man", 3),
            Self::InvertedHammer => ("inverted-hammer", 3),
            Self::ShootingStar => ("shooting-star", 3),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CandlePatternHit {
    pub kind: CandlePattern,
    pub bar_index: usize,
    pub observed_at: i64,
}

fn harami(previous: &Bar, current: &Bar, doji: bool) -> Option<CandlePattern> {
    let previous_bottom = previous.open.min(previous.close);
    let previous_top = previous.open.max(previous.close);
    let bottom = current.open.min(current.close);
    let top = current.open.max(current.close);
    let previous_body = previous_top - previous_bottom;
    let body = top - bottom;
    if bottom <= previous_bottom
        || top >= previous_top
        || previous_body * 2 < previous.high - previous.low
        || body * 2 > previous_body
    {
        return None;
    }
    let previous_rising = previous.close > previous.open;
    if doji {
        return Some(if previous_rising {
            CandlePattern::BearishHaramiCross
        } else {
            CandlePattern::BullishHaramiCross
        });
    }
    match (previous_rising, current.close.cmp(&current.open)) {
        (true, std::cmp::Ordering::Less) => Some(CandlePattern::BearishHarami),
        (false, std::cmp::Ordering::Greater) => Some(CandlePattern::BullishHarami),
        _ => None,
    }
}

fn pair_pattern(previous: &Bar, current: &Bar, doji: bool) -> Option<CandlePattern> {
    let (previous_open, previous_close) = (previous.open, previous.close);
    let (open, close) = (current.open, current.close);
    if previous_open > previous_close
        && open <= previous_close
        && close >= previous_open
        && (open < previous_close || close > previous_open)
    {
        return Some(CandlePattern::BullishEngulfing);
    }
    if previous_close > previous_open
        && open >= previous_close
        && close <= previous_open
        && (open > previous_close || close < previous_open)
    {
        return Some(CandlePattern::BearishEngulfing);
    }
    // Compare twice the close to the prior body sum so odd-tick midpoints
    // remain exact. A midpoint or prior-open tie is outside either rule.
    let midpoint_twice = previous_open + previous_close;
    if previous_open > previous_close
        && open < previous.low
        && close * 2 > midpoint_twice
        && close < previous_open
    {
        return Some(CandlePattern::Piercing);
    }
    if previous_close > previous_open
        && open > previous.high
        && close * 2 < midpoint_twice
        && close > previous_open
    {
        return Some(CandlePattern::DarkCloudCover);
    }
    harami(previous, current, doji)
}

fn is_doji(bar: &Bar) -> bool {
    let range = bar.high - bar.low;
    range > 0 && (bar.close - bar.open).abs() * 10 <= range
}

fn star_pattern(first: &Bar, middle: &Bar, current: &Bar) -> Option<CandlePattern> {
    let first_body = first.close - first.open;
    let middle_body = (middle.close - middle.open).abs();
    let current_body = current.close - current.open;
    if first_body.abs() * 2 < first.high - first.low
        || middle_body * 2 > first_body.abs()
        || current_body.abs() <= middle_body
    {
        return None;
    }
    let midpoint_twice = first.open + first.close;
    if first_body < 0
        && middle.open.max(middle.close) < first.close
        && current_body > 0
        && 2 * current.close > midpoint_twice
    {
        return Some(if is_doji(middle) {
            CandlePattern::MorningDojiStar
        } else {
            CandlePattern::MorningStar
        });
    }
    if first_body > 0
        && middle.open.min(middle.close) > first.close
        && current_body < 0
        && 2 * current.close < midpoint_twice
    {
        return Some(if is_doji(middle) {
            CandlePattern::EveningDojiStar
        } else {
            CandlePattern::EveningStar
        });
    }
    None
}

/// Classify completed raw candles through the inclusive observation cutoff.
/// Patterns using multiple candles require consecutive intervals in one session.
pub fn replay_candle_patterns(
    sessions: &[Session],
    interval_seconds: u32,
    bars: &[Bar],
    known_at: i64,
) -> Result<Vec<CandlePatternHit>, String> {
    replay_patterns(
        sessions,
        interval_seconds,
        bars,
        known_at,
        PatternSet::Classic,
    )
}

/// Detect strict range containment and expansion at each completed recorded bar.
pub fn replay_candle_range_patterns(
    sessions: &[Session],
    interval_seconds: u32,
    bars: &[Bar],
    known_at: i64,
) -> Result<Vec<CandlePatternHit>, String> {
    replay_patterns(
        sessions,
        interval_seconds,
        bars,
        known_at,
        PatternSet::Range,
    )
}

/// Detect long-shadow shapes with the preceding three consecutive closes as trend evidence.
pub fn replay_long_shadow_patterns(
    sessions: &[Session],
    interval_seconds: u32,
    bars: &[Bar],
    known_at: i64,
) -> Result<Vec<CandlePatternHit>, String> {
    replay_patterns(
        sessions,
        interval_seconds,
        bars,
        known_at,
        PatternSet::LongShadow,
    )
}

pub const MAX_CANDLE_PATTERN_HITS: usize = 3 * MAX_BARS;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObservedCandlePattern {
    pub kind: &'static str,
    pub bar_index: usize,
    pub context_start_index: usize,
    pub opened_at: i64,
    pub context_start_at: i64,
    pub observed_at: i64,
}

/// Scan a caller-supplied calendar and OHLCV history and preserve source evidence.
pub fn observed_candle_patterns(
    calendar: &str,
    history: &str,
    selection: &str,
    interval: u32,
    known: i64,
) -> Result<Vec<ObservedCandlePattern>, String> {
    let calendar = parse_sessions(calendar)?;
    let bars = parse_csv(history)?;
    let hits = match selection {
        "classic" => replay_candle_patterns(&calendar, interval, &bars, known),
        "range" => replay_candle_range_patterns(&calendar, interval, &bars, known),
        "long-shadow" => replay_long_shadow_patterns(&calendar, interval, &bars, known),
        _ => return Err("Choose classic, range or long-shadow patterns.".into()),
    }?;
    Ok(hits
        .into_iter()
        .map(|hit| {
            let (kind, prior) = hit.kind.wire();
            let context = hit.bar_index - prior;
            ObservedCandlePattern {
                kind,
                bar_index: hit.bar_index,
                context_start_index: context,
                opened_at: bars[hit.bar_index].time,
                context_start_at: bars[context].time,
                observed_at: hit.observed_at,
            }
        })
        .collect())
}

enum PatternSet {
    Classic,
    Range,
    LongShadow,
}

fn long_shadow_pattern(trend: [&Bar; 3], bar: &Bar) -> Option<CandlePattern> {
    let [first, middle, last] = trend.map(|value| value.close);
    let falling = first > middle && middle > last;
    let rising = first < middle && middle < last;
    let bottom = bar.open.min(bar.close);
    let top = bar.open.max(bar.close);
    let body = top - bottom;
    if body == 0 || !(falling || rising) {
        return None;
    }
    let lower = bottom - bar.low;
    let upper = bar.high - top;
    if lower >= 2 * body && 4 * upper <= body {
        Some(if falling {
            CandlePattern::Hammer
        } else {
            CandlePattern::HangingMan
        })
    } else if upper >= 2 * body && 4 * lower <= body {
        Some(if falling {
            CandlePattern::InvertedHammer
        } else {
            CandlePattern::ShootingStar
        })
    } else {
        None
    }
}

fn range_pattern(previous: &Bar, current: &Bar) -> Option<CandlePattern> {
    if current.high < previous.high && current.low > previous.low {
        return Some(CandlePattern::InsideBar);
    }
    if current.high > previous.high && current.low < previous.low {
        return Some(CandlePattern::OutsideBar);
    }
    None
}

fn replay_patterns(
    sessions: &[Session],
    interval_seconds: u32,
    bars: &[Bar],
    known_at: i64,
    selection: PatternSet,
) -> Result<Vec<CandlePatternHit>, String> {
    let times: Vec<_> = bars.iter().map(|bar| bar.time).collect();
    let events = replay(sessions, &times, interval_seconds)?;
    let mut hits = Vec::new();
    let mut oldest = None;
    let mut earlier = None;
    let mut previous = None;
    for event in events
        .iter()
        .take_while(|event| event.observed_at <= known_at)
    {
        let Some(bar_index) = event.bar_index.filter(|_| event.kind == EventKind::Bar) else {
            oldest = None;
            earlier = None;
            previous = None;
            continue;
        };
        let bar = &bars[bar_index];
        validate_ohlcv(bar, bar_index)?;
        let patterns = match selection {
            PatternSet::Classic => {
                let doji = is_doji(bar);
                [
                    doji.then_some(CandlePattern::Doji),
                    previous.and_then(|prior| pair_pattern(prior, bar, doji)),
                    earlier
                        .zip(previous)
                        .and_then(|(first, middle)| star_pattern(first, middle, bar)),
                ]
            }
            PatternSet::Range => [
                previous.and_then(|prior| range_pattern(prior, bar)),
                None,
                None,
            ],
            PatternSet::LongShadow => [
                oldest
                    .zip(earlier)
                    .zip(previous)
                    .and_then(|((first, middle), last)| {
                        long_shadow_pattern([first, middle, last], bar)
                    }),
                None,
                None,
            ],
        };
        hits.extend(patterns.into_iter().flatten().map(|kind| CandlePatternHit {
            kind,
            bar_index,
            observed_at: event.observed_at,
        }));
        oldest = earlier;
        earlier = previous;
        previous = Some(bar);
    }
    Ok(hits)
}
