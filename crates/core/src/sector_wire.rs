use std::fmt::Write;

pub(crate) fn heatmap_sources(
    csvs: &str,
    membership_bytes: usize,
    price_bytes: usize,
) -> Result<(&str, &str, &str), String> {
    let (membership, rest) = csvs
        .split_at_checked(membership_bytes)
        .ok_or("Supply membership, price and sector reports.")?;
    let (closes, metadata) = rest
        .split_at_checked(price_bytes)
        .ok_or("Supply both price and sector reports.")?;
    Ok((membership, closes, metadata))
}

pub(crate) fn append_heatmap(text: &mut String, map: crate::Heatmap<'_>) {
    write!(
        text,
        "H\t{}\t{}\t{}\t",
        map.known_weight,
        map.covered_weight,
        optional_number(map.contribution)
    )
    .unwrap();
    crate::screen::append_breadth_fields(text, map.breadth);
    text.push('\n');
    for group in map.groups {
        write!(
            text,
            "S\t{}\t{}\t{}\t{}\t{}\t",
            group.sector.as_deref().unwrap_or_default(),
            group.known_weight,
            group.covered_weight,
            optional_number(group.weighted_return),
            optional_number(group.contribution)
        )
        .unwrap();
        crate::screen::append_breadth_fields(text, group.breadth);
        text.push('\n');
        for listing in group.listings {
            let rank = listing.ranking;
            let report = listing.classification.as_ref();
            writeln!(
                text,
                "L\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                rank.listing.listing_id,
                rank.listing.instrument,
                optional_number(rank.rank),
                optional_number(rank.return_units),
                optional_number(report.and_then(|r| r.weight)),
                optional_number(report.map(|r| r.effective_at)),
                optional_number(report.map(|r| r.observed_at)),
                optional_number(listing.contribution)
            )
            .unwrap();
        }
    }
}

fn optional_number(value: Option<impl ToString>) -> String {
    value.map(|number| number.to_string()).unwrap_or_default()
}
