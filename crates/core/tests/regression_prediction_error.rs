use marketweft_core::{parse_csv, regression_prediction_error_band, Bar, MAX_BARS, MAX_TICKS};

const HISTORY: &str = include_str!("fixtures/synthetic-regression-diagnostics.csv");

#[test]
fn prediction_widths_include_residual_variance_and_require_both_observed_anchors() {
    let bars = parse_csv(HISTORY).unwrap();
    let run = |last: usize, visible: &[Bar]| {
        regression_prediction_error_band(bars[0].time, bars[last].time, visible)
            .unwrap()
            .map(|band| band.points)
    };
    assert_eq!(run(7, &bars[..7]), None);
    assert!(regression_prediction_error_band(bars[0].time, bars[1].time, &bars).is_err());
    assert_eq!(run(2, &bars), Some(vec![(-3_000_000, 0); 3]));
    assert_eq!(run(5, &bars[..6]), run(5, &bars));
    assert_eq!(
        run(7, &bars).unwrap(),
        [
            (-4_583_333, 2_743_107),
            (-3_595_238, 2_601_125),
            (-2_607_143, 2_501_998),
            (-1_619_048, 2_450_931),
            (-630_952, 2_450_931),
            (357_143, 2_501_998),
            (1_345_238, 2_601_125),
            (2_333_333, 2_743_107),
        ],
    );
}

#[test]
fn prediction_width_can_exceed_twice_the_price_bound() {
    let bars: Vec<_> = (0..MAX_BARS)
        .map(|index| {
            let close = if index % 2 == 0 {
                -MAX_TICKS
            } else {
                MAX_TICKS
            };
            Bar {
                time: 1_700_000_000 + index as i64,
                open: close,
                high: close,
                low: close,
                close,
                volume: 0,
            }
        })
        .collect();
    let run = |last: usize| {
        regression_prediction_error_band(bars[0].time, bars[last].time, &bars[..=last])
            .unwrap()
            .unwrap()
            .points
    };
    assert_eq!(
        run(2),
        [
            (-666_666_666_666_667, 4_422_166_387_140_533),
            (-666_666_666_666_667, 3_771_236_166_328_253),
            (-666_666_666_666_667, 4_422_166_387_140_533),
        ],
    );
    let long = run(MAX_BARS - 1);
    assert_eq!(long.len(), MAX_BARS);
    assert_eq!(long[0].1, long[MAX_BARS - 1].1);
    assert_eq!(long[MAX_BARS / 2 - 1].1, long[MAX_BARS / 2].1);
    assert!(long[0].1 > long[MAX_BARS / 2].1);
}
