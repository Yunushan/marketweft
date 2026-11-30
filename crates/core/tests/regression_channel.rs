use marketweft_core::{
    least_squares_moving_average, parse_csv, raff_regression_channel, regression_channel,
    rolling_close_regression, theil_sen_regression, Bar, CloseRegressionValues, RegressionChannel,
    MAX_BARS, MAX_TICKS, SCALE,
};

fn bar(time: i64, price: i64) -> Bar {
    Bar {
        time,
        open: price,
        high: price,
        low: price,
        close: price,
        volume: 0,
    }
}

#[test]
fn least_squares_average_fits_the_last_observation_at_each_prefix() {
    let bars = parse_csv(include_str!("fixtures/synthetic-rolling-regression.csv")).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| bar.close).collect();
    let expected = [
        None,
        None,
        Some(0),
        Some(333_333),
        Some(0),
        Some(-1_666_667),
        Some(-4_000_000),
        Some(-3_500_000),
    ];
    for end in 0..=closes.len() {
        assert_eq!(
            least_squares_moving_average(3, &closes[..end]).unwrap(),
            expected[..end]
        );
    }
    assert_eq!(
        least_squares_moving_average(4, &closes).unwrap()[7],
        Some(-3_900_000)
    );
    assert_eq!(
        least_squares_moving_average(2, &closes).unwrap()[7],
        Some(closes[7])
    );
    assert_eq!(
        least_squares_moving_average(3, &[-3, 0, 0]).unwrap()[2],
        Some(1)
    );
    assert_eq!(
        least_squares_moving_average(3, &[3, 0, 0]).unwrap()[2],
        Some(-1)
    );
    assert_eq!(
        least_squares_moving_average(3, &[-MAX_TICKS, MAX_TICKS, MAX_TICKS]).unwrap()[2],
        Some(2_666_666_666_666_667)
    );
    assert_eq!(
        least_squares_moving_average(MAX_BARS, &vec![-MAX_TICKS; MAX_BARS]).unwrap()[MAX_BARS - 1],
        Some(-MAX_TICKS)
    );
    assert!(least_squares_moving_average(1, &closes).is_err());
}

#[test]
fn rolling_regression_preserves_prefixes_signs_and_one_rounding_per_output() {
    let bars = parse_csv(include_str!("fixtures/synthetic-rolling-regression.csv")).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| bar.close).collect();
    let value = |slope_ticks, forecast_ticks| {
        Some(CloseRegressionValues {
            slope_ticks,
            forecast_ticks,
        })
    };
    let expected = [
        None,
        None,
        value(2_000_000, 2_000_000),
        value(1_000_000, 1_333_333),
        value(0, 0),
        value(-1_000_000, -2_666_667),
        value(-2_000_000, -6_000_000),
        value(-500_000, -4_000_000),
    ];
    for end in 0..=closes.len() {
        assert_eq!(
            rolling_close_regression(3, &closes[..end]).unwrap(),
            expected[..end]
        );
    }
    assert_eq!(
        rolling_close_regression(3, &[0, 0, 1]).unwrap()[2],
        value(1, 1)
    );
    assert_eq!(
        rolling_close_regression(3, &[0, 0, -1]).unwrap()[2],
        value(-1, -1)
    );
    assert_eq!(
        rolling_close_regression(2, &[-MAX_TICKS, MAX_TICKS]).unwrap()[1],
        value(2 * MAX_TICKS, 3 * MAX_TICKS)
    );
    assert_eq!(
        rolling_close_regression(MAX_BARS, &vec![-MAX_TICKS; MAX_BARS])
            .unwrap()
            .last(),
        Some(&value(0, -MAX_TICKS))
    );
    assert!(rolling_close_regression(1, &closes).is_err());
    assert!(rolling_close_regression(3, &[MAX_TICKS + 1]).is_err());
}

#[test]
fn fits_only_the_two_exact_anchors_and_uses_observation_order_across_gaps() {
    let rows = [
        bar(0, 900 * SCALE),
        bar(60, SCALE),
        bar(180, 3 * SCALE),
        bar(240, 2 * SCALE),
        bar(480, 6 * SCALE),
        bar(600, -300 * SCALE),
    ];
    let expected = Some(RegressionChannel {
        observations: 4,
        start_ticks: 900_000,
        end_ticks: 5_100_000,
        residual_ticks: 1_700_000,
    });
    for prefix in 0..=rows.len() {
        assert_eq!(
            regression_channel(60, 480, &rows[..prefix]).unwrap(),
            if prefix < 5 { None } else { expected }
        );
    }
    assert_eq!(regression_channel(61, 480, &rows).unwrap(), None);
    assert!(regression_channel(480, 60, &rows).is_err());
    assert!(regression_channel(60, 480, &[rows[0], rows[0]]).is_err());
}

#[test]
fn flat_half_tick_and_largest_windows_keep_a_containing_residual_envelope() {
    let flat = [bar(0, -2), bar(60, -2), bar(120, -2)];
    assert_eq!(
        regression_channel(0, 120, &flat).unwrap(),
        Some(RegressionChannel {
            observations: 3,
            start_ticks: -2,
            end_ticks: -2,
            residual_ticks: 0,
        })
    );
    let fractional = [bar(0, 0), bar(60, 0), bar(120, 1)];
    assert_eq!(
        regression_channel(0, 120, &fractional)
            .unwrap()
            .unwrap()
            .residual_ticks,
        1
    );
    let heavy: Vec<_> = (0..MAX_BARS)
        .map(|index| {
            let close = if index < MAX_BARS / 2 {
                -MAX_TICKS
            } else {
                MAX_TICKS
            };
            bar(index as i64 * 60, close)
        })
        .collect();
    let fit = regression_channel(0, heavy.last().unwrap().time, &heavy)
        .unwrap()
        .unwrap();
    assert_eq!(fit.observations, MAX_BARS);
    let span = MAX_BARS as i128 - 1;
    for (index, row) in heavy.iter().enumerate() {
        let i = index as i128;
        let fit_numerator =
            (span - i) * i128::from(fit.start_ticks) + i * i128::from(fit.end_ticks);
        assert!(
            (i128::from(row.close) * span - fit_numerator).abs()
                <= i128::from(fit.residual_ticks) * span
        );
    }
}

#[test]
fn raff_fits_closes_and_sets_width_from_the_furthest_observed_high_or_low() {
    let bars = parse_csv(include_str!("fixtures/synthetic-raff-regression.csv")).unwrap();
    let start = bars[0].time;
    let early = bars[2].time;
    let end = bars[4].time;
    let full = RegressionChannel {
        observations: 5,
        start_ticks: 2 * SCALE,
        end_ticks: 10 * SCALE,
        residual_ticks: 13 * SCALE,
    };
    assert_eq!(
        raff_regression_channel(start, end, &bars).unwrap(),
        Some(full)
    );
    assert_eq!(
        raff_regression_channel(start, end, &bars[..5]).unwrap(),
        Some(full)
    );
    assert_eq!(
        regression_channel(start, end, &bars).unwrap(),
        Some(RegressionChannel {
            residual_ticks: 0,
            ..full
        })
    );
    assert_eq!(
        raff_regression_channel(start, early, &bars).unwrap(),
        Some(RegressionChannel {
            observations: 3,
            start_ticks: 2 * SCALE,
            end_ticks: 6 * SCALE,
            residual_ticks: 8 * SCALE,
        })
    );
    assert!(raff_regression_channel(start, end, &bars[..4])
        .unwrap()
        .is_none());
    assert!(raff_regression_channel(start, early + 1, &bars)
        .unwrap()
        .is_none());
    assert!(raff_regression_channel(end, start, &bars).is_err());
}

#[test]
fn theil_sen_preserves_exact_signed_medians_around_an_outlier() {
    let bars = parse_csv(include_str!("fixtures/synthetic-theil-sen-regression.csv")).unwrap();
    let start = bars[0].time;
    let full = RegressionChannel {
        observations: 7,
        start_ticks: -5 * SCALE,
        end_ticks: 9_400_000,
        residual_ticks: 600_000,
    };
    assert_eq!(
        theil_sen_regression(start, bars[6].time, &bars).unwrap(),
        Some(full)
    );
    assert_eq!(
        theil_sen_regression(start, bars[6].time, &bars[..7]).unwrap(),
        Some(full)
    );
    assert_eq!(
        theil_sen_regression(start, bars[4].time, &bars).unwrap(),
        Some(RegressionChannel {
            observations: 5,
            start_ticks: -4_500_000,
            end_ticks: 4 * SCALE,
            residual_ticks: 500_000,
        })
    );
    assert!(theil_sen_regression(start, bars[6].time, &bars[..6])
        .unwrap()
        .is_none());
    assert!(theil_sen_regression(start, bars[4].time + 1, &bars)
        .unwrap()
        .is_none());
    assert!(theil_sen_regression(start, start, &bars).is_err());
}

#[test]
fn theil_sen_rounds_only_after_the_exact_medians_and_bounds_pair_count() {
    let closes = [-6, -4, 100, 0, 3];
    let samples: Vec<_> = closes
        .iter()
        .enumerate()
        .map(|(index, &close)| Bar {
            time: index as i64 + 1,
            open: close,
            high: close,
            low: close,
            close,
            volume: 0,
        })
        .collect();
    assert_eq!(
        theil_sen_regression(1, 5, &samples).unwrap(),
        Some(RegressionChannel {
            observations: 5,
            start_ticks: -6,
            end_ticks: 3,
            residual_ticks: 0,
        })
    );
    let limit: Vec<_> = (1..=513).map(|time| Bar { time, ..samples[0] }).collect();
    assert_eq!(
        theil_sen_regression(1, 512, &limit).unwrap(),
        Some(RegressionChannel {
            observations: 512,
            start_ticks: -6,
            end_ticks: -6,
            residual_ticks: 0,
        })
    );
    assert!(theil_sen_regression(1, 513, &limit)
        .unwrap_err()
        .contains("512 observed closes"));
}
