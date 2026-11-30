use marketweft_core::{parse_csv, regression_mean_error_band, Bar, MAX_BARS, MAX_TICKS};

const HISTORY: &str = include_str!("fixtures/synthetic-regression-diagnostics.csv");

#[test]
fn fitted_mean_error_is_narrowest_at_the_center_and_uses_exact_anchors() {
    let bars = parse_csv(HISTORY).unwrap();
    let run = |first: usize, last: usize, visible: &[Bar]| {
        regression_mean_error_band(bars[first].time, bars[last].time, visible)
    };
    assert_eq!(run(0, 7, &bars[..7]).unwrap(), None);
    assert!(run(0, 1, &bars).is_err());
    assert_eq!(
        run(0, 2, &bars[..3]).unwrap().unwrap().points,
        [(-3_000_000, 0); 3]
    );
    assert_eq!(
        run(5, 7, &bars).unwrap().unwrap().points,
        [(-1_000_000, 0), (2_000_000, 0), (5_000_000, 0)]
    );
    assert_eq!(
        run(0, 7, &bars).unwrap().unwrap().points,
        [
            (-4_583_333, 1_487_659),
            (-3_595_238, 1_205_961),
            (-2_607_143, 973_901),
            (-1_619_048, 833_999),
            (-630_952, 833_999),
            (357_143, 973_901),
            (1_345_238, 1_205_961),
            (2_333_333, 1_487_659),
        ],
    );
    assert_eq!(run(0, 5, &bars).unwrap(), run(0, 5, &bars[..6]).unwrap());
}

#[test]
fn full_signed_price_bound_keeps_the_variable_error_band_symmetric() {
    let bars: Vec<_> = (0..MAX_BARS)
        .map(|index| {
            let ticks = if index % 2 == 0 {
                -MAX_TICKS
            } else {
                MAX_TICKS
            };
            Bar {
                time: 1_700_000_000 + index as i64,
                open: ticks,
                high: ticks,
                low: ticks,
                close: ticks,
                volume: 0,
            }
        })
        .collect();
    let result = regression_mean_error_band(bars[0].time, bars[MAX_BARS - 1].time, &bars)
        .unwrap()
        .unwrap();
    assert_eq!(result.points.len(), MAX_BARS);
    let first = result.points[0];
    let mid = result.points[MAX_BARS / 2];
    let last = result.points[MAX_BARS - 1];
    assert_eq!(first, (-last.0, last.1));
    assert_eq!(mid.1, result.points[MAX_BARS / 2 - 1].1);
    assert!(mid.1 > 0 && mid.1 < first.1);
}
