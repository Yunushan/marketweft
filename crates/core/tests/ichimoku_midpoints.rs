use marketweft_core::{
    ichimoku_lagging_span, ichimoku_leading_spans, ichimoku_midpoints, parse_csv, Bar,
    IchimokuLeadingSpans, IchimokuMidpoints, MAX_BARS, MAX_TICKS,
};

#[test]
fn independently_warms_and_rounds_signed_midpoints_over_observed_prefixes() {
    let bars = parse_csv(include_str!("fixtures/synthetic-ichimoku-midpoints.csv")).unwrap();
    let expected = [
        (None, None),
        (Some(-4_000_000), None),
        (Some(-2_000_000), Some(-2_500_000)),
        (Some(500_000), Some(-500_001)),
        (Some(1_500_001), Some(500_001)),
        (Some(1), Some(1)),
        (Some(-2_000_001), Some(0)),
    ]
    .map(|(conversion, base)| IchimokuMidpoints { conversion, base });
    for count in 0..=bars.len() {
        assert_eq!(
            ichimoku_midpoints(2, 3, &bars[..count]).unwrap(),
            expected[..count]
        );
    }
    for (index, row) in ichimoku_midpoints(2, 3, &bars).unwrap().iter().enumerate() {
        for (period, actual) in [(2, row.conversion), (3, row.base)] {
            let channels = marketweft_core::donchian_channels(period, &bars[..=index]).unwrap();
            assert_eq!(actual, channels[index].map(|value| value.middle));
        }
    }
    let mut invalid = bars.clone();
    invalid[1].time = invalid[0].time;
    assert!(ichimoku_midpoints(2, 3, &invalid).is_err());
    assert!(ichimoku_midpoints(0, 3, &bars).is_err());
    assert!(ichimoku_midpoints(3, 3, &bars).is_err());
    assert!(ichimoku_midpoints(2, MAX_BARS + 1, &bars).is_err());
}

#[test]
fn preserves_wide_prices_at_the_largest_supported_window() {
    let bars: Vec<_> = (0..MAX_BARS)
        .map(|time| Bar {
            time: time as i64,
            open: MAX_TICKS,
            high: MAX_TICKS,
            low: MAX_TICKS - 1,
            close: MAX_TICKS,
            volume: 0,
        })
        .collect();
    let result = ichimoku_midpoints(1, MAX_BARS, &bars).unwrap();
    assert_eq!(
        result[0],
        IchimokuMidpoints {
            conversion: Some(MAX_TICKS),
            base: None
        }
    );
    assert_eq!(
        result[MAX_BARS - 1],
        IchimokuMidpoints {
            conversion: Some(MAX_TICKS),
            base: Some(MAX_TICKS)
        }
    );
}

#[test]
fn leading_spans_round_once_and_hold_exact_values_at_each_source_bar() {
    let bars = parse_csv(include_str!("fixtures/synthetic-ichimoku-midpoints.csv")).unwrap();
    let expected = [
        (None, None),
        (None, None),
        (Some(-2_250_000), None),
        (Some(0), Some(-1_000_000)),
        (Some(1_000_001), Some(-500_000)),
        (Some(1), Some(1)),
        (Some(-1_000_000), Some(0)),
    ]
    .map(|(span_a, span_b)| IchimokuLeadingSpans { span_a, span_b });
    for count in 0..=bars.len() {
        assert_eq!(
            ichimoku_leading_spans(2, 3, 4, &bars[..count]).unwrap(),
            expected[..count],
        );
    }
    let mut invalid = bars.clone();
    invalid[6].time = invalid[5].time;
    assert!(ichimoku_leading_spans(2, 3, 4, &invalid).is_err());
    for (conversion, base, long) in [(0, 2, 3), (2, 2, 3), (2, 3, 3), (2, 3, MAX_BARS + 1)] {
        assert!(ichimoku_leading_spans(conversion, base, long, &bars).is_err());
    }
}

#[test]
fn leading_spans_keep_large_signed_prices_and_round_negative_half_ticks() {
    let bars: Vec<_> = (0..MAX_BARS)
        .map(|time| Bar {
            time: time as i64,
            open: -MAX_TICKS,
            high: -MAX_TICKS + 1,
            low: -MAX_TICKS,
            close: -MAX_TICKS,
            volume: 0,
        })
        .collect();
    let values = ichimoku_leading_spans(1, 2, MAX_BARS, &bars).unwrap();
    assert_eq!(values[1].span_a, Some(-MAX_TICKS));
    assert_eq!(values[1].span_b, None);
    assert_eq!(
        values[MAX_BARS - 1],
        IchimokuLeadingSpans {
            span_a: Some(-MAX_TICKS),
            span_b: Some(-MAX_TICKS)
        },
    );
}

#[test]
fn lagging_span_records_the_source_and_target_of_each_available_signed_close() {
    let bars = parse_csv(include_str!("fixtures/synthetic-ichimoku-lagging.csv")).unwrap();
    let points = ichimoku_lagging_span(&bars).unwrap();
    assert_eq!(points.len(), bars.len());
    assert!(points[..26].iter().all(Option::is_none));
    let closes: Vec<_> = points[26..].iter().map(|row| row.unwrap().close).collect();
    assert_eq!(closes, [-2_000_001, 0, 3_000_001, -1_000_001, 2_000_000]);
    for (source, point) in points.iter().enumerate().skip(26) {
        let point = point.unwrap();
        assert_eq!(point.source_at, bars[source].time);
        assert_eq!(point.displayed_index, source - 26);
        assert_eq!(point.displayed_at, bars[point.displayed_index].time);
    }
    assert_eq!(
        points[26].unwrap().source_at - points[26].unwrap().displayed_at,
        42 * 60
    );
    for cutoff in 0..=bars.len() {
        assert_eq!(
            ichimoku_lagging_span(&bars[..cutoff]).unwrap(),
            points[..cutoff]
        );
    }
    let mut duplicate = bars.clone();
    duplicate[30].time = duplicate[29].time;
    assert!(ichimoku_lagging_span(&duplicate).is_err());
    let mut invalid = bars;
    invalid[3].volume = -1;
    assert!(ichimoku_lagging_span(&invalid).is_err());
}
