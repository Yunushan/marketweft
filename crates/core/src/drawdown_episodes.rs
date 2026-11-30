use crate::{history::validate_bar_time, price_momentum::percent_change, MAX_BARS, MAX_TICKS};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DrawdownClose {
    pub at: i64,
    pub ticks: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrawdownStatus {
    Recovered,
    Open,
    Interrupted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DrawdownEpisode {
    pub status: DrawdownStatus,
    /// Signed peak-to-trough depth in millionths of a percentage point.
    pub depth: i64,
    pub duration_seconds: i64,
    pub peak: DrawdownClose,
    pub trough: DrawdownClose,
    /// First recovered close or last observed close in an open or interrupted episode.
    pub end: DrawdownClose,
}

#[derive(Debug, Eq, PartialEq)]
pub struct DrawdownEpisodes {
    pub unavailable: u32,
    pub episodes: Vec<DrawdownEpisode>,
}

struct ActiveDrawdown {
    peak: DrawdownClose,
    trough: DrawdownClose,
    last: DrawdownClose,
}

impl ActiveDrawdown {
    fn finish(self, status: DrawdownStatus, end: DrawdownClose) -> DrawdownEpisode {
        let depth = percent_change(self.trough.ticks, self.peak.ticks)
            .expect("a drawdown always starts from a positive close") as i64;
        DrawdownEpisode {
            status,
            depth,
            duration_seconds: end.at - self.peak.at,
            peak: self.peak,
            trough: self.trough,
            end,
        }
    }
}

/// Group drawdowns into episodes from the latest observed peak to the first recovery.
/// Missing or negative closes interrupt an active episode. Zero is a valid full drawdown.
pub fn observed_drawdown_episodes(
    closes: &[(i64, Option<i64>)],
) -> Result<DrawdownEpisodes, String> {
    if closes.len() > MAX_BARS {
        return Err("Use at most 100,000 closes.".into());
    }
    let mut result = DrawdownEpisodes {
        unavailable: 0,
        episodes: Vec::new(),
    };
    let mut previous = None;
    let mut peak: Option<DrawdownClose> = None;
    let mut active: Option<ActiveDrawdown> = None;
    for (index, &(at, close)) in closes.iter().enumerate() {
        validate_bar_time(at, previous, index)?;
        previous = Some(at);
        if close.is_some_and(|ticks| !(-MAX_TICKS..=MAX_TICKS).contains(&ticks)) {
            return Err("A close is outside the supported fixed-point range.".into());
        }
        let Some(ticks) = close.filter(|ticks| *ticks >= 0) else {
            result.unavailable += 1;
            if let Some(episode) = active.take() {
                let end = episode.last;
                result
                    .episodes
                    .push(episode.finish(DrawdownStatus::Interrupted, end));
            }
            peak = None;
            continue;
        };
        let observation = DrawdownClose { at, ticks };
        match peak {
            Some(anchor) if ticks < anchor.ticks => {
                let episode = active.get_or_insert(ActiveDrawdown {
                    peak: anchor,
                    trough: observation,
                    last: observation,
                });
                if ticks < episode.trough.ticks {
                    episode.trough = observation;
                }
                episode.last = observation;
            }
            _ => {
                if let Some(episode) = active.take() {
                    result
                        .episodes
                        .push(episode.finish(DrawdownStatus::Recovered, observation));
                }
                peak = (ticks > 0).then_some(observation);
            }
        }
    }
    if let Some(episode) = active {
        let end = episode.last;
        result
            .episodes
            .push(episode.finish(DrawdownStatus::Open, end));
    }
    Ok(result)
}
