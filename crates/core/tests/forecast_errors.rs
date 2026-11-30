use marketweft_core::{
    parse_csv, rolling_close_forecast_errors, CloseForecastErrors, MAX_BARS, MAX_TICKS,
};

#[test]
fn fitted_residual_prior_forecast_and_mean_error_match_exact_rationals() {
    let bars = parse_csv(include_str!("fixtures/synthetic-forecast-errors.csv")).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| bar.close).collect();
    // Independent rational least squares on observation indexes with rounding at publication.
    let expected = [
        [None, None, None],
        [None, None, None],
        [Some(166667), None, None],
        [Some(-1000000), Some(-5333335), None],
        [Some(666667), Some(0), None],
        [Some(0), Some(2666667), Some(2666667)],
        [Some(333333), Some(2000000), Some(1555556)],
        [Some(-166667), Some(333333), Some(1666667)],
        [Some(-500000), Some(-3666667), Some(2000000)],
        [Some(166667), Some(-1000000), Some(1666667)],
        [Some(1000000), Some(6666667), Some(3777778)],
        [Some(-1500000), Some(-5000001), Some(4222223)],
        [Some(833334), Some(-999999), Some(4222222)],
        [Some(0), Some(3333334), Some(3111111)],
        [Some(0), Some(-1), Some(1444444)],
        [Some(0), Some(0), Some(1111111)],
    ];
    let results = rolling_close_forecast_errors(3, &closes).unwrap();
    assert_eq!(
        results,
        expected.map(
            |[fitted_residual_ticks, forecast_error_ticks, mean_absolute_error_ticks]| {
                CloseForecastErrors {
                    fitted_residual_ticks,
                    forecast_error_ticks,
                    mean_absolute_error_ticks,
                }
            }
        )
    );
    for end in 0..=closes.len() {
        assert_eq!(
            rolling_close_forecast_errors(3, &closes[..end]).unwrap(),
            results[..end]
        );
    }
    // Averaging the published (rounded) absolute errors at the last bar would give 1,111,112.
    assert_eq!(results[15].mean_absolute_error_ticks, Some(1_111_111));
}

#[test]
fn maximum_history_keeps_large_errors_and_zero_distinct_from_warmup() {
    let alternating: Vec<_> = (0..MAX_BARS)
        .map(|index| {
            if index % 2 == 0 {
                -MAX_TICKS
            } else {
                MAX_TICKS
            }
        })
        .collect();
    let window = MAX_BARS / 2;
    let values = rolling_close_forecast_errors(window, &alternating).unwrap();
    assert_eq!(values[MAX_BARS - 2].mean_absolute_error_ticks, None);
    assert_eq!(
        values[MAX_BARS - 1],
        CloseForecastErrors {
            fitted_residual_ticks: Some(1999880002399952),
            forecast_error_ticks: Some(2000120002400048),
            mean_absolute_error_ticks: Some(2000120002400048),
        }
    );
    let flat = rolling_close_forecast_errors(2, &[-MAX_TICKS; 4]).unwrap();
    assert_eq!(flat[0], CloseForecastErrors::default());
    assert_eq!(flat[2].forecast_error_ticks, Some(0));
    assert_eq!(flat[2].mean_absolute_error_ticks, None);
    assert_eq!(flat[3].mean_absolute_error_ticks, Some(0));
    assert!(rolling_close_forecast_errors(1, &[]).is_err());
    assert!(rolling_close_forecast_errors(3, &[MAX_TICKS + 1]).is_err());
}
