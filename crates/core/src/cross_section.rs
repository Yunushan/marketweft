use crate::{
    delisting::valid_currency,
    history::valid_second,
    paper::MAX_SHARES,
    parse_delistings,
    portfolio::{
        parse_capital_return_reports, parse_successor_terms,
        successor_delivery_postings_from_observed_positions,
        successor_delivery_postings_from_vintages, value_successor_shares, PaperSuccessorVintages,
        PortfolioIncomeReports, SuccessorReports,
    },
    screen::rounded_div,
    universe_valuation::{screen_with_issuer_links, ValuationIssuerLinks},
    ChildShares, DelistingBook, DelistingState, Filing, FinancialBook, LiquidityTape, MarketCap,
    PaperAccount, PaperAction, PaperConfig, PaperEvent, PaperOrderStatus, PaperReceipt, PaperSide,
    PortfolioDividendState, PriceBook, PriceObservation, SuccessorDeliveryPosting,
    SuccessorShareState, SuccessorShareTerms, UniverseAction, ValuationScreenBasis,
    ValuationScreenMetric, ValuationScreenQuery, MAX_TICKS,
};
use std::collections::{BTreeMap, BTreeSet};

#[path = "cross_section_delisting.rs"]
mod delisting;
use delisting::DelistingReplay;
pub use delisting::{CrossSectionDelistingClaim, CrossSectionDelistingPosting};

#[path = "cross_section_dividend.rs"]
mod dividend;
pub use dividend::CrossSectionDividendPosting;
use dividend::DividendReplay;

#[path = "cross_section_walk.rs"]
mod walk;
pub use walk::{
    CrossSectionCandidate, CrossSectionFold, CrossSectionScore, CrossSectionValuationCandidate,
    CrossSectionValuationWalkConfig, CrossSectionWalkConfig,
};

#[path = "cross_section_split.rs"]
mod split;
pub use split::CrossSectionSplitPosting;
use split::{SplitReplay, SplitReports};

#[path = "cross_section_total_return.rs"]
mod total_return;
pub use total_return::{
    CrossSectionTotalReturnActions, CrossSectionTotalReturnReport, CrossSectionTotalReturnSources,
};

#[path = "cross_section_split_settlement.rs"]
mod settlement;
pub use settlement::CrossSectionFractionMovement;
use settlement::SettlementReplay;

const BPS: i128 = 10_000;
const MAX_DECISIONS: i64 = 512;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CrossSectionConfig {
    pub from_at: i64,
    pub through_at: i64,
    pub known_at: i64,
    pub decision_seconds: u32,
    pub lookback_seconds: u32,
    pub top_listings: usize,
    pub target_shares: u64,
    pub limit_buffer_bps: u16,
    pub participation_bps: u16,
    pub paper: PaperConfig,
}

impl CrossSectionConfig {
    fn decisions(self) -> Result<usize, String> {
        let count = self.decision_slots()?;
        if self.lookback_seconds == 0
            || !valid_second(self.from_at - i64::from(self.lookback_seconds))
        {
            return Err("Use valid ordered UTC cutoffs and positive replay intervals.".into());
        }
        Ok(count)
    }

    fn decision_slots(self) -> Result<usize, String> {
        if ![self.from_at, self.through_at, self.known_at]
            .into_iter()
            .all(valid_second)
            || self.from_at > self.through_at
            || self.decision_seconds == 0
        {
            return Err("Use valid ordered UTC cutoffs and positive replay intervals.".into());
        }
        let step = i64::from(self.decision_seconds);
        let span = self.through_at - self.from_at;
        if span % step != 0 || span / step >= MAX_DECISIONS {
            return Err("Use at most 512 decisions with the UTC end on the decision grid.".into());
        }
        self.validate_order_settings()?;
        Ok((span / step + 1) as usize)
    }
    fn decision_times(self, count: usize) -> impl Iterator<Item = i64> {
        (0..count).map(move |slot| self.from_at + slot as i64 * i64::from(self.decision_seconds))
    }

    fn validate_order_settings(self) -> Result<(), String> {
        if !(1..=64).contains(&self.top_listings)
            || !(1..=MAX_SHARES).contains(&self.target_shares)
            || self.limit_buffer_bps > 10_000
            || !(1..=10_000).contains(&self.participation_bps)
        {
            return Err(
                "Supply valid ranking, share, order buffer and participation settings.".into(),
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct CrossSectionValuationSources<'a> {
    pub financials: &'a FinancialBook,
    pub issuer_links: &'a str,
    pub metric: ValuationScreenMetric,
    pub basis: ValuationScreenBasis,
}

#[derive(Clone, Copy, Debug)]
pub struct CrossSectionDistributionSources<'a> {
    pub actions: CrossSectionActionSources<'a>,
    pub successor_shares: &'a str,
    pub capital_returns: &'a str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionValuationSelection {
    pub at: i64,
    pub listing_id: String,
    pub issuer_id: String,
    pub link_effective_at: i64,
    pub link_observed_at: i64,
    pub market_cap: MarketCap,
    pub filings: Vec<Filing>,
    pub denominator_ticks: i128,
    pub multiple_ticks: i128,
}

#[derive(Debug)]
pub struct CrossSectionValuationReport {
    pub replay: CrossSectionReport,
    pub selections: Vec<CrossSectionValuationSelection>,
}

#[derive(Clone, Copy, Debug)]
pub struct CrossSectionActionSources<'a> {
    pub dividends: &'a str,
    pub delistings: &'a str,
    pub account_currency: &'a str,
}

struct CorporateReports<'a> {
    income: Option<PortfolioIncomeReports>,
    capital_returns: Option<PortfolioIncomeReports>,
    delistings: DelistingBook,
    successors: Option<SuccessorReports>,
    currency: &'a str,
    defer_unknown_withholding: bool,
    journal_successors: bool,
}

impl<'a> CorporateReports<'a> {
    fn parse(
        prices: &PriceBook<'_>,
        sources: CrossSectionActionSources<'a>,
        successor_terms: &str,
        capital_returns: &str,
    ) -> Result<Self, String> {
        if !valid_currency(sources.account_currency) {
            return Err("Use a three-letter uppercase paper account currency.".into());
        }
        let income = (!sources.dividends.is_empty())
            .then(|| PortfolioIncomeReports::parse_replay(prices.universe, sources.dividends))
            .transpose()?;
        let delistings = if sources.delistings.is_empty() {
            DelistingBook::new(prices.universe.clone(), Vec::new())?
        } else {
            parse_delistings(prices.universe.clone(), sources.delistings)?
        };
        Ok(Self {
            income,
            capital_returns: (!capital_returns.is_empty())
                .then(|| parse_capital_return_reports(prices.universe, capital_returns))
                .transpose()?,
            delistings,
            successors: (!successor_terms.is_empty())
                .then(|| parse_successor_terms(prices.universe, successor_terms))
                .transpose()?,
            currency: sources.account_currency,
            defer_unknown_withholding: false,
            journal_successors: false,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RankingDecision {
    pub at: i64,
    pub eligible_count: usize,
    pub missing_count: usize,
    pub selected: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionEvent {
    pub listing_id: String,
    pub event: PaperEvent,
    pub side: Option<PaperSide>,
    pub receipt: PaperReceipt,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionPosition {
    pub listing_id: String,
    pub shares: u64,
    pub cost: i128,
    pub mark: Option<i64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionSuccessorClaim {
    pub listing_id: String,
    pub change_id: String,
    pub effective_at: i64,
    pub observed_at: i64,
    pub terms: SuccessorShareTerms,
    pub position_at: i64,
    pub entitled_shares: u64,
    pub shares: ChildShares,
    pub state: SuccessorShareState,
    pub mark: Option<PriceObservation>,
    pub value: Option<i128>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionSuccessorPosting {
    pub delivery: SuccessorDeliveryPosting,
    pub position_receipt_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionCapitalReturnPosting {
    pub listing_id: String,
    pub action_id: String,
    pub posted_at: i64,
    pub observed_at: i64,
    pub ex_at: i64,
    pub pay_at: i64,
    pub entitled_shares: u64,
    pub currency: String,
    pub cash_delta: i128,
    pub receipt_id: Option<String>,
}

impl From<CrossSectionDividendPosting> for CrossSectionCapitalReturnPosting {
    fn from(row: CrossSectionDividendPosting) -> Self {
        Self {
            listing_id: row.listing_id,
            action_id: row.dividend_id,
            posted_at: row.posted_at,
            observed_at: row.observed_at,
            ex_at: row.ex_at,
            pay_at: row.pay_at,
            entitled_shares: row.entitled_shares,
            currency: row.currency,
            cash_delta: row.cash_delta,
            receipt_id: row.receipt_id,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionCapitalReturnClaim {
    pub listing_id: String,
    pub action_id: String,
    pub observed_at: i64,
    pub ex_at: i64,
    pub pay_at: i64,
    pub entitled_shares: u64,
    pub currency: String,
    pub amount: i128,
    pub state: PortfolioDividendState,
    pub position_receipt_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionReport {
    pub config: CrossSectionConfig,
    pub decisions: Vec<RankingDecision>,
    pub events: Vec<CrossSectionEvent>,
    pub positions: Vec<CrossSectionPosition>,
    pub cash: i128,
    pub reserved_cash: i128,
    pub fees: i128,
    pub turnover: i128,
    pub equity: Option<i128>,
    pub has_reported_dividend_withholding: bool,
    pub dividend_postings: Vec<CrossSectionDividendPosting>,
    pub capital_return_claims: Vec<CrossSectionCapitalReturnClaim>,
    pub capital_return_postings: Vec<CrossSectionCapitalReturnPosting>,
    pub delisting_claims: Vec<CrossSectionDelistingClaim>,
    pub delisting_postings: Vec<CrossSectionDelistingPosting>,
    pub successor_claims: Vec<CrossSectionSuccessorClaim>,
    pub split_postings: Vec<CrossSectionSplitPosting>,
    pub fraction_movements: Vec<CrossSectionFractionMovement>,
    pub unresolved_dividends: usize,
}

struct PaperPositionObservation {
    shares: u32,
    event_index: usize,
    post_split: Option<(u32, usize)>,
}

type PaperHoldings = BTreeMap<String, BTreeMap<i64, PaperPositionObservation>>;

fn cash_entitlement(holdings: &PaperHoldings, listing: &str, ex_at: i64) -> Option<(u32, usize)> {
    let history = holdings.get(listing)?;
    // Splits take effect before fills at the same second. Cash uses the new
    // split units, while a fill at the ex-time does not change entitlement.
    history
        .get(&ex_at)
        .and_then(|row| row.post_split)
        .or_else(|| {
            let (_, row) = history.range(..ex_at).next_back()?;
            Some((row.shares, row.event_index))
        })
}

struct ReplayOutcome {
    report: CrossSectionReport,
    holdings: Option<PaperHoldings>,
    successor_deliveries: Vec<CrossSectionSuccessorPosting>,
}

struct Replay<'a> {
    prices: &'a PriceBook<'a>,
    ledger: PaperAccount,
    aliases: BTreeMap<&'a str, crate::Instrument>,
    pending: BTreeMap<&'a str, String>,
    events: Vec<CrossSectionEvent>,
    holdings: Option<PaperHoldings>,
    successor_vintages: Option<PaperSuccessorVintages>,
    successor_version_count: usize,
}

impl Replay<'_> {
    fn record(
        &mut self,
        listing_id: &str,
        at: i64,
        action: PaperAction,
    ) -> Result<PaperReceipt, String> {
        let event = PaperEvent {
            id: format!("E-{}", self.events.len() + 1),
            observed_at: at,
            action,
        };
        let receipt = match self.ledger.apply(event.clone()) {
            Ok(crate::PaperApply::Applied(receipt)) => receipt,
            _ => {
                return Err(
                    "The generated paper history exceeded the supported event contract.".into(),
                )
            }
        };
        let side = match &event.action {
            PaperAction::Submit { side, .. } => Some(*side),
            PaperAction::Fill { order_id, .. } | PaperAction::Cancel { order_id } => {
                self.ledger.orders().get(order_id).map(|order| order.side)
            }
            PaperAction::CorporateCash { .. }
            | PaperAction::CorporatePosition { .. }
            | PaperAction::Split { .. }
            | PaperAction::LateSplit { .. }
            | PaperAction::CorrectSplit { .. }
            | PaperAction::MoveSplit { .. }
            | PaperAction::WithdrawSplit { .. }
            | PaperAction::SettleSplitFraction { .. }
            | PaperAction::ReviseSplitFractionSettlement { .. }
            | PaperAction::Halt => None,
        };
        if let Some(holdings) = self.holdings.as_mut().filter(|_| {
            receipt.rejection.is_none()
                && matches!(
                    event.action,
                    PaperAction::Fill { .. }
                        | PaperAction::CorporatePosition { .. }
                        | PaperAction::Split { .. }
                )
        }) {
            let history = holdings.entry(listing_id.to_owned()).or_default();
            let shares = self
                .ledger
                .positions()
                .get(&self.aliases[listing_id].to_string())
                .map_or(0, |position| position.shares as u32);
            let (holding_at, post_split) = match event.action {
                PaperAction::Split { effective_at, .. } => {
                    (effective_at, Some((shares, self.events.len())))
                }
                _ => (at, history.get(&at).and_then(|row| row.post_split)),
            };
            history.insert(
                holding_at,
                PaperPositionObservation {
                    shares,
                    event_index: self.events.len(),
                    post_split,
                },
            );
            self.record_successor_vintage(
                listing_id,
                holding_at,
                at,
                Some(shares),
                self.events.len(),
            )?;
        }
        self.events.push(CrossSectionEvent {
            listing_id: listing_id.to_owned(),
            event,
            side,
            receipt,
        });
        Ok(receipt)
    }

    fn record_successor_vintage(
        &mut self,
        listing: &str,
        effective: i64,
        observed: i64,
        shares: Option<u32>,
        receipt_index: usize,
    ) -> Result<(), String> {
        let Some(vintages) = &mut self.successor_vintages else {
            return Ok(());
        };
        let rows = vintages
            .entry(listing.to_owned())
            .or_default()
            .entry(effective)
            .or_default();
        if rows.insert(observed, (shares, receipt_index)).is_none() {
            self.successor_version_count += 1;
        }
        if self.successor_version_count > 2_000_000 {
            return Err("Paper successor delivery history exceeds two million holding observations. Use an earlier knowledge cutoff.".into());
        }
        Ok(())
    }

    fn restate_split_holdings(&mut self, listing: &str, from: i64) -> Result<i64, String> {
        let Some(holdings) = &mut self.holdings else {
            return Ok(from);
        };
        let instrument = &self.aliases[listing];
        let history = holdings.entry(listing.to_owned()).or_default();
        let amendment_index = self.events.len() - 1;
        let seed = self.ledger.split_basis_seed(instrument, from);
        let start = seed.map_or(i64::MIN, |posting| posting.effective_at);
        let mut shares = seed.map_or(0, |posting| posting.shares_after as u32);
        let obsolete = history.split_off(&start);
        if seed.is_some() {
            let event_index = obsolete
                .get(&start)
                .and_then(|row| row.post_split)
                .map_or(amendment_index, |(_, receipt_index)| receipt_index);
            history.insert(
                start,
                PaperPositionObservation {
                    shares,
                    event_index,
                    post_split: Some((shares, event_index)),
                },
            );
        }
        let mut splits = self
            .ledger
            .split_postings_from(instrument, from)
            .into_iter()
            .peekable();
        let movements = self.ledger.split_basis_movements(instrument, start);
        let entitlement_from = movements
            .iter()
            .find(|row| row.at < row.observed_at)
            .map_or(from, |row| from.min(row.at));
        let mut movements = movements.into_iter().peekable();
        let mut retired = false;
        loop {
            let (at, post_split) = if let Some(split) = splits.next_if(|split| {
                movements
                    .peek()
                    .is_none_or(|row| split.effective_at <= row.at)
            }) {
                shares = split.shares_after as u32;
                let evidence = obsolete
                    .get(&split.effective_at)
                    .and_then(|row| row.post_split)
                    .filter(|&(previous, _)| previous == shares);
                (
                    split.effective_at,
                    Some(evidence.unwrap_or((shares, amendment_index))),
                )
            } else if let Some(row) = movements.next() {
                use crate::paper::SplitBasisChange;
                match row.change {
                    SplitBasisChange::Fill {
                        side,
                        shares: quantity,
                        ..
                    } => match side {
                        PaperSide::Buy => shares += quantity as u32,
                        PaperSide::Sell => shares -= quantity as u32,
                    },
                    SplitBasisChange::CorporatePosition { retired: state } => retired = state,
                }
                (row.at, history.get(&row.at).and_then(|row| row.post_split))
            } else {
                break;
            };
            let visible_shares = if retired { 0 } else { shares };
            let event_index = obsolete
                .get(&at)
                .filter(|row| row.shares == visible_shares)
                .map_or(amendment_index, |row| row.event_index);
            history.insert(
                at,
                PaperPositionObservation {
                    shares: visible_shares,
                    event_index,
                    post_split,
                },
            );
        }
        debug_assert_eq!(
            if retired { 0 } else { u64::from(shares) },
            self.ledger
                .positions()
                .get(&instrument.to_string())
                .map_or(0, |position| position.shares)
        );
        if self.successor_vintages.is_some() {
            let mut changes: Vec<_> = history
                .range(start..)
                .filter(|(at, row)| obsolete.get(at).is_none_or(|old| old.shares != row.shares))
                .map(|(&at, row)| (at, Some(row.shares)))
                .collect();
            changes.extend(
                obsolete
                    .keys()
                    .filter(|at| !history.contains_key(at))
                    .map(|&at| (at, None)),
            );
            let observed_at = self.events[amendment_index].event.observed_at;
            for (effective, shares) in changes {
                self.record_successor_vintage(
                    listing,
                    effective,
                    observed_at,
                    shares,
                    amendment_index,
                )?;
            }
        }
        Ok(entitlement_from)
    }

    fn fill(&mut self, quote: &crate::ReplayLiquidity, participation: u16) -> Result<(), String> {
        let Some(order_id) = self.pending.get(quote.listing_id.as_str()).cloned() else {
            return Ok(());
        };
        let order = &self.ledger.orders()[&order_id];
        if quote.price_at <= order.submitted_at {
            return Ok(());
        }
        let state = self
            .prices
            .universe
            .as_of(quote.price_at, quote.observed_at)
            .into_iter()
            .find(|row| row.listing_id == quote.listing_id)
            .map(|row| row.action);
        if !matches!(state, Some(UniverseAction::Add | UniverseAction::Remove))
            || (order.side == PaperSide::Buy && state != Some(UniverseAction::Add))
        {
            return Ok(());
        }
        let available = (i128::from(quote.shares) * i128::from(participation) / BPS) as u64;
        let shares = order.remaining.min(available);
        if shares == 0 {
            return Ok(());
        }
        self.record(
            &quote.listing_id,
            quote.observed_at,
            PaperAction::Fill {
                order_id: order_id.clone(),
                source_id: format!("Q-{}", quote.sequence),
                price_at: quote.price_at,
                shares,
                price: quote.price,
            },
        )?;
        if self.ledger.orders()[&order_id].status == PaperOrderStatus::Filled {
            self.pending.remove(quote.listing_id.as_str());
        }
        Ok(())
    }

    fn shares(&self, listing: &str) -> u64 {
        self.ledger
            .positions()
            .get(&self.aliases[listing].to_string())
            .map_or(0, |position| position.shares)
    }

    fn move_position(
        &mut self,
        listing: &str,
        at: i64,
        source: &str,
        retired: bool,
    ) -> Result<(), String> {
        let instrument = self.aliases[listing].clone();
        let receipt = self.record(
            listing,
            at,
            PaperAction::CorporatePosition {
                instrument,
                source_id: source.to_owned(),
                retired,
            },
        )?;
        if receipt.rejection.is_some() {
            return Err("The paper ledger rejected a delisting position change.".into());
        }
        Ok(())
    }

    fn post_cash(
        &mut self,
        listing: &str,
        at: i64,
        source: &str,
        amount: i128,
    ) -> Result<String, String> {
        let receipt = self.record(
            listing,
            at,
            PaperAction::CorporateCash {
                source_id: source.to_owned(),
                amount,
            },
        )?;
        if receipt.rejection.is_some() {
            return Err("The paper ledger rejected a corporate cash posting.".into());
        }
        Ok(self.events.last().unwrap().event.id.clone())
    }
}

impl<'a> Replay<'a> {
    fn apply_decision(
        &mut self,
        decision: &RankingDecision,
        config: CrossSectionConfig,
    ) -> Result<(), String> {
        let at = decision.at;
        for (listing_id, order_id) in std::mem::take(&mut self.pending) {
            self.record(listing_id, at, PaperAction::Cancel { order_id })?;
        }
        let selected: BTreeSet<_> = decision.selected.iter().map(String::as_str).collect();
        let active: BTreeMap<_, _> = self
            .prices
            .universe
            .as_of(at, at)
            .into_iter()
            .map(|row| (row.listing_id.as_str(), row.action))
            .collect();

        let mut orders = Vec::new();
        for (&listing, instrument) in &self.aliases {
            let owned = self.shares(listing);
            let desired = if selected.contains(listing) {
                config.target_shares
            } else {
                0
            };
            if desired == owned
                || !matches!(
                    active.get(listing),
                    Some(UniverseAction::Add | UniverseAction::Remove)
                )
            {
                continue;
            }
            let Some(mark) = self.prices.exact_close(listing, at, at) else {
                continue;
            };
            let buffer = i128::from(config.limit_buffer_bps);
            let (side, qty, limit) = if desired > owned {
                let limit = (i128::from(mark.ticks) * (BPS + buffer) + BPS - 1) / BPS;
                (
                    PaperSide::Buy,
                    desired - owned,
                    limit.min(i128::from(MAX_TICKS)) as i64,
                )
            } else {
                let limit = i128::from(mark.ticks) * (BPS - buffer) / BPS;
                (PaperSide::Sell, owned - desired, limit.max(1) as i64)
            };
            orders.push((side, listing, instrument.clone(), qty, limit));
        }
        // Sells are submitted first. A later buy still depends on actual available cash at submission.
        orders.sort_unstable_by_key(|(side, listing, _, _, _)| (*side == PaperSide::Buy, *listing));
        for (side, listing, instrument, shares, limit) in orders {
            let order_id = format!("O-{}", self.events.len() + 1);
            let receipt = self.record(
                listing,
                at,
                PaperAction::Submit {
                    order_id: order_id.clone(),
                    instrument,
                    side,
                    shares,
                    limit,
                },
            )?;
            if receipt.rejection.is_none() {
                self.pending.insert(listing, order_id);
            }
        }
        Ok(())
    }
}

impl PriceBook<'_> {
    /// Simulate an account that selects the lowest visible valuation multiples on each decision.
    pub fn cross_section_valuation_replay(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        valuation: CrossSectionValuationSources<'_>,
        distributions: Option<CrossSectionDistributionSources<'_>>,
    ) -> Result<CrossSectionValuationReport, String> {
        let corporate = distributions
            .map(|sources| {
                CorporateReports::parse(
                    self,
                    sources.actions,
                    sources.successor_shares,
                    sources.capital_returns,
                )
            })
            .transpose()?;
        let links = ValuationIssuerLinks::parse(self.universe, valuation.issuer_links)?;
        let mut selections = Vec::new();
        let replay = self.run_valuation_ranked(
            liquidity,
            config,
            corporate.as_ref(),
            (
                valuation.financials,
                &links,
                valuation.metric,
                valuation.basis,
            ),
            |at, row| {
                let link = row.issuer_link.expect("ranked listing has an issuer link");
                selections.push(CrossSectionValuationSelection {
                    at,
                    listing_id: row.membership.listing_id.clone(),
                    issuer_id: link.issuer_id.expect("ranked listing has an issuer").into(),
                    link_effective_at: link.effective_at,
                    link_observed_at: link.observed_at,
                    market_cap: row
                        .market_cap
                        .expect("ranked listing has a market cap")
                        .clone(),
                    filings: row.filings.iter().map(|filing| (*filing).clone()).collect(),
                    denominator_ticks: row
                        .denominator_ticks
                        .expect("ranked listing has a denominator"),
                    multiple_ticks: row.multiple_ticks.expect("ranked listing has a multiple"),
                });
            },
        )?;
        Ok(CrossSectionValuationReport { replay, selections })
    }

    fn run_valuation_ranked(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        corporate: Option<&CorporateReports<'_>>,
        valuation: (
            &FinancialBook,
            &ValuationIssuerLinks<'_>,
            ValuationScreenMetric,
            ValuationScreenBasis,
        ),
        mut record: impl FnMut(i64, &crate::UniverseValuationRow<'_>),
    ) -> Result<CrossSectionReport, String> {
        let (financials, links, metric, basis) = valuation;
        let slots = config.decision_slots()?;
        self.run_ranked_cross_section(
            liquidity,
            config,
            corporate,
            None,
            config.decision_times(slots),
            |at| {
                let rows = screen_with_issuer_links(
                    self.universe,
                    financials,
                    links,
                    ValuationScreenQuery {
                        effective_at: at,
                        known_at: at,
                        metric,
                        basis,
                    },
                )?;
                let ranked = rows.iter().take_while(|row| row.rank.is_some()).count();
                let selected = rows
                    .iter()
                    .take(ranked.min(config.top_listings))
                    .map(|row| {
                        record(at, row);
                        row.membership.listing_id.clone()
                    })
                    .collect();
                Ok(RankingDecision {
                    at,
                    eligible_count: ranked,
                    missing_count: rows.len() - ranked,
                    selected,
                })
            },
        )
        .map(|outcome| outcome.report)
    }

    pub fn cross_section_replay(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
    ) -> Result<CrossSectionReport, String> {
        self.run_cross_section(liquidity, config, None)
            .map(|run| run.report)
    }

    pub fn cross_section_with_dividends(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        dividend_csv: &str,
        account_currency: &str,
    ) -> Result<CrossSectionReport, String> {
        self.cross_section_with_actions(liquidity, config, dividend_csv, "", account_currency)
    }

    pub fn cross_section_with_actions(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        dividend_csv: &str,
        delisting_csv: &str,
        account_currency: &str,
    ) -> Result<CrossSectionReport, String> {
        self.cross_section_with_successor_shares(
            liquidity,
            config,
            CrossSectionActionSources {
                dividends: dividend_csv,
                delistings: delisting_csv,
                account_currency,
            },
            "",
        )
    }

    pub fn cross_section_with_successor_shares(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        corporate: CrossSectionActionSources<'_>,
        successor_terms: &str,
    ) -> Result<CrossSectionReport, String> {
        self.cross_section_with_distributions(liquidity, config, corporate, successor_terms, "")
    }

    pub fn cross_section_with_distributions(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        corporate: CrossSectionActionSources<'_>,
        successor_terms: &str,
        capital_returns: &str,
    ) -> Result<CrossSectionReport, String> {
        let reports = CorporateReports::parse(self, corporate, successor_terms, capital_returns)?;
        self.run_cross_section(liquidity, config, Some(&reports))
            .map(|run| run.report)
    }

    pub fn cross_section_successor_delivery_journal(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        corporate: CrossSectionActionSources<'_>,
        successor_terms: &str,
    ) -> Result<Vec<CrossSectionSuccessorPosting>, String> {
        self.cross_section_successor_journal_with_distributions(
            liquidity,
            config,
            corporate,
            successor_terms,
            "",
        )
    }

    pub fn cross_section_successor_journal_with_distributions(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        corporate: CrossSectionActionSources<'_>,
        successor_terms: &str,
        capital_returns: &str,
    ) -> Result<Vec<CrossSectionSuccessorPosting>, String> {
        let reports = CorporateReports::parse(self, corporate, successor_terms, capital_returns)?;
        let successors = reports
            .successors
            .as_ref()
            .ok_or("Supply successor share terms for the paper delivery journal.")?;
        let ReplayOutcome {
            report, holdings, ..
        } = self.run_cross_section(liquidity, config, Some(&reports))?;
        let holdings = holdings.expect("successor replay records observed holdings");
        let positions = holdings.iter().flat_map(|(listing, history)| {
            history
                .iter()
                .map(|(&at, position)| (listing.as_str(), at, position.shares))
        });
        let postings = successor_delivery_postings_from_observed_positions(
            self.universe,
            successors,
            config.through_at,
            config.known_at,
            positions,
        )?;
        Ok(postings
            .into_iter()
            .map(|delivery| {
                let observation = &holdings[&delivery.listing_id][&delivery.position_observed_at];
                let position_receipt_id = report.events[observation.event_index].event.id.clone();
                CrossSectionSuccessorPosting {
                    delivery,
                    position_receipt_id,
                }
            })
            .collect())
    }

    fn run_cross_section(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        corporate: Option<&CorporateReports<'_>>,
    ) -> Result<ReplayOutcome, String> {
        self.run_ranked_cross_section(
            liquidity,
            config,
            corporate,
            None,
            config.decision_times(config.decisions()?),
            |at| {
                let candidates = self.screen(at - i64::from(config.lookback_seconds), at, at)?;
                let ranked = candidates
                    .iter()
                    .take_while(|row| row.rank.is_some())
                    .count();
                Ok(RankingDecision {
                    at,
                    eligible_count: ranked,
                    missing_count: candidates.len() - ranked,
                    selected: candidates
                        .iter()
                        .take(ranked.min(config.top_listings))
                        .map(|row| row.listing.listing_id.clone())
                        .collect(),
                })
            },
        )
    }

    fn run_ranked_cross_section(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        corporate: Option<&CorporateReports<'_>>,
        splits: Option<&SplitReports>,
        times: impl IntoIterator<Item = i64>,
        mut rank: impl FnMut(i64) -> Result<RankingDecision, String>,
    ) -> Result<ReplayOutcome, String> {
        if liquidity.universe_name() != self.universe.name() {
            return Err("Liquidity and price inputs must use the same universe.".into());
        }
        let account_currency = corporate.map_or("", |reports| reports.currency);
        let successors = corporate.and_then(|reports| reports.successors.as_ref());
        let income = corporate.and_then(|reports| reports.income.as_ref());
        let mut dividends = income.map(|income| {
            let mut replay = DividendReplay::new(income, account_currency);
            replay.defer_unknown_withholding =
                corporate.is_some_and(|reports| reports.defer_unknown_withholding);
            replay
        });
        let return_reports = corporate.and_then(|reports| reports.capital_returns.as_ref());
        let mut capital_returns =
            return_reports.map(|reports| DividendReplay::new(reports, account_currency));
        let mut delistings = corporate
            .map(|reports| {
                DelistingReplay::new(
                    &reports.delistings,
                    account_currency,
                    config.from_at,
                    config.known_at,
                )
            })
            .transpose()?;
        let mut split_replay = splits.map(|reports| SplitReplay::new(reports, config));
        let mut settlements = splits.and_then(|reports| {
            reports
                .settlements
                .as_ref()
                .map(|settlements| SettlementReplay::new(reports, settlements, config))
        });
        let ledger =
            PaperAccount::new(config.paper).map_err(|_| "Invalid paper account settings.")?;
        let aliases = self
            .universe
            .listing_ids()
            .into_iter()
            .enumerate()
            .map(|(index, listing)| {
                crate::Instrument::new("SIM", &format!("L{index}"))
                    .map(|instrument| (listing, instrument))
            })
            .collect::<Result<_, _>>()?;
        let mut replay = Replay {
            prices: self,
            ledger,
            aliases,
            pending: BTreeMap::new(),
            events: Vec::new(),
            holdings: (dividends.is_some() || successors.is_some() || capital_returns.is_some())
                .then(BTreeMap::new),
            successor_vintages: corporate
                .is_some_and(|reports| reports.journal_successors)
                .then(BTreeMap::new),
            successor_version_count: 0,
        };
        let observed = liquidity.through(config.known_at);
        let first = observed.partition_point(|quote| quote.observed_at < config.from_at);
        let mut observed = observed[first..]
            .iter()
            .filter(|quote| quote.price_at <= config.through_at)
            .peekable();
        let mut advance = |replay: &mut Replay<'_>, through: i64| -> Result<(), String> {
            loop {
                let quote_time = observed.peek().map(|row| row.observed_at);
                let dividend_time = dividends.as_mut().and_then(DividendReplay::next_time);
                let capital_return_time =
                    capital_returns.as_mut().and_then(DividendReplay::next_time);
                let delisting_time = delistings.as_mut().and_then(DelistingReplay::next_time);
                let split_time = split_replay.as_mut().and_then(SplitReplay::next_time);
                let payment_time = settlements.as_mut().and_then(SettlementReplay::next_time);
                let Some(at) = [
                    split_time,
                    payment_time,
                    quote_time,
                    dividend_time,
                    delisting_time,
                    capital_return_time,
                ]
                .into_iter()
                .flatten()
                .min() else {
                    break;
                };
                if at > through {
                    break;
                }
                if split_time == Some(at) {
                    let amendment = split_replay
                        .as_mut()
                        .unwrap()
                        .advance(replay, settlements.as_mut())?;
                    if let Some((listing, from)) = amendment {
                        if let Some(dividends) = dividends.as_mut() {
                            dividends.restate(replay, listing, from, at, config.through_at)?;
                        }
                        if let Some(returns) = capital_returns.as_mut() {
                            returns.restate(replay, listing, from, at, config.through_at)?;
                        }
                        if let Some(delistings) = delistings.as_mut() {
                            delistings.restate(replay, listing, config.through_at, at)?;
                        }
                    }
                } else if payment_time == Some(at) {
                    settlements.as_mut().unwrap().advance(replay)?;
                } else if delisting_time == Some(at) {
                    delistings
                        .as_mut()
                        .unwrap()
                        .advance(replay, config.through_at)?;
                } else if dividend_time == Some(at) {
                    dividends
                        .as_mut()
                        .unwrap()
                        .advance(replay, config.through_at)?;
                } else if capital_return_time == Some(at) {
                    capital_returns
                        .as_mut()
                        .unwrap()
                        .advance(replay, config.through_at)?;
                } else {
                    let quote = observed.next().unwrap();
                    replay.fill(quote, config.participation_bps)?;
                }
            }
            Ok(())
        };
        let mut decisions = Vec::new();
        for at in times {
            if at > config.known_at {
                break;
            }
            advance(&mut replay, at)?;
            let decision = rank(at)?;
            replay.apply_decision(&decision, config)?;
            decisions.push(decision);
        }
        advance(&mut replay, config.known_at)?;
        let membership: BTreeMap<_, _> = self
            .universe
            .as_of(config.through_at, config.known_at)
            .into_iter()
            .map(|row| (row.listing_id.as_str(), row))
            .collect();
        let mark = |listing: &str| {
            matches!(
                membership.get(listing).map(|row| row.action),
                Some(UniverseAction::Add | UniverseAction::Remove)
            )
            .then(|| self.exact_close(listing, config.through_at, config.known_at))
            .flatten()
        };
        let positions: Vec<_> = replay
            .aliases
            .iter()
            .filter_map(|(&listing_id, alias)| {
                let position = replay.ledger.positions().get(&alias.to_string())?;
                if position.shares == 0 {
                    return None;
                }
                Some(CrossSectionPosition {
                    listing_id: listing_id.to_owned(),
                    shares: position.shares,
                    cost: position.cost,
                    mark: mark(listing_id).map(|quote| quote.ticks),
                })
            })
            .collect();
        let cash = replay.ledger.cash();
        let equity = positions.iter().try_fold(cash, |total, position| {
            Some(total + i128::from(position.shares) * i128::from(position.mark?))
        });
        let delisting_claims: Vec<_> = delistings
            .iter()
            .flat_map(DelistingReplay::claims)
            .cloned()
            .collect();
        let equity = equity.and_then(|total| {
            delisting_claims
                .iter()
                .try_fold(total, |total, claim| match claim.state {
                    DelistingState::MissingProceeds if claim.shares > 0 => None,
                    DelistingState::Receivable
                        if claim.currency.as_deref() == Some(account_currency) =>
                    {
                        Some(total + claim.amount?)
                    }
                    _ => Some(total),
                })
        });
        let mut successor_claims = Vec::new();
        if let Some(reports) = successors {
            let holdings = replay.holdings.as_ref().unwrap();
            for (&listing, change) in membership
                .iter()
                .filter(|(_, row)| row.action == UniverseAction::Delist)
            {
                let Some((&position_at, observation)) = holdings
                    .get(listing)
                    .and_then(|history| history.range(..change.effective_at).next_back())
                    .filter(|(_, observation)| observation.shares > 0)
                else {
                    continue;
                };
                let Some(terms) = reports.known_terms(&change.change_id, config.known_at) else {
                    continue;
                };
                let (shares, state) = value_successor_shares(
                    Some(observation.shares),
                    Some(terms),
                    config.through_at,
                );
                let shares = shares.expect("a known holding and ratio produce successor shares");
                let mark = (shares.numerator > 0)
                    .then(|| mark(&terms.successor_listing))
                    .flatten();
                let value = if shares.numerator == 0 {
                    Some(0)
                } else {
                    mark.map(|quote| {
                        rounded_div(
                            i128::from(quote.ticks) * i128::from(shares.numerator),
                            i128::from(shares.denominator),
                        )
                    })
                };
                successor_claims.push(CrossSectionSuccessorClaim {
                    listing_id: listing.to_owned(),
                    change_id: change.change_id.clone(),
                    effective_at: change.effective_at,
                    observed_at: change.observed_at,
                    terms: terms.clone(),
                    position_at: replay
                        .successor_vintages
                        .as_ref()
                        .and_then(|vintages| vintages.get(listing))
                        .and_then(|versions| versions.get(&position_at))
                        .and_then(|rows| rows.last_key_value().map(|(&observed, _)| observed))
                        .unwrap_or(position_at),
                    entitled_shares: u64::from(observation.shares),
                    shares,
                    state,
                    mark,
                    value,
                });
            }
        }
        let equity = equity.and_then(|total| {
            successor_claims
                .iter()
                .try_fold(total, |total, claim| Some(total + claim.value?))
        });
        let mut capital_return_claims = Vec::new();
        let cutoff = config.through_at.min(config.known_at);
        if let Some(reports) = return_reports {
            let holdings = replay.holdings.as_ref().unwrap();
            for (listing, book) in reports.dividend_books() {
                for row in book
                    .known_reports(config.known_at)
                    .filter(|row| row.ex_at <= cutoff)
                {
                    let entitlement = cash_entitlement(holdings, listing, row.ex_at);
                    let entitled_shares = entitlement.map_or(0, |(shares, _)| u64::from(shares));
                    let amount = i128::from(entitled_shares) * i128::from(row.amount_per_share);
                    let state = if amount == 0 {
                        PortfolioDividendState::NoPayment
                    } else if row.pay_at <= cutoff {
                        PortfolioDividendState::Paid
                    } else {
                        PortfolioDividendState::Receivable
                    };
                    capital_return_claims.push(CrossSectionCapitalReturnClaim {
                        listing_id: listing.to_owned(),
                        action_id: row.id.clone(),
                        observed_at: row.observed_at,
                        ex_at: row.ex_at,
                        pay_at: row.pay_at,
                        entitled_shares,
                        currency: row.currency.clone(),
                        amount,
                        state,
                        position_receipt_id: entitlement.map(|(_, receipt_index)| {
                            replay.events[receipt_index].event.id.clone()
                        }),
                    });
                }
            }
        }
        let receivable: i128 = capital_return_claims
            .iter()
            .filter(|claim| {
                claim.state == PortfolioDividendState::Receivable
                    && claim.currency == account_currency
            })
            .map(|claim| claim.amount)
            .sum();
        let equity = equity.map(|value| value + receivable);
        let fees = replay.events.iter().map(|event| event.receipt.fee).sum();
        let turnover = replay
            .events
            .iter()
            .filter_map(|row| match &row.event.action {
                PaperAction::Fill { shares, price, .. } if row.receipt.rejection.is_none() => {
                    Some(i128::from(*shares) * i128::from(*price))
                }
                _ => None,
            })
            .sum();
        let split_postings = splits.map_or_else(Vec::new, |reports| {
            let mut by_event = BTreeMap::<_, Vec<_>>::new();
            for posting in replay.ledger.split_postings() {
                by_event
                    .entry(posting.receipt_id.as_str())
                    .or_default()
                    .push(posting);
            }
            let mut rows = Vec::new();
            for event in &replay.events {
                if let Some(mut postings) = by_event.remove(event.event.id.as_str()) {
                    postings.sort_unstable_by_key(|posting| posting.effective_at);
                    let listing_id = &event.listing_id;
                    rows.extend(
                        postings
                            .into_iter()
                            .map(|posting| CrossSectionSplitPosting {
                                listing_id: listing_id.clone(),
                                report_observed_at: reports.observed_at(listing_id, posting),
                                posting: posting.clone(),
                            }),
                    );
                }
            }
            rows
        });
        let equity = equity.filter(|_| {
            split_postings
                .iter()
                .all(|row| row.posting.fraction_numerator == 0 || row.posting.settlement.is_some())
        });
        let unresolved_dividends = dividends
            .as_ref()
            .map_or(0, DividendReplay::unresolved_count);
        let equity = equity.filter(|_| unresolved_dividends == 0);
        let successor_deliveries =
            if let (Some(holdings), Some(terms)) = (&replay.successor_vintages, successors) {
                successor_delivery_postings_from_vintages(
                    self.universe,
                    holdings,
                    terms,
                    config.through_at,
                    config.known_at,
                )?
                .into_iter()
                .map(|delivery| {
                    let (_, index) = holdings[&delivery.listing_id]
                        [&delivery.position_effective_at][&delivery.position_observed_at];
                    CrossSectionSuccessorPosting {
                        delivery,
                        position_receipt_id: replay.events[index].event.id.clone(),
                    }
                })
                .collect()
            } else {
                Vec::new()
            };
        let report = CrossSectionReport {
            config,
            split_postings,
            fraction_movements: settlements.map_or_else(Vec::new, |replay| replay.movements),
            unresolved_dividends,
            decisions,
            events: replay.events,
            positions,
            cash,
            reserved_cash: replay.ledger.reserved_cash(),
            fees,
            turnover,
            equity,
            has_reported_dividend_withholding: income
                .is_some_and(PortfolioIncomeReports::has_reported_withholding),
            dividend_postings: dividends.map_or_else(Vec::new, |income| income.postings),
            capital_return_claims,
            capital_return_postings: capital_returns.map_or_else(Vec::new, |reports| {
                reports.postings.into_iter().map(Into::into).collect()
            }),
            delisting_claims,
            delisting_postings: delistings.map_or_else(Vec::new, |book| book.postings),
            successor_claims,
        };
        Ok(ReplayOutcome {
            report,
            holdings: replay.holdings,
            successor_deliveries,
        })
    }
}
