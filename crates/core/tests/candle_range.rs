use marketweft_core::{candle_ranges, parse_csv, Bar, CandleRange, MAX_TICKS};

#[test]
fn signed_components_match_each_observed_bar_without_a_prior_close() {
    let bars = parse_csv(include_str!(
        "fixtures/synthetic-candle-range-breakdown.csv"
    ))
    .unwrap();
    let values = candle_ranges(&bars).unwrap();
    let expected = [
        [2, 4, 1, 7],
        [2, -3, 1, 6],
        [1, 0, 1, 2],
        [0, 0, 0, 0],
        [1, -1, 1, 3],
        [1, 7, 1, 9],
    ];
    for (row, [lower, body, upper, total]) in values.iter().zip(expected) {
        assert_eq!(
            *row,
            CandleRange {
                lower_wick: lower * 1_000_000,
                body: body * 1_000_000,
                upper_wick: upper * 1_000_000,
                total: total * 1_000_000,
            }
        );
        assert_eq!(row.total, row.lower_wick + row.body.abs() + row.upper_wick);
    }
    for end in 0..=bars.len() {
        assert_eq!(candle_ranges(&bars[..end]).unwrap(), values[..end]);
    }
}

#[test]
fn extremes_are_exact_and_malformed_bars_are_rejected() {
    let bar = Bar {
        time: 0,
        open: MAX_TICKS,
        high: MAX_TICKS,
        low: -MAX_TICKS,
        close: -MAX_TICKS,
        volume: 0,
    };
    let values = candle_ranges(&[bar]).unwrap();
    assert_eq!(values[0].body, -2 * MAX_TICKS);
    assert_eq!(values[0].total, 2 * MAX_TICKS);
    assert!(candle_ranges(&[bar, bar]).is_err());
    assert!(candle_ranges(&[Bar { high: 0, ..bar }]).is_err());
}
