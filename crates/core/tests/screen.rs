use marketweft_core::{
    parse_exact_utc, parse_universe,
    research::{
        market_breadth_series_request, screen_universe_report_request, screen_universe_request,
    },
    MarketBreadth, PriceBook, ScreenRow,
};
use std::{
    io::Write,
    process::{Command, Stdio},
};

const MEMBERSHIP: &str = include_str!("fixtures/synthetic-universe.csv");
const PRICES: &str = include_str!("fixtures/synthetic-universe-prices.csv");
const WITHDRAWALS: &str = include_str!("fixtures/synthetic-universe-close-withdrawals.csv");
const HEADER: &str = "universe,listing_id,price_at,observed_at,close";

fn ranks<'a>(rows: &[ScreenRow<'a>]) -> Vec<(&'a str, Option<usize>, Option<i128>)> {
    rows.iter()
        .map(|row| (row.listing.listing_id.as_str(), row.rank, row.return_units))
        .collect()
}

#[test]
fn screen_tracks_membership_and_never_uses_a_close_before_observation() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, PRICES).unwrap();
    let start = universe.checkpoints()[0];
    let query = |end: i64, known: i64| prices.screen(start, start + end, start + known).unwrap();
    assert_eq!(
        ranks(&query(300, 300)),
        [("ALFA-001", Some(1), Some(10_000))]
    );
    let added = query(600, 719);
    assert_eq!(
        ranks(&added),
        [
            ("ALFA-001", Some(1), Some(20_000)),
            ("BETA-001", None, None)
        ]
    );
    assert_eq!(added[1].baseline.unwrap().ticks, 50_000_000);
    assert_eq!(added[1].current, None);
    let now_known = query(600, 720);
    assert_eq!(
        ranks(&now_known),
        [
            ("BETA-001", Some(1), Some(120_000)),
            ("ALFA-001", Some(2), Some(20_000))
        ]
    );
    assert_eq!(now_known[0].current.unwrap().observed_at, start + 720);
    let corrected = query(600, 960);
    assert_eq!(
        ranks(&corrected),
        [
            ("ALFA-001", Some(1), Some(20_000)),
            ("BETA-001", Some(2), Some(10_000))
        ]
    );
    assert_eq!(corrected[1].current.unwrap().ticks, 50_500_000);
    assert_eq!(
        ranks(&query(1200, 1499)),
        [
            ("BETA-001", Some(1), Some(80_000)),
            ("ALFA-001", Some(2), Some(40_000))
        ]
    );
    assert_eq!(
        ranks(&query(1200, 1500)),
        [("BETA-001", Some(1), Some(80_000))]
    );
    assert!(query(2100, 2100).is_empty());
    let relisted = query(2700, 2700);
    assert_eq!(ranks(&relisted), [("BETA-002", None, None)]);
    assert_eq!(relisted[0].baseline, None);
    assert_eq!(relisted[0].current.unwrap().ticks, 75_000_000);
    assert_eq!(query(3000, 3000)[1].current, None);
    assert_eq!(query(600, 719), added);
    assert!(prices.screen(start + 1, start, start + 10_000).is_err());
}

#[test]
fn exact_close_withdrawals_preserve_membership_breadth_and_rewind() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, WITHDRAWALS).unwrap();
    let at = |value| parse_exact_utc(value).unwrap();
    let base = at("2025-06-02T14:00:00Z");
    let effective = at("2025-06-02T14:10:00Z");
    let screen = |time| prices.screen(base, effective, at(time)).unwrap();
    let original = screen("2025-06-02T14:12:00Z");
    assert_eq!(ranks(&original)[0], ("BETA-001", Some(1), Some(120_000)));
    let before = screen("2025-06-02T14:16:59Z");
    assert_eq!(ranks(&before)[1], ("BETA-001", Some(2), Some(10_000)));
    let withdrawn = screen("2025-06-02T14:17:00Z");
    assert_eq!(ranks(&withdrawn)[1], ("BETA-001", None, None));
    assert_eq!(withdrawn[1].current, None);
    assert_eq!(withdrawn[1].baseline.unwrap().ticks, 50_000_000);
    assert_eq!(
        withdrawn[1].current_withdrawn_at,
        Some(at("2025-06-02T14:17:00Z"))
    );
    let breadth = MarketBreadth::from_screen(&withdrawn);
    assert_eq!((breadth.advancing, breadth.missing), (1, 1));
    let replacement = screen("2025-06-02T14:18:00Z");
    assert_eq!(ranks(&replacement)[0], ("BETA-001", Some(1), Some(140_000)));
    assert_eq!(replacement[0].current_withdrawn_at, None);
    let base_gap = screen("2025-06-02T14:19:00Z");
    assert_eq!(
        base_gap[1].baseline_withdrawn_at,
        Some(at("2025-06-02T14:19:00Z"))
    );
    assert_eq!(base_gap[1].current.unwrap().ticks, 57_000_000);
    let withdrew = at("2025-06-02T14:17:00Z");
    let same_close = prices.screen(effective, effective, withdrew).unwrap();
    assert_eq!(same_close[1].baseline_withdrawn_at, Some(withdrew));
    assert_eq!(same_close[1].current_withdrawn_at, Some(withdrew));
    let restored = screen("2025-06-02T14:21:00Z");
    assert_eq!(ranks(&restored)[0], ("BETA-001", Some(1), Some(117_647)));
    assert_eq!(screen("2025-06-02T14:12:00Z"), original);

    let target = at("2025-06-02T14:20:00Z");
    let before_removal = prices
        .screen(base, target, at("2025-06-02T14:24:59Z"))
        .unwrap();
    let after_removal = prices
        .screen(base, target, at("2025-06-02T14:25:00Z"))
        .unwrap();
    assert_eq!(before_removal.len(), 2);
    assert_eq!(after_removal.len(), 1);
    assert_eq!(after_removal[0].listing.listing_id, "BETA-001");
}

#[test]
fn withdrawal_import_rejects_supplied_close_unknown_action_and_duplicate_reports() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    for (invalid, message) in [
        (WITHDRAWALS.replace("withdraw,\n", "withdraw,1\n"), "Leave the close empty"),
        (WITHDRAWALS.replace("withdraw,\n", "remove,\n"), "Use upsert or withdraw"),
        (format!("{WITHDRAWALS}DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:17:00Z,upsert,57\n"),
         "Duplicate observation"),
    ] {
        assert!(PriceBook::parse(&universe, &invalid).unwrap_err().contains(message));
    }
}

#[test]
fn market_breadth_replays_late_closes_revisions_delistings_and_rewind() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, PRICES).unwrap();
    let start = universe.checkpoints()[0];
    let report = |base, end, known| {
        MarketBreadth::from_screen(
            &prices
                .screen(start + base, start + end, start + known)
                .unwrap(),
        )
    };
    let check = |breadth: MarketBreadth, expected, net| {
        assert_eq!(
            [
                breadth.advancing,
                breadth.declining,
                breadth.unchanged,
                breadth.missing
            ],
            expected
        );
        assert_eq!(breadth.net_advances(), net);
    };
    check(report(0, 0, 0), [0, 0, 1, 0], Some(0));
    check(report(0, 300, 300), [1, 0, 0, 0], Some(1));
    let pending = report(0, 600, 719);
    check(pending, [1, 0, 0, 1], Some(1));
    check(report(0, 600, 720), [2, 0, 0, 0], Some(2));
    check(report(600, 1200, 900), [0, 0, 0, 2], None);
    let both = report(600, 1200, 1499);
    check(both, [2, 0, 0, 0], Some(2));
    check(report(600, 1200, 1500), [1, 0, 0, 0], Some(1));
    check(report(1200, 1500, 1500), [0, 1, 0, 0], Some(-1));
    check(report(0, 2100, 2100), [0, 0, 0, 0], None);
    check(report(0, 2700, 2700), [0, 0, 0, 1], None);
    let late = PRICES.replace("2025-06-02T14:16:00Z,50.5", "2025-06-02T14:24:00Z,50.5");
    let delayed_prices = PriceBook::parse(&universe, &late).unwrap();
    let delayed = |known| {
        MarketBreadth::from_screen(
            &delayed_prices
                .screen(start + 600, start + 1200, start + known)
                .unwrap(),
        )
    };
    check(delayed(1439), [1, 1, 0, 0], Some(0));
    assert_eq!(delayed(1440), both);
    assert_eq!(report(0, 600, 719), pending);
}

#[test]
fn breadth_history_accumulates_consecutive_close_pairs_and_retains_uncovered_intervals() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, PRICES).unwrap();
    let start = universe.checkpoints()[0];
    let query = |known| {
        prices
            .market_breadth_series(start, start + 3001, start + known, 300)
            .unwrap()
    };
    let early = query(719);
    assert_eq!(early.len(), 10);
    assert_eq!(early[0].baseline_at, start);
    assert_eq!(early[0].effective_at, start + 300);
    assert_eq!(early[0].cumulative_net_advances, Some(1));
    assert_eq!(early[1].breadth.missing, 1);
    assert_eq!(early[1].cumulative_net_advances, Some(2));
    let late = query(720);
    assert_eq!(late[1].breadth.advancing, 2);
    assert_eq!(late[1].cumulative_net_advances, Some(3));
    let revised = query(3000);
    assert_eq!(revised[1].breadth.net_advances(), Some(0));
    assert_eq!(revised[1].cumulative_net_advances, Some(1));
    assert_eq!(revised[2].breadth.missing, 2);
    assert_eq!(revised[2].cumulative_net_advances, None);
    assert_eq!(revised[3].cumulative_net_advances, None);
    assert_eq!(revised[4].breadth.net_advances(), Some(-1));
    assert_eq!(revised[4].cumulative_net_advances, Some(0));
    assert_eq!(revised[5].breadth, MarketBreadth::default());
    assert_eq!(revised[8].breadth.missing, 1);
    assert_eq!(revised[8].cumulative_net_advances, None);
    assert_eq!(query(719), early);
    for known in [719, 720, 960, 1499, 1500, 2099, 2100, 3000] {
        for point in query(known) {
            let rows = prices
                .screen(point.baseline_at, point.effective_at, start + known)
                .unwrap();
            assert_eq!(point.breadth, MarketBreadth::from_screen(&rows));
        }
    }
    assert!(prices
        .market_breadth_series(start, start + 299, start + 300, 300)
        .unwrap()
        .is_empty());
    assert!(prices
        .market_breadth_series(start + 1, start, start, 1)
        .is_err());
    assert!(prices
        .market_breadth_series(start, start + 1, start, 0)
        .is_err());
    assert!(prices
        .market_breadth_series(start, start + 1001, start, 1)
        .is_err());
}

#[test]
fn native_market_breadth_protocol_reuses_the_exact_screen_evidence() {
    let request = |protocol, base, effective, known| {
        format!("{protocol}\t1\t{}\t2025-06-02T{base}Z\t2025-06-02T{effective}Z\t2025-06-02T{known}Z\n{MEMBERSHIP}{PRICES}", MEMBERSHIP.len())
    };
    let early_args = ("14:00:00", "14:10:00", "14:11:59");
    let early = request(
        "marketweft-screen-report",
        early_args.0,
        early_args.1,
        early_args.2,
    );
    let original = request(
        "marketweft-screen",
        early_args.0,
        early_args.1,
        early_args.2,
    );
    let expected = screen_universe_report_request(early.as_bytes()).unwrap();
    let legacy = screen_universe_request(original.as_bytes()).unwrap();
    let (summary, rows) = expected
        .split_once('\n')
        .unwrap()
        .1
        .split_once('\n')
        .unwrap();
    assert_eq!(summary, "1\t0\t0\t1\t1");
    assert_eq!(rows, legacy.split_once('\n').unwrap().1);
    let late = request(
        "marketweft-screen-report",
        "14:00:00",
        "14:10:00",
        "14:12:00",
    );
    assert_eq!(
        screen_universe_report_request(late.as_bytes())
            .unwrap()
            .lines()
            .nth(1),
        Some("2\t0\t0\t0\t2")
    );
    let empty = request(
        "marketweft-screen-report",
        "14:00:00",
        "14:35:00",
        "14:35:00",
    );
    assert_eq!(
        screen_universe_report_request(empty.as_bytes()).unwrap(),
        "marketweft-screen-report\t1\tDEMO-BASKET\n0\t0\t0\t0\t\n"
    );
    assert_eq!(
        screen_universe_report_request(early.as_bytes()).unwrap(),
        expected
    );
    assert!(screen_universe_report_request(original.as_bytes()).is_err());
    assert!(screen_universe_request(early.as_bytes()).is_err());
    let invalid = early.replacen("\t1\t", "\t2\t", 1);
    assert!(screen_universe_report_request(invalid.as_bytes()).is_err());

    let mut child = Command::new(env!("CARGO_BIN_EXE_marketweft-research"))
        .arg("screen-report")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(early.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, expected.as_bytes());
}

#[test]
fn native_breadth_series_retains_exact_utc_grid_gaps_and_zero() {
    let request = |known, interval| {
        format!("marketweft-breadth-series\t1\t{}\t2025-06-02T14:00:00Z\t2025-06-02T14:27:00Z\t2025-06-02T{known}Z\t{interval}\n{MEMBERSHIP}{PRICES}", MEMBERSHIP.len())
    };
    let revised = request("14:25:00", 300);
    let expected = concat!(
        "marketweft-breadth-series\t1\tDEMO-BASKET\n",
        "1748872800\t1748873100\t1\t0\t0\t0\t1\t1\n",
        "1748873100\t1748873400\t1\t1\t0\t0\t0\t1\n",
        "1748873400\t1748873700\t0\t0\t0\t2\t\t\n",
        "1748873700\t1748874000\t0\t0\t0\t1\t\t\n",
        "1748874000\t1748874300\t0\t1\t0\t0\t-1\t0\n",
    );
    assert_eq!(
        market_breadth_series_request(revised.as_bytes()).unwrap(),
        expected
    );
    let early = request("14:11:59", 300);
    let original = market_breadth_series_request(early.as_bytes()).unwrap();
    assert!(original.lines().nth(2).unwrap().ends_with("\t1\t1\t2"));
    let observed = request("14:12:00", 300);
    assert!(market_breadth_series_request(observed.as_bytes())
        .unwrap()
        .lines()
        .nth(2)
        .unwrap()
        .ends_with("\t0\t2\t3"));
    assert_eq!(
        market_breadth_series_request(early.as_bytes()).unwrap(),
        original
    );
    assert!(market_breadth_series_request(request("14:25:00", 0).as_bytes()).is_err());
    assert!(market_breadth_series_request(request("14:25:00", 1).as_bytes()).is_err());
    assert!(market_breadth_series_request(
        revised.replacen("\t300\n", "\t300\textra\n", 1).as_bytes()
    )
    .is_err());

    let mut cli = Command::new(env!("CARGO_BIN_EXE_marketweft-research"))
        .arg("breadth-series")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    cli.stdin
        .take()
        .unwrap()
        .write_all(revised.as_bytes())
        .unwrap();
    let output = cli.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, expected.as_bytes());
}

#[test]
fn exact_rank_is_deterministic_even_when_display_values_tie() {
    let membership = format!("{MEMBERSHIP}DEMO-BASKET,GAMMA-BASE,GAMMA-001,DEMO:GAMMA,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,add\n");
    let universe = parse_universe(&membership).unwrap();
    let start = universe.checkpoints()[0];
    let input = |g: &str| {
        format!(
            concat!(
        "{}\n",
        "DEMO-BASKET,GAMMA-001,2025-06-02T14:10:00Z,2025-06-02T14:10:00Z,{}\n",
        "DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:10:00Z,1999999999.999999\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:10:00Z,2025-06-02T14:10:00Z,1999999999.999998\n",
        "DEMO-BASKET,GAMMA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,1999999999.999999\n",
        "DEMO-BASKET,ALFA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,2000000000\n",
        "DEMO-BASKET,BETA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,1999999999.999999\n"),
            HEADER, g
        )
    };
    let run = |csv: &str| {
        PriceBook::parse(&universe, csv)
            .unwrap()
            .screen(start, start + 600, start + 600)
            .unwrap()
    };
    let exact = input("2000000000");
    assert_eq!(
        ranks(&run(&exact)),
        [
            ("GAMMA-001", Some(1), Some(0)),
            ("BETA-001", Some(2), Some(0)),
            ("ALFA-001", Some(3), Some(0))
        ]
    );
    let breadth = MarketBreadth::from_screen(&run(&exact));
    assert_eq!(
        breadth,
        MarketBreadth {
            advancing: 1,
            declining: 1,
            unchanged: 1,
            missing: 0
        }
    );
    assert_eq!(breadth.net_advances(), Some(0));
    let tie = input("1999999999.999999");
    assert_eq!(
        ranks(&run(&tie)),
        [
            ("BETA-001", Some(1), Some(0)),
            ("GAMMA-001", Some(1), Some(0)),
            ("ALFA-001", Some(3), Some(0))
        ]
    );
    let reordered = format!(
        "{HEADER}\n{}",
        tie.split_once('\n')
            .unwrap()
            .1
            .lines()
            .rev()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!(run(&tie), run(&reordered));
}

#[test]
fn large_returns_and_negative_halfway_rounding_are_exact() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let start = universe.checkpoints()[0];
    let input = format!(
        concat!(
            "{}\n",
            "DEMO-BASKET,ALFA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,0.000001\n",
            "DEMO-BASKET,ALFA-001,2025-06-02T14:10:00Z,2025-06-02T14:10:00Z,2000000000\n",
            "DEMO-BASKET,BETA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,2\n",
            "DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:10:00Z,1.999999\n"
        ),
        HEADER
    );
    let rows = PriceBook::parse(&universe, &input)
        .unwrap()
        .screen(start, start + 600, start + 600)
        .unwrap();
    assert_eq!(
        ranks(&rows),
        [
            ("ALFA-001", Some(1), Some(1_999_999_999_999_999_000_000)),
            ("BETA-001", Some(2), Some(-1))
        ]
    );
}

#[test]
fn validates_complete_reports_and_accepts_header_only() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let start = universe.checkpoints()[0];
    let no_prices = PriceBook::parse(&universe, HEADER)
        .unwrap()
        .screen(start, start, start)
        .unwrap();
    assert_eq!(ranks(&no_prices), [("ALFA-001", None, None)]);
    assert_eq!((no_prices[0].baseline, no_prices[0].current), (None, None));
    let bad = [
        PRICES.replacen("DEMO-BASKET", "OTHER", 1),
        PRICES.replacen("ALFA-001", "UNKNOWN", 1),
        PRICES.replacen(",100\n", ",-100\n", 1),
        PRICES.replacen(",100\n", ",100.0000001\n", 1),
        PRICES.replacen("14:00:00Z,100", "13:59:59Z,100", 1),
        format!("{PRICES}{}\n", PRICES.lines().nth(1).unwrap()),
    ];
    for file in bad {
        assert!(PriceBook::parse(&universe, &file).is_err());
    }
}
