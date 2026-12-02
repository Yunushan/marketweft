use marketweft_core::{
    parse_exact_utc, parse_universe, PriceBook, UniverseTotalReturnQuery,
    UniverseTotalReturnStatus as Status,
};

const MEMBERSHIP: &str = include_str!("fixtures/synthetic-universe.csv");
const PRICES: &str = include_str!("fixtures/synthetic-universe-total-return-prices.csv");
const CALENDAR: &str = include_str!("fixtures/synthetic-universe-total-return-calendar.csv");
const SPLITS: &str = include_str!("fixtures/synthetic-universe-total-return-splits.csv");
const DIVIDENDS: &str = include_str!("fixtures/synthetic-universe-total-return-dividends.csv");

fn at(time: &str) -> i64 {
    parse_exact_utc(&format!("2025-06-02T{time}Z")).unwrap()
}

fn query(effective: &str, known: &str) -> UniverseTotalReturnQuery<'static> {
    UniverseTotalReturnQuery {
        calendar_csv: CALENDAR,
        currency: "USD",
        baseline_at: at("14:00:00"),
        effective_at: at(effective),
        known_at: at(known),
        splits_csv: Some(SPLITS),
        dividends_csv: Some(DIVIDENDS),
    }
}

#[test]
fn ranks_known_members_with_revised_prices_and_reinvested_cash() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let run = |effective, known| book.total_return_screen(query(effective, known)).unwrap();
    let before = run("14:05:00", "14:05:00");
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].listing.listing_id, "ALFA-001");
    assert_eq!(before[0].window.as_ref().unwrap().percent, 1_000_000);

    let late = run("14:10:00", "14:11:59");
    assert_eq!(late[1].listing.listing_id, "BETA-001");
    assert_eq!(late[1].status, Status::MissingTarget);
    assert_eq!(late[1].missing_close_at, Some(at("14:10:00")));
    assert_eq!(late[1].rank, None);
    let original = run("14:10:00", "14:12:00");
    let row = &original[0];
    let window = row.window.as_ref().unwrap();
    assert_eq!(row.listing.listing_id, "BETA-001");
    assert_eq!(row.rank, Some(1));
    assert_eq!(window.percent, 13_000_000);
    assert_eq!(window.index, 113_000_000_000_000);
    assert_eq!((window.split_count, window.dividend_count), (1, 1));
    assert_eq!(row.current.unwrap().observed_at, at("14:12:00"));
    let tie = run("14:10:00", "14:16:00");
    assert_eq!(tie[0].listing.listing_id, "ALFA-001");
    assert_eq!((tie[0].rank, tie[1].rank), (Some(1), Some(1)));
    assert_eq!(tie[1].window.as_ref().unwrap().percent, 2_000_000);

    let revised = run("14:10:00", "14:18:00");
    assert_eq!(revised[0].listing.listing_id, "BETA-001");
    assert_eq!(revised[0].window.as_ref().unwrap().percent, 4_000_000);
    assert_eq!(
        revised[0].window.as_ref().unwrap().dividend_report_at,
        Some(at("14:18:00"))
    );
    assert_eq!(run("14:10:00", "14:12:00"), original);
}

#[test]
fn removes_known_delistings_and_distinguishes_missing_intermediate_and_reused_baseline() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let run = |effective, known| book.total_return_screen(query(effective, known)).unwrap();
    let before = run("14:20:00", "14:24:59");
    assert_eq!(before.len(), 2);
    assert_eq!(before[0].window.as_ref().unwrap().percent, 11_207_921);
    let after = run("14:20:00", "14:25:00");
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].listing.listing_id, "BETA-001");
    let interior = run("14:30:00", "14:34:59");
    assert_eq!(interior[0].status, Status::MissingInterior);
    assert_eq!(interior[0].missing_close_at, Some(at("14:25:00")));
    assert!(interior[0].baseline.is_some() && interior[0].current.is_some());
    assert!(run("14:30:00", "14:35:00").is_empty());
    let reused = run("14:45:00", "14:45:00");
    assert_eq!(reused[0].listing.listing_id, "BETA-002");
    assert_eq!(reused[0].status, Status::MissingBaseline);
    assert_eq!(reused[0].current.unwrap().ticks, 75_000_000);
}

#[test]
fn validates_exact_endpoints_and_isolates_corporate_actions_by_stable_listing() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    assert!(book
        .total_return_screen(query("14:09:59", "14:12:00"))
        .is_err());
    let foreign = DIVIDENDS.replace("USD", "EUR");
    let rows = book
        .total_return_screen(UniverseTotalReturnQuery {
            dividends_csv: Some(&foreign),
            ..query("14:10:00", "14:12:00")
        })
        .unwrap();
    assert_eq!(rows[1].status, Status::CurrencyMismatch);
    assert_eq!(rows[1].rank, None);
    let other = DIVIDENDS.replace("BETA-001", "BETA-002");
    let rows = book
        .total_return_screen(UniverseTotalReturnQuery {
            dividends_csv: Some(&other),
            ..query("14:10:00", "14:12:00")
        })
        .unwrap();
    assert_eq!(rows[0].window.as_ref().unwrap().percent, 12_000_000);
    assert_eq!(rows[0].window.as_ref().unwrap().dividend_count, 0);
    let invalid = SPLITS.replace("BETA-001", "UNKNOWN");
    assert!(book
        .total_return_screen(UniverseTotalReturnQuery {
            splits_csv: Some(&invalid),
            ..query("14:10:00", "14:12:00")
        })
        .is_err());
}
