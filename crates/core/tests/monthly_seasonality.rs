use marketweft_core::{monthly_seasonality, parse_csv, parse_exact_utc, SeasonalReturnBox};

#[test]
fn january_box_changes_only_after_the_fourth_calendar_month_completes() {
    let bars = parse_csv(include_str!("fixtures/synthetic-monthly-seasonality.csv")).unwrap();
    let read =
        |time| monthly_seasonality(2023, 2026, parse_exact_utc(time).unwrap(), &bars).unwrap();
    let early = read("2025-02-01T00:00:00Z");
    assert_eq!(
        (early[0].observed, early[0].unavailable, early[0].pending),
        (3, 0, 1)
    );
    assert_eq!(
        early[0].distribution,
        Some(SeasonalReturnBox {
            minimum: -10_000_000,
            lower_quartile: 0,
            median: 10_000_000,
            upper_quartile: 15_000_000,
            maximum: 20_000_000,
        })
    );
    let pending = read("2026-01-31T23:59:58Z");
    assert_eq!(pending[0], early[0]);
    let closed = read("2026-01-31T23:59:59Z");
    assert_eq!(
        (closed[0].observed, closed[0].pending, closed[0].last_year),
        (4, 0, Some(2026))
    );
    assert_eq!(
        closed[0].distribution,
        Some(SeasonalReturnBox {
            minimum: -10_000_000,
            lower_quartile: -2_500_000,
            median: 5_000_000,
            upper_quartile: 12_500_000,
            maximum: 20_000_000,
        })
    );
    let late = read("2026-03-01T00:00:00Z");
    assert_eq!(
        (late[1].observed, late[1].unavailable, late[1].pending),
        (3, 1, 0)
    );
    assert_eq!(late[1].distribution.unwrap().median, 5_000_000);
    assert_eq!(
        (late[2].observed, late[2].unavailable, late[2].pending),
        (0, 3, 1)
    );
    assert_eq!(late[2].distribution, None);
    assert_eq!(read("2025-02-01T00:00:00Z"), early);
}

#[test]
fn isolated_and_wide_months_keep_exact_values_and_empty_stays_empty() {
    let bars = parse_csv(concat!(
        "time,open,high,low,close,volume\n",
        "2023-12-29T16:00:00Z,0.000001,0.000001,0.000001,0.000001,1\n",
        "2024-01-31T16:00:00Z,2000000000,2000000000,2000000000,2000000000,1\n",
    ))
    .unwrap();
    let cutoff = parse_exact_utc("2024-02-01T00:00:00Z").unwrap();
    let rows = monthly_seasonality(2024, 2024, cutoff, &bars).unwrap();
    let wide = 199_999_999_999_999_900_000_000_i128;
    assert_eq!(
        rows[0].distribution,
        Some(SeasonalReturnBox {
            minimum: wide,
            lower_quartile: wide,
            median: wide,
            upper_quartile: wide,
            maximum: wide,
        })
    );
    assert_eq!(
        (rows[0].first_year, rows[0].last_year),
        (Some(2024), Some(2024))
    );
    assert_eq!(rows[1].distribution, None);
    assert!(monthly_seasonality(1994, 2024, cutoff, &bars).is_err());
    assert!(monthly_seasonality(2024, 2024, cutoff, &[])
        .unwrap()
        .iter()
        .all(|row| row.distribution.is_none()));
}
