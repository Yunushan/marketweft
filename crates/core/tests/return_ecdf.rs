use marketweft_core::{observed_return_ecdf, parse_csv, MAX_BARS, MAX_TICKS};

#[test]
fn prefix_counts_reconcile_with_exact_loss_and_signed_rounding() {
    let sample = parse_csv(include_str!("fixtures/synthetic-return-distribution.csv")).unwrap();
    let closes: Vec<_> = sample
        .iter()
        .map(|bar| (bar.time, Some(bar.close)))
        .collect();
    let early = observed_return_ecdf(&closes[..5]).unwrap();
    assert_eq!((early.pairs, early.unavailable, early.unchanged), (4, 0, 1));
    assert_eq!(
        early
            .steps
            .iter()
            .map(|row| row.percent)
            .collect::<Vec<_>>(),
        [-1_000_000, 0, 1_000_000, 1_010_101]
    );
    let late = observed_return_ecdf(&closes).unwrap();
    assert_eq!((late.pairs, late.unavailable, late.unchanged), (8, 2, 1));
    assert_eq!(
        late.steps.iter().map(|row| row.percent).collect::<Vec<_>>(),
        [-3_921_569, -1_000_000, -2, 0, 1, 1_000_000, 1_010_101, 2_040_816]
    );
    let loss = late.steps[0];
    assert_eq!((loss.change, loss.prior_close), (-4_000_000, 102_000_000));
    assert_eq!(
        (loss.first_at, loss.last_at, loss.cumulative),
        (sample[7].time, sample[7].time, 1)
    );
    assert_eq!(late.steps.last().unwrap().cumulative, late.pairs);
    assert_eq!(observed_return_ecdf(&closes[..5]).unwrap(), early);
}

#[test]
fn denominator_differences_do_not_split_true_ties() {
    let closes = [
        (1, Some(100)),
        (2, Some(110)),
        (3, Some(121)),
        (4, None),
        (5, Some(50)),
        (6, Some(55)),
        (7, Some(0)),
        (8, Some(200)),
        (9, Some(220)),
        (10, Some(220)),
    ];
    let report = observed_return_ecdf(&closes).unwrap();
    assert_eq!(
        (report.pairs, report.unavailable, report.unchanged),
        (5, 4, 1)
    );
    assert_eq!(report.steps.len(), 2);
    let zero = report.steps[0];
    assert_eq!((zero.percent, zero.first_at, zero.cumulative), (0, 10, 1));
    let jump = report.steps[1];
    assert_eq!(
        (jump.change, jump.prior_close, jump.count, jump.cumulative),
        (10, 100, 4, 5)
    );
    assert_eq!((jump.first_at, jump.last_at), (2, 9));
}

#[test]
fn close_ratios_remain_distinct_even_if_the_display_rounds_to_the_same_value() {
    let closes = [
        (1, Some(MAX_TICKS)),
        (2, Some(MAX_TICKS)),
        (3, Some(MAX_TICKS - 1)),
        (4, Some(MAX_TICKS)),
        (5, None),
        (6, Some(1)),
        (7, Some(MAX_TICKS)),
    ];
    let report = observed_return_ecdf(&closes).unwrap();
    assert_eq!(
        (report.pairs, report.unavailable, report.unchanged),
        (4, 2, 1)
    );
    assert_eq!(
        report.steps[..3]
            .iter()
            .map(|step| step.change)
            .collect::<Vec<_>>(),
        [-1, 0, 1]
    );
    assert!(report.steps[..3].iter().all(|step| step.percent == 0));
    assert_eq!(
        report.steps[3].percent,
        i128::from(MAX_TICKS - 1) * 100_000_000
    );
    assert!(observed_return_ecdf(&[]).unwrap().steps.is_empty());
    assert!(observed_return_ecdf(&[(1, Some(1)), (1, None)]).is_err());
    let flat: Vec<_> = (0..MAX_BARS)
        .map(|index| (index as i64, Some(10)))
        .collect();
    let report = observed_return_ecdf(&flat).unwrap();
    assert_eq!(
        (
            report.pairs,
            report.steps[0].count,
            report.steps[0].cumulative
        ),
        (99_999, 99_999, 99_999)
    );
}
