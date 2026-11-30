use marketweft_core::{annual_return_paths, parse_csv, parse_exact_utc, MonthWindow};

#[test]
fn paths_share_each_years_previous_december_close_and_separate_missing_months() {
    let bars = parse_csv(include_str!("fixtures/synthetic-monthly-seasonality.csv")).unwrap();
    let reports =
        |at| annual_return_paths(2023, 2026, parse_exact_utc(at).unwrap(), &bars).unwrap();
    let early = reports("2025-02-28T23:59:58Z");
    let end = reports("2025-02-28T23:59:59Z");
    assert_eq!(early.len(), 48);
    assert_eq!(
        (early[0].percent, early[1].percent),
        (Some(10_000_000), Some(21_000_000))
    );
    assert_eq!(early[0].baseline, early[1].baseline);
    assert_eq!(early[1].baseline.unwrap().at, bars[0].time);
    assert_eq!(early[1].current.unwrap().ticks, 121_000_000);
    assert_eq!(
        (early[13].window, early[13].percent, early[13].current),
        (MonthWindow::Complete, None, None)
    );
    assert_eq!(early[23].percent, Some(0));
    assert_eq!(early[24].percent, Some(-10_000_000));
    assert_eq!(
        (early[25].window, early[25].percent),
        (MonthWindow::MonthToDate, None)
    );
    assert_eq!(early[25].current.unwrap().ticks, 90_000_000);
    assert_eq!(end[25].percent, Some(-10_000_000));
    assert_eq!(
        (end[36].window, end[36].baseline, end[36].percent),
        (MonthWindow::Future, None, None)
    );
    assert_eq!(reports("2025-02-28T23:59:58Z"), early);
    let late = reports("2026-03-01T00:00:00Z");
    assert_eq!(
        (late[36].percent, late[37].percent),
        (Some(0), Some(5_000_000))
    );
    assert_eq!(late[37].baseline.unwrap().at, bars[8].time);
}

#[test]
fn missing_and_zero_baselines_remain_unavailable_and_wide_returns_keep_exact_ticks() {
    let bars = parse_csv(concat!(
        "time,open,high,low,close,volume\n",
        "2023-01-31T16:00:00Z,90,90,90,90,1\n",
        "2023-12-29T16:00:00Z,0,0,0,0,1\n",
        "2024-02-29T16:00:00Z,100,100,100,100,1\n",
        "2024-12-31T16:00:00Z,0.000001,0.000001,0.000001,0.000001,1\n",
        "2025-01-31T16:00:00Z,2000000000,2000000000,2000000000,2000000000,1\n",
    ))
    .unwrap();
    let cutoff = parse_exact_utc("2025-03-01T00:00:00Z").unwrap();
    let rows = annual_return_paths(2023, 2025, cutoff, &bars).unwrap();
    assert_eq!((rows[0].baseline, rows[0].percent), (None, None));
    assert_eq!(
        (rows[13].baseline.unwrap().ticks, rows[13].percent),
        (0, None)
    );
    assert_eq!(rows[24].percent, Some(199_999_999_999_999_900_000_000));
    assert!(annual_return_paths(1994, 2025, cutoff, &bars).is_err());
    assert_eq!(
        annual_return_paths(2025, 2025, cutoff, &[]).unwrap().len(),
        12
    );
}
