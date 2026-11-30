use marketweft_core::{parse_csv, rolling_close_median_absolute_deviation, MAX_BARS, MAX_TICKS};

#[test]
fn rolling_mad_preserves_warmup_ties_and_half_ticks() {
    let closes: Vec<_> = parse_csv(include_str!("fixtures/synthetic-close-mad.csv"))
        .unwrap()
        .into_iter()
        .map(|bar| bar.close)
        .collect();
    assert_eq!(
        rolling_close_median_absolute_deviation(3, &closes).unwrap(),
        [
            None,
            None,
            Some(2_000_000),
            Some(2_000_000),
            Some(0),
            Some(0),
            Some(0),
            Some(0),
            Some(3_000_000),
            Some(3_000_000),
            Some(3_000_001),
        ]
    );
    let even = [
        None,
        None,
        None,
        Some(2_000_000),
        Some(1_000_000),
        Some(0),
        Some(0),
        Some(0),
        Some(1_500_000),
        Some(3_000_000),
        Some(3_000_001),
    ];
    assert_eq!(
        rolling_close_median_absolute_deviation(4, &closes).unwrap(),
        even
    );
    for count in 0..=closes.len() {
        assert_eq!(
            rolling_close_median_absolute_deviation(4, &closes[..count]).unwrap(),
            even[..count]
        );
    }
    assert_eq!(
        rolling_close_median_absolute_deviation(2, &[-MAX_TICKS, MAX_TICKS]).unwrap(),
        [None, Some(MAX_TICKS)]
    );
    assert!(rolling_close_median_absolute_deviation(0, &closes).is_err());
}

#[test]
fn rolling_mad_agrees_with_sorted_distances_across_windows() {
    let mut state = 41_i64;
    let closes: Vec<_> = (0..257)
        .map(|index| {
            state = (state * 16_807) % 2_147_483_647;
            if index % 9 == 0 {
                0
            } else {
                state % 21 - 10
            }
        })
        .collect();
    for period in 1..70 {
        let computed = rolling_close_median_absolute_deviation(period, &closes).unwrap();
        let low = (period - 1) / 2;
        let high = period / 2;
        for (start, window) in closes.windows(period).enumerate() {
            let mut values = window.to_vec();
            values.sort_unstable();
            let center = values[low] + values[high];
            for value in &mut values {
                *value = (2 * *value - center).abs();
            }
            values.sort_unstable();
            let expected = (values[low] + values[high] + 2) / 4;
            assert_eq!(
                computed[start + period - 1],
                Some(expected),
                "period {period}, start {start}"
            );
        }
    }
}

#[test]
fn rolling_mad_handles_large_sliding_histories() {
    let closes: Vec<_> = (0..MAX_BARS as i64).collect();
    let period = MAX_BARS / 2;
    let values = rolling_close_median_absolute_deviation(period, &closes).unwrap();
    assert!(values[..period - 1].iter().all(Option::is_none));
    assert!(values[period - 1..]
        .iter()
        .all(|value| *value == Some(12_500)));
}
