use marketweft_core::{parse_csv, rolling_forecast_oscillator, MAX_BARS, MAX_TICKS};

#[test]
fn observes_only_the_previous_fit_and_preserves_the_exact_signed_prefix() {
    let bars = parse_csv(include_str!(
        "fixtures/synthetic-regression-diagnostics.csv"
    ))
    .unwrap();
    let prices: Vec<_> = bars.iter().map(|bar| bar.close).collect();
    let expected = [
        None,
        None,
        None,
        Some(-200_000_000),
        Some(93_333_333),
        Some(-400_000_000),
        Some(216_666_667),
        Some(-13_333_333),
    ];
    assert_eq!(rolling_forecast_oscillator(3, &prices).unwrap(), expected);
    assert_eq!(
        rolling_forecast_oscillator(3, &prices[..6]).unwrap(),
        expected[..6]
    );
    assert_eq!(
        rolling_forecast_oscillator(4, &prices).unwrap()[7],
        Some(60_000_000)
    );
    assert!(rolling_forecast_oscillator(1, &prices).is_err());
}

#[test]
fn distinguishes_zero_close_from_zero_error_and_rounds_the_unrounded_forecast_once() {
    assert_eq!(
        rolling_forecast_oscillator(2, &[2, 1, 0, -1]).unwrap(),
        [None, None, None, Some(0)]
    );
    assert_eq!(
        rolling_forecast_oscillator(3, &[1, 1, 2, 2]).unwrap()[3],
        Some(-16_666_667)
    );
    for sign in [-1, 1] {
        let actual = 200_000_000;
        let prior = actual - sign;
        assert_eq!(
            rolling_forecast_oscillator(2, &[prior, prior, actual]).unwrap()[2],
            Some(i128::from(sign))
        );
    }
}

#[test]
fn keeps_wide_signed_outputs_and_rounds_large_window_fractions() {
    assert_eq!(
        rolling_forecast_oscillator(2, &[MAX_TICKS, MAX_TICKS, 1]).unwrap()[2],
        Some(-i128::from(MAX_TICKS - 1) * 100_000_000)
    );
    let mut prices = vec![MAX_TICKS; MAX_BARS];
    prices[MAX_BARS - 1] = 3 * MAX_TICKS / 4;
    let values = rolling_forecast_oscillator(MAX_BARS - 1, &prices).unwrap();
    assert!(values[..MAX_BARS - 1].iter().all(Option::is_none));
    assert_eq!(values[MAX_BARS - 1], Some(-33_333_333));
}
