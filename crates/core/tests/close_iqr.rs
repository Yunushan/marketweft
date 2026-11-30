use marketweft_core::{parse_csv, rolling_close_interquartile_range, MAX_BARS, MAX_TICKS};

#[test]
fn rolling_iqr_preserves_signed_quartile_evidence_and_warmup() {
    let closes: Vec<_> = parse_csv(include_str!("fixtures/synthetic-close-mad.csv"))
        .unwrap()
        .into_iter()
        .map(|bar| bar.close)
        .collect();
    let exact = [
        None,
        None,
        None,
        Some(27_750_000),
        Some(25_750_000),
        Some(25_250_000),
        Some(0),
        Some(750_000),
        Some(3_750_000),
        Some(4_500_000),
        Some(6_250_000),
    ];
    assert_eq!(
        rolling_close_interquartile_range(4, &closes).unwrap(),
        exact
    );
    for count in 0..=closes.len() {
        assert_eq!(
            rolling_close_interquartile_range(4, &closes[..count]).unwrap(),
            exact[..count]
        );
    }
    assert_eq!(
        rolling_close_interquartile_range(5, &closes)
            .unwrap()
            .last(),
        Some(&Some(6_000_000))
    );
    assert_eq!(
        rolling_close_interquartile_range(1, &closes).unwrap(),
        vec![Some(0); closes.len()]
    );
    assert!(rolling_close_interquartile_range(0, &closes).is_err());
}

#[test]
fn rolling_iqr_subtracts_unrounded_quartiles_and_matches_sorted_windows() {
    assert_eq!(
        rolling_close_interquartile_range(4, &[-3, -2, 0, 1]).unwrap()[3],
        Some(3)
    );
    assert_eq!(
        rolling_close_interquartile_range(2, &[-MAX_TICKS, MAX_TICKS]).unwrap()[1],
        Some(MAX_TICKS)
    );
    let closes: Vec<_> = (0..87_i64)
        .map(|n| (31 * n * n + 17 * n + 11) % 103 - 51)
        .collect();
    for period in 1..=closes.len() {
        let values = rolling_close_interquartile_range(period, &closes).unwrap();
        for (start, window) in closes.windows(period).enumerate() {
            let mut sorted = window.to_vec();
            sorted.sort_unstable();
            let scaled = |numerator: usize| {
                let rank = numerator * (period - 1);
                let remainder = (rank % 4) as i64;
                let index = rank / 4;
                sorted[index] * (4 - remainder)
                    + sorted.get(index + 1).copied().unwrap_or(0) * remainder
            };
            let expected = (scaled(3) - scaled(1) + 2) / 4;
            assert_eq!(
                values[start + period - 1],
                Some(expected),
                "period {period}, start {start}"
            );
        }
    }
    let wide: Vec<_> = (0..MAX_BARS as i64).collect();
    let values = rolling_close_interquartile_range(MAX_BARS, &wide).unwrap();
    assert_eq!(values[MAX_BARS - 2..], [None, Some(50_000)]);
}
