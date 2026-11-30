use crate::{depth::depth_status_text, DepthTape, Instrument, TradeMarkout, TradeTape};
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
    writeln!(
        text,
        "M\t{}\t{}\t{}",
        row.horizon_at,
        row.status.as_str(),
        row.markout_half_ticks
            .map(|value| value.to_string())
            .unwrap_or_default()
    )
    .unwrap();
    if let Some(quote) = row.horizon_quote {
        write_trade_quote(text, quote, ["H", "I", "J"]);
    }
}

pub(crate) fn write_classified_trade(text: &mut String, row: crate::TradeClassification) {
    writeln!(
        text,
        "T\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        row.executed_at,
        row.observed_at,
        row.sequence,
        row.price,
        row.size,
        row.side.as_str(),
        row.basis.as_str()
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
