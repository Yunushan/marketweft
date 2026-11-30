use marketweft_core::{
    rolling_close_regression_diagnostics, CloseRegressionDiagnostics, MAX_BARS, MAX_TICKS, SCALE,
};

fn result(r_squared: Option<i64>, residual: Option<i64>) -> CloseRegressionDiagnostics {
    CloseRegressionDiagnostics {
        r_squared_percent_micros: r_squared,
        residual_standard_deviation_ticks: residual,
    }
}

#[test]
fn exact_signed_windows_distinguish_flat_zero_slope_and_perfect_fit() {
    let closes = [-3, -3, -3, -1, -5, -1, 2, 5].map(|close| close * SCALE);
    let rows = rolling_close_regression_diagnostics(3, &closes).unwrap();
    assert_eq!(
        rows,
        [
            result(None, None),
            result(None, None),
            result(None, Some(0)),
            result(Some(75_000_000), Some(816_497)),
            result(Some(25_000_000), Some(2_449_490)),
            result(Some(0), Some(3_265_986)),
            result(Some(99_324_324), Some(408_248)),
            result(Some(100_000_000), Some(0)),
        ]
    );
    assert_eq!(
        rolling_close_regression_diagnostics(3, &closes[..5]).unwrap(),
        rows[..5]
    );
    assert_eq!(
        rolling_close_regression_diagnostics(2, &closes[..4]).unwrap(),
        [
            result(None, None),
            result(None, None),
            result(None, None),
            result(Some(100_000_000), None)
        ]
    );
}

#[test]
fn exact_moments_preserve_near_flat_prices_at_the_supported_bound() {
    let closes = [MAX_TICKS, MAX_TICKS - 1, MAX_TICKS - 2, MAX_TICKS - 1];
    let rows = rolling_close_regression_diagnostics(3, &closes).unwrap();
    assert_eq!(rows[2], result(Some(100_000_000), Some(0)));
    assert_eq!(rows[3], result(Some(0), Some(1)));
    assert!(rolling_close_regression_diagnostics(1, &closes).is_err());
    assert!(rolling_close_regression_diagnostics(3, &[i64::MIN]).is_err());
    assert_eq!(
        rolling_close_regression_diagnostics(5, &closes).unwrap(),
        [result(None, None); 4]
    );
}

#[test]
fn computes_the_exact_maximum_window_with_signed_extreme_ticks() {
    let closes: Vec<_> = (0..MAX_BARS)
        .map(|index| {
            if index % 2 == 0 {
                MAX_TICKS
            } else {
                -MAX_TICKS
            }
        })
        .collect();
    let rows = rolling_close_regression_diagnostics(MAX_BARS, &closes).unwrap();
    assert!(rows[..MAX_BARS - 1]
        .iter()
        .all(|row| *row == result(None, None)));
    assert_eq!(
        rows[MAX_BARS - 1],
        result(Some(0), Some(2_000_020_000_000_002))
    );
}
