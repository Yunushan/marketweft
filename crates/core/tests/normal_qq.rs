use marketweft_core::{observed_normal_qq, parse_csv, MAX_BARS, MAX_TICKS};

#[test]
fn known_prefixes_preserve_exact_price_evidence_and_rounded_quantiles() {
    let bars = parse_csv(include_str!("fixtures/synthetic-return-distribution.csv")).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| (bar.time, Some(bar.close))).collect();
    let early = observed_normal_qq(&closes[..5]).unwrap();
    let late = observed_normal_qq(&closes).unwrap();
    assert_eq!(
        (early.points.len(), early.unavailable, early.unchanged),
        (4, 0, 1)
    );
    assert_eq!(
        (late.points.len(), late.unavailable, late.unchanged),
        (8, 2, 1)
    );
    assert_eq!(
        early
            .points
            .iter()
            .map(|point| point.quantile)
            .collect::<Vec<_>>(),
        [-998_149, -291_191, 291_191, 998_149]
    );
    assert_eq!(
        late.points
            .iter()
            .map(|point| point.quantile)
            .collect::<Vec<_>>(),
        [-1_385_198, -837_572, -465_794, -150_393, 150_393, 465_794, 837_572, 1_385_198]
    );
    assert_eq!(
        (late.points[0].prior_at, late.points[0].at),
        (bars[6].time, bars[7].time)
    );
    assert_eq!(
        (late.points[0].prior_close, late.points[0].close),
        (102_000_000, 98_000_000)
    );
    assert_eq!(late.points[0].percent, -3_921_569);
    assert_eq!(late.points[2].percent, -2);
    assert_eq!(late.points[3].at, bars[2].time);
    assert_eq!(late.points[4].percent, 1);
    assert_eq!(observed_normal_qq(&closes[..5]).unwrap(), early);
}

#[test]
fn orders_exact_return_ratios_before_rounding_and_ties_by_utc() {
    let closes = [
        (1, Some(MAX_TICKS)),
        (2, Some(MAX_TICKS)),
        (3, Some(MAX_TICKS - 1)),
        (4, Some(MAX_TICKS)),
        (5, None),
        (6, Some(MAX_TICKS)),
        (7, Some(MAX_TICKS)),
        (8, None),
        (9, Some(1)),
        (10, Some(MAX_TICKS)),
    ];
    let report = observed_normal_qq(&closes).unwrap();
    assert_eq!((report.unavailable, report.unchanged), (4, 2));
    assert_eq!(
        report
            .points
            .iter()
            .map(|point| point.at)
            .collect::<Vec<_>>(),
        [3, 2, 7, 4, 10]
    );
    assert!(report.points[..4].iter().all(|point| point.percent == 0));
    assert_eq!(
        report.points[4].percent,
        i128::from(MAX_TICKS - 1) * 100_000_000
    );
    assert_eq!(report.points[2].quantile, 0);
}

#[test]
fn bounds_history_and_finite_endpoints_for_the_largest_sample() {
    assert!(observed_normal_qq(&[]).unwrap().points.is_empty());
    assert!(observed_normal_qq(&[(1, Some(1)), (1, Some(1))]).is_err());
    assert!(observed_normal_qq(&[(1, Some(-MAX_TICKS - 1))]).is_err());
    let one = observed_normal_qq(&[(1, Some(4)), (2, Some(3))]).unwrap();
    assert_eq!(
        (one.points[0].quantile, one.points[0].percent),
        (0, -25_000_000)
    );
    let two = observed_normal_qq(&[(1, Some(4)), (2, Some(3)), (3, Some(3))]).unwrap();
    assert_eq!(
        (two.points[0].quantile, two.points[1].quantile),
        (-544_952, 544_952)
    );
    let mut history: Vec<_> = (0..MAX_BARS).map(|index| (index as i64, Some(1))).collect();
    let report = observed_normal_qq(&history).unwrap();
    assert_eq!((report.points.len(), report.unchanged), (99_999, 99_999));
    assert_eq!(report.points[0].quantile, -4_346_019);
    assert_eq!(report.points[1].quantile, -4_147_243);
    assert_eq!(report.points[49_999].quantile, 0);
    assert_eq!(report.points[99_998].quantile, 4_346_019);
    history.push((MAX_BARS as i64, Some(1)));
    assert!(observed_normal_qq(&history).is_err());
}
