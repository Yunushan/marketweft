//! Versioned native process interfaces for read-only research clients.

use crate::dividend::{write_ledger_rows, MAX_CASH_DIVIDEND_CSV_BYTES};
use crate::financial_wire::financial_rows;
use crate::formula::{decode_formula_library, MAX_FORMULA_LIBRARY_BYTES, MAX_SOURCE_BYTES};
use crate::fundamentals::MAX_FINANCIAL_CSV_BYTES;
use crate::fx_wire::{fx_report, fx_rows};
use crate::history::{decimal, exact_utc};
use crate::macro_calendar::MAX_MACRO_CSV_BYTES;
use crate::macro_wire::macro_snapshot_rows;
use crate::option_chain::MAX_OPTION_CSV_BYTES;
use crate::option_price::MAX_VOLATILITY;
use crate::option_wire::{option_cash_status, option_dividend_rows, option_snapshot_rows};
use crate::portfolio::{
    equity_concentration_rows, equity_target_report, portfolio_source_input, PortfolioBook,
    MAX_EQUITY_TARGET_CSV_BYTES, MAX_HOLDINGS_BYTES,
};
use crate::portfolio_allocation_wire::{portfolio_allocation_report, portfolio_allocation_rows};
use crate::portfolio_scenario_wire::{portfolio_scenario_report, portfolio_scenario_rows};
use crate::recorded_trade_wire::{parse_recorded_trade_sources, write_trade_markout};
use crate::replay::MAX_CALENDAR_CSV_BYTES;
use crate::screen::{write_breadth_series, write_market_breadth, MAX_PRICE_BYTES};
use crate::sector::MAX_SECTOR_CSV_BYTES;
use crate::sector_wire::{append_heatmap, heatmap_sources};
use crate::session_total_return::ReturnCashBasis;
use crate::tick_bars::write_price_profile;
use crate::universe::{valid_id, MAX_MEMBERSHIP_BYTES};
use crate::universe_total_return::{
    screen_report as total_return_screen_report, screen_sources as total_return_screen_sources,
    MAX_ACTION_CSV_BYTES,
};
use crate::{
    observed_candle_patterns, observed_normal_qq, observed_return_distribution, parse_csv,
    parse_dividends, parse_universe, AggressorSide, AmericanValuation, AmericanValuationRequest,
    FinancialBook, Formula, Instrument, ListingRiskQuery, OptionBook, PriceBook,
    ScreenComparisonRow, ScreenCutoff, TradeClassificationConfig, TradeTape, FORMULA_VERSION,
    MAX_AMERICAN_STEPS, MAX_INPUT_BYTES,
};
use std::fmt::Write;

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_REQUEST_BYTES: usize =
    MAX_INPUT_BYTES + MAX_FORMULA_LIBRARY_BYTES + MAX_SOURCE_BYTES + 128;
pub const MAX_SCREEN_REQUEST_BYTES: usize = MAX_MEMBERSHIP_BYTES + MAX_PRICE_BYTES + 128;
pub const MAX_UNIVERSE_TOTAL_RETURN_REQUEST_BYTES: usize = MAX_MEMBERSHIP_BYTES
    + MAX_PRICE_BYTES
    + MAX_CALENDAR_CSV_BYTES
    + 2 * MAX_ACTION_CSV_BYTES
    + 192;
pub const MAX_UNIVERSE_TOTAL_RETURN_COMPARISON_REQUEST_BYTES: usize =
    MAX_UNIVERSE_TOTAL_RETURN_REQUEST_BYTES + 64;
pub const MAX_GROSS_SECTOR_HEATMAP_REQUEST_BYTES: usize =
    MAX_UNIVERSE_TOTAL_RETURN_REQUEST_BYTES + MAX_SECTOR_CSV_BYTES + 16;
pub const MAX_GROSS_SECTOR_COMPARISON_REQUEST_BYTES: usize =
    MAX_GROSS_SECTOR_HEATMAP_REQUEST_BYTES + 64;
pub const MAX_RANK_COMPARISON_REQUEST_BYTES: usize = MAX_MEMBERSHIP_BYTES + MAX_PRICE_BYTES + 192;
pub const MAX_SECTOR_REQUEST_BYTES: usize =
    MAX_MEMBERSHIP_BYTES + MAX_PRICE_BYTES + MAX_SECTOR_CSV_BYTES + 256;
pub const MAX_FINANCIAL_REQUEST_BYTES: usize = 2 * MAX_FINANCIAL_CSV_BYTES + 128;
pub const MAX_UNIVERSE_VALUATION_REQUEST_BYTES: usize =
    MAX_MEMBERSHIP_BYTES + 3 * MAX_FINANCIAL_CSV_BYTES + 256;
pub const MAX_SECTOR_VALUATION_REQUEST_BYTES: usize =
    MAX_UNIVERSE_VALUATION_REQUEST_BYTES + MAX_SECTOR_CSV_BYTES + 16;
pub const MAX_OPTION_REQUEST_BYTES: usize = 2 * MAX_OPTION_CSV_BYTES + 128;
pub const MAX_AMERICAN_OPTION_REQUEST_BYTES: usize =
    2 * MAX_OPTION_CSV_BYTES + MAX_CASH_DIVIDEND_CSV_BYTES + 256;
pub const MAX_SCALAR_PLUGIN_REQUEST_BYTES: usize = crate::MAX_SCALAR_PLUGIN_BYTES + 128;
pub const MAX_SCALAR_PLUGIN_SERIES_REQUEST_BYTES: usize =
    MAX_SCALAR_PLUGIN_REQUEST_BYTES + MAX_INPUT_BYTES;
pub const MAX_MONTHLY_RETURNS_REQUEST_BYTES: usize = MAX_INPUT_BYTES + 128;
pub const MAX_RETURN_DISTRIBUTION_REQUEST_BYTES: usize = MAX_INPUT_BYTES + 128;
pub const MAX_NORMAL_QQ_REQUEST_BYTES: usize = MAX_INPUT_BYTES + 128;
pub const MAX_MACRO_CALENDAR_REQUEST_BYTES: usize = MAX_MACRO_CSV_BYTES + 128;
pub const MAX_NOTIONAL_BARS_REQUEST_BYTES: usize = MAX_INPUT_BYTES + 160;
pub const MAX_TRADE_PRINTS_REQUEST_BYTES: usize = MAX_INPUT_BYTES + 128;
pub const MAX_PRICE_PROFILE_REQUEST_BYTES: usize = MAX_INPUT_BYTES + 256;
pub const MAX_TRADE_MARKOUTS_REQUEST_BYTES: usize = 2 * MAX_INPUT_BYTES + 256;
pub const MAX_DIVIDEND_LEDGER_REQUEST_BYTES: usize = 2 * MAX_CASH_DIVIDEND_CSV_BYTES + 256;
pub const MAX_SESSION_TOTAL_RETURN_REQUEST_BYTES: usize =
    MAX_CALENDAR_CSV_BYTES + 1024 * 1024 + MAX_CASH_DIVIDEND_CSV_BYTES + MAX_INPUT_BYTES + 256;
pub const MAX_SESSION_TOTAL_RETURN_COMPARISON_BYTES: usize = MAX_CALENDAR_CSV_BYTES
    + 2 * (1024 * 1024 + MAX_CASH_DIVIDEND_CSV_BYTES + MAX_INPUT_BYTES)
    + 512;
pub const MAX_OBSERVED_SESSION_TOTAL_RETURN_BYTES: usize =
    MAX_SESSION_TOTAL_RETURN_COMPARISON_BYTES;
pub const MAX_SESSION_WEEKDAY_REQUEST_BYTES: usize = MAX_CALENDAR_CSV_BYTES + MAX_INPUT_BYTES + 160;
pub const MAX_SESSION_VOLUME_REQUEST_BYTES: usize = MAX_CALENDAR_CSV_BYTES + MAX_INPUT_BYTES + 160;
pub const MAX_CANDLE_PATTERN_REQUEST_BYTES: usize = MAX_CALENDAR_CSV_BYTES + MAX_INPUT_BYTES + 128;
pub const MAX_LISTING_RISK_REQUEST_BYTES: usize = MAX_MEMBERSHIP_BYTES + MAX_PRICE_BYTES + 256;
pub const MAX_PORTFOLIO_ALLOCATION_REQUEST_BYTES: usize =
    MAX_MEMBERSHIP_BYTES + MAX_PRICE_BYTES + 1024;
pub const MAX_PORTFOLIO_SCENARIOS_REQUEST_BYTES: usize =
    MAX_MEMBERSHIP_BYTES + MAX_PRICE_BYTES + 1024;
pub const MAX_PORTFOLIO_FX_REQUEST_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_EQUITY_CONCENTRATION_REQUEST_BYTES: usize =
    MAX_MEMBERSHIP_BYTES + MAX_HOLDINGS_BYTES + MAX_PRICE_BYTES + 192;
const MAX_EQUITY_TARGET_TERMS_BYTES: usize = 1024 * 1024;
pub const MAX_EQUITY_TARGET_REQUEST_BYTES: usize = MAX_MEMBERSHIP_BYTES
    + MAX_HOLDINGS_BYTES
    + MAX_PRICE_BYTES
    + MAX_EQUITY_TARGET_TERMS_BYTES
    + MAX_EQUITY_TARGET_CSV_BYTES
    + 192;

/// Compare observed equity concentration with the latest visible target reports.
pub fn equity_target_drift_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_EQUITY_TARGET_REQUEST_BYTES {
        return Err("Equity target request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 equity target request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing equity target request header.")?;
    let fields: Vec<_> = header.splitn(7, '\t').collect();
    let ["marketweft-equity-target-drift", "1", membership, holdings, prices, terms] =
        fields.as_slice()
    else {
        return Err("Invalid equity target request or protocol version.".into());
    };
    let [Some(membership), Some(holdings), Some(prices), Some(terms)] =
        [membership, holdings, prices, terms].map(|field| field.parse::<usize>().ok())
    else {
        return Err("Supply the membership, holdings, closes and terms CSV byte lengths.".into());
    };
    if terms > MAX_EQUITY_TARGET_TERMS_BYTES {
        return Err("Equity target delisting terms exceed 1 MiB.".into());
    }
    let report = equity_target_report(payload, [membership, holdings, prices, terms])?;
    Ok(format!(
        "marketweft-equity-target-drift\t{PROTOCOL_VERSION}\t{}\nH\t{}\t{}\n{}",
        report.count, report.effective_at, report.known_at, report.rows,
    ))
}

/// Return known gross share weights per quote currency from historical portfolio reports.
pub fn equity_concentration_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_EQUITY_CONCENTRATION_REQUEST_BYTES {
        return Err("Equity concentration request exceeds its byte limit.".into());
    }
    let request =
        std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 equity concentration request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing equity concentration request header.")?;
    let fields: Vec<_> = header.splitn(5, '\t').collect();
    let ["marketweft-equity-concentration", "1", membership_bytes, holdings_bytes] =
        fields.as_slice()
    else {
        return Err("Invalid equity concentration request or protocol version.".into());
    };
    let membership_bytes = membership_bytes
        .parse::<usize>()
        .map_err(|_| "Supply the membership CSV byte length.")?;
    let holdings_bytes = holdings_bytes
        .parse::<usize>()
        .map_err(|_| "Supply the holdings CSV byte length.")?;
    let (effective, known, data) = portfolio_source_input(payload)?;
    let (membership, rest) = data
        .split_at_checked(membership_bytes)
        .ok_or("Supply the membership CSV.")?;
    let (holdings, prices) = rest
        .split_at_checked(holdings_bytes)
        .ok_or("Supply holdings and close CSVs.")?;
    let universe = parse_universe(membership)?;
    let book = PortfolioBook::parse(&universe, holdings, prices, "")?;
    let groups = book.as_of(effective, known).equity_concentration();
    Ok(format!(
        "marketweft-equity-concentration\t{PROTOCOL_VERSION}\t{}\nH\t{effective}\t{known}\n{}",
        groups.len(),
        equity_concentration_rows(&groups),
    ))
}

/// Translate supplied known currency subtotals at independent UTC cutoffs.
pub fn portfolio_fx_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_PORTFOLIO_FX_REQUEST_BYTES {
        return Err("Portfolio FX request exceeds 2 MiB.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 portfolio FX request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing portfolio FX request header.")?;
    if header != "marketweft-portfolio-fx\t1" {
        return Err("Invalid portfolio FX request or protocol version.".into());
    }
    let report = fx_report(payload)?;
    Ok(format!(
        "marketweft-portfolio-fx\t{PROTOCOL_VERSION}\t{}\n{}",
        report.rows.len(),
        fx_rows(report)
    ))
}

fn canonical_recorded_instrument(instrument: &str) -> Result<Instrument, String> {
    let (venue, symbol) = instrument
        .split_once(':')
        .ok_or("Use a canonical recorded instrument.")?;
    let id = Instrument::new(venue, symbol)?;
    if instrument != id.to_string() {
        return Err("Use a canonical recorded instrument.".into());
    }
    Ok(id)
}

fn recorded_observation_cutoff(known: &str) -> Result<Option<i64>, String> {
    if known.is_empty() {
        Ok(None)
    } else {
        exact_utc(known)
            .map(Some)
            .ok_or_else(|| "Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.".into())
    }
}

/// Replay captured trade markouts with complete quote evidence on the native process.
pub fn recorded_trade_markouts_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_TRADE_MARKOUTS_REQUEST_BYTES {
        return Err("Trade markout request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 trade markout request.")?;
    let mut lines = request.splitn(6, '\n');
    let [Some(header), Some(instrument), Some(from), Some(through), Some(known), Some(payload)] =
        std::array::from_fn(|_| lines.next())
    else {
        return Err("Invalid trade markout request.".into());
    };
    let mut fields = header.splitn(6, '\t');
    let [Some("marketweft-recorded-trade-markouts"), Some("1"), Some(trade_bytes), Some(horizon), Some(max_age), None] =
        std::array::from_fn(|_| fields.next())
    else {
        return Err("Invalid trade markout protocol or version.".into());
    };
    let trade_bytes = trade_bytes
        .parse::<usize>()
        .map_err(|_| "Supply the trade CSV byte length.")?;
    let horizon = horizon
        .parse::<u32>()
        .map_err(|_| "Supply a whole-second markout horizon.")?;
    let quote_max_age_seconds = max_age
        .parse::<u32>()
        .map_err(|_| "Supply a whole-second maximum quote age.")?;
    let times = [from, through, known].map(exact_utc);
    let [Some(from_at), Some(through_at), Some(known_at)] = times else {
        return Err("Use YYYY-MM-DDTHH:MM:SSZ trade markout cutoffs.".into());
    };
    let config = TradeClassificationConfig {
        from_at,
        through_at,
        known_at,
        quote_max_age_seconds,
    };
    let id = canonical_recorded_instrument(instrument)?;
    let (trades, depth) = parse_recorded_trade_sources(payload, trade_bytes, &id)?;
    let rows = trades.trade_markouts(&depth, config, horizon)?;
    let mut result = format!(
        "marketweft-recorded-trade-markouts\t{PROTOCOL_VERSION}\t{}\nC\t{instrument}\t{from_at}\t{through_at}\t{known_at}\t{horizon}\t{quote_max_age_seconds}\n",
        rows.len()
    );
    for row in rows {
        write_trade_markout(&mut result, row);
    }
    Ok(result)
}

/// Replay the observed cash dividend ledger with fixed or dated entitlements.
pub fn dividend_ledger_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_DIVIDEND_LEDGER_REQUEST_BYTES {
        return Err("Dividend ledger request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 dividend ledger request.")?;
    let mut lines = request.splitn(5, '\n');
    let [Some(header), Some(instrument), Some(known), Some(shares), Some(payload)] =
        std::array::from_fn(|_| lines.next())
    else {
        return Err("Invalid dividend ledger request.".into());
    };
    let mut header = header.splitn(5, '\t');
    let [Some("marketweft-dividend-ledger"), Some("1"), Some(mode), Some(dividend_bytes), None] =
        std::array::from_fn(|_| header.next())
    else {
        return Err("Invalid dividend ledger protocol or version.".into());
    };
    let id = canonical_recorded_instrument(instrument)?;
    let cutoff = recorded_observation_cutoff(known)?;
    let dividend_bytes = dividend_bytes
        .parse::<usize>()
        .map_err(|_| "Use a dividend CSV byte length.")?;
    let (dividends, positions) = payload.split_at_checked(dividend_bytes).ok_or(
        "The dividend CSV byte length is outside the payload or splits a UTF-8 character.",
    )?;
    let book = crate::parse_replay_dividends(dividends, &id)?;
    let (events, fixed) = match mode {
        "fixed" if positions.is_empty() => {
            let count = shares
                .parse::<u32>()
                .map_err(|_| "Supply 0–1,000,000 whole entitled shares.")?;
            (book.ledger(count)?, count.to_string())
        }
        "dated" if shares.is_empty() => {
            let history = crate::parse_dividend_positions(positions, &id)?;
            (book.position_ledger(&history)?, String::new())
        }
        _ => return Err("Supply fixed shares or a dated position CSV.".into()),
    };
    let count = cutoff.map_or(events.len(), |known| {
        events.partition_point(|event| event.at <= known)
    });
    let cutoff = cutoff.map_or_else(String::new, |value| value.to_string());
    let mut result = format!(
        "marketweft-dividend-ledger\t{PROTOCOL_VERSION}\t{count}\nD\t{instrument}\t{cutoff}\t{mode}\t{fixed}\n"
    );
    write_ledger_rows(&mut result, &events[..count], true);
    Ok(result)
}

/// Reconstruct gross total-return evidence from bounded replay inputs.
pub fn session_total_returns_request(bytes: &[u8]) -> Result<String, String> {
    session_returns_request(
        bytes,
        "marketweft-session-total-returns",
        ReturnCashBasis::Gross,
    )
}

/// Reconstruct net session total-return evidence using dividend withholding reports.
pub fn session_net_total_returns_request(bytes: &[u8]) -> Result<String, String> {
    session_returns_request(
        bytes,
        "marketweft-session-net-total-returns",
        ReturnCashBasis::ReportedNet,
    )
}

fn session_returns_request(
    bytes: &[u8],
    protocol: &str,
    basis: ReturnCashBasis,
) -> Result<String, String> {
    if bytes.len() > MAX_SESSION_TOTAL_RETURN_REQUEST_BYTES {
        return Err("Session total returns request exceeds its byte limit.".into());
    }
    let request =
        std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 session total-return request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing session total-return request header.")?;
    let fields: Vec<_> = header.splitn(10, '\t').collect();
    let [tag, "1", calendar_len, split_len, dividend_len, interval, identity, currency, known] =
        fields.as_slice()
    else {
        return Err("Invalid session total-return protocol or version.".into());
    };
    if *tag != protocol {
        return Err("Invalid session total-return protocol or version.".into());
    }
    let length = |value: &str| {
        value
            .parse::<usize>()
            .map_err(|_| "Supply UTF-8 CSV byte lengths.")
    };
    let (calendar, payload) = payload.split_at_checked(length(calendar_len)?).ok_or(
        "The session calendar byte length is outside the payload or splits a UTF-8 character.",
    )?;
    let (splits, payload) = payload
        .split_at_checked(length(split_len)?)
        .ok_or("The split CSV byte length is outside the payload or splits a UTF-8 character.")?;
    let (dividends, bars) = payload.split_at_checked(length(dividend_len)?).ok_or(
        "The dividend CSV byte length is outside the payload or splits a UTF-8 character.",
    )?;
    let interval = interval
        .parse::<u32>()
        .map_err(|_| "Use a positive whole-second bar interval.")?;
    let (venue, symbol) = identity
        .split_once(':')
        .ok_or("Use a canonical VENUE:SYMBOL instrument.")?;
    let instrument = Instrument::new(venue, symbol)?;
    if instrument.to_string() != *identity {
        return Err("Use a canonical VENUE:SYMBOL instrument.".into());
    }
    let known = exact_utc(known).ok_or("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")?;
    let rows = crate::session_total_return::session_returns_at_basis(
        &crate::parse_sessions(calendar)?,
        &parse_csv(bars)?,
        crate::SessionTotalReturnQuery {
            instrument: &instrument,
            currency,
            interval_seconds: interval,
            known_through: known,
            splits_csv: (!splits.is_empty()).then_some(splits),
            dividends_csv: (!dividends.is_empty()).then_some(dividends),
        },
        basis,
    )?;
    let mut result = format!(
        "{protocol}\t{PROTOCOL_VERSION}\t{}\nS\t{instrument}\t{currency}\t{interval}\t{known}\n",
        rows.len()
    );
    for row in rows {
        write_session_total_return_row(&mut result, row);
    }
    Ok(result)
}

fn write_session_total_return_row(result: &mut String, row: crate::SessionTotalReturn) {
    write!(result, "R\t{}\t{}", row.trading_date, row.closed_at).unwrap();
    for close in [row.prior, row.current] {
        if let Some(value) = close {
            write!(result, "\t{}\t{}", value.at, value.ticks).unwrap();
        } else {
            result.push_str("\t\t");
        }
    }
    write!(
        result,
        "\t{}\t{}\t{}\t{}",
        row.split_numerator, row.split_denominator, row.split_count, row.dividend_count,
    )
    .unwrap();
    for value in [
        row.split_report_at.map(i128::from),
        row.dividend_report_at.map(i128::from),
        row.cash_ticks,
        row.percent,
        row.index_ticks,
    ] {
        result.push('\t');
        if let Some(value) = value {
            write!(result, "{value}").unwrap();
        }
    }
    writeln!(result, "\t{}", row.status.as_str()).unwrap();
}

/// Compare two bounded raw histories under the same calendar and observation cutoff.
pub fn session_total_return_comparison_request(bytes: &[u8]) -> Result<String, String> {
    compare_session_return_request(
        bytes,
        "marketweft-session-total-return-comparison",
        ReturnCashBasis::Gross,
    )
}

/// Compare net returns from two bounded raw histories and independent action reports.
pub fn session_net_total_return_comparison_request(bytes: &[u8]) -> Result<String, String> {
    compare_session_return_request(
        bytes,
        "marketweft-session-net-total-return-comparison",
        ReturnCashBasis::ReportedNet,
    )
}

fn compare_session_return_request(
    bytes: &[u8],
    protocol: &str,
    basis: ReturnCashBasis,
) -> Result<String, String> {
    if bytes.len() > MAX_SESSION_TOTAL_RETURN_COMPARISON_BYTES {
        return Err("Total-return comparison exceeds its byte limit.".into());
    }
    let request =
        std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 total-return comparison request.")?;
    let (header, mut payload) = request
        .split_once('\n')
        .ok_or("Missing total-return comparison request header.")?;
    let fields: Vec<_> = header.splitn(15, '\t').collect();
    let [tag, "1", calendar_bytes, interval, known, currency, series, series_splits, series_dividends, series_bars, benchmark, benchmark_splits, benchmark_dividends, benchmark_bars] =
        fields.as_slice()
    else {
        return Err("Invalid total-return comparison protocol or version.".into());
    };
    if *tag != protocol {
        return Err("Invalid total-return comparison protocol or version.".into());
    }
    let interval = interval
        .parse::<u32>()
        .map_err(|_| "Use a positive whole-second bar interval.")?;
    let known = exact_utc(known).ok_or("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")?;
    let instrument = |name: &str| {
        let (venue, symbol) = name
            .split_once(':')
            .ok_or("Use a canonical VENUE:SYMBOL instrument.")?;
        let id = Instrument::new(venue, symbol)?;
        if id.to_string() != name {
            return Err("Use a canonical VENUE:SYMBOL instrument.".into());
        }
        Ok::<_, String>(id)
    };
    let series_id = instrument(series)?;
    let benchmark_id = instrument(benchmark)?;
    let calendar = take_comparison_csv(&mut payload, calendar_bytes, MAX_CALENDAR_CSV_BYTES)?;
    let series_splits = take_comparison_csv(&mut payload, series_splits, 1024 * 1024)?;
    let series_dividends =
        take_comparison_csv(&mut payload, series_dividends, MAX_CASH_DIVIDEND_CSV_BYTES)?;
    let series_bars = take_comparison_csv(&mut payload, series_bars, MAX_INPUT_BYTES)?;
    let benchmark_splits = take_comparison_csv(&mut payload, benchmark_splits, 1024 * 1024)?;
    let benchmark_dividends = take_comparison_csv(
        &mut payload,
        benchmark_dividends,
        MAX_CASH_DIVIDEND_CSV_BYTES,
    )?;
    let benchmark_bars = take_comparison_csv(&mut payload, benchmark_bars, MAX_INPUT_BYTES)?;
    if !payload.is_empty() {
        return Err("The comparison request has trailing data.".into());
    }
    let rows = crate::session_total_return::compare_session_total_returns_at_basis(
        &crate::parse_sessions(calendar)?,
        interval,
        known,
        currency,
        crate::SessionTotalReturnSeries {
            instrument: &series_id,
            bars: &parse_csv(series_bars)?,
            splits_csv: (!series_splits.is_empty()).then_some(series_splits),
            dividends_csv: (!series_dividends.is_empty()).then_some(series_dividends),
        },
        crate::SessionTotalReturnSeries {
            instrument: &benchmark_id,
            bars: &parse_csv(benchmark_bars)?,
            splits_csv: (!benchmark_splits.is_empty()).then_some(benchmark_splits),
            dividends_csv: (!benchmark_dividends.is_empty()).then_some(benchmark_dividends),
        },
        basis,
    )?;
    let mut result = format!(
        "{protocol}\t{PROTOCOL_VERSION}\t{}\nS\t{series_id}\t{benchmark_id}\t{currency}\t{interval}\t{known}\n",
        rows.len()
    );
    for row in rows {
        write_session_total_return_row(&mut result, row.series);
        write_session_total_return_row(&mut result, row.benchmark);
        write_total_return_active(&mut result, row.active_percent);
    }
    Ok(result)
}

fn write_total_return_active(result: &mut String, active: Option<i128>) {
    result.push_str("A\t");
    if let Some(value) = active {
        write!(result, "{value}").unwrap();
    }
    result.push('\n');
}

/// Replay one or two bounded raw or provider price histories at the same observation cutoff.
pub fn observed_session_total_returns_request(bytes: &[u8]) -> Result<String, String> {
    observed_returns_request(
        bytes,
        "marketweft-observed-session-total-returns",
        ReturnCashBasis::Gross,
    )
}

/// Replay one or two observed price histories using reported withholding.
pub fn observed_session_net_total_returns_request(bytes: &[u8]) -> Result<String, String> {
    observed_returns_request(
        bytes,
        "marketweft-observed-session-net-total-returns",
        ReturnCashBasis::ReportedNet,
    )
}

fn observed_returns_request(
    bytes: &[u8],
    protocol: &str,
    basis: ReturnCashBasis,
) -> Result<String, String> {
    if bytes.len() > MAX_OBSERVED_SESSION_TOTAL_RETURN_BYTES {
        return Err("Observed total-return request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 total-return request.")?;
    let (header, mut payload) = request
        .split_once('\n')
        .ok_or("Missing observed total-return request header.")?;
    let fields: Vec<_> = header.splitn(17, '\t').collect();
    let [tag, "1", calendar_bytes, interval, known, currency, legs @ ..] = fields.as_slice() else {
        return Err("Invalid observed total-return protocol or version.".into());
    };
    if *tag != protocol {
        return Err("Invalid observed total-return protocol or version.".into());
    }
    let (series_fields, benchmark_fields) = match legs.len() {
        5 => (legs, None),
        10 => (&legs[..5], Some(&legs[5..])),
        _ => return Err("Provide one or two total-return price histories.".into()),
    };
    let interval = interval
        .parse::<u32>()
        .map_err(|_| "Use a positive whole-second bar interval.")?;
    let known = exact_utc(known).ok_or("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")?;
    let calendar = take_comparison_csv(&mut payload, calendar_bytes, MAX_CALENDAR_CSV_BYTES)?;
    let series = read_observed_return_leg(series_fields, &mut payload)?;
    let benchmark = benchmark_fields
        .map(|fields| read_observed_return_leg(fields, &mut payload))
        .transpose()?;
    if !payload.is_empty() {
        return Err("The observed total-return request has trailing data.".into());
    }
    let sessions = crate::parse_sessions(calendar)?;
    let (series_id, series) = (&series.instrument, series.as_series());
    if let Some(benchmark) = benchmark {
        let rows = crate::session_total_return::compare_observed_session_total_returns_at_basis(
            &sessions,
            interval,
            known,
            currency,
            series,
            benchmark.as_series(),
            basis,
        )?;
        let mut result = format!(
            "{protocol}\t{PROTOCOL_VERSION}\t{}\nS\t{series_id}\t{}\t{currency}\t{interval}\t{known}\n",
            rows.len(),
            benchmark.instrument,
        );
        for row in rows {
            write_observed_total_return_row(&mut result, row.series);
            write_observed_total_return_row(&mut result, row.benchmark);
            write_total_return_active(&mut result, row.active_percent);
        }
        return Ok(result);
    }
    let rows = crate::session_total_return::observed_session_total_returns_at_basis(
        &sessions,
        series.prices,
        crate::SessionTotalReturnQuery {
            instrument: series_id,
            currency,
            interval_seconds: interval,
            known_through: known,
            splits_csv: series.splits_csv,
            dividends_csv: series.dividends_csv,
        },
        basis,
    )?;
    let mut result = format!(
        "{protocol}\t{PROTOCOL_VERSION}\t{}\nS\t{series_id}\t\t{currency}\t{interval}\t{known}\n",
        rows.len(),
    );
    for row in rows {
        write_observed_total_return_row(&mut result, row);
    }
    Ok(result)
}

enum NativeReturnPrices {
    Raw(Vec<crate::Bar>),
    Provider(crate::ProviderHistory),
}

struct NativeObservedReturnLeg<'a> {
    instrument: Instrument,
    prices: NativeReturnPrices,
    splits: &'a str,
    dividends: &'a str,
}

impl NativeObservedReturnLeg<'_> {
    fn as_series(&self) -> crate::ObservedSessionTotalReturnSeries<'_> {
        crate::ObservedSessionTotalReturnSeries {
            instrument: &self.instrument,
            prices: match &self.prices {
                NativeReturnPrices::Raw(bars) => crate::SessionTotalReturnPriceSource::Raw(bars),
                NativeReturnPrices::Provider(history) => {
                    crate::SessionTotalReturnPriceSource::Provider(history)
                }
            },
            splits_csv: (!self.splits.is_empty()).then_some(self.splits),
            dividends_csv: (!self.dividends.is_empty()).then_some(self.dividends),
        }
    }
}

fn read_observed_return_leg<'a>(
    fields: &[&str],
    payload: &mut &'a str,
) -> Result<NativeObservedReturnLeg<'a>, String> {
    let [identity, kind, splits, dividends, prices] = fields else {
        return Err("Invalid total-return price history header.".into());
    };
    let (venue, symbol) = identity
        .split_once(':')
        .ok_or("Use a canonical VENUE:SYMBOL instrument.")?;
    let instrument = Instrument::new(venue, symbol)?;
    if instrument.to_string() != *identity {
        return Err("Use a canonical VENUE:SYMBOL instrument.".into());
    }
    let splits = take_comparison_csv(payload, splits, 1024 * 1024)?;
    let dividends = take_comparison_csv(payload, dividends, MAX_CASH_DIVIDEND_CSV_BYTES)?;
    let csv = take_comparison_csv(payload, prices, MAX_INPUT_BYTES)?;
    let prices = match *kind {
        "raw" => NativeReturnPrices::Raw(parse_csv(csv)?),
        "provider" => NativeReturnPrices::Provider(crate::ProviderHistory::parse(csv)?),
        _ => return Err("Use raw or provider total-return prices.".into()),
    };
    Ok(NativeObservedReturnLeg {
        instrument,
        prices,
        splits,
        dividends,
    })
}

fn write_observed_total_return_row(result: &mut String, row: crate::ObservedSessionTotalReturn) {
    write_session_total_return_row(result, row.row);
    result.push('P');
    for price in [row.prior_price_observation, row.current_price_observation] {
        if let Some(price) = price {
            let action = if price.withdrawn {
                "withdraw"
            } else {
                "upsert"
            };
            write!(
                result,
                "\t{}\t{}\t{action}",
                price.bar_at, price.observed_at
            )
            .unwrap();
        } else {
            result.push_str("\t\t\t");
        }
    }
    result.push('\n');
}

fn take_comparison_csv<'a>(
    payload: &mut &'a str,
    bytes: &str,
    maximum: usize,
) -> Result<&'a str, String> {
    let length = bytes
        .parse::<usize>()
        .ok()
        .filter(|length| *length <= maximum)
        .ok_or("Invalid comparison CSV byte length.")?;
    let (csv, rest) = payload
        .split_at_checked(length)
        .ok_or("Comparison CSV byte length exceeds the payload or splits a UTF-8 character.")?;
    *payload = rest;
    Ok(csv)
}

/// Group completed raw session returns by the trading weekday in the supplied calendar.
pub fn session_weekday_returns_request(bytes: &[u8]) -> Result<String, String> {
    const TAG: &str = "marketweft-session-weekday-returns";
    if bytes.len() > MAX_SESSION_WEEKDAY_REQUEST_BYTES {
        return Err("Session weekday returns request exceeds its byte limit.".into());
    }
    let request =
        std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 session weekday returns request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing session weekday returns request header.")?;
    let fields: Vec<_> = header.splitn(6, '\t').collect();
    let [TAG, "1", calendar_bytes, interval, known] = fields.as_slice() else {
        return Err("Invalid session weekday returns protocol or version.".into());
    };
    let calendar_bytes = calendar_bytes
        .parse::<usize>()
        .map_err(|_| "Supply the UTF-8 session calendar byte length.")?;
    let (calendar, bars) = payload.split_at_checked(calendar_bytes).ok_or(
        "The session calendar byte length is outside the payload or splits a UTF-8 character.",
    )?;
    let interval = interval
        .parse::<u32>()
        .map_err(|_| "Use a positive whole-second bar interval.")?;
    let known = exact_utc(known).ok_or("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")?;
    let report = crate::session_weekday_returns(
        &crate::parse_sessions(calendar)?,
        &parse_csv(bars)?,
        interval,
        known,
    )?;
    let mut result = format!(
        "{TAG}\t{PROTOCOL_VERSION}\t{}\nS\t{interval}\t{known}\n",
        report.sessions.len()
    );
    for (index, day) in report.weekdays.iter().enumerate() {
        write!(
            result,
            "W\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            index + 1,
            day.observed,
            day.unavailable,
            day.pending,
            day.positive,
            day.negative,
            day.unchanged,
        )
        .unwrap();
        let values = day.distribution.map(|stats| {
            [
                stats.minimum,
                stats.lower_quartile,
                stats.median,
                stats.upper_quartile,
                stats.maximum,
            ]
        });
        for value in values.map_or([None; 5], |sample| sample.map(Some)) {
            result.push('\t');
            if let Some(value) = value {
                write!(result, "{value}").unwrap();
            }
        }
        result.push('\n');
    }
    for row in report.sessions {
        write!(
            result,
            "R\t{}\t{}\t{}\t{}",
            row.trading_date,
            row.closed_at,
            row.weekday,
            u8::from(row.early_close)
        )
        .unwrap();
        for point in [row.prior, row.current] {
            if let Some(point) = point {
                write!(result, "\t{}\t{}", point.at, point.ticks).unwrap();
            } else {
                result.push_str("\t\t");
            }
        }
        result.push('\t');
        if let Some(percent) = row.percent {
            write!(result, "{percent}").unwrap();
        }
        result.push('\n');
    }
    Ok(result)
}

/// Compare observed volume with like-duration slots in past calendar sessions.
pub fn session_relative_volume_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_SESSION_VOLUME_REQUEST_BYTES {
        return Err("Session relative volume request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 session volume request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing session relative volume request header.")?;
    let mut fields = header.splitn(7, '\t');
    let [Some("marketweft-session-relative-volume"), Some("1"), Some(calendar_bytes), Some(interval), Some(lookback), Some(known), None] =
        std::array::from_fn(|_| fields.next())
    else {
        return Err("Invalid session relative volume protocol or version.".into());
    };
    let calendar_bytes = calendar_bytes
        .parse::<usize>()
        .map_err(|_| "Supply the UTF-8 session calendar byte length.")?;
    let (calendar, bars) = payload.split_at_checked(calendar_bytes).ok_or(
        "The session calendar byte length is outside the payload or splits a UTF-8 character.",
    )?;
    let interval = interval
        .parse::<u32>()
        .map_err(|_| "Use a positive whole-second bar interval.")?;
    let lookback = lookback
        .parse::<usize>()
        .map_err(|_| "Use a whole lookback of 1–10,000 sessions.")?;
    let known = exact_utc(known).ok_or("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")?;
    let sessions = crate::parse_sessions(calendar)?;
    let history = parse_csv(bars)?;
    let points = crate::session_relative_volume(&sessions, &history, interval, lookback, known)?;
    let mut result = format!(
        "marketweft-session-relative-volume\t{PROTOCOL_VERSION}\t{}\nS\t{interval}\t{lookback}\t{known}\n",
        points.len()
    );
    for point in points {
        let average = point
            .average_ticks
            .map_or_else(String::new, |value| value.to_string());
        let relative = point
            .relative_ticks
            .map_or_else(String::new, |value| value.to_string());
        writeln!(
            result,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{average}\t{relative}",
            point.bar_index,
            point.observed_at,
            point.offset_seconds,
            point.duration_seconds,
            point.previous_sessions,
            point.contributing_sessions,
            point.volume_ticks,
            point.baseline_sum_ticks
        )
        .unwrap();
    }
    Ok(result)
}

/// Aggregate observed trade volume and occupied time-price pairs at a historical cutoff.
pub fn recorded_price_profile_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_PRICE_PROFILE_REQUEST_BYTES {
        return Err("Price profile request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 price profile request.")?;
    let (header, csv) = request
        .split_once('\n')
        .ok_or("Missing price profile request header.")?;
    let fields: Vec<_> = header.splitn(10, '\t').collect();
    let ["marketweft-recorded-price-profile", "1", name, from, through, known, bracket, width, target] =
        fields.as_slice()
    else {
        return Err("Invalid price profile request or protocol version.".into());
    };
    let instrument = canonical_recorded_instrument(name)?;
    let (Some(from), Some(through), Some(known)) =
        (exact_utc(from), exact_utc(through), exact_utc(known))
    else {
        return Err("Price profile times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.".into());
    };
    let bracket = bracket
        .parse::<u32>()
        .map_err(|_| "Use a whole bracket interval in seconds.")?;
    let width = decimal(width).ok_or("Use a price increment with up to six fractional digits.")?;
    let target = target
        .parse::<u16>()
        .map_err(|_| "Use a value-area target from 1 to 10,000 basis points.")?;
    let tape = TradeTape::parse_aggressors(csv, &instrument)?;
    let profile = tape.price_profile(bracket, width, from, through, known, target)?;
    let mut result = format!(
        "marketweft-recorded-price-profile\t{PROTOCOL_VERSION}\t{}\nQ\t{instrument}\t{from}\t{through}\t{known}\t{bracket}\t{width}\n",
        profile.levels.len(),
    );
    write_price_profile(&mut result, &profile);
    Ok(result)
}

/// Read individual captured trades at an independent observation cutoff.
pub fn recorded_trade_prints_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_TRADE_PRINTS_REQUEST_BYTES {
        return Err("Trade prints request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 trade prints request.")?;
    let mut fields = request.splitn(4, '\n');
    let [Some("marketweft-recorded-trade-prints\t1"), Some(instrument), Some(known), Some(csv)] =
        std::array::from_fn(|_| fields.next())
    else {
        return Err("Invalid trade prints request or protocol version.".into());
    };
    let id = canonical_recorded_instrument(instrument)?;
    let cutoff = recorded_observation_cutoff(known)?;
    let tape = TradeTape::parse_execution(csv, &id)?;
    let rows = tape.recorded_prints(cutoff)?;
    let cutoff = cutoff.map_or_else(String::new, |value| value.to_string());
    let mut result = format!(
        "marketweft-recorded-trade-prints\t{PROTOCOL_VERSION}\t{}\nT\t{instrument}\t{cutoff}\n",
        rows.len(),
    );
    for row in rows {
        let side = match row.reported_side {
            AggressorSide::Buy => "buy",
            AggressorSide::Sell => "sell",
            AggressorSide::Unknown => "unknown",
        };
        writeln!(
            result,
            "{}\t{}\t{}\t{}\t{}\t{side}",
            row.executed_at, row.observed_at, row.sequence, row.price_ticks, row.size_ticks,
        )
        .unwrap();
    }
    Ok(result)
}

/// Aggregate recorded trades at an independent observation cutoff.
pub fn notional_bars_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_NOTIONAL_BARS_REQUEST_BYTES {
        return Err("Notional bars request exceeds its byte limit.".into());
    }
    let input = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 notional bars request.")?;
    let mut fields = input.splitn(5, '\n');
    let [Some("marketweft-notional-bars\t1"), Some(instrument), Some(target), Some(known), Some(csv)] =
        std::array::from_fn(|_| fields.next())
    else {
        return Err("Invalid notional bars request or protocol version.".into());
    };
    let id = canonical_recorded_instrument(instrument)?;
    let target = target
        .parse::<i64>()
        .map_err(|_| "Use a positive notional target in whole millionths.")?;
    let cutoff = recorded_observation_cutoff(known)?;
    let bars = TradeTape::parse_execution(csv, &id)?.notional_bars(target, cutoff)?;
    let cutoff = cutoff.map_or_else(String::new, |value| value.to_string());
    let mut report = format!(
        "marketweft-notional-bars\t{PROTOCOL_VERSION}\t{}\nT\t{instrument}\t{target}\t{cutoff}\n",
        bars.len()
    );
    for entry in bars {
        let bar = entry.bar;
        writeln!(
            report,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            bar.time,
            entry.available_at,
            entry.first_sequence,
            entry.last_sequence,
            entry.observed_trades,
            u8::from(entry.complete()),
            entry.gross_notional,
            bar.open,
            bar.high,
            bar.low,
            bar.close,
            bar.volume,
        )
        .unwrap();
    }
    Ok(report)
}

/// Calculate rolling observed downside deviation and listing risk.
pub fn listing_downside_risk_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_LISTING_RISK_REQUEST_BYTES {
        return Err("Listing risk request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 listing risk request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing listing risk request header.")?;
    let mut fields = header.split('\t');
    let [Some("marketweft-listing-downside-risk"), Some("1"), Some(membership_bytes), None] =
        std::array::from_fn(|_| fields.next())
    else {
        return Err("Invalid listing risk request or protocol version.".into());
    };
    let membership_bytes = membership_bytes
        .parse::<usize>()
        .map_err(|_| "Supply the membership CSV byte length.")?;
    let mut pieces = payload.splitn(6, '\n');
    let [Some(from_at), Some(through_at), Some(known_at)] =
        std::array::from_fn(|_| pieces.next().and_then(exact_utc))
    else {
        return Err("Use YYYY-MM-DDTHH:MM:SSZ listing risk cutoffs.".into());
    };
    let (left, right) = pieces
        .next()
        .and_then(|ids| ids.split_once('\t'))
        .filter(|(left, right)| left != right && valid_id(left) && valid_id(right))
        .ok_or("Supply two distinct listing IDs.")?;
    let mut fields = pieces.next().unwrap_or_default().split('\t');
    let [Some(interval_seconds), Some(window_periods), Some(volatility_periods), None] =
        std::array::from_fn(|_| fields.next())
    else {
        return Err("Supply an interval, a risk window and a volatility scale.".into());
    };
    let [Some(interval_seconds), Some(window_periods), Some(volatility_periods)] =
        [interval_seconds, window_periods, volatility_periods]
            .map(|value| value.parse::<u32>().ok())
    else {
        return Err(
            "Supply whole numbers for the interval, risk window and volatility scale.".into(),
        );
    };
    let (membership, closes) = pieces
        .next()
        .and_then(|csv| csv.split_at_checked(membership_bytes))
        .ok_or("Supply both membership and price CSV reports.")?;
    let universe = parse_universe(membership)?;
    let prices = PriceBook::parse(&universe, closes)?;
    let points = prices.listing_downside_risk(
        left,
        right,
        ListingRiskQuery {
            from_at,
            through_at,
            known_at,
            interval_seconds,
            window_periods,
            volatility_periods,
        },
    )?;
    let mut report = format!(
        "marketweft-listing-downside-risk\t{PROTOCOL_VERSION}\t{}\nH\t{from_at}\t{through_at}\t{known_at}\t{left}\t{right}\t{interval_seconds}\t{window_periods}\t{volatility_periods}\n",
        points.len(),
    );
    for point in points {
        let risk = point.risk;
        write!(
            report,
            "R\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            risk.from_at,
            risk.through_at,
            risk.expected_returns,
            risk.left_returns,
            risk.right_returns,
            risk.paired_returns,
            point.left_loss_returns,
            point.right_loss_returns,
        )
        .unwrap();
        for metric in [
            risk.left_volatility,
            risk.right_volatility,
            risk.correlation,
            point.left_downside,
            point.right_downside,
        ] {
            report.push('\t');
            if let Some(value) = metric {
                write!(report, "{value}").unwrap();
            }
        }
        report.push('\n');
    }
    Ok(report)
}

/// Estimate long-only portfolio weights from point-in-time common return intervals.
pub fn portfolio_allocation_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_PORTFOLIO_ALLOCATION_REQUEST_BYTES {
        return Err("Portfolio allocation request exceeds its byte limit.".into());
    }
    let input =
        std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 portfolio allocation request.")?;
    let (header, payload) = input
        .split_once('\n')
        .ok_or("Missing portfolio allocation request header.")?;
    let mut fields = header.splitn(5, '\t');
    let [Some("marketweft-portfolio-allocation"), Some(version), Some(membership), maximum, None] =
        std::array::from_fn(|_| fields.next())
    else {
        return Err("Invalid portfolio allocation request or protocol version.".into());
    };
    let maximum_weight = match (version, maximum) {
        ("1", None) => None,
        ("2", Some(weight)) => Some(
            weight
                .parse::<u16>()
                .map_err(|_| "Supply a whole basis-point maximum weight.")?,
        ),
        _ => return Err("Invalid portfolio allocation request or protocol version.".into()),
    };
    let membership_bytes = membership
        .parse()
        .map_err(|_| "Supply the membership CSV byte length.")?;
    let mut fields = payload.splitn(5, '\n');
    let [Some(from_at), Some(through_at), Some(known_at)] =
        std::array::from_fn(|_| fields.next().and_then(exact_utc))
    else {
        return Err("Use YYYY-MM-DDTHH:MM:SSZ portfolio allocation cutoffs.".into());
    };
    let interval_seconds = fields
        .next()
        .and_then(|value| value.parse().ok())
        .ok_or("Use a positive price interval.")?;
    let reports = fields
        .next()
        .ok_or("Supply portfolio listing IDs and CSV reports.")?;
    let query = crate::PortfolioVarianceQuery {
        from_at,
        through_at,
        known_at,
        interval_seconds,
    };
    let report = portfolio_allocation_report(reports, membership_bytes, query, maximum_weight)?;
    let maximum = maximum_weight.map_or_else(String::new, |value| format!("\t{value}"));
    Ok(format!(
        "marketweft-portfolio-allocation\t{version}\t{}\nT\t{from_at}\t{through_at}\t{known_at}\t{interval_seconds}{maximum}\n{}",
        report.listings.len(), portfolio_allocation_rows(&report)
    ))
}

/// Sample point-in-time joint return paths from supplied membership and close reports.
pub fn portfolio_scenarios_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_PORTFOLIO_SCENARIOS_REQUEST_BYTES {
        return Err("Portfolio scenarios request exceeds its byte limit.".into());
    }
    let request =
        std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 portfolio scenarios request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing portfolio scenarios request header.")?;
    let mut fields = header.split('\t');
    let (Some("marketweft-portfolio-scenarios"), Some("1"), Some(length), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err("Invalid portfolio scenarios request or protocol version.".into());
    };
    let membership_bytes = length
        .parse::<usize>()
        .map_err(|_| "Supply the membership CSV byte length.")?;
    let report = portfolio_scenario_report(payload, membership_bytes)?;
    Ok(format!(
        "marketweft-portfolio-scenarios\t{PROTOCOL_VERSION}\t{}\n{}",
        report.paths.len(),
        portfolio_scenario_rows(&report)
    ))
}

/// Replay visible economic reports through independent publication and knowledge times.
pub fn macro_calendar_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_MACRO_CALENDAR_REQUEST_BYTES {
        return Err("Macro calendar request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 macro calendar request.")?;
    let (header, csv) = request
        .split_once('\n')
        .ok_or("Missing macro calendar request header.")?;
    let fields: Vec<_> = header.splitn(5, '\t').collect();
    let ["marketweft-macro-calendar", "1", published, known] = fields.as_slice() else {
        return Err("Invalid macro calendar request or protocol version.".into());
    };
    let (count, rows) = macro_snapshot_rows(csv, published, known)?;
    Ok(format!(
        "marketweft-macro-calendar\t{PROTOCOL_VERSION}\t{count}\n{rows}"
    ))
}

/// Scan completed candles and return their exact closing and context observations.
pub fn candle_pattern_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_CANDLE_PATTERN_REQUEST_BYTES {
        return Err("Candle pattern request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 candle pattern request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing candle pattern request header.")?;
    let fields: Vec<_> = header.splitn(7, '\t').collect();
    let ["marketweft-candle-patterns", "1", selection, interval, known, calendar_length] =
        fields.as_slice()
    else {
        return Err("Invalid candle pattern request or protocol version.".into());
    };
    let interval = interval
        .parse::<u32>()
        .map_err(|_| "Use a whole bar interval in seconds.")?;
    let known = exact_utc(known).ok_or("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")?;
    let length = calendar_length
        .parse::<usize>()
        .map_err(|_| "Invalid session calendar byte length.")?;
    let (calendar, history) = payload
        .split_at_checked(length)
        .ok_or("Invalid session calendar byte length.")?;
    let hits = observed_candle_patterns(calendar, history, selection, interval, known)?;
    let mut result = format!(
        "marketweft-candle-patterns\t{PROTOCOL_VERSION}\t{}\nQ\t{selection}\t{interval}\t{known}\n",
        hits.len(),
    );
    for hit in hits {
        writeln!(
            result,
            "C\t{}\t{}\t{}\t{}\t{}\t{}",
            hit.kind,
            hit.bar_index,
            hit.context_start_index,
            hit.opened_at,
            hit.context_start_at,
            hit.observed_at,
        )
        .unwrap();
    }
    Ok(result)
}

fn return_closes(csv: &str, known: i64) -> Result<Vec<(i64, Option<i64>)>, String> {
    Ok(parse_csv(csv)?
        .into_iter()
        .take_while(|bar| bar.time <= known)
        .map(|bar| (bar.time, Some(bar.close)))
        .collect())
}

/// Rank observed adjacent-close returns against standard normal quantiles at a UTC cutoff.
pub fn normal_qq_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_NORMAL_QQ_REQUEST_BYTES {
        return Err("Normal Q–Q request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 Normal Q–Q request.")?;
    let (header, csv) = request
        .split_once('\n')
        .ok_or("Missing Normal Q–Q request header.")?;
    let mut fields = header.split('\t');
    let (Some("marketweft-normal-qq"), Some("1"), Some(known), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err("Invalid Normal Q–Q request or protocol version.".into());
    };
    let known = exact_utc(known).ok_or("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")?;
    let report = observed_normal_qq(&return_closes(csv, known)?)?;
    let mut output = format!(
        "marketweft-normal-qq\t{PROTOCOL_VERSION}\t{}\nQ\t{known}\nH\t{}\t{}\n",
        report.points.len(),
        report.unavailable,
        report.unchanged,
    );
    for point in report.points {
        writeln!(
            output,
            "P\t{}\t{}\t{}\t{}\t{}\t{}",
            point.quantile, point.percent, point.prior_at, point.prior_close, point.at, point.close,
        )
        .unwrap();
    }
    Ok(output)
}

/// Group observed adjacent close returns through an inclusive UTC cutoff.
pub fn return_distribution_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_RETURN_DISTRIBUTION_REQUEST_BYTES {
        return Err("Return distribution request exceeds its byte limit.".into());
    }
    let request =
        std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 return distribution request.")?;
    let (header, csv) = request
        .split_once('\n')
        .ok_or("Missing return distribution request header.")?;
    let fields: Vec<_> = header.splitn(5, '\t').collect();
    let ["marketweft-return-distribution", "1", known, width] = fields.as_slice() else {
        return Err("Invalid return distribution request or protocol version.".into());
    };
    let known = exact_utc(known).ok_or("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")?;
    let width = width
        .parse::<u32>()
        .map_err(|_| "Use a whole bin width in basis points.")?;
    let report = observed_return_distribution(width, &return_closes(csv, known)?)?;
    let mut result = format!(
        "marketweft-return-distribution\t{PROTOCOL_VERSION}\t{}\nQ\t{known}\t{width}\nH\t{}\t{}\t{}\n",
        report.bins.len(), report.pairs, report.unavailable, report.unchanged,
    );
    for bin in report.bins {
        writeln!(
            result,
            "B\t{}\t{}\t{}\t{}\t{}",
            bin.lower, bin.upper, bin.count, bin.first_at, bin.last_at
        )
        .unwrap();
    }
    Ok(result)
}

/// Return every requested UTC month and its supporting closes from the supplied history.
pub fn monthly_returns_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_MONTHLY_RETURNS_REQUEST_BYTES {
        return Err("Monthly returns request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 monthly returns request.")?;
    let (header, csv) = request
        .split_once('\n')
        .ok_or("Missing monthly returns request header.")?;
    let fields = header.splitn(6, '\t').collect::<Vec<_>>();
    let ["marketweft-monthly-returns", "1", first, last, cutoff] = fields.as_slice() else {
        return Err("Invalid monthly returns request or protocol version.".into());
    };
    let (first, last) = first
        .parse::<u16>()
        .ok()
        .zip(last.parse::<u16>().ok())
        .ok_or("Use whole first and last UTC calendar years.")?;
    let cutoff = exact_utc(cutoff).ok_or("Use a YYYY-MM-DDTHH:MM:SSZ observation cutoff.")?;
    let rows = crate::monthly_returns(first, last, cutoff, &parse_csv(csv)?)?;
    let mut output = format!(
        "marketweft-monthly-returns\t{PROTOCOL_VERSION}\t{}\n",
        rows.len()
    );
    for row in rows {
        let window = match row.window {
            crate::MonthWindow::Complete => "complete",
            crate::MonthWindow::MonthToDate => "month-to-date",
            crate::MonthWindow::Future => "future",
        };
        write!(output, "{}\t{}\t{window}", row.year, row.month).unwrap();
        for close in [row.prior, row.current] {
            if let Some(close) = close {
                write!(output, "\t{}\t{}", close.at, close.ticks).unwrap();
            } else {
                output.push_str("\t\t");
            }
        }
        let percent = row
            .percent
            .map_or_else(String::new, |value| value.to_string());
        writeln!(output, "\t{percent}").unwrap();
    }
    Ok(output)
}

fn scalar_plugin_payload(bytes: &[u8], limit: usize) -> Result<(&str, &[u8]), String> {
    if bytes.len() > limit {
        return Err("Scalar plugin request exceeds its byte limit.".into());
    }
    let newline = bytes
        .iter()
        .take(128)
        .position(|byte| *byte == b'\n')
        .ok_or("Missing scalar plugin request header.")?;
    let header = std::str::from_utf8(&bytes[..newline])
        .map_err(|_| "Use an ASCII scalar plugin request header.")?;
    Ok((header, &bytes[newline + 1..]))
}

/// Run a binary scalar module in the same bounded interpreter as the browser.
pub fn evaluate_scalar_plugin_request(bytes: &[u8]) -> Result<String, String> {
    let (header, module) = scalar_plugin_payload(bytes, MAX_SCALAR_PLUGIN_REQUEST_BYTES)?;
    let mut fields = header.split('\t');
    let (Some("marketweft-scalar-plugin"), Some("1"), Some(ticks), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err("Invalid scalar plugin request or protocol version.".into());
    };
    let ticks = ticks
        .parse::<i64>()
        .map_err(|_| "Scalar plugin input must fit a signed 64-bit integer.")?;
    let output = crate::evaluate_scalar_plugin(module, ticks)?;
    Ok(format!(
        "marketweft-scalar-plugin\t{PROTOCOL_VERSION}\t{output}\n"
    ))
}

/// Evaluate a binary module over an inclusive range of the supplied CSV closes.
pub fn evaluate_scalar_plugin_series_request(bytes: &[u8]) -> Result<String, String> {
    let (header, payload) = scalar_plugin_payload(bytes, MAX_SCALAR_PLUGIN_SERIES_REQUEST_BYTES)?;
    let fields = header.split('\t').collect::<Vec<_>>();
    let ["marketweft-scalar-series", "1", module_len, from, through] = fields.as_slice() else {
        return Err("Invalid scalar plugin series request or protocol version.".into());
    };
    let module_len = module_len
        .parse::<usize>()
        .ok()
        .filter(|size| *size <= crate::MAX_SCALAR_PLUGIN_BYTES)
        .ok_or("Invalid scalar plugin module length.")?;
    let (module, csv) = payload
        .split_at_checked(module_len)
        .ok_or("Truncated scalar plugin series module.")?;
    let (from, through) = from
        .parse::<i64>()
        .ok()
        .zip(through.parse::<i64>().ok())
        .ok_or("Use integer UTC seconds for scalar plugin closes.")?;
    let csv = std::str::from_utf8(csv).map_err(|_| "Use UTF-8 OHLCV for scalar plugin closes.")?;
    let rows = crate::evaluate_scalar_plugin_series(module, &parse_csv(csv)?, from, through)?;
    let mut output = format!(
        "marketweft-scalar-series\t{PROTOCOL_VERSION}\t{}\n",
        rows.len()
    );
    for row in rows {
        writeln!(output, "{}\t{}\t{}", row.time, row.close, row.value).unwrap();
    }
    Ok(output)
}

/// Return annual and quarterly financial evidence for independently dated cutoffs.
pub fn financial_snapshot_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_FINANCIAL_REQUEST_BYTES {
        return Err("Financial snapshot request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 financial request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing financial request header.")?;
    let fields = header.split('\t').collect::<Vec<_>>();
    let ["marketweft-financial", "1", length, issuer, at, known] = fields.as_slice() else {
        return Err("Invalid financial request or protocol version.".into());
    };
    let length = length
        .parse::<usize>()
        .ok()
        .filter(|size| *size <= MAX_FINANCIAL_CSV_BYTES)
        .ok_or("Invalid filing CSV length.")?;
    let (Some(at), Some(known)) = (exact_utc(at), exact_utc(known)) else {
        return Err("Use YYYY-MM-DDTHH:MM:SSZ UTC timestamps for valuation and knowledge.".into());
    };
    let (filings, caps) = payload
        .split_at_checked(length)
        .ok_or("Invalid filing CSV boundary.")?;
    let book = FinancialBook::parse(filings, caps)?;
    let rows = financial_rows(&book, issuer, at, known, true)?;
    Ok(format!(
        "marketweft-financial\t{PROTOCOL_VERSION}\t{issuer}\n{rows}"
    ))
}

/// Rank active listings against valuation evidence visible at independent cutoffs.
pub fn universe_valuation_request(bytes: &[u8]) -> Result<String, String> {
    valuation_request(bytes, false)
}

/// Group exact valuation ranks by the sectors visible at the valuation cutoff.
pub fn sector_valuation_request(bytes: &[u8]) -> Result<String, String> {
    valuation_request(bytes, true)
}

fn valuation_request(bytes: &[u8], grouped: bool) -> Result<String, String> {
    use crate::{ValuationScreenBasis, ValuationScreenMetric, ValuationScreenQuery};
    let (protocol, limit) = if grouped {
        (
            "marketweft-sector-valuation",
            MAX_SECTOR_VALUATION_REQUEST_BYTES,
        )
    } else {
        (
            "marketweft-universe-valuation",
            MAX_UNIVERSE_VALUATION_REQUEST_BYTES,
        )
    };
    if bytes.len() > limit {
        return Err("Universe valuation request exceeds its byte limit.".into());
    }
    let request =
        std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 universe valuation request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing universe valuation request header.")?;
    let fields: Vec<_> = header.splitn(12, '\t').collect();
    let [name, "1", rest @ ..] = fields.as_slice() else {
        return Err("Invalid universe valuation request or protocol version.".into());
    };
    if *name != protocol {
        return Err("Invalid universe valuation request or protocol version.".into());
    }
    let size = |field: &str, limit| {
        field
            .parse::<usize>()
            .ok()
            .filter(|length| *length <= limit && field.bytes().all(|b| b.is_ascii_digit()))
            .ok_or("Invalid universe valuation CSV byte length.")
    };
    let (sectors, fields, payload) = if grouped {
        let [sector_bytes, rest @ ..] = rest else {
            return Err("Supply the sector CSV length.".into());
        };
        let length = size(sector_bytes, MAX_SECTOR_CSV_BYTES)?;
        let (sectors, payload) = payload
            .split_at_checked(length)
            .ok_or("Invalid sector CSV boundary.")?;
        (Some(sectors), rest, payload)
    } else {
        (None, rest, payload)
    };
    let [membership, links, filings, caps, effective, known, metric, basis] = fields else {
        return Err("Invalid universe valuation request fields.".into());
    };
    let sizes = [
        size(membership, MAX_MEMBERSHIP_BYTES)?,
        size(links, MAX_FINANCIAL_CSV_BYTES)?,
        size(filings, MAX_FINANCIAL_CSV_BYTES)?,
    ];
    if sizes.iter().sum::<usize>() + size(caps, MAX_FINANCIAL_CSV_BYTES)? != payload.len() {
        return Err("Universe valuation CSV lengths do not match the payload.".into());
    }
    let [Some(effective_at), Some(known_at)] = [effective, known].map(|at| exact_utc(at)) else {
        return Err("Use YYYY-MM-DDTHH:MM:SSZ valuation and knowledge cutoffs.".into());
    };
    let query = ValuationScreenQuery {
        effective_at,
        known_at,
        metric: ValuationScreenMetric::parse(metric)?,
        basis: ValuationScreenBasis::parse(basis)?,
    };
    let (universe, rows) = match sectors {
        Some(sectors) => {
            crate::sector_valuation::sector_valuation_wire(payload, sizes, sectors, query)?
        }
        None => crate::universe_valuation::valuation_screen_wire(payload, sizes, query)?,
    };
    Ok(format!("{protocol}\t{PROTOCOL_VERSION}\t{universe}\nH\t{effective_at}\t{known_at}\t{metric}\t{basis}\n{rows}"))
}

/// Replay the visible option chain using independent effective and knowledge cutoffs.
pub fn option_snapshot_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_OPTION_REQUEST_BYTES {
        return Err("Option snapshot request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 option snapshot request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing option snapshot header.")?;
    let fields = header.split('\t').collect::<Vec<_>>();
    let ["marketweft-options", "1", length, effective_at, known_at, max_age] = fields.as_slice()
    else {
        return Err("Invalid option snapshot request or protocol version.".into());
    };
    let length = length
        .parse::<usize>()
        .ok()
        .filter(|size| *size <= MAX_OPTION_CSV_BYTES)
        .ok_or("Invalid underlying CSV length.")?;
    let (effective_at, known_at, max_age) = option_request_times(effective_at, known_at, max_age)?;
    let (underlying, quotes) = payload
        .split_at_checked(length)
        .ok_or("Invalid underlying CSV boundary.")?;
    let book = OptionBook::parse(underlying, quotes).map_err(|error| error.to_string())?;
    let source = book.underlying();
    let rows = option_snapshot_rows(book.snapshot(effective_at, known_at, max_age));
    Ok(format!(
        "marketweft-options\t{PROTOCOL_VERSION}\t{},{}\n{rows}",
        source.instrument, source.currency
    ))
}

/// Price a dated American contract or solve its observed midpoint.
pub fn american_option_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_AMERICAN_OPTION_REQUEST_BYTES {
        return Err("American option request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 American option request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing American option request header.")?;
    let fields = header.split('\t').collect::<Vec<_>>();
    let ["marketweft-american-option", "1", underlying_size, quote_size, contract_id, effective, known, age, steps, volatility, cash_mode] =
        fields.as_slice()
    else {
        return Err("Invalid American option request or protocol version.".into());
    };
    let length = |value: &str| {
        value
            .parse::<usize>()
            .ok()
            .filter(|size| *size <= MAX_OPTION_CSV_BYTES)
    };
    let underlying_size = length(underlying_size).ok_or("Invalid underlying CSV length.")?;
    let quote_size = length(quote_size).ok_or("Invalid option quotes CSV length.")?;
    if !valid_id(contract_id) {
        return Err("Select a valid American contract ID.".into());
    }
    let (effective_at, known_at, max_age) = option_request_times(effective, known, age)?;
    let steps = steps
        .parse::<u16>()
        .ok()
        .filter(|steps| (1..=MAX_AMERICAN_STEPS).contains(steps))
        .ok_or("Use 1 to 256 whole pricing steps.")?;
    let volatility = (!volatility.is_empty())
        .then(|| {
            volatility
                .parse::<f64>()
                .ok()
                .filter(|value| (0.0..=MAX_VOLATILITY).contains(value))
                .ok_or("Use annual volatility from 0 to 10.")
        })
        .transpose()?;
    let (underlying, payload) = payload
        .split_at_checked(underlying_size)
        .ok_or("Invalid underlying CSV boundary.")?;
    let (quotes, cash) = payload
        .split_at_checked(quote_size)
        .ok_or("Invalid option quotes CSV boundary.")?;
    let book = OptionBook::parse(underlying, quotes).map_err(|error| error.to_string())?;
    let source = book.underlying();
    let dividends = match *cash_mode {
        "cash" => Some(parse_dividends(cash, &source.instrument)?),
        "continuous" if cash.is_empty() => None,
        _ => return Err("Supply cash dividend reports only in cash mode.".into()),
    };
    let result = book.american_valuation(
        dividends.as_ref(),
        AmericanValuationRequest {
            contract_id,
            effective_at,
            known_at,
            max_age,
            steps,
            volatility,
        },
    );
    let mut output = format!(
        "marketweft-american-option\t{PROTOCOL_VERSION}\t{contract_id},{}\n",
        source.currency
    );
    match result {
        Ok(AmericanValuation { model, dividends }) => {
            writeln!(output, "value\t{}\t{}", model.price, model.volatility).unwrap();
            option_dividend_rows(&mut output, dividends);
        }
        Err(error) => writeln!(output, "{}", option_cash_status(error)?).unwrap(),
    }
    Ok(output)
}

fn option_request_times(
    effective: &str,
    known: &str,
    max_age: &str,
) -> Result<(i64, i64, u32), String> {
    let (Some(effective), Some(known)) = (exact_utc(effective), exact_utc(known)) else {
        return Err("Options times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.".into());
    };
    let max_age = max_age
        .parse()
        .map_err(|_| "Use a whole maximum quote age in seconds.")?;
    Ok((effective, known, max_age))
}

/// Evaluate one length-framed request and return UTC timestamps and integer ticks.
pub fn evaluate_formula_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err("Research request exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 research request.")?;
    let (header, payload) = request.split_once('\n').ok_or("Missing research header.")?;
    let mut fields = header.split('\t');
    let (Some("marketweft-research"), Some("1"), Some(source), Some(library), Some(cutoff), None) = (
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
    ) else {
        return Err("Invalid research request or protocol version.".into());
    };
    let source = source
        .parse::<usize>()
        .ok()
        .filter(|size| *size <= MAX_SOURCE_BYTES)
        .ok_or("Invalid research formula length.")?;
    let library = library
        .parse::<usize>()
        .ok()
        .filter(|size| *size <= MAX_FORMULA_LIBRARY_BYTES)
        .ok_or("Invalid research formula library length.")?;
    let cutoff = (!cutoff.is_empty())
        .then(|| cutoff.parse::<i64>())
        .transpose()
        .map_err(|_| "Use a whole UTC second for the observed cutoff.")?;
    let (source, payload) = payload
        .split_at_checked(source)
        .ok_or("Invalid research formula boundary.")?;
    let (library, csv) = payload
        .split_at_checked(library)
        .ok_or("Invalid research library boundary.")?;
    let formula = if library.is_empty() {
        Formula::compile(source)?
    } else {
        decode_formula_library(library)?.compile(source)?
    };
    let bars = parse_csv(csv)?;
    let time_end = cutoff.map_or(bars.len(), |end| {
        bars.partition_point(|row| row.time <= end)
    });
    let visible = &bars[..time_end];
    let values = formula.evaluate(visible)?;
    let mut output = format!("marketweft-research\t{PROTOCOL_VERSION}\t{FORMULA_VERSION}\n");
    for (bar, value) in visible.iter().zip(values) {
        let _ = write!(output, "{}\t", bar.time);
        if let Some(value) = value {
            let _ = write!(output, "{value}");
        }
        output.push('\n');
    }
    Ok(output)
}

/// Rank the effective membership using only closes and revisions known at the cutoff.
pub fn screen_universe_request(bytes: &[u8]) -> Result<String, String> {
    screen_request(bytes, false)
}

/// Return exact breadth counts followed by each ranked listing and its evidence.
pub fn screen_universe_report_request(bytes: &[u8]) -> Result<String, String> {
    screen_request(bytes, true)
}

const GROSS_RANK_PROTOCOL: &str = "marketweft-universe-total-return";
const NET_RANK_PROTOCOL: &str = "marketweft-universe-net-total-return";
const GROSS_RANK_COMPARISON_PROTOCOL: &str = "marketweft-universe-total-return-comparison";
const NET_RANK_COMPARISON_PROTOCOL: &str = "marketweft-universe-net-total-return-comparison";
const GROSS_SECTORS_PROTOCOL: &str = "marketweft-sector-total-return";
const NET_SECTORS_PROTOCOL: &str = "marketweft-sector-net-total-return";
const GROSS_SECTOR_COMPARISON_PROTOCOL: &str = "marketweft-sector-total-return-comparison";
const NET_SECTOR_COMPARISON_PROTOCOL: &str = "marketweft-sector-net-total-return-comparison";

/// Rank effective members by linked gross returns using observed closes and corporate reports.
pub fn screen_universe_total_return_request(bytes: &[u8]) -> Result<String, String> {
    universe_return_request(bytes, GROSS_RANK_PROTOCOL, ReturnCashBasis::Gross)
}

/// Rank effective members by linked cash returns after explicitly reported withholding.
pub fn screen_universe_net_total_return_request(bytes: &[u8]) -> Result<String, String> {
    universe_return_request(bytes, NET_RANK_PROTOCOL, ReturnCashBasis::ReportedNet)
}

fn universe_return_request(
    bytes: &[u8],
    protocol: &str,
    basis: ReturnCashBasis,
) -> Result<String, String> {
    let request = linked_screen_request(bytes, protocol, None)?;
    let (universe, rows) = total_return_screen_report(
        request.payload,
        request.sizes,
        request.times,
        request.currency,
        basis,
        None,
    )?;
    Ok(linked_screen_response(protocol, &universe, &request, &rows))
}

/// Compare linked gross rankings across two independent cutoff pairs.
pub fn compare_universe_total_return_request(bytes: &[u8]) -> Result<String, String> {
    universe_return_comparison_request(
        bytes,
        GROSS_RANK_COMPARISON_PROTOCOL,
        ReturnCashBasis::Gross,
    )
}

/// Compare linked net rankings across two independent cutoff pairs.
pub fn compare_universe_net_total_return_request(bytes: &[u8]) -> Result<String, String> {
    universe_return_comparison_request(
        bytes,
        NET_RANK_COMPARISON_PROTOCOL,
        ReturnCashBasis::ReportedNet,
    )
}

fn universe_return_comparison_request(
    bytes: &[u8],
    protocol: &str,
    basis: ReturnCashBasis,
) -> Result<String, String> {
    let request = linked_screen_request(bytes, protocol, None)?;
    let after = request.after.ok_or("Supply both comparison cutoffs.")?;
    let (universe, body) = crate::universe_total_return::comparison_report(
        request.payload,
        request.sizes,
        request.times,
        after,
        request.currency,
        basis,
    )?;
    Ok(linked_comparison_response(
        protocol, &universe, &request, after, &body,
    ))
}

/// Attribute exact gross total-return windows to point-in-time sectors.
pub fn sector_total_return_request(bytes: &[u8]) -> Result<String, String> {
    sector_return_request(bytes, GROSS_SECTORS_PROTOCOL, ReturnCashBasis::Gross)
}

/// Attribute point-in-time net return windows using reported dividend withholding.
pub fn sector_net_total_return_request(bytes: &[u8]) -> Result<String, String> {
    sector_return_request(bytes, NET_SECTORS_PROTOCOL, ReturnCashBasis::ReportedNet)
}

fn sector_return_request(
    bytes: &[u8],
    protocol: &str,
    basis: ReturnCashBasis,
) -> Result<String, String> {
    let request = linked_screen_request(bytes, protocol, Some(MAX_SECTOR_CSV_BYTES))?;
    let (membership, prices, query) = total_return_screen_sources(
        request.payload,
        request.sizes,
        request.times,
        request.currency,
    )?;
    let universe = parse_universe(membership)?;
    let book = PriceBook::parse(&universe, prices)?;
    let body = book.sector_total_return_wire(request.sectors, query, basis)?;
    Ok(linked_screen_response(
        protocol,
        universe.name(),
        &request,
        &body,
    ))
}

/// Compare two independently observed gross sector heatmaps using the same reports.
pub fn compare_sector_total_return_request(bytes: &[u8]) -> Result<String, String> {
    sector_return_comparison_request(
        bytes,
        GROSS_SECTOR_COMPARISON_PROTOCOL,
        ReturnCashBasis::Gross,
    )
}

/// Compare two net sector snapshots using only withholding visible at each cutoff.
pub fn compare_sector_net_total_return_request(bytes: &[u8]) -> Result<String, String> {
    sector_return_comparison_request(
        bytes,
        NET_SECTOR_COMPARISON_PROTOCOL,
        ReturnCashBasis::ReportedNet,
    )
}

fn sector_return_comparison_request(
    bytes: &[u8],
    protocol: &str,
    basis: ReturnCashBasis,
) -> Result<String, String> {
    let request = linked_screen_request(bytes, protocol, Some(MAX_SECTOR_CSV_BYTES))?;
    let after = request.after.ok_or("Supply both comparison cutoffs.")?;
    let (membership, prices, query) = total_return_screen_sources(
        request.payload,
        request.sizes,
        request.times,
        request.currency,
    )?;
    let universe = parse_universe(membership)?;
    let book = PriceBook::parse(&universe, prices)?;
    let body = book.compare_sector_returns_wire(request.sectors, query, after, basis)?;
    Ok(linked_comparison_response(
        protocol,
        universe.name(),
        &request,
        after,
        &body,
    ))
}

fn linked_comparison_response(
    protocol: &str,
    universe: &str,
    request: &LinkedScreenRequest<'_>,
    after: ScreenCutoff,
    body: &str,
) -> String {
    let [baseline, before_effective, before_known] = request.times;
    let ScreenCutoff {
        effective_at,
        known_at,
    } = after;
    format!(
        "{protocol}\t{PROTOCOL_VERSION}\t{universe}\nC\t{baseline}\t{before_effective}\t{before_known}\t{effective_at}\t{known_at}\t{}\n{body}",
        request.currency
    )
}

struct LinkedScreenRequest<'a> {
    payload: &'a str,
    sectors: &'a str,
    sizes: [usize; 4],
    times: [i64; 3],
    after: Option<ScreenCutoff>,
    currency: &'a str,
}

fn linked_screen_response(
    protocol: &str,
    universe: &str,
    request: &LinkedScreenRequest<'_>,
    body: &str,
) -> String {
    let [baseline, effective, known] = request.times;
    let currency = request.currency;
    format!("{protocol}\t{PROTOCOL_VERSION}\t{universe}\nH\t{baseline}\t{effective}\t{known}\t{currency}\n{body}")
}

fn linked_screen_request<'a>(
    bytes: &'a [u8],
    protocol: &str,
    sector_limit: Option<usize>,
) -> Result<LinkedScreenRequest<'a>, String> {
    let comparison = protocol.ends_with("-comparison");
    let max_bytes = match (comparison, sector_limit.is_some()) {
        (true, true) => MAX_GROSS_SECTOR_COMPARISON_REQUEST_BYTES,
        (true, false) => MAX_UNIVERSE_TOTAL_RETURN_COMPARISON_REQUEST_BYTES,
        (false, true) => MAX_GROSS_SECTOR_HEATMAP_REQUEST_BYTES,
        (false, false) => MAX_UNIVERSE_TOTAL_RETURN_REQUEST_BYTES,
    };
    if bytes.len() > max_bytes {
        return Err("Universe total-return request exceeds its byte limit.".into());
    }
    let request =
        std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 universe total-return request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing universe total-return request header.")?;
    let fields: Vec<_> = header.splitn(15, '\t').collect();
    let limits = sector_limit.into_iter().chain([
        MAX_MEMBERSHIP_BYTES,
        MAX_PRICE_BYTES,
        MAX_CALENDAR_CSV_BYTES,
        MAX_ACTION_CSV_BYTES,
        MAX_ACTION_CSV_BYTES,
    ]);
    let length_count = 5 + usize::from(sector_limit.is_some());
    let cutoff_count = if comparison { 5 } else { 3 };
    if fields.len() != 3 + length_count + cutoff_count || fields[0] != protocol || fields[1] != "1"
    {
        return Err("Invalid universe total-return request or protocol version.".into());
    }
    let (size_fields, cutoffs) = fields[2..].split_at(length_count);
    let read_length = |field: &str, limit: usize| {
        field
            .parse::<usize>()
            .ok()
            .filter(|size| *size <= limit && field.bytes().all(|byte| byte.is_ascii_digit()))
            .ok_or("Invalid universe total-return CSV byte length.")
    };
    let lengths: Vec<_> = size_fields
        .iter()
        .zip(limits)
        .map(|(field, cap)| read_length(field, cap))
        .collect::<Result<_, _>>()?;
    if lengths.iter().sum::<usize>() != payload.len() {
        return Err("Universe total-return CSV lengths do not match the payload.".into());
    }
    let (currency, cutoffs) = cutoffs.split_last().unwrap();
    let time =
        |at: &str| exact_utc(at).ok_or("Screen times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.");
    let times = [time(cutoffs[0])?, time(cutoffs[1])?, time(cutoffs[2])?];
    let after = if let [_, _, _, effective, known] = cutoffs {
        Some(ScreenCutoff {
            effective_at: time(effective)?,
            known_at: time(known)?,
        })
    } else {
        None
    };
    let (sectors, payload, csv_lengths) = if sector_limit.is_some() {
        let (sectors, payload) = payload
            .split_at_checked(lengths[0])
            .ok_or("Invalid sector CSV boundary.")?;
        (sectors, payload, &lengths[1..])
    } else {
        ("", payload, lengths.as_slice())
    };
    let sizes = csv_lengths[..4].try_into().unwrap();
    Ok(LinkedScreenRequest {
        payload,
        sectors,
        sizes,
        times,
        after,
        currency,
    })
}

fn screen_request_parts(bytes: &[u8]) -> Result<(&str, &str), String> {
    if bytes.len() > MAX_SCREEN_REQUEST_BYTES {
        return Err("Universe screen request exceeds its byte limit.".into());
    }
    std::str::from_utf8(bytes)
        .map_err(|_| "Use a UTF-8 universe screen request.")?
        .split_once('\n')
        .ok_or_else(|| "Missing universe screen header.".into())
}

fn screen_csvs<'a>(membership_bytes: &str, payload: &'a str) -> Result<(&'a str, &'a str), String> {
    let membership_bytes = membership_bytes
        .parse::<usize>()
        .ok()
        .filter(|size| *size <= MAX_MEMBERSHIP_BYTES)
        .ok_or("Invalid membership CSV length.")?;
    payload
        .split_at_checked(membership_bytes)
        .ok_or_else(|| "Invalid membership CSV boundary.".into())
}

/// Return exact close counts and cumulative net advances for completed UTC intervals.
pub fn market_breadth_series_request(bytes: &[u8]) -> Result<String, String> {
    let (header, payload) = screen_request_parts(bytes)?;
    let fields: Vec<_> = header.splitn(8, '\t').collect();
    let ["marketweft-breadth-series", "1", membership_bytes, from, through, known, interval] =
        fields.as_slice()
    else {
        return Err("Invalid market breadth series request or protocol version.".into());
    };
    let (Some(from), Some(through), Some(known)) =
        (exact_utc(from), exact_utc(through), exact_utc(known))
    else {
        return Err("Breadth series times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.".into());
    };
    let interval = interval
        .parse::<u32>()
        .ok()
        .filter(|value| *value > 0)
        .ok_or("Use a positive whole number for the breadth interval.")?;
    let (membership, prices) = screen_csvs(membership_bytes, payload)?;
    let universe = parse_universe(membership)?;
    let prices = PriceBook::parse(&universe, prices)?;
    let points = prices.market_breadth_series(from, through, known, interval)?;
    let mut result = format!(
        "marketweft-breadth-series\t{PROTOCOL_VERSION}\t{}\n",
        universe.name()
    );
    write_breadth_series(&mut result, &points);
    Ok(result)
}

/// Return sector, price and weight evidence using only reports known at one cutoff.
pub fn sector_heatmap_request(bytes: &[u8]) -> Result<String, String> {
    sector_request(bytes, "marketweft-sector-heatmap")
}

/// Compare complete sector heatmaps at two independently observed cutoffs.
pub fn compare_sector_heatmaps_request(bytes: &[u8]) -> Result<String, String> {
    sector_request(bytes, "marketweft-sector-comparison")
}

fn sector_request(bytes: &[u8], protocol: &str) -> Result<String, String> {
    if bytes.len() > MAX_SECTOR_REQUEST_BYTES {
        return Err("Sector request exceeds its byte limit.".into());
    }
    let (header, payload) = std::str::from_utf8(bytes)
        .map_err(|_| "Use a UTF-8 sector request.")?
        .split_once('\n')
        .ok_or("Missing sector request header.")?;
    let fields: Vec<_> = header.splitn(10, '\t').collect();
    let [kind, "1", membership, prices, baseline, cutoffs @ ..] = fields.as_slice() else {
        return Err("Invalid sector request or protocol version.".into());
    };
    let expected_cutoffs = if protocol == "marketweft-sector-heatmap" {
        2
    } else {
        4
    };
    if *kind != protocol || cutoffs.len() != expected_cutoffs {
        return Err("Invalid sector request or protocol version.".into());
    }
    let size = |value: &str, limit: usize| {
        value
            .parse::<usize>()
            .ok()
            .filter(|count| *count <= limit)
            .ok_or("Invalid sector request CSV length.")
    };
    let (membership, prices, metadata) = heatmap_sources(
        payload,
        size(membership, MAX_MEMBERSHIP_BYTES)?,
        size(prices, MAX_PRICE_BYTES)?,
    )?;
    let time = |value: &str| {
        exact_utc(value).ok_or("Sector times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.")
    };
    let baseline = time(baseline)?;
    let cutoff = |effective, known| -> Result<ScreenCutoff, &str> {
        Ok(ScreenCutoff {
            effective_at: time(effective)?,
            known_at: time(known)?,
        })
    };
    let universe = parse_universe(membership)?;
    let prices = PriceBook::parse(&universe, prices)?;
    let mut output = format!("{protocol}\t{PROTOCOL_VERSION}\t{}\n", universe.name());
    match cutoffs {
        [effective, known] => append_heatmap(
            &mut output,
            prices.heatmap(metadata, baseline, time(effective)?, time(known)?)?,
        ),
        [old_effective, old_known, new_effective, new_known] => {
            let comparison = prices.compare_heatmaps(
                metadata,
                baseline,
                cutoff(old_effective, old_known)?,
                cutoff(new_effective, new_known)?,
            )?;
            append_heatmap(&mut output, comparison.before);
            output.push('\n');
            append_heatmap(&mut output, comparison.after);
        }
        _ => return Err("Invalid sector request cutoffs.".into()),
    }
    Ok(output)
}

fn screen_request(bytes: &[u8], include_breadth: bool) -> Result<String, String> {
    let protocol = if include_breadth {
        "marketweft-screen-report"
    } else {
        "marketweft-screen"
    };
    let (header, payload) = screen_request_parts(bytes)?;
    let mut fields = header.split('\t');
    let (
        Some(identifier),
        Some("1"),
        Some(membership),
        Some(baseline),
        Some(effective),
        Some(known),
        None,
    ) = (
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
    )
    else {
        return Err("Invalid universe screen request or protocol version.".into());
    };
    if identifier != protocol {
        return Err("Invalid universe screen request or protocol version.".into());
    }
    let (membership, closes) = screen_csvs(membership, payload)?;
    let (Some(baseline_at), Some(effective_at), Some(known_at)) =
        (exact_utc(baseline), exact_utc(effective), exact_utc(known))
    else {
        return Err("Screen times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.".into());
    };
    let universe = parse_universe(membership)?;
    let prices = PriceBook::parse(&universe, closes)?;
    let rows = prices.screen(baseline_at, effective_at, known_at)?;
    let mut output = format!("{protocol}\t{PROTOCOL_VERSION}\t{}\n", universe.name());
    if include_breadth {
        write_market_breadth(&mut output, &rows);
    }
    for row in rows {
        let listing = row.listing;
        write!(
            output,
            "{}\t{}\t{}\t{}\t{}\t",
            listing.listing_id,
            listing.instrument,
            listing.change_id,
            listing.effective_at,
            listing.observed_at,
        )
        .unwrap();
        if let (Some(rank), Some(change)) = (row.rank, row.return_units) {
            write!(output, "{rank}\t{change}").unwrap();
        } else {
            output.push('\t');
        }
        for price in [row.baseline, row.current] {
            output.push('\t');
            if let Some(price) = price {
                write!(output, "{}\t{}", price.ticks, price.observed_at).unwrap();
            } else {
                output.push('\t');
            }
        }
        crate::screen::append_withdrawal_times(
            &mut output,
            &[row.baseline_withdrawn_at, row.current_withdrawn_at],
        );
        output.push('\n');
    }
    Ok(output)
}

/// Compare two independently observed effective memberships using the same exact baseline.
pub fn compare_universe_ranks_request(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_RANK_COMPARISON_REQUEST_BYTES {
        return Err("Universe rank comparison exceeds its byte limit.".into());
    }
    let request = std::str::from_utf8(bytes).map_err(|_| "Use a UTF-8 rank comparison request.")?;
    let (header, payload) = request
        .split_once('\n')
        .ok_or("Missing rank comparison request header.")?;
    let fields: Vec<_> = header.split('\t').collect();
    let ["marketweft-rank-comparison", "1", length, baseline, before_effective, before_known, after_effective, after_known] =
        fields.as_slice()
    else {
        return Err("Invalid rank comparison request or protocol version.".into());
    };
    let membership_size = length
        .parse::<usize>()
        .ok()
        .filter(|size| *size <= MAX_MEMBERSHIP_BYTES)
        .ok_or("Invalid membership CSV length.")?;
    let time = |value: &str| {
        exact_utc(value).ok_or("Screen times require YYYY-MM-DDTHH:MM:SSZ UTC timestamps.")
    };
    let before = ScreenCutoff {
        effective_at: time(before_effective)?,
        known_at: time(before_known)?,
    };
    let after = ScreenCutoff {
        effective_at: time(after_effective)?,
        known_at: time(after_known)?,
    };
    let (membership, closes) = payload
        .split_at_checked(membership_size)
        .ok_or("Invalid membership CSV boundary.")?;
    let universe = parse_universe(membership)?;
    let prices = PriceBook::parse(&universe, closes)?;
    let rows = prices.compare_ranks(time(baseline)?, before, after)?;
    let mut output = format!(
        "marketweft-rank-comparison\t{PROTOCOL_VERSION}\t{}\n",
        universe.name()
    );
    append_rank_comparison_rows(&mut output, rows);
    Ok(output)
}

pub(crate) fn append_rank_comparison_rows(text: &mut String, rows: Vec<ScreenComparisonRow<'_>>) {
    for row in rows {
        write!(
            text,
            "{}\t{}",
            row.listing.listing_id, row.listing.instrument
        )
        .unwrap();
        for leg in [&row.before, &row.after] {
            text.push('\t');
            crate::screen::append_membership_evidence(text, leg.membership);
            text.push('\t');
            if let Some(rank) = leg.rank {
                write!(text, "{rank}").unwrap();
            }
            text.push('\t');
            if let Some(value) = leg.return_units {
                write!(text, "{value}").unwrap();
            }
            for close in [leg.baseline, leg.current] {
                text.push('\t');
                if let Some(close) = close {
                    write!(text, "{},{}", close.ticks, close.observed_at).unwrap();
                }
            }
        }
        text.push('\t');
        if let Some(delta) = row.rank_move {
            write!(text, "{delta}").unwrap();
        }
        crate::screen::append_withdrawal_times(
            text,
            &[
                row.before.baseline_withdrawn_at,
                row.before.current_withdrawn_at,
                row.after.baseline_withdrawn_at,
                row.after.current_withdrawn_at,
            ],
        );
        text.push('\n');
    }
}
