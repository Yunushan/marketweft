use crate::{
    financial_wire::write_financial_filing,
    fundamentals::{csv_rows, valuation_multiple},
    history::{exact_utc, valid_second},
    universe::valid_id,
    wide_unsigned::WideUnsigned,
    Filing, FinancialBook, MarketCap, Multiple, TrailingFourQuarters, UniverseAction, UniverseBook,
    UniverseChange,
};
use std::{cmp::Ordering, collections::BTreeMap, fmt::Write};

const LINKS_HEADER: &str = "listing_id,issuer_id,effective_at,observed_at";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ValuationScreenMetric {
    PriceEarnings,
    PriceSales,
    PriceBook,
}

impl ValuationScreenMetric {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "price-earnings" => Ok(Self::PriceEarnings),
            "price-sales" => Ok(Self::PriceSales),
            "price-book" => Ok(Self::PriceBook),
            _ => Err("Choose price-earnings, price-sales or price-book.".into()),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PriceEarnings => "price-earnings",
            Self::PriceSales => "price-sales",
            Self::PriceBook => "price-book",
        }
    }

    fn amount(self, filing: &Filing) -> Option<i128> {
        match self {
            Self::PriceEarnings => filing.common_net_income,
            Self::PriceSales => filing.revenue,
            Self::PriceBook => filing.common_equity,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ValuationScreenBasis {
    Annual,
    Trailing,
}

impl ValuationScreenBasis {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "annual" => Ok(Self::Annual),
            "trailing" => Ok(Self::Trailing),
            _ => Err("Choose annual or trailing valuation.".into()),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Annual => "annual",
            Self::Trailing => "trailing",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValuationScreenQuery {
    pub effective_at: i64,
    pub known_at: i64,
    pub metric: ValuationScreenMetric,
    pub basis: ValuationScreenBasis,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ListingIssuerLink<'a> {
    pub issuer_id: Option<&'a str>,
    pub effective_at: i64,
    pub observed_at: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValuationScreenStatus {
    Complete,
    MissingIssuer,
    MissingFiling,
    MissingMarketCap,
    CurrencyMismatch,
    MissingDenominator,
    NonPositiveDenominator,
    InsufficientQuarters,
    NoncontiguousQuarters,
}

impl ValuationScreenStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::MissingIssuer => "missing-issuer",
            Self::MissingFiling => "missing-filing",
            Self::MissingMarketCap => "missing-cap",
            Self::CurrencyMismatch => "currency",
            Self::MissingDenominator => "missing-denominator",
            Self::NonPositiveDenominator => "nonpositive-denominator",
            Self::InsufficientQuarters => "insufficient-quarters",
            Self::NoncontiguousQuarters => "noncontiguous-quarters",
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct UniverseValuationRow<'a> {
    pub membership: &'a UniverseChange,
    pub issuer_link: Option<ListingIssuerLink<'a>>,
    pub filings: Vec<&'a Filing>,
    pub market_cap: Option<&'a MarketCap>,
    pub denominator_ticks: Option<i128>,
    pub multiple_ticks: Option<i128>,
    pub status: ValuationScreenStatus,
    pub rank: Option<usize>,
}

/// Rank visible listings from lowest to highest exact valuation multiple.
pub fn screen_universe_valuation<'a>(
    universe: &'a UniverseBook,
    financials: &'a FinancialBook,
    links_csv: &'a str,
    query: ValuationScreenQuery,
) -> Result<Vec<UniverseValuationRow<'a>>, String> {
    let links = ValuationIssuerLinks::parse(universe, links_csv)?;
    screen_with_issuer_links(universe, financials, &links, query)
}

pub(crate) fn screen_with_issuer_links<'a>(
    universe: &'a UniverseBook,
    financials: &'a FinancialBook,
    links: &ValuationIssuerLinks<'a>,
    query: ValuationScreenQuery,
) -> Result<Vec<UniverseValuationRow<'a>>, String> {
    if !valid_second(query.effective_at) || !valid_second(query.known_at) {
        return Err("Use exact UTC valuation screen cutoffs.".into());
    }
    let mut rows = universe
        .as_of(query.effective_at, query.known_at)
        .into_iter()
        .filter(|member| member.action == UniverseAction::Add)
        .map(|membership| {
            valuation_row(
                financials,
                membership,
                links.as_of(&membership.listing_id, query),
                query,
            )
        })
        .collect::<Vec<_>>();
    rows.sort_unstable_by(|left, right| {
        match (valuation_ratio(left), valuation_ratio(right)) {
            (Some(left), Some(right)) => compare_ratio(left, right),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        }
        .then_with(|| left.membership.listing_id.cmp(&right.membership.listing_id))
    });
    let mut prior = None;
    let mut rank = 0;
    for (index, row) in rows.iter_mut().enumerate() {
        let Some(value) = valuation_ratio(row) else {
            break;
        };
        if prior.is_none_or(|previous| compare_ratio(previous, value) != Ordering::Equal) {
            rank = index + 1;
        }
        row.rank = Some(rank);
        prior = Some(value);
    }
    Ok(rows)
}

#[derive(Default)]
pub(crate) struct ValuationIssuerLinks<'a>(
    BTreeMap<&'a str, BTreeMap<(i64, i64), ListingIssuerLink<'a>>>,
);

impl<'a> ValuationIssuerLinks<'a> {
    pub(crate) fn parse(universe: &UniverseBook, csv: &'a str) -> Result<Self, String> {
        let (_, records) = csv_rows(csv, &[LINKS_HEADER], "listing issuer link")?;
        let listings = universe.listing_instruments();
        let mut links = Self::default();
        for record in records {
            let (line, fields) = record?;
            let error = |reason| format!("Listing issuer link line {line}: {reason}");
            let [listing_id, issuer_id, effective, observed] = fields.as_slice() else {
                return Err(error("Expected four fields."));
            };
            if !listings.contains_key(listing_id) || (!issuer_id.is_empty() && !valid_id(issuer_id))
            {
                return Err(error(
                    "Use a known listing ID and a stable issuer ID or blank.",
                ));
            }
            let effective_at = exact_utc(effective)
                .ok_or_else(|| error("Use an exact UTC effective timestamp."))?;
            let observed_at = exact_utc(observed)
                .ok_or_else(|| error("Use an exact UTC observation timestamp."))?;
            let link = ListingIssuerLink {
                issuer_id: (!issuer_id.is_empty()).then_some(*issuer_id),
                effective_at,
                observed_at,
            };
            if links
                .0
                .entry(listing_id)
                .or_default()
                .insert((effective_at, observed_at), link)
                .is_some()
            {
                return Err(error("Duplicate listing, effective and observation times."));
            }
        }
        Ok(links)
    }

    fn as_of(&self, listing: &str, query: ValuationScreenQuery) -> Option<ListingIssuerLink<'a>> {
        self.0
            .get(listing)?
            .range(..=(query.effective_at, i64::MAX))
            .rev()
            .find_map(|(_, link)| (link.observed_at <= query.known_at).then_some(*link))
    }
}

fn valuation_row<'a>(
    book: &'a FinancialBook,
    membership: &'a UniverseChange,
    issuer_link: Option<ListingIssuerLink<'a>>,
    query: ValuationScreenQuery,
) -> UniverseValuationRow<'a> {
    let mut row = UniverseValuationRow {
        membership,
        issuer_link,
        filings: Vec::new(),
        market_cap: None,
        denominator_ticks: None,
        multiple_ticks: None,
        status: ValuationScreenStatus::MissingIssuer,
        rank: None,
    };
    let Some(issuer) = issuer_link.and_then(|link| link.issuer_id) else {
        return row;
    };
    let Ok(valuation) = book.as_of(issuer, query.effective_at, query.known_at) else {
        row.status = ValuationScreenStatus::MissingFiling;
        return row;
    };
    row.market_cap = valuation.market_cap;
    let denominator = match query.basis {
        ValuationScreenBasis::Annual => {
            row.filings.extend(valuation.filing);
            valuation
                .filing
                .map(|filing| (filing.currency.as_str(), query.metric.amount(filing)))
        }
        ValuationScreenBasis::Trailing => {
            let Ok(quarterly) = book.quarterly_as_of(issuer, query.effective_at, query.known_at)
            else {
                row.status = ValuationScreenStatus::MissingFiling;
                return row;
            };
            if query.metric == ValuationScreenMetric::PriceBook {
                let latest = quarterly.quarters.last().copied();
                row.filings.extend(latest);
                latest.map(|filing| (filing.currency.as_str(), filing.common_equity))
            } else {
                row.filings = quarterly.quarters;
                match quarterly.trailing {
                    TrailingFourQuarters::Available {
                        currency,
                        revenue,
                        common_net_income,
                        ..
                    } => {
                        let ticks = if query.metric == ValuationScreenMetric::PriceEarnings {
                            common_net_income
                        } else {
                            revenue
                        };
                        Some((currency, ticks))
                    }
                    TrailingFourQuarters::InsufficientQuarters => {
                        row.status = ValuationScreenStatus::InsufficientQuarters;
                        return row;
                    }
                    TrailingFourQuarters::Noncontiguous => {
                        row.status = ValuationScreenStatus::NoncontiguousQuarters;
                        return row;
                    }
                    TrailingFourQuarters::CurrencyMismatch => {
                        row.status = ValuationScreenStatus::CurrencyMismatch;
                        return row;
                    }
                }
            }
        }
    };
    row.denominator_ticks = denominator.and_then(|(_, ticks)| ticks);
    row.status = match valuation_multiple(row.market_cap, denominator) {
        Multiple::Value(value) => {
            row.multiple_ticks = Some(value);
            ValuationScreenStatus::Complete
        }
        Multiple::MissingFiling => ValuationScreenStatus::MissingFiling,
        Multiple::MissingMarketCap => ValuationScreenStatus::MissingMarketCap,
        Multiple::CurrencyMismatch => ValuationScreenStatus::CurrencyMismatch,
        Multiple::MissingDenominator => ValuationScreenStatus::MissingDenominator,
        Multiple::NonPositiveDenominator => ValuationScreenStatus::NonPositiveDenominator,
    };
    row
}

pub(crate) fn valuation_ratio(row: &UniverseValuationRow<'_>) -> Option<(u128, u128)> {
    row.multiple_ticks?;
    Some((
        row.market_cap?.ticks as u128,
        row.denominator_ticks? as u128,
    ))
}

fn compare_ratio((a, b): (u128, u128), (c, d): (u128, u128)) -> Ordering {
    WideUnsigned::product(a, d).cmp(&WideUnsigned::product(c, b))
}

pub(crate) fn valuation_sources(
    payload: &str,
    [membership_bytes, link_bytes, filing_bytes]: [usize; 3],
) -> Result<(&str, &str, &str, &str), String> {
    let (membership, payload) = payload
        .split_at_checked(membership_bytes)
        .ok_or("Invalid membership CSV boundary.")?;
    let (links, payload) = payload
        .split_at_checked(link_bytes)
        .ok_or("Invalid issuer links CSV boundary.")?;
    let (filings, caps) = payload
        .split_at_checked(filing_bytes)
        .ok_or("Invalid filing CSV boundary.")?;
    Ok((membership, links, filings, caps))
}

pub(crate) fn valuation_screen_wire(
    payload: &str,
    sizes: [usize; 3],
    query: ValuationScreenQuery,
) -> Result<(String, String), String> {
    let (membership, links, filings, caps) = valuation_sources(payload, sizes)?;
    let universe = crate::parse_universe(membership)?;
    let book = FinancialBook::parse(filings, caps)?;
    let rows = screen_universe_valuation(&universe, &book, links, query)?;
    let mut text = String::new();
    for row in rows {
        append_valuation_row(&mut text, &row);
    }
    Ok((universe.name().to_owned(), text))
}

pub(crate) fn append_valuation_row(text: &mut String, row: &UniverseValuationRow<'_>) {
    let member = row.membership;
    write!(
        text,
        "R\t{}\t{}\t{}\t{}\t{}",
        member.listing_id,
        member.instrument,
        member.change_id,
        member.effective_at,
        member.observed_at
    )
    .unwrap();
    if let Some(link) = row.issuer_link {
        write!(
            text,
            "\t{}\t{}\t{}",
            link.issuer_id.unwrap_or_default(),
            link.effective_at,
            link.observed_at
        )
        .unwrap();
    } else {
        text.push_str("\t\t\t");
    }
    write!(
        text,
        "\t{}\t{}\t{}\t{}",
        optional(row.rank),
        row.status.as_str(),
        optional(row.multiple_ticks),
        optional(row.denominator_ticks)
    )
    .unwrap();
    if let Some(cap) = row.market_cap {
        write!(
            text,
            "\t{}\t{}\t{}\t{}\t{}",
            cap.source_id, cap.at, cap.observed_at, cap.currency, cap.ticks
        )
        .unwrap();
    } else {
        text.push_str("\t\t\t\t\t");
    }
    writeln!(text, "\t{}", row.filings.len()).unwrap();
    for filing in &row.filings {
        write_financial_filing(text, 'F', filing);
    }
}

fn optional(value: Option<impl ToString>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}
