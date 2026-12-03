use marketweft_core::{parse_paper_config, PaperReplay};
use marketweft_core::{
    Instrument, PaperAccount, PaperAction, PaperApply, PaperConfig, PaperError, PaperEvent,
    PaperOrderStatus, PaperPosition, PaperReceipt, PaperRejection, PaperSide, SCALE,
};

fn amount(units: i64) -> i128 {
    i128::from(units * SCALE)
}
fn config() -> PaperConfig {
    PaperConfig {
        starting_cash: amount(1000),
        max_position_shares: 10,
        max_committed_cost: amount(1200),
        fee_per_share: SCALE / 10,
        fee_per_order: 2 * SCALE,
    }
}
fn event(id: &str, observed_at: i64, action: PaperAction) -> PaperEvent {
    PaperEvent {
        id: id.into(),
        observed_at,
        action,
    }
}
fn order(order_id: &str, symbol: &str, side: PaperSide, shares: u64, limit: i64) -> PaperAction {
    PaperAction::Submit {
        order_id: order_id.into(),
        instrument: Instrument::new("DEMO", symbol).unwrap(),
        side,
        shares,
        limit: limit * SCALE,
    }
}
fn fill(order_id: &str, source_id: &str, price_at: i64, shares: u64, price: i64) -> PaperAction {
    PaperAction::Fill {
        order_id: order_id.into(),
        source_id: source_id.into(),
        price_at,
        shares,
        price: price * SCALE,
    }
}
fn apply(account: &mut PaperAccount, event: PaperEvent) -> PaperReceipt {
    let PaperApply::Applied(receipt) = account.apply(event).unwrap() else {
        panic!("expected a new event")
    };
    receipt
}
fn rejected(account: &mut PaperAccount, event: PaperEvent, reason: PaperRejection) {
    let before = (
        account.cash(),
        account.reserved_cash(),
        account.committed_cost(),
        account.realized(),
    );
    let receipt = apply(account, event);
    assert_eq!(receipt.rejection, Some(reason));
    assert_eq!(
        (receipt.cash_delta, receipt.fee, receipt.realized_delta),
        (0, 0, 0)
    );
    assert_eq!(
        (
            account.cash(),
            account.reserved_cash(),
            account.committed_cost(),
            account.realized()
        ),
        before
    );
}

#[test]
fn corporate_cash_adjustments_are_idempotent_and_preserve_buy_reservations() {
    let mut ledger = PaperAccount::new(config()).unwrap();
    apply(
        &mut ledger,
        event("BUY-1", 10, order("BUY", "AAA", PaperSide::Buy, 10, 50)),
    );
    let debit = event(
        "DIV-1",
        11,
        PaperAction::CorporateCash {
            source_id: "D1".into(),
            amount: amount(-600),
        },
    );
    let receipt = apply(&mut ledger, debit.clone());
    assert_eq!(receipt.cash_delta, amount(-600));
    assert_eq!(receipt.realized_delta, amount(-600));
    assert_eq!(ledger.apply(debit), Ok(PaperApply::Duplicate(receipt)));
    assert_eq!(ledger.cash(), amount(400));
    assert_eq!(ledger.reserved_cash(), amount(503));
    rejected(
        &mut ledger,
        event("FILL-1", 13, fill("BUY", "Q1", 12, 1, 50)),
        PaperRejection::CashLimit,
    );
    apply(
        &mut ledger,
        event(
            "DIV-2",
            14,
            PaperAction::CorporateCash {
                source_id: "D1".into(),
                amount: amount(110),
            },
        ),
    );
    assert_eq!(ledger.cash(), amount(510));
    let execution = apply(
        &mut ledger,
        event("FILL-2", 16, fill("BUY", "Q2", 15, 1, 50)),
    );
    assert_eq!(execution.rejection, None);
    assert_eq!(ledger.cash(), 457_900_000);
    assert_eq!(ledger.reserved_cash(), 450_900_000);
    assert_eq!(ledger.realized(), amount(-490));
}

#[test]
fn reserves_cash_accounts_for_partial_fills_once_and_reconciles_realized_pnl() {
    let mut ledger = PaperAccount::new(config()).unwrap();
    let buy = event("E1", 10, order("BUY", "AAA", PaperSide::Buy, 10, 50));
    assert_eq!(apply(&mut ledger, buy).rejection, None);
    assert_eq!(ledger.reserved_cash(), amount(503));
    assert_eq!(ledger.available_cash(), amount(497));

    let partial = event("E2", 12, fill("BUY", "Q1", 11, 4, 49));
    let receipt = apply(&mut ledger, partial.clone());
    assert_eq!(receipt.fee, 2_400_000);
    assert_eq!(receipt.cash_delta, -198_400_000);
    assert_eq!(ledger.cash(), 801_600_000);
    assert_eq!(ledger.reserved_cash(), 300_600_000);
    assert_eq!(ledger.available_cash(), amount(501));
    assert_eq!(ledger.committed_cost(), amount(499));
    assert_eq!(
        ledger.orders()["BUY"].status,
        PaperOrderStatus::PartiallyFilled
    );
    assert_eq!(
        ledger.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 4,
            cost: 198_400_000
        }
    );
    assert_eq!(
        ledger.apply(partial.clone()),
        Ok(PaperApply::Duplicate(receipt))
    );
    assert_eq!(ledger.history().len(), 2);
    assert_eq!(
        ledger.apply(event("E2", 12, fill("BUY", "Q1", 11, 5, 49))),
        Err(PaperError::ConflictingEventId)
    );
    rejected(
        &mut ledger,
        event("COPY", 12, fill("BUY", "Q1", 11, 4, 49)),
        PaperRejection::RepeatedFillSource,
    );

    let receipt = apply(&mut ledger, event("E3", 13, fill("BUY", "Q2", 13, 6, 50)));
    assert_eq!(receipt.fee, 600_000);
    assert_eq!(ledger.reserved_cash(), 0);
    assert_eq!(ledger.cash(), amount(501));
    assert_eq!(
        ledger.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 10,
            cost: amount(499)
        }
    );
    assert_eq!(ledger.orders()["BUY"].status, PaperOrderStatus::Filled);
    assert_eq!(
        apply(
            &mut ledger,
            event("E4", 15, order("SELL", "AAA", PaperSide::Sell, 3, 55))
        )
        .rejection,
        None
    );
    let receipt = apply(&mut ledger, event("E5", 16, fill("SELL", "Q3", 16, 3, 55)));
    assert_eq!(receipt.fee, 2_300_000);
    assert_eq!(receipt.cash_delta, 162_700_000);
    assert_eq!(
        ledger.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 7,
            cost: 349_300_000
        }
    );
    assert_eq!(ledger.realized(), amount(13));
    assert_eq!(
        ledger.cash() + ledger.positions()["DEMO:AAA"].cost,
        amount(1013)
    );
    assert!(matches!(
        ledger.apply(partial),
        Ok(PaperApply::Duplicate(_))
    ));
}

#[test]
fn position_and_cost_limits_cancel_and_halt_release_reservations_without_executing() {
    let mut ledger = PaperAccount::new(PaperConfig {
        max_committed_cost: amount(650),
        ..config()
    })
    .unwrap();
    assert_eq!(
        apply(
            &mut ledger,
            event("OPEN", 1, order("BUY", "AAA", PaperSide::Buy, 10, 50))
        )
        .rejection,
        None
    );
    rejected(
        &mut ledger,
        event("POSITION", 2, order("OVER", "AAA", PaperSide::Buy, 1, 50)),
        PaperRejection::PositionLimit,
    );
    rejected(
        &mut ledger,
        event("COST", 2, order("GROSS", "BBB", PaperSide::Buy, 5, 30)),
        PaperRejection::ExposureLimit,
    );
    rejected(
        &mut ledger,
        event("CASH", 2, order("CASH-O", "BBB", PaperSide::Buy, 10, 50)),
        PaperRejection::CashLimit,
    );
    rejected(
        &mut ledger,
        event("SHORT", 2, order("SHORT-O", "AAA", PaperSide::Sell, 1, 50)),
        PaperRejection::InsufficientShares,
    );
    rejected(
        &mut ledger,
        event("SAME-TIME", 2, fill("BUY", "OLD", 1, 1, 50)),
        PaperRejection::IneligiblePriceTime,
    );
    rejected(
        &mut ledger,
        event("FUTURE", 2, fill("BUY", "FUTURE-Q", 3, 1, 50)),
        PaperRejection::IneligiblePriceTime,
    );
    rejected(
        &mut ledger,
        event("LIMIT", 2, fill("BUY", "HIGH", 2, 1, 51)),
        PaperRejection::LimitPrice,
    );

    assert_eq!(
        apply(
            &mut ledger,
            event(
                "CANCEL",
                3,
                PaperAction::Cancel {
                    order_id: "BUY".into()
                }
            )
        )
        .rejection,
        None
    );
    assert_eq!(ledger.reserved_cash(), 0);
    assert_eq!(ledger.orders()["BUY"].status, PaperOrderStatus::Canceled);
    rejected(
        &mut ledger,
        event("LATE-FILL", 4, fill("BUY", "Q", 4, 1, 50)),
        PaperRejection::ClosedOrder,
    );
    assert_eq!(
        apply(
            &mut ledger,
            event("LIVE", 5, order("NEXT", "BBB", PaperSide::Buy, 5, 30))
        )
        .rejection,
        None
    );
    assert_eq!(
        apply(&mut ledger, event("STOP", 6, PaperAction::Halt)).rejection,
        None
    );
    assert!(ledger.halted());
    assert_eq!(ledger.reserved_cash(), 0);
    assert_eq!(ledger.orders()["NEXT"].status, PaperOrderStatus::Canceled);
    rejected(
        &mut ledger,
        event("AFTER-STOP", 7, order("NO", "AAA", PaperSide::Buy, 1, 10)),
        PaperRejection::AccountHalted,
    );
    rejected(
        &mut ledger,
        event("HALTED-FILL", 8, fill("NEXT", "Q", 8, 1, 30)),
        PaperRejection::AccountHalted,
    );
    assert_eq!(
        ledger.apply(event("BACK", 7, PaperAction::Halt)),
        Err(PaperError::OutOfOrder)
    );
    assert_eq!(ledger.cash(), amount(1000));
}

#[test]
fn reserves_long_share_quantities_and_keeps_fractional_cost_ticks_conserved() {
    let mut ledger = PaperAccount::new(PaperConfig {
        fee_per_share: 0,
        fee_per_order: 1,
        ..config()
    })
    .unwrap();
    apply(
        &mut ledger,
        event("OPEN", 1, order("BUY", "AAA", PaperSide::Buy, 3, 1)),
    );
    apply(&mut ledger, event("FILL", 2, fill("BUY", "Q1", 2, 3, 1)));
    assert_eq!(ledger.positions()["DEMO:AAA"].cost, 3_000_001);
    apply(
        &mut ledger,
        event("OUT", 3, order("SELL", "AAA", PaperSide::Sell, 2, 2)),
    );
    rejected(
        &mut ledger,
        event("OVER", 4, order("OVER", "AAA", PaperSide::Sell, 2, 2)),
        PaperRejection::InsufficientShares,
    );
    let receipt = apply(&mut ledger, event("SELL-1", 5, fill("SELL", "Q2", 5, 1, 2)));
    assert_eq!(receipt.realized_delta, 999_999);
    assert_eq!(ledger.positions()["DEMO:AAA"].cost, 2_000_001);
    let receipt = apply(&mut ledger, event("SELL-2", 6, fill("SELL", "Q3", 6, 1, 2)));
    assert_eq!(receipt.realized_delta, 1_000_000);
    apply(
        &mut ledger,
        event("REST", 7, order("REST", "AAA", PaperSide::Sell, 1, 2)),
    );
    let receipt = apply(&mut ledger, event("LAST", 8, fill("REST", "Q4", 8, 1, 2)));
    assert_eq!(receipt.realized_delta, 999_998);
    assert!(ledger.positions().is_empty());
    assert_eq!(ledger.cash(), config().starting_cash + ledger.realized());
    assert_eq!(ledger.realized(), 2_999_997);
}

#[test]
fn same_replay_prefix_produces_the_same_account_and_unique_receipts() {
    let source = include_str!("fixtures/synthetic-paper-events.csv");
    let demo = PaperReplay::parse(source).unwrap();
    let config = parse_paper_config("1000,10,1200,0.1,2").unwrap();
    let times = demo.cutoffs();
    assert_eq!(times.len(), 9);
    assert!(demo
        .account_at(config, times[0] - 1)
        .unwrap()
        .orders()
        .is_empty());
    let partial = demo.account_at(config, times[2]).unwrap();
    assert_eq!(partial.cash(), 801_600_000);
    assert_eq!(partial.history().len(), 3);
    assert_eq!(
        partial.history()[1].1.rejection,
        Some(PaperRejection::IneligiblePriceTime)
    );
    let end = demo.account_at(config, times[8]).unwrap();
    assert_eq!(end.cash(), 663_700_000);
    assert_eq!(end.realized(), amount(13));
    assert_eq!(end.reserved_cash(), 0);
    assert_eq!(end.orders()["PENDING"].status, PaperOrderStatus::Canceled);
    assert_eq!(
        end.history()[8].1.rejection,
        Some(PaperRejection::AccountHalted)
    );
    assert_eq!(
        demo.account_at(config, times[2]).unwrap().history(),
        partial.history()
    );
    assert_eq!(
        PaperReplay::parse(&source.replacen("4,49,Q1", "5,49,Q1", 1))
            .err()
            .as_deref(),
        Some("Paper line 5: An event ID has conflicting fields.")
    );
}

#[test]
fn confirmed_splits_preserve_cost_abort_stale_orders_and_settle_fraction_once() {
    use marketweft_core::{PaperConfig, PaperOrderStatus, PaperRejection, PaperReplay};
    let replay =
        PaperReplay::parse(include_str!("fixtures/synthetic-paper-split-events.csv")).unwrap();
    let config = PaperConfig {
        starting_cash: 1_000_000_000,
        max_position_shares: 10,
        max_committed_cost: 1_200_000_000,
        fee_per_order: 2_000_000,
        fee_per_share: 100_000,
    };
    let start = replay.cutoffs()[0];
    let run = |minute: i64| replay.account_at(config, start + minute * 60).unwrap();
    let before = run(3);
    assert_eq!(before.positions()["DEMO:AAA"].shares, 5);
    assert_eq!(before.reserved_cash(), 124_300_000);
    assert_eq!(before.split_postings().count(), 0);

    let forward = run(4);
    assert_eq!(forward.positions()["DEMO:AAA"].shares, 10);
    assert_eq!(forward.positions()["DEMO:AAA"].cost, 252_500_000);
    assert_eq!(forward.reserved_cash(), 22_100_000);
    assert_eq!(
        forward.orders()["WORK-BUY"].status,
        PaperOrderStatus::Canceled
    );
    assert_eq!(
        forward.orders()["WORK-SELL"].status,
        PaperOrderStatus::Canceled
    );
    assert_eq!(forward.orders()["OTHER"].status, PaperOrderStatus::Open);
    assert_eq!(
        run(5).history().last().unwrap().1.rejection,
        Some(PaperRejection::ClosedOrder)
    );

    let pending = run(7);
    let fraction = pending
        .split_postings()
        .find(|row| row.source_id == "AAA-2FOR3")
        .unwrap();
    assert_eq!(
        (fraction.fraction_numerator, fraction.ratio.old_shares),
        (2, 3)
    );
    assert_eq!(fraction.fraction_cost, 25_250_000);
    assert!(fraction.settlement.is_none());
    assert_eq!(pending.positions()["DEMO:AAA"].shares, 6);
    assert_eq!(pending.positions()["DEMO:AAA"].cost, 227_250_000);
    assert_eq!(pending.committed_cost(), forward.committed_cost());
    assert_eq!(pending.cash(), 747_500_000);
    let paid = run(8);
    let settlement = paid
        .split_postings()
        .find_map(|row| row.settlement.as_ref())
        .unwrap();
    assert_eq!(settlement.effective_at, start + 7 * 60);
    assert_eq!(settlement.observed_at, start + 8 * 60);
    assert_eq!(paid.cash(), 777_000_000);
    assert_eq!(paid.realized(), 4_250_000);
    assert_eq!(paid.committed_cost(), 249_350_000);
    let duplicate = run(9);
    assert_eq!(duplicate.cash(), paid.cash());
    assert_eq!(
        duplicate.history().last().unwrap().1.rejection,
        Some(PaperRejection::InvalidSplitSettlement)
    );
    let late = run(13);
    assert_eq!(
        late.history().last().unwrap().1.rejection,
        Some(PaperRejection::SplitAfterExecution)
    );
    assert_eq!(late.positions(), run(12).positions());
    assert_eq!(late.split_postings().count(), 2);
    assert_eq!(run(7).history(), pending.history());
}

#[test]
fn fully_fractional_position_retains_cost_until_reported_zero_settlement() {
    let mut account = PaperAccount::new(config()).unwrap();
    let instrument = Instrument::new("DEMO", "AAA").unwrap();
    let at = 1_743_688_800;
    apply(
        &mut account,
        event("BUY", at, order("BUY", "AAA", PaperSide::Buy, 4, 10)),
    );
    apply(
        &mut account,
        event("FILL", at + 1, fill("BUY", "QUOTE", at + 1, 1, 10)),
    );
    let split = event(
        "REV",
        at + 2,
        PaperAction::Split {
            instrument: instrument.clone(),
            source_id: "SPLIT".into(),
            effective_at: at + 2,
            ratio: marketweft_core::ShareRatio {
                new_shares: 1,
                old_shares: 3,
            },
        },
    );
    let receipt = apply(&mut account, split.clone());
    assert_eq!(
        account.apply(split).unwrap(),
        PaperApply::Duplicate(receipt)
    );
    assert_eq!(account.orders()["BUY"].status, PaperOrderStatus::Canceled);
    assert!(account.positions().is_empty());
    assert_eq!(account.reserved_cash(), 0);
    assert_eq!(account.committed_cost(), 12_100_000);
    let posting = account.split_postings().next().unwrap();
    assert_eq!(
        (posting.fraction_numerator, posting.fraction_cost),
        (1, 12_100_000)
    );
    let settlement = apply(
        &mut account,
        event(
            "NO-PAY",
            at + 3,
            PaperAction::SettleSplitFraction {
                instrument,
                split_id: "SPLIT".into(),
                source_id: "ZERO".into(),
                effective_at: at + 3,
                cash: 0,
            },
        ),
    );
    assert_eq!(
        (
            settlement.rejection,
            settlement.cash_delta,
            settlement.realized_delta
        ),
        (None, 0, -12_100_000)
    );
    assert_eq!(account.committed_cost(), 0);
}

#[test]
fn corrects_settled_split_basis_through_a_recorded_buy_and_sale() {
    use marketweft_core::ShareRatio;
    let mut account = PaperAccount::new(config()).unwrap();
    let instrument = Instrument::new("DEMO", "AAA").unwrap();
    let at = 1_743_688_800;
    let mut ledger_event = |id, offset, action| apply(&mut account, event(id, at + offset, action));
    ledger_event("BUY", 0, order("BUY", "AAA", PaperSide::Buy, 4, 30));
    ledger_event("BUY-FILL", 1, fill("BUY", "Q1", at + 1, 4, 30));
    ledger_event(
        "SPLIT",
        2,
        PaperAction::Split {
            instrument: instrument.clone(),
            source_id: "S1".into(),
            effective_at: at + 2,
            ratio: ShareRatio {
                new_shares: 2,
                old_shares: 3,
            },
        },
    );
    ledger_event(
        "PAY",
        3,
        PaperAction::SettleSplitFraction {
            instrument: instrument.clone(),
            split_id: "S1".into(),
            source_id: "PAY".into(),
            effective_at: at + 3,
            cash: amount(20),
        },
    );
    ledger_event("MORE", 4, order("MORE", "AAA", PaperSide::Buy, 1, 40));
    ledger_event("MORE-FILL", 5, fill("MORE", "Q2", at + 5, 1, 40));
    ledger_event("SELL", 6, order("SELL", "AAA", PaperSide::Sell, 1, 50));
    ledger_event("SELL-FILL", 7, fill("SELL", "Q3", at + 7, 1, 50));

    let prior = account.history().to_vec();
    assert_eq!(
        account.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 2,
            cost: 89_266_667
        }
    );
    let correction = event(
        "CORRECTION",
        at + 8,
        PaperAction::CorrectSplit {
            instrument,
            source_id: "S1".into(),
            effective_at: at + 2,
            ratio: ShareRatio {
                new_shares: 1,
                old_shares: 2,
            },
        },
    );
    let receipt = apply(&mut account, correction.clone());
    assert_eq!(
        (
            receipt.rejection,
            receipt.cash_delta,
            receipt.realized_delta
        ),
        (None, -20_000_000, 400_000)
    );
    assert_eq!(
        account.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 2,
            cost: 109_666_667
        }
    );
    assert_eq!(account.cash(), 883_400_000);
    assert_eq!(account.realized(), -6_933_333);
    assert_eq!(account.committed_cost(), 109_666_667);
    assert_eq!(&account.history()[..prior.len()], prior);
    assert_eq!(
        account.apply(correction).unwrap(),
        PaperApply::Duplicate(receipt)
    );
}

#[test]
fn restates_two_paid_fractions_and_allows_simultaneous_report_revisions() {
    use marketweft_core::ShareRatio;
    let mut account = PaperAccount::new(config()).unwrap();
    let instrument = Instrument::new("DEMO", "AAA").unwrap();
    let at = 1_743_688_800;
    let split = |source: &str, time, new_shares, old_shares| PaperAction::Split {
        instrument: instrument.clone(),
        source_id: source.into(),
        effective_at: at + time,
        ratio: ShareRatio {
            new_shares,
            old_shares,
        },
    };
    let pay = |source: &str, time, cash| PaperAction::SettleSplitFraction {
        instrument: instrument.clone(),
        split_id: source.into(),
        source_id: format!("{source}-CASH"),
        effective_at: at + time,
        cash: amount(cash),
    };
    let mut record = |id, time, action| {
        let receipt = apply(&mut account, event(id, at + time, action));
        assert_eq!(receipt.rejection, None);
    };
    record("BUY", 0, order("BUY", "AAA", PaperSide::Buy, 5, 20));
    record("BUY-FILL", 1, fill("BUY", "Q1", at + 1, 5, 20));
    record("SPLIT-ONE", 2, split("S1", 2, 3, 2));
    record("PAY-ONE", 3, pay("S1", 3, 10));
    record("SPLIT-TWO", 4, split("S2", 4, 1, 3));
    record("PAY-TWO", 5, pay("S2", 5, 20));
    record("SELL", 6, order("SELL", "AAA", PaperSide::Sell, 1, 40));
    record("SELL-FILL", 7, fill("SELL", "Q2", at + 7, 1, 40));
    let prefix = account.history().to_vec();
    let correction = |source: &str, time, new_shares, old_shares| PaperAction::CorrectSplit {
        instrument: instrument.clone(),
        source_id: source.into(),
        effective_at: at + time,
        ratio: ShareRatio {
            new_shares,
            old_shares,
        },
    };
    let amend = event("CORRECT-ONE", at + 8, correction("S1", 2, 5, 2));
    let receipt = apply(&mut account, amend.clone());
    assert_eq!(
        (
            receipt.rejection,
            receipt.cash_delta,
            receipt.realized_delta
        ),
        (None, -30_000_000, 6_899_999)
    );
    assert_eq!(
        account.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 3,
            cost: 73_800_000
        }
    );
    assert_eq!(
        (account.cash(), account.committed_cost(), account.realized()),
        (935_400_000, 77_900_000, 13_300_000)
    );
    assert_eq!(
        account.apply(amend).unwrap(),
        PaperApply::Duplicate(receipt)
    );
    assert!(account
        .split_postings()
        .all(|posting| posting.settlement.is_none()));

    let same_time = apply(
        &mut account,
        event("CORRECT-TWO", at + 8, correction("S2", 4, 1, 4)),
    );
    assert_eq!(
        (
            same_time.rejection,
            same_time.cash_delta,
            same_time.realized_delta
        ),
        (None, 0, -8_200_000)
    );
    assert_eq!(
        account.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 2,
            cost: 65_600_000
        }
    );
    assert_eq!(&account.history()[..prefix.len()], prefix);
}

#[test]
fn keeps_the_receipt_when_an_earlier_amendment_leaves_a_later_payment_unchanged() {
    use marketweft_core::ShareRatio;
    let mut account = PaperAccount::new(config()).unwrap();
    let instrument = Instrument::new("DEMO", "AAA").unwrap();
    let at = 1_743_688_800;
    let split = |source: &str, time, new_shares, old_shares| PaperAction::Split {
        instrument: instrument.clone(),
        source_id: source.into(),
        effective_at: at + time,
        ratio: ShareRatio {
            new_shares,
            old_shares,
        },
    };
    apply(&mut account, event("EARLY", at, split("S1", 0, 2, 1)));
    apply(
        &mut account,
        event("BUY", at + 1, order("BUY", "AAA", PaperSide::Buy, 1, 20)),
    );
    apply(
        &mut account,
        event("FILL", at + 2, fill("BUY", "Q1", at + 2, 1, 20)),
    );
    apply(&mut account, event("LATER", at + 3, split("S2", 3, 1, 3)));
    apply(
        &mut account,
        event(
            "PAY",
            at + 4,
            PaperAction::SettleSplitFraction {
                instrument: instrument.clone(),
                split_id: "S2".into(),
                source_id: "PAY".into(),
                effective_at: at + 4,
                cash: amount(12),
            },
        ),
    );
    let paid = account
        .split_postings()
        .find(|row| row.source_id == "S2")
        .unwrap()
        .settlement
        .clone();
    let amended = apply(
        &mut account,
        event(
            "AMEND",
            at + 5,
            PaperAction::CorrectSplit {
                instrument,
                source_id: "S1".into(),
                effective_at: at,
                ratio: ShareRatio {
                    new_shares: 3,
                    old_shares: 1,
                },
            },
        ),
    );
    assert_eq!(
        (
            amended.rejection,
            amended.cash_delta,
            amended.realized_delta
        ),
        (None, 0, 0)
    );
    let later = account
        .split_postings()
        .find(|row| row.source_id == "S2")
        .unwrap();
    assert_eq!(later.settlement, paid);
    assert_eq!(later.receipt_id, "AMEND");
    assert_eq!(later.terms_applied_at, at + 3);
}

#[test]
fn moves_a_split_atomically_when_an_intermediate_withdrawal_would_oversell() {
    use marketweft_core::ShareRatio;
    let mut account = PaperAccount::new(config()).unwrap();
    let instrument = Instrument::new("DEMO", "AAA").unwrap();
    let at = 1_743_688_800;
    apply(
        &mut account,
        event("BUY", at, order("BUY", "AAA", PaperSide::Buy, 3, 100)),
    );
    apply(
        &mut account,
        event("QBUY", at + 1, fill("BUY", "Q1", at + 1, 3, 100)),
    );
    apply(
        &mut account,
        event(
            "POST",
            at + 3,
            PaperAction::Split {
                instrument: instrument.clone(),
                source_id: "S1".into(),
                effective_at: at + 3,
                ratio: ShareRatio {
                    new_shares: 2,
                    old_shares: 1,
                },
            },
        ),
    );
    apply(
        &mut account,
        event("SELL", at + 4, order("SELL", "AAA", PaperSide::Sell, 4, 55)),
    );
    apply(
        &mut account,
        event("QSELL", at + 5, fill("SELL", "Q2", at + 5, 4, 55)),
    );
    assert_eq!(account.positions()["DEMO:AAA"].shares, 2);
    rejected(
        &mut account,
        event(
            "WITHDRAW",
            at + 6,
            PaperAction::WithdrawSplit {
                instrument: instrument.clone(),
                source_id: "S1".into(),
                effective_at: at + 3,
            },
        ),
        PaperRejection::InsufficientShares,
    );
    let prefix = account.history().to_vec();
    let moved = event(
        "MOVE",
        at + 6,
        PaperAction::MoveSplit {
            instrument,
            source_id: "S1".into(),
            effective_at: at + 2,
            ratio: ShareRatio {
                new_shares: 3,
                old_shares: 1,
            },
        },
    );
    let receipt = apply(&mut account, moved.clone());
    assert_eq!(
        (
            receipt.rejection,
            receipt.cash_delta,
            receipt.realized_delta
        ),
        (None, 0, 67_177_778)
    );
    assert_eq!(
        account.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 5,
            cost: 167_944_445
        }
    );
    assert_eq!(&account.history()[..prefix.len()], prefix);
    assert_eq!(
        account.apply(moved).unwrap(),
        PaperApply::Duplicate(receipt)
    );
}

#[test]
fn a_delayed_buy_stays_before_a_replacement_even_after_a_post_split_buy_is_observed() {
    use marketweft_core::ShareRatio;
    let mut account = PaperAccount::new(config()).unwrap();
    let instrument = Instrument::new("DEMO", "AAA").unwrap();
    let at = 1_743_688_800;
    let ratio = ShareRatio {
        new_shares: 2,
        old_shares: 1,
    };
    apply(
        &mut account,
        event("BUY", at, order("BUY", "AAA", PaperSide::Buy, 2, 40)),
    );
    apply(
        &mut account,
        event("POST-BOUNDARY", at + 3, fill("BUY", "Q2", at + 3, 1, 40)),
    );
    apply(
        &mut account,
        event("DELAYED", at + 4, fill("BUY", "Q1", at + 1, 1, 10)),
    );
    apply(
        &mut account,
        event(
            "POST",
            at + 5,
            PaperAction::Split {
                instrument: instrument.clone(),
                source_id: "S1".into(),
                effective_at: at + 5,
                ratio,
            },
        ),
    );
    let prefix = account.history().to_vec();
    let revised = apply(
        &mut account,
        event(
            "MOVE",
            at + 6,
            PaperAction::MoveSplit {
                instrument,
                source_id: "S1".into(),
                effective_at: at + 2,
                ratio,
            },
        ),
    );
    assert_eq!(revised.rejection, None);
    assert_eq!(&account.history()[..prefix.len()], prefix);
    let posting = account.split_postings().next().unwrap();
    assert_eq!(
        (
            posting.effective_at,
            posting.shares_before,
            posting.cost_after
        ),
        (at + 2, 1, 10_100_000)
    );
    assert_eq!(
        account.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 3,
            cost: 52_200_000
        }
    );
    let inserted = apply(
        &mut account,
        event(
            "LATE",
            at + 7,
            PaperAction::LateSplit {
                instrument: Instrument::new("DEMO", "AAA").unwrap(),
                source_id: "S0".into(),
                effective_at: at + 3,
                ratio,
            },
        ),
    );
    assert_eq!(inserted.rejection, None);
    assert_eq!(
        account.positions()["DEMO:AAA"],
        PaperPosition {
            shares: 5,
            cost: 52_200_000
        }
    );
    assert_eq!(account.cash(), 947_800_000);
}
