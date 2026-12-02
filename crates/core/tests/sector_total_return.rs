use marketweft_core::{
    parse_exact_utc, parse_universe, PriceBook, UniverseTotalReturnQuery, UniverseTotalReturnStatus,
};

const MEMBERSHIP: &str = include_str!("fixtures/synthetic-universe.csv");
const PRICES: &str = include_str!("fixtures/synthetic-universe-total-return-prices.csv");
const CALENDAR: &str = include_str!("fixtures/synthetic-universe-total-return-calendar.csv");
const SPLITS: &str = include_str!("fixtures/synthetic-universe-total-return-splits.csv");
const DIVIDENDS: &str = include_str!("fixtures/synthetic-universe-total-return-dividends.csv");
const WITHHOLDING: &str =
    include_str!("fixtures/synthetic-universe-net-total-return-dividends.csv");
const SECTORS: &str = include_str!("fixtures/synthetic-universe-sectors.csv");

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
fn heatmap_replays_revised_members_and_classifications_with_exact_weight_coverage() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, PRICES).unwrap();
    let run = |effective, known| {
        prices
            .sector_total_return_heatmap(SECTORS, query(effective, known))
            .unwrap()
    };
    assert_eq!(run("14:05:00", "14:05:00").known_weight, 600_000);
    let pending = run("14:10:00", "14:11:59");
    assert_eq!(
        (
            pending.known_weight,
            pending.covered_weight,
            pending.contribution
        ),
        (1_000_000, 600_000, Some(1_200_000))
    );
    let financials = &pending.groups[1];
    assert_eq!(financials.sector.as_deref(), Some("Financials"));
    assert_eq!(financials.breadth.missing, 1);
    assert_eq!(
        financials.listings[0].ranking.status,
        UniverseTotalReturnStatus::MissingTarget
    );
    assert_eq!(
        financials.listings[0]
            .classification
            .as_ref()
            .unwrap()
            .observed_at,
        at("14:09:00")
    );
    assert_eq!(financials.weighted_return, None);

    let arrived = run("14:10:00", "14:12:00");
    let beta = &arrived.groups[1].listings[0];
    assert_eq!(
        (
            arrived.covered_weight,
            arrived.contribution,
            arrived.breadth.advancing
        ),
        (1_000_000, Some(6_400_000), 2)
    );
    assert_eq!(arrived.groups[1].weighted_return, Some(13_000_000));
    assert_eq!(
        (beta.ranking.rank, beta.contribution),
        (Some(1), Some(5_200_000))
    );
    assert_eq!(beta.ranking.current.unwrap().observed_at, at("14:12:00"));

    let repriced = run("14:10:00", "14:16:00");
    assert_eq!(repriced.groups.len(), 1);
    assert_eq!(repriced.groups[0].sector.as_deref(), Some("Technology"));
    assert_eq!(repriced.groups[0].weighted_return, Some(2_000_000));
    assert_eq!(
        repriced.groups[0].listings[1]
            .classification
            .as_ref()
            .unwrap()
            .observed_at,
        at("14:16:00")
    );
    assert_eq!(repriced.groups[0].listings[1].ranking.rank, Some(1));
    let dividend = run("14:10:00", "14:18:00");
    assert_eq!(dividend.groups[0].weighted_return, Some(2_800_000));
    assert_eq!(
        dividend.groups[0].listings[0].ranking.listing.listing_id,
        "BETA-001"
    );

    assert_eq!(run("14:20:00", "14:24:59").contribution, Some(6_883_168));
    let removed = run("14:20:00", "14:25:00");
    assert_eq!(
        (
            removed.known_weight,
            removed.covered_weight,
            removed.contribution
        ),
        (400_000, 400_000, Some(11_207_921))
    );
    let gap = run("14:30:00", "14:34:59");
    assert_eq!(
        (gap.known_weight, gap.covered_weight, gap.contribution),
        (400_000, 0, None)
    );
    assert_eq!(gap.breadth.missing, 1);
    let listing = &gap.groups[0].listings[0].ranking;
    assert_eq!(listing.missing_close_at, Some(at("14:25:00")));
    assert!(listing.baseline.is_some() && listing.current.is_some());
    assert!(run("14:30:00", "14:35:00").groups.is_empty());
    let reused = run("14:45:00", "14:45:00");
    assert_eq!(reused.groups[0].sector, None);
    assert_eq!(
        reused.groups[0].listings[0].ranking.listing.listing_id,
        "BETA-002"
    );
    assert!(reused.groups[0].listings[0].classification.is_none());
    assert_eq!(run("14:10:00", "14:11:59"), pending);
}

#[test]
fn net_heatmap_keeps_unknown_withholding_in_known_weight_and_replays_revisions() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, PRICES).unwrap();
    let net_query = |effective, known| UniverseTotalReturnQuery {
        dividends_csv: Some(WITHHOLDING),
        ..query(effective, known)
    };
    let net = |effective, known| {
        prices
            .sector_net_total_return_heatmap(SECTORS, net_query(effective, known))
            .unwrap()
    };
    assert_eq!(net("14:05:00", "14:05:00").known_weight, 600_000);
    let missing_price = net("14:10:00", "14:11:59");
    let beta = &missing_price.groups[1].listings[0].ranking;
    assert_eq!(beta.status, UniverseTotalReturnStatus::MissingTarget);
    assert_eq!(beta.missing_close_at, Some(at("14:10:00")));
    assert_eq!(beta.missing_withholding_at, None);

    let missing_terms = net("14:10:00", "14:12:00");
    let financials = &missing_terms.groups[1];
    let beta = &financials.listings[0];
    assert_eq!(financials.sector.as_deref(), Some("Financials"));
    assert_eq!(
        (financials.known_weight, financials.covered_weight),
        (400_000, 0)
    );
    assert_eq!(
        (financials.weighted_return, beta.contribution),
        (None, None)
    );
    assert_eq!(
        beta.ranking.status,
        UniverseTotalReturnStatus::MissingWithholding
    );
    assert_eq!(beta.ranking.missing_withholding_at, Some(at("14:10:00")));
    assert_eq!(beta.ranking.current.unwrap().ticks, 28_000_000);
    assert_eq!(
        (missing_terms.covered_weight, missing_terms.contribution),
        (600_000, Some(1_200_000))
    );

    let covered = net("14:10:00", "14:13:00");
    assert_eq!(
        (covered.covered_weight, covered.contribution),
        (1_000_000, Some(6_240_000))
    );
    assert_eq!(covered.groups[1].listings[0].contribution, Some(5_040_000));
    assert_eq!(covered.groups[1].listings[0].ranking.rank, Some(1));
    let tie = net("14:10:00", "14:16:00");
    assert_eq!(tie.groups.len(), 1);
    assert_eq!(tie.groups[0].weighted_return, Some(2_000_000));
    assert_eq!(tie.groups[0].listings[1].ranking.rank, Some(1));
    assert_eq!(
        tie.groups[0].listings[1]
            .classification
            .as_ref()
            .unwrap()
            .observed_at,
        at("14:16:00")
    );
    let revised = net("14:10:00", "14:18:00");
    assert_eq!(revised.groups[0].weighted_return, Some(1_840_000));
    assert_eq!(revised.groups[0].listings[1].contribution, Some(640_000));
    assert_eq!(revised.groups[0].listings[1].ranking.rank, Some(2));
    let gross = prices
        .sector_total_return_heatmap(SECTORS, net_query("14:10:00", "14:18:00"))
        .unwrap();
    assert_eq!(gross.groups[0].weighted_return, Some(2_800_000));
    assert_eq!(net("14:10:00", "14:19:00").contribution, Some(1_600_000));
    let withdrawn = net("14:10:00", "14:21:00");
    assert_eq!(
        (withdrawn.covered_weight, withdrawn.contribution),
        (600_000, Some(1_200_000))
    );
    assert_eq!(
        withdrawn.groups[0].listings[1]
            .ranking
            .missing_withholding_at,
        Some(at("14:10:00"))
    );
    assert_eq!(net("14:10:00", "14:23:00").contribution, Some(2_560_000));
    assert_eq!(net("14:20:00", "14:25:00").known_weight, 400_000);
    let gap = net("14:30:00", "14:34:59");
    assert_eq!(
        gap.groups[0].listings[0].ranking.missing_close_at,
        Some(at("14:25:00"))
    );
    assert_eq!(gap.contribution, None);
    assert!(net("14:30:00", "14:35:00").groups.is_empty());
    assert_eq!(
        net("14:45:00", "14:45:00").groups[0].listings[0]
            .ranking
            .listing
            .listing_id,
        "BETA-002"
    );
    assert_eq!(net("14:10:00", "14:12:00"), missing_terms);
}

#[test]
fn net_comparison_preserves_independent_vintages_and_matches_the_single_snapshot_wire() {
    use marketweft_core::{
        research::{compare_sector_net_total_return_request, sector_net_total_return_request},
        ScreenCutoff,
    };
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, PRICES).unwrap();
    let net = |(effective, known)| UniverseTotalReturnQuery {
        dividends_csv: Some(WITHHOLDING),
        ..query(effective, known)
    };
    let run = |before, after: (&str, &str)| {
        prices
            .compare_sector_net_total_return_heatmaps(
                SECTORS,
                net(before),
                ScreenCutoff {
                    effective_at: at(after.0),
                    known_at: at(after.1),
                },
            )
            .unwrap()
    };
    let early = ("14:10:00", "14:12:00");
    let revised = ("14:10:00", "14:18:00");
    let original = run(early, revised);
    assert_eq!(original.before.contribution, Some(1_200_000));
    assert_eq!(original.after.contribution, Some(1_840_000));
    let before = &original.before.groups[1].listings[0].ranking;
    assert_eq!(before.missing_withholding_at, Some(at("14:10:00")));
    assert!(before.missing_close_at.is_none() && before.rank.is_none());
    let after = &original.after.groups[0].listings[1].ranking;
    assert_eq!(after.rank, Some(2));
    assert_eq!(
        after.window.as_ref().unwrap().dividend_report_at,
        Some(at("14:18:00"))
    );
    let reversed = run(revised, early);
    assert_eq!(
        (reversed.before, reversed.after),
        (original.after, original.before)
    );
    let gap = run(("14:30:00", "14:34:59"), ("14:30:00", "14:35:00"));
    assert_eq!(
        gap.before.groups[0].listings[0].ranking.missing_close_at,
        Some(at("14:25:00"))
    );
    assert!(gap.after.groups.is_empty());
    let reused = run(early, ("14:45:00", "14:45:00"));
    assert_eq!(
        reused.after.groups[0].listings[0]
            .ranking
            .listing
            .listing_id,
        "BETA-002"
    );

    let parts = [SECTORS, MEMBERSHIP, PRICES, CALENDAR, SPLITS, WITHHOLDING];
    let sizes = parts.map(|part| part.len().to_string()).join("\t");
    let payload = parts.concat();
    let wire = |protocol: &str, cutoffs: &[&str]| {
        let cutoffs = ["14:00:00"]
            .into_iter()
            .chain(cutoffs.iter().copied())
            .map(|time| format!("2025-06-02T{time}Z"))
            .collect::<Vec<_>>()
            .join("\t");
        format!("{protocol}\t1\t{sizes}\t{cutoffs}\tUSD\n{payload}")
    };
    let pair = "marketweft-sector-net-total-return-comparison";
    let request = wire(pair, &[early.0, early.1, revised.0, revised.1]);
    let output = compare_sector_net_total_return_request(request.as_bytes()).unwrap();
    assert!(output.starts_with(&format!("{pair}\t1\tDEMO-BASKET\nC\t")));
    let (before, after) = output
        .splitn(3, '\n')
        .nth(2)
        .unwrap()
        .split_once("\n\n")
        .unwrap();
    for (times, side) in [(early, format!("{before}\n")), (revised, after.to_owned())] {
        let request = wire("marketweft-sector-net-total-return", &[times.0, times.1]);
        let expected = sector_net_total_return_request(request.as_bytes()).unwrap();
        assert_eq!(side, expected.splitn(3, '\n').nth(2).unwrap());
    }
    let short = wire(pair, &[early.0, early.1]);
    assert!(compare_sector_net_total_return_request(short.as_bytes()).is_err());
    assert!(
        marketweft_core::research::compare_sector_total_return_request(request.as_bytes()).is_err()
    );
}

#[test]
fn weighs_the_full_index_before_rounding_and_distinguishes_zero_from_missing() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let raw = concat!(
        "universe,listing_id,price_at,observed_at,close\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,200\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:05:00Z,2025-06-02T14:05:00Z,200\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:10:00Z,2025-06-02T14:10:00Z,200.000001\n",
        "DEMO-BASKET,BETA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,200\n",
        "DEMO-BASKET,BETA-001,2025-06-02T14:05:00Z,2025-06-02T14:05:00Z,200\n",
        "DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:10:00Z,200\n",
    );
    let prices = PriceBook::parse(&universe, raw).unwrap();
    let sectors = concat!(
        "universe,listing_id,effective_at,observed_at,sector,weight\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,Technology,0.5\n",
        "DEMO-BASKET,BETA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,Technology,0.5\n",
    );
    let price_only = || UniverseTotalReturnQuery {
        splits_csv: None,
        dividends_csv: None,
        ..query("14:10:00", "14:10:00")
    };
    let map = prices
        .sector_total_return_heatmap(sectors, price_only())
        .unwrap();
    assert_eq!(
        prices
            .sector_net_total_return_heatmap(sectors, price_only())
            .unwrap(),
        map
    );
    assert_eq!(
        map.groups[0].listings[0]
            .ranking
            .window
            .as_ref()
            .unwrap()
            .percent,
        1
    );
    assert_eq!(map.groups[0].weighted_return, Some(0));
    assert_eq!(map.contribution, Some(0));
    assert_eq!(map.breadth.advancing, 1);
    assert_eq!(map.breadth.unchanged, 1);
    assert_eq!(map.groups[0].listings[0].contribution, Some(0));

    let excluded = sectors
        .replacen("Technology,0.5", "Technology,0", 1)
        .replace("Technology,0.5", "Technology,");
    let empty = prices
        .sector_total_return_heatmap(&excluded, price_only())
        .unwrap();
    assert_eq!(empty.known_weight, 0);
    assert_eq!(empty.covered_weight, 0);
    assert_eq!(empty.contribution, None);
    assert_eq!(empty.breadth, map.breadth);
    assert_eq!(
        empty.groups[0].listings[0]
            .classification
            .as_ref()
            .unwrap()
            .weight,
        Some(0)
    );
    assert_eq!(
        empty.groups[0].listings[1]
            .classification
            .as_ref()
            .unwrap()
            .weight,
        None
    );
}

#[test]
fn native_gross_sector_protocol_retains_totals_rank_evidence_and_validates_framing() {
    use marketweft_core::research::sector_total_return_request as run;
    let parts = [SECTORS, MEMBERSHIP, PRICES, CALENDAR, SPLITS, DIVIDENDS];
    let request = |sizes: [usize; 6], payload: String| {
        let [sector, membership, prices, calendar, splits, dividends] = sizes;
        format!(
            "marketweft-sector-total-return\t1\t{sector}\t{membership}\t{prices}\t{calendar}\t{splits}\t{dividends}\t2025-06-02T14:00:00Z\t2025-06-02T14:10:00Z\t2025-06-02T14:12:00Z\tUSD\n{payload}"
        )
    };
    let good = request(parts.map(str::len), parts.concat());
    let output = run(good.as_bytes()).unwrap();
    let lines: Vec<_> = output.lines().collect();
    assert_eq!(lines[0], "marketweft-sector-total-return\t1\tDEMO-BASKET");
    assert_eq!(
        lines[1],
        format!(
            "H\t{}\t{}\t{}\tUSD",
            at("14:00:00"),
            at("14:10:00"),
            at("14:12:00")
        )
    );
    assert_eq!(lines[2], "H\t1000000\t1000000\t6400000\t2\t0\t0\t0\t2");
    assert_eq!(
        lines[5],
        "S\tFinancials\t400000\t400000\t13000000\t5200000\t1\t0\t0\t0\t1"
    );
    let beta: Vec<_> = lines[6].split('\t').collect();
    assert_eq!(beta.len(), 21);
    assert_eq!(beta[3], at("14:09:00").to_string());
    assert_eq!(
        &beta[4..8],
        &["5200000", "BETA-001", "DEMO:BETA", "BETA-JOIN"]
    );
    assert_eq!(&beta[15..19], &["113000000000000", "13000000", "1", "1"]);
    for bad in [
        good.replacen("\t1\t", "\t2\t", 1),
        good.replacen("\tUSD\n", "\tUSD\textra\n", 1),
        good.clone() + "extra",
        good[..good.len() - 1].into(),
    ] {
        assert!(run(bad.as_bytes()).is_err());
    }
    let mut oversized = parts.map(str::len);
    oversized[0] = (1 << 20) + 1;
    assert!(run(request(oversized, parts.concat()).as_bytes()).is_err());
    let unicode = format!("\u{feff}{SECTORS}");
    let parts = [
        unicode.as_str(),
        MEMBERSHIP,
        PRICES,
        CALENDAR,
        SPLITS,
        DIVIDENDS,
    ];
    let sizes = parts.map(str::len);
    assert_eq!(
        run(request(sizes, parts.concat()).as_bytes()).unwrap(),
        output
    );
    let mut broken = sizes;
    broken[1] += broken[0] - 1;
    broken[0] = 1;
    assert!(run(request(broken, parts.concat()).as_bytes())
        .unwrap_err()
        .contains("sector CSV boundary"));
}

#[test]
fn gross_sector_comparison_uses_independent_cutoffs_and_preserves_both_wire_snapshots() {
    use marketweft_core::{
        research::{compare_sector_total_return_request, sector_total_return_request},
        ScreenCutoff,
    };
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, PRICES).unwrap();
    let run = |before: (&str, &str), after: (&str, &str)| {
        prices
            .compare_sector_total_return_heatmaps(
                SECTORS,
                query(before.0, before.1),
                ScreenCutoff {
                    effective_at: at(after.0),
                    known_at: at(after.1),
                },
            )
            .unwrap()
    };
    let early = ("14:10:00", "14:11:59");
    let original = ("14:10:00", "14:12:00");
    let revised = ("14:10:00", "14:18:00");
    let paired = run(original, revised);
    assert_eq!(paired.before.contribution, Some(6_400_000));
    assert_eq!(
        paired.before.groups[1].sector.as_deref(),
        Some("Financials")
    );
    assert_eq!(paired.after.groups[0].sector.as_deref(), Some("Technology"));
    assert_eq!(paired.after.contribution, Some(2_800_000));
    let reversed = run(revised, original);
    assert_eq!(reversed.before, paired.after);
    assert_eq!(reversed.after, paired.before);
    let late_close = run(early, original);
    assert_eq!(late_close.before.breadth.missing, 1);
    assert_eq!(late_close.after, paired.before);
    let gap = run(("14:30:00", "14:34:59"), ("14:30:00", "14:35:00"));
    assert_eq!(gap.before.breadth.missing, 1);
    assert!(gap.before.contribution.is_none() && gap.after.groups.is_empty());
    let reused = run(original, ("14:45:00", "14:45:00"));
    assert_eq!(
        reused.after.groups[0].listings[0]
            .ranking
            .listing
            .listing_id,
        "BETA-002"
    );

    let parts = [SECTORS, MEMBERSHIP, PRICES, CALENDAR, SPLITS, DIVIDENDS];
    let sizes = parts.map(|data| data.len().to_string()).join("\t");
    let content = parts.concat();
    let wire = |tag: &str, cutoffs: &[&str]| {
        let times = ["14:00:00"]
            .into_iter()
            .chain(cutoffs.iter().copied())
            .map(|time| format!("2025-06-02T{time}Z"))
            .collect::<Vec<_>>()
            .join("\t");
        format!("{tag}\t1\t{sizes}\t{times}\tUSD\n{content}")
    };
    let request = wire(
        "marketweft-sector-total-return-comparison",
        &[original.0, original.1, revised.0, revised.1],
    );
    let output = compare_sector_total_return_request(request.as_bytes()).unwrap();
    let (header, body) = output.split_once('\n').unwrap();
    assert_eq!(
        header,
        "marketweft-sector-total-return-comparison\t1\tDEMO-BASKET"
    );
    let (echo, body) = body.split_once('\n').unwrap();
    assert_eq!(
        echo,
        format!(
            "C\t{}\t{}\t{}\t{}\t{}\tUSD",
            at("14:00:00"),
            at(original.0),
            at(original.1),
            at(revised.0),
            at(revised.1)
        )
    );
    let (before, after) = body.split_once("\n\n").unwrap();
    for (cutoff, snapshot) in [
        (original, format!("{before}\n")),
        (revised, after.to_owned()),
    ] {
        let one = wire("marketweft-sector-total-return", &[cutoff.0, cutoff.1]);
        let single = sector_total_return_request(one.as_bytes()).unwrap();
        assert_eq!(snapshot, single.splitn(3, '\n').nth(2).unwrap());
    }
    for broken in [
        request.replace("\t2025-06-02T14:18:00Z", ""),
        request.replace("14:18:00Z", "14:18:00+00:00"),
        request.replace("\tUSD\n", "\tUSD\textra\n"),
        request.replace(
            "14:10:00Z\t2025-06-02T14:18:00Z",
            "14:10:01Z\t2025-06-02T14:18:00Z",
        ),
    ] {
        assert!(compare_sector_total_return_request(broken.as_bytes()).is_err());
    }
}
