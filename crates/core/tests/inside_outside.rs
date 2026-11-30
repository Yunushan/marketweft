use marketweft_core::{
    parse_csv, parse_sessions, replay_candle_patterns, replay_candle_range_patterns, CandlePattern,
};

const DEFINED: &str = include_str!("fixtures/synthetic-inside-outside.csv");
const SESSIONS: &str = include_str!("fixtures/synthetic-candle-pattern-sessions.csv");

#[test]
fn detects_strict_full_ranges_at_inclusive_closes_without_bridging_gaps() {
    let bars = parse_csv(DEFINED).unwrap();
    let sessions = parse_sessions(SESSIONS).unwrap();
    let scan = |clock| replay_candle_range_patterns(&sessions, 60, &bars, clock).unwrap();
    let regular = bars[0].time;
    let early_day = bars[7].time;
    assert!(scan(regular + 119).is_empty());
    assert_eq!(scan(regular + 120).len(), 1);
    assert_eq!(scan(regular + 180).len(), 2);
    assert_eq!(scan(regular + 360).len(), 2);
    assert_eq!(scan(regular + 420).len(), 3);
    assert_eq!(scan(early_day + 149).len(), 4);
    let final_values = scan(early_day + 150);
    assert_eq!(
        final_values
            .iter()
            .map(|row| (row.kind, row.bar_index, row.observed_at))
            .collect::<Vec<_>>(),
        [
            (CandlePattern::InsideBar, 1, regular + 120),
            (CandlePattern::OutsideBar, 2, regular + 180),
            (CandlePattern::InsideBar, 5, regular + 420),
            (CandlePattern::OutsideBar, 8, early_day + 120),
            (CandlePattern::InsideBar, 9, early_day + 150),
        ]
    );
    assert_eq!(scan(regular + 180), final_values[..2]);
    assert!(
        replay_candle_patterns(&sessions, 60, &bars, early_day + 150)
            .unwrap()
            .iter()
            .all(|hit| !matches!(
                hit.kind,
                CandlePattern::InsideBar | CandlePattern::OutsideBar
            ))
    );
}
