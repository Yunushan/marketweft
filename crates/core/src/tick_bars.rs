use crate::{
    history::{decimal, timestamp, valid_second},
    Bar, Instrument, MAX_BARS, MAX_INPUT_BYTES, MAX_TICKS,
};

#[path = "footprint.rs"]
mod footprint;
pub use footprint::{AggressorSide, FlowVolume, FootprintBar, FootprintLevel, TradeWindow};
#[path = "trade_classification.rs"]
mod trade_classification;
pub use trade_classification::{
    TradeClassification, TradeClassificationConfig, TradeMarkout, TradeMarkoutStatus,
    TradeSideBasis,
};
#[path = "price_profile.rs"]
mod price_profile;
pub(crate) use price_profile::write_price_profile;
pub use price_profile::{PriceProfile, ProfileArea, ProfileLevel};

const HEADER: &str = "instrument,executed_at,observed_at,sequence,price,size";
const AGGRESSOR_HEADER: &str = "instrument,executed_at,observed_at,sequence,price,size,aggressor";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Trade {
    pub(crate) executed_at: i64,
    pub(crate) observed_at: i64,
    pub(crate) sequence: u64,
    pub(crate) price: i64,
    pub(crate) size: i64,
    side: AggressorSide,
}

/// One instrument's recorded capture sequence, ordered by observation.
pub struct TradeTape {
    instrument: Instrument,
    trades: Vec<Trade>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RecordedTradePrint {
    pub executed_at: i64,
    pub observed_at: i64,
    pub sequence: u64,
    pub price_ticks: i64,
    pub size_ticks: i64,
    pub reported_side: AggressorSide,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TickBar {
    pub bar: Bar,
    pub available_at: i64,
    pub first_sequence: u64,
    pub last_sequence: u64,
    pub observed_trades: u32,
    pub target_trades: u32,
}

impl TradeTape {
    pub fn parse(csv: &str, instrument: &Instrument) -> Result<Self, String> {
        Self::parse_format(csv, instrument, false)
    }

    pub fn parse_aggressors(csv: &str, instrument: &Instrument) -> Result<Self, String> {
        Self::parse_format(csv, instrument, true)
    }

    pub fn parse_execution(csv: &str, instrument: &Instrument) -> Result<Self, String> {
        let header = csv
            .trim_start_matches('\u{feff}')
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty());
        Self::parse_format(csv, instrument, header == Some(AGGRESSOR_HEADER))
    }

    fn parse_format(
        csv: &str,
        instrument: &Instrument,
        with_aggressor: bool,
    ) -> Result<Self, String> {
        if csv.len() > MAX_INPUT_BYTES {
            return Err("Trade CSV exceeds 8 MiB.".into());
        }
        let mut lines = csv
            .trim_start_matches('\u{feff}')
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty());
        let header = if with_aggressor {
            AGGRESSOR_HEADER
        } else {
            HEADER
        };
        if lines.next().map(|(_, line)| line.trim()) != Some(header) {
            return Err(format!("Expected trade CSV header {header}."));
        }

        let mut trades: Vec<Trade> = Vec::new();
        let expected_id = instrument.to_string();
        for (index, line) in lines {
            let error = |message: &str| format!("Trade line {}: {message}", index + 1);
            if trades.len() == MAX_BARS {
                return Err(error("Trade CSV exceeds 100,000 trades."));
            }
            let mut cells = line.split(',').map(str::trim);
            if cells.next() != Some(expected_id.as_str()) {
                return Err(error("Instrument must match the selected chart."));
            }
            let executed_at = cells
                .next()
                .and_then(timestamp)
                .ok_or_else(|| error("Use an execution timestamp in UTC."))?;
            let observed_at = cells
                .next()
                .and_then(timestamp)
                .ok_or_else(|| error("Use an observation timestamp in UTC."))?;
            let sequence = cells
                .next()
                .and_then(|cell| cell.parse::<u64>().ok())
                .filter(|sequence| *sequence > 0)
                .ok_or_else(|| error("Use a positive capture sequence number."))?;
            let price = cells
                .next()
                .and_then(decimal)
                .ok_or_else(|| error("Use a signed price with at most six fractional digits."))?;
            let size = cells
                .next()
                .and_then(decimal)
                .filter(|size| *size > 0)
                .ok_or_else(|| error("Use a positive size with at most six fractional digits."))?;
            let side = if with_aggressor {
                match cells.next() {
                    Some("buy") => AggressorSide::Buy,
                    Some("sell") => AggressorSide::Sell,
                    Some("unknown") => AggressorSide::Unknown,
                    _ => return Err(error("Use buy, sell or unknown as the aggressor side.")),
                }
            } else {
                AggressorSide::Unknown
            };
            if cells.next().is_some() {
                return Err(error(if with_aggressor {
                    "Expected exactly seven fields."
                } else {
                    "Expected exactly six fields."
                }));
            }
            if observed_at < executed_at {
                return Err(error("Observation time precedes execution time."));
            }
            if trades
                .last()
                .is_some_and(|last| observed_at < last.observed_at || sequence <= last.sequence)
            {
                return Err(error("Observation times must not decrease and capture sequences must increase strictly."));
            }
            trades.push(Trade {
                executed_at,
                observed_at,
                sequence,
                price,
                size,
                side,
            });
        }
        if trades.is_empty() {
            return Err("Trade CSV contains no recorded trades.".into());
        }
        Ok(Self {
            instrument: instrument.clone(),
            trades,
        })
    }

    pub(crate) fn instrument(&self) -> &Instrument {
        &self.instrument
    }

    pub(crate) fn observed_prefix(&self, known_at: Option<i64>) -> &[Trade] {
        let end = known_at.map_or(self.trades.len(), |time| {
            self.trades
                .partition_point(|trade| trade.observed_at <= time)
        });
        &self.trades[..end]
    }

    /// Expose the captured prints in observation order through an inclusive cutoff.
    pub fn recorded_prints(
        &self,
        known_at: Option<i64>,
    ) -> Result<impl ExactSizeIterator<Item = RecordedTradePrint> + '_, String> {
        if known_at.is_some_and(|time| !valid_second(time)) {
            return Err("Use a supported UTC observation cutoff.".into());
        }
        Ok(self
            .observed_prefix(known_at)
            .iter()
            .map(|trade| RecordedTradePrint {
                executed_at: trade.executed_at,
                observed_at: trade.observed_at,
                sequence: trade.sequence,
                price_ticks: trade.price,
                size_ticks: trade.size,
                reported_side: trade.side,
            }))
    }

    /// Group the observed prefix in capture order. A short final group is provisional.
    pub fn bars(&self, target_trades: u32, known_at: Option<i64>) -> Result<Vec<TickBar>, String> {
        let count = target_trades as usize;
        if !(1..=MAX_BARS).contains(&count) {
            return Err("Use 1 to 100,000 trades per bar.".into());
        }
        if known_at.is_some_and(|time| !valid_second(time)) {
            return Err("Use a supported UTC observation cutoff.".into());
        }
        self.observed_prefix(known_at)
            .chunks(count)
            .map(|trades| {
                let first = trades[0];
                let last = trades[trades.len() - 1];
                let mut high = first.price;
                let mut low = first.price;
                let mut volume = 0;
                for trade in trades {
                    high = high.max(trade.price);
                    low = low.min(trade.price);
                    volume += trade.size;
                    if volume > MAX_TICKS {
                        return Err("Tick bar volume exceeds the supported OHLCV range.".into());
                    }
                }
                Ok(TickBar {
                    bar: Bar {
                        time: first.observed_at,
                        open: first.price,
                        high,
                        low,
                        close: last.price,
                        volume,
                    },
                    available_at: last.observed_at,
                    first_sequence: first.sequence,
                    last_sequence: last.sequence,
                    observed_trades: trades.len() as u32,
                    target_trades,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = concat!(
        "instrument,executed_at,observed_at,sequence,price,size\n",
        "LOCAL:TICK,0,0,9007199254740993,5,0.000001\n",
        "LOCAL:TICK,0,0,9007199254740994,-2,0.000002\n",
        "LOCAL:TICK,0,1,9007199254740995,7,1.5\n",
        "LOCAL:TICK,-1,5,9007199254740996,4,0.3\n",
        "LOCAL:TICK,4,5,9007199254740997,6,0.2",
    );

    #[test]
    fn orders_equal_seconds_and_late_trades_by_observation_and_keeps_closed_prefixes() {
        let instrument = Instrument::new("local", "tick").unwrap();
        let tape = TradeTape::parse(SOURCE, &instrument).unwrap();
        assert!(tape.bars(3, Some(-1)).unwrap().is_empty());
        let tied = tape.bars(1, Some(0)).unwrap();
        assert_eq!(tied.len(), 2);
        assert_eq!(tied[0].bar.time, tied[1].bar.time);
        assert_eq!(tied[1].first_sequence, 9_007_199_254_740_994);
        let early = tape.bars(3, Some(0)).unwrap();
        assert_eq!((early[0].observed_trades, early[0].target_trades), (2, 3));
        assert_eq!(early[0].bar.close, -2 * crate::SCALE);
        let first_closed = tape.bars(3, Some(1)).unwrap();
        assert_eq!(first_closed[0].bar.volume, 1_500_003);
        assert_eq!(first_closed[0].bar.high, 7 * crate::SCALE);
        assert_eq!(first_closed[0].bar.low, -2 * crate::SCALE);
        let full = tape.bars(3, None).unwrap();
        assert_eq!(first_closed, full[..1]);
        assert_eq!(full[1].bar.time, 5);
        assert_eq!(full[1].bar.volume, 500_000);
        assert_eq!(full[1].observed_trades, 2);
    }

    #[test]
    fn rejects_foreign_instruments_reordered_ties_future_execution_and_overflow() {
        let id = Instrument::new("local", "tick").unwrap();
        let other = Instrument::new("local", "other").unwrap();
        assert!(TradeTape::parse(SOURCE, &other).is_err());
        assert!(
            TradeTape::parse(&SOURCE.replace("9007199254740994", "9007199254740993"), &id).is_err()
        );
        assert!(
            TradeTape::parse(&SOURCE.replace("LOCAL:TICK,-1,5", "LOCAL:TICK,6,5"), &id).is_err()
        );
        let wide = SOURCE.replace("5,0.000001", "5,2000000000");
        assert!(TradeTape::parse(&wide, &id)
            .unwrap()
            .bars(3, None)
            .unwrap_err()
            .contains("volume"));
    }
}
