use super::{
    Action, PaperAccount, PaperEvent, PaperReceipt, Position, Rejection, Side, MAX_CASH_TICKS,
    MAX_SHARES,
};
use crate::{history::valid_second, universe::valid_id, Instrument, ShareRatio};

const MAX_RATIO_SHARES: u32 = 1_000_000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitPosting {
    pub instrument: Instrument,
    pub source_id: String,
    pub receipt_id: String,
    pub effective_at: i64,
    pub observed_at: i64,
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
        self.install_split(key, posting);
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
            || event.observed_at <= previous.observed_at
            || effective_at != previous.effective_at
            || self.last_split_effective.get(&key) != Some(&effective_at)
            || self.retired.contains_key(&key)
        {
            return Err(reject);
        }
        let posted_index = self.indices[&previous.receipt_id];
        if self.history[posted_index + 1..]
            .iter()
            .any(|(event, receipt)| {
                receipt.rejection.is_none()
                    && match &event.action {
                        Action::Fill { order_id, .. } => {
                            self.orders[order_id].instrument == *instrument
                        }
                        Action::CorporatePosition {
                            instrument: changed,
                            ..
                        } => changed == instrument,
                        _ => false,
                    }
            })
        {
            return Err(Rejection::SplitAfterExecution);
        }
        let basis = previous.cost_after + previous.fraction_cost;
        let original = Position {
            shares: previous.shares_before,
            cost: basis,
        };
        let replacement = ratio
            .map(|ratio| {
                Self::build_split(event, instrument, source_id, effective_at, ratio, original)
            })
            .transpose()?;
        let mut receipt = PaperReceipt::accepted();
        if let Some(settlement) = &previous.settlement {
            receipt.cash_delta = -settlement.cash;
            receipt.realized_delta = previous.fraction_cost - settlement.cash;
            self.inventory_cost += previous.fraction_cost;
            self.cash += receipt.cash_delta;
            self.realized += receipt.realized_delta;
        }
        if let Some(posting) = replacement {
            self.install_split(key, posting);
        } else {
            self.cancel_split_orders(&key, instrument);
            self.set_split_position(&key, original);
            self.split_postings.remove(&posting_key);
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
        }
        Ok(receipt)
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
            ratio,
            shares_before: position.shares,
            shares_after,
            cost_after: position.cost - fraction_cost,
            fraction_numerator,
            fraction_cost,
            settlement: None,
        })
    }

    fn install_split(&mut self, key: String, posting: SplitPosting) {
        self.cancel_split_orders(&key, &posting.instrument);
        self.set_split_position(
            &key,
            Position {
                shares: posting.shares_after,
                cost: posting.cost_after,
            },
        );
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
