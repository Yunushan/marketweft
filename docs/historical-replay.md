# Session-aware historical replay

## Run the verified example

Open **Historical replay → Start demo** in the terminal. Use **Next event** for single steps, **Play** and **Pause** for continuous playback, and **Previous event** or **Reset** to rewind. The chart begins empty. The visible candles, last close, volume and moving averages are derived from the revealed prefix. Leaving replay returns to the live workspace view of the saved local history. [Schedule CSV](../crates/core/tests/fixtures/nyse-2025-replay-sessions.csv) · [Synthetic OHLCV CSV](../crates/core/tests/fixtures/nyse-2025-replay-ohlcv.csv).

The schedule encodes NYSE core cash equity sessions from October 31 through November 28, 2025. The OHLCV prices and volumes are project-generated. The calendar uses only the public facts needed for this fixture and records Eastern offset at each open. [NYSE core hours](https://www.nyse.com/trade/hours-calendars) · [NYSE Group holiday and early-close announcement](https://ir.theice.com/press/news-details/2024/NYSE-Group-Announces-2025-2026-and-2027-Holiday-and-Early-Closings-Calendar/default.aspx) · [NIST daylight saving rules](https://www.nist.gov/pml/time-and-frequency-division/popular-links/daylight-saving-time-dst).

| Boundary | UTC evidence |
| --- | --- |
| Friday, October 31 | 13:30 open and 20:00 close at UTC−04:00 |
| Monday, November 3 | 14:30 open and 21:00 close at UTC−05:00 |
| Missing 30-minute candle on November 3 | Interval starts at 15:00. Its absence becomes observable at 15:30. |
| Thanksgiving, November 27 | Closed day. No session or missing-bar events. |
| Friday, November 28 | 14:30 open and 18:00 early close at UTC−05:00. Seven 30-minute candles. |

The fixture produces 294 ordered events, consisting of 40 session boundaries, 253 observed candles and one missing interval. Native and Wasm tests compare SMA(20) and EMA(9) after each event with the corresponding fixed-point batch prefix.

## Replay an imported series

1. Import an authorized OHLCV CSV in the workspace. Label each row with its interval **start** in UTC. Convert end-stamped bars upstream before import so the saved source stays immutable.
2. Open **Historical replay**, select the imported instrument and choose a calendar CSV for the dataset's intended coverage. Supply a positive whole number of seconds for the bar interval.
3. Start replay and confirm that the opening UTC time and offset match the intended venue session. In replay, **Event time** identifies the interval or boundary. **Observed at** determines when that event may affect the chart.

```csv
date,open_utc,close_utc,utc_offset_minutes,kind
2025-11-28,2025-11-28T14:30:00Z,2025-11-28T18:00:00Z,-300,early
```

| Field | Contract |
| --- | --- |
| `date` | Opening date at the supplied offset in `YYYY-MM-DD` form. Multiple nonoverlapping segments can share a date. Omit unscheduled days and breaks. |
| `open_utc`, `close_utc` | Exact UTC second in `YYYY-MM-DDTHH:MM:SSZ` form. Supply chronological, nonoverlapping sessions from one venue, each up to 24 hours. The interval is open-inclusive and close-exclusive. |
| `utc_offset_minutes` | Signed integer offset in minutes at the opening, from −720 to 840. The value is checked against the trading date. Actual UTC boundaries determine the event clock. |
| `kind` | `regular` or `early`. Every row carries its own close, including an early close. |
| Bar interval | An integer from 1 to 86,400 seconds. The grid is anchored to each opening. If the final interval is shorter, observation occurs at the session close. |

The calendar accepts UTF-8, a maximum of 1 MiB, up to 10,000 segments and a replay of up to 200,000 events for 100,000 bars. Give the calendar full coverage of the imported bar times. MarketWeft rejects off-grid rows and bars outside the supplied sessions, including bars stamped at a close. A calendar can cover sessions before or after the first or last bar. Missing events then represent expected but absent rows across the covered slots.

## Observation model

An opening is visible immediately. The event time of a candle is its slot start. The earliest observation time of a complete candle or a missing slot is its slot end. This is a historical availability convention. A recorded provider arrival time, venue timestamp correction or as-of revision feed requires separate input. The engine reveals the last interval before closing a session. If the next segment opens at that exact second, its open follows the preceding close. Each event exposes only the prices available at its position.

Exchange closure and data gaps are different events. A gap within a covered session changes the replay clock while preserving the previous prices and bar count. The moving averages count observed closes across sessions and gaps. They retain their six-place fixed-point rounding and warm-up rules. Chart spacing is by observed bar index, so inspect the event clock for wall-time gaps.

Replay reads the history in memory and leaves the IndexedDB workspace and portable backup schema intact. The app keeps the replay cursor and calendar selection for the current view. Keep the exact calendar, source CSV, bar interval and app revision together for a repeatable analysis. The caller supplies the exchange schedule, time-zone resolution, and relevant data rights. Add separate CSVs for point-in-time stock splits and cash dividends. Dividend events can extend the replay after the last market session without revealing additional candles. Open Universe replay for a separate membership history with independent effective and knowledge cutoffs. Recorded provider arrival times can drive [total-return price observation replay](#price-observation-history-for-total-returns). The candle chart follows scheduled slots. Intrabar observations and order simulation remain roadmap items. [Universe membership](universe-membership.md) · [Stock splits](corporate-actions.md) · [Cash dividends](cash-dividends.md) · [Backlog](../ROADMAP.md).

## Point-in-time session total returns

Choose **Start total-return demo** in Historical replay, then open **Session total returns**. To use your own data, import raw OHLCV, upload the session calendar and optional split and cash dividend reports, then apply the raw price's three-letter **Quote currency** in the panel. The report uses the source's automated-use grant. Export also requires a current redistribution grant. [Source permissions](source-permissions.md)

A close becomes available when the session's exact final bar ends. The report compares each pair of consecutive scheduled closes. It takes the latest split and dividend terms observed by the replay cutoff and assigns each action to the first scheduled closing bar that starts at or after its effective time. A shortened bar becomes available at its actual end. Cash enters on the ex date. A late report can revise a completed row, and rewinding restores the earlier terms. A zero cash revision withdraws a distribution. [Split revisions](corporate-actions.md#split-revisions-and-cancellations) · [Dividend revisions](cash-dividends.md#accounting-and-revisions)

The gross return values one prior-close share at the next close, plus cash distributions on that share. Splits change the share count at their effective times. A dividend at the same time as a split uses post-split shares. For example, a prior close of 100, two ending shares closing at 49, and a dividend of 1.50 per post-split share give 101 of value and a 1% return. The index reinvests that session's cash at its close. Gross amounts are before withholding. Foreign-currency cash makes the affected return unavailable. [Reference for ex-date reinvestment and split factors](https://www.sec.gov/Archives/edgar/data/19617/000119312513338350/d587660dfwp.htm)

The first observed positive close sets the index to 100. The index links each subsequent return with twelve decimal places of internal precision and shows six. Cash and return fields round once from their exact fractions. A missing final bar, nonpositive close or unmatched currency breaks the index chain. Later adjacent closes can still produce individual returns. The report uses one instrument with its stock splits and cash dividends. Portfolio spin-offs and other distributions have separate accounting. [Portfolio replay](portfolio-replay.md)

In the bundled demo, June 3's shortened close at 14:01:30 UTC gives 1% and an index of 101. The June 4 report observed at 14:00:15 revises June 3 to 1.5% and 101.5. The June 4 close gives an index of 113.928571. June 5's missing final bar breaks the linked index. June 9 still has a 5% session return because both adjacent closes are available. **Download session total returns CSV** retains cutoff, raw prices, split factor, report timestamps, cash per prior share, return and index evidence. [Example bars](../crates/core/tests/fixtures/synthetic-total-return-bars.csv) · [Calendar](../crates/core/tests/fixtures/synthetic-total-return-sessions.csv) · [Splits](../crates/core/tests/fixtures/synthetic-total-return-splits.csv) · [Dividends](../crates/core/tests/fixtures/synthetic-total-return-dividends.csv)

### Native and Python session total returns

Use `ResearchEngine.session_total_returns(calendar_csv, bars_csv, instrument=..., currency=..., interval_seconds=..., known_at=..., splits_csv=..., dividends_csv=...)` with authorized source text. The two corporate action files are optional. Results contain the evidence for each completed session, prices in integer millionths, a gross cash amount per share on the prior close's basis and an optional linked index. The exact cutoffs use Unix seconds in returned evidence. [Python SDK example](../packages/python-research/README.md#session-total-returns) · [Read-only MCP tool](local-mcp-research.md#session-total-returns) · [Scoped research API](local-rest-research.md#session-total-returns)

To run `marketweft-research session-total-returns`, provide one UTF-8 tab-delimited header with `marketweft-session-total-returns`, version `1`, the calendar, split and dividend byte lengths, interval seconds, canonical instrument, uppercase quote currency and an exact `YYYY-MM-DDTHH:MM:SSZ` cutoff. After the newline append the calendar, splits, dividends and OHLCV in that order without added separators. Use a zero length to omit a corporate action CSV. The maximum is 1 MiB each for calendar, splits and dividends and 8 MiB for OHLCV.

The response header gives the protocol, version and completed session count. Its `S` row echoes instrument, currency, interval and cutoff. Each `R` row carries the local trading date as midnight Unix seconds, the actual closing second, and the prior and current close pairs of second and ticks. The remaining fields carry the split numerator, denominator, split and dividend counts, latest split and dividend observation seconds, gross cash per prior share, percent, index and row status. Unavailable values use empty fields. Cash and prices use integer millionths, percent uses millionths of a percentage point, and index uses millionths of an index point.

### Net session total returns

Choose **Start net total-return demo**, then open **Session total returns**. For imported raw OHLCV, set **Session return basis** to **Net total return after reported withholding** and apply the quote currency. Include `withholding_per_share` as the last column in the dividend CSV. The report uses the latest gross amount and withholding observed by the cutoff, subtracts withholding per ex-date share, and converts the resulting cash to the prior close's share basis. The return recognizes that cash on the ex date.

A blank withholding value on a positive distribution leaves the relevant return and linked index unavailable. The row retains the raw closes, split factor and report time. Explicit zero withholding preserves all of the gross distribution, and full withholding leaves zero cash. A later revision can repair a missing link when all relevant closes are available. If a nine-column report history includes blank withholding, the terminal retains its dividend events for replay and omits the separate cash ledger.

In the demo, June 3 closes at 14:01:30 UTC with the close at 49 after a 2-for-1 split and withholding still unreported. On June 4 at 14:00:15 UTC, the reported USD 0.25 withholding on a USD 1.75 dividend gives USD 3 per prior share, a 1% return and an index of 101. The 14:00:30 report gives an explicit zero and lifts the return to 1.5%. The June 5 14:00:15 report fully withholds the distribution and changes the return to −2%. The final June 6 report gives 0.5% for June 3 and a linked index of 112.806122 for June 4. June 5's missing close interrupts the index. Rewind to restore the initial missing-withholding evidence in the report and its CSV. [Dividend fixture](../crates/core/tests/fixtures/synthetic-session-net-total-return-dividends.csv)

Use TypeScript `sessionNetTotalReturns` or Python `ResearchEngine.session_net_total_returns` with the arguments from their gross counterparts. The native command `marketweft-research session-net-total-returns` uses `marketweft-session-net-total-returns` as its version-1 request and response tag. It keeps the field order and units of the [session return protocol](#native-and-python-session-total-returns). The cash field carries net cash per prior share. The additional `missing-withholding` status leaves cash, return, and index empty. [Scoped API](local-rest-research.md#net-session-total-returns) · [Read-only MCP](local-mcp-research.md#net-session-total-returns)

### Benchmark-relative session total returns

Open **Session total returns → Compare with a benchmark**. Choose **Load benchmark demo**, or select an authorized imported OHLCV history and apply it as the benchmark. Confirm that its raw bar grid, session calendar and quote currency match the replay. Supply the benchmark's optional split and dividend files separately. Each leg needs its own automated-use grant. Downloading the comparison also requires redistribution permission for both sources.

Each row pairs the same scheduled close from both series. The active return is the series return minus the benchmark return, in percentage points, rounded from the exact difference. Each leg retains its own index and evidence. A missing close, an unavailable prior close or a dividend currency mismatch on either leg leaves the active return blank. The CSV includes both raw close pairs, cash on each prior-share basis, action observations, independent indices and the shared replay cutoff. A new report on either leg takes effect at the first replay cutoff that includes its observation time.

The June 3 demo close gives 1% for the series and 0.75% for the benchmark, or 0.25 percentage points of active return. The series revision observed at 14:00:15 UTC on June 4 moves the difference to 0.75 points. At 14:01 UTC the benchmark revision raises its own return to 1.75% and the difference becomes −0.25 points. Rewind to the June 3 close for the original CSV. [Benchmark bars](../crates/core/tests/fixtures/synthetic-total-return-benchmark-bars.csv) · [Benchmark dividends](../crates/core/tests/fixtures/synthetic-total-return-benchmark-dividends.csv).

The TypeScript SDK exposes `compareSessionTotalReturns(calendar, intervalSeconds, knownAt, currency, series, benchmark)`. Each leg supplies `instrument`, `bars` and optional `splitsCsv` and `dividendsCsv`. The exact `activePercent` is a bigint in millionths of a percentage point or null. [TypeScript SDK](../packages/research/README.md#session-total-return-comparison).

#### Headless benchmark comparison

Run `marketweft-research session-total-return-comparison` for the same calculation. The native input begins with one UTF-8, tab-delimited header. It contains the tag `marketweft-session-total-return-comparison`, version `1`, calendar byte length, bar interval seconds, exact UTC cutoff and quote currency. Next give the series instrument and its split, dividend and OHLCV byte lengths, followed by the benchmark instrument and its three byte lengths in the same order. Append the calendar and both sets of CSVs after the newline, with no added separators. A zero length omits an optional action file. Use at most 1 MiB for each calendar or action CSV and 8 MiB of OHLCV per leg.

The response begins with the tag, version and paired row count. The settings line is `S` followed by the two instruments, currency, interval and cutoff in Unix seconds. Each session has two `R` rows in the same format as the single-instrument report, followed by an `A` row containing the active percentage in signed millionths. An empty active field means one leg had no return. [Python SDK](../packages/python-research/README.md#benchmark-relative-session-total-returns) · [Read-only MCP comparison](local-mcp-research.md#benchmark-relative-session-total-returns) · [Scoped REST, WebSocket and gRPC](local-rest-research.md#benchmark-relative-session-total-returns)

### Net benchmark comparison

Choose **Start net total-return demo**, open **Session total returns** and select **Compare with a benchmark → Load benchmark demo**. For imported data, set **Session return basis** to net and apply the authorized raw benchmark with its own split and dividend CSVs. Each leg uses its own reports observed at the selected cutoff. Active return is the series percentage minus the benchmark percentage, rounded once from the exact returns.

At the June 3 close, the benchmark returns 0.6% and the series has missing withholding. The June 4 14:00:15 UTC report gives an active return of 0.4 percentage points. At 14:01, the benchmark revision leaves withholding unknown, so the benchmark return and active return are unavailable while the series index remains 101.5. The 14:02 benchmark update reports USD 0.50 withheld from USD 2.50 of gross cash per share. Both legs then return 1.5% for June 3, giving an exact zero active return. June 5's missing series close leaves the active return unavailable and the benchmark index available. Rewind to recover the original evidence. **Download net benchmark comparison CSV** includes both histories' action times, cash, returns and index evidence. [Series dividend reports](../crates/core/tests/fixtures/synthetic-session-net-total-return-dividends.csv) · [Benchmark dividend reports](../crates/core/tests/fixtures/synthetic-session-net-total-return-benchmark-dividends.csv)

Call TypeScript `compareSessionNetTotalReturns` or Python `ResearchEngine.compare_session_net_total_returns` with the same inputs as the gross comparison. The native command `marketweft-research session-net-total-return-comparison` uses the version-1 tag `marketweft-session-net-total-return-comparison` and the [paired row layout](#headless-benchmark-comparison). Cash is net cash per prior share, a leg with missing withholding has status `missing-withholding`, and active return is empty if either leg lacks a return. [Scoped API](local-rest-research.md#net-benchmark-comparison) · [Read-only MCP](local-mcp-research.md#net-benchmark-comparison)

### Price observation history for total returns

In **Session total returns**, open **Price observation history**. Apply an authorized provider CSV for the series, the benchmark, or both. The series file must match the active instrument. You can pair a benchmark provider file with the authorized raw primary history. Benchmark split and dividend CSVs are optional. Confirm display and analysis permission before applying the files. Downloading the evidence requires redistribution permission for every selected price source. These inputs stay in the open replay. [Provider CSV format](provider-revisions.md)

Enter an exact UTC **Price observation cutoff** to replay the price and action reports known at that time, including reports that arrived after the final scheduled session. A row appears at the scheduled close, and only the exact final bar can supply its price. An earlier bar does not fill a missing or withdrawn final bar. Each leg can reach a different result at the same cutoff. The table shows when its final bar was reported or withdrawn. The exported CSV records effective bar time, provider observation time and action for both the current and prior close.

Use **Load price observation demo** from the total-return sample and enter these June 3, 2025 observation cutoffs.

| Cutoff UTC | Active return | Evidence |
| --- | ---: | --- |
| 14:01:30 | Unavailable | The shortened session has closed. Only the benchmark final bar is known. |
| 14:01:40 | +0.25 pp | The first series close becomes known. |
| 14:01:50 | +1.25 pp | The series provider corrects its close from 49 to 49.5. |
| 14:02:00 | Unavailable | The benchmark provider withdraws its final bar. |
| 14:02:10 | +0.75 pp | The benchmark provider supplies a replacement close of 202. |

Return to 14:01:40 for the original evidence. The TypeScript SDK accepts provider or raw prices independently for each leg and returns the same observation timestamps. [SDK methods](../packages/research/README.md#session-total-returns-with-price-observations)

The scoped research service accepts the same raw and provider histories for a single series or a benchmark pair. [REST, WebSocket and gRPC](local-rest-research.md#observed-price-histories-for-session-total-returns)

#### Native price observation replay

Send one UTF-8 request to `marketweft-research observed-session-total-returns`. Start with a tab-separated header containing `marketweft-observed-session-total-returns`, protocol version `1`, the calendar byte length, interval seconds, an exact UTC cutoff and quote currency. Append five header fields per leg in series-first order. They are canonical instrument ID, `raw` or `provider`, and the split, dividend and price CSV byte lengths. A second leg is optional.

After the header's newline, append the calendar followed by the declared split, dividend and price CSV bytes of each leg without additional separators. Use zero bytes to omit splits or dividends. The calendar and each action CSV accept 1 MiB. Each price history accepts 8 MiB. File lengths count UTF-8 bytes.

The response gives the protocol, version and number of completed sessions. Its `S` row contains series ID, benchmark ID or an empty field, currency, interval and cutoff in Unix seconds. For each session, a standard total-return `R` row is followed by a `P` row with two triples of bar time, provider report time and `upsert` or `withdraw`. Evidence triples follow prior, then current close order. Empty triples represent raw or unreported prices. A comparison repeats the `R` and `P` rows for the benchmark and follows them with an `A` row carrying the signed active return in millionths of a percentage point. An empty active field represents an unavailable comparison. [Python SDK](../packages/python-research/README.md#total-returns-with-price-observations) · [Read-only MCP](local-mcp-research.md#price-observations-for-total-returns)

### Net returns with price observations

Choose **Start net total-return demo**, then open **Session total returns → Price observation history** and load the demo. For your own data, select the net basis and apply authorized raw or provider price histories with each leg's separate split and withholding reports. The price observation cutoff selects both the final-bar reports and the dividend revisions. A withdrawn close retains its withdrawal timestamp. A positive dividend with unknown withholding retains the available close, but its net return and index are unavailable. Active return requires a return on both legs.

On June 3 at 14:01:40 UTC, the primary close arrives at 49 with withholding still unknown. The 14:01:50 correction moves the close to 49.5. The benchmark is withdrawn at 14:02:00 and returns at 202 at 14:02:10. On June 4 at 14:00:15, the first primary withholding report makes the June 3 active return 0.9 percentage points. The 14:01 benchmark revision leaves withholding unknown. The 14:02 report restores the June 3 active return at 0.5 percentage points. The net CSV records both price observations and the separate dividend report times. Rewind to reproduce the earlier CSV. [Provider series](../crates/core/tests/fixtures/synthetic-total-return-provider-series.csv) · [Provider benchmark](../crates/core/tests/fixtures/synthetic-total-return-provider-benchmark.csv) · [Net dividend reports](#net-benchmark-comparison)

Call `marketweft-research observed-session-net-total-returns` for the native command. Its protocol tag is `marketweft-observed-session-net-total-returns`, with the same version-1 framing and price evidence as the observed gross command. Each `R` row carries net cash and may report `missing-withholding`. The TypeScript and Python SDKs expose single-history and benchmark results. [TypeScript SDK](../packages/research/README.md#session-total-returns-with-price-observations) · [Python SDK](../packages/python-research/README.md#total-returns-with-price-observations) · [Scoped API](local-rest-research.md#observed-net-session-total-returns) · [Read-only MCP](local-mcp-research.md#observed-net-session-total-returns)

## Session returns by weekday

Under **Historical replay**, start a replay with an authorized session calendar and raw OHLCV. Open **Session returns by weekday** and step the replay clock. The table groups Monday through Sunday by the calendar’s local trading date. That date uses the UTC offset of the session opening.

A session becomes eligible at its scheduled close, including the end of a shortened final interval. Each return uses the final scheduled bar’s close and the immediately preceding session’s final close. An absent final bar breaks the next comparison. A zero baseline leaves the return unavailable. The table shows pending and unavailable counts, positive, negative and unchanged return counts, and interpolated quartiles. A real price move retains its direction even when the displayed return rounds to zero.

In the sample, Monday March 10 is pending at 13:31:29 UTC and contributes +30% at 13:31:30 UTC. Tuesday’s missing final bar makes Wednesday’s return unavailable. The last session closes on Sunday UTC and belongs to Monday March 24 in the venue calendar. The final Monday sample is 0%, 25% and 30%, with a median of 25%. [Synthetic session calendar](../crates/core/tests/fixtures/synthetic-weekday-sessions.csv) · [Synthetic OHLCV](../crates/core/tests/fixtures/synthetic-weekday-bars.csv)

**Download session weekday returns CSV** preserves the cutoff, summary rows and all completed session rows with both close timestamps and exact prices. The analysis uses the source’s automated-use grant. CSV export also requires a current redistribution grant. [Source permissions](source-permissions.md)

### Native and Python session weekday returns

Call `ResearchEngine.session_weekday_returns(calendar, history, interval_seconds=60, known_at=...)` with authorized calendar and raw OHLCV CSVs. Weekday rows use ISO numbers 1 through 7 and contain observed, unavailable and pending counts, signed direction counts and an optional five-value distribution. Each completed session retains its local Python `date`, cutoff evidence and optional signed return. [Python SDK example](../packages/python-research/README.md#session-returns-by-weekday)

To call `marketweft-research session-weekday-returns` directly, send one UTF-8 header with tab-separated fields `marketweft-session-weekday-returns`, version `1`, calendar byte length, interval seconds and an exact `YYYY-MM-DDTHH:MM:SSZ` cutoff. After the header newline, append the calendar followed immediately by the OHLCV bytes. The calendar and history limits are 1 MiB and 8 MiB respectively.

The response header gives the protocol, version and completed session count. The `S` line carries interval seconds and the cutoff as Unix seconds. Seven `W` lines carry ISO weekday, observed, unavailable, pending, positive, negative and unchanged counts, then minimum, first quartile, median, third quartile and maximum. Each `R` line carries local-date midnight as an epoch second, closing epoch second, ISO weekday and an early-close flag, followed by prior close second and price, current close second and price, and return. Unavailable fields are empty. Prices use integer millionths and returns use millionths of a percentage point.

## Session relative volume

Expand **Session relative volume**, set the number of prior calendar sessions, and choose **Apply session lookback**. On each bar event the table shows the raw observed volume, the exact offset from session open, the slot duration and the count of matching prior sessions. The ratio divides the current volume by the mean of matching source volumes. It uses the original reported volume across both replay price bases. This research calculation uses the source's automated-use grant.

The window includes previous calendar sessions that have closed. A comparable bar has the same offset and duration, so the method matches relative time across clock changes and compares a short final interval only with an equally short historical interval. Empty sessions count toward the lookback. Missing slots leave the baseline unchanged and contribute no observation. A known zero volume counts toward the mean. The ratio is unavailable when the baseline has no observations or its mean is zero. A current zero volume with a positive baseline gives an exact zero ratio. [Relative-volume-at-time concept](https://www.tradingview.com/support/solutions/43000705489-relative-volume-at-time/)

Import the supplied synthetic bars and calendar, use a 60-second interval and a two-session lookback, then step through the events. November 3 at 14:31 UTC compares 300 with the October 31 slot's 100 even though the UTC opening time changed. November 4 at 14:31:30 observes the final 30-second slot without a matching prior interval. November 5 at 14:31 reports 450 against a prior average of 150, or 3×. By November 7 an empty calendar session is in the window and the one matching observation gives a ratio of 0.7×. [Session volume bars](../crates/core/tests/fixtures/synthetic-session-volume-bars.csv) · [Session volume calendar](../crates/core/tests/fixtures/synthetic-session-volume-calendar.csv)

The TypeScript SDK offers `sessionRelativeVolume(calendar, intervalSeconds, bars, lookbackSessions, knownAt)`. The cutoff is inclusive UTC seconds. Each result identifies the source bar and its observation time. Volumes and ratios are `bigint` millionths, with `null` for unavailable averages or ratios. The ratio uses the exact baseline sum and count before rounding. [TypeScript SDK](../packages/research/README.md)

### Native and Python session relative volume

Use `ResearchEngine.session_relative_volume` with the original calendar and OHLCV CSV strings, an interval in seconds, a prior-session lookback and an inclusive UTC observation cutoff. The returned rows expose the exact reference volume sum as `baseline_sum_ticks` and the contributor count used for the average and ratio. Volume and ratio fields use integer millionths. Missing averages and ratios are `None` in Python. The SDK validates the response's source order and reconciles both values with the exact baseline. [Python SDK examples](../packages/python-research/README.md#session-relative-volume)

`marketweft-research session-relative-volume` reads a UTF-8 request from standard input. Send one tab-delimited header with `marketweft-session-relative-volume`, protocol version `1`, the calendar's UTF-8 byte length, interval, lookback and an exact `YYYY-MM-DDTHH:MM:SSZ` cutoff. Follow the newline with the calendar bytes and the OHLCV bytes. The calendar and OHLCV limits are 1 MiB and 8 MiB respectively. The opening timestamp labels each OHLCV interval.

The response starts with the protocol name, version and point count on the first line, then `S`, the interval, lookback and cutoff in UTC Unix seconds on the second line. Rows carry zero-based source bar index, observation seconds, session offset seconds, interval duration seconds, prior session count, contributing session count, raw volume ticks, baseline sum ticks, average ticks and ratio ticks, in that order. An unavailable average or ratio leaves its field empty.

The same calculation is available in pages over local REST, WebSocket, typed gRPC and read-only MCP. [HTTP and gRPC](local-rest-research.md#session-relative-volume) · [MCP](local-mcp-research.md#session-relative-volume)
