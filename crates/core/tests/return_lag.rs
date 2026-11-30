use marketweft_core::{observed_return_lag, parse_csv, MAX_BARS, MAX_TICKS};

#[test]
fn prior_and_later_returns_keep_exact_utc_source_pairs_after_rewind() {
    let bars = parse_csv(include_str!("fixtures/synthetic-return-distribution.csv")).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| (bar.time, Some(bar.close))).collect();
    let early = observed_return_lag(1, &closes[..5]).unwrap();
    let late = observed_return_lag(1, &closes).unwrap();
    assert_eq!((early.points.len(), early.unavailable), (3, 0));
    assert_eq!((late.points.len(), late.unavailable), (6, 3));
    assert_eq!(late.points[..3], early.points);
    assert_eq!(observed_return_lag(1, &closes[..5]).unwrap(), early);
    let point = late.points[3];
    assert_eq!(
        (point.earlier.percent, point.later.percent),
        (-3_921_569, 2_040_816)
    );
    assert_eq!(
        (
            point.earlier.prior_at,
            point.earlier.at,
            point.later.prior_at,
            point.later.at
        ),
        (bars[6].time, bars[7].time, bars[7].time, bars[8].time)
    );
    assert_eq!(
        (
            point.earlier.prior_close,
            point.earlier.close,
            point.later.prior_close,
            point.later.close
        ),
        (102_000_000, 98_000_000, 98_000_000, 100_000_000)
    );
    let longer = observed_return_lag(2, &closes).unwrap();
    assert_eq!((longer.points.len(), longer.unavailable), (4, 4));
    assert_eq!(
        (
            longer.points[0].earlier.percent,
            longer.points[0].later.percent
        ),
        (-1_000_000, 1_010_101)
    );
}

#[test]
fn missing_returns_break_every_crossing_window_and_flat_returns_are_genuine_zero() {
    let closes = [
        (1, Some(100)),
        (2, Some(100)),
        (3, Some(100)),
        (4, None),
        (5, Some(100)),
        (6, Some(100)),
        (7, Some(100)),
    ];
    let adjacent = observed_return_lag(1, &closes).unwrap();
    assert_eq!((adjacent.points.len(), adjacent.unavailable), (2, 3));
    assert!(adjacent
        .points
        .iter()
        .all(|point| point.earlier.percent == 0 && point.later.percent == 0));
    let farther = observed_return_lag(2, &closes).unwrap();
    assert_eq!((farther.points.len(), farther.unavailable), (0, 4));
    assert_eq!(observed_return_lag(1, &[]).unwrap().unavailable, 0);
    assert!(observed_return_lag(0, &closes).is_err());
    assert!(observed_return_lag(33, &closes).is_err());
    assert!(observed_return_lag(1, &[(0, Some(1)), (0, None)]).is_err());
    assert!(observed_return_lag(1, &[(0, Some(MAX_TICKS + 1))]).is_err());
}

#[test]
fn caps_the_window_and_preserves_wide_signed_exact_returns() {
    let closes = [(1, Some(1)), (2, Some(MAX_TICKS)), (3, Some(1))];
    let pair = observed_return_lag(1, &closes).unwrap().points[0];
    assert_eq!(
        pair.earlier.percent,
        i128::from(MAX_TICKS - 1) * 100_000_000
    );
    assert_eq!(pair.later.percent, -100_000_000);
    let mut dense: Vec<_> = (0..MAX_BARS)
        .map(|index| (index as i64, Some(10)))
        .collect();
    let report = observed_return_lag(32, &dense).unwrap();
    assert_eq!((report.points.len(), report.unavailable), (99_967, 0));
    dense.push((MAX_BARS as i64, Some(10)));
    assert!(observed_return_lag(32, &dense).is_err());
}
