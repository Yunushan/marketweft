use super::{
    CorporateReports, CrossSectionActionSources, CrossSectionDistributionSources,
    ValuationIssuerLinks,
};
use crate::{
    CrossSectionConfig, CrossSectionReport, LiquidityTape, PaperAccount, PaperAction, PriceBook,
};
use crate::{FinancialBook, ValuationScreenBasis, ValuationScreenMetric};
use std::collections::BTreeSet;

const MAX_CANDIDATES: usize = 16;
const MAX_FOLDS: usize = 64;
const MAX_EVALUATIONS: usize = 8_000_000;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CrossSectionCandidate {
    pub top_listings: usize,
    pub lookback_seconds: u32,
}

impl CrossSectionCandidate {
    fn configure(self, base: CrossSectionConfig) -> CrossSectionConfig {
        CrossSectionConfig {
            top_listings: self.top_listings,
            lookback_seconds: self.lookback_seconds,
            ..base
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CrossSectionWalkConfig<'a> {
    pub replay: CrossSectionConfig,
    pub training_decisions: usize,
    pub test_decisions: usize,
    pub candidates: &'a [CrossSectionCandidate],
    pub corporate: Option<CrossSectionActionSources<'a>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionScore<C = CrossSectionCandidate> {
    pub candidate: C,
    pub equity: Option<i128>,
    pub cash: i128,
    pub turnover: i128,
    pub fees: i128,
    pub accepted_fills: usize,
    pub decisions: usize,
    pub ranked_observations: usize,
    pub missing_observations: usize,
}

impl<C> CrossSectionScore<C> {
    fn from_report(candidate: C, report: CrossSectionReport) -> Self {
        Self {
            candidate,
            equity: report.equity,
            cash: report.cash,
            turnover: report.turnover,
            fees: report.fees,
            accepted_fills: report
                .events
                .iter()
                .filter(|row| {
                    matches!(row.event.action, PaperAction::Fill { .. })
                        && row.receipt.rejection.is_none()
                })
                .count(),
            decisions: report.decisions.len(),
            ranked_observations: report.decisions.iter().map(|row| row.eligible_count).sum(),
            missing_observations: report.decisions.iter().map(|row| row.missing_count).sum(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSectionFold<C = CrossSectionCandidate> {
    pub training_from: i64,
    pub training_through: i64,
    pub test_from: i64,
    pub test_through: i64,
    pub training_scores: Vec<CrossSectionScore<C>>,
    pub test_score: Option<CrossSectionScore<C>>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CrossSectionValuationCandidate {
    pub metric: ValuationScreenMetric,
    pub basis: ValuationScreenBasis,
    pub top_listings: usize,
}

#[derive(Clone, Copy)]
pub struct CrossSectionValuationWalkConfig<'a> {
    pub replay: CrossSectionConfig,
    pub training_decisions: usize,
    pub test_decisions: usize,
    pub candidates: &'a [CrossSectionValuationCandidate],
    pub financials: &'a FinancialBook,
    pub issuer_links: &'a str,
    pub distributions: Option<CrossSectionDistributionSources<'a>>,
}

trait WalkCandidate: Copy + Ord {
    fn training_equity(score: &CrossSectionScore<Self>) -> Option<i128>;
}

impl WalkCandidate for CrossSectionCandidate {
    fn training_equity(score: &CrossSectionScore<Self>) -> Option<i128> {
        score.equity
    }
}

impl WalkCandidate for CrossSectionValuationCandidate {
    fn training_equity(score: &CrossSectionScore<Self>) -> Option<i128> {
        score.equity.filter(|_| score.ranked_observations > 0)
    }
}

impl PriceBook<'_> {
    /// Roll through complete disjoint test windows, freezing the training winner
    /// at the end of its preceding training window. Accounts start flat in each run.
    pub fn cross_section_walk_forward(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionWalkConfig<'_>,
    ) -> Result<Vec<CrossSectionFold>, String> {
        self.cross_section_walk_with_successor_shares(liquidity, config, "")
    }

    pub fn cross_section_walk_with_successor_shares(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionWalkConfig<'_>,
        successor_terms: &str,
    ) -> Result<Vec<CrossSectionFold>, String> {
        self.cross_section_walk_with_distributions(liquidity, config, successor_terms, "")
    }

    pub fn cross_section_walk_with_distributions(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionWalkConfig<'_>,
        successor_terms: &str,
        capital_returns: &str,
    ) -> Result<Vec<CrossSectionFold>, String> {
        let CrossSectionWalkConfig {
            replay,
            training_decisions,
            test_decisions,
            candidates,
            corporate,
        } = config;
        replay.decisions()?;
        for &candidate in candidates {
            candidate.configure(replay).decisions()?;
        }
        if corporate.is_none() && !successor_terms.is_empty() {
            return Err("Supply the paper account currency for successor share reports.".into());
        }
        if corporate.is_none() && !capital_returns.is_empty() {
            return Err("Supply the paper account currency for capital return reports.".into());
        }
        let corporate = corporate
            .map(|sources| CorporateReports::parse(self, sources, successor_terms, capital_returns))
            .transpose()?;
        self.walk_ranked(
            liquidity,
            replay,
            (training_decisions, test_decisions),
            candidates,
            corporate.as_ref(),
            |candidate, window| {
                self.run_cross_section(liquidity, candidate.configure(window), corporate.as_ref())
                    .map(|outcome| outcome.report)
            },
        )
    }

    pub fn cross_section_valuation_walk_forward(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionValuationWalkConfig<'_>,
    ) -> Result<Vec<CrossSectionFold<CrossSectionValuationCandidate>>, String> {
        let CrossSectionValuationWalkConfig {
            replay,
            training_decisions,
            test_decisions,
            candidates,
            financials,
            issuer_links,
            distributions,
        } = config;
        replay.decision_slots()?;
        if candidates
            .iter()
            .any(|candidate| !(1..=64).contains(&candidate.top_listings))
        {
            return Err("Use 1–64 top listings for each valuation candidate.".into());
        }
        let links = ValuationIssuerLinks::parse(self.universe, issuer_links)?;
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
        self.walk_ranked(
            liquidity,
            replay,
            (training_decisions, test_decisions),
            candidates,
            corporate.as_ref(),
            |candidate, window| {
                let window = CrossSectionConfig {
                    top_listings: candidate.top_listings,
                    ..window
                };
                self.run_valuation_ranked(
                    liquidity,
                    window,
                    corporate.as_ref(),
                    (financials, &links, candidate.metric, candidate.basis),
                    |_, _| {},
                )
            },
        )
    }

    fn walk_ranked<C: WalkCandidate>(
        &self,
        liquidity: &LiquidityTape,
        replay: CrossSectionConfig,
        (training_decisions, test_decisions): (usize, usize),
        candidates: &[C],
        corporate: Option<&CorporateReports<'_>>,
        run: impl Fn(C, CrossSectionConfig) -> Result<CrossSectionReport, String>,
    ) -> Result<Vec<CrossSectionFold<C>>, String> {
        PaperAccount::new(replay.paper).map_err(|_| "Invalid paper account settings.")?;
        if liquidity.universe_name() != self.universe.name() {
            return Err("Liquidity and price inputs must use the same universe.".into());
        }
        if !(2..=MAX_CANDIDATES).contains(&candidates.len())
            || candidates.iter().copied().collect::<BTreeSet<_>>().len() != candidates.len()
        {
            return Err("Supply 2–16 distinct ranking candidates.".into());
        }
        if !(2..=512).contains(&training_decisions) || !(2..=512).contains(&test_decisions) {
            return Err("Use 2–512 decisions in each training and test window.".into());
        }
        let first = replay.from_at;
        let last = replay.through_at.min(replay.known_at);
        let step = i64::from(replay.decision_seconds);
        let visible = if last < first {
            0
        } else {
            ((last - first) / step + 1) as usize
        };
        let Some(available) = visible.checked_sub(training_decisions + test_decisions) else {
            return Ok(Vec::new());
        };
        if available / test_decisions + 1 > MAX_FOLDS {
            return Err("Use at most 64 complete cross-sectional test windows.".into());
        }

        let window = |start, count| {
            let from = first + start as i64 * step;
            let through = from + (count as i64 - 1) * step;
            CrossSectionConfig {
                from_at: from,
                through_at: through,
                known_at: through,
                ..replay
            }
        };
        let mut folds = Vec::new();
        let mut evaluation_count = 0;
        for start in (0..=available).step_by(test_decisions) {
            let train = window(start, training_decisions);
            let test = window(start + training_decisions, test_decisions);
            let size = self.universe.report_count();
            let estimate = |query: CrossSectionConfig, decisions| -> Result<usize, String> {
                let quotes = liquidity.through(query.known_at);
                let quotes =
                    quotes.len() - quotes.partition_point(|row| row.observed_at < query.from_at);
                let actions = corporate
                    .as_ref()
                    .map(|reports| {
                        reports
                            .delistings
                            .paper_checkpoints(query.from_at, query.known_at)
                    })
                    .transpose()?
                    .map_or(0, |times| times.len());
                Ok(size * (decisions + quotes + actions))
            };
            evaluation_count += estimate(train, training_decisions)? * candidates.len()
                + estimate(test, test_decisions)?;
            if evaluation_count > MAX_EVALUATIONS {
                return Err("Cross-sectional optimization exceeds eight million membership evaluations. Use fewer windows, candidates or observations.".into());
            }
            let score = |candidate, window| {
                run(candidate, window)
                    .map(|report| CrossSectionScore::from_report(candidate, report))
            };
            let mut scores = candidates
                .iter()
                .copied()
                .map(|candidate| score(candidate, train))
                .collect::<Result<Vec<_>, String>>()?;
            scores.sort_unstable_by(|left, right| {
                C::training_equity(right)
                    .cmp(&C::training_equity(left))
                    .then_with(|| left.candidate.cmp(&right.candidate))
            });
            let test_score = scores
                .first()
                .filter(|score| C::training_equity(score).is_some())
                .map(|winner| score(winner.candidate, test))
                .transpose()?;
            folds.push(CrossSectionFold {
                training_from: train.from_at,
                training_through: train.through_at,
                test_from: test.from_at,
                test_through: test.through_at,
                training_scores: scores,
                test_score,
            });
        }
        Ok(folds)
    }
}
