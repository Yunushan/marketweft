use crate::{
    history::{decimal, exact_utc, valid_second},
    UniverseAction, UniverseBook, UniverseChange,
};
use std::{cmp::Ordering, collections::BTreeMap};

#[path = "relative.rs"]
mod relative;
pub use relative::{RelativeLegPoint, RelativePoint};
#[path = "portfolio_allocation.rs"]
mod portfolio_allocation;
pub use portfolio_allocation::{
    HistoricalAllocation, PortfolioAllocationListing, PortfolioAllocationReport,
    PortfolioAllocationSample,
};
#[path = "portfolio_scenarios.rs"]
mod portfolio_scenarios;
pub use portfolio_scenarios::{
    PortfolioScenarioConfig, PortfolioScenarioPath, PortfolioScenarioReport, ScenarioAllocation,
    ScenarioCoverage,
};
#[path = "listing_risk.rs"]
mod listing_risk;
pub use listing_risk::{
    ListingDownsideRiskPoint, ListingRiskPoint, ListingRiskQuery, PortfolioVarianceAllocation,
    PortfolioVarianceQuery, PortfolioVarianceReport, PortfolioVarianceSample,
};

const MAX_PRICE_ROWS: usize = 20_000;
pub(crate) const MAX_PRICE_BYTES: usize = 2 * 1024 * 1024;
const MAX_BREADTH_POINTS: i64 = 1_000;
const CLOSE_HEADER: &str = "universe,listing_id,price_at,observed_at,close";
const CLOSE_ACTION_HEADER: &str = "universe,listing_id,price_at,observed_at,action,close";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PriceObservation {
    pub observed_at: i64,
    pub ticks: i64,
}

/// Close prices indexed by immutable listing identity, price time and observation time.
#[derive(Clone, Debug)]
pub struct PriceBook<'a> {
    pub(crate) universe: &'a UniverseBook,
    prices: BTreeMap<String, BTreeMap<i64, CloseRevisions>>,
}

// A report without ticks withdraws the close at its exact price time.
type CloseRevisions = BTreeMap<i64, Option<i64>>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenRow<'a> {
    pub listing: &'a UniverseChange,
    pub baseline: Option<PriceObservation>,
    pub current: Option<PriceObservation>,
    pub baseline_withdrawn_at: Option<i64>,
    pub current_withdrawn_at: Option<i64>,
    pub rank: Option<usize>,
    /// Price return in 0.0001 percentage-point units. Ranking uses the exact ratio.
    pub return_units: Option<i128>,
}

/// Include the optional trailing timestamp fields only when a close was withdrawn.
pub(crate) fn append_withdrawal_times(output: &mut String, times: &[Option<i64>]) {
    use std::fmt::Write;
    if times.iter().any(Option::is_some) {
        for second in times {
            output.push('\t');
            if let Some(second) = second {
                write!(output, "{second}").unwrap();
            }
        }
    }
}

/// Exact close direction among active listings in a point-in-time screen.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MarketBreadth {
    pub advancing: usize,
    pub declining: usize,
    pub unchanged: usize,
    pub missing: usize,
}

impl MarketBreadth {
    pub fn from_screen(rows: &[ScreenRow<'_>]) -> Self {
        let mut breadth = Self::default();
        for row in rows {
            breadth.record_pair(row.baseline, row.current);
        }
        breadth
    }

    pub(crate) fn record_pair(
        &mut self,
        baseline: Option<PriceObservation>,
        current: Option<PriceObservation>,
    ) {
        self.record_direction(
            baseline
                .zip(current)
                .map(|(base, close)| close.ticks.cmp(&base.ticks)),
        );
    }

    pub(crate) fn record_direction(&mut self, direction: Option<Ordering>) {
        match direction {
            Some(Ordering::Greater) => self.advancing += 1,
            Some(Ordering::Less) => self.declining += 1,
            Some(Ordering::Equal) => self.unchanged += 1,
            None => self.missing += 1,
        }
    }

    /// A complete comparison is needed to distinguish a balanced zero from missing evidence.
    pub fn net_advances(self) -> Option<i64> {
        if self.advancing == 0 && self.declining == 0 && self.unchanged == 0 {
            return None;
        }
        Some(self.advancing as i64 - self.declining as i64)
    }
}

pub(crate) fn write_market_breadth(output: &mut String, rows: &[ScreenRow<'_>]) {
    append_breadth_fields(output, MarketBreadth::from_screen(rows));
    output.push('\n');
}

pub(crate) fn append_breadth_fields(output: &mut String, breadth: MarketBreadth) {
    use std::fmt::Write;

    let net = breadth
        .net_advances()
        .map(|value| value.to_string())
        .unwrap_or_default();
    write!(
        output,
        "{}\t{}\t{}\t{}\t{}",
        breadth.advancing, breadth.declining, breadth.unchanged, breadth.missing, net
    )
    .unwrap();
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MarketBreadthPoint {
    pub baseline_at: i64,
    pub effective_at: i64,
    pub breadth: MarketBreadth,
    /// Sum of covered intervals through this point. An uncovered interval leaves a gap.
    pub cumulative_net_advances: Option<i64>,
}

pub(crate) fn write_breadth_series(output: &mut String, rows: &[MarketBreadthPoint]) {
    use std::fmt::Write;

    for point in rows {
        write!(output, "{}\t{}\t", point.baseline_at, point.effective_at).unwrap();
        append_breadth_fields(output, point.breadth);
        output.push('\t');
        if let Some(cumulative) = point.cumulative_net_advances {
            write!(output, "{cumulative}").unwrap();
        }
        output.push('\n');
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScreenCutoff {
    pub effective_at: i64,
    pub known_at: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenComparisonLeg<'a> {
    pub membership: Option<&'a UniverseChange>,
    pub rank: Option<usize>,
    pub return_units: Option<i128>,
    pub baseline: Option<PriceObservation>,
    pub current: Option<PriceObservation>,
    pub baseline_withdrawn_at: Option<i64>,
    pub current_withdrawn_at: Option<i64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenComparisonRow<'a> {
    pub listing: &'a UniverseChange,
    pub before: ScreenComparisonLeg<'a>,
    pub after: ScreenComparisonLeg<'a>,
    /// Positive means that an active listing's rank improved.
    pub rank_move: Option<i64>,
}

pub(crate) fn append_membership_evidence(text: &mut String, membership: Option<&UniverseChange>) {
    use std::fmt::Write;
    if let Some(change) = membership {
        write!(
            text,
            "{},{},{},{}",
            change.action as u8, change.change_id, change.effective_at, change.observed_at
        )
        .unwrap();
    }
}

impl<'a> PriceBook<'a> {
    pub fn parse(universe: &'a UniverseBook, csv: &str) -> Result<Self, String> {
        if csv.len() > MAX_PRICE_BYTES {
            return Err("Universe prices CSV exceeds 2 MiB.".into());
        }
        let mut lines = csv
            .trim_start_matches('\u{feff}')
            .lines()
            .enumerate()
            .filter(|(_, row)| !row.trim().is_empty());
        let with_action = match lines.next().map(|(_, row)| row.trim()) {
            Some(CLOSE_HEADER) => false,
            Some(CLOSE_ACTION_HEADER) => true,
            _ => {
                return Err(format!(
                    "Expected price header {CLOSE_HEADER} or {CLOSE_ACTION_HEADER}."
                ))
            }
        };

        let listing_ids = universe.listing_ids();
        let mut book = Self {
            universe,
            prices: BTreeMap::new(),
        };
        for (i, (line, row)) in lines.enumerate() {
            let error = |reason: &str| format!("Price line {}: {reason}", line + 1);
            if i == MAX_PRICE_ROWS {
                return Err(error("Supply at most 20,000 price reports."));
            }
            let fields: Vec<_> = row.split(',').map(str::trim).collect();
            let (name, listing, at, observed, action, close) =
                match (with_action, fields.as_slice()) {
                    (false, &[name, listing, at, observed, close]) => {
                        (name, listing, at, observed, "upsert", close)
                    }
                    (true, &[name, listing, at, observed, action, close]) => {
                        (name, listing, at, observed, action, close)
                    }
                    (true, _) => return Err(error("Expected exactly six fields.")),
                    (false, _) => return Err(error("Expected exactly five fields.")),
                };
            if name != universe.name() {
                return Err(error("Price and membership universe IDs must match."));
            }
            if !listing_ids.contains(listing) {
                return Err(error(
                    "Price listing ID does not occur in the membership history.",
                ));
            }
            let price_at = exact_utc(at).ok_or_else(|| error("Use exact UTC price timestamps."))?;
            let observed_at = exact_utc(observed)
                .ok_or_else(|| error("Use exact UTC observation timestamps."))?;
            if observed_at < price_at {
                return Err(error("A close cannot be observed before its price time."));
            }
            let ticks = match action {
                "upsert" => Some(decimal(close).filter(|ticks| *ticks > 0).ok_or_else(|| {
                    error("Use a positive close with at most six decimal places.")
                })?),
                "withdraw" if close.is_empty() => None,
                "withdraw" => return Err(error("Leave the close empty for a withdrawal.")),
                _ => return Err(error("Use upsert or withdraw for the close action.")),
            };
            if book
                .prices
                .entry(listing.into())
                .or_default()
                .entry(price_at)
                .or_default()
                .insert(observed_at, ticks)
                .is_some()
            {
                return Err(error(
                    "Duplicate observation for this listing and price time.",
                ));
            }
        }
        Ok(book)
    }

    pub(crate) fn exact_close(
        &self,
        listing_id: &str,
        price_at: i64,
        known_at: i64,
    ) -> Option<PriceObservation> {
        self.close_evidence(listing_id, price_at, known_at).0
    }

    pub(crate) fn close_evidence(
        &self,
        listing_id: &str,
        price_at: i64,
        known_at: i64,
    ) -> (Option<PriceObservation>, Option<i64>) {
        match self.exact_report(listing_id, price_at, known_at) {
            Some((observed_at, Some(ticks))) => {
                (Some(PriceObservation { observed_at, ticks }), None)
            }
            Some((observed_at, None)) => (None, Some(observed_at)),
            None => (None, None),
        }
    }

    fn exact_report(
        &self,
        listing_id: &str,
        price_at: i64,
        known_at: i64,
    ) -> Option<(i64, Option<i64>)> {
        let (&observed_at, &ticks) = self
            .prices
            .get(listing_id)?
            .get(&price_at)?
            .range(..=known_at)
            .next_back()?;
        Some((observed_at, ticks))
    }

    /// Use members effective at the target and reports known by a shared observation cutoff.
    /// Each endpoint requires a close at its exact time. Missing members remain in the results.
    pub fn screen(
        &self,
        baseline_at: i64,
        effective_at: i64,
        known_at: i64,
    ) -> Result<Vec<ScreenRow<'a>>, String> {
        if baseline_at > effective_at {
            return Err("Baseline time must be at or before effective time.".into());
        }
        let mut rows = Vec::new();
        for listing in self.universe.as_of(effective_at, known_at) {
            if listing.action != UniverseAction::Add {
                continue;
            }
            let price = |at| self.close_evidence(&listing.listing_id, at, known_at);
            let (baseline, baseline_withdrawn_at) = price(baseline_at);
            let (current, current_withdrawn_at) = price(effective_at);
            rows.push(ScreenRow {
                listing,
                baseline,
                current,
                baseline_withdrawn_at,
                current_withdrawn_at,
                rank: None,
                return_units: None,
            });
        }
        rows.sort_unstable_by(|a, b| {
            match (a.ratio(), b.ratio()) {
                (Some(a), Some(b)) => compare(b, a),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            }
            .then_with(|| a.listing.listing_id.cmp(&b.listing.listing_id))
        });

        let mut previous = None;
        let mut rank = 0;
        for (index, row) in rows.iter_mut().enumerate() {
            let Some((current, base)) = row.ratio() else {
                break;
            };
            if previous.is_none_or(|prior| compare(prior, (current, base)) != Ordering::Equal) {
                rank = index + 1;
            }
            let scaled = (current - base) * 1_000_000;
            row.rank = Some(rank);
            row.return_units = Some(rounded_div(scaled, base));
            previous = Some((current, base));
        }
        Ok(rows)
    }

    /// Compare consecutive exact UTC closes over completed intervals using a shared knowledge cutoff.
    pub fn market_breadth_series(
        &self,
        from_at: i64,
        through_at: i64,
        known_at: i64,
        interval_seconds: u32,
    ) -> Result<Vec<MarketBreadthPoint>, String> {
        if ![from_at, through_at, known_at]
            .into_iter()
            .all(valid_second)
            || from_at > through_at
        {
            return Err("Use valid UTC cutoffs with the start at or before the end.".into());
        }
        if interval_seconds == 0 {
            return Err("Use a positive whole number for the breadth interval.".into());
        }
        let interval = i64::from(interval_seconds);
        let count = (through_at - from_at) / interval;
        if count > MAX_BREADTH_POINTS {
            return Err("Use at most 1,000 completed breadth intervals.".into());
        }
        let mut members = BTreeMap::new();
        for event in self.universe.visible_changes(through_at, known_at) {
            members
                .entry(event.listing_id.as_str())
                .or_insert_with(relative::MembershipCursor::new)
                .add(event);
        }
        let mut cumulative = 0;
        let mut points = Vec::with_capacity(count as usize);
        for period in 1..=count {
            let effective_at = from_at + period * interval;
            let baseline_at = effective_at - interval;
            let mut breadth = MarketBreadth::default();
            for (id, membership) in &mut members {
                if membership.through(effective_at) == Some(UniverseAction::Add) {
                    breadth.record_pair(
                        self.exact_close(id, baseline_at, known_at),
                        self.exact_close(id, effective_at, known_at),
                    );
                }
            }
            let cumulative_net_advances = breadth.net_advances().map(|net| {
                cumulative += net;
                cumulative
            });
            points.push(MarketBreadthPoint {
                baseline_at,
                effective_at,
                breadth,
                cumulative_net_advances,
            });
        }
        Ok(points)
    }

    /// Join the two active sets by stable listing ID, retaining the known membership evidence.
    pub fn compare_ranks(
        &self,
        baseline_at: i64,
        before: ScreenCutoff,
        after: ScreenCutoff,
    ) -> Result<Vec<ScreenComparisonRow<'a>>, String> {
        fn states(book: &UniverseBook, cutoff: ScreenCutoff) -> BTreeMap<&str, &UniverseChange> {
            book.as_of(cutoff.effective_at, cutoff.known_at)
                .into_iter()
                .map(|change| (change.listing_id.as_str(), change))
                .collect()
        }

        fn leg<'a>(
            membership: Option<&'a UniverseChange>,
            row: Option<ScreenRow<'a>>,
        ) -> ScreenComparisonLeg<'a> {
            let row = row.as_ref();
            ScreenComparisonLeg {
                membership,
                rank: row.and_then(|row| row.rank),
                return_units: row.and_then(|row| row.return_units),
                baseline: row.and_then(|row| row.baseline),
                current: row.and_then(|row| row.current),
                baseline_withdrawn_at: row.and_then(|row| row.baseline_withdrawn_at),
                current_withdrawn_at: row.and_then(|row| row.current_withdrawn_at),
            }
        }

        let before_states = states(self.universe, before);
        let after_states = states(self.universe, after);
        let mut rows = BTreeMap::new();
        for row in self.screen(baseline_at, before.effective_at, before.known_at)? {
            let id = row.listing.listing_id.as_str();
            rows.entry(id).or_insert((None, None)).0 = Some(row);
        }
        for row in self.screen(baseline_at, after.effective_at, after.known_at)? {
            let id = row.listing.listing_id.as_str();
            rows.entry(id).or_insert((None, None)).1 = Some(row);
        }
        Ok(rows
            .into_iter()
            .map(|(id, (before, after))| {
                let listing = after
                    .as_ref()
                    .or(before.as_ref())
                    .expect("a comparison row is a member of at least one side")
                    .listing;
                let before = leg(before_states.get(id).copied(), before);
                let after = leg(after_states.get(id).copied(), after);
                let rank_move = before
                    .rank
                    .zip(after.rank)
                    .map(|(from, to)| from as i64 - to as i64);
                ScreenComparisonRow {
                    listing,
                    before,
                    after,
                    rank_move,
                }
            })
            .collect())
    }
}

impl ScreenRow<'_> {
    pub(crate) fn ratio(&self) -> Option<(i128, i128)> {
        Some((self.current?.ticks.into(), self.baseline?.ticks.into()))
    }
}

/// Rounds a nonnegative ratio to decimal units one digit at a time.
/// Callers bound the denominator so a remainder multiplied by ten fits in i128.
pub(crate) fn decimal_ratio(numerator: i128, denominator: i128, places: u32) -> i128 {
    let mut quotient = numerator / denominator;
    let mut remainder = numerator % denominator;
    for _ in 0..places {
        remainder *= 10;
        quotient = quotient * 10 + remainder / denominator;
        remainder %= denominator;
    }
    quotient + i128::from(2 * remainder >= denominator)
}

pub(crate) fn rounded_div(numerator: i128, denominator: i128) -> i128 {
    (numerator.abs() + denominator / 2) / denominator * numerator.signum()
}

fn compare((a, b): (i128, i128), (c, d): (i128, i128)) -> Ordering {
    (a * d).cmp(&(c * b))
}
