use marketweft_core::{
    parse_csv, parse_exact_utc, parse_sessions, session_total_returns, Instrument,
    SessionTotalReturn, SessionTotalReturnQuery, TotalReturnStatus,
};

const CALENDAR: &str = include_str!("fixtures/synthetic-total-return-sessions.csv");
const HISTORY: &str = include_str!("fixtures/synthetic-total-return-bars.csv");
const SPLITS: &str = include_str!("fixtures/synthetic-total-return-splits.csv");
const DIVIDENDS: &str = include_str!("fixtures/synthetic-total-return-dividends.csv");

fn at(utc: &str) -> i64 {
    parse_exact_utc(utc).unwrap()
}

fn report(
    cutoff: &str,
    splits: Option<&str>,
    dividends: Option<&str>,
) -> Result<Vec<SessionTotalReturn>, String> {
    session_total_returns(
        &parse_sessions(CALENDAR).unwrap(),
        &parse_csv(HISTORY).unwrap(),
        SessionTotalReturnQuery {
            instrument: &Instrument::new("DEMO", "TOTAL").unwrap(),
            currency: "USD",
            interval_seconds: 60,
            known_through: at(cutoff),
            splits_csv: splits,
            dividends_csv: dividends,
        },
    )
}

#[test]
fn observes_the_short_close_and_reconstructs_the_original_and_revised_dividend() {
    let run = |cutoff| report(cutoff, Some(SPLITS), Some(DIVIDENDS)).unwrap();
    assert!(run("2025-06-02T14:01:59Z").is_empty());
    let before = run("2025-06-03T14:01:29Z");
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].status, TotalReturnStatus::Baseline);
    assert_eq!(before[0].index_ticks, Some(100_000_000));

    let original = run("2025-06-03T14:01:30Z");
    let row = &original[1];
    assert_eq!(row.status, TotalReturnStatus::Complete);
    assert_eq!(row.prior.unwrap().ticks, 100_000_000);
    assert_eq!(row.current.unwrap().ticks, 49_000_000);
    assert_eq!((row.split_numerator, row.split_denominator), (2, 1));
    assert_eq!(row.cash_ticks, Some(3_000_000));
    assert_eq!(row.percent, Some(1_000_000));
    assert_eq!(row.index_ticks, Some(101_000_000));
    assert_eq!(run("2025-06-04T14:00:14Z"), original);

    let revised = run("2025-06-04T14:00:15Z");
    assert_eq!(
        revised[1].dividend_report_at,
        Some(at("2025-06-04T14:00:15Z"))
    );
    assert_eq!(revised[1].cash_ticks, Some(3_500_000));
    assert_eq!(revised[1].percent, Some(1_500_000));
    assert_eq!(revised[1].index_ticks, Some(101_500_000));
    let next = run("2025-06-04T14:02:00Z");
    assert_eq!(next[2].percent, Some(12_244_898));
    assert_eq!(next[2].index_ticks, Some(113_928_571));
    assert_eq!(run("2025-06-03T14:01:30Z"), original);
}

#[test]
fn leaves_linked_index_unavailable_through_a_missing_final_bar() {
    let rows = report("2025-06-09T14:02:00Z", Some(SPLITS), Some(DIVIDENDS)).unwrap();
    assert_eq!(rows[3].status, TotalReturnStatus::MissingClose);
    assert_eq!(rows[4].status, TotalReturnStatus::MissingPrior);
    assert_eq!(rows[5].percent, Some(5_000_000));
    assert_eq!(rows[5].index_ticks, None);
    assert!(rows[3..].iter().all(|row| row.index_ticks.is_none()));
}

#[test]
fn separates_foreign_cash_cancellation_and_later_split_revisions() {
    let currency = DIVIDENDS.replace("15Z,USD,1.75", "15Z,EUR,1.75");
    let result = report("2025-06-04T14:02:00Z", Some(SPLITS), Some(&currency)).unwrap();
    assert_eq!(result[1].status, TotalReturnStatus::CurrencyMismatch);
    assert_eq!(result[1].cash_ticks, None);
    assert_eq!(result[1].percent, None);
    assert_eq!(result[2].percent, Some(12_244_898));
    assert_eq!(result[2].index_ticks, None);

    let withdrawn = currency.replace("15Z,EUR,1.75", "15Z,EUR,0");
    let result = report("2025-06-04T14:02:00Z", Some(SPLITS), Some(&withdrawn)).unwrap();
    assert_eq!(result[1].cash_ticks, Some(0));
    assert_eq!(result[1].percent, Some(-2_000_000));

    let canceled = SPLITS.to_owned()
        + "DEMO:TOTAL,RETURN-SPLIT,2025-06-02T14:00:00Z,2025-06-03T14:00:00Z,2025-06-04T14:00:30Z,cancel,,\n";
    let original = report("2025-06-04T14:00:29Z", Some(&canceled), Some(DIVIDENDS)).unwrap();
    assert_eq!(original[1].percent, Some(1_500_000));
    let canceled = report("2025-06-04T14:00:30Z", Some(&canceled), Some(DIVIDENDS)).unwrap();
    assert_eq!(canceled[1].split_count, 0);
    assert_eq!(canceled[1].cash_ticks, Some(1_750_000));
    assert_eq!(canceled[1].percent, Some(-49_250_000));
}

#[test]
fn converts_cash_on_either_side_of_a_later_split_in_the_same_return() {
    let split = SPLITS.replace("03T14:00:00Z", "03T14:01:00Z");
    let dividends = DIVIDENDS.to_owned()
        + "DEMO:TOTAL,LATER-CASH,2025-06-02T14:00:00Z,2025-06-03T14:01:00Z,2025-06-06T14:00:00Z,2025-06-02T14:00:30Z,USD,0.5\n";
    let result = report("2025-06-03T14:01:30Z", Some(&split), Some(&dividends)).unwrap();
    assert_eq!(result[1].cash_ticks, Some(2_500_000));
    assert_eq!(result[1].percent, Some(500_000));
    let off_grid = split.replace("03T14:01:00Z", "03T14:00:30Z");
    assert!(report("2025-06-03T14:01:30Z", Some(&off_grid), Some(&dividends)).is_err());
}

#[test]
fn legacy_split_reports_apply_on_the_same_share_basis() {
    let legacy = concat!(
        "instrument,announced_at,effective_at,observed_at,new_shares,old_shares\n",
        "DEMO:TOTAL,2025-06-02T14:00:00Z,2025-06-03T14:00:00Z,2025-06-02T14:01:00Z,2,1\n",
    );
    let cutoff = "2025-06-03T14:01:30Z";
    assert_eq!(
        report(cutoff, Some(legacy), Some(DIVIDENDS)).unwrap(),
        report(cutoff, Some(SPLITS), Some(DIVIDENDS)).unwrap()
    );
}
