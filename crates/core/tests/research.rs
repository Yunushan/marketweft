use marketweft_core::{EconomicCalendar, FinancialBook, FiscalPeriod, Multiple, SCALE};

const CALENDAR: &str = include_str!("fixtures/synthetic-economic-calendar.csv");
const QUARTERS: &str = include_str!("fixtures/synthetic-financial-quarters.csv");
const CAPS: &str = concat!(
    "issuer_id,source_id,valuation_at,observed_at,currency,market_cap\n",
    "DEMO-ALFA,CAP,2025-04-03T14:00:00Z,2025-04-03T14:01:00Z,USD,12000000000\n",
);
const AT: i64 = 1_743_688_800; // 2025-04-03 14:00 UTC

#[test]
fn calendar_reveals_forecasts_initial_actual_and_revisions_separately() {
    let calendar = EconomicCalendar::parse(CALENDAR).unwrap();
    let query = |known| calendar.visible(AT, AT, known).unwrap().next().unwrap().1;
    let schedule = query(AT - 1);
    assert_eq!(schedule.len(), 1);
    assert_eq!(schedule[0].forecast, Some(2_600_000));
    assert_eq!(schedule[0].actual, None);
    assert_eq!(query(AT + 59).len(), 1);
    assert_eq!(query(AT + 60)[1].actual, Some(2_800_000));
    assert_eq!(query(AT + 1200)[2].actual, Some(2_700_000));
    assert_eq!(query(AT + 1200)[2].previous, Some(2_500_000));
    assert!(EconomicCalendar::parse(
        &CALENDAR.replace("2025-04-03T14:01:00Z", "2025-04-03T13:59:00Z")
    )
    .is_err());
}

#[test]
fn ttm_uses_only_four_contiguous_known_quarters_and_latest_equity() {
    let book = FinancialBook::parse(QUARTERS, CAPS).unwrap();
    let query = |known, period| book.period_as_of("DEMO-ALFA", AT, known, period).unwrap();
    assert!(query(AT, FiscalPeriod::Annual).filing.is_none());
    let quarter = query(AT + 60, FiscalPeriod::Quarterly).filing.unwrap();
    assert_eq!(quarter.source_id, "ALFA-Q4");
    let before = query(AT + 1199, FiscalPeriod::Ttm);
    let after = query(AT + 1200, FiscalPeriod::Ttm);
    let units = i128::from(SCALE);
    assert_eq!(
        before.filing.as_ref().unwrap().revenue,
        Some(5_200_000_000 * units)
    );
    assert_eq!(
        after.filing.as_ref().unwrap().revenue,
        Some(5_500_000_000 * units)
    );
    assert_eq!(
        after.filing.as_ref().unwrap().common_equity,
        Some(3_000_000_000 * units)
    );
    assert_eq!(after.components[2].source_id, "ALFA-Q2-A1");
    assert_eq!(after.price_earnings, Multiple::Value(16_000_000));
    let gap = QUARTERS
        .lines()
        .filter(|line| !line.contains("ALFA-Q3,"))
        .collect::<Vec<_>>()
        .join("\n");
    let bad_currency = QUARTERS.replace("USD,1400000000", "EUR,1400000000");
    let extended_year = QUARTERS
        .replace("2024-01-01", "2023-12-15")
        .replace("2024-12-31", "2025-01-07");
    for csv in [gap, bad_currency, extended_year] {
        assert!(FinancialBook::parse(&csv, CAPS)
            .unwrap()
            .period_as_of("DEMO-ALFA", AT, AT + 1200, FiscalPeriod::Ttm)
            .unwrap()
            .filing
            .is_none());
    }
}

#[test]
fn rebasing_is_prefix_invariant_and_zero_baselines_are_missing() {
    use marketweft_core::rebased_returns;
    assert_eq!(
        rebased_returns(&[10, 12, 15]).unwrap(),
        [Some(0), Some(200_000), Some(500_000)]
    );
    assert_eq!(
        rebased_returns(&[10, 12]).unwrap(),
        [Some(0), Some(200_000)]
    );
    assert_eq!(rebased_returns(&[0, 10]).unwrap(), [None, None]);
}
