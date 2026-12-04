use marketweft_core::{
    parse_exact_utc, parse_universe, PriceBook, ScreenCutoff, UniverseAction,
    UniverseTotalReturnQuery, UniverseTotalReturnStatus as Status,
};

const MEMBERSHIP: &str = include_str!("fixtures/synthetic-universe.csv");
const PRICES: &str = include_str!("fixtures/synthetic-universe-total-return-prices.csv");
const CALENDAR: &str = include_str!("fixtures/synthetic-universe-total-return-calendar.csv");
const SPLITS: &str = include_str!("fixtures/synthetic-universe-total-return-splits.csv");
const DIVIDENDS: &str = include_str!("fixtures/synthetic-universe-total-return-dividends.csv");
const WITHDRAWALS: &str = include_str!("fixtures/synthetic-universe-close-withdrawals.csv");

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
    assert_eq!(late[1].missing_close_withdrawn_at, None);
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
fn gross_and_net_windows_require_every_exact_close_after_a_withdrawal() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, WITHDRAWALS).unwrap();
    for net in [false, true] {
        let run = |known| {
            let settings = UniverseTotalReturnQuery {
                splits_csv: None,
                dividends_csv: None,
                ..query("14:20:00", known)
            };
            if net {
                book.net_total_return_screen(settings)
            } else {
                book.total_return_screen(settings)
            }
            .unwrap()
            .into_iter()
            .find(|row| row.listing.listing_id == "BETA-001")
            .unwrap()
        };
        let first = run("14:22:59");
        assert_eq!(first.status, Status::Complete);
        assert_eq!(first.window.as_ref().unwrap().percent, 5_882_353);
        let gap = run("14:23:00");
        assert_eq!(gap.status, Status::MissingInterior);
        assert_eq!(gap.missing_close_at, Some(at("14:10:00")));
        assert_eq!(gap.missing_close_withdrawn_at, Some(at("14:23:00")));
        assert!(gap.baseline.is_some() && gap.current.is_some());
        assert_eq!((gap.rank, gap.window), (None, None));
        assert_eq!(run("14:24:00"), first);
        assert_eq!(run("14:22:59"), first);
    }
}

#[test]
fn ranking_provenance_describes_the_selected_baseline_or_target_gap() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, WITHDRAWALS).unwrap();
    for (known, status, missing, withdrawn) in [
        ("14:11:59", Status::MissingTarget, "14:10:00", None),
        (
            "14:17:00",
            Status::MissingTarget,
            "14:10:00",
            Some("14:17:00"),
        ),
        (
            "14:19:00",
            Status::MissingBaseline,
            "14:00:00",
            Some("14:19:00"),
        ),
        (
            "14:23:00",
            Status::MissingTarget,
            "14:10:00",
            Some("14:23:00"),
        ),
    ] {
        let rows = book
            .total_return_screen(UniverseTotalReturnQuery {
                splits_csv: None,
                dividends_csv: None,
                ..query("14:10:00", known)
            })
            .unwrap();
        let beta = rows
            .iter()
            .find(|row| row.listing.listing_id == "BETA-001")
            .unwrap();
        assert_eq!(beta.status, status);
        assert_eq!(beta.missing_close_at, Some(at(missing)));
        assert_eq!(beta.missing_close_withdrawn_at, withdrawn.map(at));
        assert_eq!(beta.rank, None);
    }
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

fn framed_request(parts: [&str; 5], sizes: [usize; 5]) -> String {
    let [membership, prices, calendar, splits, dividends] = sizes;
    format!(
        "marketweft-universe-total-return\t1\t{membership}\t{prices}\t{calendar}\t{splits}\t{dividends}\t2025-06-02T14:00:00Z\t2025-06-02T14:10:00Z\t2025-06-02T14:12:00Z\tUSD\n{}",
        parts.concat()
    )
}

#[test]
fn native_rank_protocol_preserves_the_time_and_every_endpoint_and_action_field() {
    use marketweft_core::research::screen_universe_total_return_request as screen;
    let parts = [MEMBERSHIP, PRICES, CALENDAR, SPLITS, DIVIDENDS];
    let request = framed_request(parts, parts.map(str::len));
    let output = screen(request.as_bytes()).unwrap();
    let rows: Vec<_> = output.lines().collect();
    assert_eq!(rows[0], "marketweft-universe-total-return\t1\tDEMO-BASKET");
    assert_eq!(
        rows[1],
        format!(
            "H\t{}\t{}\t{}\tUSD",
            at("14:00:00"),
            at("14:10:00"),
            at("14:12:00")
        )
    );
    let beta: Vec<_> = rows[2].split('\t').collect();
    assert_eq!(beta.len(), 16);
    assert_eq!(&beta[..3], &["BETA-001", "DEMO:BETA", "BETA-JOIN"]);
    assert_eq!(&beta[5..8], &["1", "complete", ""]);
    assert_eq!(beta[8], format!("50000000,{}", at("14:00:00")));
    assert_eq!(beta[9], format!("28000000,{}", at("14:12:00")));
    assert_eq!(&beta[10..14], &["113000000000000", "13000000", "1", "1"]);
    assert_eq!(beta[14], at("14:01:00").to_string());
    assert_eq!(beta[15], at("14:02:00").to_string());
    assert_eq!(screen(request.as_bytes()).unwrap(), output);

    let price_only = [MEMBERSHIP, PRICES, CALENDAR, "", ""];
    let output = screen(framed_request(price_only, price_only.map(str::len)).as_bytes()).unwrap();
    assert!(output.lines().nth(2).unwrap().starts_with("ALFA-001\t"));
    assert!(output.contains("\t56000000000000\t-44000000\t0\t0\t\t\n"));
}

#[test]
fn native_rank_protocol_rejects_wrong_version_sizes_and_utf8_boundary() {
    use marketweft_core::research::screen_universe_total_return_request as screen;
    let parts = [MEMBERSHIP, PRICES, CALENDAR, SPLITS, DIVIDENDS];
    let sizes = parts.map(str::len);
    let request = framed_request(parts, sizes);
    for rejected in [
        request.replacen("\t1\t", "\t2\t", 1),
        request.replacen("\tUSD\n", "\tUSD\textra\n", 1),
        request.clone() + "extra",
        request[..request.len() - 1].into(),
        framed_request(
            parts,
            [sizes[0], sizes[1], (1 << 20) + 1, sizes[3], sizes[4]],
        ),
    ] {
        assert!(screen(rejected.as_bytes()).is_err());
    }
    let bom_membership = format!("\u{feff}{MEMBERSHIP}");
    let framed = [bom_membership.as_str(), PRICES, CALENDAR, SPLITS, DIVIDENDS];
    let sizes = framed.map(str::len);
    let split_codepoint = framed_request(
        framed,
        [1, sizes[0] + sizes[1] - 1, sizes[2], sizes[3], sizes[4]],
    );
    assert!(screen(split_codepoint.as_bytes())
        .unwrap_err()
        .contains("membership CSV boundary"));
    assert!(screen(framed_request(framed, sizes).as_bytes()).is_ok());
}

const NET_DIVIDENDS: &str =
    include_str!("fixtures/synthetic-universe-net-total-return-dividends.csv");

#[test]
fn net_ranks_use_each_known_report_and_do_not_carry_forward_withholding() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let run = |effective: &str, known: &str| {
        book.net_total_return_screen(UniverseTotalReturnQuery {
            dividends_csv: Some(NET_DIVIDENDS),
            ..query(effective, known)
        })
        .unwrap()
    };
    assert_eq!(run("14:05:00", "14:05:00").len(), 1);
    let missing_price = run("14:10:00", "14:11:59");
    assert_eq!(missing_price[1].status, Status::MissingTarget);
    assert_eq!(missing_price[1].missing_withholding_at, None);
    let unknown = run("14:10:00", "14:12:00");
    assert_eq!(unknown[0].listing.listing_id, "ALFA-001");
    let beta = &unknown[1];
    assert_eq!(beta.status, Status::MissingWithholding);
    assert_eq!(beta.rank, None);
    assert_eq!(beta.missing_close_at, None);
    assert_eq!(beta.missing_withholding_at, Some(at("14:10:00")));
    assert_eq!(beta.current.unwrap().ticks, 28_000_000);
    assert!(beta.window.is_none());

    let reported = run("14:10:00", "14:13:00");
    assert_eq!(reported[0].listing.listing_id, "BETA-001");
    let linked = reported[0].window.as_ref().unwrap();
    assert_eq!(
        (linked.percent, linked.index),
        (12_600_000, 112_600_000_000_000)
    );
    assert_eq!((linked.split_count, linked.dividend_count), (1, 1));
    assert_eq!(linked.dividend_report_at, Some(at("14:13:00")));
    let zero = run("14:10:00", "14:16:00");
    assert_eq!((zero[0].rank, zero[1].rank), (Some(1), Some(1)));
    assert_eq!(zero[1].window.as_ref().unwrap().percent, 2_000_000);
    let revised = run("14:10:00", "14:18:00");
    assert_eq!(revised[1].rank, Some(2));
    assert_eq!(revised[1].window.as_ref().unwrap().percent, 1_600_000);
    let fully_withheld = run("14:10:00", "14:19:00");
    assert_eq!(
        fully_withheld[1].window.as_ref().unwrap().percent,
        1_000_000
    );
    let withdrawn = run("14:10:00", "14:21:00");
    assert_eq!(withdrawn[1].status, Status::MissingWithholding);
    assert_eq!(withdrawn[1].current.unwrap().ticks, 25_250_000);
    assert_eq!(
        run("14:10:00", "14:23:00")[0]
            .window
            .as_ref()
            .unwrap()
            .percent,
        3_400_000
    );

    let gross = book
        .total_return_screen(UniverseTotalReturnQuery {
            dividends_csv: Some(NET_DIVIDENDS),
            ..query("14:10:00", "14:18:00")
        })
        .unwrap();
    assert_eq!(gross[0].window.as_ref().unwrap().percent, 4_000_000);
    assert_eq!(run("14:20:00", "14:24:59").len(), 2);
    assert_eq!(
        run("14:20:00", "14:25:00")[0].listing.listing_id,
        "BETA-001"
    );
    assert_eq!(
        run("14:30:00", "14:34:59")[0].status,
        Status::MissingInterior
    );
    assert!(run("14:30:00", "14:35:00").is_empty());
    let reused = run("14:45:00", "14:45:00");
    assert_eq!(reused[0].listing.listing_id, "BETA-002");
    assert_eq!(reused[0].status, Status::MissingBaseline);
    assert_eq!(run("14:10:00", "14:12:00"), unknown);
}

#[test]
fn net_windows_distinguish_unknown_cash_from_no_cash_and_check_currency() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let screen = |dividends_csv, known: &str| {
        book.net_total_return_screen(UniverseTotalReturnQuery {
            dividends_csv,
            ..query("14:10:00", known)
        })
        .unwrap()
    };
    let legacy = screen(Some(DIVIDENDS), "14:12:00");
    assert_eq!(legacy[1].status, Status::MissingWithholding);
    let price_only = screen(None, "14:12:00");
    assert_eq!(price_only[0].window.as_ref().unwrap().dividend_count, 0);
    let foreign = NET_DIVIDENDS.replace("USD", "EUR");
    assert_eq!(
        screen(Some(&foreign), "14:18:00")[1].status,
        Status::CurrencyMismatch
    );
    assert_eq!(
        screen(Some(&foreign), "14:19:00")[1]
            .window
            .as_ref()
            .unwrap()
            .percent,
        1_000_000
    );
    let cancelled = NET_DIVIDENDS.replace("14:21:00Z,USD,0.75,", "14:21:00Z,USD,0,0");
    let rows = screen(Some(&cancelled), "14:21:00");
    assert_eq!(rows[1].window.as_ref().unwrap().dividend_count, 0);
    assert_eq!(rows[1].window.as_ref().unwrap().percent, 1_000_000);
    let start_after_ex = book
        .net_total_return_screen(UniverseTotalReturnQuery {
            baseline_at: at("14:10:00"),
            ..query("14:20:00", "14:22:00")
        })
        .unwrap();
    assert!(start_after_ex
        .iter()
        .all(|row| row.status == Status::Complete));
}

#[test]
fn native_net_protocol_preserves_missing_withholding_session_and_gross_wire_shape() {
    use marketweft_core::research::{
        screen_universe_net_total_return_request, screen_universe_total_return_request,
    };
    let parts = [MEMBERSHIP, PRICES, CALENDAR, SPLITS, NET_DIVIDENDS];
    let request = framed_request(parts, parts.map(str::len));
    let gross = screen_universe_total_return_request(request.as_bytes()).unwrap();
    assert_eq!(gross.lines().nth(2).unwrap().split('\t').count(), 16);
    let net_request = request.replacen(
        "marketweft-universe-total-return",
        "marketweft-universe-net-total-return",
        1,
    );
    assert!(screen_universe_net_total_return_request(request.as_bytes()).is_err());
    let output = screen_universe_net_total_return_request(net_request.as_bytes()).unwrap();
    assert_eq!(
        output.lines().next().unwrap(),
        "marketweft-universe-net-total-return\t1\tDEMO-BASKET"
    );
    let beta: Vec<_> = output.lines().nth(3).unwrap().split('\t').collect();
    assert_eq!(beta.len(), 17);
    assert_eq!(&beta[5..8], &["", "missing-withholding", ""]);
    assert_eq!(beta[16], at("14:10:00").to_string());
    let applied = net_request.replacen("2025-06-02T14:12:00Z\tUSD", "2025-06-02T14:13:00Z\tUSD", 1);
    let output = screen_universe_net_total_return_request(applied.as_bytes()).unwrap();
    let beta: Vec<_> = output.lines().nth(2).unwrap().split('\t').collect();
    assert_eq!(&beta[10..14], &["112600000000000", "12600000", "1", "1"]);
    assert_eq!(beta[16], "");
}

#[test]
fn linked_comparison_joins_stable_ids_and_never_ranks_an_absent_or_uncovered_leg() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, WITHDRAWALS).unwrap();
    let cutoff = |effective, known| ScreenCutoff {
        effective_at: at(effective),
        known_at: at(known),
    };
    let run = |effective, known, after| {
        book.compare_total_return_ranks(
            UniverseTotalReturnQuery {
                splits_csv: None,
                dividends_csv: None,
                ..query(effective, known)
            },
            after,
        )
        .unwrap()
    };
    let original = run("14:20:00", "14:22:59", cutoff("14:20:00", "14:23:00"));
    let beta = &original[1];
    assert_eq!(beta.listing.listing_id, "BETA-001");
    assert_eq!(beta.before.ranking.as_ref().unwrap().rank, Some(1));
    let withdrawn = beta.after.ranking.as_ref().unwrap();
    assert_eq!(withdrawn.status, Status::MissingInterior);
    assert_eq!(withdrawn.missing_close_at, Some(at("14:10:00")));
    assert_eq!(withdrawn.missing_close_withdrawn_at, Some(at("14:23:00")));
    assert_eq!((beta.rank_move, beta.return_change), (None, None));
    let reversed = run("14:20:00", "14:23:00", cutoff("14:20:00", "14:22:59"));
    assert_eq!(&reversed[1].before, &beta.after);
    assert_eq!(&reversed[1].after, &beta.before);

    let removed = run("14:20:00", "14:24:00", cutoff("14:20:00", "14:25:00"));
    assert_eq!(
        removed[0].after.membership.unwrap().action,
        UniverseAction::Remove
    );
    assert!(removed[0].after.ranking.is_none());
    assert_eq!(
        (removed[1].rank_move, removed[1].return_change),
        (Some(0), Some(0))
    );
    let reused = run("14:20:00", "14:24:00", cutoff("14:45:00", "14:45:00"));
    assert_eq!(
        reused[1].after.membership.unwrap().action,
        UniverseAction::Delist
    );
    assert!(reused[1].after.ranking.is_none());
    assert_eq!(reused[2].listing.listing_id, "BETA-002");
    assert!(reused[2].before.membership.is_none());
    assert_eq!(
        reused[2].after.ranking.as_ref().unwrap().status,
        Status::MissingBaseline
    );
    assert_eq!(
        run("14:20:00", "14:22:59", cutoff("14:20:00", "14:23:00")),
        original
    );
}

#[test]
fn net_comparison_reuses_independent_withholding_terms_and_preserves_signed_gain() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let dividends = include_str!("fixtures/synthetic-universe-net-total-return-dividends.csv");
    let run = |before, after| {
        book.compare_net_total_return_ranks(
            UniverseTotalReturnQuery {
                dividends_csv: Some(dividends),
                ..query("14:10:00", before)
            },
            ScreenCutoff {
                effective_at: at("14:10:00"),
                known_at: at(after),
            },
        )
        .unwrap()
    };
    let missed = run("14:12:00", "14:13:00");
    let before = missed[1].before.ranking.as_ref().unwrap();
    assert_eq!(before.status, Status::MissingWithholding);
    assert_eq!(before.missing_withholding_at, Some(at("14:10:00")));
    assert_eq!(missed[1].after.ranking.as_ref().unwrap().rank, Some(1));
    assert_eq!((missed[1].rank_move, missed[1].return_change), (None, None));
    let changed = run("14:13:00", "14:18:00");
    assert_eq!(
        (changed[1].rank_move, changed[1].return_change),
        (Some(-1), Some(-11_000_000))
    );
    let reversed = run("14:18:00", "14:13:00");
    assert_eq!(
        (reversed[1].rank_move, reversed[1].return_change),
        (Some(1), Some(11_000_000))
    );
    assert_eq!(run("14:12:00", "14:13:00"), missed);
}

#[test]
fn ranking_history_freezes_decisions_across_membership_and_action_revisions() {
    use marketweft_core::UniverseReturnHistoryQuery;
    let universe =
        marketweft_core::parse_universe(include_str!("fixtures/synthetic-universe.csv")).unwrap();
    let prices = marketweft_core::PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-universe-total-return-prices.csv"),
    )
    .unwrap();
    let first = universe.checkpoints()[0];
    let run = |known: i64, from: i64, lookback_sessions, net| {
        prices
            .total_return_ranking_history(UniverseReturnHistoryQuery {
                calendar_csv: include_str!("fixtures/synthetic-universe-total-return-calendar.csv"),
                currency: "USD",
                from_at: first + from * 60,
                through_at: first + 25 * 60,
                known_at: first + known * 60,
                splits_csv: Some(include_str!(
                    "fixtures/synthetic-universe-total-return-splits.csv"
                )),
                dividends_csv: Some(include_str!(
                    "fixtures/synthetic-universe-net-total-return-dividends.csv"
                )),
                lookback_sessions,
                top_listings: 2,
                net,
            })
            .unwrap()
    };
    let frozen = run(10, 5, 1, false);
    assert_eq!(frozen.len(), 2);
    assert_eq!((frozen[0].ranked, frozen[0].unranked), (1, 0));
    assert_eq!((frozen[1].ranked, frozen[1].unranked), (1, 1));
    assert_eq!(frozen[1].selected[0].listing.listing_id, "ALFA-001");
    let restated = run(30, 5, 1, false);
    assert_eq!(restated[..2], frozen);
    assert_eq!((restated[2].ranked, restated[2].unranked), (2, 0));
    assert_eq!((restated[3].ranked, restated[3].unranked), (0, 1));
    assert!(restated[3].selected.is_empty());

    let gross = run(25, 10, 2, false);
    let net = run(25, 10, 2, true);
    let beta = |rows: &[marketweft_core::UniverseReturnDecision<'_>]| {
        let window = rows[1]
            .selected
            .iter()
            .find(|row| row.listing.listing_id == "BETA-001")
            .unwrap()
            .window
            .as_ref()
            .unwrap();
        (
            window.percent,
            window.split_count,
            window.dividend_report_at,
        )
    };
    let gross_beta = beta(&gross);
    let net_beta = beta(&net);
    assert!(gross_beta.0 > net_beta.0);
    assert_eq!(net_beta.1, 1);
    assert_eq!(net_beta.2, Some(first + 19 * 60));
    assert_eq!(run(10, 5, 1, false), frozen);
}

#[test]
fn gross_screen_reinvests_capital_returns_at_their_report_cutoffs() {
    let universe = parse_universe(include_str!(
        "fixtures/synthetic-gross-capital-ranks-membership.csv"
    ))
    .unwrap();
    let book = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-gross-capital-ranks-prices.csv"),
    )
    .unwrap();
    let capital = include_str!("fixtures/synthetic-gross-capital-ranks-capital-returns.csv");
    let run = |effective, known, reports: &str| {
        book.gross_total_return_screen_with_capital_returns(
            UniverseTotalReturnQuery {
                calendar_csv: include_str!("fixtures/synthetic-gross-capital-ranks-calendar.csv"),
                baseline_at: at("14:01:00"),
                splits_csv: Some(include_str!(
                    "fixtures/synthetic-gross-capital-ranks-splits.csv"
                )),
                dividends_csv: Some(include_str!(
                    "fixtures/synthetic-gross-capital-ranks-dividends.csv"
                )),
                ..query(effective, known)
            },
            reports,
        )
        .unwrap()
    };
    let missing = run("14:02:00", "14:02:00", capital);
    assert_eq!(missing[1].listing.listing_id, "B");
    assert_eq!(missing[1].status, Status::MissingTarget);
    let before = run("14:02:00", "14:02:29", capital);
    assert_eq!(before[0].listing.listing_id, "B");
    assert_eq!(before[1].window.as_ref().unwrap().percent, -1_000_000);
    let after = run("14:02:00", "14:02:30", capital);
    assert_eq!(after[0].listing.listing_id, "A");
    let window = after[0].window.as_ref().unwrap();
    assert_eq!(
        (
            window.percent,
            window.dividend_count,
            window.capital_return_count
        ),
        (4_000_000, 1, 1)
    );
    assert_eq!(window.capital_return_report_at, Some(at("14:02:30")));
    let added = run("14:03:00", "14:03:00", capital);
    assert_eq!(added[2].listing.listing_id, "C");
    let removed = run("14:04:00", "14:04:00", capital);
    assert_eq!(removed.len(), 2);
    assert_eq!(removed[0].listing.listing_id, "C");
    assert_eq!(removed[1].listing.listing_id, "A");
    assert_eq!(removed[1].status, Status::CurrencyMismatch);
    let zero = run("14:04:00", "14:04:00", &capital.replace("EUR,1", "EUR,0"));
    let window = zero
        .iter()
        .find(|row| row.listing.listing_id == "A")
        .unwrap()
        .window
        .as_ref()
        .unwrap();
    assert_eq!(window.capital_return_report_at, Some(at("14:03:30")));
    assert_eq!(run("14:02:00", "14:02:29", capital), before);
}
