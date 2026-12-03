use marketweft_core::{
    parse_exact_utc, parse_universe, research::universe_valuation_request,
    screen_universe_valuation, FinancialBook, ValuationScreenBasis as Basis,
    ValuationScreenMetric as Metric, ValuationScreenQuery, ValuationScreenStatus as Status,
};

const MEMBERSHIP: &str = include_str!("fixtures/synthetic-universe.csv");
const LINKS: &str = include_str!("fixtures/synthetic-universe-valuation-links.csv");
const FILINGS: &str = include_str!("fixtures/synthetic-universe-valuation-filings.csv");
const CAPS: &str = include_str!("fixtures/synthetic-universe-valuation-market-caps.csv");

fn second(time: &str) -> i64 {
    parse_exact_utc(&format!("2025-06-02T{time}Z")).unwrap()
}

fn query(effective: &str, known: &str, metric: Metric, basis: Basis) -> ValuationScreenQuery {
    ValuationScreenQuery {
        effective_at: second(effective),
        known_at: second(known),
        metric,
        basis,
    }
}

#[test]
fn ranks_effective_members_at_independent_filing_cap_and_issuer_cutoffs() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let financials = FinancialBook::parse(FILINGS, CAPS).unwrap();
    let screen = |effective, known| {
        screen_universe_valuation(
            &universe,
            &financials,
            LINKS,
            query(effective, known, Metric::PriceEarnings, Basis::Annual),
        )
        .unwrap()
    };
    let single = screen("14:05:00", "14:05:00");
    assert_eq!(single.len(), 1);
    assert_eq!(single[0].multiple_ticks, Some(10_000_000));
    let unmapped = screen("14:10:00", "14:10:00");
    assert_eq!(unmapped[1].membership.listing_id, "BETA-001");
    assert_eq!(unmapped[1].status, Status::MissingIssuer);
    assert!(unmapped[1].issuer_link.is_none());
    let unpriced = screen("14:10:00", "14:11:59");
    assert_eq!(unpriced[1].status, Status::MissingMarketCap);
    assert_eq!(unpriced[1].filings[0].source_id, "BETA-FY24");
    assert_eq!(
        unpriced[1].issuer_link.unwrap().observed_at,
        second("14:11:00")
    );
    let original = screen("14:10:00", "14:12:00");
    assert_eq!(original[0].membership.listing_id, "BETA-001");
    assert_eq!(original[0].multiple_ticks, Some(9_000_000));
    let revised_filing = screen("14:10:00", "14:18:00");
    assert_eq!(revised_filing[1].filings[0].source_id, "ALFA-RESTATED");
    assert_eq!(revised_filing[1].multiple_ticks, Some(15_000_000));
    let before_cap = screen("14:20:00", "14:22:59");
    assert_eq!(before_cap[0].membership.listing_id, "BETA-001");
    let tied = screen("14:20:00", "14:23:00");
    assert_eq!((tied[0].rank, tied[1].rank), (Some(1), Some(1)));
    assert_eq!(tied[0].membership.listing_id, "ALFA-001");
    assert_eq!(tied[1].market_cap.unwrap().source_id, "BETA-CAP-20-R1");
    let after_remove = screen("14:20:00", "14:25:00");
    assert_eq!(after_remove.len(), 1);
    assert_eq!(after_remove[0].membership.listing_id, "BETA-001");
    let link_withdrawal = screen("14:25:00", "14:25:00");
    assert_eq!(link_withdrawal[0].status, Status::MissingIssuer);
    assert_eq!(
        link_withdrawal[0].issuer_link.unwrap().observed_at,
        second("14:24:00")
    );
    assert_eq!(
        screen("14:30:00", "14:34:59")[0].status,
        Status::CurrencyMismatch
    );
    assert!(screen("14:30:00", "14:35:00").is_empty());
    let new = screen("14:45:00", "14:46:00");
    assert_eq!(new[0].membership.listing_id, "BETA-002");
    assert_eq!(new[0].filings[0].source_id, "GAMMA-FY24");
    assert_eq!(new[0].status, Status::NonPositiveDenominator);
    assert_eq!(screen("14:10:00", "14:12:00"), original);
}

#[test]
fn annual_and_trailing_share_financial_snapshot_amounts_and_coverage_reasons() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = FinancialBook::parse(FILINGS, CAPS).unwrap();
    let screen = |known, metric, basis| {
        screen_universe_valuation(
            &universe,
            &book,
            LINKS,
            query("14:10:00", known, metric, basis),
        )
        .unwrap()
    };
    let early = screen("14:14:59", Metric::PriceSales, Basis::Trailing);
    assert_eq!(early[0].status, Status::InsufficientQuarters);
    assert_eq!(early[0].filings.len(), 3);
    let mature = screen("14:15:00", Metric::PriceSales, Basis::Trailing);
    assert_eq!(mature[0].filings.len(), 4);
    assert_eq!(mature[0].denominator_ticks, Some(6_000_000_000_000_000));
    assert_eq!(mature[0].multiple_ticks, Some(2_000_000));
    assert_eq!(mature[1].status, Status::InsufficientQuarters);
    let latest_book = screen("14:12:00", Metric::PriceBook, Basis::Trailing);
    assert_eq!(latest_book[0].filings.len(), 1);
    assert_eq!(latest_book[0].filings[0].source_id, "ALFA-Q4");
    assert_eq!(latest_book[0].multiple_ticks, Some(4_000_000));
    let annual = screen("14:18:00", Metric::PriceBook, Basis::Annual);
    assert_eq!(annual[1].status, Status::MissingDenominator);
    assert_eq!(
        screen("14:14:59", Metric::PriceSales, Basis::Trailing),
        early
    );
}

#[test]
fn equal_display_rounding_does_not_turn_distinct_wide_ratios_into_a_tie() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let filings = FILINGS
        .replace(
            ",1200000000,3000000000,",
            ",100000000000000000000,3000000000,",
        )
        .replace(
            ",1000000000,2000000000,100000000",
            ",100000000000000000000,2000000000,100000000",
        );
    let caps = CAPS
        .replace("USD,12000000000\n", "USD,100000000000000000001\n")
        .replace("USD,9000000000\n", "USD,100000000000000000000\n");
    let book = FinancialBook::parse(&filings, &caps).unwrap();
    let rows = screen_universe_valuation(
        &universe,
        &book,
        LINKS,
        query("14:10:00", "14:12:00", Metric::PriceEarnings, Basis::Annual),
    )
    .unwrap();
    assert_eq!(rows[0].membership.listing_id, "BETA-001");
    assert_eq!((rows[0].rank, rows[1].rank), (Some(1), Some(2)));
    assert_eq!(rows[0].multiple_ticks, rows[1].multiple_ticks);
}

#[test]
fn native_frame_keeps_report_evidence_and_rejects_invalid_lengths_links_and_cutoffs() {
    let header = format!(
        "marketweft-universe-valuation\t1\t{}\t{}\t{}\t{}\t2025-06-02T14:20:00Z\t2025-06-02T14:23:00Z\tprice-earnings\tannual",
        MEMBERSHIP.len(), LINKS.len(), FILINGS.len(), CAPS.len(),
    );
    let request = format!("{header}\n{MEMBERSHIP}{LINKS}{FILINGS}{CAPS}");
    let result = universe_valuation_request(request.as_bytes()).unwrap();
    assert!(result.starts_with("marketweft-universe-valuation\t1\tDEMO-BASKET\nH\t"));
    assert!(result.contains("BETA-CAP-20-R1"));
    assert!(result.contains("\nF\tALFA-RESTATED\t"));
    assert!(universe_valuation_request(request.trim_end().as_bytes()).is_err());
    assert!(
        universe_valuation_request(request.replace("T14:20:00Z", " 14:20:00Z").as_bytes()).is_err()
    );
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let financials = FinancialBook::parse(FILINGS, CAPS).unwrap();
    let duplicate = format!("{LINKS}{}", LINKS.lines().nth(1).unwrap());
    let run = |links| {
        screen_universe_valuation(
            &universe,
            &financials,
            links,
            query("14:20:00", "14:22:59", Metric::PriceEarnings, Basis::Annual),
        )
    };
    assert!(run(&duplicate).is_err());
    assert!(run(&LINKS.replace("BETA-001", "UNKNOWN")).is_err());
}
