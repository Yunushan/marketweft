use super::{
    Action, PaperAccount, PaperEvent, PaperReceipt, Position, Rejection, Side, MAX_CASH_TICKS,
    MAX_SHARES,
};
use crate::{history::valid_second, universe::valid_id, Instrument, ShareRatio};
use std::collections::BTreeMap;

const MAX_RATIO_SHARES: u32 = 1_000_000;

struct SplitAmendment<'a> {
    source_id: &'a str,
    from: i64,
    replacement: Option<(i64, ShareRatio)>,
}

struct SplitStage<'a> {
    source_id: &'a str,
    effective_at: i64,
    ratio: ShareRatio,
    previous: Option<&'a SplitPosting>,
}

pub(crate) struct SplitBasisMovement {
    pub(crate) event_index: usize,
    pub(crate) at: i64,
    pub(crate) observed_at: i64,
    pub(crate) change: SplitBasisChange,
}

pub(crate) enum SplitBasisChange {
    Fill {
        side: Side,
        shares: u64,
        cash_delta: i128,
    },
    CorporatePosition {
        retired: bool,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitPosting {
    pub instrument: Instrument,
    pub source_id: String,
    pub receipt_id: String,
    pub effective_at: i64,
    pub observed_at: i64,
    /// Observation when this ratio was applied, independent of later basis restatements.
    pub terms_applied_at: i64,
    pub ratio: ShareRatio,
    pub shares_before: u64,
    pub shares_after: u64,
    pub cost_after: i128,
    pub fraction_numerator: u32,
    pub fraction_cost: i128,
    pub settlement: Option<SplitSettlement>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitSettlement {
    pub source_id: String,
    pub receipt_id: String,
    pub effective_at: i64,
    pub observed_at: i64,
    pub cash: i128,
}

impl SplitPosting {
    fn whole_position(&self) -> Position {
        Position {
            shares: self.shares_after,
            cost: self.cost_after,
        }
    }
}

impl PaperAccount {
    pub fn split_postings(&self) -> impl Iterator<Item = &SplitPosting> {
        self.split_postings.values()
    }

    pub(crate) fn split_posting(
        &self,
        instrument: &Instrument,
        source_id: &str,
    ) -> Option<&SplitPosting> {
        self.split_postings
            .get(&(instrument.to_string(), source_id.to_owned()))
    }

    pub(crate) fn split_postings_from(
        &self,
        instrument: &Instrument,
        from: i64,
    ) -> Vec<&SplitPosting> {
        let mut postings: Vec<_> = self
            .split_postings
            .values()
            .filter(|row| &row.instrument == instrument && row.effective_at >= from)
            .collect();
        postings.sort_unstable_by_key(|row| row.effective_at);
        postings
    }

    pub(crate) fn split_basis_seed(
        &self,
        instrument: &Instrument,
        from: i64,
    ) -> Option<&SplitPosting> {
        self.split_postings
            .values()
            .filter(|row| &row.instrument == instrument && row.effective_at < from)
            .max_by_key(|row| row.effective_at)
    }

    pub(crate) fn split_basis_movements(
        &self,
        instrument: &Instrument,
        from: i64,
    ) -> Vec<SplitBasisMovement> {
        let first = self
            .history
            .partition_point(|(event, _)| event.observed_at < from);
        let mut movements: Vec<_> = self
            .history
            .iter()
            .enumerate()
            .skip(first)
            .filter_map(|(event_index, (event, receipt))| {
                if receipt.rejection.is_some() {
                    return None;
                }
                let (at, change) = match &event.action {
                    Action::Fill {
                        order_id,
                        shares,
                        price_at,
                        ..
                    } if *price_at >= from => {
                        let order = &self.orders[order_id];
                        if &order.instrument != instrument {
                            return None;
                        }
                        (
                            *price_at,
                            SplitBasisChange::Fill {
                                side: order.side,
                                shares: *shares,
                                cash_delta: receipt.cash_delta,
                            },
                        )
                    }
                    Action::CorporatePosition {
                        instrument: changed,
                        retired,
                        ..
                    } if changed == instrument => (
                        event.observed_at,
                        SplitBasisChange::CorporatePosition { retired: *retired },
                    ),
                    _ => return None,
                };
                Some(SplitBasisMovement {
                    event_index,
                    at,
                    observed_at: event.observed_at,
                    change,
                })
            })
            .collect();
        // Use the execution time of accepted fills and the observation time of position
        // movements. Retain acceptance order to break ties between movements.
        movements.sort_unstable_by_key(|row| (row.at, row.event_index));
        movements
    }

    pub(super) fn post_split(
        &mut self,
        event: &PaperEvent,
        instrument: &Instrument,
        source_id: &str,
        effective_at: i64,
        ratio: ShareRatio,
    ) -> Result<PaperReceipt, Rejection> {
        let key = instrument.to_string();
        let posting_key = (key.clone(), source_id.to_owned());
        let reject = Rejection::InvalidSplit;
        if !valid_id(source_id)
            || !valid_second(effective_at)
            || !valid_second(event.observed_at)
            || effective_at > event.observed_at
            || Instrument::new(&instrument.venue, &instrument.symbol)
                .ok()
                .as_ref()
                != Some(instrument)
            || !valid_ratio(ratio)
            || self.retired.contains_key(&key)
            || self.split_postings.contains_key(&posting_key)
            || self
                .last_split_effective
                .get(&key)
                .is_some_and(|last| *last >= effective_at)
        {
            return Err(reject);
        }
        if self
            .last_fill_effective
            .get(&key)
            .is_some_and(|last| *last >= effective_at)
        {
            return Err(Rejection::SplitAfterExecution);
        }
        let position = self.positions.get(&key).copied().unwrap_or_default();
        let posting =
            Self::build_split(event, instrument, source_id, effective_at, ratio, position)?;
        self.install_split(key, posting.whole_position(), posting);
        Ok(PaperReceipt::accepted())
    }

    pub(super) fn amend_split(
        &mut self,
        event: &PaperEvent,
        instrument: &Instrument,
        source_id: &str,
        effective_at: i64,
        ratio: Option<ShareRatio>,
    ) -> Result<PaperReceipt, Rejection> {
        let reject = Rejection::InvalidSplit;
        let key = instrument.to_string();
        let posting_key = (key.clone(), source_id.to_owned());
        let previous = self.split_postings.get(&posting_key).ok_or(reject)?;
        if ratio.is_some_and(|ratio| !valid_ratio(ratio))
            || !valid_second(event.observed_at)
            || event.observed_at <= previous.terms_applied_at
            || effective_at != previous.effective_at
        {
            return Err(reject);
        }
        self.reconcile_split(
            event,
            instrument,
            SplitAmendment {
                source_id,
                from: effective_at,
                replacement: ratio.map(|ratio| (effective_at, ratio)),
            },
        )
    }

    pub(super) fn move_split(
        &mut self,
        event: &PaperEvent,
        instrument: &Instrument,
        source_id: &str,
        effective_at: i64,
        ratio: ShareRatio,
    ) -> Result<PaperReceipt, Rejection> {
        let previous = self.split_posting(instrument, source_id);
        if let Some(previous) = previous {
            if previous.effective_at == effective_at
                || previous.terms_applied_at >= event.observed_at
            {
                return Err(Rejection::InvalidSplit);
            }
        } else if !self.split_was_withdrawn(instrument, source_id) {
            return Err(Rejection::InvalidSplit);
        }
        self.reconcile_backdated_split(
            event,
            instrument,
            SplitAmendment {
                source_id,
                from: previous.map_or(effective_at, |row| row.effective_at.min(effective_at)),
                replacement: Some((effective_at, ratio)),
            },
        )
    }

    pub(super) fn post_late_split(
        &mut self,
        event: &PaperEvent,
        instrument: &Instrument,
        source_id: &str,
        effective_at: i64,
        ratio: ShareRatio,
    ) -> Result<PaperReceipt, Rejection> {
        if effective_at >= event.observed_at
            || self.split_posting(instrument, source_id).is_some()
            || self.split_was_withdrawn(instrument, source_id)
        {
            return Err(Rejection::InvalidSplit);
        }
        self.reconcile_backdated_split(
            event,
            instrument,
            SplitAmendment {
                source_id,
                from: effective_at,
                replacement: Some((effective_at, ratio)),
            },
        )
    }

    fn split_was_withdrawn(&self, instrument: &Instrument, source_id: &str) -> bool {
        self.history.iter().rev().any(|(event, receipt)| {
            receipt.rejection.is_none()
                && matches!(&event.action, Action::WithdrawSplit {
                instrument: known, source_id: withdrawn, ..
            } if known == instrument && withdrawn == source_id)
        })
    }

    fn reconcile_backdated_split(
        &mut self,
        event: &PaperEvent,
        instrument: &Instrument,
        amendment: SplitAmendment<'_>,
    ) -> Result<PaperReceipt, Rejection> {
        let (effective_at, ratio) = amendment.replacement.expect("backdated replacement terms");
        if !valid_id(amendment.source_id)
            || !valid_second(effective_at)
            || !valid_second(event.observed_at)
            || effective_at > event.observed_at
            || Instrument::new(&instrument.venue, &instrument.symbol)
                .ok()
                .as_ref()
                != Some(instrument)
            || !valid_ratio(ratio)
        {
            return Err(Rejection::InvalidSplit);
        }
        self.reconcile_split(event, instrument, amendment)
    }

    fn reconcile_split(
        &mut self,
        event: &PaperEvent,
        instrument: &Instrument,
        amendment: SplitAmendment<'_>,
    ) -> Result<PaperReceipt, Rejection> {
        let key = instrument.to_string();
        let active = self.split_postings_from(instrument, amendment.from);
        let (amended, replacements) =
            self.restate_split_chain(event, instrument, &amendment, &active)?;
        let retired = self.retired.contains_key(&key);
        let current = self.positions.get(&key).copied().unwrap_or_default();
        let old_fraction: i128 = active
            .iter()
            .filter(|posting| posting.settlement.is_none())
            .map(|posting| posting.fraction_cost)
            .sum();
        let new_fraction: i128 = replacements
            .values()
            .filter(|posting| posting.settlement.is_none())
            .map(|posting| posting.fraction_cost)
            .sum();
        let cash_delta = -active
            .iter()
            .filter_map(|old| {
                let paid = old.settlement.as_ref()?;
                let kept = replacements
                    .get(old.source_id.as_str())
                    .and_then(|row| row.settlement.as_ref());
                (kept != Some(paid)).then_some(paid.cash)
            })
            .sum::<i128>();
        let whole_cost = if retired { 0 } else { amended.cost };
        let inventory_delta = whole_cost + new_fraction - current.cost - old_fraction;
        let receipt = PaperReceipt {
            cash_delta,
            realized_delta: cash_delta + inventory_delta,
            ..PaperReceipt::accepted()
        };
        self.inventory_cost += inventory_delta;
        self.cash += receipt.cash_delta;
        self.realized += receipt.realized_delta;
        self.cancel_split_orders(&key, instrument);
        if retired {
            self.retired.insert(key.clone(), amended);
        } else {
            self.set_split_position(&key, amended);
        }
        self.split_postings
            .remove(&(key.clone(), amendment.source_id.to_owned()));
        for posting in replacements.into_values() {
            self.split_postings
                .insert((key.clone(), posting.source_id.clone()), posting);
        }
        if let Some(last) = self
            .split_postings
            .values()
            .filter(|posting| &posting.instrument == instrument)
            .map(|posting| posting.effective_at)
            .max()
        {
            self.last_split_effective.insert(key, last);
        } else {
            self.last_split_effective.remove(&key);
        }
        Ok(receipt)
    }

    fn restate_split_chain(
        &self,
        amendment: &PaperEvent,
        instrument: &Instrument,
        update: &SplitAmendment<'_>,
        active: &[&SplitPosting],
    ) -> Result<(Position, BTreeMap<String, SplitPosting>), Rejection> {
        let mut stages: Vec<_> = active
            .iter()
            .filter(|row| row.source_id != update.source_id)
            .map(|&previous| SplitStage {
                source_id: &previous.source_id,
                effective_at: previous.effective_at,
                ratio: previous.ratio,
                previous: Some(previous),
            })
            .collect();
        if let Some((effective_at, ratio)) = update.replacement {
            stages.push(SplitStage {
                source_id: update.source_id,
                effective_at,
                ratio,
                previous: None,
            });
        }
        stages.sort_unstable_by_key(|stage| stage.effective_at);
        if stages
            .windows(2)
            .any(|pair| pair[0].effective_at == pair[1].effective_at)
        {
            return Err(Rejection::InvalidSplit);
        }
        let (from, mut position) = self
            .split_basis_seed(instrument, update.from)
            .map_or((i64::MIN, Position::default()), |prior| {
                (prior.effective_at, prior.whole_position())
            });
        let mut replacements = BTreeMap::new();
        let mut stages = stages.into_iter().peekable();
        let mut apply_stage = |stage: SplitStage<'_>, position: &mut Position, retired| {
            if retired {
                return Err(Rejection::SplitAfterExecution);
            }
            let mut posting = Self::build_split(
                amendment,
                instrument,
                stage.source_id,
                stage.effective_at,
                stage.ratio,
                *position,
            )?;
            if let Some(prior) = stage.previous {
                posting.terms_applied_at = prior.terms_applied_at;
                if posting.fraction_numerator == prior.fraction_numerator
                    && posting.fraction_cost == prior.fraction_cost
                {
                    posting.settlement = prior.settlement.clone();
                }
            }
            *position = posting.whole_position();
            replacements.insert(posting.source_id.clone(), posting);
            Ok::<_, Rejection>(())
        };
        let mut retired = false;
        for movement in self.split_basis_movements(instrument, from) {
            while let Some(stage) = stages.next_if(|stage| stage.effective_at <= movement.at) {
                apply_stage(stage, &mut position, retired)?;
            }
            match movement.change {
                SplitBasisChange::Fill {
                    side,
                    shares,
                    cash_delta,
                } => match side {
                    Side::Buy => {
                        position.shares += shares;
                        if position.shares > MAX_SHARES {
                            return Err(Rejection::PositionLimit);
                        }
                        position.cost -= cash_delta;
                    }
                    Side::Sell => position = position.after_sale(shares)?,
                },
                SplitBasisChange::CorporatePosition { retired: state } => retired = state,
            }
        }
        for stage in stages {
            apply_stage(stage, &mut position, retired)?;
        }
        Ok((position, replacements))
    }

    fn build_split(
        event: &PaperEvent,
        instrument: &Instrument,
        source_id: &str,
        effective_at: i64,
        ratio: ShareRatio,
        position: Position,
    ) -> Result<SplitPosting, Rejection> {
        let reject = Rejection::InvalidSplit;
        let scaled = position.shares * u64::from(ratio.new_shares);
        let denominator = u64::from(ratio.old_shares);
        let shares_after = scaled / denominator;
        if shares_after > MAX_SHARES {
            return Err(reject);
        }
        let fraction_numerator = (scaled % denominator) as u32;
        let fraction_cost = if fraction_numerator == 0 {
            0
        } else {
            position
                .cost
                .checked_mul(i128::from(fraction_numerator))
                .ok_or(reject)?
                / i128::from(scaled)
        };
        Ok(SplitPosting {
            instrument: instrument.clone(),
            source_id: source_id.to_owned(),
            receipt_id: event.id.clone(),
            effective_at,
            observed_at: event.observed_at,
            terms_applied_at: event.observed_at,
            ratio,
            shares_before: position.shares,
            shares_after,
            cost_after: position.cost - fraction_cost,
            fraction_numerator,
            fraction_cost,
            settlement: None,
        })
    }

    fn install_split(&mut self, key: String, position: Position, posting: SplitPosting) {
        self.cancel_split_orders(&key, &posting.instrument);
        self.set_split_position(&key, position);
        self.last_split_effective
            .insert(key.clone(), posting.effective_at);
        self.split_postings
            .insert((key, posting.source_id.clone()), posting);
    }

    fn cancel_split_orders(&mut self, key: &str, instrument: &Instrument) {
        if [Side::Buy, Side::Sell]
            .iter()
            .any(|side| self.working.contains_key(&(key.to_owned(), *side)))
        {
            let orders: Vec<_> = self
                .orders
                .iter()
                .filter(|(_, order)| &order.instrument == instrument && order.working())
                .map(|(id, _)| id.clone())
                .collect();
            for id in orders {
                self.cancel(&id).expect("selected order is working");
            }
        }
    }

    pub(super) fn set_split_position(&mut self, key: &str, position: Position) {
        if position.shares == 0 {
            self.positions.remove(key);
        } else {
            self.positions.insert(key.to_owned(), position);
        }
    }

    pub(super) fn settle_split(
        &mut self,
        event: &PaperEvent,
        instrument: &Instrument,
        split_id: &str,
        source_id: &str,
        (effective_at, cash, revise): (i64, Option<i128>, bool),
    ) -> Result<PaperReceipt, Rejection> {
        let reject = Rejection::InvalidSplitSettlement;
        let posting = self
            .split_postings
            .get_mut(&(instrument.to_string(), split_id.to_owned()))
            .ok_or(reject)?;
        if !valid_id(source_id)
            || !valid_second(effective_at)
            || !valid_second(event.observed_at)
            || !(posting.effective_at..=event.observed_at).contains(&effective_at)
            || cash.is_some_and(|amount| !(0..=MAX_CASH_TICKS).contains(&amount))
            || posting.fraction_numerator == 0
            || posting.settlement.is_some() != revise
            || (!revise && cash.is_none())
        {
            return Err(reject);
        }
        let old_cash = posting
            .settlement
            .as_ref()
            .map_or(0, |payment| payment.cash);
        let cash_delta = cash.unwrap_or(0) - old_cash;
        let basis_delta = match (revise, cash.is_some()) {
            (false, true) => -posting.fraction_cost,
            (true, false) => posting.fraction_cost,
            _ => 0,
        };
        let realized_delta = cash_delta + basis_delta;
        self.inventory_cost += basis_delta;
        self.cash += cash_delta;
        self.realized += realized_delta;
        posting.settlement = cash.map(|cash| SplitSettlement {
            source_id: source_id.to_owned(),
            receipt_id: event.id.clone(),
            effective_at,
            observed_at: event.observed_at,
            cash,
        });
        Ok(PaperReceipt {
            cash_delta,
            realized_delta,
            ..PaperReceipt::accepted()
        })
    }
}

fn valid_ratio(ratio: ShareRatio) -> bool {
    (1..=MAX_RATIO_SHARES).contains(&ratio.new_shares)
        && (1..=MAX_RATIO_SHARES).contains(&ratio.old_shares)
        && ratio.new_shares != ratio.old_shares
}
