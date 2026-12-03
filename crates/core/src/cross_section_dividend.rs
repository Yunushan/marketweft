use super::{PaperHoldings, Replay};
use crate::{dividend::DividendSchedule, portfolio::PortfolioIncomeReports};
use std::{
    collections::{BTreeMap, BTreeSet},
    iter::Peekable,
    vec,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionDividendPosting {
    pub listing_id: String,
    pub dividend_id: String,
    pub posted_at: i64,
    pub observed_at: i64,
    pub ex_at: i64,
    pub pay_at: i64,
    pub entitled_shares: u64,
    pub currency: String,
    pub cash_delta: i128,
    pub gross_delta: i128,
    pub withholding_delta: Option<i128>,
    pub receipt_id: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Payment {
    gross: i128,
    withholding: i128,
}

impl Payment {
    fn difference(self, previous: Self) -> Self {
        Self {
            gross: self.gross - previous.gross,
            withholding: self.withholding - previous.withholding,
        }
    }
}

pub(super) struct DividendReplay<'a> {
    currency: &'a str,
    pub(super) defer_unknown_withholding: bool,
    unresolved: BTreeSet<(&'a str, &'a str)>,
    pub postings: Vec<CrossSectionDividendPosting>,
    schedule: Peekable<vec::IntoIter<(&'a str, DividendSchedule<'a>)>>,
    active: BTreeMap<&'a str, BTreeMap<&'a str, DividendSchedule<'a>>>,
    paid: BTreeMap<(&'a str, &'a str), (&'a str, Payment)>,
}

impl<'a> DividendReplay<'a> {
    pub fn new(reports: &'a PortfolioIncomeReports, currency: &'a str) -> Self {
        let mut schedule = Vec::new();
        for (listing, book) in reports.dividend_books() {
            schedule.extend(book.schedule().into_iter().map(|event| (listing, event)));
        }
        schedule.sort_unstable_by(|(a, left), (b, right)| {
            (left.at, a, &left.row.id).cmp(&(right.at, b, &right.row.id))
        });
        Self {
            currency,
            defer_unknown_withholding: false,
            unresolved: BTreeSet::new(),
            postings: Vec::new(),
            schedule: schedule.into_iter().peekable(),
            active: BTreeMap::new(),
            paid: BTreeMap::new(),
        }
    }

    pub(super) fn unresolved_count(&self) -> usize {
        self.unresolved.len()
    }

    pub fn next_time(&mut self) -> Option<i64> {
        self.schedule.peek().map(|(_, event)| event.at)
    }

    pub(super) fn advance(
        &mut self,
        replay: &mut Replay<'_>,
        effective: i64,
    ) -> Result<(), String> {
        let (listing, event) = self
            .schedule
            .next()
            .expect("a dividend checkpoint is pending");
        self.active
            .entry(listing)
            .or_default()
            .insert(event.row.id.as_str(), event);
        let changes = self.reconcile(
            listing,
            event,
            event.at,
            effective,
            replay.holdings.as_ref().unwrap(),
        );
        self.post_changes(replay, changes)
    }

    pub(super) fn restate(
        &mut self,
        replay: &mut Replay<'_>,
        listing: &str,
        from: i64,
        at: i64,
        effective: i64,
    ) -> Result<(), String> {
        if let Some((&listing, reports)) = self.active.get_key_value(listing) {
            let eligible = reports
                .values()
                .copied()
                .filter(|event| (from..=effective.min(at)).contains(&event.row.ex_at))
                .collect::<Vec<_>>();
            for event in eligible {
                let changes = self.reconcile(
                    listing,
                    event,
                    at,
                    effective,
                    replay.holdings.as_ref().unwrap(),
                );
                self.post_changes(replay, changes)?;
            }
        }
        Ok(())
    }

    fn post_changes(
        &mut self,
        replay: &mut Replay<'_>,
        mut changes: Vec<CrossSectionDividendPosting>,
    ) -> Result<(), String> {
        for posting in &mut changes {
            if posting.currency == self.currency && posting.cash_delta != 0 {
                posting.receipt_id = Some(replay.post_cash(
                    &posting.listing_id,
                    posting.posted_at,
                    &posting.dividend_id,
                    posting.cash_delta,
                )?);
            }
        }
        self.postings.extend(changes);
        Ok(())
    }

    fn reconcile(
        &mut self,
        listing: &'a str,
        event: DividendSchedule<'a>,
        at: i64,
        effective: i64,
        holdings: &PaperHoldings,
    ) -> Vec<CrossSectionDividendPosting> {
        let report = event.row;
        let key = (listing, report.id.as_str());
        let entitled_shares = holdings
            .get(listing)
            .and_then(|history| {
                history
                    .get(&report.ex_at)
                    .and_then(|observation| observation.post_split_shares)
                    .or_else(|| {
                        history
                            .range(..report.ex_at)
                            .next_back()
                            .map(|(_, observation)| observation.shares)
                    })
            })
            .map_or(0, u64::from);
        let due = report.pay_at <= effective.min(at);
        if self.defer_unknown_withholding
            && due
            && entitled_shares > 0
            && report.amount_per_share > 0
            && report.currency == self.currency
            && event.withholding_per_share.is_none()
        {
            self.unresolved.insert(key);
            return Vec::new();
        }
        self.unresolved.remove(&key);
        let zero = Payment::default();
        let payment = if due {
            let shares = i128::from(entitled_shares);
            Payment {
                gross: shares * i128::from(report.amount_per_share),
                withholding: shares * i128::from(event.withholding_per_share.unwrap_or_default()),
            }
        } else {
            zero
        };
        let previous = self.paid.remove(&key);
        if payment != zero {
            self.paid.insert(key, (report.currency.as_str(), payment));
        }

        let posting = |currency: &str, delta: Payment| CrossSectionDividendPosting {
            listing_id: listing.to_owned(),
            dividend_id: report.id.clone(),
            posted_at: at,
            observed_at: report.observed_at,
            ex_at: report.ex_at,
            pay_at: report.pay_at,
            entitled_shares,
            currency: currency.to_owned(),
            cash_delta: delta.gross - delta.withholding,
            gross_delta: delta.gross,
            withholding_delta: event.withholding_per_share.map(|_| delta.withholding),
            receipt_id: None,
        };
        let mut changes = Vec::new();
        let mut delta = payment;
        if let Some((currency, paid)) = previous {
            if currency == report.currency {
                delta = payment.difference(paid);
            } else {
                changes.push(posting(currency, zero.difference(paid)));
            }
        }
        if delta != zero {
            changes.push(posting(&report.currency, delta));
        }
        changes
    }
}
