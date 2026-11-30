use marketweft_core::{
    digital_close_filters, fractal_adaptive_moving_average, parse_csv, roofing_filter, Bar,
    MAX_BARS, MAX_TICKS,
};

const FIXTURE: &str = include_str!("fixtures/synthetic-digital-filters.csv");

#[test]
fn signed_filters_match_independent_recurrences_at_each_observed_prefix() {
    let bars = parse_csv(FIXTURE).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| bar.close).collect();
    // Independent direct recurrences evaluated on the fixture before rounding to ticks.
    let expected = [
        [None, None, None, None, None],
        [None, None, None, None, None],
        [None, None, None, None, None],
        [Some(3094329), Some(3494363), Some(-964051), None, None],
        [
            Some(2990882),
            Some(1112756),
            Some(-1995621),
            Some(-1889571),
            None,
        ],
        [
            Some(2028231),
            Some(-2501564),
            Some(260594),
            Some(-1581031),
            Some(-2170897),
        ],
        [
            Some(971373),
            Some(-4116277),
            Some(993101),
            Some(349953),
            Some(-96418),
        ],
        [
            Some(99802),
            Some(-4196515),
            Some(450844),
            Some(976339),
            Some(934485),
        ],
        [
            Some(-618968),
            Some(-4044860),
            Some(156697),
            Some(606808),
            Some(794744),
        ],
        [
            Some(-1036406),
            Some(-2359797),
            Some(1571875),
            Some(1206729),
            Some(1535438),
        ],
        [
            Some(-416410),
            Some(1788570),
            Some(1108422),
            Some(1979161),
            Some(2554671),
        ],
        [
            Some(2180006),
            Some(4043009),
            Some(-2232671),
            Some(-136507),
            Some(382644),
        ],
        [
            Some(2157085),
            Some(1804399),
            Some(-1868100),
            Some(-2553057),
            Some(-2654035),
        ],
        [
            Some(2101229),
            Some(1313225),
            Some(2674707),
            Some(-189554),
            Some(-598389),
        ],
    ];
    let adaptive = fractal_adaptive_moving_average(4, &bars).unwrap();
    let paired = digital_close_filters(4, &closes).unwrap();
    let roof_five = roofing_filter(3, 5, &closes).unwrap();
    let roof_six = roofing_filter(3, 6, &closes).unwrap();
    for (index, row) in expected.into_iter().enumerate() {
        assert_eq!(
            row,
            [
                adaptive[index],
                paired[index].map(|value| value.super_smoother),
                paired[index].map(|value| value.high_pass),
                roof_five[index],
                roof_six[index],
            ]
        );
    }
    for end in 0..=bars.len() {
        assert_eq!(
            fractal_adaptive_moving_average(4, &bars[..end]).unwrap(),
            adaptive[..end]
        );
        assert_eq!(
            digital_close_filters(4, &closes[..end]).unwrap(),
            paired[..end]
        );
        assert_eq!(
            roofing_filter(3, 5, &closes[..end]).unwrap(),
            roof_five[..end]
        );
    }
}

#[test]
fn flat_signed_prices_remain_exact_at_maximum_history_and_period() {
    let closes = vec![-MAX_TICKS; MAX_BARS];
    let bars: Vec<_> = (0..MAX_BARS as i64)
        .map(|time| Bar {
            time,
            open: -MAX_TICKS,
            high: -MAX_TICKS,
            low: -MAX_TICKS,
            close: -MAX_TICKS,
            volume: 1,
        })
        .collect();
    let smoothed = digital_close_filters(MAX_BARS, &closes).unwrap();
    let last = smoothed[MAX_BARS - 1].unwrap();
    assert_eq!(last.super_smoother, -MAX_TICKS);
    assert_eq!(last.high_pass, 0);
    assert!(smoothed[..MAX_BARS - 1].iter().all(Option::is_none));
    let adaptive = fractal_adaptive_moving_average(MAX_BARS, &bars).unwrap();
    assert_eq!(adaptive[MAX_BARS - 1], Some(-MAX_TICKS));
    assert!(adaptive[..MAX_BARS - 1].iter().all(Option::is_none));
    let roof = roofing_filter(3, MAX_BARS, &closes).unwrap();
    assert_eq!(roof[MAX_BARS - 1], Some(0));
    assert!(roof[..MAX_BARS - 1].iter().all(Option::is_none));
}

#[test]
fn invalid_bounds_and_observation_order_are_rejected() {
    let mut bars = parse_csv(FIXTURE).unwrap();
    assert!(fractal_adaptive_moving_average(3, &bars).is_err());
    assert!(fractal_adaptive_moving_average(MAX_BARS + 2, &bars).is_err());
    bars[3].time = bars[2].time;
    assert!(fractal_adaptive_moving_average(4, &bars).is_err());
    assert!(digital_close_filters(2, &[]).is_err());
    assert!(digital_close_filters(3, &[MAX_TICKS + 1]).is_err());
    assert!(roofing_filter(2, 5, &[]).is_err());
    assert!(roofing_filter(5, 5, &[]).is_err());
    assert!(roofing_filter(3, MAX_BARS + 1, &[]).is_err());
}
