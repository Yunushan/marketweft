use super::{Replay, SplitReports};
use crate::{
    delisting::valid_currency,
    fundamentals::csv_rows,
    history::{decimal, exact_utc},
    screen::rounded_div,
    universe::valid_id,
    PaperAction,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    iter::Peekable,
    vec,
};

const HEADER: &str =
    "listing_id,split_id,report_id,observed_at,action,pay_at,currency,amount_per_share";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionFractionMovement {
    pub listing_id: String,
    pub split_id: String,
    pub report_id: String,
    pub receipt_id: String,
    pub report_observed_at: i64,
    pub posted_at: i64,
    pub pay_at: Option<i64>,
    pub report_currency: Option<String>,
    pub account_currency: String,
    pub amount_per_share: Option<i64>,
    pub fraction_numerator: u32,
    pub fraction_denominator: u32,
    pub cash_delta: i128,
    pub realized_delta: i128,
    pub cash_after: Option<i128>,
}

struct Report {
    id: String,
    observed: i64,
    terms: Option<Terms>,
}
struct Terms {
    pay: i64,
    currency: String,
    amount: i64,
}
type ReportsByListing = BTreeMap<String, BTreeMap<String, Vec<Report>>>;

pub(super) struct SettlementReports {
    currency: String,
    listings: ReportsByListing,
}

impl SettlementReports {
    pub(super) fn parse(splits: &SplitReports, currency: &str, csv: &str) -> Result<Self, String> {
        if !valid_currency(currency) {
            return Err("Use a three-letter uppercase paper account currency.".into());
        }
        let (_, rows) = csv_rows(csv, &[HEADER], "split settlement")?;
        let mut listings = ReportsByListing::new();
        for row in rows {
            let (line, fields) = row?;
            let error = |message| format!("Split settlement line {line}: {message}");
            let &[listing, split, id, observed, action, pay, currency, amount] = fields.as_slice()
            else {
                return Err(error("Expected eight fields."));
            };
            if !splits.contains_action(listing, split) || !valid_id(id) {
                return Err(error(
                    "Use a known listing and split ID, with a stable report ID.",
                ));
            }
            let observed =
                exact_utc(observed).ok_or_else(|| error("Use an exact UTC observation time."))?;
            let terms = match action {
                "pay" if valid_currency(currency) => Some(Terms {
                    pay: exact_utc(pay).ok_or_else(|| error("Use an exact UTC pay time."))?,
                    currency: currency.into(),
                    amount: decimal(amount)
                        .filter(|amount| *amount >= 0)
                        .ok_or_else(|| {
                            error("Use a nonnegative amount per whole post-split share.")
                        })?,
                }),
                "withdraw" if [pay, currency, amount].iter().all(|field| field.is_empty()) => None,
                _ => {
                    return Err(error(
                        "Use pay with payment terms or withdraw with blank terms.",
                    ))
                }
            };
            listings
                .entry(listing.into())
                .or_default()
                .entry(split.into())
                .or_default()
                .push(Report {
                    id: id.into(),
                    observed,
                    terms,
                });
        }
        for entries in listings.values_mut().flat_map(BTreeMap::values_mut) {
            entries.sort_unstable_by_key(|report| report.observed);
            if entries
                .windows(2)
                .any(|pair| pair[0].observed == pair[1].observed)
            {
                return Err(
                    "Use distinct settlement observation times for each listing and split.".into(),
                );
            }
        }
        Ok(Self {
            currency: currency.into(),
            listings,
        })
    }
}

pub(super) struct SettlementReplay<'a> {
    splits: &'a SplitReports,
    reports: &'a SettlementReports,
    through_at: i64,
    schedule: Peekable<vec::IntoIter<(i64, &'a str, &'a str)>>,
    last_posted: BTreeMap<(&'a str, &'a str), i64>,
    pub movements: Vec<CrossSectionFractionMovement>,
}

impl<'a> SettlementReplay<'a> {
    pub(super) fn new(
        splits: &'a SplitReports,
        reports: &'a SettlementReports,
        config: super::CrossSectionConfig,
    ) -> Self {
        let mut schedule = BTreeSet::new();
        for (listing, splits) in &reports.listings {
            for (split, versions) in splits {
                for report in versions
                    .iter()
                    .take_while(|row| row.observed <= config.known_at)
                {
                    schedule.insert((report.observed, listing.as_str(), split.as_str()));
                    if let Some(terms) = &report.terms {
                        if terms.pay <= config.through_at {
                            schedule.insert((
                                report.observed.max(terms.pay),
                                listing.as_str(),
                                split.as_str(),
                            ));
                        }
                    }
                }
            }
        }
        let schedule = schedule
            .into_iter()
            .filter(|(at, _, _)| (config.from_at..=config.known_at).contains(at))
            .collect::<Vec<_>>();
        Self {
            splits,
            reports,
            through_at: config.through_at,
            schedule: schedule.into_iter().peekable(),
            last_posted: BTreeMap::new(),
            movements: Vec::new(),
        }
    }

    pub(super) fn next_time(&mut self) -> Option<i64> {
        self.schedule.peek().map(|row| row.0)
    }

    pub(super) fn advance(&mut self, replay: &mut Replay<'_>) -> Result<(), String> {
        let (at, listing, split) = self.schedule.next().expect("scheduled split payment");
        self.reconcile(replay, listing, split, at)
    }

    pub(super) fn record_split_reversal(
        &mut self,
        replay: &Replay<'_>,
        listing: &'a str,
        previous: &crate::PaperSplitPosting,
    ) {
        let current = replay
            .ledger
            .split_posting(&previous.instrument, &previous.source_id)
            .and_then(|posting| posting.settlement.as_ref());
        if let Some(payment) = previous
            .settlement
            .as_ref()
            .filter(|payment| Some(*payment) != current)
        {
            let (split, versions) = self.reports.listings[listing]
                .get_key_value(&previous.source_id)
                .expect("paid split has settlement reports");
            let observed = self
                .last_posted
                .remove(&(listing, split.as_str()))
                .expect("posted report");
            let report = versions
                .iter()
                .find(|report| report.observed == observed)
                .expect("known settlement report");
            let terms = report.terms.as_ref().expect("posted payment terms");
            let event = &replay
                .events
                .last()
                .expect("recorded split amendment")
                .event;
            self.movements.push(CrossSectionFractionMovement {
                listing_id: listing.into(),
                split_id: split.clone(),
                report_id: payment.source_id.clone(),
                receipt_id: event.id.clone(),
                report_observed_at: observed,
                posted_at: event.observed_at,
                pay_at: Some(terms.pay),
                report_currency: Some(terms.currency.clone()),
                account_currency: self.reports.currency.clone(),
                amount_per_share: Some(terms.amount),
                fraction_numerator: previous.fraction_numerator,
                fraction_denominator: previous.ratio.old_shares,
                cash_delta: -payment.cash,
                realized_delta: previous.fraction_cost - payment.cash,
                cash_after: None,
            });
        }
    }

    pub(super) fn reconcile(
        &mut self,
        replay: &mut Replay<'_>,
        listing: &'a str,
        split: &str,
        at: i64,
    ) -> Result<(), String> {
        let instrument = &replay.aliases[listing];
        let Some(posting) = replay.ledger.split_posting(instrument, split) else {
            return Ok(());
        };
        if posting.fraction_numerator == 0 {
            return Ok(());
        }
        let Some((split, versions)) = self
            .reports
            .listings
            .get(listing)
            .and_then(|rows| rows.get_key_value(split))
        else {
            return Ok(());
        };
        let split = split.as_str();
        let known = versions.partition_point(|report| report.observed <= at);
        let Some(report) = known.checked_sub(1).map(|index| &versions[index]) else {
            return Ok(());
        };
        let terms = report.terms.as_ref();
        if terms.is_some_and(|terms| terms.pay < posting.effective_at)
            && !self.splits.effective_time_was_revised(listing, split, at)
        {
            return Err(format!(
                "Listing {listing}: settlement {} has a pay time before split {split}.",
                report.id
            ));
        }
        let numerator = posting.fraction_numerator;
        let denominator = posting.ratio.old_shares;
        let payment = terms.filter(|row| {
            row.currency == self.reports.currency
                && (posting.effective_at..=at.min(self.through_at)).contains(&row.pay)
        });
        let target = payment.map(|row| {
            rounded_div(
                i128::from(row.amount) * i128::from(numerator),
                i128::from(denominator),
            )
        });
        let prior = posting.settlement.as_ref();
        if prior.is_none() && target.is_none() {
            return Ok(());
        }
        if prior.map(|row| row.cash) == target
            && self.last_posted.get(&(listing, split)) == Some(&report.observed)
        {
            return Ok(());
        }
        let effective_at = payment
            .map(|row| row.pay)
            .or_else(|| prior.map(|row| row.effective_at))
            .expect("payment or reversal");
        let action = if prior.is_some() {
            PaperAction::ReviseSplitFractionSettlement {
                instrument: instrument.clone(),
                split_id: split.into(),
                source_id: report.id.clone(),
                effective_at,
                cash: target,
            }
        } else {
            PaperAction::SettleSplitFraction {
                instrument: instrument.clone(),
                split_id: split.into(),
                source_id: report.id.clone(),
                effective_at,
                cash: target.expect("eligible payment"),
            }
        };
        let receipt = replay.record(listing, at, action)?;
        if receipt.rejection.is_some() {
            return Err(format!(
                "Listing {listing}: split {split} settlement {} was rejected by the paper ledger.",
                report.id
            ));
        }
        self.last_posted.insert((listing, split), report.observed);
        self.movements.push(CrossSectionFractionMovement {
            listing_id: listing.into(),
            split_id: split.into(),
            report_id: report.id.clone(),
            receipt_id: replay
                .events
                .last()
                .expect("recorded payment")
                .event
                .id
                .clone(),
            report_observed_at: report.observed,
            posted_at: at,
            pay_at: terms.map(|row| row.pay),
            report_currency: terms.map(|row| row.currency.clone()),
            account_currency: self.reports.currency.clone(),
            amount_per_share: terms.map(|row| row.amount),
            fraction_numerator: numerator,
            fraction_denominator: denominator,
            cash_delta: receipt.cash_delta,
            realized_delta: receipt.realized_delta,
            cash_after: target,
        });
        Ok(())
    }
}
