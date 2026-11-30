use marketweft_core::{
    DepthStatus, DepthTape, Instrument, TradeClassificationConfig, TradeMarkoutStatus,
    TradeMarkoutStatus::{Available, Pending, QuoteUnavailable, UnknownSide},
    TradeSideBasis::{
        AtMidpoint, IncompleteQuote, LockedQuote, NoDepth, QuoteMidpoint, StaleQuote,
        UnsynchronizedDepth,
    },
    TradeTape,
};

const UTC: i64 = 1_748_872_800;
const TRADES: &str = include_str!("fixtures/synthetic-trade-markouts.csv");
const DEPTH: &str = include_str!("fixtures/synthetic-trade-markout-depth.csv");

fn config(known: i64) -> TradeClassificationConfig {
    TradeClassificationConfig {
        from_at: UTC - 3,
        through_at: UTC + 15,
        known_at: UTC + known,
        quote_max_age_seconds: 4,
    }
}

#[test]
fn horizon_observation_recovers_signed_half_ticks_and_never_rewrites_a_past_quote() {
    let instrument = Instrument::new("NASDAQ", "NVDA").unwrap();
    let trades = TradeTape::parse_execution(TRADES, &instrument).unwrap();
    let depth = DepthTape::parse(DEPTH, &instrument).unwrap();
    let run = |known| trades.trade_markouts(&depth, config(known), 2).unwrap();
    let early = run(2);
    assert_eq!(early[1].status, Pending);
    assert!(early[1].horizon_quote.is_none());
    let first = run(3);
    assert_eq!(first[1].horizon_at, UTC + 3);
    assert_eq!(first[1].markout_half_ticks, Some(2_000_001));
    assert_eq!(first[1].horizon_quote.unwrap().stamp.sequence, 101);
    let preceding = run(4);
    assert_eq!(preceding[2].markout_half_ticks, Some(1));
    let late = run(6);
    assert_eq!(late[2], preceding[2]);
    assert_eq!(late[3].markout_half_ticks, Some(0));
    assert_eq!(late[3].horizon_quote.unwrap().stamp.observed_at, UTC + 6);
    assert_eq!(late[5].markout_half_ticks, Some(-3_000_001));
    assert_eq!(late[5].trade.basis, QuoteMidpoint);
    assert_eq!(late[5].horizon_quote.unwrap().stamp.sequence, 101);
    assert!(run(5)
        .iter()
        .all(|row| row.trade.sequence != late[5].trade.sequence));
    assert_eq!(run(4), preceding);
}

#[test]
fn distinguishes_quote_evidence_from_zero_and_preserves_existing_trade_classification() {
    let instrument = Instrument::new("NASDAQ", "NVDA").unwrap();
    let trades = TradeTape::parse_execution(TRADES, &instrument).unwrap();
    let depth = DepthTape::parse(DEPTH, &instrument).unwrap();
    let config = config(17);
    let results = trades.trade_markouts(&depth, config, 2).unwrap();
    let statuses: Vec<TradeMarkoutStatus> = results.iter().map(|row| row.status).collect();
    assert_eq!(
        statuses,
        [
            QuoteUnavailable(NoDepth),
            Available,
            Available,
            Available,
            QuoteUnavailable(UnsynchronizedDepth),
            Available,
            QuoteUnavailable(LockedQuote),
            UnknownSide,
            Available,
            Available,
            QuoteUnavailable(StaleQuote),
            QuoteUnavailable(IncompleteQuote),
        ]
    );
    assert!(matches!(
        results[4].horizon_quote.unwrap().status,
        DepthStatus::SequenceGap { .. }
    ));
    assert_eq!(results[7].trade.basis, AtMidpoint);
    assert_eq!(results[9].markout_half_ticks, Some(0));
    assert_eq!(results[11].markout_half_ticks, None);
    assert_eq!(
        results.iter().map(|row| row.trade).collect::<Vec<_>>(),
        trades.classify_trades(&depth, config).unwrap()
    );
    for invalid in [0, 86_401, u32::MAX] {
        assert!(trades.trade_markouts(&depth, config, invalid).is_err());
    }
}
