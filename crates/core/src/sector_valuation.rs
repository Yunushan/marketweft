use crate::{
    sector::{classification_at, parse},
    universe_valuation::{append_valuation_row, valuation_ratio, valuation_sources},
    wide_unsigned::WideUnsigned,
    Classification, FinancialBook, UniverseBook, UniverseValuationRow, ValuationScreenQuery, SCALE,
};
use std::{collections::BTreeMap, fmt::Write};

#[derive(Debug, Eq, PartialEq)]
pub struct SectorValuationListing<'a> {
    pub ranking: UniverseValuationRow<'a>,
    pub classification: Option<Classification>,
    pub sector_rank: Option<usize>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct SectorValuationGroup<'a> {
    pub sector: Option<String>,
    pub covered_count: usize,
    /// Median multiple in millionths, rounded once from the exact constituent ratios.
    pub median_ticks: Option<i128>,
    pub listings: Vec<SectorValuationListing<'a>>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct SectorValuationReport<'a> {
    pub member_count: usize,
    pub covered_count: usize,
    pub groups: Vec<SectorValuationGroup<'a>>,
}

/// Attribute the effective valuation screen to sectors known at the same cutoff.
pub fn screen_sector_valuation<'a>(
    universe: &'a UniverseBook,
    financials: &'a FinancialBook,
    issuer_links: &'a str,
    sector_csv: &str,
    query: ValuationScreenQuery,
) -> Result<SectorValuationReport<'a>, String> {
    let reports = parse(universe, sector_csv)?;
    let rankings = crate::screen_universe_valuation(universe, financials, issuer_links, query)?;
    let mut grouped = BTreeMap::<Option<&str>, Vec<_>>::new();
    let member_count = rankings.len();
    for ranking in rankings {
        let classification = classification_at(
            &reports,
            &ranking.membership.listing_id,
            query.effective_at,
            query.known_at,
        );
        let sector = classification.and_then(|row| row.sector.as_deref());
        grouped
            .entry(sector)
            .or_default()
            .push(SectorValuationListing {
                ranking,
                classification: classification.cloned(),
                sector_rank: None,
            });
    }
    let mut groups: Vec<_> = grouped
        .into_iter()
        .map(|(sector, mut listings)| {
            let covered_count = listings
                .iter()
                .take_while(|row| row.ranking.rank.is_some())
                .count();
            let covered = &mut listings[..covered_count];
            let median_ticks = if sector.is_some() {
                assign_sector_ranks(covered);
                median(covered)
            } else {
                None
            };
            SectorValuationGroup {
                sector: sector.map(str::to_owned),
                covered_count,
                median_ticks,
                listings,
            }
        })
        .collect();
    // BTreeMap puts None first. Keep the unclassified group after named sectors.
    if groups.first().is_some_and(|group| group.sector.is_none()) {
        groups.rotate_left(1);
    }
    Ok(SectorValuationReport {
        member_count,
        covered_count: groups.iter().map(|group| group.covered_count).sum(),
        groups,
    })
}

fn assign_sector_ranks(covered: &mut [SectorValuationListing<'_>]) {
    let mut previous = None;
    let mut rank = 0;
    for (position, row) in covered.iter_mut().enumerate() {
        if previous != row.ranking.rank {
            rank = position + 1;
            previous = row.ranking.rank;
        }
        row.sector_rank = Some(rank);
    }
}

fn median(covered: &[SectorValuationListing<'_>]) -> Option<i128> {
    let right = covered.len() / 2;
    let middle = &covered.get(right)?.ranking;
    if covered.len() % 2 == 1 {
        return middle.multiple_ticks;
    }
    let (a, b) = valuation_ratio(&covered[right - 1].ranking)?;
    let (c, d) = valuation_ratio(middle)?;
    let a = a * SCALE as u128;
    let c = c * SCALE as u128;
    let whole = a / b + c / d;
    // An odd whole sum already leaves a half tick after averaging.
    let rounds_up = whole % 2 == 1
        || WideUnsigned::product(a % b, d).add(WideUnsigned::product(c % d, b))
            >= WideUnsigned::product(b, d);
    Some((whole / 2 + u128::from(rounds_up)) as i128)
}

pub(crate) fn sector_valuation_wire(
    payload: &str,
    sizes: [usize; 3],
    sectors: &str,
    query: ValuationScreenQuery,
) -> Result<(String, String), String> {
    let (membership, links, filings, caps) = valuation_sources(payload, sizes)?;
    let universe = crate::parse_universe(membership)?;
    let book = FinancialBook::parse(filings, caps)?;
    let report = screen_sector_valuation(&universe, &book, links, sectors, query)?;
    let mut output = String::new();
    let mut rows = Vec::with_capacity(report.member_count);
    for group in report.groups {
        let sector = group.sector.as_deref().unwrap_or_default();
        writeln!(
            output,
            "G\t{sector}\t{}\t{}\t{}",
            group.listings.len(),
            group.covered_count,
            optional(group.median_ticks)
        )
        .unwrap();
        rows.extend(group.listings);
    }
    rows.sort_unstable_by(|left, right| {
        left.ranking
            .rank
            .unwrap_or(usize::MAX)
            .cmp(&right.ranking.rank.unwrap_or(usize::MAX))
            .then_with(|| {
                left.ranking
                    .membership
                    .listing_id
                    .cmp(&right.ranking.membership.listing_id)
            })
    });
    for row in rows {
        let classification = row.classification.as_ref();
        let sector = classification
            .and_then(|row| row.sector.as_deref())
            .unwrap_or_default();
        writeln!(
            output,
            "S\t{sector}\t{}\t{}\t{}",
            optional(row.sector_rank),
            optional(classification.map(|row| row.effective_at)),
            optional(classification.map(|row| row.observed_at))
        )
        .unwrap();
        append_valuation_row(&mut output, &row.ranking);
    }
    Ok((universe.name().to_owned(), output))
}

fn optional(value: Option<impl ToString>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}
