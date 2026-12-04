use super::settlement::SettlementReports;
use super::{CrossSectionConfig, CrossSectionReport, RankingDecision, Replay};
use crate::{
    actions::{Ratio, SPLIT_HEADER, SPLIT_REVISIONS_HEADER},
    parse_split_revisions, parse_splits,
    universe_total_return::reports_by_listing,
    wide_unsigned::WideUnsigned,
    LiquidityTape, PaperAction, PaperSplitPosting, PriceBook, SplitRevision, SplitRevisionBook,
    UniverseAction,
};
use std::{collections::BTreeMap, iter::Peekable, vec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionSplitPosting {
    pub listing_id: String,
    pub posting: PaperSplitPosting,
    pub report_observed_at: i64,
}

pub(super) struct SplitReports {
    by_listing: BTreeMap<String, SplitRevisionBook>,
    pub(super) settlements: Option<SettlementReports>,
}

impl SplitReports {
    pub(super) fn parse(prices: &PriceBook<'_>, csv: &str) -> Result<Self, String> {
        let instruments = prices.universe.listing_instruments();
        reports_by_listing(
            Some(csv),
            &instruments,
            [SPLIT_HEADER, SPLIT_REVISIONS_HEADER],
            "split",
        )?
        .into_iter()
        .map(|(id, csv)| {
            let instrument = instruments[id];
            let book = if csv.starts_with(SPLIT_REVISIONS_HEADER) {
                parse_split_revisions(&csv, instrument)?
            } else {
                let reports = parse_splits(&csv, instrument)?;
                SplitRevisionBook::new(
                    reports
                        .records()
                        .iter()
                        .map(|row| SplitRevision {
                            action_id: format!("S-{}", row.effective_at),
                            announced_at: row.announced_at,
                            effective_at: row.effective_at,
                            observed_at: row.observed_at,
                            ratio: Some(crate::ShareRatio {
                                new_shares: row.new_shares,
                                old_shares: row.old_shares,
                            }),
                        })
                        .collect(),
                )?
            };
            Ok((id.to_owned(), book))
        })
        .collect::<Result<_, _>>()
        .map(|by_listing| Self {
            by_listing,
            settlements: None,
        })
    }

    pub(super) fn with_settlements(mut self, currency: &str, csv: &str) -> Result<Self, String> {
        self.settlements = Some(SettlementReports::parse(&self, currency, csv)?);
        Ok(self)
    }

    pub(super) fn contains_action(&self, listing: &str, split: &str) -> bool {
        self.by_listing
            .get(listing)
            .is_some_and(|book| book.records().iter().any(|row| row.action_id == split))
    }

    pub(super) fn effective_time_was_revised(&self, listing: &str, split: &str, at: i64) -> bool {
        let mut revisions = self.by_listing[listing]
            .records()
            .iter()
            .filter(|row| row.action_id == split && row.ratio.is_some() && row.observed_at <= at);
        revisions
            .next()
            .is_some_and(|first| revisions.any(|row| row.effective_at != first.effective_at))
    }

    pub(super) fn observed_at(&self, listing: &str, posting: &PaperSplitPosting) -> i64 {
        self.by_listing[listing]
            .records()
            .iter()
            .rev()
            .find(|row| {
                row.action_id == posting.source_id && row.observed_at <= posting.terms_applied_at
            })
            .expect("posting corresponds to a visible split report")
            .observed_at
    }

    fn rank(
        &self,
        prices: &PriceBook<'_>,
        at: i64,
        config: CrossSectionConfig,
    ) -> Result<RankingDecision, String> {
        let baseline = at - i64::from(config.lookback_seconds);
        let mut candidates = Vec::new();
        let mut missing = 0;
        for row in prices.universe.as_of(at, at) {
            if row.action != UniverseAction::Add {
                continue;
            }
            let id = &row.listing_id;
            let Some((start, end)) = prices
                .exact_close(id, baseline, at)
                .zip(prices.exact_close(id, at, at))
            else {
                missing += 1;
                continue;
            };
            let mut ratio = Ratio {
                numerator: end.ticks as u128,
                denominator: start.ticks as u128,
            };
            if let Some(book) = self.by_listing.get(id) {
                for split in book
                    .known_effective(at)
                    .into_iter()
                    .filter(|row| row.effective_at > baseline)
                {
                    ratio = ratio.multiply(split.new_shares.into(), split.old_shares.into())
                        .ok_or_else(|| format!("Listing {id}: split-adjusted price return exceeds supported precision."))?;
                }
            }
            candidates.push((id, ratio));
        }
        candidates.sort_unstable_by(|(left_id, left), (right_id, right)| {
            WideUnsigned::product(right.numerator, left.denominator)
                .cmp(&WideUnsigned::product(left.numerator, right.denominator))
                .then_with(|| left_id.cmp(right_id))
        });
        Ok(RankingDecision {
            at,
            eligible_count: candidates.len(),
            missing_count: missing,
            selected: candidates
                .into_iter()
                .take(config.top_listings)
                .map(|(id, _)| id.clone())
                .collect(),
        })
    }
}

#[derive(Clone, Copy)]
enum SplitTransition {
    Post,
    Correct,
    Withdraw { effective_at: i64 },
    Move { from: i64 },
}

#[derive(Clone, Copy)]
struct ScheduledSplit<'a> {
    at: i64,
    listing: &'a str,
    row: &'a SplitRevision,
    transition: SplitTransition,
}

pub(super) struct SplitReplay<'a>(Peekable<vec::IntoIter<ScheduledSplit<'a>>>);

impl<'a> SplitReplay<'a> {
    pub(super) fn new(reports: &'a SplitReports, config: CrossSectionConfig) -> Self {
        let mut scheduled = Vec::new();
        for (listing, book) in &reports.by_listing {
            for revisions in book.records().chunk_by(|a, b| a.action_id == b.action_id) {
                let mut active: Option<&SplitRevision> = None;
                let mut withdrawn = false;
                for (index, row) in revisions
                    .iter()
                    .enumerate()
                    .take_while(|(_, row)| row.observed_at <= config.known_at)
                {
                    if let Some(prior) = active {
                        if row.ratio.is_some() && row.effective_at == prior.effective_at {
                            if !same_ratio(row.ratio, prior.ratio) {
                                scheduled.push(ScheduledSplit {
                                    at: row.observed_at,
                                    listing,
                                    row,
                                    transition: SplitTransition::Correct,
                                });
                                active = Some(row);
                            }
                            continue;
                        }
                        if row.ratio.is_some()
                            && row.effective_at <= row.observed_at
                            && (config.from_at..=config.through_at).contains(&row.effective_at)
                        {
                            scheduled.push(ScheduledSplit {
                                at: row.observed_at,
                                listing,
                                row,
                                transition: SplitTransition::Move {
                                    from: row.effective_at.min(prior.effective_at),
                                },
                            });
                            active = Some(row);
                            continue;
                        }
                        scheduled.push(ScheduledSplit {
                            at: row.observed_at,
                            listing,
                            row,
                            transition: SplitTransition::Withdraw {
                                effective_at: prior.effective_at,
                            },
                        });
                        active = None;
                        withdrawn = true;
                    }
                    let at = row.observed_at.max(row.effective_at);
                    if row.ratio.is_none()
                        || !(config.from_at..=config.through_at).contains(&row.effective_at)
                        || at > config.known_at
                        || revisions
                            .get(index + 1)
                            .is_some_and(|next| next.observed_at <= at)
                    {
                        continue;
                    }
                    scheduled.push(ScheduledSplit {
                        at,
                        listing,
                        row,
                        transition: if withdrawn && at > row.effective_at {
                            SplitTransition::Move {
                                from: row.effective_at,
                            }
                        } else {
                            SplitTransition::Post
                        },
                    });
                    active = Some(row);
                }
            }
        }
        scheduled.sort_unstable_by_key(|entry| {
            // Undo old units before installing new terms. Unwind multiple actions newest first.
            let (phase, effective) = match entry.transition {
                SplitTransition::Withdraw { effective_at } => (0, -effective_at),
                _ => (1, entry.row.effective_at),
            };
            (
                entry.at,
                phase,
                effective,
                entry.listing,
                entry.row.action_id.as_str(),
            )
        });
        Self(scheduled.into_iter().peekable())
    }

    pub(super) fn next_time(&mut self) -> Option<i64> {
        self.0.peek().map(|entry| entry.at)
    }

    pub(super) fn advance(
        &mut self,
        replay: &mut Replay<'_>,
        settlements: Option<&mut super::settlement::SettlementReplay<'a>>,
    ) -> Result<Option<(&'a str, i64)>, String> {
        let ScheduledSplit {
            at,
            listing,
            row,
            transition,
        } = self.0.next().expect("scheduled split");
        let instrument = replay.aliases[listing].clone();
        let late_insert = matches!(transition, SplitTransition::Post)
            && at > row.effective_at
            && (replay.ledger.split_postings().any(|posting| {
                posting.instrument == instrument && posting.effective_at >= row.effective_at
            }) || replay
                .events
                .iter()
                .rev()
                .take_while(|event| event.event.observed_at >= row.effective_at)
                .any(|event| {
                    event.listing_id == listing
                        && event.receipt.rejection.is_none()
                        && matches!(
                            event.event.action,
                            PaperAction::Fill { .. }
                                | PaperAction::CorporateCash { .. }
                                | PaperAction::CorporatePosition { .. }
                        )
                }));
        let amended_from = match transition {
            SplitTransition::Post => late_insert.then_some(row.effective_at),
            SplitTransition::Correct => Some(row.effective_at),
            SplitTransition::Withdraw { effective_at } => Some(effective_at),
            SplitTransition::Move { from } => Some(from),
        };
        let previous: Vec<_> = amended_from.map_or_else(Vec::new, |from| {
            replay
                .ledger
                .split_postings_from(&instrument, from)
                .into_iter()
                .cloned()
                .collect()
        });
        let action = match transition {
            SplitTransition::Correct => PaperAction::CorrectSplit {
                instrument,
                source_id: row.action_id.clone(),
                effective_at: row.effective_at,
                ratio: row.ratio.expect("scheduled split correction ratio"),
            },
            SplitTransition::Withdraw { effective_at } => PaperAction::WithdrawSplit {
                instrument,
                source_id: row.action_id.clone(),
                effective_at,
            },
            SplitTransition::Move { .. } => PaperAction::MoveSplit {
                instrument,
                source_id: row.action_id.clone(),
                effective_at: row.effective_at,
                ratio: row.ratio.expect("scheduled replacement ratio"),
            },
            SplitTransition::Post if late_insert => PaperAction::LateSplit {
                instrument,
                source_id: row.action_id.clone(),
                effective_at: row.effective_at,
                ratio: row.ratio.expect("scheduled late split ratio"),
            },
            SplitTransition::Post => PaperAction::Split {
                instrument,
                source_id: row.action_id.clone(),
                effective_at: row.effective_at,
                ratio: row.ratio.expect("scheduled split ratio"),
            },
        };
        let receipt = replay.record(listing, at, action)?;
        if let Some(rejection) = receipt.rejection {
            let reason = if rejection == crate::PaperRejection::SplitAfterExecution {
                "choose a split effective while the holding was active"
            } else if rejection == crate::PaperRejection::InsufficientShares {
                "reconcile a recorded sale that exceeds the revised whole-share holdings"
            } else if amended_from.is_some() {
                "validate the split amendment against the paper ledger"
            } else {
                "validate its terms and position against the paper ledger"
            };
            return Err(format!(
                "Listing {listing}: split {} could not post. Please {reason}.",
                row.action_id
            ));
        }
        replay.pending.remove(listing);
        let entitlement_from = amended_from
            .map(|from| replay.restate_split_holdings(listing, from))
            .transpose()?;
        if let Some(settlements) = settlements {
            for posting in &previous {
                settlements.record_split_reversal(replay, listing, posting);
            }
            if !previous
                .iter()
                .any(|posting| posting.source_id == row.action_id)
            {
                settlements.reconcile(replay, listing, &row.action_id, at)?;
            }
            for posting in &previous {
                settlements.reconcile(replay, listing, &posting.source_id, at)?;
            }
        }
        Ok(entitlement_from
            .or_else(|| (at > row.effective_at).then_some(row.effective_at))
            .map(|from| (listing, from)))
    }
}

fn same_ratio(left: Option<crate::ShareRatio>, right: Option<crate::ShareRatio>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => {
            u64::from(left.new_shares) * u64::from(right.old_shares)
                == u64::from(right.new_shares) * u64::from(left.old_shares)
        }
        (None, None) => true,
        _ => false,
    }
}

impl PriceBook<'_> {
    /// Rank on split-adjusted closes and execute on raw reported liquidity.
    pub fn cross_section_with_splits(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        splits: &str,
    ) -> Result<CrossSectionReport, String> {
        let reports = SplitReports::parse(self, splits)?;
        self.cross_section_split_reports(liquidity, config, &reports, None)
    }

    /// Price-return strategy with reported cash-in-lieu for split fractions.
    pub fn cross_section_with_split_settlements(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        splits: &str,
        currency: &str,
        settlements: &str,
    ) -> Result<CrossSectionReport, String> {
        let reports = SplitReports::parse(self, splits)?.with_settlements(currency, settlements)?;
        self.cross_section_split_reports(liquidity, config, &reports, None)
    }

    /// Replay capital returns against split-adjusted holdings and raw executions.
    pub fn cross_section_with_split_capital_returns(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        splits: &str,
        currency: &str,
        settlements: Option<&str>,
        capital_returns: &str,
    ) -> Result<CrossSectionReport, String> {
        let reports = SplitReports::parse(self, splits)?;
        let reports = match settlements {
            Some(csv) => reports.with_settlements(currency, csv)?,
            None => reports,
        };
        let corporate = super::CorporateReports::parse(
            self,
            crate::CrossSectionActionSources {
                dividends: "",
                delistings: "",
                account_currency: currency,
            },
            "",
            capital_returns,
        )?;
        self.cross_section_split_reports(liquidity, config, &reports, Some(&corporate))
    }

    fn cross_section_split_reports(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        reports: &SplitReports,
        corporate: Option<&super::CorporateReports<'_>>,
    ) -> Result<CrossSectionReport, String> {
        let count = config.decisions()?;
        self.run_ranked_cross_section(
            liquidity,
            config,
            corporate,
            Some(reports),
            config.decision_times(count),
            |at| reports.rank(self, at, config),
        )
        .map(|outcome| outcome.report)
    }
}
