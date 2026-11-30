use marketweft_core::{gap_and_body, opening_gaps, parse_csv, Bar, GapAndBody, MAX_TICKS};

#[test]
fn exact_signed_components_reconcile_across_observed_prefixes() {
    let bars = parse_csv(include_str!("fixtures/synthetic-gap-and-body.csv")).unwrap();
    let points = gap_and_body(&bars).unwrap();
    assert_eq!(points[0], None);
    let expected = [
        [1, -4, -3],
        [0, 2, 2],
        [0, 0, 0],
        [-1, 0, -1],
        [-2, 5, 3],
        [1, -4, -3],
        [0, 0, 0],
        [6, 1, 7],
    ];
    let opening = opening_gaps(&bars).unwrap();
    for (index, (point, [gap, body, total])) in points[1..].iter().zip(expected).enumerate() {
        let prior = bars[index];
        assert_eq!(
            *point,
            Some(GapAndBody {
                prior_at: prior.time,
                prior_close: prior.close,
                gap_ticks: gap * 1_000_000,
                body_ticks: body * 1_000_000,
                total_ticks: total * 1_000_000,
            })
        );
        let point = point.unwrap();
        assert_eq!(point.gap_ticks + point.body_ticks, point.total_ticks);
        assert_eq!(opening[index + 1].unwrap().difference, point.gap_ticks);
    }
    for end in 0..=bars.len() {
        assert_eq!(gap_and_body(&bars[..end]).unwrap(), points[..end]);
    }
}

#[test]
fn maximal_opposing_components_cancel_exactly() {
    let previous = Bar {
        time: 0,
        open: MAX_TICKS,
        high: MAX_TICKS,
        low: MAX_TICKS,
        close: MAX_TICKS,
        volume: 0,
    };
    let next = Bar {
        time: 100,
        open: -MAX_TICKS,
        high: MAX_TICKS,
        low: -MAX_TICKS,
        close: MAX_TICKS,
        volume: 0,
    };
    let point = gap_and_body(&[previous, next]).unwrap()[1].unwrap();
    assert_eq!(point.gap_ticks, -2 * MAX_TICKS);
    assert_eq!(point.body_ticks, 2 * MAX_TICKS);
    assert_eq!(point.total_ticks, 0);
    assert!(gap_and_body(&[next, previous]).is_err());
}
