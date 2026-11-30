use marketweft_core::{
    parse_csv, parse_exact_utc, parse_sessions, replay_candle_patterns,
    replay_candle_range_patterns, replay_long_shadow_patterns, CandlePattern, CandlePatternHit,
};

const SOURCE: &str = include_str!("fixtures/synthetic-long-shadow-patterns.csv");
const CALENDAR: &str = include_str!("fixtures/synthetic-long-shadow-sessions.csv");

fn utc(text: &str) -> i64 {
    parse_exact_utc(text).unwrap()
}

#[test]
fn uses_signed_shadows_and_exact_trend_evidence_at_completed_closes() {
    let bars = parse_csv(SOURCE).unwrap();
    let calendar = parse_sessions(CALENDAR).unwrap();
    let scan = |known| replay_long_shadow_patterns(&calendar, 60, &bars, utc(known)).unwrap();
    let expected = [
        (CandlePattern::Hammer, 3, "2025-06-09T14:04:00Z"),
        (CandlePattern::HangingMan, 7, "2025-06-10T14:04:00Z"),
        (CandlePattern::InvertedHammer, 11, "2025-06-11T14:04:00Z"),
        (CandlePattern::ShootingStar, 15, "2025-06-12T14:03:40Z"),
    ]
    .map(|(kind, bar_index, at)| CandlePatternHit {
        kind,
        bar_index,
        observed_at: utc(at),
    });
    assert!(scan("2025-06-09T14:03:59Z").is_empty());
    assert_eq!(scan("2025-06-09T14:04:00Z"), expected[..1]);
    assert_eq!(scan("2025-06-12T14:03:39Z"), expected[..3]);
    assert_eq!(scan("2025-06-12T14:03:40Z"), expected);
    assert_eq!(scan("2025-06-15T14:04:00Z"), expected);
    assert_eq!(scan("2025-06-12T14:03:39Z"), expected[..3]);
    for classifier in [replay_candle_patterns, replay_candle_range_patterns] {
        assert!(
            classifier(&calendar, 60, &bars, utc("2025-06-15T14:04:00Z"))
                .unwrap()
                .iter()
                .all(|hit| !expected.iter().any(|target| target.kind == hit.kind))
        );
    }
}

#[test]
fn excludes_a_short_shadow_a_zero_body_and_an_incomplete_trend() {
    let mut bars = parse_csv(SOURCE).unwrap();
    let calendar = parse_sessions(CALENDAR).unwrap();
    let cutoff = utc("2025-06-09T14:04:00Z");
    bars[3].low += 1;
    assert!(replay_long_shadow_patterns(&calendar, 60, &bars, cutoff)
        .unwrap()
        .is_empty());
    bars[3].open = bars[3].close;
    assert!(replay_long_shadow_patterns(&calendar, 60, &bars, cutoff)
        .unwrap()
        .is_empty());
    let bars = parse_csv(SOURCE).unwrap();
    assert!(
        replay_long_shadow_patterns(&calendar, 60, &bars[1..4], cutoff)
            .unwrap()
            .is_empty()
    );
}
