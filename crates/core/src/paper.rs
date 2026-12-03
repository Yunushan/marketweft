use crate::{universe::valid_id, Instrument, MAX_TICKS};
use std::collections::{BTreeMap, BTreeSet};

#[path = "paper_split.rs"]
mod split;
pub(crate) use split::SplitBasisChange;
pub use split::{SplitPosting, SplitSettlement};

const MAX_EVENTS: usize = 20_000;
pub(crate) const MAX_SHARES: u64 = 1_000_000_000;
const MAX_CASH_TICKS: i128 = 10_i128.pow(27);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PaperConfig {
    pub starting_cash: i128,
    pub max_position_shares: u64,
    /// Gross committed cost includes entry fees and open buy reserves.
    pub max_committed_cost: i128,
    pub fee_per_share: i64,
    /// Charged once on the first fill of each order.
    pub fee_per_order: i64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    Submit {
        order_id: String,
        instrument: Instrument,
        side: Side,
        shares: u64,
        limit: i64,
    },
    Fill {
        order_id: String,
        source_id: String,
        price_at: i64,
        shares: u64,
        price: i64,
    },
    Cancel {
        order_id: String,
    },
    CorporateCash {
        source_id: String,
        amount: i128,
    },
    CorporatePosition {
        instrument: Instrument,
        source_id: String,
        retired: bool,
    },
    Split {
        instrument: Instrument,
        source_id: String,
        effective_at: i64,
        ratio: crate::ShareRatio,
    },
    LateSplit {
        instrument: Instrument,
        source_id: String,
        effective_at: i64,
        ratio: crate::ShareRatio,
    },
    CorrectSplit {
        instrument: Instrument,
        source_id: String,
        effective_at: i64,
        ratio: crate::ShareRatio,
    },
    MoveSplit {
        instrument: Instrument,
        source_id: String,
        effective_at: i64,
        ratio: crate::ShareRatio,
    },
    WithdrawSplit {
        instrument: Instrument,
        source_id: String,
        effective_at: i64,
    },
    SettleSplitFraction {
        instrument: Instrument,
        split_id: String,
        source_id: String,
        effective_at: i64,
        cash: i128,
    },
    ReviseSplitFractionSettlement {
        instrument: Instrument,
        split_id: String,
        source_id: String,
        effective_at: i64,
        cash: Option<i128>,
    },
    Halt,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaperEvent {
    pub id: String,
    pub observed_at: i64,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rejection {
    InvalidOrder,
    ExistingOrder,
    UnknownOrder,
    ClosedOrder,
    AccountHalted,
    CashLimit,
    PositionLimit,
    ExposureLimit,
    InsufficientShares,
    InvalidFill,
    IneligiblePriceTime,
    LimitPrice,
    RepeatedFillSource,
    InvalidCorporateCash,
    InvalidCorporatePosition,
    InvalidSplit,
    SplitAfterExecution,
    InvalidSplitSettlement,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LedgerError {
    InvalidConfig,
    InvalidEventId,
    ConflictingEventId,
    OutOfOrder,
    EventLimit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrderStatus {
    Open,
    PartiallyFilled,
    Filled,
    Canceled,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub instrument: Instrument,
    pub side: Side,
    pub submitted_at: i64,
    pub limit: i64,
    pub shares: u64,
    pub remaining: u64,
    pub status: OrderStatus,
    used_sources: BTreeSet<String>,
}

impl Order {
    pub(crate) fn working(&self) -> bool {
        matches!(
            self.status,
            OrderStatus::Open | OrderStatus::PartiallyFilled
        )
    }

    fn reserve(&self, config: PaperConfig) -> i128 {
        if !self.working() || self.side != Side::Buy {
            return 0;
        }
        i128::from(self.remaining) * i128::from(self.limit)
            + fee(config, self.remaining, self.remaining == self.shares)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Position {
    pub shares: u64,
    pub cost: i128,
}

impl Position {
    fn after_sale(self, shares: u64) -> Result<Self, Rejection> {
        if !(1..=self.shares).contains(&shares) {
            return Err(Rejection::InsufficientShares);
        }
        // Round allocated basis down to a tick and keep the remainder in inventory.
        let retired = self.cost * i128::from(shares) / i128::from(self.shares);
        Ok(Self {
            shares: self.shares - shares,
            cost: self.cost - retired,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PaperReceipt {
    pub rejection: Option<Rejection>,
    pub cash_delta: i128,
    pub fee: i128,
    pub realized_delta: i128,
}

impl PaperReceipt {
    fn accepted() -> Self {
        Self {
            rejection: None,
            cash_delta: 0,
            fee: 0,
            realized_delta: 0,
        }
    }

    fn rejected(reason: Rejection) -> Self {
        Self {
            rejection: Some(reason),
            ..Self::accepted()
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Apply {
    Applied(PaperReceipt),
    Duplicate(PaperReceipt),
}

pub struct PaperAccount {
    config: PaperConfig,
    cash: i128,
    realized: i128,
    halted: bool,
    reserved: i128,
    inventory_cost: i128,
    working: BTreeMap<(String, Side), u64>,
    orders: BTreeMap<String, Order>,
    positions: BTreeMap<String, Position>,
    retired: BTreeMap<String, Position>,
    history: Vec<(PaperEvent, PaperReceipt)>,
    split_postings: BTreeMap<(String, String), SplitPosting>,
    last_split_effective: BTreeMap<String, i64>,
    last_fill_effective: BTreeMap<String, i64>,
    indices: BTreeMap<String, usize>,
}

impl PaperAccount {
    pub fn new(config: PaperConfig) -> Result<Self, LedgerError> {
        if !(0..=MAX_CASH_TICKS).contains(&config.starting_cash)
            || !(1..=MAX_CASH_TICKS).contains(&config.max_committed_cost)
            || !(1..=MAX_SHARES).contains(&config.max_position_shares)
            || !(0..=MAX_TICKS).contains(&config.fee_per_share)
            || !(0..=MAX_TICKS).contains(&config.fee_per_order)
        {
            return Err(LedgerError::InvalidConfig);
        }
        Ok(Self {
            config,
            cash: config.starting_cash,
            realized: 0,
            halted: false,
            reserved: 0,
            inventory_cost: 0,
            working: BTreeMap::new(),
            orders: BTreeMap::new(),
            positions: BTreeMap::new(),
            retired: BTreeMap::new(),
            history: Vec::new(),
            split_postings: BTreeMap::new(),
            last_split_effective: BTreeMap::new(),
            last_fill_effective: BTreeMap::new(),
            indices: BTreeMap::new(),
        })
    }

    pub fn cash(&self) -> i128 {
        self.cash
    }
    pub fn realized(&self) -> i128 {
        self.realized
    }
    pub fn halted(&self) -> bool {
        self.halted
    }
    pub fn orders(&self) -> &BTreeMap<String, Order> {
        &self.orders
    }
    pub fn positions(&self) -> &BTreeMap<String, Position> {
        &self.positions
    }
    pub(crate) fn retired_position(&self, instrument: &Instrument) -> Option<Position> {
        self.retired.get(&instrument.to_string()).copied()
    }
    pub fn history(&self) -> &[(PaperEvent, PaperReceipt)] {
        &self.history
    }
    pub fn reserved_cash(&self) -> i128 {
        self.reserved
    }
    pub fn available_cash(&self) -> i128 {
        self.cash - self.reserved_cash()
    }
    pub fn committed_cost(&self) -> i128 {
        self.reserved + self.inventory_cost
    }

    /// Returns the previous receipt for an identical repeated event without applying it again.
    pub fn apply(&mut self, event: PaperEvent) -> Result<Apply, LedgerError> {
        if !valid_id(&event.id) {
            return Err(LedgerError::InvalidEventId);
        }
        if let Some(index) = self.indices.get(&event.id) {
            let (prior, receipt) = &self.history[*index];
            return if prior == &event {
                Ok(Apply::Duplicate(*receipt))
            } else {
                Err(LedgerError::ConflictingEventId)
            };
        }
        if self
            .history
            .last()
            .is_some_and(|(prior, _)| prior.observed_at > event.observed_at)
        {
            return Err(LedgerError::OutOfOrder);
        }
        if self.history.len() == MAX_EVENTS {
            return Err(LedgerError::EventLimit);
        }

        let receipt = self.execute(&event).unwrap_or_else(PaperReceipt::rejected);
        self.indices.insert(event.id.clone(), self.history.len());
        self.history.push((event, receipt));
        Ok(Apply::Applied(receipt))
    }

    fn execute(&mut self, event: &PaperEvent) -> Result<PaperReceipt, Rejection> {
        match &event.action {
            Action::Submit {
                order_id,
                instrument,
                side,
                shares,
                limit,
            } => {
                let order = Order {
                    instrument: instrument.clone(),
                    side: *side,
                    submitted_at: event.observed_at,
                    limit: *limit,
                    shares: *shares,
                    remaining: *shares,
                    status: OrderStatus::Open,
                    used_sources: BTreeSet::new(),
                };
                self.submit(order_id, order)
            }
            Action::Fill {
                order_id,
                source_id,
                price_at,
                shares,
                price,
            } => self.fill(
                order_id,
                source_id,
                *price_at,
                event.observed_at,
                *shares,
                *price,
            ),
            Action::Cancel { order_id } => self.cancel(order_id),
            Action::Split {
                instrument,
                source_id,
                effective_at,
                ratio,
            } => self.post_split(event, instrument, source_id, *effective_at, *ratio),
            Action::LateSplit {
                instrument,
                source_id,
                effective_at,
                ratio,
            } => self.post_late_split(event, instrument, source_id, *effective_at, *ratio),
            Action::CorrectSplit {
                instrument,
                source_id,
                effective_at,
                ratio,
            } => self.amend_split(event, instrument, source_id, *effective_at, Some(*ratio)),
            Action::MoveSplit {
                instrument,
                source_id,
                effective_at,
                ratio,
            } => self.move_split(event, instrument, source_id, *effective_at, *ratio),
            Action::WithdrawSplit {
                instrument,
                source_id,
                effective_at,
            } => self.amend_split(event, instrument, source_id, *effective_at, None),
            Action::SettleSplitFraction {
                instrument,
                split_id,
                source_id,
                effective_at,
                cash,
            } => self.settle_split(
                event,
                instrument,
                split_id,
                source_id,
                (*effective_at, Some(*cash), false),
            ),
            Action::ReviseSplitFractionSettlement {
                instrument,
                split_id,
                source_id,
                effective_at,
                cash,
            } => self.settle_split(
                event,
                instrument,
                split_id,
                source_id,
                (*effective_at, *cash, true),
            ),
            Action::CorporateCash { source_id, amount } => {
                if !valid_id(source_id)
                    || !(-MAX_CASH_TICKS..=MAX_CASH_TICKS).contains(amount)
                    || *amount == 0
                {
                    return Err(Rejection::InvalidCorporateCash);
                }
                self.cash += amount;
                self.realized += amount;
                Ok(PaperReceipt {
                    cash_delta: *amount,
                    realized_delta: *amount,
                    ..PaperReceipt::accepted()
                })
            }
            Action::CorporatePosition {
                instrument,
                source_id,
                retired,
            } => self.move_corporate_position(instrument, source_id, *retired),
            Action::Halt => {
                self.halted = true;
                self.reserved = 0;
                self.working.clear();
                for order in self.orders.values_mut().filter(|order| order.working()) {
                    order.status = OrderStatus::Canceled;
                }
                Ok(PaperReceipt::accepted())
            }
        }
    }

    fn cancel(&mut self, order_id: &str) -> Result<PaperReceipt, Rejection> {
        let order = self
            .orders
            .get_mut(order_id)
            .ok_or(Rejection::UnknownOrder)?;
        if !order.working() {
            return Err(Rejection::ClosedOrder);
        }
        self.reserved -= order.reserve(self.config);
        release_shares(
            &mut self.working,
            (order.instrument.to_string(), order.side),
            order.remaining,
        );
        order.status = OrderStatus::Canceled;
        Ok(PaperReceipt::accepted())
    }

    fn submit(&mut self, id: &str, order: Order) -> Result<PaperReceipt, Rejection> {
        if self.halted {
            return Err(Rejection::AccountHalted);
        }
        if !valid_id(id)
            || !(1..=MAX_SHARES).contains(&order.shares)
            || !(1..=MAX_TICKS).contains(&order.limit)
            || Instrument::new(&order.instrument.venue, &order.instrument.symbol)
                .ok()
                .as_ref()
                != Some(&order.instrument)
        {
            return Err(Rejection::InvalidOrder);
        }
        if self.orders.contains_key(id) {
            return Err(Rejection::ExistingOrder);
        }
        let key = (order.instrument.to_string(), order.side);
        if self.retired.contains_key(&key.0) {
            return Err(Rejection::InvalidCorporatePosition);
        }
        let position = self.positions.get(&key.0).copied().unwrap_or_default();
        let working = self.working.get(&key).copied().unwrap_or_default();
        match order.side {
            Side::Buy => {
                let reserve = order.reserve(self.config);
                if position.shares + working + order.shares > self.config.max_position_shares {
                    return Err(Rejection::PositionLimit);
                }
                if self.available_cash() < reserve {
                    return Err(Rejection::CashLimit);
                }
                if self.committed_cost() + reserve > self.config.max_committed_cost {
                    return Err(Rejection::ExposureLimit);
                }
            }
            Side::Sell => {
                if order.shares + working > position.shares {
                    return Err(Rejection::InsufficientShares);
                }
            }
        }
        self.reserved += order.reserve(self.config);
        *self.working.entry(key).or_default() += order.shares;
        self.orders.insert(id.into(), order);
        Ok(PaperReceipt::accepted())
    }

    fn move_corporate_position(
        &mut self,
        instrument: &Instrument,
        source_id: &str,
        retired: bool,
    ) -> Result<PaperReceipt, Rejection> {
        let key = instrument.to_string();
        let reject = Rejection::InvalidCorporatePosition;
        if !valid_id(source_id)
            || self.working.contains_key(&(key.clone(), Side::Buy))
            || self.working.contains_key(&(key.clone(), Side::Sell))
        {
            return Err(reject);
        }
        let realized_delta = if retired {
            let position = self.positions.remove(&key).ok_or(reject)?;
            self.retired.insert(key, position);
            self.inventory_cost -= position.cost;
            -position.cost
        } else {
            let position = self.retired.remove(&key).ok_or(reject)?;
            self.set_split_position(&key, position);
            self.inventory_cost += position.cost;
            position.cost
        };
        self.realized += realized_delta;
        Ok(PaperReceipt {
            realized_delta,
            ..PaperReceipt::accepted()
        })
    }

    fn fill(
        &mut self,
        id: &str,
        source: &str,
        price_at: i64,
        observed_at: i64,
        shares: u64,
        price: i64,
    ) -> Result<PaperReceipt, Rejection> {
        if self.halted {
            return Err(Rejection::AccountHalted);
        }
        let order = self.orders.get(id).ok_or(Rejection::UnknownOrder)?;
        if !order.working() {
            return Err(Rejection::ClosedOrder);
        }
        if !valid_id(source)
            || !(1..=order.remaining).contains(&shares)
            || !(1..=MAX_TICKS).contains(&price)
        {
            return Err(Rejection::InvalidFill);
        }
        if price_at <= order.submitted_at || price_at > observed_at {
            return Err(Rejection::IneligiblePriceTime);
        }
        if order.used_sources.contains(source) {
            return Err(Rejection::RepeatedFillSource);
        }
        if (order.side == Side::Buy && price > order.limit)
            || (order.side == Side::Sell && price < order.limit)
        {
            return Err(Rejection::LimitPrice);
        }
        let key = order.instrument.to_string();
        let position = self.positions.get(&key).copied().unwrap_or_default();
        let charge = fee(self.config, shares, order.remaining == order.shares);
        let principal = i128::from(price) * i128::from(shares);
        let (new_position, cash_delta, realized_delta) = match order.side {
            Side::Buy => {
                let cost = principal + charge;
                let released = i128::from(shares) * i128::from(order.limit) + charge;
                if self.available_cash() + released < cost {
                    return Err(Rejection::CashLimit);
                }
                (
                    Position {
                        shares: position.shares + shares,
                        cost: position.cost + cost,
                    },
                    -cost,
                    0,
                )
            }
            Side::Sell => {
                let remaining = position.after_sale(shares)?;
                let cash_delta = principal - charge;
                if self.available_cash() + cash_delta < 0 {
                    return Err(Rejection::CashLimit);
                }
                (
                    remaining,
                    cash_delta,
                    cash_delta - (position.cost - remaining.cost),
                )
            }
        };
        let order = self.orders.get_mut(id).unwrap();
        let prior_reserve = order.reserve(self.config);
        order.used_sources.insert(source.into());
        order.remaining -= shares;
        order.status = if order.remaining == 0 {
            OrderStatus::Filled
        } else {
            OrderStatus::PartiallyFilled
        };
        self.reserved += order.reserve(self.config) - prior_reserve;
        self.inventory_cost += new_position.cost - position.cost;
        release_shares(&mut self.working, (key.clone(), order.side), shares);
        if new_position.shares == 0 {
            self.positions.remove(&key);
        } else {
            self.positions.insert(key, new_position);
        }
        self.last_fill_effective
            .entry(order.instrument.to_string())
            .and_modify(|last| *last = (*last).max(price_at))
            .or_insert(price_at);
        self.cash += cash_delta;
        self.realized += realized_delta;
        Ok(PaperReceipt {
            rejection: None,
            cash_delta,
            fee: charge,
            realized_delta,
        })
    }
}

fn fee(config: PaperConfig, shares: u64, first: bool) -> i128 {
    i128::from(shares) * i128::from(config.fee_per_share)
        + if first {
            i128::from(config.fee_per_order)
        } else {
            0
        }
}

fn release_shares(working: &mut BTreeMap<(String, Side), u64>, key: (String, Side), shares: u64) {
    let std::collections::btree_map::Entry::Occupied(mut reservation) = working.entry(key) else {
        unreachable!("working orders always have a share reservation")
    };
    *reservation.get_mut() -= shares;
    if *reservation.get() == 0 {
        reservation.remove();
    }
}
