use marketweft_core::{parse_csv, ulcer_index, MAX_BARS, MAX_TICKS};

const SAMPLE: &str = include_str!("fixtures/synthetic-ulcer-index.csv");

#[test]
fn keeps_each_drawdown_at_its_own_trailing_peak_and_restores_after_a_gap() {
    let bars = parse_csv(SAMPLE).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| bar.close).collect();
    let expected = [
        None,
        None,
        None,
        None,
        Some(13_209_300),
        None,
        None,
        None,
        None,
        None,
        Some(32_274_861),
        Some(32_274_861),
        Some(14_433_757),
        Some(0),
        Some(0),
    ];
    assert_eq!(ulcer_index(3, &closes).unwrap(), expected);
    for count in 0..=closes.len() {
        assert_eq!(ulcer_index(3, &closes[..count]).unwrap(), expected[..count]);
    }
    let two = ulcer_index(2, &closes).unwrap();
    assert_eq!(two[2], Some(10_570_165));
    assert_eq!(two[5..9], [None, None, None, Some(0)]);
    assert_eq!(two[9], Some(35_355_339));
    assert_eq!(
        ulcer_index(1, &[1, 0, -1, MAX_TICKS]).unwrap(),
        [Some(0), None, None, Some(0)]
    );
}

#[test]
fn handles_supported_extremes_and_full_history_without_rounding_or_range_overflow() {
    assert_eq!(
        ulcer_index(2, &[MAX_TICKS, 1, 1]).unwrap(),
        [None, None, Some(70_710_678)]
    );
    assert_eq!(
        ulcer_index(2, &[MAX_TICKS, MAX_TICKS - 10_000_000, MAX_TICKS]).unwrap()[2],
        Some(0)
    );
    let mut history = vec![MAX_TICKS; MAX_BARS];
    history[MAX_BARS - 1] = 1;
    let values = ulcer_index(MAX_BARS / 2, &history).unwrap();
    assert_eq!(values[MAX_BARS - 3..], [None, Some(0), Some(447_214)]);
    assert!(ulcer_index(0, &[1]).is_err());
    assert!(ulcer_index(MAX_BARS + 1, &[1]).is_err());
    assert!(ulcer_index(1, &[MAX_TICKS + 1]).is_err());
    assert!(ulcer_index(1, &[i64::MIN]).is_err());
}
