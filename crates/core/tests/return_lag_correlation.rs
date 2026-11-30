use marketweft_core::{observed_return_lag, observed_return_lag_correlation, parse_csv, MAX_BARS};

#[test]
fn signed_coefficients_match_the_pairs_at_each_cutoff() {
    let bars = parse_csv(include_str!("fixtures/synthetic-return-distribution.csv")).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| (bar.time, Some(bar.close))).collect();
    let early = observed_return_lag_correlation(4, &closes[..5]).unwrap();
    let late = observed_return_lag_correlation(4, &closes).unwrap();
    let summarize = |rows: &[marketweft_core::ReturnLagCorrelation]| {
        rows.iter()
            .map(|row| (row.pairs, row.unavailable, row.coefficient))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        summarize(&early),
        [
            (3, 0, Some(860_165)),
            (2, 0, Some(-1_000_000)),
            (1, 0, None),
            (0, 0, None)
        ]
    );
    assert_eq!(
        summarize(&late),
        [
            (6, 3, Some(-673_486)),
            (4, 4, Some(101_298)),
            (2, 5, Some(1_000_000)),
            (0, 6, None)
        ]
    );
    assert_eq!(
        observed_return_lag_correlation(4, &closes[..5]).unwrap(),
        early
    );
    for row in late {
        let matched = observed_return_lag(row.lag as usize, &closes).unwrap();
        assert_eq!(
            (row.pairs as usize, row.unavailable),
            (matched.points.len(), matched.unavailable)
        );
        assert_eq!(
            row.first_at,
            matched.points.first().map(|point| point.later.at)
        );
        assert_eq!(
            row.last_at,
            matched.points.last().map(|point| point.later.at)
        );
    }
}

#[test]
fn genuine_zero_differs_from_constant_and_unavailable_samples() {
    // Returns 100%, 0%, 100%, 200% yield centered covariance zero at lag 1.
    let closes = [
        (1, Some(1)),
        (2, Some(2)),
        (3, Some(2)),
        (4, Some(4)),
        (5, Some(12)),
    ];
    let zero = observed_return_lag_correlation(2, &closes).unwrap();
    assert_eq!(zero[0].coefficient, Some(0));
    let constant = observed_return_lag_correlation(
        1,
        &[(1, Some(1)), (2, Some(2)), (3, Some(4)), (4, Some(8))],
    )
    .unwrap();
    assert_eq!((constant[0].pairs, constant[0].coefficient), (2, None));
    let missing =
        observed_return_lag_correlation(1, &[(1, Some(1)), (2, None), (3, Some(4))]).unwrap();
    assert_eq!(
        (
            missing[0].unavailable,
            missing[0].first_at,
            missing[0].last_at
        ),
        (1, None, None)
    );
}

#[test]
fn limits_lag_and_history_without_filling_absent_observations() {
    assert!(observed_return_lag_correlation(33, &[]).is_err());
    assert!(observed_return_lag_correlation(0, &[]).is_err());
    assert_eq!(observed_return_lag_correlation(32, &[]).unwrap().len(), 32);
    assert!(observed_return_lag_correlation(1, &[(0, None), (0, Some(1))]).is_err());
    let dense: Vec<_> = (0..MAX_BARS).map(|index| (index as i64, Some(1))).collect();
    let rows = observed_return_lag_correlation(32, &dense).unwrap();
    assert_eq!((rows[0].pairs, rows[31].pairs), (99_998, 99_967));
    assert!(rows
        .iter()
        .all(|row| row.unavailable == 0 && row.coefficient.is_none()));
}
