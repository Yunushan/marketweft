use marketweft_core::{observed_return_distribution, parse_csv, MAX_BARS, MAX_TICKS};

const SAMPLE: &str = include_str!("fixtures/synthetic-return-distribution.csv");

#[test]
fn exact_boundaries_signed_bins_missing_pairs_and_prefixes() {
    let bars = parse_csv(SAMPLE).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| (bar.time, Some(bar.close))).collect();
    let early = observed_return_distribution(100, &closes[..5]).unwrap();
    assert_eq!((early.pairs, early.unavailable, early.unchanged), (4, 0, 1));
    assert_eq!(
        early
            .bins
            .iter()
            .map(|bin| (bin.lower, bin.upper, bin.count))
            .collect::<Vec<_>>(),
        [
            (-1_000_000, 0, 1),
            (0, 1_000_000, 1),
            (1_000_000, 2_000_000, 2)
        ]
    );
    assert_eq!(
        (early.bins[2].first_at, early.bins[2].last_at),
        (closes[3].0, closes[4].0)
    );
    let late = observed_return_distribution(100, &closes).unwrap();
    assert_eq!((late.pairs, late.unavailable, late.unchanged), (8, 2, 1));
    assert_eq!(
        late.bins
            .iter()
            .map(|bin| (bin.lower, bin.count))
            .collect::<Vec<_>>(),
        [
            (-4_000_000, 1),
            (-1_000_000, 2),
            (0, 2),
            (1_000_000, 2),
            (2_000_000, 1)
        ]
    );
    assert_eq!(
        observed_return_distribution(100, &closes[..5]).unwrap(),
        early
    );
    assert_eq!(late.bins[0].first_at, closes[7].0);
}

#[test]
fn small_negative_and_wide_ratio_never_round_into_other_bins() {
    let closes = [
        (1, Some(MAX_TICKS)),
        (2, Some(MAX_TICKS - 1)),
        (3, None),
        (4, Some(1)),
        (5, Some(MAX_TICKS)),
    ];
    let wide = observed_return_distribution(1, &closes).unwrap();
    assert_eq!((wide.pairs, wide.unavailable, wide.unchanged), (2, 2, 0));
    assert_eq!((wide.bins[0].lower, wide.bins[0].upper), (-10_000, 0));
    assert_eq!(wide.bins[1].lower, i128::from(MAX_TICKS - 1) * 100_000_000);
    assert!(wide.bins[1].upper > i128::from(i64::MAX));
    assert!(observed_return_distribution(0, &closes).is_err());
    assert!(observed_return_distribution(10_001, &closes).is_err());
    assert!(observed_return_distribution(100, &[(1, Some(MAX_TICKS + 1))]).is_err());
    assert!(observed_return_distribution(100, &[(1, None), (1, None)]).is_err());
    assert_eq!(observed_return_distribution(100, &[]).unwrap().pairs, 0);
    let history: Vec<_> = (0..MAX_BARS).map(|i| (i as i64, Some(1))).collect();
    let flat = observed_return_distribution(100, &history).unwrap();
    assert_eq!(
        (flat.pairs, flat.unchanged, flat.bins[0].count),
        (99_999, 99_999, 99_999)
    );
}
