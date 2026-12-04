use super::{
    CorporateReports, CrossSectionConfig, CrossSectionReport, CrossSectionSuccessorPosting,
    RankingDecision, SplitReports,
};
use crate::{
    parse_delistings,
    portfolio::{parse_capital_return_reports, parse_successor_terms, PortfolioIncomeReports},
    DelistingBook, LiquidityTape, PaperAction, PriceBook, UniverseReturnDecision,
    UniverseReturnHistoryQuery,
};

#[derive(Clone, Copy)]
pub struct CrossSectionTotalReturnSources<'a> {
    pub calendar_csv: &'a str,
    pub currency: &'a str,
    pub splits_csv: Option<&'a str>,
    pub dividends_csv: Option<&'a str>,
    pub lookback_sessions: usize,
    pub net: bool,
}

#[derive(Clone, Copy, Default)]
pub struct CrossSectionTotalReturnActions<'a> {
    pub settlements_csv: Option<&'a str>,
    pub delistings_csv: Option<&'a str>,
    pub successor_shares_csv: Option<&'a str>,
}

#[derive(Debug)]
pub struct CrossSectionTotalReturnReport<'a> {
    pub replay: CrossSectionReport,
    pub decisions: Vec<UniverseReturnDecision<'a>>,
    pub successor_deliveries: Vec<CrossSectionSuccessorPosting>,
}

impl<'a> PriceBook<'a> {
    /// Rank linked session returns, then execute against later raw liquidity.
    pub fn cross_section_total_return_replay(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        sources: CrossSectionTotalReturnSources<'_>,
    ) -> Result<CrossSectionTotalReturnReport<'a>, String> {
        self.cross_section_total_return_with_settlements(liquidity, config, sources, None)
    }

    pub fn cross_section_total_return_with_settlements(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        sources: CrossSectionTotalReturnSources<'_>,
        settlements: Option<&str>,
    ) -> Result<CrossSectionTotalReturnReport<'a>, String> {
        self.cross_section_total_return_with_delistings(
            liquidity,
            config,
            sources,
            settlements,
            None,
        )
    }

    /// Apply dated cash delisting terms to the paper ledger alongside optional split settlements.
    pub fn cross_section_total_return_with_delistings(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        sources: CrossSectionTotalReturnSources<'_>,
        settlements: Option<&str>,
        delistings: Option<&str>,
    ) -> Result<CrossSectionTotalReturnReport<'a>, String> {
        self.cross_section_total_return_with_distributions(
            liquidity,
            config,
            sources,
            CrossSectionTotalReturnActions {
                settlements_csv: settlements,
                delistings_csv: delistings,
                successor_shares_csv: None,
            },
        )
    }

    /// Replay distributions with cash and share terms known at each observation cutoff.
    pub fn cross_section_total_return_with_distributions(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        sources: CrossSectionTotalReturnSources<'_>,
        actions: CrossSectionTotalReturnActions<'_>,
    ) -> Result<CrossSectionTotalReturnReport<'a>, String> {
        self.cross_section_total_return_with_capital_returns(
            liquidity, config, sources, actions, None,
        )
    }

    /// Include gross capital-return distributions in the paper account.
    pub fn cross_section_total_return_with_capital_returns(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        sources: CrossSectionTotalReturnSources<'_>,
        actions: CrossSectionTotalReturnActions<'_>,
        capital_returns: Option<&str>,
    ) -> Result<CrossSectionTotalReturnReport<'a>, String> {
        self.cross_section_total_return_with_rank_inputs(
            liquidity,
            config,
            sources,
            actions,
            capital_returns,
            false,
        )
    }

    /// Reinvest capital returns in the ranking signal and replay payments in the paper ledger.
    pub fn cross_section_gross_rank_with_capital_returns(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        sources: CrossSectionTotalReturnSources<'_>,
        actions: CrossSectionTotalReturnActions<'_>,
        capital_returns: &str,
    ) -> Result<CrossSectionTotalReturnReport<'a>, String> {
        self.cross_section_total_return_with_rank_inputs(
            liquidity,
            config,
            sources,
            actions,
            Some(capital_returns),
            true,
        )
    }

    fn cross_section_total_return_with_rank_inputs(
        &self,
        liquidity: &LiquidityTape,
        config: CrossSectionConfig,
        sources: CrossSectionTotalReturnSources<'_>,
        actions: CrossSectionTotalReturnActions<'_>,
        capital_returns: Option<&str>,
        rank_capital_returns: bool,
    ) -> Result<CrossSectionTotalReturnReport<'a>, String> {
        let CrossSectionTotalReturnActions {
            settlements_csv: settlements,
            delistings_csv: delistings,
            successor_shares_csv: successors,
        } = actions;
        if settlements.is_some() && sources.splits_csv.is_none() {
            return Err("Supply split reports when providing cash-in-lieu reports.".into());
        }
        config.validate_order_settings()?;
        let capital_returns = capital_returns
            .map(|csv| parse_capital_return_reports(self.universe, csv))
            .transpose()?;
        let rank_returns = capital_returns.as_ref().filter(|_| rank_capital_returns);
        let decisions = self.ranking_history_with_capital_reports(
            UniverseReturnHistoryQuery {
                calendar_csv: sources.calendar_csv,
                currency: sources.currency,
                from_at: config.from_at,
                through_at: config.through_at,
                known_at: config.known_at,
                splits_csv: sources.splits_csv,
                dividends_csv: sources.dividends_csv,
                lookback_sessions: sources.lookback_sessions,
                top_listings: config.top_listings,
                net: sources.net,
            },
            rank_returns,
        )?;
        let splits = sources
            .splits_csv
            .map(|csv| {
                let reports = SplitReports::parse(self, csv)?;
                match settlements {
                    Some(csv) => reports.with_settlements(sources.currency, csv),
                    None => Ok(reports),
                }
            })
            .transpose()?;
        let corporate = (sources.dividends_csv.is_some()
            || delistings.is_some()
            || successors.is_some()
            || capital_returns.is_some())
        .then(|| {
            let income = sources
                .dividends_csv
                .map(|csv| PortfolioIncomeReports::from_return_dividends(self.universe, csv))
                .transpose()?;
            let defer_unknown_withholding = sources.net
                || income
                    .as_ref()
                    .is_some_and(PortfolioIncomeReports::has_reported_withholding);
            let delistings = match delistings {
                Some(csv) => parse_delistings(self.universe.clone(), csv)?,
                None => DelistingBook::new(self.universe.clone(), Vec::new())?,
            };
            Ok::<_, String>(CorporateReports {
                income,
                capital_returns,
                delistings,
                successors: successors
                    .map(|csv| parse_successor_terms(self.universe, csv))
                    .transpose()?,
                currency: sources.currency,
                defer_unknown_withholding,
                journal_successors: successors.is_some(),
            })
        })
        .transpose()?;
        let mut ranks = decisions.iter();
        let outcome = self.run_ranked_cross_section(
            liquidity,
            config,
            corporate.as_ref(),
            splits.as_ref(),
            decisions.iter().map(|decision| decision.at),
            |at| {
                let decision = ranks.next().expect("available scheduled ranking");
                Ok(RankingDecision {
                    at,
                    eligible_count: decision.ranked,
                    missing_count: decision.unranked,
                    selected: decision
                        .selected
                        .iter()
                        .map(|row| row.listing.listing_id.clone())
                        .collect(),
                })
            },
        )?;
        for row in &outcome.report.events {
            if let PaperAction::Split {
                effective_at,
                source_id,
                ..
            }
            | PaperAction::LateSplit {
                effective_at,
                source_id,
                ..
            }
            | PaperAction::MoveSplit {
                effective_at,
                source_id,
                ..
            } = &row.event.action
            {
                if decisions
                    .binary_search_by_key(effective_at, |decision| decision.at)
                    .is_ok()
                {
                    return Err(format!("Listing {}: split {source_id} falls exactly at a scheduled decision close. Supply a close calendar and raw evidence on the same side of the split boundary.", row.listing_id));
                }
            }
        }
        Ok(CrossSectionTotalReturnReport {
            replay: outcome.report,
            decisions,
            successor_deliveries: outcome.successor_deliveries,
        })
    }
}
