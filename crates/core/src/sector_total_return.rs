use crate::{
    sector::{classification_at, parse, Classifications},
    session_total_return::{ReturnCashBasis, INDEX_BASE},
    wide_unsigned::WideUnsigned,
    Classification, MarketBreadth, PriceBook, ScreenCutoff, UniverseTotalReturnQuery,
    UniverseTotalReturnRow,
};
use std::collections::BTreeMap;

#[derive(Debug, Eq, PartialEq)]
pub struct SectorTotalReturnListing<'a> {
    pub ranking: UniverseTotalReturnRow<'a>,
    pub classification: Option<Classification>,
    /// Millionths of a percentage point.
    pub contribution: Option<i128>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct SectorTotalReturnGroup<'a> {
    pub sector: Option<String>,
    pub listings: Vec<SectorTotalReturnListing<'a>>,
    pub known_weight: i64,
    pub covered_weight: i64,
    pub breadth: MarketBreadth,
    /// Millionths of a percentage point.
    pub weighted_return: Option<i128>,
    pub contribution: Option<i128>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct SectorTotalReturnHeatmap<'a> {
    pub groups: Vec<SectorTotalReturnGroup<'a>>,
    pub known_weight: i64,
    pub covered_weight: i64,
    pub breadth: MarketBreadth,
    pub contribution: Option<i128>,
}

pub type GrossHeatmapListing<'a> = SectorTotalReturnListing<'a>;
pub type GrossSectorGroup<'a> = SectorTotalReturnGroup<'a>;
pub type GrossSectorHeatmap<'a> = SectorTotalReturnHeatmap<'a>;

#[derive(Debug, Eq, PartialEq)]
pub struct SectorTotalReturnHeatmapComparison<'a> {
    pub before: SectorTotalReturnHeatmap<'a>,
    pub after: SectorTotalReturnHeatmap<'a>,
}

pub type GrossSectorHeatmapComparison<'a> = SectorTotalReturnHeatmapComparison<'a>;

struct Attribution {
    index_sum: WideUnsigned,
    known_weight: i64,
    covered_weight: i64,
    breadth: MarketBreadth,
}

impl Default for Attribution {
    fn default() -> Self {
        Self {
            index_sum: WideUnsigned::ZERO,
            known_weight: 0,
            covered_weight: 0,
            breadth: MarketBreadth::default(),
        }
    }
}

impl Attribution {
    fn record(&mut self, weight: Option<i64>, index: Option<u128>) {
        self.known_weight += weight.unwrap_or_default();
        self.breadth
            .record_direction(index.map(|value| value.cmp(&INDEX_BASE)));
        if let Some((weight, index)) = weight.zip(index) {
            self.covered_weight += weight;
            self.index_sum = self
                .index_sum
                .add(WideUnsigned::product(index, weight as u128));
        }
    }

    fn percent(&self, denominator_weight: i64) -> Result<Option<i128>, String> {
        if self.covered_weight == 0 || denominator_weight == 0 {
            return Ok(None);
        }
        signed_percent(self.index_sum, self.covered_weight, denominator_weight).map(Some)
    }
}

// Keep the full linked index through weighting. Valid index sums can exceed u128.
fn signed_percent(index_sum: WideUnsigned, covered: i64, denominator: i64) -> Result<i128, String> {
    let base = WideUnsigned::product(INDEX_BASE, covered as u128);
    let negative = index_sum < base;
    let magnitude = if negative {
        base.subtract(index_sum)
    } else {
        index_sum.subtract(base)
    };
    let units = magnitude
        .rounded_div_u64(denominator as u64 * 1_000_000)
        .and_then(|value| i128::try_from(value).ok())
        .ok_or("Sector attribution exceeds supported precision.")?;
    Ok(if negative { -units } else { units })
}

impl<'a> PriceBook<'a> {
    /// Attribute gross total returns using the classifications visible at the target cutoff.
    pub fn sector_total_return_heatmap(
        &self,
        metadata: &str,
        query: UniverseTotalReturnQuery<'_>,
    ) -> Result<GrossSectorHeatmap<'a>, String> {
        let reports = parse(self.universe, metadata)?;
        self.sector_total_return_at(&reports, query, ReturnCashBasis::Gross)
    }

    /// Attribute returns after reported withholding using the sector reports known at the cutoff.
    pub fn sector_net_total_return_heatmap(
        &self,
        metadata: &str,
        query: UniverseTotalReturnQuery<'_>,
    ) -> Result<SectorTotalReturnHeatmap<'a>, String> {
        let reports = parse(self.universe, metadata)?;
        self.sector_total_return_at(&reports, query, ReturnCashBasis::ReportedNet)
    }

    /// Compare gross attribution under two independent cutoff pairs on the same baseline and reports.
    pub fn compare_sector_total_return_heatmaps(
        &self,
        metadata: &str,
        before: UniverseTotalReturnQuery<'_>,
        after: ScreenCutoff,
    ) -> Result<GrossSectorHeatmapComparison<'a>, String> {
        self.compare_sector_returns(metadata, before, after, ReturnCashBasis::Gross)
    }

    /// Compare reported net attribution under two independent cutoff pairs.
    pub fn compare_sector_net_total_return_heatmaps(
        &self,
        metadata: &str,
        before: UniverseTotalReturnQuery<'_>,
        after: ScreenCutoff,
    ) -> Result<SectorTotalReturnHeatmapComparison<'a>, String> {
        self.compare_sector_returns(metadata, before, after, ReturnCashBasis::ReportedNet)
    }

    fn compare_sector_returns(
        &self,
        metadata: &str,
        before: UniverseTotalReturnQuery<'_>,
        after: ScreenCutoff,
        basis: ReturnCashBasis,
    ) -> Result<SectorTotalReturnHeatmapComparison<'a>, String> {
        let reports = parse(self.universe, metadata)?;
        let after_query = UniverseTotalReturnQuery {
            effective_at: after.effective_at,
            known_at: after.known_at,
            ..before
        };
        Ok(SectorTotalReturnHeatmapComparison {
            before: self.sector_total_return_at(&reports, before, basis)?,
            after: self.sector_total_return_at(&reports, after_query, basis)?,
        })
    }

    pub(crate) fn compare_sector_returns_wire(
        &self,
        metadata: &str,
        before: UniverseTotalReturnQuery<'_>,
        after: ScreenCutoff,
        basis: ReturnCashBasis,
    ) -> Result<String, String> {
        let maps = self.compare_sector_returns(metadata, before, after, basis)?;
        let mut output = write_sector_total_return_heatmap(maps.before, basis);
        output.push('\n');
        output.push_str(&write_sector_total_return_heatmap(maps.after, basis));
        Ok(output)
    }

    pub(crate) fn sector_total_return_wire(
        &self,
        metadata: &str,
        query: UniverseTotalReturnQuery<'_>,
        basis: ReturnCashBasis,
    ) -> Result<String, String> {
        let reports = parse(self.universe, metadata)?;
        let map = self.sector_total_return_at(&reports, query, basis)?;
        Ok(write_sector_total_return_heatmap(map, basis))
    }

    fn sector_total_return_at(
        &self,
        reports: &Classifications,
        query: UniverseTotalReturnQuery<'_>,
        basis: ReturnCashBasis,
    ) -> Result<SectorTotalReturnHeatmap<'a>, String> {
        let (effective, known) = (query.effective_at, query.known_at);
        let rankings = self.rank_total_returns(query, basis)?;
        let classified: Vec<_> = rankings
            .into_iter()
            .map(|row| {
                let classification =
                    classification_at(reports, &row.listing.listing_id, effective, known);
                (row, classification)
            })
            .collect();
        let known_weight: i64 = classified
            .iter()
            .filter_map(|(_, report)| report.and_then(|r| r.weight))
            .sum();
        let mut total = Attribution::default();
        let mut by_sector =
            BTreeMap::<Option<&str>, (Attribution, Vec<SectorTotalReturnListing<'a>>)>::new();
        for (ranking, classification) in classified {
            let sector = classification.and_then(|report| report.sector.as_deref());
            let weight = classification.and_then(|report| report.weight);
            let index = ranking.window.as_ref().map(|window| window.index);
            let (group, listings) = by_sector.entry(sector).or_default();
            group.record(weight, index);
            total.record(weight, index);
            let contribution = if known_weight > 0 {
                weight
                    .zip(index)
                    .map(|(weight, index)| {
                        signed_percent(
                            WideUnsigned::product(index, weight as u128),
                            weight,
                            known_weight,
                        )
                    })
                    .transpose()?
            } else {
                None
            };
            listings.push(SectorTotalReturnListing {
                ranking,
                classification: classification.cloned(),
                contribution,
            });
        }

        let mut groups: Vec<_> = by_sector
            .into_iter()
            .map(|(sector, (group, listings))| {
                Ok::<_, String>(SectorTotalReturnGroup {
                    sector: sector.map(str::to_owned),
                    weighted_return: group.percent(group.covered_weight)?,
                    contribution: group.percent(known_weight)?,
                    known_weight: group.known_weight,
                    covered_weight: group.covered_weight,
                    breadth: group.breadth,
                    listings,
                })
            })
            .collect::<Result<_, _>>()?;
        groups.sort_unstable_by(|left, right| {
            right
                .known_weight
                .cmp(&left.known_weight)
                .then_with(|| left.sector.is_none().cmp(&right.sector.is_none()))
                .then_with(|| left.sector.cmp(&right.sector))
        });
        Ok(SectorTotalReturnHeatmap {
            groups,
            known_weight,
            covered_weight: total.covered_weight,
            breadth: total.breadth,
            contribution: total.percent(known_weight)?,
        })
    }
}

pub(crate) fn write_sector_total_return_heatmap(
    map: SectorTotalReturnHeatmap<'_>,
    basis: ReturnCashBasis,
) -> String {
    use crate::{screen::append_breadth_fields, universe_total_return::append_rank_row};
    use std::fmt::Write;

    let mut output = String::new();
    fn optional<T: ToString>(value: Option<T>) -> String {
        value.map(|value| value.to_string()).unwrap_or_default()
    }

    write!(
        output,
        "H\t{}\t{}\t{}\t",
        map.known_weight,
        map.covered_weight,
        optional(map.contribution)
    )
    .unwrap();
    append_breadth_fields(&mut output, map.breadth);
    output.push('\n');
    for group in map.groups {
        write!(
            output,
            "S\t{}\t{}\t{}\t{}\t{}\t",
            group.sector.as_deref().unwrap_or_default(),
            group.known_weight,
            group.covered_weight,
            optional(group.weighted_return),
            optional(group.contribution),
        )
        .unwrap();
        append_breadth_fields(&mut output, group.breadth);
        output.push('\n');
        for listing in group.listings {
            let classification = listing.classification.as_ref();
            write!(
                output,
                "L\t{}\t{}\t{}\t{}\t",
                optional(classification.and_then(|report| report.weight)),
                optional(classification.map(|report| report.effective_at)),
                optional(classification.map(|report| report.observed_at)),
                optional(listing.contribution),
            )
            .unwrap();
            append_rank_row(&mut output, &listing.ranking, basis);
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divides_a_double_width_index_sum_and_rounds_a_negative_half_away_from_zero() {
        let maximum = WideUnsigned::product(u128::MAX, 1_000_000);
        assert_eq!(
            signed_percent(maximum, 1_000_000, 1_000_000).unwrap(),
            ((u128::MAX - INDEX_BASE + 500_000) / 1_000_000) as i128
        );
        let half_loss = WideUnsigned::product(INDEX_BASE - 500_000, 400_000);
        assert_eq!(signed_percent(half_loss, 400_000, 400_000).unwrap(), -1);
    }
}
