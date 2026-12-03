use super::{
    CorporateReports, CrossSectionConfig, CrossSectionReport, RankingDecision, SplitReports,
};
use crate::{
    portfolio::PortfolioIncomeReports, DelistingBook, LiquidityTape, PaperAction, PriceBook,
    UniverseReturnDecision, UniverseReturnHistoryQuery,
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

#[derive(Debug)]
pub struct CrossSectionTotalReturnReport<'a> {
    pub replay: CrossSectionReport,
    pub decisions: Vec<UniverseReturnDecision<'a>>,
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
        if settlements.is_some() && sources.splits_csv.is_none() {
            return Err("Supply split reports when providing cash-in-lieu reports.".into());
        }
        config.validate_order_settings()?;
        let decisions = self.total_return_ranking_history(UniverseReturnHistoryQuery {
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
        })?;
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
        let corporate = sources
            .dividends_csv
            .map(|csv| {
                let income = PortfolioIncomeReports::from_return_dividends(self.universe, csv)?;
                let defer_unknown_withholding = sources.net || income.has_reported_withholding();
                Ok::<_, String>(CorporateReports {
                    income: Some(income),
                    capital_returns: None,
                    delistings: DelistingBook::new(self.universe.clone(), Vec::new())?,
                    successors: None,
                    currency: sources.currency,
                    defer_unknown_withholding,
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
        })
    }
}
