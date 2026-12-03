use crate::{
    actions::{SPLIT_HEADER, SPLIT_REVISIONS_HEADER},
    delisting::valid_currency,
    dividend::{GROSS_HEADER, WITHHOLDING_HEADER},
    history::valid_second,
    parse_sessions, parse_universe,
    session_total_return::{
        linked_return_window, KnownReturnActions, LinkedReturnResult, ReturnCashBasis,
    },
    Instrument, LinkedReturnWindow, PriceBook, PriceObservation, ScreenCutoff, UniverseAction,
    UniverseChange,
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
        let reports = split_groups
            .keys()
            .chain(dividend_groups.keys())
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|id| {
                let splits = split_groups.get(id).map(String::as_str);
                let dividends = dividend_groups.get(id).map(String::as_str);
                KnownReturnActions::parse(instruments[id], splits, dividends, known_at, basis)
                    .map(|reports| (id, reports))
                    .map_err(|message| format!("Listing {id}: {message}"))
            })
            .collect::<Result<BTreeMap<_, _>, _>>()?;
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
                        match linked_return_window(
                            sessions,
                            &closes,
                            currency,
                            known_at,
                            reports.get(id).unwrap_or(&empty),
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
) -> Result<(String, String), String> {
    let (membership, prices, query) = screen_sources(csvs, sizes, times, currency)?;
    let universe = parse_universe(membership)?;
    let prices = PriceBook::parse(&universe, prices)?;
    let mut output = String::new();
    for row in prices.rank_total_returns(query, basis)? {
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

fn reports_by_listing<'a>(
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
