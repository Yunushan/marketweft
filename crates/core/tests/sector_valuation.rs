use marketweft_core::{
    parse_exact_utc, parse_universe, research::sector_valuation_request, screen_sector_valuation,
    FinancialBook, ValuationScreenBasis as Basis, ValuationScreenMetric as Metric,
    ValuationScreenQuery, ValuationScreenStatus as Status,
};

const MEMBERSHIP: &str = include_str!("fixtures/synthetic-universe.csv");
const LINKS: &str = include_str!("fixtures/synthetic-universe-valuation-links.csv");
const FILINGS: &str = include_str!("fixtures/synthetic-universe-valuation-filings.csv");
const CAPS: &str = include_str!("fixtures/synthetic-universe-valuation-market-caps.csv");
const SECTORS: &str = include_str!("fixtures/synthetic-universe-sectors.csv");

fn second(time: &str) -> i64 {
    parse_exact_utc(&format!("2025-06-02T{time}Z")).unwrap()
}

fn query(effective: &str, known: &str) -> ValuationScreenQuery {
    ValuationScreenQuery {
        effective_at: second(effective),
        known_at: second(known),
        metric: Metric::PriceEarnings,
        basis: Basis::Annual,
    }
}

#[test]
fn classifies_only_active_members_and_ranks_peers_at_the_knowledge_cutoff() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = FinancialBook::parse(FILINGS, CAPS).unwrap();
    let screen = |effective, known| {
        screen_sector_valuation(&universe, &book, LINKS, SECTORS, query(effective, known)).unwrap()
    };
    let before_add = screen("14:05:00", "14:05:00");
    assert_eq!((before_add.member_count, before_add.covered_count), (1, 1));
    let missing = screen("14:10:00", "14:11:59");
    assert_eq!((missing.member_count, missing.covered_count), (2, 1));
    let financials = &missing.groups[0];
    assert_eq!(financials.sector.as_deref(), Some("Financials"));
    assert_eq!(
        (financials.covered_count, financials.median_ticks),
        (0, None)
    );
    assert_eq!(
        financials.listings[0].ranking.status,
        Status::MissingMarketCap
    );
    assert_eq!(financials.listings[0].sector_rank, None);
    let reported = screen("14:10:00", "14:12:00");
    assert_eq!(reported.groups[0].median_ticks, Some(9_000_000));
    assert_eq!(reported.groups[1].median_ticks, Some(10_000_000));
    let moved = screen("14:10:00", "14:16:00");
    assert_eq!(moved.groups.len(), 1);
    let technology = &moved.groups[0];
    assert_eq!(technology.sector.as_deref(), Some("Technology"));
    assert_eq!(technology.median_ticks, Some(9_500_000));
    let beta = &technology.listings[0];
    assert_eq!(beta.sector_rank, Some(1));
    assert_eq!(
        beta.classification.as_ref().unwrap().observed_at,
        second("14:16:00")
    );
    assert_eq!(technology.listings[1].sector_rank, Some(2));
    assert_eq!(
        screen("14:10:00", "14:18:00").groups[0].median_ticks,
        Some(12_000_000)
    );
    let tied = screen("14:20:00", "14:23:00");
    assert_eq!(tied.groups[0].median_ticks, Some(15_000_000));
    assert!(tied.groups[0]
        .listings
        .iter()
        .all(|row| row.sector_rank == Some(1)));
    let removal = screen("14:20:00", "14:25:00");
    assert_eq!(removal.groups[0].listings.len(), 1);
    assert_eq!(
        removal.groups[0].listings[0].ranking.membership.listing_id,
        "BETA-001"
    );
    assert!(screen("14:30:00", "14:35:00").groups.is_empty());
    let reused = screen("14:45:00", "14:46:00");
    assert_eq!(
        reused.groups[0].listings[0].ranking.membership.listing_id,
        "BETA-002"
    );
    assert_eq!(screen("14:10:00", "14:11:59"), missing);
}

#[test]
fn keeps_unclassified_valuations_visible_and_rounds_even_medians_once() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = FinancialBook::parse(FILINGS, CAPS).unwrap();
    let sectors =
        format!("{SECTORS}DEMO-BASKET,BETA-001,2025-06-02T14:20:00Z,2025-06-02T14:22:00Z,,0.4\n");
    let report = screen_sector_valuation(
        &universe,
        &book,
        LINKS,
        &sectors,
        query("14:20:00", "14:22:00"),
    )
    .unwrap();
    let unclassified = &report.groups[1];
    assert!(unclassified.sector.is_none());
    assert_eq!(
        (unclassified.covered_count, unclassified.median_ticks),
        (1, None)
    );
    assert_eq!(unclassified.listings[0].sector_rank, None);
    assert_eq!(unclassified.listings[0].ranking.rank, Some(1));
    assert_eq!(
        unclassified.listings[0]
            .classification
            .as_ref()
            .unwrap()
            .observed_at,
        second("14:22:00")
    );

    let filings = FILINGS.replace(",1200000000,3000000000,", ",1000000000,3000000000,");
    let caps = CAPS
        .replace("14:10:00Z,USD,12000000000", "14:10:00Z,USD,1000000010")
        .replace("14:12:00Z,USD,9000000000", "14:12:00Z,USD,1000000510");
    let book = FinancialBook::parse(&filings, &caps).unwrap();
    let exact = screen_sector_valuation(
        &universe,
        &book,
        LINKS,
        SECTORS,
        query("14:10:00", "14:16:00"),
    )
    .unwrap();
    let technology = &exact.groups[0];
    assert_eq!(
        technology.listings[0].ranking.multiple_ticks,
        Some(1_000_000)
    );
    assert_eq!(
        technology.listings[1].ranking.multiple_ticks,
        Some(1_000_001)
    );
    assert_eq!(technology.median_ticks, Some(1_000_000));
}

#[test]
fn native_frame_keeps_classifications_separate_from_global_rank_rows() {
    let header = format!(
        "marketweft-sector-valuation\t1\t{}\t{}\t{}\t{}\t{}\t2025-06-02T14:10:00Z\t2025-06-02T14:12:00Z\tprice-earnings\tannual",
        SECTORS.len(), MEMBERSHIP.len(), LINKS.len(), FILINGS.len(), CAPS.len(),
    );
    let request = format!("{header}\n{SECTORS}{MEMBERSHIP}{LINKS}{FILINGS}{CAPS}");
    let output = sector_valuation_request(request.as_bytes()).unwrap();
    assert!(output.starts_with("marketweft-sector-valuation\t1\tDEMO-BASKET\nH\t"));
    assert!(output.contains("\nG\tFinancials\t1\t1\t9000000\nG\tTechnology\t1\t1\t10000000\n"));
    assert!(output.contains("\nS\tFinancials\t1\t"));
    assert!(output.find("\nR\tBETA-001\t").unwrap() < output.find("\nR\tALFA-001\t").unwrap());
    assert!(sector_valuation_request(request.trim_end().as_bytes()).is_err());
    let invalid = request.replace(
        "DEMO-BASKET,BETA-001,2025-06-02T14:05",
        "WRONG-BOOK,BETA-001,2025-06-02T14:05",
    );
    assert!(sector_valuation_request(invalid.as_bytes()).is_err());
}
