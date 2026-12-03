# Local MCP research

MarketWeft exposes historical formulas, point-in-time universe screening and rank comparisons, monthly returns, economic releases, recorded notional bars and individual trade prints, portfolio scenarios, minimum-variance allocation, FX conversion, equity concentration, equity target drift, financial snapshots and option-chain snapshots through a local Model Context Protocol server. Install the Python SDK and configure your MCP client to start the server with the native research executable for your system. The subprocess communicates over standard input and output. [Python SDK](../packages/python-research/README.md) · [MCP stdio transport](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)

```json
{
  "mcpServers": {
    "marketweft": {
      "command": "python",
      "args": [
        "-m", "marketweft_research.mcp",
        "--engine", "/absolute/path/to/marketweft-research"
      ]
    }
  }
}
```

On Windows, use the absolute path to `marketweft-research.exe`. The configuration shown uses the common `mcpServers` format. Apply the same command and arguments in clients that use a different configuration format.

The read-only `evaluate_historical_formula` tool accepts CSV contents as `history_csv` and an expression as `formula`. To reproduce a cutoff, pass an inclusive UTC timestamp in seconds as `observed_through`. The optional `functions` field accepts ordered custom definitions. Tool arguments contain the supplied history, and the configured native executable performs the calculations. [MCP tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools).

Results include formula language version, total observed rows and a page of timestamped exact values. Each `value_ticks` is a decimal string denoting integer millionths, or `null` when unavailable. Reuse the same formula, inputs and cutoff with the returned `next_offset` to request another page. The default page contains at most 200 rows, with a maximum of 1,000. Requests are capped at 16 MiB per message. The formula and CSV keep their existing 2,048-byte and 8 MiB limits. The CLI accepts `--timeout` to set the native calculation deadline in seconds.

## Cumulative market breadth

Call `market_breadth_series_as_of` with `membership_csv`, `prices_csv`, exact `from_at`, `through_at` and `known_at` timestamps, and positive integer `interval_seconds`. To resume, apply `next_offset` to the same arguments. Each point preserves its exact signed total or `null` for an uncovered interval. The tool only reads the two CSV contents supplied in the call. [Cumulative breadth over REST, WebSocket and gRPC](local-rest-research.md#cumulative-market-breadth).

## Universe screening

The read-only `screen_universe_as_of` tool accepts membership and price CSV contents and separate baseline, effective and known cutoffs. It returns the ordered members, selected close provenance and missing endpoints. Set `include_breadth` to `true` to include the same market breadth counts across all pages for those cutoffs. [Universe screening through the research interfaces](research-universe-screen.md).

When a close is withdrawn, the screen row includes `baseline_withdrawn_at` or `current_withdrawn_at` in Unix seconds. The withdrawn endpoint remains unavailable until the replacement report becomes visible. Reuse the same CSVs and cutoffs when continuing the page. [Close withdrawals](universe-screen.md#close-withdrawals)

Call `compare_universe_ranks_as_of` to compare two snapshots using a shared baseline and independent effective and known cutoffs. Each page retains membership and close evidence for both snapshots and gives rank movement when both ranks are available. [Rank comparison arguments and pagination](research-universe-screen.md#compare-rank-snapshots).

The `before` and `after` objects each include optional `baseline_withdrawn_at` and `current_withdrawn_at` timestamps when the latest visible report withdrew that close. [Comparison example](universe-screen.md#compare-withdrawn-closes)

The server negotiates protocol revision 2025-11-25 during initialization. A malformed RPC request returns a protocol error. A rejected tool query leaves the connection ready for another request. [MCP lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle).

## Sector heatmaps

Call the read-only `sector_heatmap_as_of` tool with the contents of the three reports in `membership_csv`, `prices_csv` and `sectors_csv`. Supply `baseline_at`, `effective_at` and inclusive `known_at` in `YYYY-MM-DDTHH:MM:SSZ` format. The tool uses the configured native research executable. [Sector heatmap inputs](sector-heatmap.md)

Each page includes full snapshot breadth, known and covered weight, and contribution. The returned sectors keep their full aggregate values even when only some listings appear on the page. Each listing has its rank, selected classification times, weight, return and contribution. Weights are integer millionths. Returns and contributions are decimal strings in 0.0001 percentage-point units. Missing values use `null`. The structured result and text result carry the same data.

The optional `limit` defaults to 200 and accepts 1 to 1,000 listings. Pass `next_offset` with identical CSVs and cutoffs to continue. To compare knowledge cutoffs, run the tool at each cutoff with the same baseline and effective time. The demo moves from one missing Financials close at 14:10 UTC to two advances in Technology when the revision arrives at 14:16 UTC. [Demo and cutoff evidence](sector-heatmap.md#sector-breadth)

## Candlestick scans

Call the read-only `scan_candle_patterns` tool with `calendar_csv`, `history_csv`, `interval_seconds`, inclusive UTC `known_at` and a family in `selection`. The optional page size `limit` defaults to 200 and accepts up to 1,000 hits. Reuse the source data and cutoff with `next_offset` to continue.

The sample long-shadow scan has three hits at 14:03:39 UTC. One second later, a Shooting Star appears with match index 15, context index 12 and an observed close 40 seconds after its candle opened. The text and structured pages carry the same evidence. [Shared service fields](local-rest-research.md#candlestick-scans) · [Sample inputs](candlestick-patterns.md#native-and-python-pattern-scans)

## Return distribution

Call the read-only `return_distribution_as_of` tool with `history_csv`, inclusive UTC `known_through` and `width_basis_points` from 1 to 10,000. The optional `limit` defaults to 200 and accepts up to 1,000 bins. Reuse the same inputs and `next_offset` to continue.

Both the text and structured page include the exact signed bounds and full eligible, unavailable and unchanged counts. With the sample, the late snapshot has eight returns, two unavailable pairs and one unchanged pair on every page. Rewind `known_through` to 14:04 UTC to recover the four earlier returns. [Shared service fields](local-rest-research.md#return-distribution) · [Chart and example](chart-workspace.md#return-distribution-chart)


## Monthly returns

Call the read-only `monthly_returns_as_of` tool with `history_csv`, `first_year`, `last_year` and an inclusive `observed_through` in `YYYY-MM-DDTHH:MM:SSZ` format. Supply up to 8 MiB of UTF-8 OHLCV and a range of up to 30 consecutive UTC years. The native engine applies the same close selection and return calculation as the browser calendar. [Monthly returns calendar](chart-workspace.md#monthly-returns-calendar).

Each row includes the year, month, UTC window state, preceding close, current close and return. A close carries its UTC second as an integer and its price ticks as an exact decimal string. `percent_micros` is a decimal string in millionths of a percentage point. Unavailable closes and returns are `null`. Each response includes the applied years and cutoff, and the compatibility text carries the same data as the structured response. [MCP structured tool output](https://modelcontextprotocol.io/specification/2025-11-25/server/tools).

The default page contains up to 60 months. Set `limit` from 1 to 120, or pass `next_offset` as `offset` with the same source, years and cutoff. A `null` offset marks the last page. Rewind the cutoff to recover the original visible prices and return values.

## Economic releases

Call the read-only `macro_calendar_as_of` tool with the contents of an authorized economic calendar CSV in `csv`, plus `published_through` and `known_at` in exact `YYYY-MM-DDTHH:MM:SSZ` form. Each cutoff is inclusive. The native engine accepts up to 1 MiB and 10,000 source reports. [Economic calendar input and cutoff rules](macro-calendar.md)

The response echoes the cutoffs and includes `total_releases`, `total_rows`, `offset`, `next_offset` and `rows`. Each row carries the release, series and record IDs, unit, reference date, record kind, publication time, observation time and predecessor ID when available. Scheduled time is present on schedule rows. The numeric `value_ticks` field uses a signed decimal string in integer millionths or `null`. UTC fields in rows use whole Unix seconds.

Rows follow the calendar's release order. Within each release, the visible schedule and forecast precede its actual and revisions. Set `limit` from 1 to 250 evidence rows. The default is 100. Pass `next_offset` as `offset` with the same CSV and cutoffs to continue, including when a revision chain spans pages. A `null` offset marks the end. At the synthetic inflation release's 14:52 UTC observation cutoff, the revisions link `CPI-A0`, `CPI-A1` and `CPI-A2`, while the earlier 14:31:59 UTC cutoff has the schedule and forecast available. [Synthetic economic calendar](../crates/core/tests/fixtures/synthetic-macro-calendar.csv)

## Portfolio scenarios

Call the read-only `portfolio_scenarios_as_of` tool with `membership_csv` and `prices_csv` contents, plus `from_at`, `through_at`, and `known_at` as exact UTC timestamps. Set `allocations` to stable listing IDs and their weights in basis points. Send `interval_seconds`, `starting_value` as a decimal string, `fee_basis_points`, `seed` as an unsigned 64-bit decimal string, `paths`, and `horizon`. Omit `block_size` for independent moves or set it up to the number of moves per path. [Portfolio scenario inputs and sampling rules](portfolio-scenarios.md).

Each page echoes the dates, seed, horizon and block size. It reports complete return vectors, eligible blocks, listing coverage, loss paths and the 5th, 50th and 95th percentiles across all paths. Ending value and fees use decimal strings in millionths of portfolio currency. Drawdown uses decimal strings in millionths of the portfolio's peak value.

Path numbers start at 1. Use `limit` from 1 to 250, with a default of 100. Pass `next_offset` as `offset` with identical inputs to fetch the next page. A `null` offset marks the last page. The synthetic pair's three-move blocks give one eligible block at 14:06 UTC, four when the late close becomes known at 14:07, and two after the membership removal becomes known at 14:08. [Portfolio scenario fixture and cutoff example](portfolio-scenarios.md#research-sdks).

## Portfolio allocation

Call the read-only `portfolio_allocation_as_of` tool. Supply the contents of the membership and prices CSVs, a list of 2–16 stable IDs in `listing_ids`, exact UTC `from_at`, `through_at` and `known_at` cutoffs, and a whole positive `interval_seconds`. The result uses the same fields as the research service.

The tool returns common and per-listing coverage at every cutoff. With at least two common returns, it includes the sample metrics and weights as integer basis points. A missing sample or weight is `null`, and a computed zero is `0`. [Portfolio allocation service](local-rest-research.md#portfolio-allocation)

Pass the optional integer `maximum_weight_basis_points` to bound each listing's weight. The tool echoes the supplied ceiling, including on a coverage-only result.

## Listing downside risk

Call the read-only `listing_downside_risk_as_of` tool with membership and prices CSV contents, two listing IDs, three exact UTC cutoffs and a rolling window on the chosen price grid. The optional volatility scale defaults to one. Each page echoes the cutoffs and grid settings and returns available counts, loss counts, volatility, correlation and downside deviation as fractional returns. Missing metrics use `null`.

Use `offset` and `limit` to page the windows in chronological order. The default page contains up to 200 windows and the maximum is 1,000. Pass `next_offset` with the same inputs to continue. With the sample reports, moving knowledge from 14:06 to 14:07 UTC reveals the late B close and changes the first downside deviation from 10% to 8.164966%. Rewinding returns the earlier page. [Listing risk inputs and fixture](listing-risk.md#verify-the-demo) · [Shared service fields](local-rest-research.md#listing-downside-risk)

## Recorded notional bars

Call the read-only `recorded_notional_bars` tool with the canonical `instrument`, the contents of `trades_csv`, and a positive integer `target_notional_ticks` in quote millionths. Supply an optional exact UTC `known_at` cutoff to evaluate recorded observations through that second. Omit it to use every recorded trade. [Trade CSV and SDKs](recorded-tick-bars.md#recorded-notional-bar-sdks)

Results echo the target and cutoff and report `total_bars`, `offset`, `next_offset`, and the current page of bars. Reuse the same tape, target and cutoff with the returned `next_offset`. Pages default to 200 bars and accept a limit up to 1,000. The capture sequences and gross notional in trillionths are decimal strings. A bar row also includes exact signed OHLCV in millionths, the trade count, a completion flag and both UTC times as whole Unix seconds.

## Recorded trade prints

Call the read-only `recorded_trade_prints` tool with the canonical `instrument` and `trades_csv` contents. Set `known_at` to apply an inclusive UTC observation cutoff. Set `limit` from 1 to 1,000, with a default of 200. Pass `next_offset` with the same tape and cutoff to retrieve the next page in capture order. Sequence, price and size are exact decimal strings.

With the sample tape, the 13:59:57 UTC execution first appears at the 14:00:02 UTC observation cutoff. A query at 14:00:00 UTC returns the original two prints, including the signed first price and the unknown side of the second print. [Trade fixture](recorded-tick-bars.md#recorded-time-and-sales) · [Shared service fields](local-rest-research.md#recorded-trade-prints)

## Recorded price profiles

Call the read-only `recorded_price_profile` tool with `instrument`, `trades_csv`, UTC `from_at`, `through_at` and `known_at`, `bracket_seconds`, `price_width_ticks` and `value_area_basis_points`. Set `limit` from 1 to 1,000, with a default of 200. Reuse the same tape and cutoffs with `next_offset` to retrieve more price bins.

The text and structured pages carry the same exact decimal strings as the service. Each page repeats both full-snapshot value areas. The fixture shows covered volume changing from `5000000` to `13000001` millionths across adjacent observation cutoffs while total opportunities stay at `4`. [Shared service fields](local-rest-research.md#recorded-price-profiles) · [Profile fixture](price-profiles.md#verify-the-example)

## Recorded trade markouts

Call the read-only `recorded_trade_markouts` tool with `instrument`, `trades_csv`, `depth_csv`, exact UTC `from_at`, `through_at` and `known_at`, `horizon_seconds`, and `max_quote_age_seconds`. Set `limit` from 1 to 1,000, with a default of 200. Use the returned `next_offset` with the same inputs to continue.

The result uses the same fields as the service page. A trade with a pending horizon has a null amount and horizon quote. The sample's reported buy returns `"1"` half tick after the two-second horizon. A later-observed sell returns `"-3000001"` half ticks with the original horizon quote. Both the text and structured responses carry exact decimal strings and complete quote stamps. [Shared service fields](local-rest-research.md#recorded-trade-markouts) · [Markout examples](recorded-footprint.md#recorded-trade-markouts)

## Dividend ledger

Call the read-only `dividend_ledger` tool with `instrument`, `dividends_csv` and exactly one of `shares` or `positions_csv`. Use an optional exact `known_at` UTC cutoff and request subsequent pages with the same inputs and the returned `next_offset`. Each page defaults to 200 events and accepts a limit up to 1,000.

Balances and signed movements are exact decimal strings in millionths. Unknown entitlements and unavailable withholding fields are `null`. Repeating the input and cutoff reproduces the same earlier page after a later currency revision or holdings correction. [Ledger data and examples](cash-dividends.md#reported-withholding) · [Shared service fields](local-rest-research.md#dividend-ledger)

## Session total returns

Call the read-only `session_total_returns` tool with authorized `calendar_csv`, raw `bars_csv`, canonical `instrument`, uppercase quote `currency`, `interval_seconds` and an exact UTC `known_at`. Pass optional `splits_csv` and `dividends_csv` to include corporate actions. The tool accepts up to 1 MiB per calendar, split or dividend CSV and 8 MiB of OHLCV, subject to the server's frame limit.

Optional `offset` and `limit` page the completed sessions. The default is 200 rows and the maximum is 1,000. Reuse the same inputs and `next_offset` to resume. Each page preserves the linked index as calculated from the start of the session history. Exact values, including both parts of the split factor, are decimal strings. The local trading date is `YYYY-MM-DD`. Missing close, cash, return or index evidence is null. [Calculation and cutoff fixtures](historical-replay.md#point-in-time-session-total-returns)

## Net session total returns

Call the read-only `session_net_total_returns` tool with the same arguments and page limits as [session total returns](#session-total-returns). Pass the reported withholding as the final column of `dividends_csv` when available. `cash_ticks` is net cash per prior share in integer millionths encoded as a decimal string. A positive dividend with unreported withholding returns `missing-withholding` and null cash, return and index. Use the original source text and UTC cutoff with `next_offset` to resume. [Replay and fixtures](historical-replay.md#net-session-total-returns) · [Scoped API](local-rest-research.md#net-session-total-returns)

## Benchmark-relative session total returns

Call the read-only `compare_session_total_returns` tool with authorized `calendar_csv`, quote `currency`, `interval_seconds`, exact UTC `known_at` and two objects named `series` and `benchmark`. Each leg supplies a canonical `instrument`, raw `bars_csv` and optional `splits_csv` and `dividends_csv`. Each leg uses the same raw bar grid and currency. Each file has the same limits as for the single-instrument tool, subject to the 16 MiB MCP frame limit.

Rows carry the two independent evidence objects and `active_percent` as signed decimal string millionths of a percentage point or null. A missing return on either leg leaves the comparison unavailable for that row. Use `offset` and `limit` to page the report while holding both source histories and the cutoff fixed. [Paired session replay and native wire format](historical-replay.md#headless-benchmark-comparison).

## Net benchmark comparison

Call the read-only `compare_session_net_total_returns` tool with the same argument fields and limits as the [gross comparison](#benchmark-relative-session-total-returns). Include the latest reported `withholding_per_share` in each leg's dividend history. The page retains both raw close and net cash records, including each leg's `missing-withholding` status. `active_percent` is an exact signed integer string in millionths of a percentage point or null when a leg has no return. Reuse the cutoff and input files when paging with `next_offset`. [Replay example](historical-replay.md#net-benchmark-comparison) · [Scoped APIs](local-rest-research.md#net-benchmark-comparison)

## Price observations for total returns

Call the read-only `observed_session_total_returns` tool with `calendar_csv`, `currency`, `interval_seconds`, exact UTC `known_at` and `series`. Supply `benchmark` to compare both histories. Each leg requires a canonical `instrument`, `price_kind` of `raw` or `provider`, and authorized `prices_csv` contents. Split and dividend CSVs are optional and independent for each leg.

The response preserves scheduled closes and both provider timestamps. Each `prior_price_observation` or `current_price_observation` contains `bar_at`, `observed_at` and an `upsert` or `withdraw` action. A withdrawn close keeps its observation evidence while the price and any dependent return are null. Raw prices carry null provider evidence. Single-history requests leave the benchmark and active result null. Active returns with two available legs are signed decimal strings in millionths of a percentage point.

The default page contains 200 rows and the maximum is 1,000. Reuse the same inputs and cutoff with `next_offset`. The existing 16 MiB MCP frame limit applies to both histories together. [Replay example](historical-replay.md#price-observation-history-for-total-returns) · [Native wire protocol](historical-replay.md#native-price-observation-replay) · [Scoped REST, WebSocket and gRPC](local-rest-research.md#observed-price-histories-for-session-total-returns)

## Observed net session total returns

Call the read-only `observed_session_net_total_returns` tool with the same fields and paging limits as [price observations for total returns](#price-observations-for-total-returns). Each leg uses its own withholding reports and preserves its scheduled close and provider observation. A positive dividend with unavailable withholding produces `missing-withholding`, and a withdrawn close preserves its provider report with unavailable price and return. The active return is null when either return is unavailable or only one leg is supplied. [Replay and fixtures](historical-replay.md#net-returns-with-price-observations) · [Scoped APIs](local-rest-research.md#observed-net-session-total-returns)

## Session returns by weekday

Call the read-only `session_weekday_returns` tool with authorized `calendar_csv`, raw `bars_csv`, `interval_seconds` and an exact UTC `known_at`. Optional `offset` and `limit` page the completed session rows. The default is 200 rows and the maximum is 1,000. Reuse the same inputs with the returned `next_offset`.

Every page includes all seven ISO weekday summaries for the complete cutoff, including counts when no session has closed yet. Session rows keep the local `YYYY-MM-DD` trading date, actual closing second, early-close flag, and exact prior and current observations when available. Returns and quartiles are strings in millionths of a percentage point. A missing value is null and a flat return is `"0"`. Close prices are decimal strings in integer millionths. [Replay semantics and sample inputs](historical-replay.md#session-returns-by-weekday)

## Session relative volume

Call `session_relative_volume` with the calendar CSV, OHLCV CSV, whole-second interval, prior-session lookback and exact UTC observation cutoff. The tool accepts the same named fields and pagination as the local REST method. Each page returns the requested settings, row count and continuation offset. Its fixed-point fields are decimal strings, with null for unavailable averages and ratios. It uses the same local read-only engine as the installed Python SDK. [Service and pagination](local-rest-research.md#session-relative-volume) · [Calculation and fixture](historical-replay.md#session-relative-volume)

## Portfolio currency conversion

Call the read-only `portfolio_fx_as_of` tool with `rates_csv` contents, a three-letter uppercase `reporting_currency`, and exact UTC `effective_at` and `known_at` cutoffs. Supply `amounts` as an array of source currency and `subtotal_ticks` objects. Send each currency once and use signed decimal strings in integer millionths for subtotals. The FX CSV accepts up to 1 MiB of UTF-8 data. [Portfolio FX inputs and rate selection](portfolio-replay.md#portfolio-currency-translation)

Every page echoes both cutoffs and shows the known converted subtotal across all currencies. Each row keeps the original subtotal, a converted amount when available, and the quote pair, source and observation times, rate and reciprocal flag when a supporting rate was used. Amounts and rates are decimal strings in millionths. Quote times use whole Unix seconds. An identity conversion has a converted amount and `null` rate. A missing conversion has `null` for both.

Set `limit` from 1 to 1,000 rows. The default is 200. Pass `next_offset` as `offset` with the same CSV, amounts and cutoffs until the offset is `null`. The sample FX report and subtotals of 70 USD and 225 EUR give a known subtotal of 70, 340 and 362.5 USD at 14:45, 14:46 and 14:49 UTC on 2025-06-02, with the effective cutoff fixed at 14:45. [Synthetic FX report](../crates/core/tests/fixtures/synthetic-portfolio-fx.csv)

## Equity concentration

Call the read-only `equity_concentration_as_of` tool with the contents of `membership_csv`, `holdings_csv` and `prices_csv`. Supply the two exact UTC cutoffs as `effective_at` and `known_at`. Use the returned `next_offset` with the same CSVs and cutoffs. `limit` ranges from 1 to 1,000 and defaults to 200. A `null` offset marks the final page.

Rows give the original quote currency, its known gross mark, the listing ID, signed share value, rank and weight. Amounts and weights use decimal strings in integer millionths. The tool preserves `null` for unavailable values and uses the same page fields as the research service. [Equity concentration service](local-rest-research.md#equity-concentration)

## Equity target drift

Call the read-only `equity_target_drift_as_of` tool with the membership, holdings, prices and targets CSV contents, optional `terms_csv`, and independent `effective_at` and `known_at` UTC cutoffs. Set `limit` from 1 to 1,000 (default 200) and reuse the same inputs with `next_offset` as `offset` until `next_offset` is `null`.

Each page uses the research service response fields. A row carries the stable listing ID and quote currency, equity presence, known actual weight, target evidence and signed drift. Weights and drift use exact decimal strings in millionths of a percentage point. The target report retains its two Unix-second timestamps when a withdrawal leaves its weight `null`. [Equity target service](local-rest-research.md#equity-target-drift)

## Financial snapshots

Use the read-only `financial_snapshot_as_of` tool. Supply `filings_csv`, the `issuer`, and independent `valuation_at` and `known_at` cutoffs in exact UTC. You can also supply `capitalization_csv`. Each CSV argument contains the file contents and is limited to 1 MiB of UTF-8 data.

The response contains the applied cutoffs, annual filing, exact capitalization observation, up to four selected quarters, trailing coverage and both sets of valuation multiples. Money and multiples are exact decimal strings representing integer millionths. Missing amounts are `null`. When trailing coverage is incomplete, the earnings and sales multiples are `null` and `trailing.kind` gives the reason. The latest known quarterly book value can still support P/B. [Financial statements and example cutoffs](financial-statements.md).


## Option chain snapshots

Call the read-only `option_snapshot_as_of` tool with `underlying_csv`, `quotes_csv`, `effective_at` and `known_at`. Send the CSV contents and exact UTC times. Each CSV can contain up to 2 MiB of UTF-8 data. `max_age` sets the quote age in seconds and defaults to 300 for both option and underlying quotes.

The response includes the applied cutoffs, underlying quote and a page of contracts. Quote and observation times are integer UTC seconds. Spot, strike, bid, ask, rate and yield are decimal strings representing exact millionths. A missing bid or ask is `null`. Options with no eligible quote at the cutoffs are absent. Visible contracts retain exercise style, source times and a status. The `analytics` object contains the European model values when available and is `null` otherwise.

Set `limit` for a page of 1–1,000 contracts. The default is 200. To continue, pass `next_offset` as `offset` with the same CSVs, cutoffs and quote age. With the example option cutoffs, the first underlying is USD 100, the delayed American call appears at 14:02 UTC, and the underlying becomes USD 100.50 at 14:03 UTC. [Option CSV inputs and demo cutoffs](option-chain.md).


## American option valuations

Call the read-only `american_option_valuation_as_of` tool with `underlying_csv`, `quotes_csv`, `contract_id`, `effective_at` and `known_at`. The optional `max_age` is in seconds and defaults to 300. The optional `steps` ranges from 1 to 256 and defaults to 128. Supply an annual `volatility` fraction to price the contract. Omit it to solve the observed bid–ask midpoint. For example, send `0.25` for 25% annual volatility.

Pass `cash_dividends_csv` to apply dividends known by the cutoff with an ex-date after the effective cutoff and at or before expiry. The cash CSV accepts up to 1 MiB of UTF-8 data. The response contains both cutoffs, the currency, model price, annual volatility and the applied cash reports. The report amounts are exact decimal strings representing millionths per share. Each report carries its announcement, ex-date, pay date and observation time in whole UTC seconds. An unavailable option has a status and `null` model values.

For the example April American 90-strike call, the USD 16.234568 midpoint yields 31.18% at the 14:04 UTC report and 32.53% after the 14:06 UTC revision. The revised result carries USD 1 and USD 9 cash reports. At 14:07 UTC only the USD 9 report remains. [Cash-dividend option fixtures and replay](option-chain.md#discrete-cash-dividends).

## Sector valuation ranks

Call `screen_sector_valuation_as_of` with the universe valuation inputs and `sectors_csv`. The read-only result includes sector ranks, exact median strings, universe and sector coverage, and each returned listing's underlying valuation and classification evidence. Reuse the same inputs and `next_offset` to resume through the listings. Sector and universe totals refer to the full query at every offset. [Cutoff fixture](financial-statements.md#sector-valuation-ranks).

## Universe valuation ranks

Call `screen_universe_valuation_as_of` with the membership, issuer links, filings and capitalization CSVs, exact UTC effective and known times, metric and basis. Each read-only page reports stable listing IDs, ranks and full source evidence. Its signed amounts and multiple ticks are decimal strings. Resume with the same cutoffs, inputs and returned `next_offset`. [Valuation fixture](financial-statements.md#valuation-screen).

## Universe gross total-return ranks

Call `screen_universe_total_return_as_of` with `membership_csv`, `prices_csv`, `calendar_csv`, `currency`, `baseline_at`, `effective_at` and `known_at`. Optional `splits_csv` and `dividends_csv` begin with `listing_id` followed by the standard corporate reports header. Baseline and effective times must be exact calendar closes. Keep the same inputs and all three cutoffs when passing `next_offset` as `offset`. The default page size is 200 and the maximum is 1,000.

Every page returns the universe ID, currency, three requested timestamps and total number of active members. Row timestamps are UTC seconds. Close ticks, index ticks and return ticks are decimal strings. Unranked rows use JSON `null` for the rank and window. The status and missing close timestamp distinguish a missing baseline, target or intermediate close. A currency mismatch has its own status and a null missing-close timestamp.

The bundled fixture puts BETA-001 first with `"13000000"` return ticks at 14:12:00 UTC, tied at rank 1 at 14:16:00, and first with `"4000000"` at 14:18:00. For all three requests, the baseline is 14:00:00 and effective time is 14:10:00 on June 2, 2025. [Fixture walkthrough](universe-screen.md#gross-total-return-ranking) · [Native protocol and Python example](research-universe-screen.md#native-and-python-gross-total-return-ranking).

## Compare universe total-return ranks

Call `compare_universe_total_return_ranks_as_of` or `compare_universe_net_total_return_ranks_as_of` with the same rank inputs and the independent `before_effective_at`, `before_known_at`, `after_effective_at` and `after_known_at` cutoffs. Each read-only result page keeps the before and after membership and rank evidence, exact signed return-change text, places gained, and the next offset. Use the same sources and cutoff pairs when resuming. [Cutoff fixture](universe-screen.md#compare-total-return-ranks).

## Universe net total-return ranks

Call `screen_universe_net_total_return_as_of` with the [gross ranking input fields](#universe-gross-total-return-ranks). Place authorized dividend reports in `dividends_csv`, with the listing ID first and the optional `withholding_per_share` field last. The server evaluates the effective membership, required closes and latest reported withholding at the independent knowledge cutoff.

A row with unreported withholding has status `missing-withholding`, an integer `missing_withholding_at` timestamp for the first affected close and null rank and window. Other rows omit the withholding timestamp. A missing price has a separate status and `missing_close_at`. Complete net return ticks, index ticks and close ticks are exact decimal strings. Reuse the data and cutoffs with the returned `next_offset` to continue. [Net methodology and example](universe-screen.md#net-total-return-ranking) · [Matching service pages](local-rest-research.md#universe-net-total-return-ranks).

## Gross total-return sector heatmap

Call `sector_total_return_heatmap_as_of` with `sectors_csv`, `membership_csv`, `prices_csv`, `calendar_csv`, `currency`, `baseline_at`, `effective_at` and `known_at`. Optionally supply `splits_csv` and `dividends_csv` with a leading `listing_id` column. Use the same authorized data and exact UTC timestamps as the browser heatmap. [Inputs and cutoff examples](sector-heatmap.md#gross-total-return-sector-heatmap).

The tool pages listings in sector order and retains the full coverage, breadth and contribution of the universe and each sector represented on a page. Within a sector, listings retain their global rank and the original classification and corporate-action evidence. Empty or uncovered measures are JSON `null`. Index ticks, price ticks, return ticks and contribution ticks are decimal strings. The default page size is 200 with a maximum of 1,000. Reuse all input data and cutoffs with the last `next_offset` to resume.

At effective 14:10:00 UTC and known 14:18:00 UTC on June 2, 2025, the fixture gives one Technology group with two members and a weighted return of `"2800000"`. With `limit: 1`, the second page returns the remaining listing and the same Technology totals. [Native protocol and Python example](sector-heatmap.md#native-and-python-gross-sector-heatmaps).

## Net total-return sector heatmap

Call `sector_net_total_return_heatmap_as_of` with the membership, raw prices, sector and calendar CSVs, the quote currency and the three UTC cutoffs. Supply optional split and dividend CSVs with their leading listing ID column. Dividend reports can include the trailing `withholding_per_share` column. [Authorized inputs and calculation](sector-heatmap.md#net-total-return-sector-heatmap).

Every page preserves the full universe and represented sector totals while returning a slice of the listings. Contributions and net returns use exact decimal strings. An unavailable net rank may carry `missing_withholding_at` for the first affected close or `missing_close_at` for an unavailable price. Reuse the same CSVs and cutoffs and pass `next_offset` as `offset` to continue. [Scoped REST, WebSocket and gRPC](local-rest-research.md#net-total-return-sector-heatmaps).

## Compare net sector heatmaps

Call `compare_sector_net_total_return_heatmaps_as_of` with the shared membership, raw prices, sectors, calendar, currency and optional corporate reports. Supply `baseline_at` and the separate before and after effective and knowledge times. The page returns both net snapshots with independent coverage and a shared `next_offset`. An exhausted side contributes an empty group list and retains its snapshot totals. Withholding and close gaps carry separate timestamps. [Fixture replay](sector-heatmap.md#compare-two-net-sector-heatmaps) · [Scoped service](local-rest-research.md#compare-net-total-return-sector-heatmaps).

## Compare gross sector heatmaps

Call `compare_sector_total_return_heatmaps_as_of` with the authorized membership, raw close, sector and session calendar CSV texts. The baseline, quote currency and optional split and dividend reports are shared. Supply `before_effective_at`, `before_known_at`, `after_effective_at` and `after_known_at` as exact UTC times. The read-only tool returns each side's original ranked snapshot and cutoff evidence. [Comparison inputs and example](sector-heatmap.md#compare-two-gross-sector-heatmaps).

Each response contains `before`, `after`, `offset` and an outer `next_offset`. Each side retains its own ordered sector groups, exact totals, classification and rank evidence. From either side, a sector split across pages repeats its full aggregates. Use the outer `next_offset` with the same query until it is `null`. A side without further listings keeps its aggregate totals and returns empty groups. The limit is 1 to 1,000 listings per side and defaults to 200. Join by `listing_id` for comparisons across sectors and pages. [Scoped REST, WebSocket and gRPC equivalents](local-rest-research.md#compare-gross-total-return-sector-heatmaps).
