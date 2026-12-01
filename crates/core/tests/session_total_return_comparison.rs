use marketweft_core::{
    compare_session_total_returns, parse_csv, parse_exact_utc, parse_sessions, Instrument,
    SessionTotalReturnSeries, TotalReturnStatus,
};

const CALENDAR: &str = include_str!("fixtures/synthetic-total-return-sessions.csv");
const HISTORY: &str = include_str!("fixtures/synthetic-total-return-bars.csv");
const SPLITS: &str = include_str!("fixtures/synthetic-total-return-splits.csv");
const DIVIDENDS: &str = include_str!("fixtures/synthetic-total-return-dividends.csv");
const BENCHMARK: &str = include_str!("fixtures/synthetic-total-return-benchmark-bars.csv");
const BENCHMARK_CASH: &str =
    include_str!("fixtures/synthetic-total-return-benchmark-dividends.csv");

#[test]
fn comparison_reconstructs_both_vintages_and_retains_independent_gaps() {
    let sessions = parse_sessions(CALENDAR).unwrap();
    let bars = parse_csv(HISTORY).unwrap();
    let benchmark = parse_csv(BENCHMARK).unwrap();
    let series_id = Instrument::new("DEMO", "TOTAL").unwrap();
    let benchmark_id = Instrument::new("DEMO", "BENCHMARK").unwrap();
    let compare = |cutoff, benchmark_cash, id| {
        compare_session_total_returns(
            &sessions,
            60,
            parse_exact_utc(cutoff).unwrap(),
            "USD",
            SessionTotalReturnSeries {
                instrument: &series_id,
                bars: &bars,
                splits_csv: Some(SPLITS),
                dividends_csv: Some(DIVIDENDS),
            },
            SessionTotalReturnSeries {
                instrument: id,
                bars: &benchmark,
                splits_csv: None,
                dividends_csv: Some(benchmark_cash),
            },
        )
    };
    let run = |cutoff| compare(cutoff, BENCHMARK_CASH, &benchmark_id).unwrap();
    assert_eq!(run("2025-06-03T14:01:29Z").len(), 1);
    let original = run("2025-06-03T14:01:30Z");
    assert_eq!(original[0].active_percent, None);
    let row = &original[1];
    assert_eq!(row.series.percent, Some(1_000_000));
    assert_eq!(row.benchmark.percent, Some(750_000));
    assert_eq!(row.active_percent, Some(250_000));
    assert_eq!(run("2025-06-04T14:00:59Z")[1].active_percent, Some(750_000));
    assert_eq!(
        run("2025-06-04T14:01:00Z")[1].active_percent,
        Some(-250_000)
    );
    assert_eq!(run("2025-06-03T14:01:30Z"), original);

    let final_rows = run("2025-06-09T14:02:00Z");
    assert_eq!(final_rows[3].series.status, TotalReturnStatus::MissingClose);
    assert!(final_rows[3].benchmark.index_ticks.is_some());
    assert_eq!(final_rows[3].active_percent, None);
    assert_eq!(
        final_rows[4].benchmark.status,
        TotalReturnStatus::MissingClose
    );
    assert_eq!(final_rows[5].series.percent, Some(5_000_000));
    assert_eq!(
        final_rows[5].benchmark.status,
        TotalReturnStatus::MissingPrior
    );
    assert_eq!(final_rows[5].active_percent, None);

    let foreign = BENCHMARK_CASH.replace("00Z,USD,2.5", "00Z,EUR,2.5");
    let foreign = compare("2025-06-04T14:01:00Z", &foreign, &benchmark_id).unwrap();
    assert_eq!(
        foreign[1].benchmark.status,
        TotalReturnStatus::CurrencyMismatch
    );
    assert_eq!(foreign[1].active_percent, None);
    assert!(compare("2025-06-04T14:01:00Z", "", &series_id).is_err());
}
