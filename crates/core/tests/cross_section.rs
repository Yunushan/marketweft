use marketweft_core::{
    parse_universe, CrossSectionActionSources, CrossSectionCandidate, CrossSectionConfig,
    CrossSectionWalkConfig, DelistingState, LiquidityTape, PaperAction, PaperConfig,
    PortfolioDividendState, PriceBook, SuccessorShareState, SCALE,
};

const MEMBERSHIP: &str = include_str!("fixtures/synthetic-listing-risk-membership.csv");
const PRICES: &str = include_str!("fixtures/synthetic-listing-risk-prices.csv");
const LIQUIDITY: &str = include_str!("fixtures/synthetic-cross-section-liquidity.csv");
const DIVIDENDS: &str = include_str!("fixtures/synthetic-cross-section-dividends.csv");
const ACTION_MEMBERSHIP: &str = include_str!("fixtures/synthetic-cross-section-membership.csv");
const DELISTING: &str = include_str!("fixtures/synthetic-cross-section-delisting.csv");
const WALK_LIQUIDITY: &str = include_str!("fixtures/synthetic-cross-section-walk-liquidity.csv");
const SUCCESSORS: &str = include_str!("fixtures/synthetic-paper-successor-shares.csv");
const CAPITAL_RETURNS: &str = include_str!("fixtures/synthetic-paper-capital-returns.csv");

#[test]
fn gross_capital_return_reports_choose_future_signals_without_rewriting_the_earlier_decision() {
    use marketweft_core::{
        CrossSectionTotalReturnActions, CrossSectionTotalReturnSources, UniverseReturnHistoryQuery,
    };
    let universe = parse_universe(include_str!(
        "fixtures/synthetic-gross-capital-ranks-membership.csv"
    ))
    .unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-gross-capital-ranks-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-gross-capital-ranks-liquidity.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let calendar = include_str!("fixtures/synthetic-gross-capital-ranks-calendar.csv");
    let splits = include_str!("fixtures/synthetic-gross-capital-ranks-splits.csv");
    let dividends = include_str!("fixtures/synthetic-gross-capital-ranks-dividends.csv");
    let capital = include_str!("fixtures/synthetic-gross-capital-ranks-capital-returns.csv");
    let query = |known| UniverseReturnHistoryQuery {
        calendar_csv: calendar,
        currency: "USD",
        from_at: start + 120,
        through_at: start + 240,
        known_at: start + known,
        splits_csv: Some(splits),
        dividends_csv: Some(dividends),
        lookback_sessions: 2,
        top_listings: 4,
        net: false,
    };
    let early = prices
        .gross_ranking_history_with_capital_returns(query(149), capital)
        .unwrap();
    let baseline = prices.total_return_ranking_history(query(240)).unwrap();
    let revised = prices
        .gross_ranking_history_with_capital_returns(query(240), capital)
        .unwrap();
    assert_eq!(early.len(), 1);
    assert_eq!((early[0].ranked, early[0].unranked), (1, 1));
    assert_eq!(early[0], revised[0]);
    assert_eq!(early[0].selected[0].listing.listing_id, "A");
    assert_eq!(
        early[0].selected[0]
            .window
            .as_ref()
            .unwrap()
            .capital_return_count,
        0
    );
    assert_eq!(baseline[1].selected[0].listing.listing_id, "B");
    assert_eq!(
        revised[1]
            .selected
            .iter()
            .map(|row| row.listing.listing_id.as_str())
            .collect::<Vec<_>>(),
        ["A", "B", "C"]
    );
    let window = revised[1].selected[0].window.as_ref().unwrap();
    assert_eq!(window.percent, 4_000_000);
    assert_eq!(window.capital_return_count, 1);
    assert_eq!(window.dividend_count, 1);
    assert_eq!(window.capital_return_report_at, Some(start + 150));
    assert_eq!((revised[2].ranked, revised[2].unranked), (1, 1));
    assert_eq!(revised[2].selected[0].listing.listing_id, "C");
    let zero = capital.replace("EUR,1", "EUR,0");
    let zero = prices
        .gross_ranking_history_with_capital_returns(query(240), &zero)
        .unwrap();
    let zero_window = zero[2].selected[1].window.as_ref().unwrap();
    assert_eq!(zero_window.percent, 0);
    assert_eq!(zero_window.capital_return_report_at, Some(start + 210));
    let canceled = format!("{capital}CAP,A,DISTR-1,2025-06-02T14:00:00Z,2025-06-02T14:01:20Z,2025-06-02T14:06:00Z,2025-06-02T14:02:45Z,USD,0\n");
    let canceled = prices
        .gross_ranking_history_with_capital_returns(query(240), &canceled)
        .unwrap();
    assert_eq!(canceled[1].selected[0].listing.listing_id, "B");
    assert!(prices
        .gross_ranking_history_with_capital_returns(
            UniverseReturnHistoryQuery {
                net: true,
                ..query(240)
            },
            capital
        )
        .is_err());

    let config = CrossSectionConfig {
        from_at: start + 120,
        through_at: start + 240,
        known_at: start + 240,
        ..settings(start, 4)
    };
    let sources = CrossSectionTotalReturnSources {
        calendar_csv: calendar,
        currency: "USD",
        splits_csv: Some(splits),
        dividends_csv: Some(dividends),
        lookback_sessions: 2,
        net: false,
    };
    let without = prices
        .cross_section_total_return_with_capital_returns(
            &liquidity,
            config,
            sources,
            CrossSectionTotalReturnActions::default(),
            Some(capital),
        )
        .unwrap();
    let with = prices
        .cross_section_gross_rank_with_capital_returns(
            &liquidity,
            config,
            sources,
            CrossSectionTotalReturnActions::default(),
            capital,
        )
        .unwrap();
    assert_eq!(with.replay.decisions[0], without.replay.decisions[0]);
    assert_eq!(without.replay.decisions[1].selected, ["B"]);
    assert_eq!(with.replay.decisions[1].selected, ["A"]);
    assert!(without.replay.positions.is_empty());
    assert_eq!(with.replay.positions[0].shares, 4);
    assert!(with.replay.capital_return_postings.is_empty());
}

#[test]
fn split_rankings_agree_on_capital_returns_at_the_ex_boundary_and_after_late_reports() {
    use marketweft_core::{CrossSectionTotalReturnActions, CrossSectionTotalReturnSources};
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let tape = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-delayed-liquidity.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let split_reports =
        include_str!("fixtures/synthetic-cross-section-return-delisting-splits.csv");
    let capital_reports =
        include_str!("fixtures/synthetic-cross-section-return-capital-returns.csv");

    for total_return in [None, Some(false), Some(true)] {
        let replay = |known, splits, capital_returns| {
            let config = CrossSectionConfig {
                through_at: start + 240,
                known_at: start + known,
                ..settings(start, 4)
            };
            if let Some(net) = total_return {
                prices
                    .cross_section_total_return_with_capital_returns(
                        &tape,
                        config,
                        CrossSectionTotalReturnSources {
                            calendar_csv: include_str!(
                                "fixtures/synthetic-cross-section-return-calendar.csv"
                            ),
                            currency: "USD",
                            splits_csv: Some(splits),
                            dividends_csv: None,
                            lookback_sessions: 1,
                            net,
                        },
                        CrossSectionTotalReturnActions::default(),
                        Some(capital_returns),
                    )
                    .unwrap()
                    .replay
            } else {
                prices
                    .cross_section_with_split_capital_returns(
                        &tape,
                        config,
                        splits,
                        "USD",
                        None,
                        capital_returns,
                    )
                    .unwrap()
            }
        };
        let before_ex = replay(118, split_reports, capital_reports);
        assert!(before_ex.capital_return_claims.is_empty());
        let receivable = replay(239, split_reports, capital_reports);
        let claim = &receivable.capital_return_claims[0];
        assert_eq!((claim.entitled_shares, claim.amount), (3, 7_500_000));
        assert_eq!(claim.state, PortfolioDividendState::Receivable);
        assert!(receivable.capital_return_postings.is_empty());

        let paid = replay(389, split_reports, capital_reports);
        assert_eq!(
            paid.capital_return_claims[0].state,
            PortfolioDividendState::Paid
        );
        assert_eq!(paid.cash, receivable.cash + 7_500_000);
        assert_eq!(paid.capital_return_postings[0].cash_delta, 7_500_000);
        assert_eq!(paid.capital_return_postings[0].posted_at, start + 240);

        let revised = replay(390, split_reports, capital_reports);
        assert_eq!(&revised.events[..paid.events.len()], paid.events);
        assert_eq!(revised.decisions, paid.decisions);
        assert_eq!(
            revised.capital_return_postings[0],
            paid.capital_return_postings[0]
        );
        let claim = &revised.capital_return_claims[0];
        assert_eq!((claim.entitled_shares, claim.amount), (12, 30_000_000));
        let receipt = revised
            .events
            .iter()
            .find(|row| claim.position_receipt_id.as_ref() == Some(&row.event.id))
            .unwrap();
        assert!(matches!(
            receipt.event.action,
            PaperAction::LateSplit { .. }
        ));
        assert_eq!(revised.capital_return_postings[1].posted_at, start + 390);
        assert_eq!(revised.capital_return_postings[1].cash_delta, 22_500_000);
        assert_eq!(revised.cash, paid.cash + 22_500_000);

        let foreign = replay(420, split_reports, capital_reports);
        assert_eq!(foreign.capital_return_postings[2].cash_delta, -30_000_000);
        assert_eq!(foreign.capital_return_postings[3].cash_delta, 36_000_012);
        assert_eq!(foreign.capital_return_postings[3].currency, "EUR");
        assert!(foreign.capital_return_postings[3].receipt_id.is_none());
        let zero = replay(450, split_reports, capital_reports);
        assert_eq!(
            zero.capital_return_claims[0].state,
            PortfolioDividendState::NoPayment
        );
        assert_eq!(zero.capital_return_postings[4].cash_delta, -36_000_012);
        assert_eq!(foreign.cash, zero.cash);

        let withdrawal = split_reports.replace("14:09:00Z", "14:06:45Z");
        let withdrawn = replay(405, &withdrawal, capital_reports);
        assert_eq!(withdrawn.capital_return_claims[0].entitled_shares, 4);
        assert_eq!(withdrawn.capital_return_postings[2].cash_delta, -20_000_000);
        assert_eq!(replay(389, split_reports, capital_reports), paid);

        let early_split = split_reports.replace("14:06:30Z", "14:03:30Z");
        let amended_receivable = replay(239, &early_split, capital_reports);
        assert_eq!(
            amended_receivable.capital_return_claims[0].amount,
            30_000_000
        );
        assert!(amended_receivable.capital_return_postings.is_empty());
        let amended_payment = replay(240, &early_split, capital_reports);
        assert_eq!(
            amended_payment.capital_return_postings[0].cash_delta,
            30_000_000
        );

        let same_second = split_reports.replace("14:01:59Z", "14:01:50Z");
        let same_ex = capital_reports.replace("14:01:59Z", "14:01:50Z");
        let at_boundary = replay(390, &same_second, &same_ex);
        let claim = &at_boundary.capital_return_claims[0];
        assert_eq!((claim.entitled_shares, claim.amount), (9, 22_500_000));
        let receipt = at_boundary
            .events
            .iter()
            .find(|row| claim.position_receipt_id.as_ref() == Some(&row.event.id))
            .unwrap();
        assert!(matches!(
            receipt.event.action,
            PaperAction::LateSplit { .. }
        ));
    }
}

#[test]
fn total_return_successor_delivery_journal_posts_split_revisions_at_observation() {
    use marketweft_core::{CrossSectionTotalReturnActions, CrossSectionTotalReturnSources};
    let universe = parse_universe(ACTION_MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let tape = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-delayed-liquidity.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let delayed_mark = include_str!("fixtures/synthetic-cross-section-split-prices.csv").replace(
        "B,2025-06-02T14:04:00Z,2025-06-02T14:04:00Z,102",
        "B,2025-06-02T14:04:00Z,2025-06-02T14:06:31Z,102",
    );
    let delayed_mark = PriceBook::parse(&universe, &delayed_mark).unwrap();
    let replay_with = |known, splits, delay_mark| {
        let book = if delay_mark { &delayed_mark } else { &prices };
        book.cross_section_total_return_with_distributions(
            &tape,
            CrossSectionConfig {
                through_at: start + 240,
                known_at: start + known,
                ..settings(start, 4)
            },
            CrossSectionTotalReturnSources {
                calendar_csv: include_str!("fixtures/synthetic-cross-section-return-calendar.csv"),
                currency: "USD",
                splits_csv: Some(splits),
                dividends_csv: Some(include_str!(
                    "fixtures/synthetic-cross-section-return-dividends.csv"
                )),
                lookback_sessions: 1,
                net: true,
            },
            CrossSectionTotalReturnActions {
                delistings_csv: Some(include_str!(
                    "fixtures/synthetic-cross-section-return-delisting-terms.csv"
                )),
                successor_shares_csv: Some(include_str!(
                    "fixtures/synthetic-cross-section-return-successors.csv"
                )),
                ..CrossSectionTotalReturnActions::default()
            },
        )
        .unwrap()
    };
    let run = |known, splits| replay_with(known, splits, false);
    let splits = include_str!("fixtures/synthetic-cross-section-return-delisting-splits.csv");
    let unobserved = run(329, splits);
    assert!(unobserved.successor_deliveries.is_empty());
    assert!(unobserved.replay.successor_claims.is_empty());

    let original = run(389, splits);
    let delivery = &original.successor_deliveries[0];
    assert_eq!(delivery.delivery.posted_at, start + 330);
    assert_eq!(delivery.delivery.entitled_shares, 2);
    assert_eq!(
        (
            delivery.delivery.delta.numerator,
            delivery.delivery.delta.denominator
        ),
        (2, 3)
    );
    assert_eq!(original.replay.successor_claims[0].value, Some(68_000_000));
    assert_eq!(
        original.replay.equity,
        Some(original.replay.cash + 68_000_000)
    );

    let amended = run(390, splits);
    assert_eq!(
        &amended.replay.events[..original.replay.events.len()],
        original.replay.events
    );
    assert_eq!(amended.successor_deliveries[0], *delivery);
    let change = &amended.successor_deliveries[1];
    assert_eq!(change.delivery.position_effective_at, start + 121);
    assert_eq!(change.delivery.position_observed_at, start + 390);
    assert_eq!(change.delivery.posted_at, start + 390);
    assert_eq!(change.delivery.entitled_shares, 10);
    assert_eq!(
        (
            change.delivery.delta.numerator,
            change.delivery.delta.denominator
        ),
        (8, 3)
    );
    let evidence = amended
        .replay
        .events
        .iter()
        .find(|row| row.event.id == change.position_receipt_id)
        .unwrap();
    assert!(matches!(
        evidence.event.action,
        PaperAction::LateSplit { .. }
    ));
    assert_eq!(amended.replay.successor_claims[0].value, Some(340_000_000));

    let unmarked = replay_with(390, splits, true);
    assert_eq!(unmarked.successor_deliveries, amended.successor_deliveries);
    assert_eq!(unmarked.replay.successor_claims[0].value, None);
    assert_eq!(unmarked.replay.equity, None);
    let marked = replay_with(391, splits, true);
    assert_eq!(marked.replay.successor_claims[0].value, Some(340_000_000));

    let revised = run(420, splits);
    assert_eq!(
        (
            revised.successor_deliveries[2].delivery.delta.numerator,
            revised.successor_deliveries[2].delivery.delta.denominator
        ),
        (5, 3)
    );
    assert_eq!(revised.replay.successor_claims[0].value, Some(510_000_000));

    let canceled = run(480, splits);
    assert!(canceled.replay.successor_claims.is_empty());
    assert_eq!(
        canceled.successor_deliveries[3].delivery.delta.numerator,
        -5
    );
    assert_eq!(
        canceled.successor_deliveries[3].delivery.balance.numerator,
        0
    );
    assert_eq!(canceled.replay.positions[0].shares, 10);

    let withdrawn_early = splits.replace("14:09:00Z", "14:06:45Z");
    let after_withdrawal = run(405, &withdrawn_early);
    assert_eq!(
        &after_withdrawal.successor_deliveries[..2],
        amended.successor_deliveries
    );
    let reversal = &after_withdrawal.successor_deliveries[2].delivery;
    assert_eq!(
        (reversal.delta.numerator, reversal.delta.denominator),
        (-8, 3)
    );
    assert_eq!(reversal.position_observed_at, start + 405);
    assert_eq!(
        after_withdrawal.replay.successor_claims[0].entitled_shares,
        2
    );
    assert_eq!(
        run(389, splits).successor_deliveries,
        original.successor_deliveries
    );
}

#[test]
fn a_late_split_revalues_paid_delisting_shares_and_restores_revised_basis_on_cancellation() {
    use marketweft_core::CrossSectionTotalReturnSources;
    let universe = parse_universe(ACTION_MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-delayed-liquidity.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let replay_with = |offset, splits, tape: &LiquidityTape| {
        prices.cross_section_total_return_with_delistings(
            tape,
            CrossSectionConfig {
                known_at: start + offset,
                through_at: start + 240,
                ..settings(start, 4)
            },
            CrossSectionTotalReturnSources {
                calendar_csv: include_str!("fixtures/synthetic-cross-section-return-calendar.csv"),
                splits_csv: Some(splits),
                dividends_csv: Some(include_str!(
                    "fixtures/synthetic-cross-section-return-dividends.csv"
                )),
                currency: "USD",
                lookback_sessions: 1,
                net: true,
            },
            None,
            Some(include_str!(
                "fixtures/synthetic-cross-section-return-delisting-terms.csv"
            )),
        )
    };
    let run = |offset, splits| replay_with(offset, splits, &liquidity);
    let splits = include_str!("fixtures/synthetic-cross-section-return-delisting-splits.csv");
    let active = run(299, splits).unwrap().replay;
    assert_eq!(active.positions[0].shares, 2);
    assert!(active.delisting_claims.is_empty());

    let paid = run(389, splits).unwrap().replay;
    assert_eq!(paid.delisting_claims[0].shares, 2);
    assert_eq!(paid.delisting_claims[0].state, DelistingState::Paid);
    assert_eq!(paid.delisting_postings[0].cash_delta, 250_000_000);
    assert!(paid.positions.is_empty());

    let revised = run(390, splits).unwrap().replay;
    assert_eq!(&revised.events[..paid.events.len()], paid.events);
    assert_eq!(revised.decisions, paid.decisions);
    assert_eq!(revised.delisting_postings[0], paid.delisting_postings[0]);
    assert_eq!(revised.delisting_claims[0].shares, 10);
    assert_eq!(revised.delisting_postings[1].cash_delta, 1_000_000_000);
    assert_eq!(revised.delisting_postings[1].posted_at, start + 390);
    assert_eq!(revised.cash, paid.cash + 1_002_000_000);
    assert!(revised.positions.is_empty());

    let new_terms = run(420, splits).unwrap().replay;
    assert_eq!(new_terms.delisting_postings[2].cash_delta, 50_000_000);
    let restored = run(480, splits).unwrap().replay;
    assert!(restored.delisting_claims.is_empty());
    assert_eq!(restored.delisting_postings[3].cash_delta, -1_300_000_000);
    assert_eq!(restored.positions[0].shares, 10);
    assert_eq!(restored.positions[0].cost, 352_416_667);
    assert_eq!(restored.cash, active.cash + 2_000_000);

    let withdrawn = run(540, splits).unwrap().replay;
    assert_eq!(withdrawn.positions, active.positions);
    assert_eq!(withdrawn.cash, active.cash);
    assert_eq!(run(389, splits).unwrap().replay, paid);
    let canceled_while_retired = splits.replace("14:09:00Z", "14:06:45Z");
    let canceled = run(405, &canceled_while_retired).unwrap().replay;
    assert!(canceled.positions.is_empty());
    assert_eq!(canceled.delisting_claims[0].shares, 2);
    assert_eq!(canceled.delisting_postings[2].cash_delta, -1_000_000_000);
    assert_eq!(canceled.cash, paid.cash);

    let full_sale = include_str!("fixtures/synthetic-cross-section-split-delayed-liquidity.csv")
        .replace(",3,62,2", ",3,62,4");
    let full_sale = LiquidityTape::parse(&universe, &full_sale).unwrap();
    let flat = replay_with(389, splits, &full_sale).unwrap().replay;
    assert!(flat.positions.is_empty());
    assert!(flat.delisting_claims.is_empty());
    let newly_retired = replay_with(390, splits, &full_sale).unwrap().replay;
    assert_eq!(&newly_retired.events[..flat.events.len()], flat.events);
    assert!(newly_retired.positions.is_empty());
    assert_eq!(newly_retired.delisting_claims[0].shares, 8);
    assert_eq!(
        newly_retired.delisting_postings[0].cash_delta,
        1_000_000_000
    );

    let after_retirement = splits
        .replace("14:01:59Z", "14:05:01Z")
        .replace("14:06:30Z", "14:06:31Z");
    // Use a wider effective horizon so the invalid split falls within the requested replay.
    assert!(prices
        .cross_section_total_return_with_delistings(
            &liquidity,
            CrossSectionConfig {
                known_at: start + 391,
                through_at: start + 360,
                ..settings(start, 4)
            },
            CrossSectionTotalReturnSources {
                calendar_csv: concat!(
                    include_str!("fixtures/synthetic-cross-section-return-calendar.csv"),
                    "2025-06-02,2025-06-02T14:05:30Z,2025-06-02T14:06:00Z,-240,regular\n",
                ),
                splits_csv: Some(&after_retirement),
                dividends_csv: None,
                currency: "USD",
                lookback_sessions: 1,
                net: false,
            },
            None,
            Some(include_str!(
                "fixtures/synthetic-cross-section-return-delisting-terms.csv"
            )),
        )
        .unwrap_err()
        .contains("split A-SPLIT could not post"));
}

#[test]
fn inserts_a_first_time_late_split_before_preserved_fills_and_paid_distributions() {
    use marketweft_core::CrossSectionTotalReturnSources;
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-liquidity.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let reports = include_str!("fixtures/synthetic-cross-section-return-late-split.csv");
    let run = |offset, splits| {
        prices.cross_section_total_return_with_settlements(
            &liquidity,
            CrossSectionConfig {
                known_at: start + offset,
                through_at: start + 240,
                ..settings(start, 4)
            },
            CrossSectionTotalReturnSources {
                calendar_csv: include_str!("fixtures/synthetic-cross-section-return-calendar.csv"),
                splits_csv: Some(splits),
                dividends_csv: Some(include_str!(
                    "fixtures/synthetic-cross-section-return-dividends.csv"
                )),
                currency: "USD",
                lookback_sessions: 1,
                net: true,
            },
            Some(include_str!(
                "fixtures/synthetic-cross-section-split-rescheduled-settlements.csv"
            )),
        )
    };

    let before = run(247, reports).unwrap().replay;
    assert!(before.positions.is_empty());
    assert_eq!(before.cash, 721_566_667);
    assert_eq!(before.dividend_postings[0].entitled_shares, 2);
    assert_eq!(before.split_postings[0].posting.fraction_cost, 211_450_000);
    let late = run(248, reports).unwrap().replay;
    assert_eq!(&late.events[..before.events.len()], before.events);
    assert_eq!(late.decisions, before.decisions);
    assert_eq!(late.fees, before.fees);
    let receipt = &late.events[before.events.len()];
    assert!(
        matches!(receipt.event.action, PaperAction::LateSplit { effective_at, .. } if effective_at == start + 119)
    );
    assert_eq!(receipt.event.observed_at, start + 248);
    assert_eq!(receipt.receipt.cash_delta, -20_666_667);
    assert_eq!(
        (late.positions[0].shares, late.positions[0].cost),
        (2, 253_740_000)
    );
    assert_eq!(
        late.split_postings[0].posting.receipt_id,
        late.split_postings[1].posting.receipt_id
    );
    assert_eq!(late.split_postings[1].posting.shares_before, 8);
    assert_eq!(late.split_postings[1].posting.fraction_cost, 84_580_000);
    assert_eq!(
        late.split_postings[1].report_observed_at,
        before.split_postings[0].report_observed_at
    );
    assert_eq!(late.dividend_postings.last().unwrap().cash_delta, 1_500_000);
    assert_eq!(late.cash, 723_066_667);
    assert_eq!(late.equity, Some(1_103_066_667));

    let withdrawn = run(252, reports).unwrap().replay;
    assert!(withdrawn.positions.is_empty());
    assert_eq!(withdrawn.cash, before.cash);
    assert_eq!(
        withdrawn.split_postings[0].posting.fraction_cost,
        211_450_000
    );
    assert_eq!(run(247, reports).unwrap().replay, before);
    let insufficient = reports.replace("14:04:08Z,split,3,1", "14:04:08Z,split,1,4");
    assert!(run(248, &insufficient)
        .unwrap_err()
        .contains("recorded sale that exceeds"));
    let on_close = reports.replace("14:01:59Z", "14:02:00Z");
    assert!(run(248, &on_close)
        .unwrap_err()
        .contains("falls exactly at a scheduled decision close"));
}

#[test]
fn reconciles_delayed_execution_and_pre_split_dividend_entitlement() {
    use marketweft_core::CrossSectionTotalReturnSources;
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-delayed-liquidity.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let reports = include_str!("fixtures/synthetic-cross-section-return-late-split.csv");
    let dividends = concat!(
        include_str!("fixtures/synthetic-cross-section-return-dividends.csv"),
        "A,DEMO:ALFA,A-PRE,2025-06-02T14:01:30Z,2025-06-02T14:01:55Z,2025-06-02T14:02:30Z,2025-06-02T14:02:31Z,USD,1,0\n"
    );
    let run = |offset| {
        prices.cross_section_total_return_with_settlements(
            &liquidity,
            CrossSectionConfig {
                known_at: start + offset,
                through_at: start + 240,
                ..settings(start, 4)
            },
            CrossSectionTotalReturnSources {
                calendar_csv: include_str!("fixtures/synthetic-cross-section-return-calendar.csv"),
                splits_csv: Some(reports),
                dividends_csv: Some(dividends),
                currency: "USD",
                lookback_sessions: 1,
                net: true,
            },
            Some(include_str!(
                "fixtures/synthetic-cross-section-split-rescheduled-settlements.csv"
            )),
        )
    };

    let before = run(247).unwrap().replay;
    assert!(before.positions.is_empty());
    assert_eq!(before.cash, 724_566_667);
    assert!(before.events.iter().any(|row| {
        row.event.observed_at == start + 120
            && matches!(row.event.action, PaperAction::Fill { price_at, shares: 1, .. } if price_at == start + 110)
            && row.receipt.rejection.is_none()
    }));

    let late = run(248).unwrap().replay;
    assert_eq!(&late.events[..before.events.len()], before.events);
    assert_eq!(late.decisions, before.decisions);
    assert_eq!(late.split_postings[0].posting.shares_before, 4);
    assert_eq!(late.split_postings[1].posting.shares_before, 10);
    assert_eq!(late.split_postings[1].posting.fraction_cost, 35_241_666);
    assert_eq!(
        (late.positions[0].shares, late.positions[0].cost),
        (3, 317_175_001)
    );
    assert_eq!(
        late.dividend_postings[late.dividend_postings.len() - 2..]
            .iter()
            .map(|row| row.cash_delta)
            .collect::<Vec<_>>(),
        [2_000_000, 1_000_000]
    );
    assert_eq!(late.cash, 717_233_333);
    assert_eq!(late.equity, Some(1_287_233_333));

    let withdrawn = run(252).unwrap().replay;
    assert!(withdrawn.positions.is_empty());
    // Withdrawing the split does not change the execution time used for the earlier dividend.
    assert_eq!(withdrawn.cash, before.cash + SCALE as i128);
    assert_eq!(withdrawn.equity, Some(withdrawn.cash));
    assert_eq!(run(247).unwrap().replay, before);
}

#[test]
fn moves_a_posted_split_to_the_other_side_of_a_frozen_sale() {
    use marketweft_core::CrossSectionTotalReturnSources;
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-liquidity.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let schedules = include_str!("fixtures/synthetic-cross-section-return-backdated-split.csv");
    let run = |offset, reports| {
        prices.cross_section_total_return_replay(
            &liquidity,
            CrossSectionConfig {
                known_at: start + offset,
                through_at: start + 240,
                ..settings(start, 4)
            },
            CrossSectionTotalReturnSources {
                calendar_csv: include_str!("fixtures/synthetic-cross-section-return-calendar.csv"),
                splits_csv: Some(reports),
                dividends_csv: Some(include_str!(
                    "fixtures/synthetic-cross-section-return-dividends.csv"
                )),
                currency: "USD",
                lookback_sessions: 1,
                net: true,
            },
        )
    };
    let prior = run(209, schedules).unwrap().replay;
    let moved = run(210, schedules).unwrap().replay;
    assert_eq!(&moved.events[..prior.events.len()], prior.events);
    assert_eq!(
        (moved.positions[0].shares, moved.positions[0].cost),
        (3, 120_266_667)
    );
    assert_eq!(moved.cash, 763_250_000);
    assert_eq!(moved.dividend_postings.last().unwrap().cash_delta, -250_000);
    assert_eq!(moved.split_postings[0].posting.shares_before, 1);
    assert_eq!(moved.split_postings[0].posting.effective_at, start + 135);
    assert_eq!(moved.split_postings[0].report_observed_at, start + 210);
    assert!(matches!(
        moved.events[prior.events.len()].event.action,
        PaperAction::MoveSplit { .. }
    ));
    assert_eq!(
        moved.events[prior.events.len()].receipt.realized_delta,
        -120_266_667
    );
    let reverse = run(240, schedules).unwrap().replay;
    assert_eq!(reverse.equity, Some(953_250_000));
    assert_eq!(reverse.positions[0].shares, 1);
    assert_eq!(run(209, schedules).unwrap().replay, prior);

    let on_close = schedules.replace("14:02:15Z", "14:02:00Z");
    assert!(run(210, &on_close)
        .unwrap_err()
        .contains("falls exactly at a scheduled decision close"));
}

#[test]
fn restates_later_split_and_payment_after_an_earlier_ratio_change_or_cancellation() {
    use marketweft_core::CrossSectionTotalReturnSources;
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-liquidity.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let run = |known| {
        prices
            .cross_section_total_return_with_settlements(
                &liquidity,
                CrossSectionConfig {
                    known_at: start + known,
                    through_at: start + 240,
                    ..settings(start, 4)
                },
                CrossSectionTotalReturnSources {
                    calendar_csv: include_str!(
                        "fixtures/synthetic-cross-section-return-calendar.csv"
                    ),
                    splits_csv: Some(include_str!(
                        "fixtures/synthetic-cross-section-return-split-chain-reconciliation.csv"
                    )),
                    dividends_csv: Some(include_str!(
                        "fixtures/synthetic-cross-section-return-dividends.csv"
                    )),
                    currency: "USD",
                    lookback_sessions: 1,
                    net: true,
                },
                Some(include_str!(
                    "fixtures/synthetic-cross-section-split-rescheduled-settlements.csv"
                )),
            )
            .unwrap()
            .replay
    };
    let known = run(247);
    assert_eq!(known.cash, 773_833_333);
    assert_eq!(known.positions[0].shares, 1);
    assert_eq!(known.split_postings[1].posting.fraction_cost, 60_133_333);
    let revised = run(248);
    assert_eq!(revised.cash, 774_583_333);
    assert_eq!(
        (revised.positions[0].shares, revised.positions[0].cost),
        (2, 240_533_334)
    );
    assert_eq!(&revised.events[..known.events.len()], known.events);
    let reverse = &revised.split_postings[1];
    assert_eq!(reverse.report_observed_at, start);
    assert_eq!(reverse.posting.observed_at, start + 248);
    assert_eq!(
        (reverse.posting.shares_before, reverse.posting.fraction_cost),
        (7, 40_088_889)
    );
    assert_eq!(
        reverse.posting.receipt_id,
        revised.split_postings[0].posting.receipt_id
    );
    assert_eq!(revised.fraction_movements[1].realized_delta, 49_800_000);
    assert_eq!(revised.fraction_movements[2].realized_delta, -29_755_556);
    assert_eq!(
        revised.dividend_postings.last().unwrap().cash_delta,
        750_000
    );

    let cancelled = run(252);
    assert_eq!(cancelled.cash, 773_083_333);
    assert_eq!(cancelled.equity, Some(cancelled.cash));
    assert!(cancelled.positions.is_empty());
    assert_eq!(cancelled.split_postings.len(), 1);
    let reverse = &cancelled.split_postings[0].posting;
    assert_eq!(
        (
            reverse.shares_before,
            reverse.shares_after,
            reverse.fraction_cost
        ),
        (1, 0, 120_266_667)
    );
    assert_eq!(
        cancelled.dividend_postings.last().unwrap().cash_delta,
        -1_500_000
    );
    assert_eq!(cancelled.decisions, known.decisions);
    assert_eq!(cancelled.turnover, known.turnover);
    assert_eq!(run(247), known);
}

#[test]
fn amendments_preserve_accepted_fills_and_restate_dependent_dividends() {
    use marketweft_core::CrossSectionTotalReturnSources;
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-liquidity.csv"),
    )
    .unwrap();
    let splits =
        include_str!("fixtures/synthetic-cross-section-return-split-fill-reconciliation.csv");
    let dividends = include_str!("fixtures/synthetic-cross-section-return-dividends.csv");
    let start = universe.checkpoints()[0];
    let run = |known, reports, dividends| {
        prices.cross_section_total_return_replay(
            &liquidity,
            CrossSectionConfig {
                known_at: start + known,
                through_at: start + 240,
                ..settings(start, 4)
            },
            CrossSectionTotalReturnSources {
                calendar_csv: include_str!("fixtures/synthetic-cross-section-return-calendar.csv"),
                splits_csv: Some(reports),
                dividends_csv: Some(dividends),
                currency: "USD",
                lookback_sessions: 1,
                net: true,
            },
        )
    };
    let as_of = |known| run(known, splits, dividends).unwrap().replay;
    let original = as_of(209);
    assert_eq!(original.positions[0].shares, 4);
    assert_eq!(original.positions[0].cost, 240_533_334);
    assert_eq!(original.cash, 763_500_000);
    let corrected = as_of(210);
    assert_eq!(&corrected.events[..original.events.len()], original.events);
    assert_eq!(corrected.positions[0].shares, 7);
    assert_eq!(corrected.positions[0].cost, 280_622_223);
    assert_eq!(corrected.cash, 764_250_000);
    let basis = &corrected.events[original.events.len()];
    assert!(matches!(
        basis.event.action,
        PaperAction::CorrectSplit { .. }
    ));
    assert_eq!(
        (basis.receipt.cash_delta, basis.receipt.realized_delta),
        (0, 40_088_889)
    );
    let dividend = corrected.dividend_postings.last().unwrap();
    assert_eq!(
        (dividend.observed_at, dividend.posted_at),
        (start + 195, start + 210)
    );
    assert_eq!(
        (dividend.entitled_shares, dividend.cash_delta),
        (7, 750_000)
    );
    assert_eq!(
        (dividend.gross_delta, dividend.withholding_delta),
        (6_000_000, Some(5_250_000))
    );

    let revised = as_of(215);
    assert_eq!(
        (revised.positions[0].shares, revised.positions[0].cost),
        (10, 300_666_667)
    );
    assert_eq!(revised.cash, 765_000_000);
    let withdrawn = as_of(220);
    assert_eq!(
        (withdrawn.positions[0].shares, withdrawn.positions[0].cost),
        (1, 120_266_667)
    );
    assert_eq!(withdrawn.cash, 762_750_000);
    assert_eq!(
        withdrawn.dividend_postings.last().unwrap().cash_delta,
        -2_250_000
    );
    assert!(withdrawn.split_postings.is_empty());
    assert_eq!(withdrawn.decisions, original.decisions);
    assert_eq!(withdrawn.turnover, original.turnover);
    assert_eq!(withdrawn.fees, original.fees);
    assert_eq!(as_of(209), original);

    let impossible = splits.replace("14:03:30Z,split,3,1", "14:03:30Z,split,1,2");
    assert!(run(210, &impossible, dividends)
        .unwrap_err()
        .contains("recorded sale that exceeds the revised whole-share holdings"));

    let pending = splits.replace("14:03:30Z,split,3,1", "14:03:10Z,split,3,1");
    let with_late_terms = run(195, &pending, dividends).unwrap().replay;
    assert_eq!(with_late_terms.dividend_postings[0].entitled_shares, 7);
    assert_eq!(with_late_terms.cash, corrected.cash);
}

const CANDIDATES: [CrossSectionCandidate; 2] = [
    CrossSectionCandidate {
        top_listings: 2,
        lookback_seconds: 60,
    },
    CrossSectionCandidate {
        top_listings: 1,
        lookback_seconds: 60,
    },
];

fn settings(start: i64, known: i64) -> CrossSectionConfig {
    CrossSectionConfig {
        from_at: start + 60,
        through_at: start + 360,
        known_at: start + known * 60,
        decision_seconds: 60,
        lookback_seconds: 60,
        top_listings: 1,
        target_shares: 4,
        limit_buffer_bps: 1000,
        participation_bps: 10000,
        paper: PaperConfig {
            starting_cash: i128::from(SCALE) * 1000,
            max_committed_cost: i128::from(SCALE) * 1000,
            max_position_shares: 10,
            fee_per_share: SCALE / 10,
            fee_per_order: SCALE / 2,
        },
    }
}

#[test]
fn cross_section_folds_freeze_training_and_test_disjoint_windows_on_new_accounts() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let liquidity = LiquidityTape::parse(&universe, WALK_LIQUIDITY).unwrap();
    let start = universe.checkpoints()[0];
    let run = |prices: &str, known| {
        PriceBook::parse(&universe, prices)
            .unwrap()
            .cross_section_walk_forward(
                &liquidity,
                CrossSectionWalkConfig {
                    replay: settings(start, known),
                    training_decisions: 2,
                    test_decisions: 2,
                    candidates: &CANDIDATES,
                    corporate: None,
                },
            )
            .unwrap()
    };
    assert!(run(PRICES, 3).is_empty());
    let first = run(PRICES, 4);
    let all = run(PRICES, 6);
    assert_eq!(first, all[..1]);
    assert_eq!(all, run(PRICES, 7));
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].training_through, start + 120);
    assert_eq!(all[0].test_from, start + 180);
    assert_eq!(all[0].test_through, start + 240);
    assert_eq!(all[1].test_from, start + 300);
    let winners = &all[0].training_scores;
    assert_eq!(winners[0].candidate, CANDIDATES[1]);
    assert_eq!(winners[0].equity, Some(999_300_000));
    assert_eq!(winners[1].equity, None);
    assert_eq!(winners[1].missing_observations, 1);
    let test = all[0].test_score.as_ref().unwrap();
    assert_eq!(test.candidate, winners[0].candidate);
    assert_eq!(test.accepted_fills, 1);
    assert_eq!(test.turnover, 484_000_000);
    assert_eq!(test.fees, 900_000);
    assert_eq!(test.equity, Some(999_100_000));
    let revised_prices = PRICES.replace(
        "RISK,A,2025-06-02T14:04:00Z,2025-06-02T14:04:00Z,121",
        "RISK,A,2025-06-02T14:04:00Z,2025-06-02T14:04:00Z,127",
    );
    let revised = run(&revised_prices, 6);
    assert_eq!(revised[0].training_scores, all[0].training_scores);
    assert_eq!(
        revised[0].test_score.as_ref().unwrap().equity,
        Some(1_023_100_000)
    );
}

#[test]
fn cross_section_folds_reuse_observed_corporate_cash_in_test_accounts() {
    let universe = parse_universe(ACTION_MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(&universe, WALK_LIQUIDITY).unwrap();
    let request = CrossSectionWalkConfig {
        replay: settings(universe.checkpoints()[0], 8),
        training_decisions: 3,
        test_decisions: 3,
        candidates: &CANDIDATES,
        corporate: Some(CrossSectionActionSources {
            dividends: DIVIDENDS,
            delistings: DELISTING,
            account_currency: "USD",
        }),
    };
    let folded = prices
        .cross_section_walk_forward(&liquidity, request)
        .unwrap();
    assert_eq!(folded.len(), 1);
    assert_eq!(folded[0].training_scores[0].candidate, CANDIDATES[1]);
    let test = folded[0].test_score.as_ref().unwrap();
    assert_eq!(test.accepted_fills, 1);
    assert_eq!(test.cash, 1_015_100_000);
    assert_eq!(test.equity, Some(1_015_100_000));
    let capital_returns = CAPITAL_RETURNS
        .replace("14:05:00Z", "14:06:00Z")
        .replace("14:03:00Z", "14:05:00Z");
    let with_return = prices
        .cross_section_walk_with_distributions(&liquidity, request, "", &capital_returns)
        .unwrap();
    assert_eq!(with_return[0].training_scores, folded[0].training_scores);
    let test_with_return = with_return[0].test_score.as_ref().unwrap();
    assert_eq!(test_with_return.cash, test.cash + 10_000_000);
    assert_eq!(test_with_return.equity, Some(1_025_100_000));
    let no_actions = prices
        .cross_section_walk_forward(
            &liquidity,
            CrossSectionWalkConfig {
                corporate: None,
                ..request
            },
        )
        .unwrap();
    assert_eq!(no_actions[0].test_score.as_ref().unwrap().equity, None);
    let candidates = [CANDIDATES[0], CANDIDATES[0]];
    assert!(prices
        .cross_section_walk_forward(
            &liquidity,
            CrossSectionWalkConfig {
                candidates: &candidates,
                ..request
            }
        )
        .is_err());
}

#[test]
fn cross_section_capital_returns_use_pre_ex_fills_and_causal_cash_movements() {
    let universe = parse_universe(ACTION_MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(&universe, LIQUIDITY).unwrap();
    let start = universe.checkpoints()[0];
    let replay = |effective: i64, known, capital_returns| {
        let mut config = settings(start, known);
        config.through_at = start + effective * 60;
        book.cross_section_with_distributions(
            &liquidity,
            config,
            CrossSectionActionSources {
                account_currency: "USD",
                dividends: DIVIDENDS,
                delistings: DELISTING,
            },
            "",
            capital_returns,
        )
        .unwrap()
    };
    let before_ex = replay(6, 2, CAPITAL_RETURNS);
    assert!(before_ex.capital_return_claims.is_empty());
    assert!(before_ex.capital_return_postings.is_empty());
    assert!(replay(2, 8, CAPITAL_RETURNS)
        .capital_return_claims
        .is_empty());
    let before_payment = replay(4, 4, CAPITAL_RETURNS);
    let baseline = replay(4, 4, "");
    let claim = &before_payment.capital_return_claims[0];
    assert_eq!(claim.entitled_shares, 2);
    assert_eq!(claim.amount, 5_000_000);
    assert_eq!(claim.state, PortfolioDividendState::Receivable);
    assert_eq!(before_payment.positions[0].shares, 4);
    assert_eq!(before_payment.cash, baseline.cash);
    assert_eq!(
        before_payment.equity,
        baseline.equity.map(|value| value + 5_000_000)
    );
    assert!(before_payment.capital_return_postings.is_empty());
    let entitlement = before_payment
        .events
        .iter()
        .find(|row| Some(&row.event.id) == claim.position_receipt_id.as_ref())
        .unwrap();
    assert!(matches!(
        entitlement.event.action,
        PaperAction::Fill { shares: 2, .. }
    ));
    assert_eq!(entitlement.event.observed_at, start + 120);
    let payment = replay(6, 6, CAPITAL_RETURNS);
    assert_eq!(
        payment.capital_return_claims[0].state,
        PortfolioDividendState::Paid
    );
    assert_eq!(payment.cash, 1_045_600_000);
    assert_eq!(payment.capital_return_postings[0].cash_delta, 5_000_000);
    assert_eq!(payment.capital_return_postings[0].posted_at, start + 300);
    let receipt = payment.capital_return_postings[0]
        .receipt_id
        .as_deref()
        .unwrap();
    assert!(payment.events.iter().any(|row| row.event.id == receipt
        && matches!(row.event.action, PaperAction::CorporateCash { .. })));
    assert_eq!(replay(4, 6, CAPITAL_RETURNS).cash, baseline.cash);
    let revision = replay(6, 7, CAPITAL_RETURNS);
    let currencies = revision
        .capital_return_postings
        .iter()
        .map(|row| {
            (
                row.currency.as_str(),
                row.cash_delta,
                row.receipt_id.is_some(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        currencies,
        [
            ("USD", 5_000_000, true),
            ("USD", -5_000_000, true),
            ("EUR", 6_000_002, false)
        ]
    );
    assert_eq!(revision.cash, 1_056_600_000);
    assert_eq!(revision.capital_return_claims[0].amount, 6_000_002);
    let canceled = replay(6, 8, CAPITAL_RETURNS);
    assert_eq!(
        canceled.capital_return_claims[0].state,
        PortfolioDividendState::NoPayment
    );
    assert_eq!(canceled.capital_return_postings[3].cash_delta, -6_000_002);
    assert_eq!(canceled.cash, 536_600_000);
    let reordered = CAPITAL_RETURNS.lines().collect::<Vec<_>>();
    let reordered = [reordered[0], reordered[3], reordered[2], reordered[1]].join("\n");
    assert_eq!(
        replay(4, 4, &reordered).capital_return_postings,
        before_payment.capital_return_postings
    );
    assert_eq!(
        replay(6, 7, &reordered).capital_return_postings,
        revision.capital_return_postings
    );
}

#[test]
fn delisting_settlement_is_causal_and_cancellation_restores_exact_basis() {
    let universe = parse_universe(ACTION_MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(&universe, LIQUIDITY).unwrap();
    let start = universe.checkpoints()[0];
    let replay = |effective: i64, known: i64, terms: &str| {
        let mut config = settings(start, known);
        config.through_at = start + effective * 60;
        book.cross_section_with_actions(&liquidity, config, DIVIDENDS, terms, "USD")
            .unwrap()
    };

    let before = replay(6, 4, DELISTING);
    assert_eq!(before.positions[0].shares, 4);
    assert!(before.delisting_claims.is_empty());
    let missing = replay(6, 5, "");
    assert_eq!(
        missing.delisting_claims[0].state,
        DelistingState::MissingProceeds
    );
    assert_eq!(missing.equity, None);
    let receivable = replay(6, 5, DELISTING);
    assert!(receivable.positions.is_empty());
    assert_eq!(
        receivable.delisting_claims[0].state,
        DelistingState::Receivable
    );
    assert_eq!(receivable.delisting_claims[0].amount, Some(500_000_000));
    assert_eq!(receivable.cash, 540_600_000);
    assert_eq!(receivable.equity, Some(1_040_600_000));
    assert!(receivable.delisting_postings.is_empty());
    assert!(replay(4, 7, DELISTING).delisting_postings.is_empty());

    let paid = replay(6, 6, DELISTING);
    assert_eq!(paid.delisting_claims[0].state, DelistingState::Paid);
    assert_eq!(paid.delisting_postings[0].cash_delta, 500_000_000);
    assert_eq!(paid.cash, 1_040_600_000);
    let revised = replay(6, 7, DELISTING);
    assert_eq!(revised.delisting_postings[1].cash_delta, 20_000_000);
    assert_eq!(revised.cash, 1_056_600_000);
    let restored = replay(6, 8, DELISTING);
    assert!(restored.delisting_claims.is_empty());
    assert_eq!(restored.delisting_postings[2].cash_delta, -520_000_000);
    assert_eq!(restored.cash, 536_600_000);
    assert_eq!(restored.positions[0].shares, before.positions[0].shares);
    assert_eq!(restored.positions[0].cost, before.positions[0].cost);
    assert_eq!(restored.equity, Some(1_069_000_000));
    assert_eq!(restored.turnover, 462_000_000);
    assert_eq!(restored.fees, 1_400_000);
    assert_eq!(
        restored.events.last().unwrap().receipt.cash_delta,
        -520_000_000
    );
    assert_eq!(replay(6, 5, DELISTING), receivable);
}

#[test]
fn paper_successor_shares_observe_terms_holdings_deliveries_and_marks_independently() {
    let universe = parse_universe(ACTION_MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(&universe, LIQUIDITY).unwrap();
    let start = universe.checkpoints()[0];
    let sources = CrossSectionActionSources {
        dividends: DIVIDENDS,
        delistings: DELISTING,
        account_currency: "USD",
    };
    let replay = |effective: i64, known: i64, liquidity: &LiquidityTape| {
        let query = CrossSectionConfig {
            through_at: start + effective,
            known_at: start + known,
            ..settings(start, 6)
        };
        book.cross_section_with_successor_shares(liquidity, query, sources, SUCCESSORS)
            .unwrap()
    };

    assert!(replay(360, 329, &liquidity).successor_claims.is_empty());
    let unpaid = replay(300, 330, &liquidity);
    let claim = &unpaid.successor_claims[0];
    assert_eq!(claim.state, SuccessorShareState::Receivable);
    assert_eq!(claim.position_at, start + 180);
    assert_eq!(claim.entitled_shares, 4);
    assert_eq!(claim.terms.successor_listing, "B");
    assert_eq!((claim.shares.numerator, claim.shares.denominator), (4, 3));
    assert_eq!(claim.mark.unwrap().observed_at, start + 300);
    assert_eq!(claim.value, Some(97_200_000));
    assert_eq!(unpaid.cash, 540_600_000);
    assert_eq!(unpaid.equity, Some(1_137_800_000));
    let missing_mark = replay(360, 330, &liquidity);
    assert_eq!(
        missing_mark.successor_claims[0].state,
        SuccessorShareState::Delivered
    );
    assert_eq!(missing_mark.successor_claims[0].value, None);
    assert_eq!(missing_mark.equity, None);

    let paid = replay(360, 360, &liquidity);
    assert_eq!(
        paid.successor_claims[0].state,
        SuccessorShareState::Delivered
    );
    assert_eq!(paid.cash, 1_040_600_000);
    assert_eq!(paid.equity, Some(1_137_800_000));
    assert!(paid.positions.is_empty());
    let revised = replay(360, 420, &liquidity);
    assert_eq!(
        revised.successor_claims[0].state,
        SuccessorShareState::Receivable
    );
    assert_eq!(revised.successor_claims[0].shares.numerator, 2);
    assert_eq!(revised.equity, Some(1_202_400_000));
    let zeroed = replay(360, 450, &liquidity);
    assert_eq!(
        zeroed.successor_claims[0].state,
        SuccessorShareState::NoDistribution
    );
    assert_eq!(zeroed.successor_claims[0].value, Some(0));
    assert_eq!(zeroed.equity, Some(1_056_600_000));
    let canceled = replay(360, 480, &liquidity);
    assert!(canceled.successor_claims.is_empty());
    assert_eq!(canceled.positions[0].shares, 4);
    assert_eq!(paid, replay(360, 360, &liquidity));

    let late = LIQUIDITY.replace(
        "14:03:00Z,2025-06-02T14:03:00Z",
        "14:03:30Z,2025-06-02T14:04:00Z",
    );
    let late = LiquidityTape::parse(&universe, &late).unwrap();
    let boundary = replay(360, 360, &late);
    assert_eq!(boundary.delisting_claims[0].shares, 4);
    assert_eq!(boundary.successor_claims[0].entitled_shares, 2);
    assert_eq!(boundary.successor_claims[0].position_at, start + 120);
}

#[test]
fn walk_forward_includes_only_successors_visible_in_its_own_test_account() {
    let universe = parse_universe(ACTION_MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(&universe, WALK_LIQUIDITY).unwrap();
    let request = CrossSectionWalkConfig {
        replay: settings(universe.checkpoints()[0], 8),
        training_decisions: 2,
        test_decisions: 4,
        candidates: &CANDIDATES,
        corporate: Some(CrossSectionActionSources {
            dividends: DIVIDENDS,
            delistings: DELISTING,
            account_currency: "USD",
        }),
    };
    let baseline = prices
        .cross_section_walk_forward(&liquidity, request)
        .unwrap();
    let shares = prices
        .cross_section_walk_with_successor_shares(&liquidity, request, SUCCESSORS)
        .unwrap();
    assert_eq!(shares[0].training_scores, baseline[0].training_scores);
    let previous = baseline[0].test_score.as_ref().unwrap();
    let current = shares[0].test_score.as_ref().unwrap();
    assert_eq!(current.cash, previous.cash);
    assert_eq!(current.equity, Some(previous.equity.unwrap() + 97_200_000));
}

#[test]
fn paper_successor_deliveries_reference_accepted_observed_fills_and_reverse_exactly() {
    let universe = parse_universe(ACTION_MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(&universe, LIQUIDITY).unwrap();
    let start = universe.checkpoints()[0];
    let sources = CrossSectionActionSources {
        dividends: DIVIDENDS,
        delistings: DELISTING,
        account_currency: "USD",
    };
    let query = |known| CrossSectionConfig {
        known_at: start + known,
        ..settings(start, 6)
    };
    let journal = |known, tape: &LiquidityTape, terms| {
        book.cross_section_successor_delivery_journal(tape, query(known), sources, terms)
            .unwrap()
    };
    assert!(journal(330, &liquidity, SUCCESSORS).is_empty());
    let first = journal(360, &liquidity, SUCCESSORS);
    assert_eq!(first.len(), 1);
    let row = &first[0];
    assert_eq!(row.delivery.entitled_shares, 4);
    assert_eq!(row.delivery.position_observed_at, start + 180);
    assert_eq!(row.delivery.position_effective_at, start + 180);
    assert_eq!(row.delivery.posted_at, start + 360);
    assert_eq!(
        (row.delivery.delta.numerator, row.delivery.delta.denominator),
        (4, 3)
    );
    let replay = book
        .cross_section_with_successor_shares(&liquidity, query(360), sources, SUCCESSORS)
        .unwrap();
    let cause = replay
        .events
        .iter()
        .find(|item| item.event.id == row.position_receipt_id)
        .unwrap();
    assert!(
        matches!(&cause.event.action, PaperAction::Fill { source_id, .. } if source_id == "Q-9007199254740996")
    );
    assert_eq!(cause.receipt.rejection, None);
    assert_eq!(row.delivery.balance, replay.successor_claims[0].shares);

    let final_rows = journal(480, &liquidity, SUCCESSORS);
    assert_eq!(final_rows.len(), 2);
    assert_eq!(final_rows[0], *row);
    assert_eq!(final_rows[1].position_receipt_id, row.position_receipt_id);
    assert_eq!(final_rows[1].delivery.posted_at, start + 420);
    assert_eq!(
        (
            final_rows[1].delivery.delta.numerator,
            final_rows[1].delivery.delta.denominator
        ),
        (-4, 3)
    );
    assert_eq!(final_rows[1].delivery.balance.numerator, 0);
    assert_eq!(first, journal(360, &liquidity, SUCCESSORS));

    let immediate = SUCCESSORS.replace("14:09:00Z", "14:06:00Z");
    let correction = journal(420, &liquidity, &immediate);
    assert_eq!(
        (
            correction[1].delivery.delta.numerator,
            correction[1].delivery.delta.denominator
        ),
        (2, 3)
    );
    assert_eq!(correction[1].delivery.balance.numerator, 2);

    let late = LIQUIDITY.replace(
        "14:03:00Z,2025-06-02T14:03:00Z",
        "14:03:30Z,2025-06-02T14:04:00Z",
    );
    let late_tape = LiquidityTape::parse(&universe, &late).unwrap();
    let boundary = journal(360, &late_tape, SUCCESSORS);
    assert_eq!(boundary[0].delivery.entitled_shares, 2);
    assert_eq!(boundary[0].delivery.position_observed_at, start + 120);
    assert_ne!(boundary[0].position_receipt_id, row.position_receipt_id);
}

#[test]
fn pays_dividends_only_on_pre_ex_shares_and_tracks_late_currency_corrections() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(&universe, LIQUIDITY).unwrap();
    let start = universe.checkpoints()[0];
    let replay = |effective: i64, known: i64| {
        let mut config = settings(start, known);
        config.through_at = start + effective * 60;
        book.cross_section_with_dividends(&liquidity, config, DIVIDENDS, "USD")
            .unwrap()
    };

    assert!(replay(6, 4).dividend_postings.is_empty());
    assert!(replay(4, 7).dividend_postings.is_empty());
    let paid = replay(6, 6);
    let payment = &paid.dividend_postings[0];
    assert!(!paid.has_reported_dividend_withholding);
    assert_eq!(payment.withholding_delta, None);
    assert_eq!(paid.dividend_postings.len(), 1);
    assert_eq!(payment.entitled_shares, 2);
    assert_eq!(payment.posted_at, start + 300);
    assert_eq!(payment.cash_delta, 4_000_000);
    assert_eq!(paid.cash, 540_600_000);
    assert_eq!(paid.equity, Some(1_073_000_000));
    assert_eq!(
        paid.events
            .iter()
            .find(|row| Some(&row.event.id) == payment.receipt_id.as_ref())
            .unwrap()
            .receipt
            .cash_delta,
        4_000_000
    );

    let revised = replay(6, 7);
    assert_eq!(revised.decisions, paid.decisions);
    assert_eq!(&revised.events[..paid.events.len()], paid.events.as_slice());
    assert_eq!(revised.dividend_postings.len(), 3);
    assert_eq!(revised.dividend_postings[1].cash_delta, -4_000_000);
    assert_eq!(revised.dividend_postings[1].currency, "USD");
    assert_eq!(revised.dividend_postings[2].cash_delta, 6_000_000);
    assert_eq!(revised.dividend_postings[2].currency, "EUR");
    assert!(revised.dividend_postings[2].receipt_id.is_none());
    assert_eq!(revised.cash, 536_600_000);
    assert_eq!(paid, replay(6, 6));
}

#[test]
fn paper_dividend_withholding_posts_only_net_same_currency_cash_and_rewinds() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(&universe, LIQUIDITY).unwrap();
    let start = universe.checkpoints()[0];
    let dividends = include_str!("fixtures/synthetic-paper-dividend-withholding.csv");
    let replay = |effective: i64, known: i64| {
        let mut config = settings(start, known);
        config.through_at = start + effective * 60;
        book.cross_section_with_dividends(&liquidity, config, dividends, "USD")
            .unwrap()
    };

    let before = replay(6, 4);
    assert!(before.has_reported_dividend_withholding);
    assert!(before.dividend_postings.is_empty());
    assert!(replay(4, 8).dividend_postings.is_empty());
    let paid = replay(6, 5);
    assert_eq!(paid.cash, 539_600_000);
    let refunded = replay(6, 6);
    assert_eq!(refunded.cash, 540_100_000);
    assert_eq!(refunded.dividend_postings[..1], paid.dividend_postings);
    let reversed = replay(6, 7);
    assert_eq!(reversed.cash, before.cash);
    assert_eq!(reversed.decisions, refunded.decisions);
    assert_eq!(
        &reversed.events[..refunded.events.len()],
        refunded.events.as_slice()
    );
    let cancelled = replay(6, 8);
    assert_eq!(cancelled.cash, before.cash);
    assert_eq!(cancelled.events, reversed.events);
    let postings: Vec<_> = cancelled
        .dividend_postings
        .iter()
        .map(|posting| {
            if let Some(id) = &posting.receipt_id {
                let receipt = cancelled
                    .events
                    .iter()
                    .find(|row| &row.event.id == id)
                    .unwrap();
                assert_eq!(receipt.receipt.cash_delta, posting.cash_delta);
            }
            assert_eq!(posting.entitled_shares, 2);
            (
                posting.currency.as_str(),
                posting.gross_delta,
                posting.withholding_delta.unwrap(),
                posting.cash_delta,
                posting.receipt_id.is_some(),
            )
        })
        .collect();
    assert_eq!(
        postings,
        [
            ("USD", 4_000_000, 1_000_000, 3_000_000, true),
            ("USD", 0, -500_000, 500_000, true),
            ("USD", -4_000_000, -500_000, -3_500_000, true),
            ("EUR", 6_000_000, 6_000_000, 0, false),
            ("EUR", -6_000_000, -6_000_000, 0, false),
        ]
    );
    assert_eq!(replay(6, 5), paid);

    let local = dividends.replace(",EUR,", ",USD,");
    let mut config = settings(start, 8);
    config.through_at = start + 6 * 60;
    let local = book
        .cross_section_with_dividends(&liquidity, config, &local, "USD")
        .unwrap();
    let cancellation = local.dividend_postings.last().unwrap();
    assert_eq!(cancellation.currency, "USD");
    assert_eq!(cancellation.withholding_delta, Some(-6_000_000));
    assert_eq!(cancellation.cash_delta, 0);
    assert!(cancellation.receipt_id.is_none());
    assert_eq!(local.cash, before.cash);
}

#[test]
fn ranking_orders_fill_only_against_later_prices_and_reconcile_fees() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(&universe, LIQUIDITY).unwrap();
    let start = universe.checkpoints()[0];
    let report = book
        .cross_section_replay(&liquidity, settings(start, 6))
        .unwrap();
    let fills: Vec<_> = report
        .events
        .iter()
        .filter_map(|entry| match &entry.event.action {
            PaperAction::Fill {
                source_id,
                price_at,
                shares,
                ..
            } => Some((source_id.as_str(), *price_at, *shares)),
            _ => None,
        })
        .collect();
    assert_eq!(
        fills,
        [
            ("Q-9007199254740995", start + 120, 2),
            ("Q-9007199254740996", start + 180, 2)
        ]
    );
    assert_eq!(report.decisions.len(), 6);
    assert_eq!(report.decisions[1].missing_count, 1);
    assert_eq!(report.positions.len(), 1);
    assert_eq!(report.positions[0].shares, 4);
    assert_eq!(report.positions[0].listing_id, "A");
    assert_eq!(report.cash, 536_600_000);
    assert_eq!(report.fees, 1_400_000);
    assert_eq!(report.equity, Some(1_069_000_000));
    let later = book
        .cross_section_replay(&liquidity, settings(start, 7))
        .unwrap();
    assert_eq!(later.decisions, report.decisions);
    assert_eq!(later.events, report.events);
    let before = book
        .cross_section_replay(&liquidity, settings(start, 1))
        .unwrap();
    assert_eq!(before.decisions.len(), 1);
    assert!(before.positions.is_empty());
    assert_eq!(before.cash, 1_000_000_000);
}

#[test]
fn unobserved_membership_never_enters_ranking_and_missing_marks_remain_explicit() {
    let reports = MEMBERSHIP.replace(
        "B-ADD,B,DEMO:BETA,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z",
        "B-ADD,B,DEMO:BETA,2025-06-02T14:03:00Z,2025-06-02T14:04:00Z",
    );
    let universe = parse_universe(&reports).unwrap();
    let revised = PRICES.replace(
        "RISK,B,2025-06-02T14:04:00Z,2025-06-02T14:04:00Z,81",
        "RISK,B,2025-06-02T14:04:00Z,2025-06-02T14:04:00Z,100",
    );
    let book = PriceBook::parse(&universe, &revised).unwrap();
    let liquidity = LiquidityTape::parse(&universe, LIQUIDITY).unwrap();
    let start = universe.checkpoints()[0];
    let report = book
        .cross_section_replay(&liquidity, settings(start, 6))
        .unwrap();
    assert_eq!(report.decisions[2].eligible_count, 1);
    assert_eq!(report.decisions[2].selected, ["A"]);
    assert_eq!(report.decisions[3].eligible_count, 2);
    assert_eq!(report.decisions[3].selected, ["B"]);
    assert!(report
        .events
        .iter()
        .any(|row| row.listing_id == "B" && row.event.observed_at == start + 240));
    let no_mark = revised
        .lines()
        .filter(|line| !line.starts_with("RISK,A,2025-06-02T14:06:00Z"))
        .collect::<Vec<_>>()
        .join("\n");
    let incomplete = PriceBook::parse(&universe, &no_mark)
        .unwrap()
        .cross_section_replay(&liquidity, settings(start, 6))
        .unwrap();
    assert!(incomplete.positions[0].mark.is_none());
    assert!(incomplete.equity.is_none());
}

#[test]
fn valuation_replay_freezes_decision_evidence_and_gates_orders_on_visible_closes() {
    use marketweft_core::{
        CrossSectionValuationSources, FinancialBook, ValuationScreenBasis, ValuationScreenMetric,
    };
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-valuation-liquidity.csv"),
    )
    .unwrap();
    let financials = FinancialBook::parse(
        include_str!("fixtures/synthetic-cross-section-valuation-filings.csv"),
        include_str!("fixtures/synthetic-cross-section-valuation-market-caps.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let run = |known, through, top_listings| {
        book.cross_section_valuation_replay(
            &liquidity,
            CrossSectionConfig {
                through_at: start + through,
                known_at: start + known,
                lookback_seconds: 0,
                top_listings,
                ..settings(start, 6)
            },
            CrossSectionValuationSources {
                financials: &financials,
                issuer_links: include_str!("fixtures/synthetic-cross-section-valuation-links.csv"),
                metric: ValuationScreenMetric::PriceEarnings,
                basis: ValuationScreenBasis::Annual,
            },
            None,
        )
        .unwrap()
    };
    let early = run(60, 240, 1);
    assert_eq!(early.replay.events.len(), 1);
    assert_eq!(early.replay.decisions[0].eligible_count, 1);
    assert_eq!(early.replay.decisions[0].missing_count, 1);
    assert_eq!(early.selections[0].market_cap.source_id, "A-CAP1");
    assert_eq!(early.selections[0].filings[0].source_id, "A-FY24");
    assert_eq!(early.selections[0].multiple_ticks, 10 * i128::from(SCALE));

    let late = run(420, 240, 1);
    assert_eq!(late.replay.decisions[0], early.replay.decisions[0]);
    assert_eq!(late.selections[0], early.selections[0]);
    assert_eq!(late.replay.decisions[1].selected, ["B"]);
    assert_eq!(late.replay.decisions[1].missing_count, 1);
    assert!(late
        .replay
        .events
        .iter()
        .all(|row| row.listing_id != "B" || row.event.observed_at >= start + 180));
    assert_eq!(late.replay.decisions[2].selected, ["B"]);
    assert_eq!(late.replay.decisions[2].eligible_count, 2);
    assert_eq!(late.replay.decisions[3].selected, ["A"]);
    assert_eq!(late.selections[3].filings[0].source_id, "A-FY24-REVISED");
    assert_eq!(late.selections[3].multiple_ticks, 12 * i128::from(SCALE));
    let both = run(420, 240, 2);
    assert_eq!(both.replay.decisions[2].selected, ["B", "A"]);
    assert_eq!(both.selections[3].filings[0].observed_at, start + 180);
    assert_eq!(both.selections[3].multiple_ticks, 20 * i128::from(SCALE));

    let filled = run(181, 240, 1);
    assert_eq!(filled.replay.positions[0].listing_id, "B");
    assert_eq!(filled.replay.positions[0].shares, 4);
    assert_eq!(filled.replay.cash, 669_300_000);
    assert_eq!(filled.replay.fees, 2_700_000);
    assert_eq!(filled.replay.turnover, 1_208_000_000);
    assert_eq!(filled.replay.equity, None);
    assert_eq!(late.replay.equity, Some(993_300_000));
}

#[test]
fn valuation_walk_excludes_missing_signals_and_freezes_the_training_winner() {
    use marketweft_core::{
        CrossSectionValuationCandidate, CrossSectionValuationWalkConfig, FinancialBook,
        ValuationScreenBasis::{Annual, Trailing},
        ValuationScreenMetric::{PriceEarnings, PriceSales},
    };
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let book = PriceBook::parse(&universe, PRICES).unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-valuation-liquidity.csv"),
    )
    .unwrap();
    let filings = include_str!("fixtures/synthetic-cross-section-valuation-filings.csv");
    let caps = include_str!("fixtures/synthetic-cross-section-valuation-market-caps.csv");
    let links = include_str!("fixtures/synthetic-cross-section-valuation-links.csv");
    let start = universe.checkpoints()[0];
    let candidates = [
        CrossSectionValuationCandidate {
            metric: PriceSales,
            basis: Annual,
            top_listings: 1,
        },
        CrossSectionValuationCandidate {
            metric: PriceEarnings,
            basis: Trailing,
            top_listings: 1,
        },
        CrossSectionValuationCandidate {
            metric: PriceEarnings,
            basis: Annual,
            top_listings: 1,
        },
    ];
    let run = |known, caps| {
        let financials = FinancialBook::parse(filings, caps).unwrap();
        book.cross_section_valuation_walk_forward(
            &liquidity,
            CrossSectionValuationWalkConfig {
                replay: CrossSectionConfig {
                    through_at: start + 240,
                    known_at: start + known,
                    lookback_seconds: 0,
                    ..settings(start, 4)
                },
                training_decisions: 2,
                test_decisions: 2,
                candidates: &candidates,
                financials: &financials,
                issuer_links: links,
                distributions: None,
            },
        )
        .unwrap()
    };
    assert!(run(239, caps).is_empty());
    let folds = run(240, caps);
    let fold = &folds[0];
    assert_eq!(fold.training_through, start + 120);
    assert_eq!(fold.test_from, start + 180);
    assert_eq!(fold.training_scores[0].candidate, candidates[2]);
    assert_eq!(fold.training_scores[0].accepted_fills, 1);
    assert_eq!(fold.training_scores[0].equity, Some(999_100_000));
    assert_eq!(fold.training_scores[2].candidate, candidates[1]);
    assert_eq!(fold.training_scores[2].ranked_observations, 0);
    let test = fold.test_score.as_ref().unwrap();
    assert_eq!(test.candidate, candidates[2]);
    assert_eq!(test.accepted_fills, 1);
    assert_eq!(test.equity, Some(995_100_000));
    let late = run(420, caps);
    assert_eq!(folds, late);
    let without_test_cap = caps
        .lines()
        .filter(|line| !line.contains("B-CAP3"))
        .collect::<Vec<_>>()
        .join("\n");
    let changed = run(420, &without_test_cap);
    assert_eq!(changed[0].training_scores, fold.training_scores);
    let changed_test = changed[0].test_score.as_ref().unwrap();
    assert_eq!(changed_test.candidate, test.candidate);
    assert_ne!(changed_test.equity, test.equity);
    let late_only = caps
        .lines()
        .filter(|line| !line.contains("14:01") && !line.contains("14:02"))
        .collect::<Vec<_>>()
        .join("\n");
    let no_winner = run(420, &late_only);
    assert!(no_winner[0]
        .training_scores
        .iter()
        .all(|score| score.ranked_observations == 0));
    assert!(no_winner[0].test_score.is_none());
}

#[test]
fn split_aware_replay_uses_observed_revisions_and_raw_execution_units() {
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-liquidity.csv"),
    )
    .unwrap();
    let reports = include_str!("fixtures/synthetic-cross-section-split-reports.csv");
    let start = universe.checkpoints()[0];
    let run = |known, reports| {
        prices.cross_section_with_splits(
            &liquidity,
            CrossSectionConfig {
                known_at: start + known,
                through_at: start + 240,
                ..settings(start, 4)
            },
            reports,
        )
    };
    let early = run(90, reports).unwrap();
    assert_eq!(early.positions[0].shares, 3);
    assert!(early.split_postings.is_empty());
    assert_eq!(early.reserved_cash, 132_100_000);
    let forward = run(120, reports).unwrap();
    assert_eq!(forward.decisions[1].selected, ["A"]);
    assert_eq!(forward.split_postings[0].posting.ratio.new_shares, 2);
    assert_eq!(forward.split_postings[0].posting.shares_after, 6);
    assert_eq!(forward.positions[0].shares, 6);
    assert_eq!(forward.cash, early.cash);
    let settled = run(181, reports).unwrap();
    assert_eq!(settled.positions[0].shares, 4);
    assert_eq!(settled.cash, 762_500_000);
    assert_eq!(settled.turnover, 484_000_000);
    assert_eq!(settled.split_postings.len(), 1);
    assert!(settled.events.iter().all(|row| !matches!(&row.event.action, PaperAction::Fill { source_id, .. } if source_id == "Q-2")));
    let reverse = run(240, reports).unwrap();
    assert_eq!(reverse.positions[0].shares, 1);
    assert_eq!(reverse.split_postings[1].posting.fraction_numerator, 1);
    assert_eq!(reverse.equity, None);
    assert_eq!(reverse.decisions[0], early.decisions[0]);
    assert_eq!(run(90, reports).unwrap(), early);

    let earlier_reverse = reports.replace(
        "14:04:00Z,2025-06-02T14:00:00Z,split,1,3",
        "14:03:50Z,2025-06-02T14:00:00Z,split,1,3",
    );
    let known_before_decision = format!("{earlier_reverse}A,DEMO:ALFA,A-REVERSE,2025-06-02T14:00:00Z,2025-06-02T14:03:50Z,2025-06-02T14:03:55Z,split,1,4\n");
    let changed_rank = run(240, &known_before_decision).unwrap();
    assert_eq!(changed_rank.decisions[..3], reverse.decisions[..3]);
    assert_eq!(reverse.decisions[3].selected, ["A"]);
    assert_eq!(changed_rank.decisions[3].selected, ["B"]);
    assert_eq!(changed_rank.split_postings[1].posting.fraction_numerator, 0);

    let revised = format!("{reports}A,DEMO:ALFA,A-SPLIT,2025-06-02T14:00:00Z,2025-06-02T14:02:00Z,2025-06-02T14:04:10Z,split,4,2\n");
    assert_eq!(
        run(251, &revised).unwrap().split_postings,
        reverse.split_postings
    );
    let cancelled = format!("{revised}A,DEMO:ALFA,A-SPLIT,2025-06-02T14:00:00Z,2025-06-02T14:02:00Z,2025-06-02T14:04:20Z,cancel,,\n");
    assert!(run(251, &cancelled).is_ok());
    let after_cancellation = run(260, &cancelled).unwrap();
    assert!(after_cancellation.positions.is_empty());
    assert_eq!(after_cancellation.split_postings.len(), 1);
    assert_eq!(
        after_cancellation.split_postings[0].posting.shares_before,
        1
    );
    let changed_after_fill = format!("{reports}A,DEMO:ALFA,A-SPLIT,2025-06-02T14:00:00Z,2025-06-02T14:02:00Z,2025-06-02T14:03:30Z,split,3,1\n");
    let reconciled = run(210, &changed_after_fill).unwrap();
    assert_eq!(reconciled.positions[0].shares, 7);
    assert_eq!(reconciled.positions[0].cost, 280_622_223);
    assert_eq!(reconciled.cash, settled.cash);
    assert_eq!(
        reconciled.events.last().unwrap().receipt.realized_delta,
        40_088_889
    );
    let late_only = format!("{}\nA,DEMO:ALFA,A-SPLIT,2025-06-02T14:00:00Z,2025-06-02T14:02:00Z,2025-06-02T14:02:15Z,split,2,1\n", reports.lines().next().unwrap());
    let before_report = run(134, &late_only).unwrap();
    let late_posting = run(135, &late_only).unwrap();
    assert_eq!(before_report.positions[0].shares, 2);
    assert_eq!(late_posting.positions[0].shares, 5);
    assert_eq!(late_posting.positions[0].cost, 302_071_429);
    assert_eq!(late_posting.cash, before_report.cash);
    assert_eq!(
        &late_posting.events[..before_report.events.len()],
        before_report.events
    );
    assert!(matches!(
        late_posting.events.last().unwrap().event.action,
        PaperAction::LateSplit { .. }
    ));
}

#[test]
fn total_return_strategy_links_sessions_but_accounts_for_cash_when_observed() {
    use marketweft_core::CrossSectionTotalReturnSources;
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-liquidity.csv"),
    )
    .unwrap();
    let start = universe.checkpoints()[0];
    let dividend_reports = include_str!("fixtures/synthetic-cross-section-return-dividends.csv");
    let run = |known: i64, net, dividends| {
        prices
            .cross_section_total_return_replay(
                &liquidity,
                CrossSectionConfig {
                    through_at: start + 240,
                    known_at: start + known,
                    decision_seconds: 0,
                    lookback_seconds: 0,
                    ..settings(start, 4)
                },
                CrossSectionTotalReturnSources {
                    calendar_csv: include_str!(
                        "fixtures/synthetic-cross-section-return-calendar.csv"
                    ),
                    currency: "USD",
                    lookback_sessions: 1,
                    net,
                    splits_csv: Some(include_str!(
                        "fixtures/synthetic-cross-section-return-splits.csv"
                    )),
                    dividends_csv: Some(dividends),
                },
            )
            .unwrap()
    };
    let early = run(120, true, dividend_reports);
    assert_eq!(early.replay.decisions[1].selected, ["A"]);
    assert_eq!(early.replay.positions[0].shares, 6);
    assert!(early.replay.dividend_postings.is_empty());
    let pending = run(180, true, dividend_reports);
    assert_eq!(pending.replay.decisions.len(), 2);
    assert_eq!(pending.replay.unresolved_dividends, 1);
    assert_eq!(pending.replay.cash, 762_500_000);
    let paid = run(195, true, dividend_reports);
    assert_eq!(paid.replay.unresolved_dividends, 0);
    assert_eq!(paid.replay.cash, 763_500_000);
    assert_eq!(paid.replay.dividend_postings[0].entitled_shares, 4);
    assert_eq!(paid.replay.dividend_postings[0].gross_delta, 8_000_000);
    assert_eq!(
        paid.replay.dividend_postings[0].withholding_delta,
        Some(7_000_000)
    );
    assert_eq!(paid.replay.dividend_postings[0].posted_at, start + 195);
    let net = run(240, true, dividend_reports);
    let gross = run(240, false, dividend_reports);
    assert_eq!(net.replay.decisions.len(), 3);
    assert_eq!(net.replay.decisions[2].selected, ["A"]);
    assert_eq!(gross.replay.decisions[2].selected, ["B"]);
    assert_eq!(net.decisions[2].baseline_at, start + 120);
    assert_eq!(
        net.decisions[2].selected[0]
            .window
            .as_ref()
            .unwrap()
            .split_count,
        1
    );
    assert_eq!(net.replay.split_postings.len(), 2);
    assert_eq!(net.replay.cash, gross.replay.cash);
    assert_eq!(net.replay.equity, None);
    assert_eq!(net.decisions[..2], early.decisions);
    assert_eq!(run(120, true, dividend_reports).replay, early.replay);
    let same_ex = dividend_reports.replace(
        "A-CASH,2025-06-02T14:01:00Z,2025-06-02T14:02:30Z",
        "A-CASH,2025-06-02T14:01:00Z,2025-06-02T14:01:59Z",
    );
    let same_ex = run(195, true, &same_ex);
    assert_eq!(same_ex.replay.dividend_postings[0].entitled_shares, 6);
    assert_eq!(same_ex.replay.dividend_postings[0].cash_delta, 1_500_000);
}

#[test]
fn observed_cash_in_lieu_revises_then_reopens_fractional_basis() {
    use marketweft_core::CrossSectionTotalReturnSources;
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let prices = PriceBook::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-prices.csv"),
    )
    .unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-liquidity.csv"),
    )
    .unwrap();
    let settlements = include_str!("fixtures/synthetic-cross-section-split-settlements.csv");
    let start = universe.checkpoints()[0];
    let run_with_splits = |known: i64, through: i64, cash_reports, splits| {
        prices
            .cross_section_total_return_with_settlements(
                &liquidity,
                CrossSectionConfig {
                    known_at: start + known,
                    through_at: start + through,
                    ..settings(start, 4)
                },
                CrossSectionTotalReturnSources {
                    calendar_csv: include_str!(
                        "fixtures/synthetic-cross-section-return-calendar.csv"
                    ),
                    currency: "USD",
                    lookback_sessions: 1,
                    net: true,
                    splits_csv: Some(splits),
                    dividends_csv: Some(include_str!(
                        "fixtures/synthetic-cross-section-return-dividends.csv"
                    )),
                },
                cash_reports,
            )
            .unwrap()
            .replay
    };
    let splits = include_str!("fixtures/synthetic-cross-section-return-splits.csv");
    let run = |known, through, cash_reports| run_with_splits(known, through, cash_reports, splits);
    let pending = run(244, 240, Some(settlements));
    assert_eq!(pending.cash, 763_500_000);
    assert_eq!(pending.equity, None);
    assert!(pending.fraction_movements.is_empty());
    let paid = run(245, 240, Some(settlements));
    assert_eq!(paid.cash, 773_833_333);
    assert_eq!(paid.equity, Some(963_833_333));
    assert_eq!(paid.fraction_movements[0].cash_delta, 10_333_333);
    assert_eq!(paid.fraction_movements[0].report_observed_at, start + 245);
    let basis = paid.split_postings[1].posting.fraction_cost;
    assert_eq!(
        paid.fraction_movements[0].realized_delta,
        10_333_333 - basis
    );

    let revised = run(250, 240, Some(settlements));
    assert_eq!(revised.cash, 778_500_000);
    assert_eq!(revised.fraction_movements[1].cash_delta, 4_666_667);
    assert_eq!(revised.fraction_movements[1].realized_delta, 4_666_667);
    let reopened = run(271, 240, Some(settlements));
    assert_eq!(reopened.cash, pending.cash);
    assert_eq!(reopened.equity, None);
    assert_eq!(reopened.fraction_movements.len(), 3);
    assert_eq!(reopened.fraction_movements[2].cash_delta, -15_000_000);
    assert_eq!(
        reopened.fraction_movements[2].realized_delta,
        basis - 15_000_000
    );
    assert!(reopened.split_postings[1].posting.settlement.is_none());
    let zero = run(280, 240, Some(settlements));
    assert_eq!(zero.equity, Some(953_500_000));
    assert_eq!(zero.fraction_movements[3].cash_after, Some(0));
    assert_eq!(zero.fraction_movements[3].realized_delta, -basis);
    assert_eq!(zero.decisions, pending.decisions);
    assert_eq!(run(244, 240, Some(settlements)), pending);
    assert!(run(280, 120, Some(settlements))
        .fraction_movements
        .is_empty());

    let price = prices
        .cross_section_with_split_settlements(
            &liquidity,
            CrossSectionConfig {
                known_at: start + 245,
                through_at: start + 240,
                ..settings(start, 4)
            },
            include_str!("fixtures/synthetic-cross-section-split-reports.csv"),
            "USD",
            settlements,
        )
        .unwrap();
    assert_eq!(price.fraction_movements[0].cash_delta, 10_333_333);
    assert_eq!(price.cash, 772_833_333);

    let prepaid = format!(
        "{}\nA,A-REVERSE,CIL-PRE,2025-06-02T14:03:30Z,pay,2025-06-02T14:04:00Z,USD,31\n",
        settlements.lines().next().unwrap()
    );
    assert!(run(239, 240, Some(&prepaid)).fraction_movements.is_empty());
    let due = run(240, 240, Some(&prepaid));
    assert_eq!(due.fraction_movements[0].posted_at, start + 240);
    assert_eq!(due.fraction_movements[0].report_observed_at, start + 210);

    let corrections = include_str!("fixtures/synthetic-cross-section-return-split-corrections.csv");
    let corrected = |known| run_with_splits(known, 240, Some(settlements), corrections);
    assert_eq!(corrected(245), paid);
    assert_eq!(corrected(247), run(247, 240, Some(settlements)));
    let larger_claim = corrected(248);
    let split = &larger_claim.split_postings[1];
    assert_eq!(split.report_observed_at, start + 248);
    assert_eq!(split.posting.shares_before, 4);
    assert_eq!(split.posting.shares_after, 2);
    assert_eq!(split.posting.fraction_numerator, 2);
    assert_eq!(
        split.posting.cost_after + split.posting.fraction_cost,
        paid.split_postings[1].posting.cost_after + basis
    );
    assert_eq!(larger_claim.cash, 784_166_667);
    assert!(paid.reserved_cash > 0);
    assert_eq!(larger_claim.reserved_cash, 0);
    assert_eq!(larger_claim.equity, Some(1_164_166_667));
    assert_eq!(larger_claim.fraction_movements[1].cash_delta, -10_333_333);
    assert_eq!(larger_claim.fraction_movements[2].cash_delta, 20_666_667);
    assert!(matches!(
        &larger_claim
            .events
            .iter()
            .find(|event| event.event.id == split.posting.receipt_id)
            .unwrap()
            .event
            .action,
        PaperAction::CorrectSplit { .. }
    ));
    assert_eq!(&larger_claim.events[..paid.events.len()], paid.events);

    let whole_only = corrected(252);
    assert_eq!(whole_only.positions[0].shares, 2);
    assert_eq!(whole_only.split_postings[1].posting.fraction_numerator, 0);
    assert_eq!(whole_only.cash, pending.cash);
    assert_eq!(
        whole_only
            .fraction_movements
            .iter()
            .map(|row| row.realized_delta)
            .sum::<i128>(),
        0
    );
    assert_eq!(
        whole_only.fraction_movements.last().unwrap().cash_delta,
        -30_000_000
    );
    assert_eq!(whole_only.decisions, paid.decisions);
    assert_eq!(corrected(245), paid);
}

#[test]
fn observes_split_reschedule_cancellation_and_reinstatement_at_each_cutoff() {
    use marketweft_core::CrossSectionTotalReturnSources;
    let universe = parse_universe(MEMBERSHIP).unwrap();
    let close_reports = include_str!("fixtures/synthetic-cross-section-split-prices.csv");
    let close_reports = format!("{close_reports}RISK,A,2025-06-02T14:05:00Z,2025-06-02T14:05:00Z,190\nRISK,B,2025-06-02T14:05:00Z,2025-06-02T14:05:00Z,102\n");
    let prices = PriceBook::parse(&universe, &close_reports).unwrap();
    let liquidity = LiquidityTape::parse(
        &universe,
        include_str!("fixtures/synthetic-cross-section-split-liquidity.csv"),
    )
    .unwrap();
    let calendar = include_str!("fixtures/synthetic-cross-section-return-calendar.csv");
    let calendar =
        format!("{calendar}2025-06-02,2025-06-02T14:04:30Z,2025-06-02T14:05:00Z,-240,regular\n");
    let dividends = include_str!("fixtures/synthetic-cross-section-return-dividends.csv");
    let settlements =
        include_str!("fixtures/synthetic-cross-section-split-rescheduled-settlements.csv");
    let splits = include_str!("fixtures/synthetic-cross-section-return-split-withdrawals.csv");
    let start = universe.checkpoints()[0];
    let replay = |known: i64, through: i64, reports, dividends| {
        prices.cross_section_total_return_with_settlements(
            &liquidity,
            CrossSectionConfig {
                known_at: start + known,
                through_at: start + through,
                ..settings(start, 4)
            },
            CrossSectionTotalReturnSources {
                calendar_csv: &calendar,
                currency: "USD",
                lookback_sessions: 1,
                net: true,
                splits_csv: Some(reports),
                dividends_csv: Some(dividends),
            },
            Some(settlements),
        )
    };
    let run = |known| replay(known, 300, splits, dividends).unwrap().replay;
    let old = run(247);
    assert_eq!(old.cash, 773_833_333);
    let withdrawn = run(248);
    let original = &old.split_postings[1].posting;
    assert_eq!(withdrawn.positions[0].shares, original.shares_before);
    assert_eq!(
        withdrawn.positions[0].cost,
        original.cost_after + original.fraction_cost
    );
    assert_eq!(withdrawn.reserved_cash, 0);
    assert_eq!(withdrawn.cash, 763_500_000);
    assert_eq!(withdrawn.split_postings.len(), 1);
    assert_eq!(&withdrawn.events[..old.events.len()], old.events);
    assert_eq!(withdrawn.fraction_movements[1].cash_delta, -10_333_333);
    assert!(
        matches!(withdrawn.events.last().unwrap().event.action, PaperAction::WithdrawSplit { effective_at, .. } if effective_at == start + 239)
    );
    assert_eq!(run(264).split_postings, withdrawn.split_postings);

    let rescheduled = run(265);
    let posted = &rescheduled.split_postings[1].posting;
    assert_eq!(
        (posted.effective_at, posted.observed_at),
        (start + 265, start + 265)
    );
    assert_eq!(rescheduled.positions[0].shares, 1);
    assert_eq!(posted.fraction_numerator, 1);
    assert_eq!(rescheduled.fraction_movements, withdrawn.fraction_movements);
    assert_eq!(run(269).cash, withdrawn.cash);
    assert_eq!(run(270).cash, 778_500_000);

    let cancelled = run(275);
    assert_eq!(cancelled.positions, withdrawn.positions);
    assert_eq!(cancelled.cash, withdrawn.cash);
    assert_eq!(cancelled.fraction_movements[3].cash_delta, -15_000_000);
    let reinstated = run(280);
    assert_eq!(reinstated.cash, 778_500_000);
    assert_eq!(
        reinstated.split_postings[1].posting.observed_at,
        start + 280
    );
    assert_eq!(reinstated.fraction_movements[4].cash_delta, 15_000_000);
    assert_eq!(reinstated.decisions, old.decisions);
    assert_eq!(run(247), old);
    let early_horizon = replay(280, 240, splits, dividends).unwrap().replay;
    assert_eq!(early_horizon.split_postings, withdrawn.split_postings);
    assert_eq!(early_horizon.equity, Some(1_523_500_000));

    let pre_effective_revision = splits.replace("14:04:08Z", "14:03:55Z");
    let postponed = replay(265, 300, &pre_effective_revision, dividends)
        .unwrap()
        .replay;
    assert!(postponed.fraction_movements.is_empty());
    assert_eq!(postponed.positions[0].shares, 1);
    assert!(postponed.split_postings[1].posting.settlement.is_none());

    let backdated = splits.replace("14:04:25Z", "14:03:55Z");
    let immediate = replay(248, 240, &backdated, dividends).unwrap().replay;
    assert_eq!(immediate.cash, old.cash);
    assert_eq!(
        immediate.split_postings[1].posting.effective_at,
        start + 235
    );
    assert_eq!(immediate.split_postings[1].posting.observed_at, start + 248);
    assert_eq!(immediate.fraction_movements[2].cash_delta, 10_333_333);
    let crosses_fill = splits.replace("14:04:25Z", "14:02:01Z");
    let moved = replay(248, 240, &crosses_fill, dividends).unwrap().replay;
    assert!(moved.positions.is_empty());
    assert_eq!(moved.cash, 762_500_000);
    assert_eq!(moved.split_postings[1].posting.shares_before, 6);
    assert_eq!(moved.split_postings[1].posting.effective_at, start + 121);
    assert_eq!(moved.fraction_movements[1].cash_delta, -10_333_333);
    assert_eq!(
        moved.dividend_postings.last().unwrap().cash_delta,
        -1_000_000
    );
    let impossible = crosses_fill.replace("14:04:08Z,split,1,3", "14:04:08Z,split,1,4");
    assert!(replay(248, 240, &impossible, dividends)
        .unwrap_err()
        .contains("recorded sale that exceeds"));
    let crosses_close = splits.replace("14:03:59Z", "14:04:00Z");
    assert!(replay(248, 240, &crosses_close, dividends)
        .unwrap_err()
        .contains("falls exactly at a scheduled decision close"));

    let after_withdrawal = format!("{dividends}A,DEMO:ALFA,A-LATER,2025-06-02T14:04:12Z,2025-06-02T14:04:16Z,2025-06-02T14:04:23Z,2025-06-02T14:04:18Z,USD,1,0\n");
    let with_dividend = replay(265, 300, splits, &after_withdrawal).unwrap().replay;
    assert_eq!(
        with_dividend
            .dividend_postings
            .last()
            .unwrap()
            .entitled_shares,
        4
    );
    assert_eq!(with_dividend.cash, withdrawn.cash + 4_000_000);
}
