# MarketWeft Python research SDK

Evaluate local OHLCV formulas with the native MarketWeft Rust engine. The Python client uses the standard library and starts a caller-selected engine executable for each request. The same wheel provides a read-only MCP server. [Local MCP research](../../docs/local-mcp-research.md).

Download the wheel from `python-research-sdk-attempt-N` and the engine executable for your OS and architecture from a matching `python-research-engine-*` artifact. Extract both archives. On Linux and macOS, run `chmod +x marketweft-research` after extraction. [GitHub Actions](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

```sh
python -m pip install --no-index --no-deps ./marketweft_research-0.56.0-py3-none-any.whl
```

To use a source checkout, build the engine and install the Python client with Python 3.10 or later.

```sh
cargo build --locked --release -p marketweft-core --bin marketweft-research
python -m pip install ./packages/python-research
```

```python
from pathlib import Path
from marketweft_research import ResearchEngine

engine = ResearchEngine("./marketweft-research")
history = Path("history.csv").read_text(encoding="utf-8")
result = engine.evaluate_formula("close - sma(close, 3)", history)
for row in result.rows:
    print(row.observed_at, row.value)
```

On Windows, select `marketweft-research.exe`. A source build places the executable in `target/release`. The CSV header is `time,open,high,low,close,volume`. Each observation is labeled with the supplied bar timestamp in UTC seconds. Each value is an integer number of millionths or `None` when unavailable.

Pass `observed_through` as an inclusive UTC second to reproduce a prefix. Pass an ordered sequence of `FormulaFunction` definitions to scope custom names to one evaluation. The Rust engine validates recursive, future-looking and out-of-scope expressions and enforces formula and history limits. [Formula language](../../docs/time-series-language.md).

Pass a local Wasm module and a signed integer in millionths to `evaluate_scalar_plugin`. With the browser archive's `scalar-increment.wasm`, `engine.evaluate_scalar_plugin(Path("scalar-increment.wasm").read_bytes(), -123456789)` returns `-123456788`. [Scalar plugin ABI and native command](../../docs/time-series-language.md#python-and-native-scalar-plugins)

Use `evaluate_scalar_plugin_series(module, history, from_second=..., through_second=...)` to evaluate up to 256 observed closes in an inclusive UTC range. The output contains the actual source timestamps, exact close inputs and exact plugin results. The engine applies a fresh instance to each close and meters the combined run. [Plugin series limits and native command](../../docs/time-series-language.md#scalar-plugins-on-observed-closes)

Call `monthly_returns(history, first_year=2024, last_year=2024, observed_through="2024-02-29T16:00:00Z")` to select the same close evidence as the terminal calendar. Each result has an exact UTC window state, both close timestamps and price ticks when available, and a signed return in millionths of a percentage point. [Native monthly returns](../../docs/chart-workspace.md#native-and-python-monthly-returns).

Call `macro_as_of(reports, published_through=..., known_at=...)` with an authorized economic calendar CSV and two exact UTC timestamp strings. Each release retains its schedule, frozen pre-release forecast when available, and the actual revision chain visible at both cutoffs. Values are signed integer millionths in the declared units. [Economic calendar SDK and native protocol](../../docs/macro-calendar.md#research-sdks)

Call `portfolio_scenarios(membership_csv, prices_csv, allocations, ...)` with a `ScenarioAllocation` for each listing and a `block_size` when sampling contiguous moves. The result keeps the scenario coverage and exact integer values for each path. [Portfolio scenario settings and CLI](../../docs/portfolio-scenarios.md#research-sdks).

Call `portfolio_fx_as_of(rates_csv, amounts, reporting_currency=..., effective_at=..., known_at=...)` with `FxAmount` records in integer millionths. It returns exact source and converted subtotals with direct or reciprocal evidence. The local MCP tool of the same name pages the currency rows and preserves exact values as decimal strings. [Portfolio FX research SDKs](../../docs/portfolio-replay.md#portfolio-fx-research-sdks) · [Portfolio FX via MCP](../../docs/local-mcp-research.md#portfolio-currency-conversion).

Call `equity_concentration_as_of(membership_csv, holdings_csv, prices_csv, effective_at=..., known_at=...)` to rank marked shares within their quote currencies. Signed marks and percentage-point weights use integer millionths and missing values are `None`. The read-only MCP tool of the same name returns paged JSON rows. [Equity concentration SDKs](../../docs/portfolio-replay.md#equity-concentration-sdks) · [MCP tool](../../docs/local-mcp-research.md#equity-concentration).

Call `equity_target_drift_as_of(membership_csv, holdings_csv, prices_csv, terms_csv, targets_csv, effective_at=..., known_at=...)` to compare exact marked equity weights with their observed targets. The result includes both cutoffs, target report times, withdrawals and signed drift in integer millionths of a percentage point. The read-only MCP tool of the same name returns paged results. [Equity target research SDKs](../../docs/portfolio-replay.md#equity-target-research-sdks) · [MCP tool](../../docs/local-mcp-research.md#equity-target-drift)

The local MCP server provides paged portfolio paths with exact decimal-string values. [Portfolio scenarios over MCP](../../docs/local-mcp-research.md#portfolio-scenarios).

The local MCP server exposes the same visible evidence in the read-only `macro_calendar_as_of` tool, with independently paged records and exact decimal-string values. [Economic releases over MCP](../../docs/local-mcp-research.md#economic-releases)

Call `screen_universe` with membership and prices CSV strings and exact baseline, effective and known UTC times. Each result retains membership and close provenance, with `None` for unavailable closes, ranks and returns. [Universe screening](../../docs/research-universe-screen.md).

For action-aware price CSVs, `baseline_withdrawn_at` and `current_withdrawn_at` carry the withdrawal's Unix second while the corresponding close is unavailable. [Close withdrawal example](../../docs/universe-screen.md#close-withdrawals)

Use `compare_universe_ranks` with a shared baseline and separate effective and known cutoffs. The result retains exact membership and close evidence, with `None` for unavailable ranks, price observations and rank movement. [Rank comparison example](../../docs/research-universe-screen.md#compare-rank-snapshots).

## Sector heatmaps

Use `ResearchEngine.sector_heatmap` for one snapshot or `compare_sector_heatmaps` for two independent cutoff pairs. Send the same membership, price and sector CSV reports used by the terminal plus an exact UTC baseline. Results keep each sector’s breadth, weight coverage and original classification timestamps. [Sector heatmap inputs and wire format](../../docs/sector-heatmap.md#native-and-python-sector-heatmaps)

Use the read-only `sector_heatmap_as_of` MCP tool for structured pages with full sector and universe aggregates. [MCP sector heatmaps](../../docs/local-mcp-research.md#sector-heatmaps)

## Session total returns

```python
from pathlib import Path

def sample(kind):
    return Path(f"total-return-{kind}.csv").read_text(encoding="utf-8")

report = engine.session_total_returns(
    sample("sessions"), sample("bars"), instrument="DEMO:TOTAL", currency="USD",
    interval_seconds=60, known_at="2025-06-04T14:00:15Z",
    splits_csv=sample("splits"), dividends_csv=sample("dividends"),
)
print(report.sessions[-1].index_ticks)  # 101500000
```

The result carries both raw closes, the exact split factor, the latest report times, gross ex-date cash per prior share, the session percentage and its linked index. Missing values are `None`. The portable browser package contains the four example CSVs. [Native process format](../../docs/historical-replay.md#native-and-python-session-total-returns) · [Read-only MCP tool](../../docs/local-mcp-research.md#session-total-returns)

Use `engine.session_net_total_returns` with the same arguments to replay cash after reported withholding. Set the final `withholding_per_share` column in the dividend CSV when the amount is known. A positive dividend with unreported withholding produces `missing-withholding`, with `None` for cash, return and the linked index. [Net replay example](../../docs/historical-replay.md#net-session-total-returns) · [Read-only net tool](../../docs/local-mcp-research.md#net-session-total-returns)

## Benchmark-relative session total returns

Construct two `SessionTotalReturnLeg` inputs and call `ResearchEngine.compare_session_total_returns` with a shared session calendar, currency, bar interval and UTC cutoff.

```python
from pathlib import Path
from marketweft_research import ResearchEngine, SessionTotalReturnLeg

def read(name):
    return Path(name).read_text(encoding="utf-8")

engine = ResearchEngine("./marketweft-research")
report = engine.compare_session_total_returns(
    read("total-return-sessions.csv"),
    series=SessionTotalReturnLeg(
        "DEMO:TOTAL", read("total-return-bars.csv"),
        read("total-return-splits.csv"), read("total-return-dividends.csv"),
    ),
    benchmark=SessionTotalReturnLeg(
        "DEMO:BENCHMARK", read("total-return-benchmark-bars.csv"),
        dividends_csv=read("total-return-benchmark-dividends.csv"),
    ),
    interval_seconds=60, currency="USD", known_at="2025-06-04T14:01:00Z",
)
assert report.sessions[1].active_percent == -250_000
```

Each session holds the full `series` and `benchmark` evidence and its signed `active_percent` in millionths of a percentage point. A missing return on either leg produces `None` for the difference. [Native process format](../../docs/historical-replay.md#headless-benchmark-comparison) · [Read-only MCP tool](../../docs/local-mcp-research.md#benchmark-relative-session-total-returns).

Use `engine.compare_session_net_total_returns` with the same inputs to subtract reported withholding separately for each leg. A missing amount produces `missing-withholding` for the affected leg and `None` for the active return. Equal returns preserve exact zero. [Net benchmark replay and fixtures](../../docs/historical-replay.md#net-benchmark-comparison) · [Read-only MCP](../../docs/local-mcp-research.md#net-benchmark-comparison)

## Total returns with price observations

Pass an `ObservedSessionTotalReturnLeg` to `engine.observed_session_total_returns`. Each leg takes `price_kind="provider"` for the provider observation format or `price_kind="raw"` for raw OHLCV. Pass an optional benchmark leg to calculate active return at the shared cutoff.

Use `engine.observed_session_net_total_returns` with the same arguments for net returns. The result retains provider corrections and withdrawals and each leg's withholding status. [Net replay and fixture](../../docs/historical-replay.md#net-returns-with-price-observations)

```python
from marketweft_research import ObservedSessionTotalReturnLeg

report = engine.observed_session_total_returns(
    read("total-return-sessions.csv"),
    series=ObservedSessionTotalReturnLeg(
        "DEMO:TOTAL", "provider", read("total-return-provider-series.csv"),
        splits_csv=read("total-return-splits.csv"), dividends_csv=read("total-return-dividends.csv"),
    ),
    benchmark=ObservedSessionTotalReturnLeg(
        "DEMO:BENCHMARK", "provider", read("total-return-provider-benchmark.csv"),
        dividends_csv=read("total-return-benchmark-dividends.csv"),
    ),
    currency="USD", interval_seconds=60, known_at="2025-06-03T14:02:00Z",
)
row = report.sessions[1]
assert row.benchmark.current_price_observation.action == "withdraw"
assert row.active_percent is None
```

Provider evidence records the effective bar time, report time and action for both prior and current closes. A single-history report gives the series rows directly. A comparison gives paired rows and the exact active percentage in integer millionths of a percentage point when both returns are available. [Native protocol](../../docs/historical-replay.md#native-price-observation-replay) · [Read-only MCP](../../docs/local-mcp-research.md#price-observations-for-total-returns)

## Session returns by weekday

```python
calendar = Path("synthetic-weekday-sessions.csv").read_text(encoding="utf-8")
history = Path("synthetic-weekday-bars.csv").read_text(encoding="utf-8")
report = engine.session_weekday_returns(
    calendar, history, interval_seconds=60, known_at="2025-03-23T23:56:30Z",
)
print(report.weekdays[0].distribution.median)  # 25000000
print(report.sessions[-1].trading_date)  # 2025-03-24
```

The summary has seven rows from local Monday through Sunday. A completed session includes both close observations when available, its actual closing second and the local trading date. Prices use integer millionths and returns use integer millionths of a percentage point. Missing observations and returns are `None`. [Report semantics and native process format](../../docs/historical-replay.md#native-and-python-session-weekday-returns)

The read-only MCP tool `session_weekday_returns` exposes the same calculation with paged completed-session evidence. The weekday summary stays complete on every page. [MCP arguments and paging](../../docs/local-mcp-research.md#session-returns-by-weekday)

## Session relative volume

Pass the original calendar and OHLCV text from [historical replay](../../docs/historical-replay.md#session-relative-volume). Use a whole number of seconds, a session lookback, and an inclusive UTC cutoff.

```python
from pathlib import Path
from marketweft_research import ResearchEngine

engine = ResearchEngine("/path/to/marketweft-research")
result = engine.session_relative_volume(
    Path("session-volume-calendar.csv").read_text(encoding="utf-8"),
    Path("session-volume-bars.csv").read_text(encoding="utf-8"),
    interval_seconds=60,
    lookback_sessions=2,
    known_at="2025-11-05T14:31:00Z",
)
assert result.rows[-1].relative_ticks == 3_000_000
assert result.rows[-1].baseline_sum_ticks == 300_000_000
```

Each row carries the raw volume, exact sum, mean and ratio in integer millionths, with the prior-session count and the count of matching observations. The ratio is `None` when the baseline is unavailable or zero. [Native process format](../../docs/historical-replay.md#native-and-python-session-relative-volume)

Use the read-only MCP tool `session_relative_volume` to retrieve the same evidence a page at a time. [MCP session relative volume](../../docs/local-mcp-research.md#session-relative-volume)

## Financial snapshots

Call `financial_snapshot` with annual or mixed-period filings and an optional capitalization CSV. Supply an issuer and independent exact UTC valuation and knowledge timestamps.

```python
from pathlib import Path
from marketweft_research import ResearchEngine

engine = ResearchEngine("./marketweft-research")
snapshot = engine.financial_snapshot(
    Path("filings.csv").read_text(encoding="utf-8"),
    Path("capitalization.csv").read_text(encoding="utf-8"),
    issuer="DEMO-ALFA",
    valuation_at="2025-04-03T14:00:00Z",
    known_at="2025-04-03T14:22:00Z",
)
print(snapshot.trailing.revenue, snapshot.quarterly_valuation.price_sales)
```

Amounts and valuation multiples are integer millionths. Timestamps are whole UTC seconds. The snapshot carries the annual filing, exact capitalization, up to four known quarterly vintages, trailing flow values and both valuation bases. Each multiple reports a status when its denominator or capitalization is unavailable. Trailing flow multiples are `None` when the quarter set is incomplete, has a gap or overlaps, or mixes currencies. The coverage reason appears in `trailing.kind`. [Financial CSV formats and cutoffs](../../docs/financial-statements.md).

MCP clients can call the same calculation through the local `financial_snapshot_as_of` tool. [MCP financial snapshots](../../docs/local-mcp-research.md#financial-snapshots).

## Option chain snapshots

Call `option_snapshot` with the underlying and options CSV strings and independent effective and known UTC timestamps. The engine selects the observation visible at both cutoffs and applies the maximum quote age to the underlying and option inputs.

```python
from pathlib import Path
from marketweft_research import ResearchEngine

engine = ResearchEngine("./marketweft-research")
snapshot = engine.option_snapshot(
    Path("underlying.csv").read_text(encoding="utf-8"),
    Path("option-quotes.csv").read_text(encoding="utf-8"),
    effective_at="2025-04-03T14:00:00Z",
    known_at="2025-04-03T14:02:00Z",
    max_age=300,
)
print(snapshot.instrument, snapshot.currency)
for row in snapshot.options:
    print(row.contract_id, row.exercise_style, row.status, row.analytics)
```

The snapshot retains the exact quote and observation timestamps in UTC seconds. Strike, bid, ask and spot use integer millionths in the instrument currency. Interest rate and continuous dividend yield use integer millionths of an annual fraction. European `analytics` includes modeled price, implied volatility as an annual fraction, and Delta, Gamma, Vega, Theta and Rho. Unavailable models return `None` with a status, and contracts with no known observation are excluded. [Option inputs and demo cutoffs](../../docs/option-chain.md) · [MCP option snapshots](../../docs/local-mcp-research.md#option-chain-snapshots).

## American option valuations

Call `american_option_valuation` with the two option CSVs, a contract ID and both replay cutoffs. Provide an annual volatility fraction to calculate a price. Omit volatility to solve the observed midpoint. Supply `cash_dividends_csv` to include distributions with future ex-dates that were known by the cutoff.

```python
from pathlib import Path
from marketweft_research import ResearchEngine

engine = ResearchEngine("./marketweft-research")
result = engine.american_option_valuation(
    Path("underlying.csv").read_text(encoding="utf-8"),
    Path("option-quotes.csv").read_text(encoding="utf-8"),
    contract_id="APR-AM-C90",
    effective_at="2025-04-03T14:00:00Z",
    known_at="2025-04-03T14:06:00Z",
    cash_dividends_csv=Path("cash-dividends.csv").read_text(encoding="utf-8"),
)
print(result.status, result.currency, result.price, result.volatility)
for report in result.dividends:
    print(report.id, report.amount_per_share_ticks, report.ex_at, report.pay_at, report.observed_at)
```

The fixture's USD 16.234568 midpoint yields 32.53% at this cutoff with 128 steps. The return value contains the selected reports with exact integer millionths per share and UTC seconds. An unavailable result has a status and empty model values. A dividend currency mismatch is an input error. [Demo cash-dividend inputs and replay](../../docs/option-chain.md#discrete-cash-dividends) · [MCP American valuations](../../docs/local-mcp-research.md#american-option-valuations).

## Point-in-time market breadth

Use `screen_universe_report` with the same membership and price CSV files and UTC cutoffs as `screen_universe`. It returns the original ranking rows with exact close ticks, selected membership reports and observation times alongside advancing, declining, unchanged and missing counts. The exact signed `net_advances` is `None` when no listing has both closes. [Market breadth example and native protocol](../../docs/research-universe-screen.md#native-and-python-market-breadth). The read-only MCP tool `screen_universe_as_of` accepts `include_breadth` to include full-snapshot counts with the ranked pages.

## Cumulative market breadth

Call `market_breadth_series` with the membership and price CSV strings, exact UTC start, end and known cutoffs, and an interval in whole seconds. The returned points carry exact counts and the signed cumulative sum. Each part of the requested grid with no complete close pair has `None` for both advance values. [Native breadth series and Python example](../../docs/research-universe-screen.md#native-and-python-cumulative-breadth). The read-only MCP tool `market_breadth_series_as_of` returns the same points in pages. [MCP breadth history](../../docs/local-mcp-research.md#cumulative-market-breadth).

## Native protocol

`marketweft-research --version` prints the process protocol version. An evaluation sends one UTF-8 request to standard input. The first line contains these tab-separated fields in order.

| Field | Value |
| --- | --- |
| Identifier | `marketweft-research` |
| Protocol | `1` |
| Formula size | UTF-8 byte length of the expression |
| Library size | UTF-8 byte length of the optional function library |
| Cutoff | Signed whole UTC seconds or an empty field |

The next bytes contain the expression, the optional library and the CSV in that order. Each library function consists of a header with a name, comma-separated parameter names and a body byte length, separated by tabs and terminated by a newline. The exact body bytes follow that header. Functions can call definitions that appear earlier in the same library.

A successful response starts with the identifier, protocol version and formula language version separated by tabs. Each result line contains a UTC timestamp and an integer tick value separated by a tab. An empty value denotes an unavailable result. Response lines end with a newline. On failure, the executable exits with an error message on standard error.

### Financial snapshot protocol

Run `marketweft-research financial` with a UTF-8 request on standard input. The LF-terminated header contains `marketweft-financial`, `1`, the filing CSV byte length, the issuer ID, the valuation timestamp and the knowledge timestamp, all separated by tabs. Append the exact filing and capitalization CSV bytes consecutively. Supply the capitalization header alone when no capitalizations are available. Each CSV is limited to 1 MiB.

The response starts with `marketweft-financial`, protocol `1` and the issuer ID, then emits tab-delimited rows.

| Tag | Contents |
| --- | --- |
| `F`, `Q` | Annual and quarterly filings with source ID, fiscal start and end, publication and observation times, currency, revenue, common net income, common equity and operating cash flow. |
| `C` | Capitalization source ID, valuation time, observation time, currency and amount. |
| `R`, `U` | Annual and quarterly P/E, P/S and P/B in that order. A row contains `value` and its exact integer units or a status. |
| `T` | Trailing coverage. If `available`, the row includes the currency, revenue, common net income and operating cash flow. |

Blank amount fields denote missing amounts. Coverage statuses are `insufficient-quarters`, `noncontiguous` and `currency`. Multiple statuses are `missing-filing`, `missing-cap`, `currency`, `missing-denominator` and `nonpositive-denominator`. The two trailing flow multiples use `missing-quarters` whenever trailing coverage is unavailable. Every response row ends in LF.


### Option snapshot protocol

Run `marketweft-research options` with one UTF-8 request on standard input. The LF-terminated header contains `marketweft-options`, `1`, the underlying CSV byte length, the effective UTC timestamp, the known UTC timestamp and the maximum quote age in seconds. Use tabs between the fields. Append the underlying and option CSV bytes in that order. Each CSV is limited to 2 MiB.

The response header contains the same identifier and version followed by the underlying instrument and currency separated by a comma. Optional `U` and repeated `Q` rows use tabs between fields and end with LF.

| Tag | Contents |
| --- | --- |
| `U` | Effective quote time, observation time, spot, interest rate and continuous dividend yield. |
| `Q` | Contract ID, expiration, strike, side, effective quote time, observation time, bid, ask and model status. For `ok`, seven model fields follow in the order volatility, price, Delta, Gamma, Vega, Theta and Rho. The last field is exercise style. |

Blank bid and ask fields denote missing quotes. The response may contain only the header when no underlying or contract quotes are visible.


### American option valuation protocol

Run `marketweft-research american-option` with a UTF-8 request on standard input. The LF-terminated header has tab-separated fields in the following order.

| Field | Contents |
| --- | --- |
| Identifier and version | `marketweft-american-option` and `1` |
| CSV lengths | Underlying CSV byte length and option quotes CSV byte length |
| Contract and cutoffs | Contract ID, effective UTC timestamp and known UTC timestamp |
| Quote age and steps | Maximum quote age in seconds, then an integer from 1 to 256 |
| Volatility | An annual fraction from zero to 10 for direct pricing, or an empty field to solve the observed midpoint |
| Dividend mode | `cash` to apply the supplied cash schedule, or `continuous` |

Append the exact underlying and option CSV bytes, then the cash dividend CSV in cash mode. The first two files are limited to 2 MiB each, and the cash dividend CSV is limited to 1 MiB.

The response header contains the identifier, protocol version and contract ID with currency separated by a comma. The next tab-separated row is either a status or `value`, model price and annual volatility. Each applied dividend follows on a `D` row with ID, announcement time, ex-date, pay date, observation time, currency and exact integer millionths per share.

Call `ResearchEngine.portfolio_allocation_as_of(membership_csv, prices_csv, listing_ids, from_at=..., through_at=..., known_at=..., interval_seconds=...)` to estimate historical minimum-variance weights. The result includes the applied UTC cutoffs and common coverage, along with exact integer basis-point weights when a sample is usable. The local MCP tool of the same name returns this report. [Portfolio allocation SDKs](../../docs/portfolio-scenarios.md#portfolio-allocation-sdks) · [MCP tool](../../docs/local-mcp-research.md#portfolio-allocation)

Set `maximum_weight_basis_points` on the SDK or MCP request for a uniform per-listing ceiling. Each response carries an explicit ceiling with the sample cutoffs and coverage.

Call `ResearchEngine.recorded_notional_bars("NASDAQ:NVDA", trades_csv, 5_000_000, known_at="2025-06-02T14:00:02Z")` to build whole-trade bars. The snapshot carries the target and cutoff, and each row includes exact signed OHLCV, capture sequences and gross notional in trillionths. [Recorded notional bar SDKs](../../docs/recorded-tick-bars.md#recorded-notional-bar-sdks)

The read-only MCP tool `recorded_notional_bars` returns the same records in pages and uses decimal strings for gross notional and capture sequences. [MCP recorded notional bars](../../docs/local-mcp-research.md#recorded-notional-bars)

Call `ResearchEngine.listing_downside_risk_as_of(membership_csv, prices_csv, "A", "B", from_at=..., through_at=..., known_at=..., interval_seconds=60, window_periods=3)` to reproduce rolling risk and downside deviations from observed returns. The snapshot carries the two listing IDs, exact cutoff seconds and each window’s loss counts, deviation, volatility and correlation. [Downside risk SDKs](../../docs/listing-risk.md#downside-risk-sdks)

The read-only MCP tool `listing_downside_risk_as_of` exposes the same calculation in pages. [Listing downside risk over MCP](../../docs/local-mcp-research.md#listing-downside-risk)

Call `ResearchEngine.recorded_trade_prints("NASDAQ:NVDA", trades_csv, known_at="2025-06-02T14:00:00Z")` to get individual capture records. The snapshot includes the applied cutoff and prints with exact trade times, full capture sequences, signed prices and sizes in millionths, and reported side. [Recorded print SDKs](../../docs/recorded-tick-bars.md#recorded-print-sdks)

Call `ResearchEngine.recorded_trade_markouts(instrument, trades_csv, depth_csv, from_at=..., through_at=..., known_at=..., horizon_seconds=2, max_quote_age_seconds=4)` for tracked execution-to-horizon price differences. Each row carries `markout_half_ticks`, the horizon status and the original classification and horizon quote evidence. A value of `1` is 0.0000005 price units. `None` preserves missing or pending amounts. [Native and Python trade markouts](../../docs/recorded-footprint.md#native-and-python-trade-markouts)

The read-only MCP tool `recorded_trade_markouts` returns these results as bounded pages over stdio. Quote and trade sequences, prices and markout half ticks use exact decimal strings. [MCP trade markouts](../../docs/local-mcp-research.md#recorded-trade-markouts)

Call `ResearchEngine.dividend_ledger(instrument, dividends_csv, shares=100, known_at=cutoff)` for the cash dividend events known by an inclusive UTC cutoff. Use `positions_csv` for dated holdings. Each currency movement carries signed deltas and exact resulting balances, including optional reported withholding. [Native and Python dividend replay](../../docs/cash-dividends.md#native-and-python-dividend-replay)

The MCP server exposes `dividend_ledger` as read-only pages with decimal strings for money. [MCP dividend ledger](../../docs/local-mcp-research.md#dividend-ledger)

The MCP server offers the same records as read-only pages with exact decimal strings for sequence, price and size. [Recorded trade prints over MCP](../../docs/local-mcp-research.md#recorded-trade-prints)

## Candlestick scans

Use `ResearchEngine.replay_candle_patterns(calendar_csv, history_csv, interval_seconds=..., known_at=..., selection=...)` to scan completed candles. Choose classic, range or long-shadow patterns. Each hit keeps its original input indexes, the first context opening time and the observed close. [Native command and Python example](../../docs/candlestick-patterns.md#native-and-python-pattern-scans).

The read-only MCP tool `scan_candle_patterns` pages the same completed-candle results and preserves the original match and context evidence. [Tool contract](../../docs/local-mcp-research.md#candlestick-scans)

## Normal Q–Q

Use `ResearchEngine.normal_qq(csv, known_through=...)` to reproduce the ranked positive-close returns at an inclusive UTC cutoff. The result includes unavailable and unchanged counts, quantiles in millionths of a standard deviation, signed returns in millionths of a percentage point and both exact source closes and timestamps. [Native and Python examples](../../docs/chart-workspace.md#native-and-python-normal-qq)

## Return distribution

Call `ResearchEngine.return_distribution(history_csv, known_through=..., width_basis_points=100)` with the source OHLCV and an inclusive UTC cutoff. The result echoes the cutoff and width, includes exact signed bounds and timestamps for each occupied bin, and counts eligible, unavailable and unchanged pairs. [Native command and Python example](../../docs/chart-workspace.md#native-and-python-return-distribution).

The read-only MCP tool `return_distribution_as_of` uses the same result and repeats the full counters on every page. [Tool contract](../../docs/local-mcp-research.md#return-distribution).

## Recorded price profiles

Call `ResearchEngine.recorded_price_profile` with the recorded trades, inclusive UTC execution and observation cutoffs, bracket seconds and decimal price width. The result includes its query, exact signed bins, volume by aggressor, observed bracket count and both value areas. Empty profiles return `None` for both areas. [Recorded price profile examples](../../docs/price-profiles.md#research-interfaces).

The read-only MCP tool `recorded_price_profile` returns the same signed bins in pages and both full-snapshot value areas with every page. [MCP tool contract](../../docs/local-mcp-research.md#recorded-price-profiles).

## Universe gross total-return ranking

Call `screen_universe_total_return(membership_csv, prices_csv, calendar_csv, currency=..., baseline_at=..., effective_at=..., known_at=...)` with the optional `splits_csv` and `dividends_csv` grouped by stable listing ID. It returns exact raw endpoint closes, linked gross return ticks, membership evidence and the latest applied action observations. An unranked row retains any available endpoint and reports a missing close or mismatched dividend currency. The same wheel exposes the read-only MCP tool `screen_universe_total_return_as_of` for paged results. [Python example and native protocol](../../docs/research-universe-screen.md#native-and-python-gross-total-return-ranking) · [MCP arguments and paging](../../docs/local-mcp-research.md#universe-gross-total-return-ranks).

## Gross total-return sector heatmap

Use `sector_total_return_heatmap(membership_csv, prices_csv, sectors_csv, calendar_csv, ...)` with the ranking's baseline, effective and known cutoffs and quote currency. Optional split and dividend files apply by listing ID. The report gives exact sector weights, breadth and contributions together with the full ranking and classification evidence. The same wheel exposes the read-only `sector_total_return_heatmap_as_of` MCP tool with resumable listing pages and full totals. [Python and native example](../../docs/sector-heatmap.md#native-and-python-gross-sector-heatmaps) · [MCP heatmap](../../docs/local-mcp-research.md#gross-total-return-sector-heatmap).

## Compare gross sector heatmaps

```python
report = engine.compare_sector_total_return_heatmaps(
    membership_csv, prices_csv, sectors_csv, calendar_csv, currency="USD",
    baseline_at="2025-06-02T14:00:00Z",
    before_effective_at="2025-06-02T14:10:00Z",
    before_known_at="2025-06-02T14:12:00Z",
    after_effective_at="2025-06-02T14:10:00Z",
    after_known_at="2025-06-02T14:18:00Z",
    splits_csv=splits_csv,
    dividends_csv=dividends_csv,
)
assert report.before.contribution == 6_400_000
assert report.after.contribution == 2_800_000
```

Each side has the same exact fields as `sector_total_return_heatmap`. In the bundled example, the difference is −3.6 percentage points. [Source inputs and native command](../../docs/sector-heatmap.md#compare-gross-sectors-from-the-sdks-and-cli).

Use the same inputs in the read-only MCP tool `compare_sector_total_return_heatmaps_as_of`. Each page keeps both snapshots and their full totals, even after one side has exhausted its listings. [MCP comparison contract](../../docs/local-mcp-research.md#compare-gross-sector-heatmaps).

## Universe net total-return ranking

The wheel also exposes the read-only MCP tool `screen_universe_net_total_return_as_of` for exact paged results. [MCP inputs and paging](../../docs/local-mcp-research.md#universe-net-total-return-ranks).

Call `engine.screen_universe_net_total_return(membership_csv, prices_csv, calendar_csv, currency=..., baseline_at=..., effective_at=..., known_at=..., splits_csv=..., dividends_csv=...)` with authorized CSV text. The optional dividend report's `withholding_per_share` field supplies the deduction. An unknown withholding amount leaves the listing unranked, with the affected close in `missing_withholding_at`. Return and index values use exact integers. [Net ranking wire format and fixture](../../docs/research-universe-screen.md#net-total-return-ranking).

## Compare linked return ranks

Call `compare_universe_total_return_ranks` with both effective/known cutoff pairs and a shared baseline. Pass `net=True` for reported net returns. Rows retain membership and ranking evidence for both cutoffs, with exact signed movement when both windows are complete. [Protocol and cutoff examples](../../docs/research-universe-screen.md#compare-linked-return-ranks).

## Net total-return sector heatmap

Call `sector_net_total_return_heatmap(membership_csv, prices_csv, sectors_csv, calendar_csv, currency=..., baseline_at=..., effective_at=..., known_at=...)` with optional `splits_csv` and `dividends_csv`. Its `NetSectorHeatmap` exposes integer contribution ticks, both weight totals and separate `missing_withholding_at` and `missing_close_at` values. The SDK reconciles each sector and listing to the full snapshot. [Net sector methodology and native protocol](../../docs/sector-heatmap.md#net-total-return-sector-heatmap).

The installed MCP server exposes the same net sector snapshot through `sector_net_total_return_heatmap_as_of` with bounded continuation pages. [MCP arguments and paging](../../docs/local-mcp-research.md#net-total-return-sector-heatmap).

Call `compare_sector_net_total_return_heatmaps` with the same inputs and separate before and after cutoff pairs. Its `NetSectorHeatmapComparison` contains both net snapshots. The read-only MCP tool `compare_sector_net_total_return_heatmaps_as_of` provides bounded pages. [Net sector comparison](../../docs/sector-heatmap.md#compare-two-net-sector-heatmaps).

## Valuation screen

`screen_universe_valuation` ranks the active listings. Call with membership, issuer links, financial filings and capitalization CSVs plus exact effective and known cutoffs, selected metric and annual or trailing basis. Exact amounts are returned as integers. [Valuation SDK and fixture](../../docs/research-universe-screen.md#valuation-screen).

## Sector valuation ranks

Use `screen_sector_valuation` with sector classifications and the valuation inputs to compare point-in-time peers. Each group retains the entire sector count and exact median alongside the member rank and classification evidence. [Sector valuation SDK and wire format](../../docs/research-universe-screen.md#sector-valuation-ranks).
