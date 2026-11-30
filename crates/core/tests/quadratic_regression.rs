use marketweft_core::{parse_csv, quadratic_regression_channel, Bar, MAX_BARS, MAX_TICKS, SCALE};

#[test]
fn quadratic_channel_preserves_a_known_curve_and_exact_anchor_cutoffs() {
    let bars = parse_csv(include_str!("fixtures/synthetic-quadratic-regression.csv")).unwrap();
    let start = bars[0].time;
    let early = quadratic_regression_channel(start, bars[4].time, &bars)
        .unwrap()
        .unwrap();
    assert_eq!(
        early.fitted_ticks,
        [-1, -4, -5, -4, -1].map(|value| value * SCALE)
    );
    assert_eq!(early.residual_ticks, 0);
    let end = bars[6].time;
    let late = quadratic_regression_channel(start, end, &bars)
        .unwrap()
        .unwrap();
    assert_eq!(
        late.fitted_ticks,
        [71_429, -4_642_857, -6_285_714, -4_857_143, -357_143, 7_214_286, 17_857_143]
    );
    assert_eq!(late.residual_ticks, 3_214_286);
    assert_eq!(
        quadratic_regression_channel(start, end, &bars[..7]).unwrap(),
        Some(late)
    );
    assert!(quadratic_regression_channel(start, end, &bars[..6])
        .unwrap()
        .is_none());
    assert!(quadratic_regression_channel(start, bars[4].time + 1, &bars)
        .unwrap()
        .is_none());
    assert!(quadratic_regression_channel(start, bars[1].time, &bars).is_err());
}

#[test]
fn quadratic_channel_preserves_signed_rounding_and_largest_windows() {
    let bar_at = |time, close| Bar {
        time,
        open: close,
        high: close,
        low: close,
        close,
        volume: 0,
    };
    let tiny: Vec<_> = [0, 1, -2, 1]
        .into_iter()
        .enumerate()
        .map(|(i, close)| bar_at(i as i64 + 1, close))
        .collect();
    let fit = quadratic_regression_channel(1, 4, &tiny).unwrap().unwrap();
    assert_eq!(fit.fitted_ticks, [1, -1, -1, 1]);
    assert_eq!(fit.residual_ticks, 2);
    let size = MAX_BARS as i64;
    let bars: Vec<_> = (1..=size)
        .map(|i| {
            let centered = i - size / 2;
            bar_at(i, 20_000 * centered.pow(2) - 2_000_000_000_000)
        })
        .collect();
    let exact = quadratic_regression_channel(1, size, &bars)
        .unwrap()
        .unwrap();
    assert_eq!(exact.residual_ticks, 0);
    assert!(bars
        .iter()
        .zip(exact.fitted_ticks)
        .all(|(bar, ticks)| bar.close == ticks));
    let extremes: Vec<_> = (1..=size)
        .map(|i| {
            let close = if (i - size / 2).abs() < size / 4 {
                -MAX_TICKS
            } else {
                MAX_TICKS
            };
            bar_at(i, close)
        })
        .collect();
    let fitted = quadratic_regression_channel(1, size, &extremes)
        .unwrap()
        .unwrap();
    assert!(fitted.residual_ticks > 0);
    assert!(extremes
        .iter()
        .zip(&fitted.fitted_ticks)
        .all(|(bar, ticks)| (bar.close - ticks).abs() <= fitted.residual_ticks));
}
