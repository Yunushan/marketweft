use marketweft_core::{parse_csv, rolling_log_volatility, Bar, LogVolatility, MAX_BARS, MAX_TICKS};

const FIXTURE: &str = include_str!("fixtures/synthetic-rolling-log-volatility.csv");

#[test]
fn four_estimators_hold_independent_availability_and_prefixes() {
    let bars = parse_csv(FIXTURE).unwrap();
    let values = rolling_log_volatility(2, &bars).unwrap();
    // Independently evaluated with 75-digit Decimal logarithms and square roots.
    let expected = [
        [None, None, None, None],
        [Some(1_869_613), None, None, None],
        [
            Some(2_627_571),
            Some(2_786_610),
            Some(2_493_560),
            Some(2_988_191),
        ],
        [Some(2_032_258), Some(2_359_933), Some(1_359_863), Some(0)],
        [None, None, Some(670_248), Some(0)],
        [None, None, Some(670_248), Some(0)],
        [Some(2_277_359), Some(2_292_082), Some(2_030_111), Some(0)],
        [None, None, None, None],
        [None, None, None, None],
        [Some(3_722_466), None, None, None],
        [Some(2_596_989), Some(3_401_394), Some(1_251_549), Some(0)],
        [Some(0), Some(0), Some(0), Some(0)],
        [Some(1_871_055), Some(1_771_149), Some(1_869_114), Some(0)],
        [
            Some(2_612_214),
            Some(2_651_254),
            Some(2_609_510),
            Some(3_269_979),
        ],
    ];
    assert_eq!(
        values,
        expected.map(
            |[parkinson, yang_zhang, close_realized, bipower]| LogVolatility {
                parkinson,
                yang_zhang,
                close_realized,
                bipower,
            }
        )
    );
    for end in 0..=bars.len() {
        assert_eq!(
            rolling_log_volatility(2, &bars[..end]).unwrap(),
            values[..end]
        );
    }
    let scaled: Vec<_> = bars
        .iter()
        .map(|&bar| Bar {
            open: 17 * bar.open,
            high: 17 * bar.high,
            low: 17 * bar.low,
            close: 17 * bar.close,
            volume: 0,
            ..bar
        })
        .collect();
    assert_eq!(rolling_log_volatility(2, &scaled).unwrap(), values);
    let single = rolling_log_volatility(1, &bars).unwrap();
    assert_eq!(single[0].parkinson, Some(1_201_162));
    assert_eq!(single[0].close_realized, None);
    assert_eq!(single[1].close_realized, Some(2_955_880));
    assert!(single
        .iter()
        .all(|row| row.yang_zhang.is_none() && row.bipower.is_none()));
}

#[test]
fn maximum_history_handles_wide_logs_and_two_close_window_boundaries() {
    let bars: Vec<_> = (0..MAX_BARS as i64)
        .map(|time| Bar {
            time,
            open: 1,
            high: MAX_TICKS,
            low: 1,
            close: if time % 2 == 0 { 1 } else { MAX_TICKS },
            volume: 0,
        })
        .collect();
    let values = rolling_log_volatility(MAX_BARS - 1, &bars).unwrap();
    let final_row = values.last().unwrap();
    assert_eq!(values[MAX_BARS - 2].parkinson, Some(2_115_892_646));
    assert_eq!(values[MAX_BARS - 2].close_realized, None);
    assert_eq!(final_row.close_realized, Some(3_523_192_358));
    assert_eq!(final_row.bipower, Some(4_415_666_790));
    assert!(final_row.yang_zhang.is_some_and(|value| value > 0));
    assert!(rolling_log_volatility(0, &bars).is_err());
    assert!(rolling_log_volatility(MAX_BARS + 1, &[]).is_err());
}
