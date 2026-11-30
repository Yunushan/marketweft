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

#[test]
fn native_scan_preserves_context_open_times_and_an_exact_shortened_close() {
    use marketweft_core::research::candle_pattern_request;
    use std::io::Write;
    use std::process::{Command, Stdio};

    let request = |selection, known| {
        format!(
            "marketweft-candle-patterns\t1\t{selection}\t60\t{known}\t{}\n{CALENDAR}{SOURCE}",
            CALENDAR.len()
        )
    };
    let before = request("long-shadow", "2025-06-12T14:03:39Z");
    let through = request("long-shadow", "2025-06-12T14:03:40Z");
    let early = candle_pattern_request(before.as_bytes()).unwrap();
    let late = candle_pattern_request(through.as_bytes()).unwrap();
    assert!(early.starts_with("marketweft-candle-patterns\t1\t3\n"));
    assert!(late.starts_with("marketweft-candle-patterns\t1\t4\n"));
    assert_eq!(
        early.lines().skip(2).collect::<Vec<_>>(),
        late.lines().skip(2).take(3).collect::<Vec<_>>()
    );
    assert_eq!(
        late.lines().last().unwrap(),
        format!(
            "C\tshooting-star\t15\t12\t{}\t{}\t{}",
            utc("2025-06-12T14:03:00Z"),
            utc("2025-06-12T14:00:00Z"),
            utc("2025-06-12T14:03:40Z")
        )
    );
    let sessions = include_str!("fixtures/synthetic-candle-pattern-sessions.csv");
    for (selection, source, name) in [
        (
            "classic",
            include_str!("fixtures/synthetic-candle-patterns.csv"),
            "doji",
        ),
        (
            "range",
            include_str!("fixtures/synthetic-inside-outside.csv"),
            "inside-bar",
        ),
    ] {
        let input = format!(
            "marketweft-candle-patterns\t1\t{selection}\t60\t2026-01-12T14:06:00Z\t{}\n{sessions}{source}",
            sessions.len(),
        );
        let result = candle_pattern_request(input.as_bytes()).unwrap();
        assert!(result.contains(&format!("C\t{name}\t")));
        assert!(!result.contains("shooting-star"));
    }
    assert!(
        candle_pattern_request(request("anything", "2025-06-12T14:03:40Z").as_bytes()).is_err()
    );

    let mut process = Command::new(env!("CARGO_BIN_EXE_marketweft-research"))
        .arg("candle-patterns")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(through.as_bytes())
        .unwrap();
    let output = process.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, late.as_bytes());
}
