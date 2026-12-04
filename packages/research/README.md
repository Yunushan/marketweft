# MarketWeft Research SDK

The TypeScript SDK evaluates versioned time-series formulas against user-supplied OHLCV. It uses the same checked-in Rust WebAssembly module as the terminal.

Download `marketweft-research-0.17.0.tgz` from the `research-sdk-attempt-N` artifact of a successful MarketWeft verification run. Install the archive in your project, then load the bundled engine and read your own CSV in Node.js 22.12 or later. [GitHub Actions](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

```sh
npm install --offline ./marketweft-research-0.17.0.tgz
```

```js
import { readFile } from 'node:fs/promises'
import { createResearchEngine, MARKET_CORE_WASM_URL } from '@marketweft/research'

const wasm = await readFile(new URL(MARKET_CORE_WASM_URL))
const research = await createResearchEngine(wasm)
const bars = research.parseBars(await readFile('./history.csv', 'utf8'))
const result = research.evaluateFormula('close - sma(close, 3)', bars)
```

The CSV header is `time,open,high,low,close,volume`. Bars use UTC seconds and exact integer millionths. Formula results carry the grammar version and return `bigint` millionths or `null` in input order. Supply an observed prefix to reproduce the result at an earlier cutoff. A formula can also take an ordered array of custom definitions with `name`, `parameters` and `body`.

Browser hosts can supply the same engine bytes in an `ArrayBuffer` from their own asset loader.

Call `evaluateScalarPlugin(module, ticks)` to run a binary WebAssembly module against one explicit signed 64-bit `bigint` in millionths. For the portable release's `scalar-increment.wasm`, `research.evaluateScalarPlugin(await readFile('./scalar-increment.wasm'), -123456789n)` returns `-123456788n`. [Scalar plugin ABI and resource limits](../../docs/time-series-language.md#scalar-wasm-plugins)

Use `evaluateScalarPluginSeries(module, bars, from, through)` for up to 256 closes in an inclusive UTC range. The result lists each observed time, source close and plugin output. The last two values are exact `bigint` millionths. [Scalar plugin close series](../../docs/time-series-language.md#scalar-plugins-on-observed-closes)

Call `monthlyReturns(bars, firstYear, lastYear, observedThrough)` with whole UTC seconds for the cutoff. The result gives 12 ordered rows per year, each with its UTC window state, prior and current source closes, and a `bigint` percentage in millionths or `null`. [Monthly returns calendar](../../docs/chart-workspace.md#monthly-returns-calendar).

Call `macroAsOf(csv, publishedThrough, knownAt)` with an authorized economic calendar CSV and two exact UTC timestamp strings. The result includes each visible release's schedule, forecast and actual revision chain, with signed `bigint` values and both source timestamps. Use `macroIndex(csv)` to find the first observation in the CSV. [Economic calendar input and SDKs](../../docs/macro-calendar.md#research-sdks)

Call `portfolioScenarios(membershipCsv, pricesCsv, allocations, settings)` to resample joint returns or contiguous return blocks at independent UTC cutoffs. The result includes eligible block counts, listing coverage, percentiles and exact `bigint` path values. [Portfolio scenario SDKs](../../docs/portfolio-scenarios.md#research-sdks).

Call `portfolioFxAsOf(ratesCsv, reporting, effectiveAt, knownAt, amounts)` for exact foreign exchange conversions and source quote evidence. Supply known subtotals as `bigint` integer millionths. [Portfolio FX research SDKs](../../docs/portfolio-replay.md#portfolio-fx-research-sdks).

Call `portfolioAsOf(membership, holdings, closes, delistingTerms, effectiveAt, knownAt, dividends)` for the portfolio's point-in-time holdings, currency subtotals and optional dividends. With a reported withholding column, the same `bigint` income figures distinguish gross receivables, net payments and withholding. [Portfolio dividend withholding](../../docs/portfolio-replay.md#reported-portfolio-dividend-withholding)

Call `crossSectionReplay(membership, prices, liquidity, from, through, known, config, actions)` to run the simulated ranking and cash ledger on local reports. Dividend postings with reported withholding preserve signed gross, withheld and net amounts, together with the receipt ID for net cash that reaches the paper account. [Paper dividend withholding](../../docs/paper-corporate-cash.md#reported-paper-dividend-withholding)

Call `easeOfMovement(period, bars)` or `negativeVolumeIndex(bars)` for exact values indexed by observed bars. Each result carries `bigint` millionths or `null` for an unavailable observation. [Ease of Movement and Negative Volume Index](../../docs/chart-workspace.md#ease-of-movement-and-negative-volume-index)

Call `rollingOhlcVolatility(period, bars)` for both intrabar estimates. Each row carries `garmanKlass` and `rogersSatchell` as `bigint` millionths of a percentage point. Both values are `null` until the window is full and while it contains a nonpositive price. [Garman–Klass and Rogers–Satchell volatility](../../docs/chart-workspace.md#garmanklass-and-rogerssatchell-volatility)

Call `fractalAdaptiveMovingAverage(period, bars)`, `digitalCloseFilters(period, bars)` and `roofingFilter(lowPeriod, highPeriod, bars)` for adaptive, low-pass, high-pass and band-limited price series. Results use signed `bigint` price ticks or `null` during warm-up. The paired digital filter returns `superSmoother` and `highPass` fields. [Adaptive and digital filters](../../docs/chart-workspace.md#adaptive-and-digital-filters)

Call `candleRanges(bars)` for `lowerWick`, `body`, `upperWick` and `total` on each observed candle. Each field is an exact `bigint` in price ticks and the body is close minus open. [Candle range breakdown](../../docs/chart-workspace.md#candle-range-breakdown)

Call `formulaWalk(instrument, calendar, bars, trades, interval, query)` for completed strategy training and test folds. The optional `query.objective` selects `ending-equity` or `lowest-drawdown`. Results include exact `bigint` training scores and the selected candidate's test receipts. [Training objectives](../../docs/formula-walk-forward.md#training-objective)

Call `rollingCloseForecastErrors(period, bars)` for the current fit residual, prior one-step forecast error and mean absolute forecast error. Fields return signed price ticks as `bigint`, or `null` until their own windows are complete. [Forecast error studies](../../docs/chart-workspace.md#regression-residual-and-forecast-errors)

Call `gapAndBody(bars)` for the preceding observation time and its close, opening gap, signed body and total close change. Prices use exact `bigint` ticks. The first row is `null`. [Gap and body contributions](../../docs/chart-workspace.md#gap-and-body-contributions)

Call `rollingLogVolatility(period, bars)` for `parkinson`, `yangZhang`, `closeRealized` and `bipower` at each observed bar. Each field is a `bigint` millionth of a percentage point or `null` when its own inputs are unavailable. At period one, Yang–Zhang and Bipower stay unavailable. [Rolling log volatility](../../docs/chart-workspace.md#rolling-log-volatility)

Call `recordedTradeMarkouts(instrument, tradesCsv, depthCsv, query)` with UTC `from`, `through`, and `known` strings plus `horizonSeconds` and `maxQuoteAgeSeconds`. Each row includes the classified trade, horizon UTC in Unix seconds, exact quote evidence and a status. The signed `markoutHalfTicks` is a `bigint` in units of 0.0000005 or `null` when unavailable. [Recorded trade markouts](../../docs/recorded-footprint.md#recorded-trade-markouts)

Use `sessionTotalReturns(calendar, intervalSeconds, bars, knownAt, { instrument, currency, splitsCsv, dividendsCsv })` for gross total-return replay. The two report CSVs are optional. Outputs retain exact `bigint` price and cash ticks, split factors, report observations, signed percent millionths and linked index millionths. Missing fields use `null`. [Total-return replay contract and examples](../../docs/historical-replay.md#point-in-time-session-total-returns)

Call `sessionNetTotalReturns(calendar, intervalSeconds, bars, knownAt, { instrument, currency, splitsCsv, dividendsCsv })` for cash after reported withholding. The `NetSessionTotalReturn` row uses the same exact fields and adds the `missing-withholding` status, with null cash, percent and index when the withholding on a positive dividend is unknown. [Net replay contract and example](../../docs/historical-replay.md#net-session-total-returns)

### Session total-return comparison

Use `compareSessionTotalReturns(calendar, intervalSeconds, knownAt, currency, series, benchmark)` with two distinct instruments on the same raw bar grid and in the same quote currency. Each leg provides `instrument`, `bars`, and optional `splitsCsv` and `dividendsCsv`. Rows contain both total-return results and `activePercent`, the exact difference rounded to bigint millionths of a percentage point. If either leg has no return, `activePercent` is `null`. [Benchmark replay and fixtures](../../docs/historical-replay.md#benchmark-relative-session-total-returns).

Use `compareSessionNetTotalReturns(calendar, intervalSeconds, knownAt, currency, series, benchmark)` for net cash and returns on both legs. The same paired result shape includes each leg's `missing-withholding` status and preserves a zero active return as `0n`. [Net comparison replay and fixtures](../../docs/historical-replay.md#net-benchmark-comparison)

Use `sessionWeekdayReturns(calendar, intervalSeconds, bars, knownAt)` for completed session returns and seven weekday distributions. Supply calendar CSV text, original bars on its interval grid and a whole UTC cutoff second. The result includes prior and current close evidence and `bigint` returns in millionths of a percentage point. [Session returns by weekday](../../docs/historical-replay.md#session-returns-by-weekday)

Call `sessionRelativeVolume(calendar, intervalSeconds, bars, lookbackSessions, knownAt)` for causal session-relative volume with integer UTC observation cutoffs, exact offset and duration, and the count of comparable earlier sessions. [Session relative volume](../../docs/historical-replay.md#session-relative-volume)

Call `equityConcentrationAsOf(membershipCsv, holdingsCsv, pricesCsv, effectiveAt, knownAt)` for ranked source-currency groups and known gross marked share values. Both marks and weights use `bigint`. [Equity concentration SDKs](../../docs/portfolio-replay.md#equity-concentration-sdks).

Call `equityTargetDriftAsOf(membershipCsv, holdingsCsv, pricesCsv, termsCsv, targetsCsv, effectiveAt, knownAt)` to compare actual equity weights with reported targets. The result includes both cutoffs and exact `bigint` weights and drift. [Equity target research SDKs](../../docs/portfolio-replay.md#equity-target-research-sdks)

Call `ichimokuMidpoints(conversionPeriod, basePeriod, bars)` for the exact signed Conversion and Base ticks from each complete trailing high–low range. Each window has its own warm-up. [Ichimoku Conversion and Base](../../docs/chart-workspace.md#ichimoku-conversion-and-base).

Use `ichimokuLeadingSpans(conversionPeriod, basePeriod, longPeriod, bars)` for `spanA` and `spanB` at the source bars where they become available. The SDK returns one row for each supplied bar, with no synthetic timestamps. [Ichimoku Cloud](../../docs/chart-workspace.md#ichimoku-cloud).

Call `ichimokuLaggingSpan(bars)` for exact source closes and both UTC timestamps. Each result stays at its source index and includes `displayedIndex`. The first 26 results are `null`. [Ichimoku Lagging Span](../../docs/chart-workspace.md#ichimoku-lagging-span).

Use `raffRegressionChannel(startAt, endAt, bars)` with two source UTC seconds and the observed bars. The exact result includes fitted endpoints, the number of observations and the symmetric half-width in `residualTicks`. The result is `null` when either anchor is absent. [Raff Regression Channel](../../docs/chart-workspace.md#raff-regression-channel).

Use `theilSenRegression(startAt, endAt, bars)` for a median-slope fit and its median absolute close residual. It returns exact endpoint and half-width ticks, plus the observation count. A missing anchor returns `null`. Each selected window can contain up to 512 observed closes. [Theil–Sen Regression](../../docs/chart-workspace.md#theilsen-regression)

Use `regressionMeanErrorBand(startAt, endAt, bars)` at two exact observed UTC anchors for the fitted price and standard error half-width in `bigint` ticks at each selected close. It returns `null` while an anchor is unavailable. [Regression Mean Error Band](../../docs/chart-workspace.md#regression-mean-error-band)

Use `quadraticRegressionChannel(startAt, endAt, bars)` for a quadratic fit over two exact observed UTC anchors and at least three closes. The result includes the observation count, each fitted price in `fittedTicks`, the endpoints, the minimum fitted price and the maximum residual. A missing anchor returns `null`. [Quadratic Regression Channel](../../docs/chart-workspace.md#quadratic-regression-channel)

Use `parabolicSar(bars)` to calculate one row per observed bar. Active `up` and `down` levels are exact price ticks returned as `bigint`. Both fields are `null` on the first observation, and each subsequent row has one active field. [Parabolic SAR](../../docs/chart-workspace.md#parabolic-sar)

Use `rollingCloseMedianAbsoluteDeviation(period, bars)` for the unscaled median absolute deviation of each complete trailing close window. It returns exact `bigint` ticks and a `null` prefix during warm-up. [Close Median Absolute Deviation](../../docs/chart-workspace.md#close-median-absolute-deviation)

Use `rollingForecastOscillator(period, bars)` for the signed difference from the prior one-step close forecast, scaled by the observed close. The method returns exact `bigint` millionths of a percentage point or `null` when a forecast is unavailable or the current close is zero. [Forecast Oscillator](../../docs/chart-workspace.md#forecast-oscillator)

Use `rollingMannKendallTrend(period, bars)` for tie-adjusted signed `bigint` Z-score millionths over observed closes. It returns `null` for warm-up and zero variance. [Mann–Kendall Trend Z-score](../../docs/chart-workspace.md#mannkendall-trend-z-score)

Use `rollingCloseDirectionRuns(period, bars)` for a signed `bigint` Z-score in millionths, or `null` before a full window or when the conditional run-count variance is zero. [Close direction runs](../../docs/chart-workspace.md#close-direction-runs-z-score)

Use `rollingCloseInterquartileRange(period, bars)` for the difference between the exact type 7 third and first quartiles in each complete trailing close window. It returns `bigint` price ticks and a `null` warm-up. [Close Interquartile Range](../../docs/chart-workspace.md#close-interquartile-range)

Use `sectorHeatmap` or `compareSectorHeatmaps` for classification and weight evidence at known and effective cutoffs. Each snapshot and sector group exposes `breadth` with exact advance, decline, unchanged, missing and net advance counts. `netAdvances` is `null` if no member has both closes. [Sector breadth](../../docs/sector-heatmap.md#sector-breadth)

For point-in-time universe screening, call `universeScreen` with the membership CSV, prices CSV and exact baseline, effective and known UTC times. The ordered rows contain their selected close observations and exact `bigint` return units. [Universe screening](../../docs/research-universe-screen.md). Call `universeScreenReport` with the same inputs to include exact advancing, declining, unchanged and missing counts with the ranked rows. [Market breadth report](../../docs/research-universe-screen.md#market-breadth-report). Use `marketBreadthSeries` with an explicit UTC grid to return per-interval counts and cumulative net advances. [Cumulative market breadth](../../docs/research-universe-screen.md#cumulative-market-breadth).

Pass the six-column price format to replay withdrawals. Affected screen rows expose `baselineWithdrawnAt` or `currentWithdrawnAt` in Unix seconds beside the unavailable close. [Close withdrawal example](../../docs/universe-screen.md#close-withdrawals)

Use `compareUniverseRanks` with a shared baseline and separate effective and known cutoffs to compare ranks. The result carries both snapshots’ membership and close evidence, exact `bigint` values and rank movement. [Rank comparison example](../../docs/research-universe-screen.md#compare-rank-snapshots).

Call `recordedDepthSweep(instrument, csv, knownAt, side, size, limit?)` to estimate an immediate buy or sell using the displayed depth at an exact UTC cutoff. Pass size and limit as decimal strings. The result carries exact snapshot and last-received sequence IDs. Its `execution` is null while the book is unsynchronized. Quantities and average price use bigint millionths, and signed notional uses bigint trillionths. [Depth sweep example](../../docs/recorded-depth.md#simulate-a-depth-sweep).

Call `classifyRecordedTrades(instrument, trades, depth, { from, through, known, maxQuoteAgeSeconds })` with the original trade and depth CSVs. It returns observed trades in capture order with exact bigint prices, sizes and sequence IDs. Each row records whether its side came from the source or a quote-based inference. The quote evidence includes separate observation and event times for the best bid and ask. [Trade classification](../../docs/recorded-footprint.md#classify-trade-sides-from-recorded-quotes).

Call `paperDepthIndex(instrument, controls, depth)` for the combined control and depth observation checkpoints. Use `paperDepthReplay(instrument, controls, depth, knownAt, config)` for the exact account, depth status, last captured frame and receipts at a UTC cutoff. [Paper depth matching](../../docs/paper-ledger.md#match-paper-orders-against-recorded-depth).

For financial filings, call `financialIndex(filings, caps)` to list issuers and suggested valuation times. Call `financialSnapshot(filings, caps, issuer, valuationAt, knownAt)` with the original CSV strings and exact UTC cutoff strings. The result includes the annual valuation, the selected quarterly vintages and the trailing flow values in `bigint` millionths or `null`. [Financial filings](../../docs/financial-statements.md#quarterly-filings-and-trailing-twelve-months).

The snapshot's `quarterlyValuation` includes trailing P/E, trailing P/S and latest-quarter P/B. A flow multiple is `null` when trailing coverage is unavailable. Consult `trailing.kind` for the coverage reason. Each other value includes either a fixed-point multiple or its calculation status. [Valuation basis](../../docs/financial-statements.md#choose-a-valuation-basis).


## Option snapshots and American valuations

Use `optionIndex(underlying, quotes)` to read the instrument, currency and first observation time. Call `optionSnapshot(underlying, quotes, effectiveAt, knownAt, maxAge)` to query local CSV strings at independent UTC cutoffs. The selected quotes retain exact `bigint` amounts and source timestamps. Each option result is either European analytics or an availability status.

```js
const effective = '2025-04-03T14:00:00Z'
const known = '2025-04-03T14:06:00Z'
const underlying = await readFile('./underlying.csv', 'utf8')
const quotes = await readFile('./option-quotes.csv', 'utf8')
const cash = await readFile('./cash-dividends.csv', 'utf8')
const value = research.americanOptionCashImplied(
  underlying, quotes, cash, 'APR-AM-C90', effective, known, 300, 128,
)
if (typeof value !== 'string') {
  console.log(value.price, value.volatility, value.dividends.map(row => row.amountPerShare))
}
```

The last three parameters are the known time, maximum quote age in seconds and lattice step count. Call `americanOptionCashPrice` with an annual volatility fraction before the step count for direct pricing. `americanOptionPrice` and `americanOptionImplied` use the continuous-yield model and omit the cash CSV argument. On the synthetic fixture, the revised reports yield a USD 16.234568 model price, 32.53% implied volatility and exact cash amounts of `1000000n` and `9000000n` per share in millionths. [Option CSV schema and replay cutoffs](../../docs/option-chain.md).

Call `portfolioAllocationAsOf(membershipCsv, pricesCsv, listingIds, query)` to estimate long-only portfolio weights from common observed returns. The query takes `from`, `through`, `known` and `intervalSeconds`. The result carries the applied cutoffs, each listing's return count and both weights in basis points. [Portfolio allocation SDKs](../../docs/portfolio-scenarios.md#portfolio-allocation-sdks)

Set `maximumWeightBasisPoints` on the query for a uniform per-listing ceiling. The result echoes an explicit ceiling even when there are too few common returns to estimate weights.

Call `recordedNotionalBars('NASDAQ:NVDA', tradesCsv, 5_000_000n, '2025-06-02T14:00:02Z')` to build notional bars with an inclusive cutoff and a five-unit target. Each row includes `grossNotionalTrillionths` and both capture sequences as `bigint`. [Recorded notional bar SDKs](../../docs/recorded-tick-bars.md#recorded-notional-bar-sdks)

Call `listingDownsideRiskAsOf(membershipCsv, closesCsv, 'A', 'B', query)` with `from`, `through`, `known`, `intervalSeconds`, `windowPeriods` and `volatilityPeriods`. The result preserves each window’s observed loss counts and risk metrics. [Downside risk SDKs](../../docs/listing-risk.md#downside-risk-sdks)

Call `recordedTradePrints('NASDAQ:NVDA', tradesCsv, '2025-06-02T14:00:00Z')` to query prints in capture order. Each row retains separate execution and observation seconds, exact sequence, price and size as `bigint`, and reported side. [Recorded print SDKs](../../docs/recorded-tick-bars.md#recorded-print-sdks)

Call `rollingCloseStandardDeviation(20, bars)` to calculate population standard deviation across trailing closes. Each full window returns price millionths as `bigint`. Warm-up returns `null`. [Close Standard Deviation](../../docs/chart-workspace.md#close-standard-deviation)

Call `leastSquaresMovingAverage(14, bars)` for the least-squares fitted close at the last observed index of each full window. The SDK returns exact price millionths as `bigint` or `null` before the full window. [Least Squares Moving Average](../../docs/chart-workspace.md#least-squares-moving-average)

Call `replayCandlePatterns(calendarCsv, 60, bars, knownAt)` to classify completed raw candles using an inclusive UTC cutoff in Unix seconds. Each match identifies its pattern, final candle index and observation second. [Candlestick pattern rules](../../docs/candlestick-patterns.md)

Pass `'range'` as the fifth argument to scan strict inside and outside bars in consecutive intervals of one session. [Inside and outside bars](../../docs/candlestick-patterns.md#inside-and-outside-bars)

Call `observedTimeUnderwater(bars)` for elapsed UTC seconds since the most recent running peak. Each observation returns the peak UTC second, exact peak close as `bigint` millionths and elapsed seconds. [Time Underwater](../../docs/chart-workspace.md#time-underwater)

Call `rollingCloseOrderStatistics(20, bars)` for the median and the current close's percentile rank in each complete trailing window. Both results use `bigint` millionths, in price units and percentage points respectively. The warm-up values are `null`. [Rolling Median and Close Percentile Rank](../../docs/chart-workspace.md#rolling-median-and-close-percentile-rank)

Call `dividendLedger(instrument, csv, shares)` for fixed whole-share entitlements, or `dividendPositionLedger(instrument, csv, positions)` for dated positions. Each event gives its observation time and signed currency movements as `bigint` millionths. Reports with `withholding_per_share` include net cash and withheld amounts. [Reported dividend withholding](../../docs/cash-dividends.md#reported-withholding)

## Long-shadow candlestick patterns

Pass `"long-shadow"` to `replayCandlePatterns(calendar, interval, bars, knownAt, selection)` to scan for Hammer, Hanging Man, Inverted Hammer and Shooting Star. The returned bar indexes are aligned with the input and carry the exact observed session close. [Rules and sample](../../docs/candlestick-patterns.md#long-shadow-patterns).

## Cumulative return distribution

Call `engine.observedReturnEcdf(observations)` with ascending UTC close observations. The shared engine returns the eligible, unavailable and unchanged pair counts and the ordered steps. Each step carries the exact change and prior close as bigint ticks, the rounded return in millionths of a percentage point, the number of ties and cumulative count and the first and last ending UTC seconds. Slice the observations at the inclusive UTC cutoff to reproduce an earlier curve. [Chart and sample](../../docs/chart-workspace.md#cumulative-return-distribution-chart)

## Return lag scatter

Use `engine.observedReturnLag(lag, observations)` with a whole lag from 1 to 32 and ascending UTC close observations. The result counts unavailable windows and returns the paired earlier and later returns in ending UTC order. Each value has a signed bigint percentage in millionths of a percentage point and both exact source timestamps and close prices. Use an inclusive input prefix to reproduce the earlier chart. [Chart and sample](../../docs/chart-workspace.md#return-lag-scatter-chart)

## Annual return paths

Call `engine.annualReturnPaths(bars, firstYear, lastYear, knownThrough)` for up to 30 consecutive UTC years. Each row includes the calendar window, prior December baseline, current month close and nullable signed year-to-date percentage in bigint millionths. The percent is supplied for completed months with both source closes and a usable baseline. [Chart and example](../../docs/chart-workspace.md#annual-return-paths-chart)

## Monthly seasonality

Call `engine.monthlySeasonality(bars, firstYear, lastYear, knownThrough)` with up to 30 consecutive UTC years and the inclusive cutoff in UTC seconds. It returns all twelve months with observed, unavailable and pending counts, first and last eligible years and a nullable five-number distribution. Return values are bigint millionths of a percentage point. [Chart and example](../../docs/chart-workspace.md#monthly-seasonality-chart)

## Drawdown episodes

Call `engine.observedDrawdownEpisodes(observations)` with ascending UTC close observations. Use the inclusive UTC prefix for the historical cutoff. The result gives unavailable closes and ordered recovered, open or interrupted episodes. Each episode carries its signed depth in bigint millionths of a percentage point, elapsed UTC seconds and exact peak, trough and end close prices and timestamps. [Chart and example](../../docs/chart-workspace.md#drawdown-episodes-chart)

## Return lag correlation

Call `engine.observedReturnLagCorrelation(maxLag, observations)` with a whole maximum lag from 1 to 32 and ascending UTC close observations. The result contains one row for each lag, with the signed coefficient in millionths, eligible and unavailable pair counts and nullable first and last later close times. A missing coefficient is `null`. Slice the observations at the inclusive cutoff to recover an earlier curve. [Chart and sample](../../docs/chart-workspace.md#return-lag-correlation-chart)

## Normal Q–Q

Pass ascending UTC close observations to `engine.observedNormalQq(observations)`. Use the inclusive historical prefix for the cutoff you want. The result contains `unavailable` and `unchanged` counts and the full set of points. Each point carries the signed quantile in millionths of a standard deviation, the return as a bigint in millionths of a percentage point, and both exact close prices and times. [Normal Q–Q chart](../../docs/chart-workspace.md#normal-qq-chart)

## Return distribution

Use `observedReturnDistribution(widthBasisPoints, observations)` with 1 to 10,000 basis points and ascending UTC seconds. Pass bars directly or supply `{ time, close }` rows with `null` for unavailable closes. Each bin returns its exact lower and exclusive upper bound as `bigint` millionths of a percentage point, its count and its first and last contributing times. The report also counts eligible, unavailable and unchanged pairs. Slice the inputs at the observation cutoff to reproduce an earlier report. [Chart and example](../../docs/chart-workspace.md#return-distribution-chart).

## Ulcer Index

Use `ulcerIndex(period, bars)` to return the root-mean-square percentage drawdown from each close’s trailing high. Results are `bigint` in millionths of a percentage point, with `null` during warm-up or after a nonpositive close interrupts the windows. [Chart and fixture](../../docs/chart-workspace.md#ulcer-index).

## Recorded price profiles

Use `recordedPriceProfile(instrument, tradesCsv, query, valueAreaBasisPoints)` to retrieve signed volume-at-price bins and distinct time-price opportunities. Set `from`, `through`, `known`, `bucketSeconds` and `priceWidth` inside the query. Exact price ticks and area weights are `bigint`, and an empty profile has `null` volume and time-price areas. [Recorded price profile examples](../../docs/price-profiles.md#research-interfaces).

## Session total returns with price observations

Use `engine.observedSessionTotalReturns(calendarCsv, intervalSeconds, knownAt, currency, series)` for one history. Call `engine.compareObservedSessionTotalReturns(calendarCsv, intervalSeconds, knownAt, currency, series, benchmark)` for both histories and a signed `activePercent` in bigint millionths of a percentage point. Each leg takes a canonical `instrument`, optional `splitsCsv` and `dividendsCsv`, and `prices` as either `{ kind: 'provider', csv }` or `{ kind: 'raw', bars }`.

`knownAt` is inclusive and uses integer UTC seconds. Each row preserves the scheduled close. `priorPriceObservation` and `currentPriceObservation` carry the bar time, provider observation time and `upsert` or `withdraw` action. Raw prices and unreported provider bars have null observation evidence. With withdrawn evidence, the close and its dependent return are unavailable. A provider CSV accepts up to 8 MiB. [Replay cutoffs and fixture](../../docs/historical-replay.md#price-observation-history-for-total-returns)

Use `observedSessionNetTotalReturns` or `compareObservedSessionNetTotalReturns` with the same arguments to include reported withholding. Net results preserve provider price observations and show `missing-withholding` when a positive distribution lacks a reported withholding amount. [Example and cutoff rules](../../docs/historical-replay.md#net-returns-with-price-observations)

## Gross sector heatmap comparison

Call `compareSectorTotalReturnHeatmaps(membershipCsv, pricesCsv, sectorsCsv, query, before, after)` to return two gross sector snapshots with exact rank, weight and corporate-report evidence. Both snapshots share the baseline, currency, calendar and action reports. The `before` and `after` arguments each take `effective` and `known` UTC strings. The report contains the original typed snapshots in the same order as the supplied cutoffs. [Comparison contract](../../docs/sector-heatmap.md#compare-two-gross-sector-heatmaps).

## Universe net total-return ranking

Use `universeNetTotalReturnScreen(membershipCsv, pricesCsv, query)` with the same raw prices, shared baseline, calendar, currency and corporate reports as the gross ranking. The return window uses cash after explicitly reported withholding. `missingWithholdingAt` identifies the affected scheduled close for a `missing-withholding` row. Linked index and return ticks are `bigint`. [Cutoff rules and examples](../../docs/universe-screen.md#net-total-return-ranking).

## Compare linked return ranks

Call `compareUniverseTotalReturnRanks` or `compareUniverseNetTotalReturnRanks` with the common ranking inputs and two independent effective/known cutoff pairs. Each listing retains its membership and ranking evidence on both sides, with a signed places-gained count and exact return change when both windows are complete. [Protocol and cutoff examples](../../docs/research-universe-screen.md#compare-linked-return-ranks).

## Net total-return sector heatmap

Use `sectorNetTotalReturnHeatmap(membershipCsv, pricesCsv, sectorsCsv, query)` with the same calendar, split, dividend and cutoff inputs as the net rank. The returned `NetSectorHeatmap` contains exact `bigint` attribution, covered and known weights, and a `missingWithholdingAt` value on affected ranking rows. [Net sector methodology and fixture](../../docs/sector-heatmap.md#net-total-return-sector-heatmap).

Use `compareSectorNetTotalReturnHeatmaps(membershipCsv, pricesCsv, sectorsCsv, query, before, after)` with separate `ScreenCutoff` pairs. Both snapshots carry exact `bigint` attribution and independent withholding evidence. [Net sector comparison](../../docs/sector-heatmap.md#compare-two-net-sector-heatmaps).

## Valuation screen

`universeValuationScreen` ranks the active listings. Call with membership, issuer links, financial filings and capitalization CSVs plus exact effective and known cutoffs, selected metric and annual or trailing basis. Multiple ticks and amounts are returned as bigints. [Valuation SDK and fixture](../../docs/research-universe-screen.md#valuation-screen).

## Sector valuation ranks

Use `sectorValuationScreen` with sector classifications and the valuation inputs to compare point-in-time peers. Each group retains the entire sector count and exact median alongside the member rank and classification evidence. [Sector valuation SDK and wire format](../../docs/research-universe-screen.md#sector-valuation-ranks).

## Valuation-ranked paper replay

Call `engine.crossSectionValuationReplay(membership, prices, liquidity, from, through, known, config, valuation, actions?)` with the recorded execution liquidity and paper account settings. The `valuation` object supplies `issuerLinks`, `filings`, `caps`, `metric` and `basis`. The replay uses each decision as both cutoffs and returns the existing paper ledger fields with `valuationSelections`. Each selection preserves the exact capitalization, denominator and multiple as `bigint` and includes source IDs and observation times. [File formats and offline walkthrough](../../docs/cross-sectional-paper.md#valuation-ranked-paper-replay).

## Valuation walk-forward

Call `crossSectionValuationWalk` with the membership, prices, liquidity, UTC cutoffs, paper settings, valuation CSVs and walk-forward settings. Candidates use the same **metric:basis:top listings** notation as the terminal. The folds report exact training and test scores, including windows with no eligible training winner. [Valuation walk-forward](../../docs/cross-sectional-walk-forward.md#valuation-walk-forward).

## Total-return ranking history

Call `universeTotalReturnHistory` with membership and close CSVs, a calendar, quote currency, `fromAt`, `throughAt`, `knownAt`, `lookbackSessions`, `topListings` and `net`. Optional split and dividend reports use the same formats as the snapshot rankings. Each decision preserves its exact baseline, ranked and unavailable counts, and the source evidence behind the selected listings. [Total-return ranking history](../../docs/universe-screen.md#total-return-ranking-history).

## Paper ledger splits

Call `paperIndex` for observed event cutoffs and `paperReplay` with the event CSV, UTC cutoff and paper account settings. Extended reports can carry confirmed split postings and cash-in-lieu settlements. `splitPostings` is present when the cutoff includes accepted splits. Whole shares, cost and cash use exact integers. [Event format and verification](../../docs/paper-ledger.md#paper-ledger-splits).

## Split-adjusted strategy replay

Call `crossSectionSplitReplay` with membership, raw closes, recorded liquidity, listing-prefixed split reports, cutoffs and replay settings. The result includes chronological `splitPostings` with stable listing IDs, report and posting times, and fractional-cost evidence. [Split-adjusted replay](../../docs/cross-sectional-paper.md#split-adjusted-strategy-replay).

## Total-return paper strategies

Call `crossSectionTotalReturnReplay` with membership, raw closes, recorded liquidity, cutoffs, position and order settings, and the calendar and action sources. The lookback is in sessions. The result contains `returnSelections` with linked-rank evidence, as well as raw receipts, split postings and observed dividend cash. [Total-return paper strategies](../../docs/cross-sectional-paper.md#total-return-paper-strategies).

## Strategy cash-in-lieu

Pass `{ currency, csv }` as the final optional argument to `crossSectionSplitReplay`, or pass `settlementsCsv` in the sources for `crossSectionTotalReturnReplay`. The result includes `fractionMovements` with exact cash deltas and the source and receipt evidence when a settlement changes the account. [Input format and demo](../../docs/cross-sectional-paper.md#strategy-cash-in-lieu).

An eligible same-effective-time split ratio correction appears as a `correct-split` receipt. The current `splitPostings` row reflects the corrected ratio and basis. If a fractional settlement was already paid, `fractionMovements` records its reversal, followed by a new payment when the corrected fraction qualifies. [Split ratio corrections](../../docs/cross-sectional-paper.md#strategy-split-ratio-corrections).

An eligible cancellation or effective-time revision produces a `withdraw-split` receipt. Check `splitPostings` for the current active terms and `fractionMovements` for any settlement reversal. A replacement posts only once its effective time is within the requested horizon and its report is known. [Cancellations and rescheduling](../../docs/cross-sectional-paper.md#strategy-split-cancellations-and-rescheduling).

Corrections and withdrawals after accepted fills retain the original receipts and post revised basis and realized changes when the amendment is observed. Session strategies also report any dependent dividend adjustment in `dividendPostings`. [Revisions after fills](../../docs/cross-sectional-paper.md#strategy-split-revisions-after-fills).

An earlier split revision can recalculate several `splitPostings` rows with a shared amendment receipt ID. Each row retains its own `reportObservedAt` and split ID. Use `fractionMovements` to see the reversal and new payment for each affected claim. [Revisions across later splits](../../docs/cross-sectional-paper.md#strategy-revisions-across-later-splits).

A backdated replacement emits a single `move-split` receipt. Its effective time moves to the revised date and the receipt's observation records when the change was applied. Accepted execution receipts remain in the result with their original amounts. [Backdated split replacements](../../docs/cross-sectional-paper.md#strategy-backdated-split-replacements).

A first-time late report with dependent fills, distributions or later splits emits a `late-split` receipt. The original receipts remain in the result, and the recalculated basis and distribution movements become available at the report's observation time. [First-time late split reports](../../docs/cross-sectional-paper.md#strategy-first-time-late-split-reports).

During split restatement, accepted fills are ordered by their execution price timestamps, with receipt order breaking ties. A delayed fill priced before the effective boundary enters the pre-split position once the fill and split report are known. Receipt timestamps and execution amounts remain intact, and changes to basis, cash in lieu and dividend entitlement post at the split report observation. [Delayed fills across splits](../../docs/cross-sectional-paper.md#strategy-delayed-fills-across-splits).

Provide optional `delistingsCsv` in the sources for `crossSectionTotalReturnReplay`. The result includes `delistingClaims` and `delistingPostings` with observed terms, retired quantities and exact payment adjustments. Split reports can update an already paid claim at observation. Canceling a delisting restores recalculated shares and basis. [Delisting cash after split corrections](../../docs/cross-sectional-paper.md#strategy-delisting-cash-after-split-corrections).

Provide optional `successorSharesCsv` to include dated successor claims and the `successorDeliveries` journal in `crossSectionTotalReturnReplay`. The journal reports exact signed rational quantities, delivered balances and the position receipt for every posting. Late split changes post when observed and preserve the earlier delivery. [Successor deliveries after split revisions](../../docs/cross-sectional-paper.md#strategy-successor-deliveries-after-split-revisions).

Provide `capitalReturnsCsv` in the sources for `crossSectionTotalReturnReplay`, or pass `{ currency, csv }` after the optional cash-in-lieu terms in `crossSectionSplitReplay`. The result reports `capitalReturnClaims` and `capitalReturnPostings` with amended ex-time shares, signed payments by currency and paper receipt IDs. [Capital returns after split revisions](../../docs/cross-sectional-paper.md#strategy-capital-returns-after-split-revisions).

Pass `capitalReturnsCsv` to `universeTotalReturnHistory` in gross mode. In `crossSectionTotalReturnReplay`, set `rankCapitalReturns: true` alongside the CSV to use the same gross signal for paper decisions. Completed windows report `capitalReturnCount` and `capitalReturnReportAt` when a capital-return observation applies. [Gross rankings with capital returns](../../docs/universe-screen.md#gross-ranking-history-with-capital-returns).
