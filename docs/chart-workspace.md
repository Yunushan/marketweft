# Chart workspace

## Linked chart panes

Choose **Compare charts** from the workspace chart toolbar to open a second pane. The watchlist controls the primary chart. **Comparison instrument** controls the second chart and can select any built-in or imported series in the catalog. Each pane has its own visible range, pan controls, and SMA and EMA settings.

**Link by UTC** shares the timestamp selected by the pointer. Each pane draws its own crosshair at the exact matching bar in its visible range. A timestamp that falls in a gap or beyond the visible range leaves that pane's crosshair clear. Panning and zooming one pane leaves the other pane's range in place. You can switch off linking from the comparison settings.

MarketWeft saves the comparison pane's instrument, overlay toggles and link setting with the existing workspace. Pan and zoom ranges are session state.

The comparison uses the original bars and timestamps from each saved series. Imported histories remain independent, including when their intervals or trading hours differ. [Backup format](workspace-backup.md)

## Chart types

Choose **Candles** for a filled price body, **OHLC bars** for a high-to-low stem with a left open tick and right close tick, or **Close line** to trace observed closes. These three show observed volume and use the same source bars, overlays and cursor readout. **Heikin-Ashi** adds a derived candle view. When several bars share a display column, the candles and OHLC bars use the first open, highest high, lowest low and last close. The line keeps the first, last, highest and lowest closes in their original order. A single observed close is drawn as a point.

### Hollow candles

Choose **Hollow candles** in either pane. A close above the open draws an outlined body, a close below the open draws a filled body, and an equal open and close draw a horizontal mark. Each body, wick and volume bar uses the direction from the previous observed close. Higher closes are green, lower closes are red, and ties or a missing previous close are gray.

The first visible candle uses the preceding observation even when it lies offscreen. In dense views, the first open, highest high, lowest low and last close form the displayed candle, and color compares that last close with the close before the display group. The cursor and chart CSV retain the original observations. Workspace backup version 52 preserves each pane's choice.

### Close area and step line

**Close area** traces observed closes and shades the area between that line and the bottom of the price plot. **Step line** keeps each close level until the next displayed observation and changes the level at that observation's column. Both use the same source bars and volume as the close line. On dense views they retain the same first, last, highest and lowest closes within each display group.

Choose the chart type independently in either pane. A workspace containing either type uses version 38, including any annotations already stored with the pane. The new chart types leave the source OHLCV and research exports intact.

### Baseline chart

Choose **Baseline** and set the **Baseline price** independently in each pane. The reference starts at zero. Enter a signed price with up to six decimal places and choose **Apply baseline**. The close trace is shaded green above the reference and red below it. When the trace crosses the reference, each fill stops at that intersection.

The price axis includes the reference, observed closes and enabled price overlays. The setting survives a temporary switch to another chart type. Version 39 backs up the selected type and any reference values.

The x-axis places consecutive observed bars at regular bar spacing. An unobserved timestamp has no chart point or linked crosshair. Switching among time-based chart types keeps the visible range. Switching to or from Renko, Three Line Break, Kagi or Point and Figure resets the visible range. The pane keeps its indicator settings. Each pane saves its own chart type. [Backup format](workspace-backup.md)

### Close-change histogram

Choose **Close-change histogram** to plot the difference between consecutive observed closes. Bars rise above zero for a gain and fall below zero for a loss. A small neutral mark denotes an exact zero. The first observation and the first after a missing interval have no bars. The crosshair shows both source closes and the previous bar's UTC time when a change is available.

Set **Close-change interval (seconds)** separately in each pane. Built-in samples use 86,400 seconds. Imported metadata in the form `60 seconds` supplies a default interval, and you can enter a value for any import. A fixed-duration or session timeframe uses its target interval and requires both buckets to have complete source coverage. The histogram has its own vertical scale and retains the volume track. Price overlays and drawings are available on price charts.

Version 40 backups preserve the chart selection and any explicitly saved interval. Choose **Bars, provenance and enabled indicators** in **Export CSV** for the interval, previous close time, previous close and signed change. The CSV leaves the three change fields empty for missing values. The OHLCV reimport CSV continues to contain observed bars.

### Close waterfall

Choose **Close waterfall** to draw each eligible price change as a floating bar from the previous close to the current close. Rising and falling moves have separate colors. An exact zero has a flat mark, and a connector joins adjacent eligible moves at their shared close. The chart keeps a close-price axis and the observed volume track.

The waterfall shares the pane's **Close-change interval (seconds)** setting. It skips the first close and the first close after a missing interval. With a rolled timeframe, both adjacent buckets need complete source coverage. **Close waterfall history cutoff** includes observations through the selected UTC second. A rolled bucket first appears at its closing time.

The pointer readout shows the previous close, its UTC time, the current observed close and the exact signed change. The analysis CSV includes the selected cutoff and the same close evidence. Workspace backup version 94 stores the chart type and the pane's interval. The cutoff belongs to the current session. [Waterfall fixture](../crates/core/tests/fixtures/synthetic-close-waterfall.csv)

### Candle range breakdown

Choose **Candle range breakdown** for either pane. Each complete candle produces a stack that starts at zero and reaches its high minus its low. The lower segment runs from the low to the lesser of open or close. The middle segment has the magnitude of close minus open and is colored by direction. The upper segment runs from the greater of open or close to the high. The readout and analysis CSV preserve the sign of the body. A flat candle receives a zero marker. A candle with an unchanged close can still have two wicks.

The chart uses each complete observed candle. A missing timestamp creates no synthetic bar. A rolled bucket with incomplete source coverage leaves a gap and empty analysis cells. Each pane has its own UTC history cutoff. Imported timestamps enter at the cutoff when equal. Rolled buckets enter when their close time is at or before the cutoff.

With the bundled one-minute example, at 14:05 UTC on June 2, 2025 the lower wick, signed body, upper wick and range are 1, −1, 1 and 3. Advancing to 14:06 changes those to 1, 7, 1 and 9. In the two-minute rollup, the bucket beginning at 14:02 has incomplete coverage. The analysis CSV carries `candle_range_known_through` in epoch seconds, followed by `candle_lower_wick`, `candle_signed_body`, `candle_upper_wick` and `candle_range` in price units. Workspace backup version 99 preserves each pane's chart selection. [Synthetic breakdown fixture](../crates/core/tests/fixtures/synthetic-candle-range-breakdown.csv)

### True Range histogram

Choose **True Range histogram** to plot the span that contains the current bar’s high, low and preceding observed close. The first bar uses its own high minus low. Zero ranges draw a small neutral mark. A missing UTC observation has no column. The cursor retains the earlier close and its exact UTC time across a gap.

Use **True Range history cutoff** to replay the source series through a UTC second, inclusive. On a rolled timeframe, a bucket first appears at its closing UTC time. The range is blank if that bucket or its observed predecessor is incomplete. The first complete bucket can use its own high and low when it has no observed predecessor.

The analysis CSV includes the cutoff, prior timestamp, prior close and range in price units. Each pane saves its chart choice in backup version 88. Cutoffs stay in the current session.

### Gap and body contributions

Choose **Gap and body contributions** to break each close-to-close move into two signed parts. The first column segment runs from zero to the current open minus the preceding observed close. The second runs from that opening gap to the current close minus the preceding close. Its height represents the signed candle body, the current close minus open. A horizontal tick marks a zero contribution. The total can be zero when the two nonzero parts cancel.

The first observation has no prior close. For the source series, the preceding observation may span a missing timestamp and its exact UTC time is shown. For a rolled timeframe, both the current and preceding displayed buckets must be complete. Each pane has its own UTC history cutoff. Source observations enter when their timestamp is at or before the cutoff, and rolled buckets enter at their close time.

In the bundled example on June 2, 2025, the 14:07 UTC bar has an opening gap of 1 and a signed body of −4, for a close change of −3. The prior price is 2 at 14:06 UTC. At 14:09, the close change is 7. The analysis CSV includes `gap_body_known_through`, `gap_body_prior_time`, `gap_body_prior_close`, `gap_body_opening_gap`, `gap_body_signed_body`, and `gap_body_close_change`. Cutoff and prior UTC are epoch seconds. Workspace backup version 101 preserves the chart selection. [Synthetic contributions fixture](../crates/core/tests/fixtures/synthetic-gap-and-body.csv)

### Opening gaps

Choose **Opening gaps** to connect each observed open with the preceding observed close. A green stem rises to an opening above that close. A red stem falls to an opening below it. A flat marker shows a genuine zero gap. The readout lists the exact open, preceding close, its UTC time, and the signed difference. A first observation without a prior close shows its open and an unavailable gap.

Set **Known through (UTC)** to restrict the pane and its CSV to the evidence at that cutoff. Source observations use their recorded timestamps. A rolled bar qualifies for display when its bucket closes. Both adjacent buckets need complete source coverage to show a gap. Raw observations use the preceding recorded close across UTC timestamp gaps. In dense views the last observation in a display column supplies its marker.

Research CSV includes `opening_gap_known_through`, `opening_gap_prior_time`, `opening_gap_prior_close` and `opening_gap`. The time fields use Unix seconds. Backup version 67 preserves each pane's chart type. A cutoff belongs to the open workspace session.

### Volume-weighted candles

Choose **Volume-weighted candles** to make each body width proportional to the displayed bar's volume relative to the largest visible volume. Candle bodies stay centered on the original wick. The open and close still define the height. A bar with zero volume keeps its high-low wick.

When several bars share a display column, the group uses the standard OHLC aggregation and the sum of the underlying volumes. Pan and zoom recalculate widths for the visible range. Crosshairs, annotations, overlays and CSV exports use the original price and time coordinates. Version 41 backups preserve the choice independently for both panes.

### EquiVolume

Choose **EquiVolume** to plot adjacent high-low boxes. Each box uses its share of the total visible volume for its width and uses the previous observed close to determine its color. Higher closes are green, lower closes are red, and ties or a missing previous close are gray. With positive volume present, a zero-volume observation has zero width. An all-zero viewport divides the width evenly. [EquiVolume chart convention](https://chartschool.stockcharts.com/table-of-contents/chart-analysis/chart-types/equivolume).

The pointer selects the observation that occupies the horizontal position. Linked panes still share its exact UTC time. The chart uses the active pane's observed bars or aggregated buckets for volume and high-low bounds. Dense views combine boxes in the same display column and preserve their highest and lowest prices. The readout and CSV preserve the source OHLCV. Workspace backup version 64 saves the chart type for each pane.

### Close and volume scatter

Choose **Close–volume scatter** to plot volume on the horizontal axis and closing price on the vertical axis. Each point uses one recorded or rolled bar. Zero-volume observations sit on the zero-volume gridline and retain their signed closes. Use the range controls to change the observed window.

Hover near a point to select by both coordinates and link the bar's exact UTC time to the other pane. When observations share an exact volume and close, hovering selects the latest visible one. Focus the chart and use Up or Down to inspect each observation in chronological order. The readout and CSV retain exact prices and volume, including all observations at a shared plotted location.

Time-axis drawings and indicators become visible again when you return to a time-based chart. Workspace backup version 70 saves the scatter selection separately for each pane and retains its earlier settings.

### High-low band

Choose **High-low band** to shade the range between observed highs and lows with a close line inside it. Set **High-low band interval (seconds)** to join consecutive observations. The line and band break where observations are missing. An isolated bar shows its range and close as a column and point.

Built-in samples use 86,400 seconds. Imported metadata in the form `60 seconds` supplies a default interval. An active timeframe uses its target interval and isolates buckets with incomplete source coverage. In dense views, a display group keeps its observed high and low and retains the first, last and extreme closes. A group ends at each source gap.

The crosshair shows observed OHLCV. Version 42 backups preserve each pane's choice and saved interval. Source CSV exports continue to use the observed bars.

### Rebased percent change

Choose **Rebased percent change** to compare each close with an observed base close in that pane. The default is the first complete displayed observation in the history. To choose another base, enter the exact bar timestamp in **Rebase at (UTC)** and choose **Apply anchor**. **Use first close** restores the default. A linked cursor uses the same UTC timestamp in each pane and reads each pane's own base.

The chart uses 100 × (observed close ÷ signed base close − 1). Returns are rounded to six decimal places, halfway values away from zero. Values can be negative or positive with a signed base. Earlier rows stay blank, and an absent or zero base leaves returns undefined. When a timeframe is active, use the bucket timestamp. Incomplete buckets supply neither a base nor a return.

The percent axis marks zero. The readout retains the observed close and volume. Price annotations and same-axis price overlays are available on price charts. Version 43 backups preserve explicit UTC anchors by pane. **Bars, provenance and enabled indicators** in **Export CSV** includes the exact base time, base close and return. Rows before the base leave all three fields blank, and the OHLCV reimport format retains its original fields.

### Peak-to-trough drawdown

Choose **Peak-to-trough drawdown** to measure closes against the highest positive close observed through each bar. The chart uses 100 × (current close ÷ running peak − 1) and rounds to six decimal places. A new or recovered peak plots zero. If the same peak is reached again, its original timestamp remains the source.

Negative closes and incomplete timeframe buckets leave a gap and preserve the previous peak. Zero closes produce −100% once a positive peak is known. Observations before the first positive peak leave the value blank. The running peak starts at the beginning of the source history, so it can be outside the visible viewport.

The readout and analysis CSV include the observed peak's UTC timestamp and exact close. A visible-only analysis export keeps that peak evidence when the peak is outside the export range. The OHLCV reimport format retains its original fields. Version 44 backups preserve the selected chart types.

### Drawdown episodes chart

Choose **Drawdown episodes** to compare observed peak-to-trough depth and elapsed UTC seconds from the peak. A positive peak starts the reference. The last close at an equal high anchors a new episode. The first lowest close marks the trough. The first subsequent close at or above the peak records the recovery. [Drawdown depth and duration](https://cdar.berkeley.edu/sites/default/files/2015-04.pdf)

An open episode uses the latest eligible close at the cutoff. A missing or negative close interrupts the active episode at its last eligible observation and resets the reference for future episodes. A zero close following a positive peak is a full drawdown. Fixed and session rollups use completed bucket closes, with an incomplete returned bucket recorded as missing.

Import the bundled `drawdown-episodes.csv`. At 14:05 UTC the first episode is open at −8% and 240 seconds. The 14:06 UTC equal high recovers it after 300 seconds. By 14:14 UTC there are two recovered episodes, one open episode and one interruption. The interrupted episode reaches −100% at the recorded zero close and ends at that same observation.

The evidence table gives the exact peak, trough and end prices and timestamps. Select the end to highlight the episode and move the cursor on a linked pane. A redistribution grant enables the full CSV with status, exact UTC duration, prices and unavailable counts. Backup version 113 records the chart selection.

### Time Underwater

Choose **Time Underwater** to plot whole UTC seconds since the most recent observation at the running high close. The first observed close is the initial peak. A higher close or a recovery to the same peak resets the clock to zero. Signed closes participate in the calculation, and elapsed time includes unobserved intervals.

Set **Known through (UTC)** independently in either pane. Source bars use their recorded timestamps. With a timeframe, eligible observations use the close of each fully covered bucket. Incomplete buckets show a blank and leave the running peak unchanged. Analysis CSV records the cutoff, peak UTC second, signed peak close and elapsed seconds. Workspace backup version 91 preserves the selected chart types.

In the sample, the source chart reads 180 seconds at 14:05 UTC on June 2, 2025 and resets to zero at 14:06 UTC. With a two-minute timeframe, the bucket ending at 14:04 has incomplete coverage. At 14:06 the rolled chart reads 240 seconds from its previous complete peak of −4. [Synthetic source bars](../crates/core/tests/fixtures/synthetic-time-underwater.csv)

### Confirmed close swings

Choose **Confirmed close swings** and set the number of bars on either side of a candidate close. Each side accepts 1 through 1,000 bars and starts at two. An eligible high or low must be the first occurrence of the maximum or minimum across that window. A gap restarts the window. The faded line shows observed closes and the markers show the earlier pivot prices on the confirming columns.

The pane's **Known through (UTC)** cutoff restricts both the displayed bars and CSV export. Leave it empty for the latest observation. Source bars use their recorded timestamp. With a timeframe, the column uses the bucket's start time and the confirmation is available at its close. A partially covered bucket breaks the confirmation window and cannot serve as a pivot. The active timeframe supplies the interval. In source mode, use **Swing interval (seconds)** or the numeric seconds in the import metadata. Built-in samples default to 86,400 seconds.

The pointer readout separates pivot time, confirmation time and exact pivot close. Analysis CSV includes those fields, direction, both window sizes, the interval and the effective cutoff. Version 45 backups preserve pane settings and chart types. The cutoff is session state. The watchlist continues to show the current workspace snapshot.

### Return distribution chart

Choose **Return distribution** in either pane. The chart counts the signed percentage change from one observed close to the next. Choose a bin width of 0.25%, 1% or 5%. Each occupied bin includes its lower bound and excludes its upper bound. MarketWeft uses the exact ratio to place returns on either side of a boundary and reports genuinely unchanged pairs separately. The horizontal bars share the same count scale across all pages.

Use **Return distribution history cutoff** to include source observations through the selected UTC second. A rolled bar enters at its close and contributes a price when its source coverage is complete. A zero, negative or incomplete close leaves both adjacent pairs unavailable. A timestamp gap between observed rows keeps those rows adjacent. The chart reports the number of eligible, unavailable and unchanged pairs.

With the bundled example, both a 1% gain and a larger gain below 2% fall in the [1%, 2%) bin. At 14:04 UTC on June 5, 2025 the source chart contains four returns, including one unchanged close. The full sample contains eight returns and two unavailable pairs. The same cutoff with a two-minute rollup contains one eligible return.

**Download return distribution** writes every occupied bin, its exact bounds and count, the first and last contributing UTC times, the coverage counts and the applied settings. CSV export follows the source's redistribution permission. The separate **Export CSV** menu retains the bar export. Workspace backup version 108 retains each pane's chart selection. Bin width and knowledge cutoff belong to the current chart session. [Synthetic return fixture](../crates/core/tests/fixtures/synthetic-return-distribution.csv)

### Native and Python Return distribution

Build the process with `cargo build --locked --release -p marketweft-core --bin marketweft-research`. The `return-distribution` command reads the tab-separated request identifier `marketweft-return-distribution`, version `1`, inclusive UTC cutoff and width in basis points. Append a newline followed by the source OHLCV CSV.

```sh
{
  printf '%s\t%s\t%s\t%s\n' marketweft-return-distribution 1 2025-06-05T14:04:00Z 100
  cat crates/core/tests/fixtures/synthetic-return-distribution.csv
} | target/release/marketweft-research return-distribution
```

The native response header reports the protocol version and number of occupied bins. The `Q` row gives the Unix cutoff second and width. The `H` row gives eligible, unavailable and unchanged counts. Each `B` row gives inclusive lower and exclusive upper bin bounds in millionths of a percentage point, the count and the first and last contributing return times in Unix seconds. Bounds remain signed decimal integers even when they exceed 64-bit range.

With an initialized Python `ResearchEngine` and the same `history_csv` source, request the same cutoff.

```python
result = engine.return_distribution(
    history_csv, known_through="2025-06-05T14:04:00Z", width_basis_points=100,
)
assert result.pairs == 4
assert result.bins[-1].lower == 1_000_000
assert result.bins[-1].count == 2
```

The Python result retains all exact fields as integers. The command and SDK use source observation times. To use complete rolled bars, supply their close timestamps as the observation times. A request before the first observation returns an empty distribution.

REST, WebSocket, gRPC and read-only MCP also expose the same bins. Continue with the last `next_offset` and original inputs to keep the full coverage counters on each page. [Return distribution service](local-rest-research.md#return-distribution) · [Read-only MCP](local-mcp-research.md#return-distribution)

### Cumulative return distribution chart

Choose **Cumulative return distribution** to see the share of observed returns at or below each return. The step rises at each observed return by the number of exact ties divided by the eligible pair count. A missing or nonpositive close breaks the adjacent pair. Completed fixed or session buckets contribute at their closing time, and a returned incomplete bucket leaves a gap. [Empirical cumulative distribution function](https://stat.ethz.ch/R-manual/R-devel/library/stats/html/ecdf.html)

The engine orders exact price-change ratios and combines equal ratios even when the prior prices differ. The displayed percentage is rounded to six decimal places. The evidence table gives the size of each jump, the cumulative fraction and the first and last contributing UTC closes. Select the first close to highlight the jump and share its UTC cursor with a linked pane.

Import the bundled `return-distribution.csv`. At 14:04 UTC, the lowest return is −1% and accounts for 1 of 4 eligible pairs. At 14:12 UTC, the lowest return is −3.921569% and accounts for 1 of 8. The final step includes all eight returns at or below 2.040816%. Rewinding to 14:04 UTC restores the earlier steps.

With a redistribution grant, export the full curve as CSV with the exact price change and prior close in ticks, cumulative numerator and denominator, missing counts and both UTC evidence times. The plot uses the whole sample as you page through the evidence table. Backup version 110 saves the chart selection.

### Return lag scatter chart

Choose **Return lag scatter** to compare earlier returns on the horizontal axis with later returns on the vertical axis. Both axes share the same percentage scale. Select a lag of 1, 2, 5 or 10 observations in the chart. The plotted patterns can help you inspect serial dependence. [NIST lag plot](https://www.itl.nist.gov/div898/handbook/eda/section3/lagplot.htm)

Each point pairs two signed returns within a continuous sequence of adjacent positive closes. Missing or nonpositive closes and incomplete rollup buckets invalidate every window they interrupt. With recorded raw closes the lag counts supplied observations. With fixed or session rollups the lag counts the returned buckets. The table shows the source closes and the CSV records all contributing UTC timestamps and exact prices. Selecting the later close highlights its point and updates a linked chart cursor.

Import `return-distribution.csv` and use lag 1. At 14:04 UTC the sample has three paired returns and no unavailable windows. At 14:12 UTC it has six pairs and three unavailable windows. The return from 102 at 14:06 to 98 at 14:09 is −3.921569%. The next return from 98 to 100 at 14:10 is 2.040816%. Lag 2 at the late cutoff gives four pairs and four unavailable windows. Reuse the earlier cutoff and original lag to reproduce the earlier CSV.

CSV export requires a redistribution grant. Backup version 111 saves the chart type. A newly opened chart starts with lag 1.

### Return lag correlation chart

Choose **Return lag correlation** to see the signed Pearson coefficient at each lag. Each coefficient uses the paired earlier and later returns for that lag, with a separate mean for each side. Input returns are rounded to millionths of a percentage point. The chart presents the coefficient to six decimal places on a fixed −1 to +1 scale. [NIST Pearson correlation](https://www.itl.nist.gov/div898/software/dataplot/refman2/auxillar/correlat.htm)

Choose a maximum lag of 4, 8, 16 or 32. Each row gives the pair count, unavailable windows and first and last later close in UTC. Missing and nonpositive closes and incomplete rollups interrupt the return sequence. A constant sample or fewer than two pairs leaves its coefficient unavailable. A defined zero appears on the horizontal baseline.

Import `return-distribution.csv`. The lag-1 coefficient is 0.860165 through 14:04 UTC, based on three eligible pairs. Through 14:12 UTC it is −0.673486 with six pairs and three unavailable windows. Lag 2 is 0.101298 with four pairs and four unavailable windows. Selecting a later close highlights the coefficient and sets the cursor on a linked pane.

With a redistribution grant, export all visible lags and their exact coverage. Rewind the cutoff with the same maximum lag to reproduce the original CSV. Backup version 112 saves the chart type. A newly opened chart shows the first eight lags.

### Monthly seasonality chart

Choose **Monthly seasonality** to compare completed returns for the same UTC calendar month across years. Select up to 30 consecutive years. The chart uses source closes and the existing monthly return calculation. Each box shows the minimum, linearly interpolated quartiles, median and maximum. [NIST box plot](https://www.itl.nist.gov/div898/handbook/eda/section3/boxplot.htm)

The table separates observed returns from completed months with insufficient price evidence and pending months. A calendar month enters the completed sample at its final UTC second. The price evidence comes from the last source close in that month and the immediately preceding one. The initial cutoff uses the latest source observation. Set an explicit cutoff to reproduce an earlier or later calendar close.

Import `monthly-seasonality.csv` and apply 2023 through 2026. Through 2025-02-01 00:00 UTC the January median is 10% from three observations. At 2026-01-31 23:59:59 UTC the fourth observation enters with a 0% return. The median becomes 5% and the lower and upper quartiles are −2.5% and 12.5%. At the March cutoff, February has three returns and one missing completed month.

With a redistribution grant, export all twelve boxes with sample counts, first and last contributing years and the exact cutoff. Backup version 114 saves the chart selection. Newly opened charts default to the years covered by the source, up to the latest 30 years.

### Annual return paths chart

Choose **Annual return paths** to align each year's completed UTC month closes from January through December. Each line measures the change from that year's preceding December close. Use **Evidence year** to highlight a line and inspect its exact December baseline and monthly closes. [Seasonal time-series plots](https://otexts.com/fpp3/graphics.html#sec-seasonal-plots)

A month joins the plotted path at its final UTC second. Pending months can show their available closing evidence in the table. Missing month closes interrupt the line, and later observed months use the same December baseline. A missing or zero baseline leaves the year's returns unavailable.

Import `monthly-seasonality.csv` and apply 2023 through 2026. February 2023 is 21% above the 100 December baseline. February 2024 is absent, with a separate December observation at 0%. February 2025 appears at −10% at 23:59:59 UTC on February 28. Rewind to the preceding second to recover the pending row and the same earlier export.

With a redistribution grant, export all selected years with the cutoff, window state, cumulative return and both exact source closes. Backup version 115 saves the chart selection. Choose up to 30 consecutive UTC years.

### Normal QQ chart

Choose **Normal Q–Q** to plot ordered close-to-close returns against theoretical standard normal quantiles. The horizontal axis measures standard deviations and the vertical axis measures observed percentage returns. A near-linear pattern is consistent with normal-shaped returns. Curvature can reveal asymmetry or heavier or lighter tails. The theoretical quantiles use Filliben plotting positions. [NIST normal probability plot](https://www.itl.nist.gov/div898/handbook/eda/section3/normprpl.htm)

The shared engine compares each observed positive close with the preceding positive close and preserves both prices and UTC timestamps. A missing or nonpositive close breaks the adjacent pair. Fixed and session rollups use completed bucket closes and keep an incomplete returned bucket as a gap. Exact ratios determine rank before the percentage is rounded to six decimal places. Equal ratios are ordered by their ending UTC timestamp. Normal quantiles are rounded to six decimal places.

Import the bundled `return-distribution.csv`. Through 14:04 UTC the sample has four eligible returns. Through 14:12 UTC it has eight eligible returns and two unavailable pairs. The lowest point is −3.921569% at −1.385198 standard deviations and links the 14:06 close of 102 to the 14:09 close of 98. Select a closing time in the ranked table to highlight the matching point and share its UTC cursor with a linked pane.

The table shows 12 ranks at a time while the plot keeps the whole observed sample in view. The CSV includes all ranks, their source prices and timestamps, coverage counts and the cutoff. A redistribution grant is required. Workspace backup version 109 records the chart selection.

#### Native and Python normal QQ

The local `marketweft-research normal-qq` command accepts a UTF-8 request with a tab-delimited header and up to 8 MiB of OHLCV CSV. Build it with `cargo build --locked --release -p marketweft-core --bin marketweft-research`, then run the bundled sample.

```sh
{
  printf '%s\t%s\t%s\n' marketweft-normal-qq 1 2025-06-05T14:12:00Z
  cat crates/core/tests/fixtures/synthetic-return-distribution.csv
} | target/release/marketweft-research normal-qq
```

The versioned response header gives the number of ranked points. The `Q` row echoes the inclusive cutoff in Unix seconds. The `H` row gives unavailable and unchanged pair counts. Each ordered `P` row gives the signed quantile, signed return and both source timestamps and prices. Quantiles, percentages and close prices use millionths. An empty prefix returns only the header and summary rows.

The installed Python SDK exposes the same report with `engine.normal_qq(csv, known_through="2025-06-05T14:12:00Z")`. The first point has `quantile=-1385198` and `percent=-3921569`. Its `prior_close` and `close` are 102000000 and 98000000. Rewind the cutoff to 14:04 UTC to reproduce the original four ranked points.

### Close distribution chart

Choose **Close distribution** in either chart pane. MarketWeft divides the observed closes into groups of five from the beginning of the selected timeframe. The box spans the first and third quartiles, the center line marks the median, and the whiskers show the minimum and maximum. Each box appears at the last observation in its group. An incomplete aggregation bucket or an unobserved timestamp contributes no close. A trailing group appears once it has all five observations.

The chart readout shows the group's first and last UTC times and its exact price levels. Analysis CSV adds the same evidence on the completed group's final row. The OHLCV reimport export keeps its original fields. Version 54 workspace backups store each pane's chart choice. [Backup format](workspace-backup.md)

### Heikin-Ashi

Each pane can display Heikin-Ashi candles independently. The first derived open is the midpoint of the first observed open and close. Subsequent opens are the midpoint of the previous derived open and close. The derived close averages the current observed open, high, low and close. The derived high and low enclose both the observed extremes and the derived body. Prices use signed millionths and round halfway values away from zero at each step. [Dan Valcu’s original calculation](https://c.mql5.com/forextsd/forum/118/using_the_heikin_ashi_technique_d_valcu.pdf).

The calculation starts from the beginning of the pane's selected history or aggregated series, so panning and zooming do not change the values. Timestamps and volume remain aligned with the source, including gaps. The readout labels the derived prices and shows the observed close separately. Moving averages, measurements and exports continue to use the chart's observed or aggregated source bars. Workspace backup saves the pane selection and source CSV. [Backup format](workspace-backup.md)

### Renko

Choose **Renko** for fixed-size price bricks. Enter the size in price units, with up to six decimal places. Each pane saves its size independently. The first observed close anchors the price grid. A move of one brick size extends the current direction, and a move of two brick sizes reverses it. One source close can generate several bricks with the same UTC timestamp. The calculation uses closed source bars and the selected timeframe. [Renko calculation](https://www.tradingview.com/support/solutions/43000502284-understanding-renko-charts/) · [Reversal threshold](https://www.tradingview.com/support/solutions/43000481040-what-do-renko-wicks-mean/).

Hover a brick to inspect its sequence number, open, close, and observed close. The x-axis steps by brick. An incoming UTC crosshair snaps to the last visible brick at that timestamp. Measurements can appear when both endpoint timestamps have bricks. Moving averages follow the closes of the source bars, and Renko omits a volume graph. The visible CSV includes source bars from the first visible brick's observation through the last. Choose **All bars** to include earlier and later observations. Workspace backup keeps the source CSV and pane settings. [Backup format](workspace-backup.md)

### Three Line Break

Choose **Three Line Break** to show new extremes in closing prices. The first observed close anchors the view. A higher close extends a rising line sequence, and a lower close extends a falling sequence. A reversal needs a close strictly beyond the lowest or highest edge of up to three consecutive lines in the prevailing direction. A reversal starts from the prior line’s opposite edge. A close equal to the threshold leaves the chart as it was. Each source close can produce at most one line. [Three-line break construction](https://financialdestination.in/wp-content/uploads/2025/12/3.-Beyond-candlesticks-steve-nison.pdf) · [Consecutive-line settings](https://www.sierrachart.com/index.php?ID=131&page=doc/StudiesReference.php).

The readout shows the line number, UTC timestamp, and exact open and close. Time advances by emitted lines. Linked crosshairs match source timestamps, and moving-average values and CSV exports use the source bars. The backup stores each pane’s choice and preserves its source CSV.

### Kagi

Choose **Kagi** and enter a fixed reversal size of up to six decimal places. The first observed close sets the base. Price must move at least the configured size to start the first line or turn in the opposite direction. A new extreme extends the current line. A reversal adds a horizontal connector and starts a new vertical line in the next column. [Kagi construction](https://financialdestination.in/wp-content/uploads/2025/12/3.-Beyond-candlesticks-steve-nison.pdf) · [Fixed reversal size](https://www.tradingview.com/support/solutions/43000502272-learn-to-use-kagi-charts/).

An initial rise is thick and an initial fall is thin. A thin rising line becomes thick when it rises above the last turning high. A thick falling line becomes thin when it falls below the last turning low. Touching either price preserves the current weight. The chart changes the stroke at the crossed price. Move the pointer along a vertical line to see the exact source close, its UTC time and the resulting stroke weight. Linked panes match the source timestamps that extended Kagi lines. CSV uses the observed source bars, and backups save each pane’s reversal size.

### Point and Figure

Choose **Point and Figure** and enter a fixed box size of up to six decimal places. The first observed close anchors the price grid. Each full box of continued movement adds an X to a rising column or an O to a falling column. A close that moves at least three boxes in the opposite direction starts the next column. Its first box starts one level away from the old column's tip. One source close can fill several price levels. [Fixed box sizing](https://help.stockcharts.com/charts-and-tools/other-charting-tools/p-and-f-charts) · [Three-box reversal](https://nasdaqdorseywright.zendesk.com/hc/en-us/articles/12906431410829-Point-Figure-Basics).

Hover a mark to see its column, box level, UTC source timestamp and observed close. A linked timestamp selects the last box filled at that source time. The pane saves its own box size, and its CSV export uses the observed source bars.

## Fixed-duration timeframes

Open **Timeframe** in either pane. Enter the source and target intervals in whole seconds. The target must be a larger whole multiple of the source. UTC mode aligns source opens and target buckets to the Unix epoch. A source bar on a boundary belongs to the bucket opening at that timestamp.

Each bucket uses the first observed open, highest observed high, lowest observed low, last observed close and exact volume sum. Empty buckets are omitted. A partial bucket shows the observed and expected source counts.

To align buckets to trading sessions, add a **Session calendar CSV** in the Timeframe panel. Use the [historical replay calendar format](historical-replay.md). The calendar supplies dated opens, closes and UTC offsets. Each session restarts the source and target grids at its open. The last bucket stops at the listed close, including early closes, and its expected count includes a shortened final source slot. The source CSV must fall on the calendar's source grid. The selected-bar readout shows the bucket's UTC close and marks early-close sessions.

The pane's indicators and CSV export follow the current view. Research CSV includes both interval lengths and source coverage per row. In session mode it also includes bucket close, session open, session kind and calendar filename. A plain OHLCV export of the aggregated view contains derived bars. **Show source bars** restores the original chart. The applied timeframe and calendar are scoped to the current view, and workspace backup contains the original imported histories. Historical replay uses its own observation clock.

## Measured drawings

Choose **Draw measurement** below a chart. Each endpoint uses an existing bar's UTC time and a price with up to six decimal places. Enter the values in the form or choose **Pick start on chart** or **Pick end on chart** and select a point in the price plot. The plot snaps the horizontal coordinate to that bar and rounds the vertical coordinate to the nearest price tick. **Edit measurement** reopens these coordinates, and **Remove measurement** clears the line.

The readout reports signed elapsed seconds, price change and percentage change from start to end. The percentage uses the absolute start price as the denominator and displays **Unavailable** when the start price is zero. When either pane displays the same instrument, it shares that instrument's saved drawing. Zoom and pan reproject the line in the visible price plot.

The workspace saves one measurement per built-in or imported instrument, including instruments outside the watchlist. Workspace backups preserve drawings and any comparison settings. [Backup format](workspace-backup.md)

## Horizontal price lines and UTC time markers

Choose **New price line** below the chart and enter a signed price with up to six decimal places. Choose **New time marker** and enter a UTC timestamp such as `2025-01-02T14:30:00Z`. **Pick on chart** sets the nearest price tick or the UTC time of the selected observation. Choose **Save price line** or **Save time marker** to keep the result. Each saved entry can be edited or removed independently.

A price line spans the visible price plot when its price is within the current scale. A UTC marker spans the height of the price plot at its time. Between two plotted observations, its position is interpolated by elapsed UTC time. When a price-movement chart uses one displayed column for multiple observations, the marker uses their plotted column. The current viewport and chart type determine placement.

Both panes show the same saved annotations when they display the same instrument. Annotations are kept for instruments removed from the watchlist. Workspace backup version 31 saves each exact price or UTC timestamp and restores earlier measurement-only backups. [Backup format](workspace-backup.md)

## Horizontal rays and trend lines

Choose **New horizontal ray** to set a signed price and a UTC start time. Its line begins at that time and extends to the right edge of the price plot. A ray anchored before the displayed range can cross the entire visible plot. The price scale follows the chart data and enabled overlays.

Choose **New trend line** to set two distinct price and UTC points. The line extends between those points and its visible part stays inside the price plot. Enter the coordinates or use the two chart pick buttons to snap each time to a displayed observation and each price to a tick. The projection uses the same elapsed-time interpolation as UTC markers when an anchor falls between observations.

Both tools share the instrument's existing drawing list and preserve exact coordinates in backup version 32. With only price lines and time markers saved, backup version 31 still applies. [Backup format](workspace-backup.md)

## Rectangles and parallel channels

Choose **New rectangle** and enter or pick two opposite corners. The rectangle spans those UTC times and prices. It accepts either corner first and requires a nonzero width and height in data coordinates.

Choose **New parallel channel** and enter or pick the two endpoints of its base edge. Enter a signed **Price offset** with up to six decimal places. The parallel edge uses the same UTC points with the offset applied to both base prices. A positive offset places it above the base, and a negative one places it below. The channel requires different UTC times and a nonzero offset. Both shifted prices must stay within supported chart bounds.

The selected chart type and viewport determine the visible portion of each drawing. Workspace backup version 33 preserves both shapes, including the exact signed channel offset. Earlier drawings still use their original backup versions when saved on their own. [Backup format](workspace-backup.md)

## Polylines and Fibonacci retracements

Choose **New polyline** to connect three or more points in the order you enter them. Each point accepts a signed price and UTC time or can be picked on the plot. **Add point** appends another point. A polyline can move forward or backward in time. Consecutive points must differ.

Choose **New Fibonacci retracement** to enter or pick the start and end of a price move. The chart labels seven horizontal prices from 0% at the end of the move to 100% at its start, with 23.6%, 38.2%, 50%, 61.8% and 78.6% in between. Each level spans the two anchor times. Prices are rounded to the nearest millionth, with ties away from zero.

The workspace keeps the exact anchors and point order. Version 34 backups store these tools and restore all earlier drawing formats. [Backup format](workspace-backup.md)

## Fibonacci price extensions

Choose **New Fibonacci price extension**. Enter or pick the start and end of the price move, then place the projection anchor after them. All three times must be in ascending order, and the first two prices must differ. Use **Edit** to change any anchor.

Each horizontal ray starts at the projection anchor. Its price is the anchor price plus the signed move from the first price to the second, multiplied by the labeled ratio. **Projection levels** shows 0%, 38.2%, 61.8%, 100%, 127.2%, 161.8%, 200% and 261.8%. Prices round to the nearest millionth, with ties away from zero. The selected plot range determines which rays are visible.

Workspace backup version 50 retains the exact UTC seconds and signed prices of the three anchors. [Backup format](workspace-backup.md).

## Bézier curves

Choose **New quadratic Bézier curve** or **New cubic Bézier curve** in **Chart drawings**. Both tools save a start and an end. A quadratic curve uses one control point, and a cubic curve uses two. Enter each price and UTC time or pick them from the chart. Control times must be in nondecreasing order between the start and end, and the end must be later than the start.

The controls shape the curve between the two endpoints. The curve is computed in price and UTC coordinates, then projected onto the visible chart. Spacing between recorded observations uses the chart’s UTC interpolation. The drawing list shows the exact price and UTC time at curve parameter 0.5, including fractions of a price tick and a second. Asymmetric control times can move that point away from the middle of the elapsed time.

For the bundled example on June 3, 2025, set the quadratic curve's three UTC anchors to 14:00:00, 14:00:59 and 14:04:00 and its prices to −3, −1.000001 and 3. It reads −0.5000005 at 14:01:29.500 UTC. A cubic curve with UTC anchors at 14:00:00, 14:00:59, 14:02:37 and 14:06:59 and prices −3, 5.000001, −5 and 3 reads 0.000000375 at 14:02:13.375 UTC. Both drawings are editable offline and restore with workspace backup version 98. [Synthetic drawing fixture](../crates/core/tests/fixtures/synthetic-bezier-drawings.csv)

## Sine line

Choose **New sine line** and place the midline anchor and a later first extremum. Their price difference sets the signed amplitude. The elapsed UTC time between them is one quarter of the cycle. MarketWeft draws one complete cycle. It returns to the midline halfway through, reaches the opposite extremum at three quarters and finishes on the midline. [Sine drawing reference](https://www.tradingview.com/support/solutions/43000791685-sine-line-drawing-tool/)

Open **Sine cycle** to read the exact midline, amplitude, period, opposite extremum and ending UTC time. The entire cycle must fit within the supported chart time and price bounds. Move either anchor to change the shape. Workspace backup version 79 preserves both anchors.

## Cyclic lines

Choose **New cyclic lines** and enter or pick two increasing UTC times. The drawing places the first vertical line at the first anchor and repeats at equal intervals of elapsed seconds. A line between recorded observations is positioned using both neighboring timestamps. The same UTC schedule applies after zooming, panning and reopening. [Cyclic lines reference](https://www.tradingview.com/support/solutions/43000518161-cyclic-lines-drawing-tool/)

Open **Cycle times** to inspect the interval and the first eight cycle times within the supported UTC range. A dense view samples at most 96 whole cycle numbers. Zoom in to see shorter intervals, or edit either anchor to change the schedule. Workspace backup version 78 preserves both anchors for the selected instrument.

## Fibonacci time zones

Choose **New Fibonacci time zones** and enter or pick two increasing UTC times. The difference between the anchors sets the base interval in seconds. From the first anchor, the drawing projects vertical lines at 0, 1, 2, 3, 5, 8, 13, 21, 34, 55 and 89 times that interval. [Fibonacci time-zone reference](https://www.tradingview.com/support/solutions/43000518155-fib-time-zone/).

The chart places lines by UTC. Between adjacent observations it interpolates their display position using the elapsed time. **Projected times** lists the exact timestamps, including projections outside the displayed history. Dates beyond year 9999 are omitted. Both editable anchors are saved per instrument in workspace backup version 51. [Backup format](workspace-backup.md).

## Fibonacci fan

Choose **New Fibonacci fan** and enter or pick two points. **Start** is the common origin of the rays. **End** sets the time and price of the completed move. Choose a later end time and a different price. The fan supports rising and falling moves.

At the end time, the three rays cross the prices reached at 38.2%, 50%, and 61.8% of the signed move from the start price. Open **Fan levels** to see the exact crossing prices, rounded to the nearest millionth with ties away from zero. The chart interpolates UTC anchors between observations and extends each ray to the visible plot boundary. A timeframe that maps both times to the same column has no visible fan until those anchors have distinct columns.

Edit either anchor from the drawing list. The same instrument's drawings project through each pane's timeframe and viewport. A version 53 backup preserves the exact anchors and restores earlier formats. [Backup format](workspace-backup.md).

## Fibonacci arcs

Choose **New Fibonacci arcs** under **Chart drawings**. Set an earlier starting extreme and a later ending extreme at different prices. The chart draws semicircles at 23.6%, 38.2%, 50% and 61.8% of the on-screen distance between the two anchors. Their centre is the ending extreme. A rising baseline draws the arcs below that centre, and a falling baseline draws them above it. Zooming changes the on-screen radii. [Fidelity’s Fibonacci arc ratios](https://www.fidelity.com/learning-center/trading-investing/technical-analysis/technical-indicator-guide/fibonacci-arc).

Open **Fibonacci arc levels** to see each baseline intersection as signed seconds from the centre and an exact price rounded to the nearest tick. A baseline from −5 at 14:00:00 UTC to 5 at 14:07:00 UTC has a 50% intersection 210 seconds before the centre at price zero. Both anchors remain editable and restore from workspace backup version 105. [Workspace backup](workspace-backup.md).

## Fibonacci circles

Choose **New fibonacci circles**. Enter or pick a **Centre** and **Radius anchor** by UTC time and price. The anchors can share a time or a price, as long as they are distinct.

The chart draws concentric rings from 0.236× to 2.618× the displayed anchor distance. The 1× ring passes through the radius anchor. The rings stay circular as the pane changes scale and are clipped to its price plot. Each pane projects the same UTC and price anchors onto its own chart coordinates. [Fibonacci circle proportions](https://www.tradingview.com/support/solutions/43000518159-fib-circles/)

Open **Fibonacci circle levels** for the signed elapsed UTC seconds and exact price along the anchor direction at each ratio. The table scales the difference between the anchors in source units. It rounds UTC offsets to whole seconds and prices to millionths, with half values rounding away from zero. Charts with irregular observation spacing can display equal elapsed UTC durations at different pixel widths. Workspace backup version 74 preserves both anchors.

## Fibonacci channel

Choose **New Fibonacci channel** and enter or pick the baseline start, baseline end, and width anchor. The baseline end must be later than its start. The width anchor can use any UTC second between the baseline endpoints, including either endpoint. Its price must differ from the baseline price interpolated at that UTC second. Both positive and negative widths are supported. [Fibonacci channel convention](https://www.metatrader5.com/en/terminal/help/objects/fibo/fibo_channel).

The channel plots parallel rails at 0×, 0.618×, 1×, 1.618×, 2.618× and 4.236× the signed width. MarketWeft rounds each offset once to the nearest price millionth, with ties away from zero. **Fibonacci channel levels** lists the exact offsets and the price of each rail at both baseline times.

Each pane maps the two baseline anchors into its own horizontal scale. The parallel rails extend rightward from the first anchor and clip at the visible price plot. Gaps and variable-width charts can change the displayed slope across panes. Workspace backup version 65 preserves the three anchors. [Backup format](workspace-backup.md).

## Gann fan

Choose **New Gann fan** and enter or pick a start and a later reference point at a different price. The signed move between those anchors defines the 1×1 ray. The other rays use the 1×8, 1×4, 1×3, 1×2, 2×1, 3×1, 4×1 and 8×1 slope ratios relative to that baseline. [Gann fan convention](https://www.tradingview.com/support/solutions/43000518151-gann-fan-drawing-tool/).

**Gann fan levels** lists each exact reference-time price, rounded to the nearest millionth with ties away from zero. Between observed bars, the chart interpolates each UTC anchor into its display column. It extends the nine rays forward using that pane's column spacing and clips them to the visible price plot. A pane that places both anchors in the same column keeps the saved drawing and its reference prices available.

Edit the anchors in the drawing list. Each pane projects the selected instrument's drawing through its own timeframe and viewport. A saved Gann fan uses workspace backup version 57. [Backup format](workspace-backup.md).

## Gann box

Choose **New Gann box** and enter or pick two opposite corners. The end time follows the start, and prices may rise or fall. Choose 2, 4, or 8 equal divisions on each axis. The grid spans the selected UTC and signed price ranges. Each range needs at least one second or one price millionth per division. [Gann box convention](https://www.tradingview.com/support/solutions/43000518152-gann-box/).

**Gann box levels** lists both anchors and each interior division. Time offsets round to the nearest second with ties toward the later second. Signed prices round to the nearest millionth with ties away from zero. The chart interpolates each UTC division between observed columns and clips the grid to the visible price plot. Both panes use the saved anchors when they show the same instrument and project them through their own timeframes. Workspace backup version 61 preserves the two corners and the division count. [Backup format](workspace-backup.md).

## Ellipses and triangles

Choose **New ellipse** and enter or pick two opposite corners of its bounding box. The ellipse accepts either corner first and requires different UTC times and prices.

Choose **New triangle** and enter or pick three corners in UTC and signed prices. The points must enclose an area in time and price coordinates. The chart joins the vertices and fills the enclosed area. Both shapes follow the visible plot and chart type, and they retain exact coordinates in version 35 backups. [Backup format](workspace-backup.md)

## Chart notes and directional arrows

Choose **New chart note**, enter or pick the UTC time and signed price, and enter one line of text. The chart shows the note near its point. The list keeps the full text available for editing.

Choose **New directional arrow** and enter or pick two distinct points. The arrowhead points to **End**, including when the end time is earlier than the start. Both drawings stay within the price plot and preserve exact text, order and coordinates in version 36 backups. [Backup format](workspace-backup.md)

## Price and time range highlights

Choose **New price range** and enter or pick two signed prices. The band highlights those prices across the visible time axis. Choose **New time range** and enter or pick two UTC times. The band highlights that interval across the visible price axis. Enter either boundary first. The saved range stores both coordinates in ascending order.

The chart clips both bands to the visible price plot. When a time boundary falls between observations, the chart interpolates its position. The two ranges can overlap and can be edited independently. Version 37 backups preserve their exact coordinates. [Backup format](workspace-backup.md)

## Anchored VWAP

Choose **New anchored vwap** in **Chart drawings**. Use **Pick on chart** or enter the exact UTC time of a source bar and save the drawing. The same instrument shares the saved anchor across panes. Picking a rolled bucket uses its first observed source bar.

From the anchor onward, the drawing weights each source bar's typical price, (high + low + close) ÷ 3, by its observed volume. The calculation accumulates before rounding to millionths. Values start at the first positive cumulative volume. A zero-volume bar adds no weight. Each rolled bucket shows the value through its last observed source bar, including the UTC time of that source bar in the readout.

The analysis CSV uses the drawing ID to identify columns for the anchor, last observation, calculated price and exact cumulative volume. Chart CSV export applies the source redistribution grant and expiry. A version 46 backup stores the source timestamp and ID. The drawing recalculates from the restored bars.

## Anchored TWAP

Choose **New anchored twap** in **Chart drawings** and select an observed source timestamp. The first plotted value appears at the next observation. That value weights the preceding close by the UTC seconds since the anchor. Later points divide the cumulative time-weighted closes by the total elapsed seconds. The previous close carries forward between observations, including gaps in the recorded series. Volume does not enter the calculation.

A rolled pane shows the source value through each bucket’s last observation. The readout gives the observed UTC, signed price and elapsed seconds. The analysis CSV includes the same fields and the anchor under the drawing ID, with the source redistribution grant and expiry applied. Workspace backup version 71 preserves the anchor.

## Pitchfork

Choose **New pitchfork** in **Chart drawings**. Set an origin and two rail anchors by entering UTC times and signed prices or by picking three chart points. The three anchors must enclose an area. The median ray starts at the origin and passes through the midpoint of the rail anchors. The midpoint averages their UTC timestamps and prices before projection, so gaps between observations preserve the intended time.

The two outer rays start at their own anchors and run parallel to the median in the chart. Each pane clips the three rays to its visible price plot. Pan and zoom preserve the saved anchors. A version 47 backup retains the three points in order and restores earlier drawings alongside them.

### Schiff pitchfork variants

Choose **New schiff pitchfork** or **New modified schiff pitchfork** in **Chart drawings**, then set three UTC and price anchors. Schiff places the median origin at the first anchor's time and halfway between the first and second prices. Modified Schiff takes the midpoint of the first two anchors in both time and price. Both medians pass through the midpoint of the second and third anchors, with parallel outer rays starting at those anchors. [Ensign pitchfork guide](https://www.ensignsupport.org/bb/pdfs/Tools-AndrewsPitchfork.pdf)

The drawing list shows the derived median origin with half-second and half-tick precision. Edit any saved anchor to recalculate it. Version 84 backups retain the drawing type and the three entered anchors. Restoring a version 47 backup also restores classic pitchforks.

## Risk/reward drawing

Choose **New risk/reward** in **Chart drawings**, then set **Direction**, **Entry**, **Target**, and **Stop**. Enter exact prices or pick on the chart. Entry and target times set the horizontal range. The target time must follow the entry time. For a long plan, the stop must be below entry and the target above it. A short plan reverses those price comparisons.

The drawing shades the reward and risk zones on opposite sides of the entry line. Values in the drawings panel show each price distance and reward divided by risk. The calculation supports signed prices and rounds the ratio to millionths. Edits and restores keep the exact input ticks. Version 48 stores the direction, stop and both endpoints. Each pane projects the same saved drawing against its own viewport.

## Regression Mean Error Band

In the drawing tools, choose **New regression mean error band**. Set two exact UTC anchors from the observed source bars. At least three closes must fall inside the inclusive range. The terminal fits a least-squares line with an intercept in observation order and shows one fitted-mean standard error on either side. The band narrows toward the middle of the fitted window. Each fitted price and half-width rounds once to six-place ticks. [Fitted-mean standard errors](https://stat.ethz.ch/R-manual/R-devel/library/stats/html/predict.lm.html)

The half-width uses the sample residual standard deviation with two fitted parameters and the leverage at each index. It is a descriptive one-standard-error band. An exact fit has zero width. The terminal waits for both anchors at the selected cutoff and retains the fit on source bars when the chart rolls up to a larger interval.

Use the synthetic diagnostic history and anchor the drawing at 14:00 and 14:08 UTC on June 5, 2025. The fitted prices start at −4.583333 and end at 2.333333. The half-width ranges from 0.833999 at the center to 1.487659 at both ends. At 14:07:59 the last anchor is still pending. Workspace version 123 preserves the anchor seconds. [Synthetic history](../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv)

## Regression Prediction Error Band

Choose **New regression prediction error band** in **Chart drawings**. Set two observed UTC anchors with at least three inclusive closes. The terminal fits a least-squares line in observation order. Each half-width is one prediction standard error for an individual close. It combines sample residual variance with fitted-mean variance at that index. Prices and widths round once to six-place ticks. [NIST prediction standard error](https://www.itl.nist.gov/div898/handbook/pmd/section5/pmd512.htm).

Import `regression-diagnostics.csv` and use June 5, 2025 at 14:00 and 14:08 UTC. The fitted levels start at −4.583333 and end at 2.333333. The band narrows from 2.743107 at both ends to 2.450931 in the middle. An exact fit has zero width. The drawing waits for the final anchor and uses the observed source closes through timeframe changes. Workspace version 126 stores both anchors. [Synthetic history](../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv) · [Workspace backup](workspace-backup.md).

## Quadratic Regression Channel

Choose **New quadratic regression channel** in **Chart drawings**. Pick two exact observed UTC source times with at least three closes between them, including both anchors. The least-squares fit uses observation order and a quadratic term to capture curvature. Gaps contribute only the closes that were observed. The drawing stays within the selected range. [NIST least-squares models](https://www.itl.nist.gov/div898/handbook/pmd/section1/pmd141.htm)

The chart shows the fitted starting and ending levels, the lowest fitted price among the selected observations, and the observation count. It rounds each fitted price to a millionth. The upper and lower curves are offset by the largest absolute distance from an observed close to its rounded fitted price. A zero residual shows only the fitted curve. Rolled charts project the last included source fit in each bucket. A cutoff before the final anchor withholds the curve.

Import `quadratic-regression.csv`. At 14:00 and 14:07 UTC on June 3, 2025, the five closes form an exact curve with endpoints of −1, a minimum of −5 and a residual of zero. Extend to 14:11 UTC for seven closes with a minimum of −6.285714, an ending fit of 17.857143 and a half-width of 3.214286. Backup version 120 retains the UTC anchors. [Generated fixture](../crates/core/tests/fixtures/synthetic-quadratic-regression.csv) · [Workspace backup](workspace-backup.md)

## Theil–Sen Regression

In **Chart drawings**, choose **New theil–sen regression** and select two observed UTC source times. The fit uses the median slope of all pairs of closes and the median intercept at that slope. It uses observation order across missing UTC intervals. Choose up to 512 observed closes, including both anchors. [Sen’s original estimator](https://doi.org/10.2307/2285891) · [Joint intercept definition](https://docs.scipy.org/doc/scipy/reference/generated/scipy.stats.theilslopes.html)

The outer lines sit one median absolute close residual above and below the fitted line. This gives a descriptive measure of typical deviation around the unrounded fit. The displayed endpoints and half-width round to the nearest price millionth. A zero half-width shows a single line. Rolled views project the fit from the original closes, and a rewind before the final anchor hides the fit until that close becomes known again.

Import `theil-sen-regression.csv` and choose June 3, 2025 at 14:00 and 14:11 UTC. The seven closes include an observed outlier of 100. The fitted endpoints are −5 and 9.4, with a median absolute residual of 0.6. With the later anchor at 14:07 UTC, the five closes yield endpoints −4.5 and 4, with a residual of 0.5. Workspace version 116 retains the exact anchors. [Generated fixture](../crates/core/tests/fixtures/synthetic-theil-sen-regression.csv) · [Workspace backup](workspace-backup.md)

## Raff Regression Channel

Choose **New Raff Regression Channel** under **Chart drawings** and pick two observed source times. The centre line fits the closes in the inclusive window by observation index. The channel measures the furthest high or low from the displayed fit and rounds its symmetric half-width up to a whole price tick. Observation order keeps the calculation consistent across irregular UTC gaps. [StockCharts’ Raff Regression Channel definition](https://chartschool.stockcharts.com/table-of-contents/chart-analysis/chart-annotation-tools/raff-regression-channel).

In `raff-regression.csv`, choose June 3, 2025 at 14:00:00 and 14:04:00 UTC to fit endpoints 2 and 6 with a half-width of 8 from the high. Move the later anchor to 14:07:00 UTC to fit endpoints 2 and 10 with a half-width of 13 from the low. Under a replay cutoff, the drawing becomes available when both source bars are visible. The workspace stores its two anchors in backup version 106. [Generated fixture](../crates/core/tests/fixtures/synthetic-raff-regression.csv) · [Workspace backup](workspace-backup.md).

## Regression channel

Choose **New regression channel** in **Chart drawings**. Enter or pick two exact UTC timestamps from source bars to fit the observed closes in that window. The first and last source bars are included. The fit uses observation order, so a missing interval contributes no invented price and does not add weight to the following close.

The middle line is the least-squares fit. Its endpoints round to price millionths. The outer lines are offset by the largest absolute residual from the rounded line, rounded upward to contain all fitted closes. A flat window has a zero residual and shows a single line. If the pane is rewound before the last anchor, the drawing waits for both observations.

Rolled views project the original fit through the last included source observation for each bucket. The readout shows the observed count, exact fitted endpoints, and residual. Version 49 stores the two UTC anchors and recalculates the drawing from the restored bars.

## Moving-average periods

Open **Indicators** to configure the primary chart. When the comparison pane is open, the same dialog provides a separate pair of period fields for it. Each field accepts a whole period from 1 to 100,000 bars. The default periods are 20 bars for SMA and 9 bars for EMA. Each overlay can be enabled independently.

The readout shows the value at the hovered bar or the last visible bar when there is no crosshair. It shows a dash until the bar has a full window of closes. The SMA uses the most recent window and the EMA uses the first full window as its seed. Both use the signed six-place calculation in the existing Rust core.

Period settings follow the pane across instrument changes and reloads. Closing the comparison pane preserves its periods for the next time you open it. A backup with custom periods uses version 4 and can also preserve drawings and comparison settings. [Backup format](workspace-backup.md)

## Wilder Relative Strength Index

Open **Indicators**, select **Show RSI** on the primary or comparison form and choose **Apply RSI**. The default period is 14. Each pane accepts a whole period from 2 through 100,000 changes. Its first value needs one more source close than the period. The RSI chart uses an independent 0 to 100 scale with guide lines at 30 and 70. The cursor identifies the source bar and its RSI when available.

The first average gain and loss are arithmetic means over the full window of close-to-close changes. Each subsequent average weights the previous mean by the period minus one, adds the new movement and divides by the period. The output is 100 times average gain divided by the sum of average gain and average loss. A flat starting window returns 50. A positive gain with zero loss returns 100, and a positive loss with zero gain returns 0. The calculation keeps twelve extra decimal places in its fixed-point averages and rounds results to millionths of an RSI point. [Wilder smoothing reference](https://github.com/TA-Lib/ta-lib/blob/main/src/ta_func/ta_RSI.c).

The study uses the selected timeframe's source closes. In Heikin-Ashi and other derived chart types, the RSI readout follows the source observation represented by the displayed bar or movement. Research CSV includes the study as a column such as `rsi_14`, with empty fields during warm-up. Workspace backup keeps the enabled state and period of each pane.

## Wilder Average True Range

Open **Indicators**, select **Show ATR** for either pane and choose **Apply ATR**. The default period is 14. The available periods are 1 through 100,000 source bars. ATR displays price units on an independent scale that runs from zero to the highest visible positive ATR. During warm-up or when all visible values are zero, it spans zero to one price unit. RSI keeps its own fixed 0–100 scale when both studies are visible.

True range spans the current high, current low and previous source close. The first source bar uses its high minus low. The first ATR averages a full period of true ranges. Subsequent values use Wilder smoothing. A period of one returns the true range directly, including a gap from the previous close. ATR uses the selected timeframe's source OHLC and exports a six-place value in a research CSV column such as `atr_14`. [True range and Wilder smoothing](https://www.tradingview.com/support/solutions/43000501823-average-true-range-atr/).

Settings save independently for each pane. A workspace with legacy RSI settings preserves them when an ATR study is configured.

## Bollinger Bands

Open **Indicators**, enable **Bollinger Bands** for either pane and apply a period from 1 through 100,000 closes. The default period is 20. The middle line is the simple mean and the outer lines sit two population standard deviations above and below the exact mean. Each result rounds to six decimal places, with half ticks rounded away from zero. The study needs a full window. In a flat window, the three lines share the same value. [John Bollinger's Bollinger Bands method](https://www.bollingerbands.com/bollinger-bands).

The three lines share the price scale, which includes the visible band values. They use the source closes for the selected timeframe. Each pane saves its own period and visibility setting. The research CSV adds `bb_lower_20`, `bb_middle_20` and `bb_upper_20` for a 20-bar setting, with blank cells while the window fills.

### Bollinger %B and BandWidth

Enable **Bollinger %B** or **BandWidth** in either pane’s indicator settings. Each has its own period and percentage scale. A study uses a 20-bar window by default and accepts 1 through 100,000 observed closes. Each measure uses the same six-decimal bands that the research CSV exports.

%B is 100 times the close minus the lower band, divided by the upper band minus the lower band. It reads 0% at the lower band, 50% at the middle, and 100% at the upper band. A close beyond the band remains visible on the expanded scale. The result is empty when both outer bands coincide.

BandWidth is 100 times the upper band minus the lower band, divided by the signed middle band. A zero middle band leaves the value empty. A nonzero middle with coincident outer bands gives 0%. The plot includes zero and its visible signed values. [John Bollinger’s %B notes](https://www.bollingerbands.com/_files/ugd/58be43_b120ddf0184540608baf19e2c0ae2019.pdf) · [BandWidth notes](https://www.bollingerbands.com/_files/ugd/58be43_d09c50b6e8ea4afd9af0523ef94de876.pdf).

The research CSV uses columns such as `bb_percent_b_20` and `bb_bandwidth_20`. Values retain six-decimal percentage precision even when they are too large to round-trip through a browser number. An undefined value leaves an empty cell and a gap in its plot.

### Donchian Channels

Enable **Donchian Channels** in either pane’s indicator settings. The upper line is the highest observed high in the window. The lower line is its lowest observed low. The middle line is their average, rounded to the nearest millionth of a price unit with half ticks away from zero. [TradingView’s Donchian Channels calculation](https://www.tradingview.com/support/solutions/43000502253-donchian-channels-dc/).

The window includes the current source bar and uses 20 bars by default. Enter a period from 1 through 100,000. Missing timestamps contribute zero observations. The channel appears once the full window has accumulated. Each pane saves its own period. It shares the price axis with the chart and any other enabled price overlays.

The research CSV exports `donchian_lower_20`, `donchian_middle_20` and `donchian_upper_20` for a 20-bar period. The cells stay empty during warm-up. Values use the source OHLC bars for the selected timeframe, including on chart styles derived from close prices.

### Ichimoku Conversion and Base

Enable **Ichimoku Conversion and Base** in **Indicators** to add the unshifted Conversion and Base lines to the price pane. Each is the midpoint of the highest high and lowest low over its trailing observed window, including the current bar. The default windows are nine and 26 bars. The conversion period must be shorter than the base period. [Fidelity’s Ichimoku calculations](https://www.fidelity.com/learning-center/trading-investing/technical-analysis/technical-indicator-guide/ichimoku-cloud).

Each line appears when its own window is complete. Both lines use signed price ticks and round exact half ticks away from zero. The analysis CSV keeps separate conversion and base columns with both periods in each header. It leaves warm-up cells empty and exports a genuine zero as `0`. Each pane retains its two periods in workspace backup version 102.

The bundled `ichimoku-midpoints.csv` example gives a final conversion value of −2.000001 and a base of 0 when the two windows are two and three observed bars. [Generated fixture](../crates/core/tests/fixtures/synthetic-ichimoku-midpoints.csv) · [Workspace backup](workspace-backup.md).

### Ichimoku Cloud

Enable **Ichimoku Cloud** in **Indicators**. Its conversion, base and long range windows default to 9, 26 and 52 observed bars and increase in that order. Leading A averages the two trailing high–low midpoints and rounds once to the nearest tick. Leading B is the midpoint of the trailing long range. Exact half ticks round away from zero. Each span appears as soon as its input windows are complete. [Fidelity’s Ichimoku calculations](https://www.fidelity.com/learning-center/trading-investing/technical-analysis/technical-indicator-guide/ichimoku-cloud).

Time-based price charts draw each value 26 bar slots forward and shade the area between the two spans when both are present. The area beyond the latest observed bar is separated by a dashed line. Hovering there does not select a price bar. The legend and analysis CSV report the values at the source bar where they were calculated, leaving missing values blank in the CSV. The three periods persist per pane in workspace backup version 103. [Workspace backup](workspace-backup.md).

### Ichimoku Lagging Span

Enable **Ichimoku Lagging Span** in **Indicators** to display each eligible close 26 observed bar slots earlier. The chart counts bars across any timestamp gaps. The first 26 source bars leave the span unavailable. The latest plotted point uses the latest observed close. [Fidelity’s Ichimoku calculations](https://www.fidelity.com/learning-center/trading-investing/technical-analysis/technical-indicator-guide/ichimoku-cloud).

The legend shows the selected bar’s source close and its earlier display time. The analysis CSV leaves the source close on the row where it first became available and exports the earlier display time in a separate UTC seconds column. The sample’s 14:42 UTC close of −2.000001 displays at 14:00 UTC, and the 14:43 UTC close of zero displays at 14:01 UTC. The setting persists per pane in workspace backup version 104. [Generated sample](../crates/core/tests/fixtures/synthetic-ichimoku-lagging.csv) · [Workspace backup](workspace-backup.md).

### Keltner Channels

Enable **Keltner Channels** in either pane’s indicator settings. The middle line is the close EMA. The outer lines are the EMA plus or minus twice the Wilder ATR. Each pane saves separate EMA and ATR periods from 1 through 100,000 bars. The defaults are 20 bars for EMA and 10 for ATR. [StockCharts’ modern Keltner Channels calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-overlays/keltner-channels).

The EMA starts at the first full-window average of closes. Wilder ATR incorporates the previous observed close when measuring each true range. The channels appear once both studies are available and use the same six-decimal EMA and ATR values as the standalone studies. The outer lines coincide with the EMA when the ATR is zero. All three lines use the price axis.

For the default periods, the research CSV exports `keltner_lower_20_10`, `keltner_middle_20_10` and `keltner_upper_20_10`. Both periods are part of the column names. The export leaves warm-up cells empty.

### Acceleration Bands

Enable **Acceleration Bands** to plot the average close and two range-scaled boundaries on the price axis. Each observed bar expands its high and low by the factor `4 × (high − low) / (high + low)`. The upper input is the high multiplied by one plus the factor. The lower input is the low multiplied by one minus it. Each line averages its inputs over the same period, which defaults to 20 observed bars. [Acceleration Bands formula](https://ta-lib.org/functions/accbands.html)

MarketWeft accepts a zero low when the high is positive. A bar with a negative low or a zero high leaves the band unavailable until a full supported window is observed again. Missing timestamps contribute no values. The core keeps six additional decimal places in the scaled inputs and rounds the averages to price millionths. A lower band can fall below zero.

Each pane saves its own period. The research CSV includes `acceleration_bands_lower_20`, `acceleration_bands_middle_20` and `acceleration_bands_upper_20` at the default period. A workspace with Acceleration Bands settings uses backup version 87.

### Close Standard Deviation

Enable **Close Standard Deviation** to plot the population standard deviation of the trailing observed closes in price units. The default period is 20 bars. Each full window averages its squared deviations from the exact mean, then square-roots that average. The result rounds to the nearest millionth with half ticks rounded up. Equal closes give zero. Bars before the first full window leave a blank.

The sample with a two-bar period yields a blank, 3, 0, 1.5 and 0 in observation order. The research CSV column is `close_stddev_2`. Each pane stores its own period, and settings use workspace backup version 89. [Synthetic close fixture](../crates/core/tests/fixtures/synthetic-close-dispersion.csv)

### Garman–Klass and Rogers–Satchell volatility

In **Indicators**, enable **Garman–Klass Volatility**, **Rogers–Satchell Volatility**, or both. Each window ends at the selected bar and defaults to 20 observed bars. Each study saves its own period per pane. The curves report volatility as a percentage per bar without annualization. Each bar contributes variance using its own open, high, low and close.

For positive open `O`, high `H`, low `L` and close `C`, the simplified Garman–Klass variance is `½ [ln(H/L)]² − (2 ln(2) − 1) [ln(C/O)]²`. The Rogers–Satchell variance is `ln(H/O) × ln(H/C) + ln(L/O) × ln(L/C)`. Each result is the square root of the trailing mean variance, expressed in percentage points and rounded to six decimal places. [Garman and Klass, 1980](https://www-2.rotman.utoronto.ca/~kan/3032/pdf/FinancialAssetReturns/Garman_Klass_JB_1980.pdf) · [Rogers and Satchell, 1991](https://skokholm.co.uk/wp-content/uploads/2016/01/R_Satchell_HLOC.pdf)

Warm-up and any window containing a nonpositive price leave both values blank. Flat positive bars contribute zero. A missing timestamp adds no observation. The bundled `ohlc-volatility.csv` example ends at 13.207976% and 13.417559% with two-bar periods. The research CSV columns are `garman_klass_2` and `rogers_satchell_2`. Workspace backups with these settings use version 95. [Synthetic volatility fixture](../crates/core/tests/fixtures/synthetic-ohlc-volatility.csv)

### Adaptive and digital filters

Enable **Fractal Adaptive Moving Average**, **SuperSmoother**, **Two-Pole High-Pass Filter**, or **Roofing Filter** in **Indicators**. FRAMA and SuperSmoother share the price axis. The high-pass and roofing lines use signed price units on their own scales with a zero guide. Each pane saves its settings in workspace backup version 97.

- **Fractal Adaptive Moving Average (FRAMA)** smooths each high-low midpoint using the ranges of two consecutive half-windows and their combined range. The estimated dimension controls the exponential smoothing coefficient, bounded from 0.01 to 1. A flat half-window retains the last coefficient, initially 1. The average starts from the midpoint before the first complete window. The default is 16 bars and the period must be even, from 2 through 100,000. [Ehlers, Fractal Adaptive Moving Average](https://c.mql5.com/forextsd/forum/208/FRAMA%20g%20Fractal%20Adaptive%20Moving%20Average.pdf)
- **SuperSmoother** applies a two-pole low-pass recurrence to the mean of the latest two closes. It seeds the recurrence with the first two observed closes. The default is 10 bars. The **Two-Pole High-Pass Filter** feeds the second difference of closes to a two-pole high-pass recurrence seeded with zero. Its default is 48 bars.
- **Roofing Filter** smooths the unrounded high-pass output with SuperSmoother. Both stages start with zero. The default smoothing and high-pass periods are 10 and 48 bars. Digital filter periods range from 3 to 100,000 bars, with the roofing smoothing period strictly shorter than its high-pass period. The recurrences use the full π and square-root constants. [Ehlers, Predictive Indicators](https://c.mql5.com/forextsd/forum/118/predictiveindicators.pdf)

Each series begins at its first complete observed window, using the high-pass period for Roofing. Calendar gaps add no artificial observations. The analysis CSV leaves warm-up cells blank and rounds final outputs once to six decimal places in price units.

On the signed example, FRAMA, SuperSmoother and High-Pass each at period four end at 2.101229, 1.313225 and 2.674707. Roofing at 3/5 ends at −0.189554 and at 3/6 ends at −0.598389. The first four settings export as `frama_4`, `super_smoother_4`, `high_pass_filter_4` and `roofing_filter_3_5`. [Synthetic filter fixture](../crates/core/tests/fixtures/synthetic-digital-filters.csv)

### Ulcer Index

Open **Indicators**, select **Show Ulcer Index**, and apply a period for that pane. The default is 14 bars. At each supported bar, the study measures the percentage drop from the highest close in its trailing period. It takes the square root of the mean of the squared drops over the same number of bars. Each drop keeps the high that was available at its own bar. The first result requires twice the period minus one positive closes. Zero and negative closes interrupt both windows. UTC gaps without a bar leave the observed bar count unchanged.

The result is in percentage points. A window of closes at their rolling highs produces a genuine zero. The shared core carries 16 decimal places in each fractional drawdown, then rounds the final percentage to six decimal places. The chart and analysis CSV leave unavailable values blank. Each pane saves its independent period in workspace backup version 107. [Original Ulcer Index method](https://www.tangotools.com/ui/ui.htm) · [Rolling chart convention](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/ulcer-index)

Import `ulcer-index.csv` to see 13.2093% after the first five closes with a three-bar period. The zero close interrupts the result. A later 50% drawdown produces 32.274861% once enough observations are available, and the series returns to 0% after the recovery. The TypeScript API `ulcerIndex(period, bars)` returns the same values in millionths of a percentage point.

### Rolling log volatility

Enable **Parkinson Volatility**, **Yang–Zhang Volatility**, **Realized Volatility**, or **Bipower Volatility** in **Indicators**. Each reports a per-observation percentage without annualization and saves its own period in each pane. The default is 20 observations. Parkinson and Realized accept periods starting at one. Yang–Zhang and Bipower start at two.

- **Parkinson** averages `ln(high / low)² / (4 ln(2))` over the selected number of bars, then takes the square root. Each high and low must be positive. [Parkinson, 1980](https://www-2.rotman.utoronto.ca/~kan/3032/pdf/FinancialAssetReturns/Parkinson_JB_1980.pdf)
- **Yang–Zhang** uses the preceding close for each bar. It adds the sample variance of prior-close-to-open log returns, the sample variance of open-to-close log returns weighted by `k`, and the mean Rogers–Satchell variance weighted by `1 − k`. The weight is `0.34 / [1.34 + (n + 1) / (n − 1)]` for `n` bars. The estimate is the square root of that sum. [Yang and Zhang, 2000](https://doi.org/10.1086/209650)
- **Realized** takes the square root of the mean squared close-to-close log return over the selected number of returns. Each close in the return window must be positive. [Barndorff-Nielsen and Shephard, 2004](https://doi.org/10.1093/jjfinec/nbh001)
- **Bipower** takes the square root of π/2 times the mean of the absolute products of adjacent close-to-close log returns. A window of `n` returns contains `n − 1` pairs. [Barndorff-Nielsen and Shephard, 2004](https://doi.org/10.1093/jjfinec/nbh001)

A close-to-close return connects adjacent observed closes, including across a missing timestamp. The close-based studies can remain available when a bar's low is zero or negative. A nonpositive close invalidates the return across that close in either direction. Warm-up and unsupported windows leave empty CSV cells. A complete flat window produces zero. The result rounds to six decimal places.

With a two-observation window, the bundled example ends at 2.612214%, 2.651254%, 2.60951% and 3.269979% respectively. The analysis columns are `parkinson_2`, `yang_zhang_2`, `realized_volatility_2` and `bipower_volatility_2`. Workspace backups that contain these studies use version 96. [Synthetic fixture](../crates/core/tests/fixtures/synthetic-rolling-log-volatility.csv)

### Forecast Oscillator

Enable **Forecast Oscillator** in **Indicators** and set a lookback of at least two observed closes. The default is five. For each observed close, the oscillator fits a least-squares line to the preceding closes and extends that line by one observation. It divides the difference between the observed close and the unrounded one-step forecast by the observed close and reports it as a percentage. A zero close leaves the value unavailable. When the forecast equals a nonzero close, the result is zero. [Forecast Oscillator definition](https://ta-lib.org/functions/fosc.html)

Use a three-close period with the signed sample. At 14:06:59 UTC on June 5, 2025 the latest value is −400%. The close at 14:07 changes it to 216.666667%. At 14:08 the period-three value is −13.333333% and a period-four pane gives 60%. **Analysis** CSV retains the exact values to six places and the missing initial rows. Workspace version 125 stores the period in each pane. [Synthetic history](../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv)

### Mann–Kendall Trend Z-score

Enable **Mann–Kendall Trend Z-score** in **Indicators**. Set a lookback of at least three observed closes. The default is 20. The study compares every earlier close with every later close in the window. A later higher close contributes +1, a lower close contributes −1 and an equal close contributes zero. Using observed order keeps the pair count independent of missing calendar intervals.

The study divides the signed pair score by its theoretical standard deviation, with a variance correction for groups of tied prices. It uses no continuity correction and rounds the descriptive Z-score once to six places. A fully tied window has zero variance and remains unavailable. Equal counts of rising and falling pairs give a genuine zero whenever the variance is positive. [Kendall trend and tied observations](https://water.usgs.gov/osw/wcp-water/detecting-trend.pdf)

Import the signed diagnostic history and use a three-close lookback. At 14:05 UTC on June 5, 2025 the value is −0.522233. At 14:06:59 it is 0, and the observation at 14:07 changes it to 1.566699. The analysis CSV retains each value and the empty initial fields. Workspace version 124 preserves independent pane periods. [Synthetic history](../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv)

### Close Direction Runs Z-score

Enable **Close Direction Runs Z-score** in **Indicators** and choose a lookback of at least four closes. The default is 20. The study compares consecutive observed closes inside the window and omits unchanged moves. Consecutive rises or falls form one run, including across unchanged observations. A session gap contributes only the movement between its adjacent observed closes.

The study standardizes the observed run count against the conditional expectation and variance for the two direction counts. A negative value indicates fewer runs than expected and a positive value indicates more. It reports zero when the run count equals the expectation. It leaves the value unavailable during warm-up and when the conditional variance is zero. The descriptive Z-score rounds once to six decimal places and uses no continuity correction. [Two-category runs statistic](https://www.itl.nist.gov/div898/handbook/eda/section3/eda35d.htm)

Import the signed sample and use a six-close lookback. At 14:06:59 UTC on June 9, 2025, the score is −1. The new close at 14:07 changes it to +1. The 14:09 close gives a genuine zero. Choose **Analysis** in the CSV export to compare the exact signed values and blank warm-up rows. [Synthetic direction runs](../crates/core/tests/fixtures/synthetic-close-direction-runs.csv)

### Close Interquartile Range

Enable **Close Interquartile Range** in **Indicators** to measure the distance between the 25th and 75th percentiles of the latest observed closes. Each pane sets a period from 1 to 100,000 observations. The study uses type 7 interpolation between ranked closes, subtracts the exact quartiles, and rounds the spread to the nearest price millionth. [R’s interquartile range definition](https://stat.ethz.ch/R-manual/R-devel/library/stats/html/IQR.html)

The analysis CSV field `close_iqr_<period>` preserves blank warm-up, actual zero and exact cutoffs. The study reads only observed closes across missing intervals. It uses its own scale in price units.

Import `close-mad.csv` and choose a four-bar period. The first full window reports 27.75 with the observed close of 100. Four tied closes produce zero. The study reports 3.75 at 14:10 UTC and 4.5 at 14:11 UTC on June 3, 2025. The final cutoff gives 6.25 at period four and 6 at period five. Workspace version 119 saves the two periods independently. [Generated fixture](../crates/core/tests/fixtures/synthetic-close-mad.csv) · [Workspace backup](workspace-backup.md)

### Close Median Absolute Deviation

Enable **Close Median Absolute Deviation** in **Indicators**. Each pane sets its own period from 1 to 100,000 observed closes. The study takes the median of the absolute differences from the exact median close in each complete window. The unscaled result uses price units. It retains half ticks throughout the calculation and rounds the final value to the nearest price millionth. [NIST definition](https://www.itl.nist.gov/div898/software/dataplot/refman2/auxillar/mad.htm)

The study has a separate price scale and exports `close_mad_<period>` in analysis CSV. Early windows stay blank. Tied values can produce a genuine zero. Each complete window includes the latest observed close and crosses missing UTC intervals using only observed prices.

Import `close-mad.csv` and use a four-bar period. The first full window contains an outlier of 100 and reports 2. The repeated −1 closes produce zero. The study shows 1.5 at 14:10 UTC and 3 at 14:11 UTC on June 3, 2025. The final window rounds to 3.000001. A five-bar period for that same cutoff reports 3. Workspace version 118 stores each pane’s period. [Generated fixture](../crates/core/tests/fixtures/synthetic-close-mad.csv) · [Workspace backup](workspace-backup.md)

### Rolling Median and Close Percentile Rank

**Rolling Median** overlays the middle close in the sorted trailing window. An even window averages its two middle closes. The average rounds once to the nearest millionth with half ticks rounded away from zero.

**Close Percentile Rank** plots the current close's position in the same sorted window on a 0–100% scale. The minimum and maximum ordered positions correspond to 0% and 100%, and equal closes use their average position. A flat window gives 50%. Both studies leave a blank until their windows are complete.

The default period is 20 observed closes. Each study accepts 2–100,000 observations and stores its own period for each pane. At a period of three, the sample includes tied ranks of 75% and 25%, and its final median is −1. The exports use `rolling_median_3` and `close_percentile_rank_3`. Workspace backups with these settings use version 92. [Synthetic close fixture](../crates/core/tests/fixtures/synthetic-close-order-statistics.csv)

### Ease of Movement and Negative Volume Index

**Ease of Movement** multiplies the change between consecutive high–low midpoints by the current high–low range, divides by current volume and scales by 10,000. The panel averages the trailing results with a default window of 14 observed moves. A bar with zero range or volume contributes zero. The first bar has no previous midpoint. The calculation rounds each move and the rolling mean to millionths, with half ticks away from zero. [TA-Lib Ease of Movement reference](https://ta-lib.org/functions/emv.html)

**Negative Volume Index** starts at 1,000 and compounds the close-to-close price ratio only when volume falls strictly from the previous observed bar. Equal and rising volume leave the index unchanged. A lower-volume update with a zero close on either side leaves that row blank and retains the preceding index. If the cumulative index exceeds its supported integer range, it stays unavailable for the remainder of that series. [TradingView formula reference](https://www.tradingview.com/pine-script-reference/v6/#var_ta.nvi)

Use the sample to compare a three-move window with a four-move window. The final Ease of Movement is 5.333333 and −0.5 respectively, and the final Negative Volume Index is 1,800. The analysis CSV exports signed millionths as decimals and preserves warm-up and unavailable rows as empty cells. [Volume movement fixture](../crates/core/tests/fixtures/synthetic-volume-movement.csv)

### Stochastic Oscillator

Enable **Stochastic Oscillator** in either pane’s indicator settings. Its panel shows %K and %D on a common 0% to 100% scale. The defaults are 14 bars for the lookback, 3 for %K smoothing and 3 for %D. Each pane saves all three periods, and each can be from 1 through 100,000 bars. [StockCharts’ full Stochastic Oscillator calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/stochastic-oscillator-fast-slow-and-full).

To get the raw value, subtract the lowest observed low from the close, divide by the observed high-low range and multiply by 100. %K is its simple moving average. %D is a second simple moving average applied to %K. Every stage rounds to six decimal places. Use 1 for %K smoothing to see the raw value, or 1 for %D to match %K.

The raw value is absent during warm-up or when the observed range is zero. Each average needs a complete window of defined inputs. Missing timestamps contribute zero observations. A gap in either line stays visible on the plot and leaves its research CSV cell empty. The default CSV columns are `stochastic_k_14_3_3` and `stochastic_d_14_3_3`.

### Williams %R

Enable **Williams %R** in either pane’s indicator settings. The default lookback is 14 observed bars. Each pane can save a lookback from 1 through 100,000. The chart uses a fixed −100% to 0% scale with reference levels at −80% and −20%. [StockCharts’ Williams %R calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/williams-r).

Subtract the highest observed high from the close, divide by the observed high-low range and multiply by 100. The current bar is included. A close at the high gives 0%, and a close at the low gives −100%. The signed result is rounded directly to six decimal places, with half ticks away from zero.

The line is absent during warm-up and when the observed range is zero. Missing timestamps contribute zero observations. The chart leaves gaps for absent values. The research CSV exports exact signed percentage points under a column such as `williams_r_14` and leaves absent values empty.

### MACD

Enable **MACD** in either pane’s indicator settings. The MACD line subtracts the slow close EMA from the fast close EMA. The signal is an EMA of the MACD line. The histogram subtracts the signal from the MACD line and plots signed price differences around zero. [StockCharts’ MACD and histogram calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/macd-histogram).

Each pane saves separate fast, slow and signal periods. The defaults are 12, 26 and 9 observed bars. Each period can be from 1 through 100,000, and the fast period must be shorter than the slow period. Each EMA begins with a complete-window average and rounds to six decimal places. The line appears when the slow EMA is available. The signal and histogram appear after the signal EMA has a full window of MACD values.

The three series share a price-difference scale. With the default periods, the research CSV uses `macd_line_12_26_9`, `macd_signal_12_26_9` and `macd_histogram_12_26_9`. Warm-up cells stay empty.

### Cumulative volume studies

Enable **On-Balance Volume** or **Accumulation/Distribution Line** in either pane’s indicator settings. Each has its own signed volume scale. Both start from the first bar of the selected source history or timeframe, and both use the reported volume from each observed bar. Missing timestamps contribute zero observations. Each pane has an on/off control for each study.

On-Balance Volume starts at zero on the first observed close. It adds volume when the current close exceeds the previous observed close, subtracts volume when the close falls, and stays unchanged on equal closes. [StockCharts’ On-Balance Volume calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/on-balance-volume-obv).

The Accumulation/Distribution Line includes the first bar. For each bar, subtract the distance from the close to the high from the distance from the low to the close. Divide by the bar’s high-low range and multiply by its volume. Flat ranges contribute zero. Each contribution rounds to the nearest volume millionth with half ticks away from zero before adding to the running total. [StockCharts’ Accumulation/Distribution Line calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/accumulation-distribution-line).

The research CSV uses `obv` and `adl` columns. Readouts and CSV retain each exact volume millionth for totals beyond the signed 64-bit limit. Exporting the visible range keeps the cumulative values computed from all earlier observed bars.

### Chaikin studies

Enable **Chaikin Money Flow** or **Chaikin Oscillator** in either pane’s indicator settings. The studies share the same per-bar signed volume contribution as the Accumulation/Distribution Line. They each have their own scale and zero line.

Chaikin Money Flow adds the signed contributions over a full window, divides by the total reported volume over the same window and displays the result as a percentage. The default window is 20 observed bars. A window with zero reported volume leaves a gap. A flat bar contributes zero to the numerator and its reported volume to the denominator. [StockCharts’ Chaikin Money Flow calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/chaikin-money-flow-cmf).

The Chaikin Oscillator subtracts the slow EMA of the Accumulation/Distribution Line from the fast EMA. It uses volume units. The default periods are 3 and 10 observed bars. The fast period must be shorter than the slow period. It starts at the first full slow window. Each EMA begins with a full-window average and rounds each value to the nearest volume millionth. [StockCharts’ Chaikin Oscillator calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/chaikin-oscillator).

Each period accepts 1 through 100,000 bars. The default research CSV columns are `chaikin_money_flow_20` and `chaikin_oscillator_3_10`. Undefined values leave empty cells. Both readouts and exports retain exact six-place values.

### Money Flow Index and Volume-Weighted Moving Average

Enable **MFI** or **VWMA** in either pane’s indicator settings. MFI uses a fixed 0% to 100% scale with reference levels at 20% and 80%. VWMA shares the price axis with the candles and other overlays. Either period accepts 1 through 100,000 observed bars.

MFI defaults to 14 price changes. A change compares an observed bar’s typical price, the average of its high, low and close, with the previous observed bar. An increase adds to positive money flow, a decrease adds to negative money flow, and a tie contributes zero. The flow magnitude is volume times the absolute typical price. This keeps rising and falling flows distinct for instruments with signed prices. The first value requires a full window of classified changes. MFI divides positive flow by combined positive and negative flow and expresses the result as a percentage. A window with zero combined flow leaves an empty cell. [StockCharts’ Money Flow Index calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/money-flow-index-mfi).

VWMA defaults to 20 bars. It divides the sum of each close times its reported volume by total reported volume over a full window. A window with zero reported volume leaves an empty cell. The result rounds directly to the nearest price millionth with half ticks away from zero. [TradingView’s Volume-Weighted Moving Average calculation](https://www.tradingview.com/support/solutions/43000592293-volume-weighted-moving-average-vwma/).

The default research CSV columns are `mfi_14` and `vwma_20`. The chart leaves gaps for absent values. Missing timestamps contribute zero observations.

### WMA, DEMA, TEMA and Hull moving average

Enable **WMA**, **DEMA**, **TEMA** or **HMA** in either pane’s indicator settings. The four lines share the price axis. Each defaults to 20 observed closes and accepts a period from 1 through 100,000. The chart readout shows exact signed price millionths. A period of one follows the observed close.

WMA assigns weights from one for the oldest close through the chosen period for the newest close. DEMA combines twice the first EMA with the negative of the second. TEMA combines the first, second and third successive EMAs with coefficients 3, −3 and 1. Each EMA stage starts with a full-window simple average and rounds after each observation. [TA-Lib WMA](https://ta-lib.org/functions/wma.html) · [TA-Lib DEMA](https://ta-lib.org/functions/dema.html) · [TA-Lib TEMA](https://ta-lib.org/functions/tema.html)

HMA subtracts the full-period WMA from twice the half-period WMA, then smooths the result over the whole-number square root of the period. The half period rounds down and has a minimum of one. Each WMA stage rounds to the nearest price millionth with half ticks away from zero. [Alan Hull’s moving average](https://alanhull.com/the-hull-moving-average/)

Before the required windows are available, outputs stay empty in the plot and CSV. The default columns are `wma_20`, `dema_20`, `tema_20` and `hma_20`. Version 56 workspace backups preserve each pane’s settings.

### Triangular Moving Average and Tillson T3

Enable **TRIMA** or **T3** in either pane. TRIMA defaults to 20 observed closes. Its symmetric weights rise toward the middle of the window and fall away from it. A four-close window uses weights 1, 2, 2, 1, while a five-close window uses 1, 2, 3, 2, 1. The exact weighted sum rounds once to the nearest price millionth, with half ticks away from zero. [TA-Lib TRIMA](https://ta-lib.org/functions/trima.html)

Tillson T3 defaults to five observed closes per EMA stage and a factor of 7,000 basis points. Change the factor from 0 to 10,000 to adjust the weights on four aligned outputs from six chained EMAs. Each stage starts with a full-window simple average. The first T3 value requires the sixth stage to be available. Both overlays accept whole periods from 1 to 100,000. [TA-Lib Tillson T3](https://ta-lib.org/functions/t3.html)

Both overlays share the price axis and count observed bars across UTC gaps. With the packaged `triangular-t3.csv`, TRIMA at period five finishes at −1.777778 and T3 at period two with a factor of 7,000 finishes at −0.974730. Research CSV records the applied setting in columns such as `trima_5` and `t3_factor_7000_2`. Version 85 backups retain each pane's settings. [Synthetic bars](../crates/core/tests/fixtures/synthetic-triangular-t3.csv)

### Directional Movement System

Enable **DMI** in either pane’s indicator settings. +DI, −DI and ADX share a fixed 0% to 100% scale with a reference at 25%. The DI period and ADX smoothing period each default to 14 and accept 1 through 100,000 observed bars. [StockCharts’ Wilder Directional Movement System](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/average-directional-index-adx).

A rise in the high must be positive and exceed the fall in the low to count as positive movement. A fall in the low must be positive and exceed the rise in the high to count as negative movement. Equal moves contribute zero to both. True range includes the gap from the previous observed close, and missing timestamps contribute zero observations.

+DI and −DI divide smoothed movement by smoothed true range, using Wilder’s averages and an initial full window of changes. ADX smooths the absolute difference between positive and negative movement divided by their sum. The first ADX requires a full window of directional values. A true range of zero gives zero for both DI lines, and a combined movement of zero contributes zero to ADX.

The default research CSV columns are `dmi_plus_di_14_14`, `dmi_minus_di_14_14` and `dmi_adx_14_14`. The CSV preserves six-place percentage points and leaves warm-up values empty.

### Commodity Channel Index and Rate of Change

Enable **CCI** or **ROC** in either pane’s indicator settings. Each period accepts 1 through 100,000 observed bars. CCI shows index values with references at −100, 0 and 100. ROC shows percentages with a zero reference.

CCI defaults to 20 bars. The study subtracts the trailing mean typical price from the current typical price and divides by 0.015 times the mean absolute deviation from that same mean. Typical price is the mean of high, low and close. Both statistics use the same full trailing window. A window with zero mean deviation leaves the CCI value empty. [StockCharts’ Commodity Channel Index calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/commodity-channel-index-cci).

ROC defaults to 12 changes. It subtracts the close one lookback ago from the current close, divides by that earlier signed close and multiplies by 100. A zero baseline leaves the value empty. A negative baseline retains its sign in the calculation. [StockCharts’ Rate of Change calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/rate-of-change-roc).

The default research CSV columns are `cci_20` and `roc_12`. Values are rounded directly to six decimal places. The plot leaves gaps where output is absent, and the CSV leaves those cells empty. Exact ROC readouts and CSV values can exceed the signed 64-bit tick range.

### Chande Momentum Oscillator and TRIX

Enable **CMO** or **TRIX** in either pane’s indicator settings. CMO defaults to 20 close changes and accepts a period from 2 through 100,000. It divides the net signed change by the sum of the absolute changes over the same trailing window, then expresses the ratio as a percentage. A full flat window has a value of 0%. The scale spans −100% to 100%. [TA-Lib’s unsmoothed Chande Momentum Oscillator](https://ta-lib.org/functions/cmou.html)

TRIX defaults to 30 closes and accepts 1 through 100,000. Three successive EMAs each start with a full-window simple average and round to six places after each step. The oscillator reports the percentage change from the preceding value of the third EMA. A zero previous value leaves the percentage empty. The readout and export keep exact signed values, including percentages beyond the 64-bit tick range. [TA-Lib’s TRIX formula](https://ta-lib.org/functions/trix.html)

Both studies operate on the available closes in the selected timeframe. Their default research CSV columns are `cmo_20` and `trix_30`. Warm-up values remain empty. Workspace backup version 55 preserves each pane’s enabled studies and periods.

### Aroon and Aroon Oscillator

Enable **Aroon** or **Aroon Oscillator** in either pane’s indicator settings. Aroon Up and Down share a 0% to 100% scale. The oscillator uses a −100% to 100% scale with a zero reference. Each study defaults to 25 and saves its own period from 1 through 100,000. [TradingView’s Aroon calculation](https://www.tradingview.com/support/solutions/43000501801-aroon-indicator/) · [StockCharts’ Aroon Oscillator calculation](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/aroon-oscillator).

A period of 25 searches the current bar and 25 preceding observed bars. Up tracks the age of the highest high and Down tracks the age of the lowest low. Both use the latest bar when an extreme is tied. Subtract the age from the period, divide by the period and multiply by 100. An extreme on the current bar gives 100%. An extreme at the oldest eligible bar gives 0%. Missing timestamps contribute zero observations.

The oscillator subtracts Down from Up before rounding the result to six decimal places. The chart and CSV leave warm-up values empty. The default research CSV columns are `aroon_up_25`, `aroon_down_25` and `aroon_oscillator_25`.

### Vortex and Balance of Power

Enable **Vortex** in either pane and choose a lookback from one to 100,000 observed bar pairs. The default is 14. VI+ uses the absolute distance from the current high to the prior low. VI− uses the absolute distance from the current low to the prior high. Each line divides the sum of its movement by the same window's total true range. The first value needs one preceding close and a full window of pairs. A zero true-range total leaves both lines empty. [Vortex formula](https://www.tradingview.com/support/solutions/43000591352-vortex-indicator/).

**Balance of Power** divides the signed close-minus-open move by that bar's high-minus-low range. It uses each bar independently and has a fixed scale from −1 to +1. A zero range leaves an empty value. A nonzero range with an unchanged open and close gives zero. [Balance of Power formula](https://ta-lib.org/functions/bop.html).

Each pane uses the bars available to its selected history and timeframe. Both studies round once to six decimal places. The research CSV uses `vortex_positive_14`, `vortex_negative_14` and `bop`, with the chosen lookback in the Vortex column names. A saved Vortex or Balance of Power setting uses workspace backup version 58.

### Elder Force Index and Chaikin Volatility

**Elder Force Index** multiplies the signed change between consecutive closes by the current bar's volume. The EMA starts after a full period of close pairs and defaults to 13. The core keeps trillionths during smoothing and rounds the reported force to millionths. Zero current volume contributes zero force. [Elder Force Index formula](https://www.tradingview.com/support/solutions/43000502259-elder-s-force-index-efi/).

**Chaikin Volatility** smooths the high-minus-low range with an EMA, then reports the signed percentage change over a separate comparison period. Both periods default to 10. The moving average uses millionths, and a zero comparison baseline leaves the value empty. The first percentage requires a complete EMA and an earlier complete EMA at the comparison distance. [Chaikin Volatility formula](https://www.fidelity.com/learning-center/trading-investing/technical-analysis/technical-indicator-guide/volatility).

Both studies use observed bars and preserve separate pane settings. Research CSV names include the configured periods, such as `elder_force_13` and `chaikin_volatility_10_10`. Their settings use workspace backup version 59.

### Percentage Price Oscillator and normalized ATR

**PPO** shows the difference between fast and slow close EMAs as a percentage of the signed slow EMA. The defaults are 12, 26 and 9 bars for the fast EMA, slow EMA and signal. The signal is an EMA of the oscillator, and the histogram is the oscillator minus the signal. A zero slow EMA leaves a gap. The next signal starts after a complete window of defined oscillator values. [Percentage Price Oscillator formula](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/percentage-price-oscillator-ppo)

**Normalized ATR** divides the chart's Wilder ATR by the signed close of the same observed bar and scales the result to percent. The shared ATR seeds with the first complete true-range window, using high minus low for the first bar. The default is 14 bars. A zero close leaves a gap. A zero range with a nonzero close yields 0%. Negative closes produce signed percentages. [Normalized Average True Range formula](https://ta-lib.org/functions/natr.html)

The studies save independent periods for each pane. Research CSV columns use exact signed values with up to six decimal places, including `ppo_line_12_26_9`, `ppo_signal_12_26_9`, `ppo_histogram_12_26_9` and `natr_14` with the defaults. Workspace backup version 69 stores these settings and reads earlier formats.

### Parabolic SAR

Enable **Parabolic SAR** in **Indicators** for either pane. Uptrend stops appear as green dots below the active range. Downtrend stops appear as coral dots above it. The readout and the `parabolic_sar_up` and `parabolic_sar_down` analysis CSV columns keep the active direction separate and leave the other direction blank.

The first observation stays blank. The first two highs and lows determine the initial direction from their greater positive directional move, with ties initially rising. The stop starts at the first bar’s low when rising or its high when falling. Each new extreme raises the acceleration by 0.02 from its initial 0.02 to a cap of 0.20. Each next stop rounds to the nearest millionth and is limited by the last two lows in an uptrend or highs in a downtrend. A touch reverses direction, resets acceleration, and places the new stop at the prior trend extreme adjusted to clear the previous and current ranges. The study uses observed bars across UTC gaps. [Wilder’s Parabolic System](https://books.google.com/books?vid=ISBN0894590278) · [TA-Lib calculation notes](https://ta-lib.org/functions/sar.html)

Import `parabolic-sar.csv`. The final uptrend stop before 14:16 UTC on June 3, 2025 is 17.707747. At 14:16 UTC the observed bar reverses the stop to a downtrend level of 35. At 14:25 UTC it reverses again to −19. An earlier cutoff reproduces the original values. Workspace version 117 stores the setting independently for each pane. [Generated fixture](../crates/core/tests/fixtures/synthetic-parabolic-sar.csv) · [Workspace backup](workspace-backup.md)

### Supertrend and Chandelier Exit

**Supertrend** uses the high-low midpoint and three times the shared Wilder ATR. The adjusted bands carry forward while the previous close stays on their side of the band. The first complete point uses the upper band. A close strictly above the adjusted upper band switches a downtrend to an uptrend, and a close strictly below the adjusted lower band switches it back. Equality preserves the current direction. The midpoint keeps half-tick precision until the active band is rounded for display. The default ATR window is 10 bars. [Supertrend reference](https://www.tradingview.com/support/solutions/43000634738-supertrend/)

**Chandelier Exit** uses the highest high and lowest low over the same window as its Wilder ATR. The long level subtracts three ATRs from the high, and the short level adds three ATRs to the low. The default is 22 observed bars. Both overlays use the shared ATR’s six-place values. [Chandelier Exit reference](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-overlays/chandelier-exit)

Research CSV keeps the trend directions in separate columns. A blank direction field indicates the other band was active or the window was incomplete. A genuine zero appears as `0`. Both Chandelier Exit levels appear after the full window is available. Workspace backup version 81 preserves independent pane periods.

### Linear Regression Slope and Time Series Forecast

Both studies fit a least-squares line to the latest complete window of observed closes, using positions `0` through `N−1` in observation order. Each pane defaults to 14 closes and requires at least two. Gaps between recorded timestamps introduce no samples. Each result rounds once to six decimal places.

**Linear Regression Slope** shows the signed change in fitted price per observed bar. A flat fitted line has slope zero. **Time Series Forecast** plots the same fit evaluated at position `N`, one observation beyond the training window. Each estimate appears on the final observed bar that contributed to it. The plot introduces no projected timestamp or future close. [Linear Regression Slope reference](https://ta-lib.org/functions/linearreg_slope.html) · [Time Series Forecast reference](https://ta-lib.org/functions/tsf.html)

Research CSV includes `linear_regression_slope_14` and `time_series_forecast_14` at the default periods. Workspace backup version 80 preserves each pane’s settings.

### Regression R² and Residual Standard Deviation

In **Indicators**, enable **Regression R²**, **Regression Residual Standard Deviation**, or both. Each study fits a line with an intercept to the visible closes in a trailing window. Closes use observation order, including when timestamps have gaps. Set each lookback independently per pane. Both default to 14 bars.

R² measures the percentage of close variance explained by the line. It starts after two closes and remains unavailable when the window is flat. A nonflat window with a zero fitted slope reports 0%. Residual standard deviation measures the price-unit spread around the fitted line using the sum of squared residuals divided by the window length minus two. It starts after three closes and reports zero for an exact fit, including a flat window. Both values round once to six decimal places. [Linear fit statistics](https://stat.ethz.ch/R-manual/R-devel/library/stats/html/summary.lm.html)

Import the sample and use a three-bar lookback. On June 5, 2025 at 14:06:59 UTC the studies report 0% and 3.265986. At 14:07:00 UTC the next close changes them to 99.324324% and 0.408248. The final three closes fit exactly at 100% with zero residual deviation. Choose **Analysis** in the CSV export to save the exact values. [Synthetic diagnostic history](../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv)

### Regression residual and forecast errors

Enable **Regression Residual**, **One-Step Forecast Error**, or **Mean Absolute Forecast Error** in **Indicators**. Each pane stores its own period for each study. The default is 14 and the allowed range is 2–100,000 observed closes.

- **Regression Residual** is the current close minus its fitted price on the trailing least-squares line. It first appears at observation `n` for period `n`.
- **One-Step Forecast Error** is the current close minus the one-step forecast produced from the preceding `n` closes. It first appears at observation `n + 1`. The forecast never uses the close being evaluated.
- **Mean Absolute Forecast Error** averages the absolute one-step errors over the latest `n` available errors. It first appears at observation `2n`.

The regression uses observation order across calendar gaps. Each study reports price units and rounds once to six places. The mean uses the exact error fractions before rounding. A warm-up cell is blank and an observed zero is displayed as zero. In the bundled example, the period-three error is −5.333335 at the fourth observation. The last residual and error are both zero. The last mean absolute error is 1.111111 for period three and 1 for period four. Analysis CSV uses `regression_residual_n`, `forecast_error_n`, and `forecast_mae_n`. Workspace backup version 100 preserves independent study periods. [Synthetic forecast error fixture](../crates/core/tests/fixtures/synthetic-forecast-errors.csv)

### Least Squares Moving Average

Enable **Least Squares Moving Average** to overlay the fitted price at the last observed index of each full trailing window. The line uses the same least-squares fit as the regression studies and evaluates it at position `N−1`. The default period is 14 closes, with a minimum of two. Each result rounds once to six decimal places. Each pane saves its own period in workspace backup version 90.

With a period of three, the sample’s last fitted close is −3.5. The Time Series Forecast at the same bar gives −4 for the next index. The research CSV column for the three-bar fit is `lsma_3`. [Synthetic regression fixture](../crates/core/tests/fixtures/synthetic-rolling-regression.csv)

### Volume Rate of Change and Volume Oscillator

**Volume Rate of Change** measures the percentage change from the reported volume exactly one window earlier. The default is 14 observed bars. A zero baseline volume leaves the result unavailable. A zero current volume against a positive baseline gives −100%, and equal positive volumes give 0%. Results use six decimal places in percentage points. [Volume Rate of Change reference](https://developer.ninjatrader.com/docs/desktop/volume_rate_of_change_vroc)

**Volume Oscillator** subtracts the slow simple average of reported volume from the fast simple average. The periods default to 5 and 10 bars, and the fast period must be shorter. The core rounds the difference once to six decimal places in volume units. A complete all-zero window produces an oscillator value of zero. [Volume Oscillator calculation](https://help.ctrader.com/indicators/built-in/volume/volume-oscillator/)

Both studies use observed bars across timestamp gaps. Research CSV includes `vroc_14` and `volume_oscillator_5_10` at the default periods. Workspace backup version 77 keeps each pane’s settings.

### Vertical Horizontal Filter and Psychological Line

**Vertical Horizontal Filter** divides the span of the latest `N` observed closes by the sum of the latest `N` absolute close-to-close changes. It needs a preceding close for the first change. The default window is 28 bars. A flat price path leaves the ratio unavailable. A flat span with a measurable path can produce zero. Results are rounded to six places and appear on a 0–1 scale. [Vertical Horizontal Filter calculation](https://traders.com/Documentation/FEEDbk_docs/2000/07/Abstracts_new/Gopalakrishnan/Gopalakrishnan.html)

**Psychological Line** shows the percentage of the latest `N` observed closes above their predecessor. Unchanged closes count in the window. A full window with no rising closes displays 0%. The default window is 12 bars, and results use six decimal places in percentage points. [Psychological Line reference](https://static.ninjatrader.com/support/helpGuides/nt8/psychological_line.htm)

The chart waits for a full window of close changes. Observations retain their actual timestamps across gaps. Research CSV includes `vhf_28` and `psychological_line_12` at the default periods, with unavailable values left blank. Workspace backup version 76 preserves the periods independently in each pane.

### Price Volume Trend and ADX Rating

**Price Volume Trend** starts at zero and adds each bar’s volume multiplied by its signed close-to-close return. Each contribution rounds to millionths of volume before being added. A zero previous close leaves a gap for that bar and preserves the running subtotal of previously calculated contributions. An unchanged nonzero close gives an exact zero contribution. [cTrader Price Volume Trend](https://help.ctrader.com/indicators/built-in/volume/price-volume-trend/)

**ADX Rating** uses the same Wilder smoothing as the Directional Movement System. It averages the current ADX with the ADX from one less than its smoothing period earlier. Both ADX values must be available. The DI and ADX periods independently default to 14 observed bars. Results use millionths of a percentage point. [TA-Lib ADXR formula](https://ta-lib.org/functions/adxr.html)

Both studies use observed bars across timestamp gaps. Research CSV includes `pvt` and `adxr_14_14` at the default settings. Workspace backup version 75 preserves both studies and independent pane settings.

### Mass Index and Detrended Price Oscillator

**Mass Index** smooths each observed high–low range with an EMA and smooths that series again with the same period. Both averages start with a full-window simple average. The index sums the first EMA divided by the second across a complete trailing window. The defaults are 9 bars for both averages and 25 ratios for the sum. A zero second EMA leaves a gap and restarts the sum. Range averages use up to 16 decimal places in price units, and each ratio rounds to 12 decimal places before summation. The chart shows 26.5 and 27 guides for the default periods. [TA-Lib Mass Index](https://ta-lib.org/functions/massi.html)

**Detrended Price Oscillator** subtracts the trailing simple mean from the close observed at a lag of half the period rounded down, plus one bar. The terminal assigns the difference to the bar at which that mean is available. The default is 20 observed bars. The result is a signed price difference rounded to millionths. A window or displaced close that is still warming up leaves a gap. [StockCharts Detrended Price Oscillator](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/detrended-price-oscillator-dpo)

Both studies count observed bars across timestamp gaps. Research CSV includes `mass_index_9_25` and `detrended_price_20` at the default periods. Workspace backup version 73 preserves the settings independently by pane.

### Choppiness Index and Stochastic Momentum Index

The **Choppiness Index** compares the sum of true ranges over a complete window with the difference between its highest high and lowest low. Each true range can include the preceding observed close. The index is 100 times the base-10 logarithm of that ratio divided by the base-10 logarithm of the window size. The default is 14 bars. A flat high–low window leaves a gap, while a ratio of one gives zero. A gap into a narrow window can produce a value above 100. The readout and export retain it. [Choppiness Index formula](https://www.tradingview.com/support/solutions/43000501980-choppiness-index-chop/).

The **Stochastic Momentum Index** divides the twice-smoothed distance of the close from the observed high–low midpoint by half the twice-smoothed high–low span. The first and second exponential averages have independent periods and start from their own complete simple-average windows. The lookback, first average, second average and signal default to 13, 25, 2 and 9 bars. A zero smoothed span leaves the line undefined and restarts signal warm-up. The signal is an exponential average of the available SMI values. [Stochastic Momentum Index formula](https://ta-lib.org/functions/smi.html).

Each pane saves its own settings in a version 72 workspace backup. Analysis CSV includes the index and both SMI lines with their periods in the column names. Undefined values leave empty cells.

### Stochastic RSI and Ultimate Oscillator

**Stochastic RSI** places the current Wilder RSI within the highest and lowest RSI values in a complete observed window, on a 0–100% scale. The defaults are 14 bars for Wilder RSI, 14 for its range, 3 for %K smoothing and 3 for %D smoothing. The two smoothing stages use simple averages over complete defined windows. An unchanged RSI range leaves a gap. A current RSI at the bottom of a nonflat range gives a raw value of 0%. The panel guides are at 20% and 80%. [Stochastic RSI formula](https://www.tradingview.com/support/solutions/43000502333-stochastic-rsi-stoch-rsi/)

**Ultimate Oscillator** uses the previous observed close and the current bar to calculate buying pressure and true range. Buying pressure is the close minus the lesser of the current low and prior close. True range is the greater of the current high and prior close minus that same lesser value. The three periods must increase strictly and default to 7, 14 and 28 observed changes. Each window divides total pressure by total true range, with ratios rounded to 16 decimal places before their 4:2:1 weighted average. The 0–100% panel has guides at 30% and 70%. A zero true range for any of the three windows leaves a gap. [Ultimate Oscillator formula](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/ultimate-oscillator)

Each pane keeps its own periods. Research CSV preserves six decimal places where needed, including exact zeros and empty cells for unavailable values. Default columns are `stochastic_rsi_k_14_14_3_3`, `stochastic_rsi_d_14_14_3_3` and `ultimate_7_14_28`. Workspace backup version 68 preserves these settings and earlier saved chart types.

### DeMarker and Relative Vigor Index

**DeMarker** uses the sum of positive changes in highs divided by that sum plus the sum of falls in lows. It starts after a full window of observed pairs. The default period is 14. An unchanged window with a zero denominator leaves the value empty. A window with falling lows and zero rise in highs produces 0%. The panel spans 0–100% with guides at 30% and 70%. [DeMarker formula](https://www.metatrader5.com/en/terminal/help/indicators/oscillators/demarker).

**Relative Vigor Index** uses weights of 1, 2, 2 and 1 on four consecutive observed candle bodies and on their high-low ranges. It divides the rolling sum of the weighted bodies by the rolling sum of the weighted ranges, expressed as a percentage. The default rolling period is 10. A zero range sum leaves the value empty. The signal line uses those four weights over four consecutive defined vigor values. Each calculated line rounds to six decimal places and uses the signed −100% to 100% scale. [Relative Vigor calculation](https://www.metatrader5.com/en/mobile-trading/iphone/help/chart/indicators/oscillators/relative_vigor_index).

Both studies use consecutive observed bars across timestamp gaps and keep separate lookbacks in each pane. The default research CSV fields are `demarker_14`, `relative_vigor_value_10` and `relative_vigor_signal_10`. Workspace backup version 66 saves the settings.

### Elder-Ray Index and Coppock Curve

Enable **Elder-Ray Index** to plot Bull Power and Bear Power in price units around zero. Bull Power subtracts the close EMA from the observed high. Bear Power subtracts the same EMA from the observed low. The EMA starts with the first full close window, defaults to 13 bars, and uses the same rounding as the chart EMA. A rising or falling market can put both lines on one side of zero. [Elder-Ray formula](https://ta-lib.org/functions/eri.html).

**Coppock Curve** adds two close-to-close rates of change and applies a linearly weighted moving average to that sum. The default periods are 10 for smoothing and 11 and 14 for the two rates of change. Each percentage uses its signed prior close and rounds to six places before summing. A zero prior close leaves the value undefined and starts a new smoothing window when both rates become available. Both studies use observed bars, including across gaps in recorded timestamps. [Coppock Curve formula](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-indicators/coppock-curve).

Research CSV includes `elder_ray_bull_13`, `elder_ray_bear_13` and `coppock_10_11_14` with the default periods. Backup version 63 preserves independent pane settings and all three Coppock periods.

### Kaufman adaptive average and efficiency ratio

Enable **KAMA** on the price plot or **Kaufman Efficiency Ratio** in its own 0–100% study panel. Each study and each pane has an independent lookback, with a default of 10 observed bars. The ratio measures absolute net close movement over the lookback divided by the sum of absolute consecutive close changes. It starts after a complete window of close changes. A flat window reports 0%. [Kaufman indicator formulas](https://www.tradingview.com/support/solutions/43000773012-kaufman-s-adaptive-moving-average-kama/).

KAMA starts with the simple average of the first complete close window. Later values move the preceding average toward the current close using the squared blend of the 2-bar and 30-bar EMA factors. The exact efficiency ratio determines the blend. MarketWeft rounds the blend and its square to twelve decimal places and each price to six. Observed bars remain consecutive across gaps, and values use only the prices through the current bar. [KAMA initialization and smoothing](https://chartschool.stockcharts.com/table-of-contents/technical-indicators-and-overlays/technical-overlays/kaufmans-adaptive-moving-average-kama).

The research CSV includes `kama_10` and `kaufman_efficiency_10` at the default settings. A warm-up row leaves the relevant field empty. Workspace backup version 62 preserves the study periods.

### Daily floor pivots

Enable **Daily Floor Pivots** independently in either pane’s indicator settings. The five stepped lines for each bar use the high, low, and final observed close of the latest earlier UTC date with source observations. This carries the previous observed day's levels across weekends and other gaps. The first observed date has no levels. Observations from the current UTC day cannot change its levels. Rolled panes read the same original source bars and use each displayed bar’s opening UTC date.

With high `H`, low `L` and close `C`, the pivot is `P = (H + L + C) / 3`. The support levels are `S1 = 2P − H` and `S2 = P − (H − L)`. The resistance levels are `R1 = 2P − L` and `R2 = P + (H − L)`. Each result is rounded once to the nearest price millionth with ties away from zero. [Pivot Points Standard formulas](https://www.tradingview.com/support/solutions/43000521824-pivot-points-standard/).

The active bar readout shows the timestamp of the source close. Research CSV gives the five signed prices in `daily_pivots_pivot`, `daily_pivots_support_1`, `daily_pivots_support_2`, `daily_pivots_resistance_1` and `daily_pivots_resistance_2`. Workspace backup version 60 preserves the pane settings.

## Monthly returns calendar

Open **Monthly returns calendar** from the workspace for the selected primary instrument. Choose up to 30 consecutive UTC calendar years and set an inclusive **Observed through (UTC)** timestamp. The calendar uses the bar timestamps and closes in the selected history. Each cell compares the last close through that cutoff with the last close in the immediately preceding UTC month, including the December observation for the first displayed January when available.

The price return is `(current close − prior close) ÷ prior close × 100`, rounded once to six decimal places. A cutoff before a month's final UTC second labels that month **Month to date**. Missing closes, a zero prior close and future months have separate labels. A missing month also leaves the following month without a baseline. A genuine zero return shows **0%**. The calculation uses the source's existing adjustment convention and does not add dividend cash flows.

The calendar works offline and requires an automated-use grant for user-imported history. **Download monthly returns CSV** requires a separate redistribution grant and writes the selected source, cutoff, month state, price availability, exact UTC close timestamps and prices, and return. Repeating a prior cutoff with the same source reproduces the same CSV.

### Native and Python monthly returns

The `marketweft-research monthly-returns` command reads a tab-separated header followed by the same UTF-8 OHLCV CSV that the terminal imports. The header fields are `marketweft-monthly-returns`, `1`, first UTC year, last UTC year and the inclusive cutoff in `YYYY-MM-DDTHH:MM:SSZ` format. End the header with LF.

The response starts with the protocol name, version and row count separated by tabs. Each following row contains the year, month, window (`complete`, `month-to-date` or `future`), preceding close UTC second and ticks, current close UTC second and ticks, and the return in millionths of a percentage point. Blank fields represent unavailable observations or returns.

```python
from pathlib import Path
from marketweft_research import ResearchEngine

engine = ResearchEngine("marketweft-research")
rows = engine.monthly_returns(
    Path("history.csv").read_text(encoding="utf-8"),
    first_year=2024,
    last_year=2024,
    observed_through="2024-02-29T16:00:00Z",
)
```

The SDK validates the response counts, UTC month bounds, close evidence and fixed-point fields before returning immutable `MonthlyReturn` records. The native executable, Python SDK and TypeScript SDK use the same Rust calculation. [Python SDK](../packages/python-research/README.md).

## Chart CSV export

Open **Export CSV** beneath either pane. Choose **Visible bars** for that pane's current pan and zoom range, or **All bars** for its entire selected instrument. Exports work offline.

**OHLCV bars for reimport** writes the six columns accepted by the terminal importer. Timestamps use UTC Unix seconds, and signed prices and volume retain their original values through six decimal places.

**Bars, provenance and enabled indicators** includes instrument identity, source, interval, usage grant and adjustment policy. Each enabled study adds a column such as `sma_20`, `ema_9`, `rsi_14`, or `atr_14`. Calculations use the instrument's full history through each exported bar, so the visible-range export preserves values calculated before the visible boundary. Cells stay empty while the study has too few closes. A leading apostrophe escapes formula-like provenance text. The research format can be used in analysis tools.

## Recorded range bars

Open **Recorded range bars** for the primary instrument or **Comparison range bars** under the comparison chart. Select a [recorded trade CSV](recorded-tick-bars.md) and set a positive price range with up to six decimal places. The optional observation cutoff includes trades seen at that UTC second. The tool consumes capture sequence in order, including late-reported trades once they are observed.

Each bar closes when a recorded trade makes its high-to-low range reach or exceed the selected size. A gap that overshoots the threshold stays in the bar that it completes. Each captured trade contributes once to volume. The final bar is provisional if its range is still below the threshold. This mode displays the exact prints through a gap. [Range chart variants](https://www.sierrachart.com/index.php?page=doc/ChartSettings.html).

Hover a bar to inspect its target and actual range, completion state, observation time and exact capture sequences. Download the same fields alongside OHLCV. **Save range size for this pane** stores a reusable starting size and includes it in workspace backup. Select the trade file each time you open the tool.

## Recorded volume bars

Open **Recorded volume bars** for the primary instrument or **Comparison volume bars** under the comparison chart. Select a [recorded trade CSV](recorded-tick-bars.md), enter a positive volume target with up to six decimal places and optionally set an inclusive UTC observation cutoff.

A completed bar contains exactly the entered volume. When a trade crosses the boundary, its remaining volume starts the next bar at that trade's price. Each portion keeps the original capture sequence and observation timestamp. A large trade can fill several bars that share a timestamp. The final bar is provisional while its volume is below target. [Constant-volume bar construction](https://www.sierrachart.com/index.php?page=doc/ChartSettings.html).

Hover a bar to inspect its volume, status, date and capture sequences. The CSV also reports the volume contributed by the first and last trades and the number of contributing trades in each bar. One capture sequence can contribute to multiple bars. **Save volume target for this pane** saves the setting in the workspace backup. Select the trade file when you reopen the tool.

## Recorded notional bars

Open **Recorded notional bars** for the primary instrument or **Comparison notional bars** for the comparison instrument. Select a [recorded trade CSV](recorded-tick-bars.md) and enter a positive target in the instrument's quote units with up to six decimal places. The optional UTC cutoff includes trades observed at that second, in capture sequence order.

Each trade contributes its absolute price times its size to the gross notional. The trade that reaches or crosses the target completes the bar and stays whole in that bar. A later trade starts a fresh bar. Any remaining bar below the target is provisional. The calculation preserves each product exactly to twelve decimal places. [Mlfin.py standard bars](https://mlfinpy.readthedocs.io/en/stable/FinancialDataStructure.html#standard-bars)

With NASDAQ:NVDA selected, try the packaged `notional-trades.csv` and a target of 5. The first bar is provisional at 14:00:01 UTC with 2.000003000001 in quote units. It completes at 14:00:02 UTC with 5.000003000001. The chart and CSV include the gross and target amounts, status, observation times, exact capture sequences and OHLCV. **Save notional target for this pane** keeps the target in version 86 backups. Select the trade file whenever you reopen the tool. [Synthetic trades](../crates/core/tests/fixtures/synthetic-notional-trades.csv)

## Recorded trades

The **Recorded tick bars** tool builds an independent chart from captured trades using an observation cutoff and trade count. [Recorded tick bars](recorded-tick-bars.md)

## Recorded time and sales

Open the time-and-sales view to inspect exact recorded prints in capture order. The cutoff follows observation time, and the table retains the separate execution time and reported aggressor. [Recorded time and sales](recorded-tick-bars.md#recorded-time-and-sales)

## True Strength Index and Klinger Oscillator

Choose **True Strength Index** or **Klinger Oscillator** in **Indicators**. Each chart pane saves its own fast, slow and signal periods. The fast period must be shorter than the slow period. Both studies provide their oscillator and signal lines in the analysis CSV.

True Strength Index applies the slow and then fast EMA to both the one-bar close change and its absolute size. The ratio is expressed as a percentage, with guides at −100, 0 and 100. Defaults are fast 13, slow 25 and signal 7. A zero smoothed size leaves the line unavailable. The signal EMA starts after a full window of available line values. [TradingView, True Strength Index](https://www.tradingview.com/support/solutions/43000592290-true-strength-index/)

Klinger Oscillator subtracts the slow volume-force EMA from the fast EMA, using defaults of 34 and 55 and a 13-bar signal. Direction follows changes in high plus low plus close and stays unchanged on a tie. After the first direction is established, each reversal restarts the cumulative range with the previous and current bar ranges. Volume force is signed volume times 100 times `abs(2 × current range / cumulative range − 1)`. A zero cumulative range gives zero force. MarketWeft seeds each EMA with its first full-window average and starts the signal from available oscillator values. [TA-Lib, Klinger Volume Oscillator formula](https://ta-lib.org/functions/kvo.html)

The two studies use workspace backup version 82. Older backups restore the indicators and settings they contain. Analysis exports retain empty cells during warm-up and record valid zeros explicitly.

## Qstick, Williams Accumulation/Distribution and Center of Gravity

Enable these studies independently from **Indicators**. Each pane stores its own settings. The analysis CSV includes the Qstick value, the price accumulation total, and both Center of Gravity lines.

**Qstick** averages close minus open over a full window. The default is 10 bars. A one-bar setting gives the signed body directly. The result uses price units. [TA-Lib, Qstick](https://ta-lib.org/functions/qstick.html)

**Williams Accumulation/Distribution** starts at zero. When the close rises, it adds the close minus the lesser of the low and previous close. When the close falls, it adds the close minus the greater of the high and previous close. Equal closes contribute zero. The price-only version preserves gap contributions and exact cumulative values at wide magnitudes. [TA-Lib, Williams Accumulation/Distribution](https://ta-lib.org/functions/wad.html)

**Center of Gravity** weights each bar midpoint by its position, with position one at the most recent bar. It negates the weighted sum divided by the sum of the midpoints over a full window, with 10 bars by default. A zero sum leaves the line undefined. The signal shows the line from one bar earlier, so it can remain visible while the current line is undefined. [TA-Lib, Center of Gravity Oscillator](https://ta-lib.org/functions/cg.html)

The workspace writes backup version 83 when these settings are present. It still reads prior versions, with signed values and chart periods restored from the available data.
