use marketweft_core::{ichimoku_midpoints, parse_csv, Bar, IchimokuMidpoints, MAX_BARS, MAX_TICKS};

#[test]
fn independently_warms_and_rounds_signed_midpoints_over_observed_prefixes() {
    let bars = parse_csv(include_str!("fixtures/synthetic-ichimoku-midpoints.csv")).unwrap();
    let expected = [
        (None, None),
        (Some(-4_000_000), None),
        (Some(-2_000_000), Some(-2_500_000)),
        (Some(500_000), Some(-500_001)),
        (Some(1_500_001), Some(500_001)),
        (Some(1), Some(1)),
        (Some(-2_000_001), Some(0)),
    ]
    .map(|(conversion, base)| IchimokuMidpoints { conversion, base });
    for count in 0..=bars.len() {
        assert_eq!(
            ichimoku_midpoints(2, 3, &bars[..count]).unwrap(),
            expected[..count]
        );
    }
    for (index, row) in ichimoku_midpoints(2, 3, &bars).unwrap().iter().enumerate() {
        for (period, actual) in [(2, row.conversion), (3, row.base)] {
            let channels = marketweft_core::donchian_channels(period, &bars[..=index]).unwrap();
            assert_eq!(actual, channels[index].map(|value| value.middle));
        }
    }
    let mut invalid = bars.clone();
    invalid[1].time = invalid[0].time;
    assert!(ichimoku_midpoints(2, 3, &invalid).is_err());
    assert!(ichimoku_midpoints(0, 3, &bars).is_err());
    assert!(ichimoku_midpoints(3, 3, &bars).is_err());
    assert!(ichimoku_midpoints(2, MAX_BARS + 1, &bars).is_err());
}

#[test]
fn preserves_wide_prices_at_the_largest_supported_window() {
    let bars: Vec<_> = (0..MAX_BARS)
        .map(|time| Bar {
            time: time as i64,
            open: MAX_TICKS,
            high: MAX_TICKS,
            low: MAX_TICKS - 1,
            close: MAX_TICKS,
            volume: 0,
        })
        .collect();
    let result = ichimoku_midpoints(1, MAX_BARS, &bars).unwrap();
    assert_eq!(
        result[0],
        IchimokuMidpoints {
            conversion: Some(MAX_TICKS),
            base: None
        }
    );
    assert_eq!(
        result[MAX_BARS - 1],
        IchimokuMidpoints {
            conversion: Some(MAX_TICKS),
            base: Some(MAX_TICKS)
        }
    );
}
