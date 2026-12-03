use super::{
    Action, PaperAccount, PaperEvent, PaperReceipt, Position, Rejection, Side, MAX_CASH_TICKS,
    MAX_SHARES,
};
use crate::{history::valid_second, universe::valid_id, Instrument, ShareRatio};
use std::collections::BTreeMap;

const MAX_RATIO_SHARES: u32 = 1_000_000;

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
            || self.retired.contains_key(&key)
        {
            return Err(reject);
        }
        let active = self.split_postings_from(instrument, effective_at);
        let (amended, replacements) = self.restate_split_chain(event, previous, ratio, &active)?;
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
        let inventory_delta = amended.cost + new_fraction - current.cost - old_fraction;
        let receipt = PaperReceipt {
            cash_delta,
            realized_delta: cash_delta + inventory_delta,
            ..PaperReceipt::accepted()
        };
        self.inventory_cost += inventory_delta;
        self.cash += receipt.cash_delta;
        self.realized += receipt.realized_delta;
        self.cancel_split_orders(&key, instrument);
        self.set_split_position(&key, amended);
        if ratio.is_none() {
            self.split_postings.remove(&posting_key);
        }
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
        previous: &SplitPosting,
        ratio: Option<ShareRatio>,
        active: &[&SplitPosting],
    ) -> Result<(Position, BTreeMap<String, SplitPosting>), Rejection> {
        // A withdrawn action can later be reinstated. Only its latest accepted activation
        // represents the terms still in force at the amendment.
        let mut anchors = BTreeMap::new();
        for (index, (event, receipt)) in self.history.iter().enumerate() {
            if let Action::Split {
                instrument,
                source_id,
                ..
            } = &event.action
            {
                if receipt.rejection.is_none() && instrument == &previous.instrument {
                    anchors.insert(source_id.as_str(), index);
                }
            }
        }
        let by_event: BTreeMap<_, _> = active
            .iter()
            .map(|&posting| (anchors[posting.source_id.as_str()], posting))
            .collect();
        let first = anchors[previous.source_id.as_str()];
        let mut position = Position {
            shares: previous.shares_before,
            cost: previous.cost_after + previous.fraction_cost,
        };
        let mut replacements = BTreeMap::new();
        for (index, (event, receipt)) in self.history.iter().enumerate().skip(first) {
            if receipt.rejection.is_some() {
                continue;
            }
            if let Some(prior) = by_event.get(&index) {
                let terms = if index == first {
                    ratio
                } else {
                    Some(prior.ratio)
                };
                if let Some(terms) = terms {
                    let mut posting = Self::build_split(
                        amendment,
                        &prior.instrument,
                        &prior.source_id,
                        prior.effective_at,
                        terms,
                        position,
                    )?;
                    if index != first {
                        posting.terms_applied_at = prior.terms_applied_at;
                        if posting.fraction_numerator == prior.fraction_numerator
                            && posting.fraction_cost == prior.fraction_cost
                        {
                            posting.settlement = prior.settlement.clone();
                        }
                    }
                    position = posting.whole_position();
                    replacements.insert(posting.source_id.clone(), posting);
                }
                continue;
            }
            match &event.action {
                Action::Fill {
                    order_id, shares, ..
                } => {
                    let order = &self.orders[order_id];
                    if order.instrument != previous.instrument {
                        continue;
                    }
                    match order.side {
                        Side::Buy => {
                            position.shares += shares;
                            if position.shares > MAX_SHARES {
                                return Err(Rejection::PositionLimit);
                            }
                            position.cost -= receipt.cash_delta;
                        }
                        Side::Sell => position = position.after_sale(*shares)?,
                    }
                }
                Action::CorporatePosition { instrument, .. }
                    if instrument == &previous.instrument =>
                {
                    return Err(Rejection::SplitAfterExecution);
                }
                _ => {}
            }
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

    fn set_split_position(&mut self, key: &str, position: Position) {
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
