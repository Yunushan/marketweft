use crate::{
    depth::depth_status_text, DepthTape, Instrument, TradeMarkout, TradeMarkoutStatus, TradeTape,
};
use std::fmt::Write;

pub(crate) fn parse_recorded_trade_sources(
    payload: &str,
    trade_bytes: usize,
    instrument: &Instrument,
) -> Result<(TradeTape, DepthTape), String> {
    let (trades, depth) = payload
        .split_at_checked(trade_bytes)
        .ok_or("The trade CSV byte length is outside the payload or splits a UTF-8 character.")?;
    let depth = DepthTape::parse(depth, instrument)?;
    let trades = TradeTape::parse_execution(trades, instrument)?;
    Ok((trades, depth))
}

pub(crate) fn write_trade_markout(text: &mut String, row: TradeMarkout) {
    write_classified_trade(text, row.trade);
    let status = match row.status {
        TradeMarkoutStatus::Pending => "pending",
        TradeMarkoutStatus::UnknownSide => "unknown-side",
        TradeMarkoutStatus::Available => "available",
        TradeMarkoutStatus::QuoteUnavailable(reason) => trade_side_basis(reason),
    };
    writeln!(
        text,
        "M\t{}\t{}\t{}",
        row.horizon_at,
        status,
        row.markout_half_ticks
            .map(|value| value.to_string())
            .unwrap_or_default()
    )
    .unwrap();
    if let Some(quote) = row.horizon_quote {
        write_trade_quote(text, quote, ["H", "I", "J"]);
    }
}

fn trade_side_basis(basis: crate::TradeSideBasis) -> &'static str {
    use crate::TradeSideBasis::*;
    match basis {
        Reported => "reported",
        QuoteMidpoint => "quote-midpoint",
        AtMidpoint => "at-midpoint",
        NoDepth => "no-depth",
        UnsynchronizedDepth => "unsynchronized-depth",
        IncompleteQuote => "incomplete-quote",
        StaleQuote => "stale-quote",
        LockedQuote => "locked-quote",
    }
}

pub(crate) fn write_classified_trade(text: &mut String, row: crate::TradeClassification) {
    use crate::AggressorSide;
    let side = match row.side {
        AggressorSide::Buy => "buy",
        AggressorSide::Sell => "sell",
        AggressorSide::Unknown => "unknown",
    };
    writeln!(
        text,
        "T\t{}\t{}\t{}\t{}\t{}\t{side}\t{}",
        row.executed_at,
        row.observed_at,
        row.sequence,
        row.price,
        row.size,
        trade_side_basis(row.basis)
    )
    .unwrap();
    if let Some(quote) = row.quote {
        write_trade_quote(text, quote, ["Q", "B", "A"]);
    }
}

fn write_trade_quote(text: &mut String, quote: crate::BestQuote, [header, bid, ask]: [&str; 3]) {
    writeln!(
        text,
        "{header}\t{}\t{}\t{}\t{}",
        quote.stamp.sequence,
        quote.stamp.event_at,
        quote.stamp.observed_at,
        depth_status_text(quote.status)
    )
    .unwrap();
    for (tag, level) in [(bid, quote.bid), (ask, quote.ask)] {
        if let Some(level) = level {
            writeln!(
                text,
                "{tag}\t{}\t{}\t{}\t{}",
                level.stamp.sequence, level.stamp.event_at, level.stamp.observed_at, level.price
            )
            .unwrap();
        }
    }
}
