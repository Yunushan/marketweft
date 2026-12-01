use marketweft_core::{
    compare_observed_session_total_returns, observed_session_total_returns, parse_csv,
    parse_exact_utc, parse_sessions, Instrument, ObservedSessionTotalReturnSeries, ProviderHistory,
    SessionTotalReturnPriceSource, SessionTotalReturnQuery, TotalReturnStatus,
};

const CALENDAR: &str = include_str!("fixtures/synthetic-total-return-sessions.csv");
const SERIES: &str = include_str!("fixtures/synthetic-total-return-provider-series.csv");
const BENCHMARK: &str = include_str!("fixtures/synthetic-total-return-provider-benchmark.csv");
const SPLITS: &str = include_str!("fixtures/synthetic-total-return-splits.csv");
const DIVIDENDS: &str = include_str!("fixtures/synthetic-total-return-dividends.csv");
const BENCHMARK_CASH: &str =
    include_str!("fixtures/synthetic-total-return-benchmark-dividends.csv");

fn at(value: &str) -> i64 {
    parse_exact_utc(value).unwrap()
}

#[test]
fn price_arrival_correction_withdrawal_and_replacement_preserve_independent_evidence() {
    let sessions = parse_sessions(CALENDAR).unwrap();
    let primary = ProviderHistory::parse(SERIES).unwrap();
    let benchmark = ProviderHistory::parse(BENCHMARK).unwrap();
    let run = |known| {
        compare_observed_session_total_returns(
            &sessions,
            60,
            at(known),
            "USD",
            ObservedSessionTotalReturnSeries {
                instrument: primary.instrument(),
                prices: SessionTotalReturnPriceSource::Provider(&primary),
                splits_csv: Some(SPLITS),
                dividends_csv: Some(DIVIDENDS),
            },
            ObservedSessionTotalReturnSeries {
                instrument: benchmark.instrument(),
                prices: SessionTotalReturnPriceSource::Provider(&benchmark),
                splits_csv: None,
                dividends_csv: Some(BENCHMARK_CASH),
            },
        )
        .unwrap()
    };
    assert_eq!(run("2025-06-02T14:01:59Z").len(), 0);
    assert_eq!(run("2025-06-03T14:01:29Z").len(), 1);
    let late = run("2025-06-03T14:01:30Z");
    assert_eq!(late[1].series.row.status, TotalReturnStatus::MissingClose);
    assert_eq!(late[1].series.current_price_observation, None);
    assert_eq!(late[1].active_percent, None);
    assert_eq!(
        late[1].benchmark.row.current.unwrap().at,
        at("2025-06-03T14:01:30Z")
    );
    assert_eq!(
        late[1]
            .benchmark
            .current_price_observation
            .unwrap()
            .observed_at,
        at("2025-06-03T14:01:20Z")
    );

    let original = run("2025-06-03T14:01:40Z");
    assert_eq!(original[1].active_percent, Some(250_000));
    let price = original[1].series.current_price_observation.unwrap();
    assert_eq!(price.bar_at, at("2025-06-03T14:01:00Z"));
    assert_eq!(price.observed_at, at("2025-06-03T14:01:40Z"));
    assert!(!price.withdrawn);
    let corrected = run("2025-06-03T14:01:50Z");
    assert_eq!(corrected[1].active_percent, Some(1_250_000));
    assert_eq!(corrected[1].series.row.current.unwrap().ticks, 49_500_000);
    assert_eq!(corrected[1].benchmark, original[1].benchmark);
    let withdrawn = run("2025-06-03T14:02:00Z");
    assert_eq!(withdrawn[1].active_percent, None);
    assert_eq!(
        withdrawn[1].benchmark.row.status,
        TotalReturnStatus::MissingClose
    );
    assert!(
        withdrawn[1]
            .benchmark
            .current_price_observation
            .unwrap()
            .withdrawn
    );
    assert_eq!(withdrawn[1].series, corrected[1].series);
    let restored = run("2025-06-03T14:02:10Z");
    assert_eq!(restored[1].active_percent, Some(750_000));
    assert_eq!(restored[1].benchmark.row.index_ticks, Some(101_250_000));
    let next_close = run("2025-06-04T14:02:00Z");
    assert_eq!(
        next_close[2].series.prior_price_observation,
        corrected[1].series.current_price_observation
    );
    assert_eq!(
        next_close[2].benchmark.prior_price_observation,
        restored[1].benchmark.current_price_observation
    );
    assert_eq!(run("2025-06-03T14:01:40Z"), original);
}

#[test]
fn raw_prices_have_no_provider_report_and_mismatched_provider_history_is_rejected() {
    let sessions = parse_sessions(CALENDAR).unwrap();
    let primary = ProviderHistory::parse(SERIES).unwrap();
    let other = Instrument::new("DEMO", "OTHER").unwrap();
    let raw = parse_csv(include_str!("fixtures/synthetic-total-return-bars.csv")).unwrap();
    let make_query = |instrument| SessionTotalReturnQuery {
        instrument,
        currency: "USD",
        interval_seconds: 60,
        known_through: at("2025-06-03T14:01:40Z"),
        splits_csv: None,
        dividends_csv: None,
    };
    let report = observed_session_total_returns(
        &sessions,
        SessionTotalReturnPriceSource::Raw(&raw),
        make_query(&other),
    )
    .unwrap();
    assert_eq!(report[1].row.percent, Some(-51_000_000));
    assert_eq!(report[1].current_price_observation, None);
    assert_eq!(report[1].prior_price_observation, None);
    let error = observed_session_total_returns(
        &sessions,
        SessionTotalReturnPriceSource::Provider(&primary),
        make_query(&other),
    )
    .unwrap_err();
    assert!(error.contains("must match"));
}
