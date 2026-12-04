use crate::{
    actions::{SPLIT_HEADER, SPLIT_REVISIONS_HEADER},
    delisting::valid_currency,
    dividend::{GROSS_HEADER, WITHHOLDING_HEADER},
    history::valid_second,
    parse_sessions, parse_universe,
    portfolio::{parse_capital_return_reports, PortfolioIncomeReports},
    session_total_return::{
        linked_return_window, KnownReturnActions, LinkedReturnResult, ReturnActionReports,
        ReturnCashBasis,
    },
    Instrument, LinkedReturnWindow, PriceBook, PriceObservation, ScreenCutoff, Session,
    UniverseAction, UniverseChange,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

pub(crate) const MAX_ACTION_CSV_BYTES: usize = 1024 * 1024;

pub struct UniverseTotalReturnQuery<'a> {
    pub calendar_csv: &'a str,
    pub currency: &'a str,
    pub baseline_at: i64,
    pub effective_at: i64,
    pub known_at: i64,
    pub splits_csv: Option<&'a str>,
    pub dividends_csv: Option<&'a str>,
}

pub struct UniverseReturnHistoryQuery<'a> {
    pub calendar_csv: &'a str,
    pub currency: &'a str,
    pub from_at: i64,
    pub through_at: i64,
    pub known_at: i64,
    pub splits_csv: Option<&'a str>,
    pub dividends_csv: Option<&'a str>,
    pub lookback_sessions: usize,
    pub top_listings: usize,
    pub net: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub struct UniverseReturnDecision<'a> {
    pub baseline_at: i64,
    pub at: i64,
    pub ranked: usize,
    pub unranked: usize,
    pub selected: Vec<UniverseTotalReturnRow<'a>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UniverseTotalReturnStatus {
    Complete,
    MissingBaseline,
    MissingTarget,
    MissingInterior,
    CurrencyMismatch,
    MissingWithholding,
}

impl UniverseTotalReturnStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::MissingBaseline => "missing-baseline",
            Self::MissingTarget => "missing-target",
            Self::MissingInterior => "missing-interior",
            Self::CurrencyMismatch => "currency-mismatch",
            Self::MissingWithholding => "missing-withholding",
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct UniverseTotalReturnRow<'a> {
    pub listing: &'a UniverseChange,
    pub baseline: Option<PriceObservation>,
    pub current: Option<PriceObservation>,
    pub missing_close_at: Option<i64>,
    /// When the latest known report withdrew the close identified by `missing_close_at`.
    pub missing_close_withdrawn_at: Option<i64>,
    /// First close that requires a dividend with unreported withholding in a net ranking.
    pub missing_withholding_at: Option<i64>,
    pub rank: Option<usize>,
    pub window: Option<LinkedReturnWindow>,
    pub status: UniverseTotalReturnStatus,
}

#[derive(Debug, Eq, PartialEq)]
pub struct UniverseTotalReturnComparisonLeg<'a> {
    pub membership: Option<&'a UniverseChange>,
    pub ranking: Option<UniverseTotalReturnRow<'a>>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct UniverseTotalReturnComparisonRow<'a> {
    pub listing: &'a UniverseChange,
    pub before: UniverseTotalReturnComparisonLeg<'a>,
    pub after: UniverseTotalReturnComparisonLeg<'a>,
    /// Positive means the listing gained places.
    pub rank_move: Option<i64>,
    /// After minus before in millionths of a percentage point.
    pub return_change: Option<i128>,
}

impl<'a> PriceBook<'a> {
    /// Compare independently evaluated linked gross rankings on a shared baseline.
    pub fn compare_total_return_ranks(
        &self,
        before: UniverseTotalReturnQuery<'_>,
        after: ScreenCutoff,
    ) -> Result<Vec<UniverseTotalReturnComparisonRow<'a>>, String> {
        self.compare_linked_ranks(before, after, ReturnCashBasis::Gross)
    }

    /// Compare linked rankings after reported dividend withholding.
    pub fn compare_net_total_return_ranks(
        &self,
        before: UniverseTotalReturnQuery<'_>,
        after: ScreenCutoff,
    ) -> Result<Vec<UniverseTotalReturnComparisonRow<'a>>, String> {
        self.compare_linked_ranks(before, after, ReturnCashBasis::ReportedNet)
    }

    fn compare_linked_ranks(
        &self,
        before: UniverseTotalReturnQuery<'_>,
        after: ScreenCutoff,
        basis: ReturnCashBasis,
    ) -> Result<Vec<UniverseTotalReturnComparisonRow<'a>>, String> {
        let states = |effective_at, known_at| {
            self.universe
                .as_of(effective_at, known_at)
                .into_iter()
                .map(|report| (report.listing_id.as_str(), report))
                .collect::<BTreeMap<_, _>>()
        };
        let before_states = states(before.effective_at, before.known_at);
        let after_states = states(after.effective_at, after.known_at);
        let after_query = UniverseTotalReturnQuery {
            effective_at: after.effective_at,
            known_at: after.known_at,
            ..before
        };
        let mut joined = BTreeMap::new();
        for row in self.rank_total_returns(before, basis)? {
            let id = row.listing.listing_id.as_str();
            joined.entry(id).or_insert((None, None)).0 = Some(row);
        }
        for row in self.rank_total_returns(after_query, basis)? {
            let id = row.listing.listing_id.as_str();
            joined.entry(id).or_insert((None, None)).1 = Some(row);
        }
        joined
            .into_iter()
            .map(|(id, (before, after))| {
                let listing = after
                    .as_ref()
                    .or(before.as_ref())
                    .expect("a comparison row is active at one or both cutoffs")
                    .listing;
                let rank_move = before
                    .as_ref()
                    .and_then(|row| row.rank)
                    .zip(after.as_ref().and_then(|row| row.rank))
                    .map(|(from, to)| from as i64 - to as i64);
                let return_change = before
                    .as_ref()
                    .and_then(|row| row.window.as_ref())
                    .zip(after.as_ref().and_then(|row| row.window.as_ref()))
                    .map(|(from, to)| {
                        to.percent
                            .checked_sub(from.percent)
                            .ok_or("Linked return change exceeds the supported precision.")
                    })
                    .transpose()?;
                Ok(UniverseTotalReturnComparisonRow {
                    listing,
                    rank_move,
                    return_change,
                    before: UniverseTotalReturnComparisonLeg {
                        membership: before_states.get(id).copied(),
                        ranking: before,
                    },
                    after: UniverseTotalReturnComparisonLeg {
                        membership: after_states.get(id).copied(),
                        ranking: after,
                    },
                })
            })
            .collect()
    }

    /// Rank members effective at the target by their linked window of exact scheduled closes.
    pub fn total_return_screen(
        &self,
        query: UniverseTotalReturnQuery<'_>,
    ) -> Result<Vec<UniverseTotalReturnRow<'a>>, String> {
        self.rank_total_returns(query, ReturnCashBasis::Gross)
    }

    /// Rank effective members with capital returns visible at the supplied knowledge cutoff.
    pub fn gross_total_return_screen_with_capital_returns(
        &self,
        query: UniverseTotalReturnQuery<'_>,
        capital_returns_csv: &str,
    ) -> Result<Vec<UniverseTotalReturnRow<'a>>, String> {
        self.rank_total_returns_with_capital_reports(
            query,
            ReturnCashBasis::Gross,
            Some(capital_returns_csv),
        )
    }

    /// Rank effective members by supplied cash dividends after reported withholding.
    pub fn net_total_return_screen(
        &self,
        query: UniverseTotalReturnQuery<'_>,
    ) -> Result<Vec<UniverseTotalReturnRow<'a>>, String> {
        self.rank_total_returns(query, ReturnCashBasis::ReportedNet)
    }

    pub(crate) fn rank_total_returns(
        &self,
        query: UniverseTotalReturnQuery<'_>,
        basis: ReturnCashBasis,
    ) -> Result<Vec<UniverseTotalReturnRow<'a>>, String> {
        self.rank_total_returns_with_capital_reports(query, basis, None)
    }

    fn rank_total_returns_with_capital_reports(
        &self,
        query: UniverseTotalReturnQuery<'_>,
        basis: ReturnCashBasis,
        capital_returns_csv: Option<&str>,
    ) -> Result<Vec<UniverseTotalReturnRow<'a>>, String> {
        let UniverseTotalReturnQuery {
            calendar_csv,
            currency,
            baseline_at,
            effective_at,
            known_at,
            splits_csv,
            dividends_csv,
        } = query;
        if !valid_currency(currency)
            || ![baseline_at, effective_at, known_at]
                .into_iter()
                .all(valid_second)
        {
            return Err(
                "Use a three-letter uppercase quote currency and exact UTC cutoffs.".into(),
            );
        }
        if baseline_at > effective_at {
            return Err("Baseline time must be at or before effective time.".into());
        }
        let calendar = parse_sessions(calendar_csv)?;
        let scheduled = |at| calendar.binary_search_by_key(&at, |session| session.close);
        let first =
            scheduled(baseline_at).map_err(|_| "Choose a baseline at an exact session close.")?;
        let last = scheduled(effective_at)
            .map_err(|_| "Choose an effective time at an exact session close.")?;
        let sessions = &calendar[first..=last];
        let capital_returns = capital_returns_csv
            .map(|csv| parse_capital_return_reports(self.universe, csv))
            .transpose()?;
        let reports =
            self.prepare_return_actions(splits_csv, dividends_csv, capital_returns.as_ref())?;
        self.rank_return_window(sessions, currency, known_at, basis, &reports)
    }

    /// Record each signal with the decision close as its knowledge cutoff.
    pub fn total_return_ranking_history(
        &self,
        query: UniverseReturnHistoryQuery<'_>,
    ) -> Result<Vec<UniverseReturnDecision<'a>>, String> {
        self.ranking_history_with_capital_reports(query, None)
    }

    /// Reinvest reported capital returns in gross historical ranking windows.
    pub fn gross_ranking_history_with_capital_returns(
        &self,
        query: UniverseReturnHistoryQuery<'_>,
        capital_returns_csv: &str,
    ) -> Result<Vec<UniverseReturnDecision<'a>>, String> {
        let reports = parse_capital_return_reports(self.universe, capital_returns_csv)?;
        self.ranking_history_with_capital_reports(query, Some(&reports))
    }

    pub(crate) fn ranking_history_with_capital_reports(
        &self,
        query: UniverseReturnHistoryQuery<'_>,
        capital_returns: Option<&PortfolioIncomeReports>,
    ) -> Result<Vec<UniverseReturnDecision<'a>>, String> {
        if query.net && capital_returns.is_some() {
            return Err("Use gross return rankings with the capital-return amount reports.".into());
        }
        if !valid_currency(query.currency)
            || ![query.from_at, query.through_at, query.known_at]
                .into_iter()
                .all(valid_second)
            || query.from_at > query.through_at
        {
            return Err("Use a three-letter uppercase quote currency and ordered exact UTC decision cutoffs.".into());
        }
        if !(1..=252).contains(&query.lookback_sessions) || !(1..=64).contains(&query.top_listings)
        {
            return Err("Use 1–252 lookback sessions and 1–64 top listings.".into());
        }
        let calendar = parse_sessions(query.calendar_csv)?;
        let scheduled = |at| calendar.binary_search_by_key(&at, |session| session.close);
        let first = scheduled(query.from_at)
            .map_err(|_| "Choose the first decision at an exact session close.")?;
        let last = scheduled(query.through_at)
            .map_err(|_| "Choose the last decision at an exact session close.")?;
        if first < query.lookback_sessions || last - first >= 512 {
            return Err("Supply enough preceding sessions and use at most 512 decisions.".into());
        }
        let visible_end = calendar
            .partition_point(|session| session.close <= query.known_at)
            .min(last + 1);
        let count = visible_end.saturating_sub(first);
        if count * (query.lookback_sessions + 1) * self.universe.report_count() > 8_000_000 {
            return Err(
                "Ranking history exceeds eight million membership and session evaluations.".into(),
            );
        }
        let reports =
            self.prepare_return_actions(query.splits_csv, query.dividends_csv, capital_returns)?;
        let basis = if query.net {
            ReturnCashBasis::ReportedNet
        } else {
            ReturnCashBasis::Gross
        };
        (first..visible_end)
            .map(|index| {
                let sessions = &calendar[index - query.lookback_sessions..=index];
                let at = sessions.last().expect("available decision").close;
                let mut rows =
                    self.rank_return_window(sessions, query.currency, at, basis, &reports)?;
                let ranked = rows.iter().take_while(|row| row.rank.is_some()).count();
                let unranked = rows.len() - ranked;
                rows.truncate(ranked.min(query.top_listings));
                Ok(UniverseReturnDecision {
                    baseline_at: sessions[0].close,
                    at,
                    ranked,
                    unranked,
                    selected: rows,
                })
            })
            .collect()
    }

    fn prepare_return_actions<'s>(
        &self,
        splits_csv: Option<&'s str>,
        dividends_csv: Option<&'s str>,
        capital_returns: Option<&'s PortfolioIncomeReports>,
    ) -> Result<BTreeMap<&'s str, ReturnActionReports>, String> {
        let instruments = self.universe.listing_instruments();
        let split_groups = reports_by_listing(
            splits_csv,
            &instruments,
            [SPLIT_HEADER, SPLIT_REVISIONS_HEADER],
            "split",
        )?;
        let dividend_groups = reports_by_listing(
            dividends_csv,
            &instruments,
            [GROSS_HEADER, WITHHOLDING_HEADER],
            "dividend",
        )?;
        let capital_groups: BTreeMap<_, _> = capital_returns
            .into_iter()
            .flat_map(PortfolioIncomeReports::dividend_books)
            .collect();
        split_groups
            .keys()
            .chain(dividend_groups.keys())
            .chain(capital_groups.keys())
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|id| {
                let splits = split_groups.get(id).map(String::as_str);
                let dividends = dividend_groups.get(id).map(String::as_str);
                ReturnActionReports::parse(instruments[id], splits, dividends)
                    .map(|reports| {
                        (
                            id,
                            reports.with_capital_returns(capital_groups.get(id).copied()),
                        )
                    })
                    .map_err(|message| format!("Listing {id}: {message}"))
            })
            .collect()
    }

    fn rank_return_window(
        &self,
        sessions: &[Session],
        currency: &str,
        known_at: i64,
        basis: ReturnCashBasis,
        reports: &BTreeMap<&str, ReturnActionReports>,
    ) -> Result<Vec<UniverseTotalReturnRow<'a>>, String> {
        let baseline_at = sessions[0].close;
        let effective_at = sessions.last().expect("nonempty return window").close;
        let empty = KnownReturnActions::default();
        let mut rows = Vec::new();
        for listing in self.universe.as_of(effective_at, known_at) {
            if listing.action != UniverseAction::Add {
                continue;
            }
            let id = listing.listing_id.as_str();
            let price = |at| self.exact_close(id, at, known_at);
            let baseline = price(baseline_at);
            let current = price(effective_at);
            let mut row = UniverseTotalReturnRow {
                listing,
                baseline,
                current,
                missing_close_at: None,
                missing_close_withdrawn_at: None,
                missing_withholding_at: None,
                rank: None,
                window: None,
                status: UniverseTotalReturnStatus::Complete,
            };
            if baseline.is_none() {
                row.status = UniverseTotalReturnStatus::MissingBaseline;
                row.missing_close_at = Some(baseline_at);
            } else if current.is_none() {
                row.status = UniverseTotalReturnStatus::MissingTarget;
                row.missing_close_at = Some(effective_at);
            } else {
                let closes = sessions
                    .iter()
                    .map(|session| {
                        price(session.close)
                            .map(|close| close.ticks)
                            .ok_or(session.close)
                    })
                    .collect::<Result<Vec<_>, _>>();
                match closes {
                    Err(at) => {
                        row.status = UniverseTotalReturnStatus::MissingInterior;
                        row.missing_close_at = Some(at);
                    }
                    Ok(closes) => {
                        let visible = reports
                            .get(id)
                            .map(|reports| reports.known(known_at, basis));
                        match linked_return_window(
                            sessions,
                            &closes,
                            currency,
                            known_at,
                            visible.as_ref().unwrap_or(&empty),
                        )
                        .map_err(|message| format!("Listing {id}: {message}"))?
                        {
                            LinkedReturnResult::Complete(window) => row.window = Some(window),
                            LinkedReturnResult::CurrencyMismatch => {
                                row.status = UniverseTotalReturnStatus::CurrencyMismatch;
                            }
                            LinkedReturnResult::MissingWithholding(at) => {
                                row.status = UniverseTotalReturnStatus::MissingWithholding;
                                row.missing_withholding_at = Some(at);
                            }
                        }
                    }
                }
            }
            row.missing_close_withdrawn_at = row
                .missing_close_at
                .and_then(|at| self.close_evidence(id, at, known_at).1);
            rows.push(row);
        }
        let index =
            |row: &UniverseTotalReturnRow<'_>| row.window.as_ref().map(|window| window.index);
        rows.sort_unstable_by(|left, right| {
            index(right)
                .cmp(&index(left))
                .then_with(|| left.listing.listing_id.cmp(&right.listing.listing_id))
        });
        let mut previous = None;
        let mut rank = 0;
        for (position, row) in rows.iter_mut().enumerate() {
            let Some(value) = index(row) else { break };
            if previous != Some(value) {
                rank = position + 1;
            }
            row.rank = Some(rank);
            previous = Some(value);
        }
        Ok(rows)
    }
}

pub(crate) fn screen_sources<'a>(
    csvs: &'a str,
    [membership_bytes, price_bytes, calendar_bytes, split_bytes]: [usize; 4],
    [baseline_at, effective_at, known_at]: [i64; 3],
    currency: &'a str,
) -> Result<(&'a str, &'a str, UniverseTotalReturnQuery<'a>), String> {
    let (membership, csvs) = csvs
        .split_at_checked(membership_bytes)
        .ok_or("Invalid membership CSV boundary.")?;
    let (prices, csvs) = csvs
        .split_at_checked(price_bytes)
        .ok_or("Invalid price CSV boundary.")?;
    let (calendar_csv, csvs) = csvs
        .split_at_checked(calendar_bytes)
        .ok_or("Invalid calendar CSV boundary.")?;
    let (splits, dividends) = csvs
        .split_at_checked(split_bytes)
        .ok_or("Invalid split CSV boundary.")?;
    Ok((
        membership,
        prices,
        UniverseTotalReturnQuery {
            calendar_csv,
            currency,
            baseline_at,
            effective_at,
            known_at,
            splits_csv: (!splits.is_empty()).then_some(splits),
            dividends_csv: (!dividends.is_empty()).then_some(dividends),
        },
    ))
}

pub(crate) fn screen_report(
    csvs: &str,
    sizes: [usize; 4],
    times: [i64; 3],
    currency: &str,
    basis: ReturnCashBasis,
    capital_returns: Option<&str>,
) -> Result<(String, String), String> {
    let (membership, prices, query) = screen_sources(csvs, sizes, times, currency)?;
    let universe = parse_universe(membership)?;
    let prices = PriceBook::parse(&universe, prices)?;
    let mut output = String::new();
    for row in prices.rank_total_returns_with_capital_reports(query, basis, capital_returns)? {
        append_rank_row(&mut output, &row, basis);
    }
    Ok((universe.name().to_string(), output))
}

pub(crate) fn comparison_report(
    csvs: &str,
    sizes: [usize; 4],
    times: [i64; 3],
    after: ScreenCutoff,
    currency: &str,
    basis: ReturnCashBasis,
) -> Result<(String, String), String> {
    let (membership, prices, query) = screen_sources(csvs, sizes, times, currency)?;
    let universe = parse_universe(membership)?;
    let prices = PriceBook::parse(&universe, prices)?;
    let mut output = String::new();
    for row in prices.compare_linked_ranks(query, after, basis)? {
        write!(
            output,
            "R\t{}\t{}\t",
            row.listing.listing_id, row.listing.instrument
        )
        .unwrap();
        if let Some(value) = row.rank_move {
            write!(output, "{value}").unwrap();
        }
        output.push('\t');
        if let Some(value) = row.return_change {
            write!(output, "{value}").unwrap();
        }
        output.push('\n');
        for leg in [row.before, row.after] {
            crate::screen::append_membership_evidence(&mut output, leg.membership);
            if let Some(ranking) = leg.ranking {
                output.push('\t');
                append_rank_row(&mut output, &ranking, basis);
            } else {
                output.push('\n');
            }
        }
    }
    Ok((universe.name().to_string(), output))
}

pub(crate) fn append_rank_row(
    output: &mut String,
    row: &UniverseTotalReturnRow<'_>,
    basis: ReturnCashBasis,
) {
    write_rank_fields(output, row);
    if matches!(basis, ReturnCashBasis::ReportedNet) {
        output.push('\t');
        if let Some(at) = row.missing_withholding_at {
            write!(output, "{at}").unwrap();
        }
    }
    crate::screen::append_withdrawal_times(output, &[row.missing_close_withdrawn_at]);
    let capital_evidence = row.window.as_ref().and_then(|window| {
        window
            .capital_return_report_at
            .map(|at| (window.capital_return_count, at))
    });
    if let Some((count, at)) = capital_evidence {
        write!(output, "\tK,{count},{at}").unwrap();
    }
    output.push('\n');
}

fn write_rank_fields(output: &mut String, row: &UniverseTotalReturnRow<'_>) {
    let listing = row.listing;
    write!(
        output,
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        listing.listing_id,
        listing.instrument,
        listing.change_id,
        listing.effective_at,
        listing.observed_at,
        row.rank.map(|rank| rank.to_string()).unwrap_or_default(),
        row.status.as_str(),
        row.missing_close_at
            .map(|at| at.to_string())
            .unwrap_or_default(),
    )
    .unwrap();
    for price in [row.baseline, row.current] {
        output.push('\t');
        if let Some(price) = price {
            write!(output, "{},{}", price.ticks, price.observed_at).unwrap();
        }
    }
    if let Some(window) = &row.window {
        write!(
            output,
            "\t{}\t{}\t{}\t{}\t{}\t{}",
            window.index,
            window.percent,
            window.split_count,
            window.dividend_count,
            window
                .split_report_at
                .map(|at| at.to_string())
                .unwrap_or_default(),
            window
                .dividend_report_at
                .map(|at| at.to_string())
                .unwrap_or_default()
        )
        .unwrap();
    } else {
        output.push_str("\t\t\t\t\t\t");
    }
}

pub(crate) fn reports_by_listing<'a>(
    csv: Option<&'a str>,
    instruments: &BTreeMap<&str, &Instrument>,
    headers: [&str; 2],
    kind: &str,
) -> Result<BTreeMap<&'a str, String>, String> {
    let mut groups = BTreeMap::new();
    let Some(csv) = csv else { return Ok(groups) };
    if csv.len() > MAX_ACTION_CSV_BYTES {
        return Err(format!("Universe {kind} CSV exceeds 1 MiB."));
    }
    let mut lines = csv
        .trim_start_matches('\u{feff}')
        .lines()
        .enumerate()
        .filter(|(_, row)| !row.trim().is_empty());
    let header = lines.next().and_then(|(_, row)| row.trim().strip_prefix("listing_id,"))
        .filter(|header| headers.contains(header))
        .ok_or_else(|| format!("Start the universe {kind} CSV with listing_id, followed by the standard report header."))?;
    for (line, row) in lines {
        let (id, values) = row.split_once(',').ok_or_else(|| {
            format!(
                "Universe {kind} line {} needs a listing ID and report.",
                line + 1
            )
        })?;
        let id = id.trim();
        if !instruments.contains_key(id) {
            return Err(format!(
                "Universe {kind} line {} has an unknown listing ID.",
                line + 1
            ));
        }
        let group = groups.entry(id).or_insert_with(|| format!("{header}\n"));
        group.push_str(values);
        group.push('\n');
    }
    Ok(groups)
}
