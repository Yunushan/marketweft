use marketweft_core::research::{
    american_option_request, candle_pattern_request, compare_sector_heatmaps_request,
    compare_sector_net_total_return_request, compare_sector_total_return_request,
    compare_universe_net_total_return_request, compare_universe_ranks_request,
    compare_universe_total_return_request, dividend_ledger_request, equity_concentration_request,
    equity_target_drift_request, evaluate_formula_request, evaluate_scalar_plugin_request,
    evaluate_scalar_plugin_series_request, financial_snapshot_request,
    listing_downside_risk_request, macro_calendar_request, market_breadth_series_request,
    monthly_returns_request, normal_qq_request, notional_bars_request,
    observed_session_net_total_returns_request, observed_session_total_returns_request,
    option_snapshot_request, portfolio_allocation_request, portfolio_fx_request,
    portfolio_scenarios_request, recorded_price_profile_request, recorded_trade_markouts_request,
    recorded_trade_prints_request, return_distribution_request,
    screen_universe_net_total_return_request, screen_universe_report_request,
    screen_universe_request, screen_universe_total_return_request, sector_heatmap_request,
    sector_net_total_return_request, sector_total_return_request, sector_valuation_request,
    session_net_total_return_comparison_request, session_net_total_returns_request,
    session_relative_volume_request, session_total_return_comparison_request,
    session_total_returns_request, session_weekday_returns_request, universe_valuation_request,
    MAX_AMERICAN_OPTION_REQUEST_BYTES, MAX_CANDLE_PATTERN_REQUEST_BYTES,
    MAX_DIVIDEND_LEDGER_REQUEST_BYTES, MAX_EQUITY_CONCENTRATION_REQUEST_BYTES,
    MAX_EQUITY_TARGET_REQUEST_BYTES, MAX_FINANCIAL_REQUEST_BYTES,
    MAX_GROSS_SECTOR_COMPARISON_REQUEST_BYTES, MAX_GROSS_SECTOR_HEATMAP_REQUEST_BYTES,
    MAX_LISTING_RISK_REQUEST_BYTES, MAX_MACRO_CALENDAR_REQUEST_BYTES,
    MAX_MONTHLY_RETURNS_REQUEST_BYTES, MAX_NORMAL_QQ_REQUEST_BYTES,
    MAX_NOTIONAL_BARS_REQUEST_BYTES, MAX_OBSERVED_SESSION_TOTAL_RETURN_BYTES,
    MAX_OPTION_REQUEST_BYTES, MAX_PORTFOLIO_ALLOCATION_REQUEST_BYTES,
    MAX_PORTFOLIO_FX_REQUEST_BYTES, MAX_PORTFOLIO_SCENARIOS_REQUEST_BYTES,
    MAX_PRICE_PROFILE_REQUEST_BYTES, MAX_RANK_COMPARISON_REQUEST_BYTES, MAX_REQUEST_BYTES,
    MAX_RETURN_DISTRIBUTION_REQUEST_BYTES, MAX_SCALAR_PLUGIN_REQUEST_BYTES,
    MAX_SCALAR_PLUGIN_SERIES_REQUEST_BYTES, MAX_SCREEN_REQUEST_BYTES, MAX_SECTOR_REQUEST_BYTES,
    MAX_SECTOR_VALUATION_REQUEST_BYTES, MAX_SESSION_TOTAL_RETURN_COMPARISON_BYTES,
    MAX_SESSION_TOTAL_RETURN_REQUEST_BYTES, MAX_SESSION_VOLUME_REQUEST_BYTES,
    MAX_SESSION_WEEKDAY_REQUEST_BYTES, MAX_TRADE_MARKOUTS_REQUEST_BYTES,
    MAX_TRADE_PRINTS_REQUEST_BYTES, MAX_UNIVERSE_TOTAL_RETURN_COMPARISON_REQUEST_BYTES,
    MAX_UNIVERSE_TOTAL_RETURN_REQUEST_BYTES, MAX_UNIVERSE_VALUATION_REQUEST_BYTES,
    PROTOCOL_VERSION,
};
use std::io::{self, Read, Write};

type ResearchOperation = fn(&[u8]) -> Result<String, String>;

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next();
    let (evaluate, max_bytes): (ResearchOperation, usize) = match (command, args.next()) {
        (None, None) => (evaluate_formula_request, MAX_REQUEST_BYTES),
        (Some(command), None) if command == "screen" => (screen_universe_request, MAX_SCREEN_REQUEST_BYTES),
        (Some(command), None) if command == "universe-total-return-compare" => (compare_universe_total_return_request, MAX_UNIVERSE_TOTAL_RETURN_COMPARISON_REQUEST_BYTES),
        (Some(command), None) if command == "universe-net-total-return-compare" => (compare_universe_net_total_return_request, MAX_UNIVERSE_TOTAL_RETURN_COMPARISON_REQUEST_BYTES),
        (Some(command), None) if command == "universe-total-return" => (screen_universe_total_return_request, MAX_UNIVERSE_TOTAL_RETURN_REQUEST_BYTES),
        (Some(command), None) if command == "universe-net-total-return" => (screen_universe_net_total_return_request, MAX_UNIVERSE_TOTAL_RETURN_REQUEST_BYTES),
        (Some(command), None) if command == "screen-report" => (screen_universe_report_request, MAX_SCREEN_REQUEST_BYTES),
        (Some(command), None) if command == "breadth-series" => (market_breadth_series_request, MAX_SCREEN_REQUEST_BYTES),
        (Some(command), None) if command == "sector-total-return" => (sector_total_return_request, MAX_GROSS_SECTOR_HEATMAP_REQUEST_BYTES),
        (Some(command), None) if command == "sector-net-total-return" => (sector_net_total_return_request, MAX_GROSS_SECTOR_HEATMAP_REQUEST_BYTES),
        (Some(command), None) if command == "sector-net-total-return-compare" => (compare_sector_net_total_return_request, MAX_GROSS_SECTOR_COMPARISON_REQUEST_BYTES),
        (Some(command), None) if command == "sector-total-return-compare" => (compare_sector_total_return_request, MAX_GROSS_SECTOR_COMPARISON_REQUEST_BYTES),
        (Some(command), None) if command == "sector-heatmap" => (sector_heatmap_request, MAX_SECTOR_REQUEST_BYTES),
        (Some(command), None) if command == "sector-compare" => (compare_sector_heatmaps_request, MAX_SECTOR_REQUEST_BYTES),
        (Some(command), None) if command == "rank-compare" => (compare_universe_ranks_request, MAX_RANK_COMPARISON_REQUEST_BYTES),
        (Some(command), None) if command == "financial" => (financial_snapshot_request, MAX_FINANCIAL_REQUEST_BYTES),
        (Some(command), None) if command == "universe-valuation" => (universe_valuation_request, MAX_UNIVERSE_VALUATION_REQUEST_BYTES),
        (Some(command), None) if command == "sector-valuation" => (sector_valuation_request, MAX_SECTOR_VALUATION_REQUEST_BYTES),
        (Some(command), None) if command == "options" => (option_snapshot_request, MAX_OPTION_REQUEST_BYTES),
        (Some(command), None) if command == "american-option" => (american_option_request, MAX_AMERICAN_OPTION_REQUEST_BYTES),
        (Some(command), None) if command == "scalar-plugin" => (evaluate_scalar_plugin_request, MAX_SCALAR_PLUGIN_REQUEST_BYTES),
        (Some(command), None) if command == "scalar-plugin-series" => (evaluate_scalar_plugin_series_request, MAX_SCALAR_PLUGIN_SERIES_REQUEST_BYTES),
        (Some(command), None) if command == "monthly-returns" => (monthly_returns_request, MAX_MONTHLY_RETURNS_REQUEST_BYTES),
        (Some(command), None) if command == "normal-qq" => (normal_qq_request, MAX_NORMAL_QQ_REQUEST_BYTES),
        (Some(command), None) if command == "return-distribution" => (return_distribution_request, MAX_RETURN_DISTRIBUTION_REQUEST_BYTES),
        (Some(command), None) if command == "candle-patterns" => (candle_pattern_request, MAX_CANDLE_PATTERN_REQUEST_BYTES),
        (Some(command), None) if command == "macro-calendar" => (macro_calendar_request, MAX_MACRO_CALENDAR_REQUEST_BYTES),
        (Some(command), None) if command == "notional-bars" => (notional_bars_request, MAX_NOTIONAL_BARS_REQUEST_BYTES),
        (Some(command), None) if command == "trade-prints" => (recorded_trade_prints_request, MAX_TRADE_PRINTS_REQUEST_BYTES),
        (Some(command), None) if command == "price-profile" => (recorded_price_profile_request, MAX_PRICE_PROFILE_REQUEST_BYTES),
        (Some(command), None) if command == "trade-markouts" => (recorded_trade_markouts_request, MAX_TRADE_MARKOUTS_REQUEST_BYTES),
        (Some(command), None) if command == "dividend-ledger" => (dividend_ledger_request, MAX_DIVIDEND_LEDGER_REQUEST_BYTES),
        (Some(command), None) if command == "session-net-total-returns" => (session_net_total_returns_request, MAX_SESSION_TOTAL_RETURN_REQUEST_BYTES),
        (Some(command), None) if command == "session-total-returns" => (session_total_returns_request, MAX_SESSION_TOTAL_RETURN_REQUEST_BYTES),
        (Some(command), None) if command == "session-total-return-comparison" => (session_total_return_comparison_request, MAX_SESSION_TOTAL_RETURN_COMPARISON_BYTES),
        (Some(command), None) if command == "session-net-total-return-comparison" => (session_net_total_return_comparison_request, MAX_SESSION_TOTAL_RETURN_COMPARISON_BYTES),
        (Some(command), None) if command == "observed-session-total-returns" => (observed_session_total_returns_request, MAX_OBSERVED_SESSION_TOTAL_RETURN_BYTES),
        (Some(command), None) if command == "observed-session-net-total-returns" => (observed_session_net_total_returns_request, MAX_OBSERVED_SESSION_TOTAL_RETURN_BYTES),
        (Some(command), None) if command == "session-weekday-returns" => (session_weekday_returns_request, MAX_SESSION_WEEKDAY_REQUEST_BYTES),
        (Some(command), None) if command == "session-relative-volume" => (session_relative_volume_request, MAX_SESSION_VOLUME_REQUEST_BYTES),
        (Some(command), None) if command == "listing-downside-risk" => (listing_downside_risk_request, MAX_LISTING_RISK_REQUEST_BYTES),
        (Some(command), None) if command == "portfolio-allocation" => (portfolio_allocation_request, MAX_PORTFOLIO_ALLOCATION_REQUEST_BYTES),
        (Some(command), None) if command == "portfolio-scenarios" => (portfolio_scenarios_request, MAX_PORTFOLIO_SCENARIOS_REQUEST_BYTES),
        (Some(command), None) if command == "portfolio-fx" => (portfolio_fx_request, MAX_PORTFOLIO_FX_REQUEST_BYTES),
        (Some(command), None) if command == "equity-concentration" => (equity_concentration_request, MAX_EQUITY_CONCENTRATION_REQUEST_BYTES),
        (Some(command), None) if command == "equity-target-drift" => (equity_target_drift_request, MAX_EQUITY_TARGET_REQUEST_BYTES),
        (Some(command), None) if command == "--version" => {
            println!("marketweft-research {PROTOCOL_VERSION}");
            return Ok(());
        }
        _ => return Err("Use stdin for formula evaluation, screen for universe screening, universe-total-return for linked gross return ranks, universe-net-total-return for net ranks with reported withholding, universe-total-return-compare and universe-net-total-return-compare for two linked ranking cutoffs, screen-report for market breadth, breadth-series for cumulative market breadth, rank-compare for rank comparisons, sector-heatmap for sector breadth and weights, sector-total-return for gross sector attribution, sector-net-total-return for reported net sector attribution, sector-total-return-compare for two gross sector cutoffs, sector-net-total-return-compare for two net sector cutoffs, sector-compare for two sector cutoffs, financial for financial snapshots, universe-valuation for point-in-time valuation ranks, sector-valuation for valuation by historical sector, options for option snapshots, american-option to price or solve an American contract, scalar-plugin for one Wasm input, scalar-plugin-series for observed closes, monthly-returns for the UTC returns calendar, normal-qq for ranked returns and quantiles, return-distribution for signed adjacent-close bins, candle-patterns for observed candle scans, macro-calendar for economic release snapshots, notional-bars for recorded trade bars, trade-prints for individual recorded trades, price-profile for volume and time-price profiles, trade-markouts for execution-to-quote markouts, dividend-ledger for recorded cash distributions, session-relative-volume for comparable observed volume, session-weekday-returns for trading-date return distributions, session-total-returns for linked gross returns, session-net-total-returns for linked returns after reported withholding, session-total-return-comparison for gross benchmark comparisons, session-net-total-return-comparison for net benchmark comparisons, observed-session-total-returns for gross returns with provider price evidence, observed-session-net-total-returns for net returns with provider price evidence, listing-downside-risk for rolling listing risk, portfolio-scenarios for joint return paths, portfolio-allocation for minimum-variance estimates, portfolio-fx for currency translation, equity-concentration for gross share weights, equity-target-drift for allocation targets, or --version.".into()),
    };
    let mut bytes = Vec::new();
    io::stdin()
        .lock()
        .take((max_bytes + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Could not read the research request: {error}"))?;
    let output = evaluate(&bytes)?;
    io::stdout()
        .lock()
        .write_all(output.as_bytes())
        .map_err(|error| format!("Could not write the research result: {error}"))
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
