use marketweft_core::{parabolic_sar, parse_csv, Bar, ParabolicSarPoint, SCALE};

#[test]
fn parabolic_sar_accelerates_caps_and_reverses_at_observed_extremes() {
    let bars = parse_csv(include_str!("fixtures/synthetic-parabolic-sar.csv")).unwrap();
    let expected = [
        None,
        Some((-10_000_000, true)),
        Some((-10_000_000, true)),
        Some((-9_560_000, true)),
        Some((-8_686_400, true)),
        Some((-7_351_488, true)),
        Some((-5_516_339, true)),
        Some((-3_174_378, true)),
        Some((-349_965, true)),
        Some((2_906_029, true)),
        Some((6_522_944, true)),
        Some((10_418_355, true)),
        Some((14_134_684, true)),
        Some((17_707_747, true)),
        Some((35_000_000, false)),
        Some((35_000_000, false)),
        Some((33_520_000, false)),
        Some((31_148_800, false)),
        Some((27_856_896, false)),
        Some((23_571_206, false)),
        Some((-19_000_000, true)),
        Some((-19_000_000, true)),
    ]
    .map(|row| row.map(|(ticks, rising)| ParabolicSarPoint { ticks, rising }));
    assert_eq!(parabolic_sar(&bars).unwrap(), expected);
    for cutoff in 0..bars.len() {
        assert_eq!(parabolic_sar(&bars[..cutoff]).unwrap(), expected[..cutoff]);
    }
}

#[test]
fn parabolic_sar_reverses_on_an_exact_touch_and_keeps_genuine_zero() {
    let bars = parse_csv(include_str!("fixtures/synthetic-parabolic-sar.csv")).unwrap();
    let touch = Bar {
        low: -9_560_000,
        ..bars[3]
    };
    let exact = [bars[0], bars[1], bars[2], touch];
    assert_eq!(
        parabolic_sar(&exact).unwrap()[3],
        Some(ParabolicSarPoint {
            ticks: 5 * SCALE,
            rising: false,
        })
    );
    assert_eq!(
        parabolic_sar(&[
            bars[0],
            Bar {
                low: touch.low + 1,
                ..touch
            },
            bars[2]
        ])
        .unwrap_err(),
        "Source bar 3 must have an in-range UTC time later than the previous bar."
    );
    let above = [
        bars[0],
        bars[1],
        bars[2],
        Bar {
            low: touch.low + 1,
            ..touch
        },
    ];
    assert_eq!(
        parabolic_sar(&above).unwrap()[3],
        Some(ParabolicSarPoint {
            ticks: -9_560_000,
            rising: true,
        })
    );
    let zero = Bar {
        time: 1,
        open: 0,
        high: 0,
        low: 0,
        close: 0,
        volume: 0,
    };
    assert_eq!(
        parabolic_sar(&[zero, Bar { time: 2, ..zero }]).unwrap(),
        [
            None,
            Some(ParabolicSarPoint {
                ticks: 0,
                rising: false
            }),
        ]
    );
}
