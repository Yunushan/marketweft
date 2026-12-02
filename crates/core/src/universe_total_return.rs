use crate::{
    actions::{SPLIT_HEADER, SPLIT_REVISIONS_HEADER},
    delisting::valid_currency,
    dividend::{GROSS_HEADER, WITHHOLDING_HEADER},
    history::valid_second,
    parse_sessions,
    session_total_return::{linked_return_window, KnownReturnActions},
    Instrument, LinkedReturnWindow, PriceBook, PriceObservation, UniverseAction, UniverseChange,
};
use std::collections::{BTreeMap, BTreeSet};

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
}

impl UniverseTotalReturnStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::MissingBaseline => "missing-baseline",
            Self::MissingTarget => "missing-target",
            Self::MissingInterior => "missing-interior",
            Self::CurrencyMismatch => "currency-mismatch",
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct UniverseTotalReturnRow<'a> {
    pub listing: &'a UniverseChange,
    pub baseline: Option<PriceObservation>,
    pub current: Option<PriceObservation>,
    pub missing_close_at: Option<i64>,
    pub rank: Option<usize>,
    pub window: Option<LinkedReturnWindow>,
    pub status: UniverseTotalReturnStatus,
}

impl<'a> PriceBook<'a> {
    /// Rank members effective at the target by their linked window of exact scheduled closes.
    pub fn total_return_screen(
        &self,
        query: UniverseTotalReturnQuery<'_>,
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
                KnownReturnActions::parse(instruments[id], splits, dividends, known_at)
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
                        row.window = linked_return_window(
                            sessions,
                            &closes,
                            currency,
                            known_at,
                            reports.get(id).unwrap_or(&empty),
                        )
                        .map_err(|message| format!("Listing {id}: {message}"))?;
                        if row.window.is_none() {
                            row.status = UniverseTotalReturnStatus::CurrencyMismatch;
                        }
                    }
                }
            }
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

fn reports_by_listing<'a>(
    csv: Option<&'a str>,
    instruments: &BTreeMap<&str, &Instrument>,
    headers: [&str; 2],
    kind: &str,
) -> Result<BTreeMap<&'a str, String>, String> {
    let mut groups = BTreeMap::new();
    let Some(csv) = csv else { return Ok(groups) };
    if csv.len() > 1024 * 1024 {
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
