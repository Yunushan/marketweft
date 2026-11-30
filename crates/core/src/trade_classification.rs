use super::{AggressorSide, Trade, TradeTape};
use crate::{history::valid_second, BestQuote, DepthStatus, DepthTape};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TradeClassificationConfig {
    pub from_at: i64,
    pub through_at: i64,
    pub known_at: i64,
    pub quote_max_age_seconds: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TradeSideBasis {
    Reported,
    QuoteMidpoint,
    AtMidpoint,
    NoDepth,
    UnsynchronizedDepth,
    IncompleteQuote,
    StaleQuote,
    LockedQuote,
}

impl TradeSideBasis {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reported => "reported",
            Self::QuoteMidpoint => "quote-midpoint",
            Self::AtMidpoint => "at-midpoint",
            Self::NoDepth => "no-depth",
            Self::UnsynchronizedDepth => "unsynchronized-depth",
            Self::IncompleteQuote => "incomplete-quote",
            Self::StaleQuote => "stale-quote",
            Self::LockedQuote => "locked-quote",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TradeClassification {
    pub executed_at: i64,
    pub observed_at: i64,
    pub sequence: u64,
    pub price: i64,
    pub size: i64,
    pub side: AggressorSide,
    pub basis: TradeSideBasis,
    pub quote: Option<BestQuote>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TradeMarkoutStatus {
    Pending,
    QuoteUnavailable(TradeSideBasis),
    UnknownSide,
    Available,
}

impl TradeMarkoutStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::QuoteUnavailable(reason) => reason.as_str(),
            Self::UnknownSide => "unknown-side",
            Self::Available => "available",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TradeMarkout {
    pub trade: TradeClassification,
    pub horizon_at: i64,
    pub horizon_quote: Option<BestQuote>,
    pub status: TradeMarkoutStatus,
    /// Signed movement from the execution price to the horizon midpoint, in half ticks.
    pub markout_half_ticks: Option<i64>,
}

impl TradeTape {
    /// Use recorded sides when present. Infer only with an uncrossed, complete, fresh quote
    /// observed strictly before execution, leaving ties and unsupported rows unknown.
    pub fn classify_trades(
        &self,
        depth: &DepthTape,
        config: TradeClassificationConfig,
    ) -> Result<Vec<TradeClassification>, String> {
        self.validate_trade_classification(depth, config)?;
        let quotes = depth.quotes_before(config.through_at.min(config.known_at));
        Ok(self.classifications(&quotes, config).collect())
    }

    /// Compare each observed execution with the quote known when its horizon is reached.
    /// Later-observed quotes cannot rewrite that horizon's markout.
    pub fn trade_markouts(
        &self,
        depth: &DepthTape,
        config: TradeClassificationConfig,
        horizon_seconds: u32,
    ) -> Result<Vec<TradeMarkout>, String> {
        self.validate_trade_classification(depth, config)?;
        let horizon = i64::from(horizon_seconds);
        let last_horizon = config.through_at + horizon;
        if !(1..=86_400).contains(&horizon_seconds) || !valid_second(last_horizon) {
            return Err(
                "Use a markout horizon of 1–86,400 seconds within the supported UTC range.".into(),
            );
        }
        let quotes = depth.quotes_before(last_horizon.min(config.known_at) + 1);
        let max_age = i64::from(config.quote_max_age_seconds);
        Ok(self
            .classifications(&quotes, config)
            .map(|trade| {
                let horizon_at = trade.executed_at + horizon;
                let mut row = TradeMarkout {
                    trade,
                    horizon_at,
                    horizon_quote: None,
                    status: TradeMarkoutStatus::Pending,
                    markout_half_ticks: None,
                };
                if horizon_at > config.known_at {
                    return row;
                }
                let end = quotes.partition_point(|quote| quote.stamp.observed_at <= horizon_at);
                row.horizon_quote = end.checked_sub(1).map(|index| quotes[index]);
                row.status = match quote_midpoint_twice(row.horizon_quote, horizon_at, max_age) {
                    Err(reason) => TradeMarkoutStatus::QuoteUnavailable(reason),
                    Ok(midpoint_twice) => {
                        let difference = midpoint_twice - 2 * trade.price;
                        row.markout_half_ticks = match trade.side {
                            AggressorSide::Buy => Some(difference),
                            AggressorSide::Sell => Some(-difference),
                            AggressorSide::Unknown => None,
                        };
                        if row.markout_half_ticks.is_some() {
                            TradeMarkoutStatus::Available
                        } else {
                            TradeMarkoutStatus::UnknownSide
                        }
                    }
                };
                row
            })
            .collect())
    }

    fn validate_trade_classification(
        &self,
        depth: &DepthTape,
        config: TradeClassificationConfig,
    ) -> Result<(), String> {
        if self.instrument() != depth.instrument() {
            return Err("Trade and depth reports must describe the same instrument.".into());
        }
        let TradeClassificationConfig {
            from_at,
            through_at,
            known_at,
            quote_max_age_seconds,
        } = config;
        if ![from_at, through_at, known_at]
            .into_iter()
            .all(valid_second)
            || from_at > through_at
        {
            return Err("Use valid UTC times and an ordered trade execution window.".into());
        }
        if quote_max_age_seconds == 0 {
            return Err("Use a positive whole-second maximum quote age.".into());
        }
        Ok(())
    }

    fn classifications<'a>(
        &'a self,
        quotes: &'a [BestQuote],
        config: TradeClassificationConfig,
    ) -> impl Iterator<Item = TradeClassification> + 'a {
        let TradeClassificationConfig {
            from_at,
            through_at,
            known_at,
            quote_max_age_seconds,
        } = config;
        let through = through_at.min(known_at);
        self.observed_prefix(Some(known_at))
            .iter()
            .filter(move |trade| (from_at..=through).contains(&trade.executed_at))
            .map(move |trade| {
                let quote = (trade.side == AggressorSide::Unknown)
                    .then(|| {
                        let end = quotes
                            .partition_point(|quote| quote.stamp.observed_at < trade.executed_at);
                        end.checked_sub(1).map(|index| quotes[index])
                    })
                    .flatten();
                let (side, basis) = classify(trade, quote, i64::from(quote_max_age_seconds));
                TradeClassification {
                    executed_at: trade.executed_at,
                    observed_at: trade.observed_at,
                    sequence: trade.sequence,
                    price: trade.price,
                    size: trade.size,
                    side,
                    basis,
                    quote,
                }
            })
    }
}

fn classify(
    trade: &Trade,
    quote: Option<BestQuote>,
    max_age: i64,
) -> (AggressorSide, TradeSideBasis) {
    use {AggressorSide::Unknown, TradeSideBasis::*};
    if trade.side != Unknown {
        return (trade.side, Reported);
    }
    let midpoint = match quote_midpoint_twice(quote, trade.executed_at, max_age) {
        Ok(midpoint) => midpoint,
        Err(reason) => return (Unknown, reason),
    };
    match (trade.price * 2).cmp(&midpoint) {
        Ordering::Greater => (AggressorSide::Buy, QuoteMidpoint),
        Ordering::Less => (AggressorSide::Sell, QuoteMidpoint),
        Ordering::Equal => (Unknown, AtMidpoint),
    }
}

fn quote_midpoint_twice(
    quote: Option<BestQuote>,
    at: i64,
    max_age: i64,
) -> Result<i64, TradeSideBasis> {
    use TradeSideBasis::*;
    let quote = quote.ok_or(NoDepth)?;
    if quote.status != DepthStatus::Synchronized {
        return Err(UnsynchronizedDepth);
    }
    let (Some(bid), Some(ask)) = (quote.bid, quote.ask) else {
        return Err(IncompleteQuote);
    };
    if at - bid.stamp.event_at > max_age || at - ask.stamp.event_at > max_age {
        return Err(StaleQuote);
    }
    if bid.price == ask.price {
        return Err(LockedQuote);
    }
    Ok(bid.price + ask.price)
}
