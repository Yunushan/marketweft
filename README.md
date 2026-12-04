<!-- MarketWeft README · locale=en -->

# MarketWeft

**0.418.0 · 0BSD**

**Documentation languages**

**English** · [简体中文](docs/readme/README.zh-Hans.md) · [हिन्दी](docs/readme/README.hi.md) · [Español](docs/readme/README.es.md) · [العربية الفصحى](docs/readme/README.ar.md) · [Français](docs/readme/README.fr.md) · [বাংলা](docs/readme/README.bn.md)
[Português](docs/readme/README.pt.md) · [Bahasa Indonesia](docs/readme/README.id.md) · [اردو](docs/readme/README.ur.md) · [Русский](docs/readme/README.ru.md) · [Deutsch](docs/readme/README.de.md) · [日本語](docs/readme/README.ja.md) · [Naijá](docs/readme/README.pcm.md)
[العربي المصري](docs/readme/README.arz.md) · [मराठी](docs/readme/README.mr.md) · [Tiếng Việt](docs/readme/README.vi.md) · [తెలుగు](docs/readme/README.te.md) · [Kiswahili](docs/readme/README.sw.md) · [Hausa](docs/readme/README.ha.md) · [Türkçe](docs/readme/README.tr.md)

<!-- section:01 -->
## What MarketWeft does

MarketWeft is a local-first research terminal for analysts, developers and operators who need inspectable historical market data. The browser opens authorized OHLCV files, renders interactive candles and volume, calculates fixed-point SMA and EMA, and saves the watchlist, selected instrument and overlays in IndexedDB. The application works offline after its assets are cached. Its bundled prices and volumes are synthetic and require no provider account.

MarketWeft 0.307.0 serves session relative volume over REST, WebSocket, gRPC and read-only MCP. Universe screening ranks point-in-time members by price return or gross total return, with split and dividend revisions visible at the selected knowledge cutoff. Session-aware replay includes stock splits, cash dividends, membership and delistings. The repository also includes a read-only TypeScript observer for a separate trading-bot service and an experimental Tauri wrapper. Provider feeds, order entry, signed native installers and multi-user hosting remain roadmap work. The Indicators menu now includes Garman–Klass and Rogers–Satchell volatility as percentages per bar. With two-bar periods, the bundled example ends at 13.207976% and 13.417559%. [Garman–Klass · Rogers–Satchell](docs/chart-workspace.md#garmanklass-and-rogerssatchell-volatility) In Recorded footprint, the trade-markout demo shows the quote known at a two-second horizon and reproduces a markout of 1.0000005 per unit. [Recorded trade markouts](docs/recorded-footprint.md#recorded-trade-markouts) The native command and Python SDK return the same trade markouts and original quote evidence as the terminal. [Native and Python markouts](docs/recorded-footprint.md#native-and-python-trade-markouts) Trade markouts return the same pages through REST, WebSocket, gRPC and read-only MCP. [Trade markout service](docs/local-rest-research.md#recorded-trade-markouts) Indicators adds Parkinson, Yang–Zhang, Realized and Bipower Volatility with independent periods and exact analysis CSV. [Rolling log volatility](docs/chart-workspace.md#rolling-log-volatility) Indicators adds FRAMA, SuperSmoother, the Two-Pole High-Pass Filter and the Roofing Filter with independent pane settings and exact analysis CSV. [Adaptive and digital filters](docs/chart-workspace.md#adaptive-and-digital-filters) The drawing tools add editable quadratic and cubic Bézier curves with exact signed price and UTC midpoint readouts. [Bézier curves](docs/chart-workspace.md#bézier-curves) Candle range breakdown shows both wicks, the signed body and total range, with exact CSV and independent history cutoffs. [Candle range breakdown](docs/chart-workspace.md#candle-range-breakdown) Regression Residual, One-Step Forecast Error and Mean Absolute Forecast Error show signed errors, separate warm-ups and exact analysis CSV. [Forecast error studies](docs/chart-workspace.md#regression-residual-and-forecast-errors) The native wrapper uses Tauri 2.13 and upstream GLib 0.22.11 for Linux. [Native dependencies](docs/native-advisories.md#upstream-glib) Gap and body contributions separates the opening gap and signed candle body, with exact prior-close evidence and CSV rewind. [Gap and body contributions](docs/chart-workspace.md#gap-and-body-contributions) Historical replay can scan strict inside and outside bars at their observed closes and export both candles as alert evidence. [Inside and outside bars](docs/candlestick-patterns.md#inside-and-outside-bars) Universe screen counts advancing, declining and unchanged members at each cutoff and shows how many lack an exact close. [Market breadth](docs/universe-screen.md#market-breadth) The native research command and Python SDK return the same market breadth counts and close evidence at each cutoff. [Native and Python breadth](docs/research-universe-screen.md#native-and-python-market-breadth) REST, WebSocket, gRPC and read-only MCP can return market breadth for the whole snapshot alongside each page of ranked listings. [Market breadth transports](docs/local-rest-research.md#market-breadth-in-universe-pages) Market breadth history plots cumulative net advances from exact consecutive closes and preserves uncovered intervals in the CSV. [Market breadth history](docs/universe-screen.md#market-breadth-history) Ichimoku Conversion and Base plots the two trailing high–low midpoints with independent pane periods and exact signed CSV output. [Ichimoku Conversion and Base](docs/chart-workspace.md#ichimoku-conversion-and-base) The native research command and Python SDK reproduce cumulative breadth on the same UTC grid, including missing intervals and genuine zero. [Native and Python breadth history](docs/research-universe-screen.md#native-and-python-cumulative-breadth) REST, WebSocket, gRPC and read-only MCP serve cumulative market breadth in pages and carry the running total across pages. [Cumulative breadth API](docs/local-rest-research.md#cumulative-market-breadth) Ichimoku Cloud draws both leading spans 26 bars ahead and exports each value at the bar where it was calculated. [Ichimoku Cloud](docs/chart-workspace.md#ichimoku-cloud) Ichimoku Lagging Span plots the observed close 26 bars back and exports both the source and display times. [Ichimoku Lagging Span](docs/chart-workspace.md#ichimoku-lagging-span) Fibonacci arcs draw four editable semicircles with exact baseline intersections. [Fibonacci arcs](docs/chart-workspace.md#fibonacci-arcs) The Raff Regression Channel fits closes and sets its width from the furthest observed high or low. [Raff Regression Channel](docs/chart-workspace.md#raff-regression-channel) The Theil–Sen drawing fits exact observed closes and shows the median absolute residual around the line. [Theil–Sen Regression](docs/chart-workspace.md#theilsen-regression) Quadratic Regression Channel fits a curve between observed UTC anchors and shows the largest closing-price residual. [Quadratic Regression Channel](docs/chart-workspace.md#quadratic-regression-channel) · [Regression Mean Error Band](docs/chart-workspace.md#regression-mean-error-band) The Regression Prediction Error Band shows one prediction standard error around the fitted close at each observed index. [Regression Prediction Error Band](docs/chart-workspace.md#regression-prediction-error-band) Parabolic SAR plots directional stops at observed bars and exports exact reversal levels. [Parabolic SAR](docs/chart-workspace.md#parabolic-sar) Close Median Absolute Deviation measures the typical distance from the exact rolling median and preserves zero in the analysis CSV. [Close Median Absolute Deviation](docs/chart-workspace.md#close-median-absolute-deviation) Close Interquartile Range measures the distance between the interpolated first and third quartiles of observed closes. [Close Interquartile Range](docs/chart-workspace.md#close-interquartile-range) · [Regression R² and Residual Standard Deviation](docs/chart-workspace.md#regression-r²-and-residual-standard-deviation) · [Close Direction Runs Z-score](docs/chart-workspace.md#close-direction-runs-z-score) · [Mann–Kendall Trend Z-score](docs/chart-workspace.md#mannkendall-trend-z-score) · [Forecast Oscillator](docs/chart-workspace.md#forecast-oscillator) The native research command and Python and TypeScript SDKs reproduce volume and time-price opportunity profiles at each observation cutoff. [Recorded price profiles](docs/price-profiles.md#research-interfaces) REST, WebSocket, gRPC and read-only MCP return the same profiles in pages, with both full value areas on every page. [Recorded price profile service](docs/local-rest-research.md#recorded-price-profiles) Ulcer Index measures root-mean-square drawdown from rolling closing highs and keeps missing values distinct from zero. [Ulcer Index](docs/chart-workspace.md#ulcer-index) The Return distribution chart groups signed returns between consecutive observed closes and reproduces counts at a UTC cutoff. [Return distribution](docs/chart-workspace.md#return-distribution-chart) [Cumulative return distribution](docs/chart-workspace.md#cumulative-return-distribution-chart) [Return lag scatter](docs/chart-workspace.md#return-lag-scatter-chart) [Return lag correlation](docs/chart-workspace.md#return-lag-correlation-chart) [Drawdown episodes](docs/chart-workspace.md#drawdown-episodes-chart) [Monthly seasonality](docs/chart-workspace.md#monthly-seasonality-chart) [Annual return paths](docs/chart-workspace.md#annual-return-paths-chart) [Normal Q–Q](docs/chart-workspace.md#normal-qq-chart) [CLI · Python](docs/chart-workspace.md#native-and-python-normal-qq) The native research command and Python SDK reproduce the same return bins and pair counts at each UTC cutoff. [Return distribution SDKs](docs/chart-workspace.md#native-and-python-return-distribution) REST, WebSocket, gRPC and read-only MCP return the distribution in pages with full coverage counts on each page. [Return distribution service](docs/local-rest-research.md#return-distribution) Historical replay identifies four long-shadow candlestick patterns at the close and retains the three preceding closes used to classify them. [Long-shadow patterns](docs/candlestick-patterns.md#long-shadow-patterns) The native research command and Python SDK reproduce candlestick scans with original context indexes and observed close times. [Native and Python pattern scans](docs/candlestick-patterns.md#native-and-python-pattern-scans) [REST · WebSocket · gRPC · MCP](docs/local-rest-research.md#candlestick-scans)

[ROADMAP.md](ROADMAP.md) · [docs/coverage.md](docs/coverage.md) · [Session relative volume service](docs/local-rest-research.md#session-relative-volume) · [Session returns by weekday](docs/historical-replay.md#session-returns-by-weekday) · [Total return](docs/historical-replay.md#point-in-time-session-total-returns) · [Net session total returns](docs/historical-replay.md#net-session-total-returns) · [Net benchmark comparison](docs/historical-replay.md#net-benchmark-comparison) · [Net price observation replay](docs/historical-replay.md#net-returns-with-price-observations) · [Universe close withdrawals](docs/universe-screen.md#close-withdrawals) · [Compare withdrawn closes](docs/universe-screen.md#compare-withdrawn-closes) · [Linked return withdrawal evidence](docs/universe-screen.md#linked-return-withdrawal-evidence) · [Compare total-return ranks](docs/universe-screen.md#compare-total-return-ranks) · [Point-in-time valuation screen](docs/financial-statements.md#valuation-screen) · [Sector valuation ranks](docs/financial-statements.md#sector-valuation-ranks) · [Native / Python / MCP](docs/historical-replay.md#native-and-python-session-total-returns) · [Total return API](docs/local-rest-research.md#session-total-returns) · [Benchmark-relative total returns](docs/historical-replay.md#benchmark-relative-session-total-returns) · [Benchmark CLI, Python and MCP](docs/historical-replay.md#headless-benchmark-comparison) · [Benchmark comparison API](docs/local-rest-research.md#benchmark-relative-session-total-returns) · [Price observation replay](docs/historical-replay.md#price-observation-history-for-total-returns) · [CLI · Python · MCP](docs/historical-replay.md#native-price-observation-replay) · [REST · WebSocket · gRPC](docs/local-rest-research.md#observed-price-histories-for-session-total-returns) · [Gross total-return ranking](docs/universe-screen.md#gross-total-return-ranking) · [Net total-return ranking](docs/universe-screen.md#net-total-return-ranking) · [Net return API](docs/local-rest-research.md#universe-net-total-return-ranks) · [Net return MCP](docs/local-mcp-research.md#universe-net-total-return-ranks) · [Native · Python](docs/research-universe-screen.md#native-and-python-gross-total-return-ranking) · [MCP](docs/local-mcp-research.md#universe-gross-total-return-ranks) · [Research service](docs/local-rest-research.md#universe-gross-total-return-ranks) · [Gross total-return sector heatmap](docs/sector-heatmap.md#gross-total-return-sector-heatmap) · [Net total-return sector heatmap](docs/sector-heatmap.md#net-total-return-sector-heatmap) · [Net sector API](docs/local-rest-research.md#net-total-return-sector-heatmaps) · [Net sector MCP](docs/local-mcp-research.md#net-total-return-sector-heatmap) · [Native · Python · MCP](docs/sector-heatmap.md#native-and-python-gross-sector-heatmaps) · [REST · WebSocket · gRPC](docs/local-rest-research.md#gross-total-return-sector-heatmaps) · [Compare gross sector heatmaps](docs/sector-heatmap.md#compare-two-gross-sector-heatmaps) · [Compare net sector heatmaps](docs/sector-heatmap.md#compare-two-net-sector-heatmaps) · [Comparison API](docs/local-rest-research.md#compare-gross-total-return-sector-heatmaps) · [Python](docs/historical-replay.md#native-and-python-session-weekday-returns) · [REST / WebSocket / gRPC](docs/local-rest-research.md#session-returns-by-weekday) · [MCP](docs/local-mcp-research.md#session-returns-by-weekday) · [Equity target research SDKs](docs/portfolio-replay.md#equity-target-research-sdks) · [Valuation-ranked paper replay](docs/cross-sectional-paper.md#valuation-ranked-paper-replay) · [Valuation walk-forward](docs/cross-sectional-walk-forward.md#valuation-walk-forward) · [Total-return ranking history](docs/universe-screen.md#total-return-ranking-history) · [Paper ledger splits](docs/paper-ledger.md#paper-ledger-splits) · [Split-adjusted strategy replay](docs/cross-sectional-paper.md#split-adjusted-strategy-replay) · [Total-return paper strategies](docs/cross-sectional-paper.md#total-return-paper-strategies) · [Strategy cash-in-lieu](docs/cross-sectional-paper.md#strategy-cash-in-lieu) · [Split ratio corrections](docs/cross-sectional-paper.md#strategy-split-ratio-corrections) · [Split cancellations and rescheduling](docs/cross-sectional-paper.md#strategy-split-cancellations-and-rescheduling) · [Split revisions after fills](docs/cross-sectional-paper.md#strategy-split-revisions-after-fills) · [Revisions across later splits](docs/cross-sectional-paper.md#strategy-revisions-across-later-splits) · [Backdated split replacements](docs/cross-sectional-paper.md#strategy-backdated-split-replacements) · [First-time late split reports](docs/cross-sectional-paper.md#strategy-first-time-late-split-reports) · [Delayed fills across splits](docs/cross-sectional-paper.md#strategy-delayed-fills-across-splits) · [Delisting cash after split corrections](docs/cross-sectional-paper.md#strategy-delisting-cash-after-split-corrections) · [Successor deliveries after split revisions](docs/cross-sectional-paper.md#strategy-successor-deliveries-after-split-revisions) · [Capital returns after split revisions](docs/cross-sectional-paper.md#strategy-capital-returns-after-split-revisions) · [Gross rankings with capital returns](docs/universe-screen.md#gross-ranking-history-with-capital-returns) · [Capital-return screening](docs/universe-screen.md#gross-screening-with-capital-returns)

<!-- section:02 -->
## Start with the portable terminal

Open a successful GitHub verification run and download its browser-terminal-attempt-N artifact. Extract the enclosed MarketWeft-browser-0.418.0.zip, keep dist/ beside serve-terminal.mjs and run the following command in that directory. Open http://127.0.0.1:4173/ in a current browser with WebAssembly, Canvas, BigInt and IndexedDB. Node.js 22.12 or later runs the launcher. The portable package needs no npm installation. Wait for Offline ready before disconnecting.

```sh
node serve-terminal.mjs
```

[GitHub Actions](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml) · [docs/platforms.md](docs/platforms.md) · [Windows WebKit](docs/platforms.md#windows-webkit-portable-upgrade) · [Linux native verification](docs/platforms.md#linux-native-verification) · [Ubuntu desktop package](docs/platforms.md#ubuntu-desktop-package) · [Ubuntu upgrade verification](docs/platforms.md#verify-an-ubuntu-package-upgrade) · [Ubuntu package provenance](docs/platforms.md#verify-ubuntu-package-provenance)

<!-- section:03 -->
## Replay the NYSE example

Open Historical replay, choose Start demo, and step through events or use Play and Pause. Previous event rewinds one event. Reset clears the visible prefix. The chart starts empty and reveals each candle at its scheduled interval end. Event time identifies the interval start or session boundary. Observed at shows when the event becomes available. The playback speed controls wall-clock presentation only.

Compare October 31, 2025 at 13:30 UTC (UTC−04:00) with November 3 at 14:30 UTC (UTC−05:00). The omitted November 3 interval starts at 15:00 and is reported missing at 15:30. Thanksgiving closure emits no slots, and November 28 ends at 18:00 UTC after seven 30-minute candles. The demo contains 20 sessions, 253 observed candles and 294 events. Its prices and volumes are synthetic and the calendar uses published NYSE core-hours facts.

For corporate actions, open Historical replay → Start split demo and switch Price basis between Raw and Split-adjusted at the same event. The 2-for-1 action is announced and observed before it takes effect. Both views agree beforehand. At the effective time the last pre-split close changes from 106.50 raw to 53.25 adjusted, with volume doubling. The first post-split bar stays at 53.00. For your own replay, upload a Corporate actions CSV for the selected instrument, confirm raw OHLCV and provide the session calendar. The latest observed ratio applies once effective. Late reports and corrections only change the view from their observation time. The source history remains intact.

```csv
instrument,announced_at,effective_at,observed_at,new_shares,old_shares
DEMO:SPLIT,2025-06-02T14:15:00Z,2025-06-03T14:00:00Z,2025-06-02T14:20:00Z,2,1
```

Open Historical replay → Start dividend demo to follow 100 entitled shares. The ex-date creates a USD 25.00 receivable. A revised amount raises it to USD 30.00 and the revised pay date moves the credit. A late EUR report credits EUR 10.00 at observation, and a post-payment correction leaves USD 28.00. Rewind to inspect earlier balances. To use your data, upload Cash dividends CSV and enter Entitled shares per distribution. Keep the same distribution ID across revisions. The ledger keeps currencies separate, preserves earlier postings and leaves source prices intact.

```csv
instrument,dividend_id,announced_at,ex_at,pay_at,observed_at,currency,amount_per_share
DEMO:DIVIDEND,ALPHA,2025-06-02T14:03:00Z,2025-06-03T14:00:00Z,2025-06-04T12:00:00Z,2025-06-02T14:05:00Z,USD,0.250000
```

Open Historical replay → Open universe replay → Start universe demo. At 14:05 UTC only ALFA is a member, and at 14:10 BETA joins. ALFA’s 14:20 removal becomes visible at 14:25. BETA’s 14:30 delisting becomes visible at 14:35. Step back to recover earlier membership or run an as-of query with independent Effective time and Known time cutoffs. Upload a Universe membership CSV for your own history. Use stable change IDs for revisions and distinct listing IDs when a ticker is reused.

```csv
universe,change_id,listing_id,instrument,effective_at,observed_at,action
DEMO-BASKET,BETA-JOIN,BETA-001,DEMO:BETA,2025-06-02T14:10:00Z,2025-06-02T14:05:00Z,add
```

In Universe screen choose Load demo prices and keep the 14:00 UTC baseline. At 14:05 ALFA leads at 1%. At 14:10 BETA joins and stays unranked until its close becomes known at 14:12. Query effective 14:10 with known time 14:12, then 14:16, to compare BETA’s 12% and revised 1% return. At effective 14:20 ALFA drops out when its removal is known at 14:25. Upload a Universe prices CSV keyed by listing ID to run the same test with your own exact-time closes. A missing baseline or target leaves a member unranked.

```csv
universe,listing_id,price_at,observed_at,close
DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:12:00Z,56
```

After loading the demo prices, choose Load demo sectors in Sector heatmap. At 14:10 UTC the heatmap covers 60% of known weight. When BETA’s price becomes known at 14:12, coverage rises to 100% and observed contribution rises from 1.2% to 6%. At 14:16 BETA moves from Financials to Technology after the sector revision. Open a tile for rank, contribution and classification timestamps. Upload a Sector and weight CSV for your own reports.

```csv
universe,listing_id,effective_at,observed_at,sector,weight
DEMO-BASKET,BETA-001,2025-06-02T14:05:00Z,2025-06-02T14:16:00Z,Technology,0.4
```

Open Historical replay → Open financial statements → Start financial demo. Choose Original filing for 10× P/E. At the same valuation time, Restatement observed raises P/E to 15× and shows missing common equity. Revised capitalization raises P/E to 20×. Upload an Annual filings CSV and an optional Capitalization CSV to query your own issuer and knowledge cutoff.

```csv
issuer_id,filing_id,fiscal_start,fiscal_end,published_at,observed_at,currency,revenue,common_net_income,common_equity,operating_cash_flow
DEMO-ALFA,ALFA-FY24-A1,2024-01-01,2024-12-31,2025-04-03T14:15:00Z,2025-04-03T14:20:00Z,USD,8000000000,800000000,,-250000000
```

```csv
issuer_id,source_id,valuation_at,observed_at,currency,market_cap
DEMO-ALFA,ALFA-CAP,2025-04-03T14:00:00Z,2025-04-03T14:01:00Z,USD,12000000000
```

Open Historical replay → Open economic calendar → Start calendar demo. Before release, the forecast is 2.5 percent and the actual is unavailable. Actual observed shows 2.7 percent at 14:32 UTC. Revised actual shows 2.8 percent and the two revisions remain traceable in Release evidence. Upload a Macro calendar CSV to use your own dated releases.

```csv
release_id,series_id,reference_date,unit,record_id,kind,published_at,observed_at,scheduled_at,value,supersedes
INFLATION-MAR,DEMO.CPI,2025-03-01,percent,CPI-A0,actual,2025-04-03T14:30:00Z,2025-04-03T14:32:00Z,,2.7,
INFLATION-MAR,DEMO.CPI,2025-03-01,percent,CPI-A1,revision,2025-04-03T14:40:00Z,2025-04-03T14:45:00Z,,2.6,CPI-A0
```

Open Historical replay → Open option chain → Start option demo. The April 100-strike pair starts near 20% IV. Late option quote reveals the 90-strike call at 25% IV, and Corrected spread resolves an unavailable put. Open Implied volatility surface to compare maturities. Load Underlying CSV and Option quotes CSV to use your own dated quotes.

```csv
underlying,currency,quote_at,observed_at,spot,rate,dividend_yield
DEMO:OPT,USD,2025-04-03T13:59:00Z,2025-04-03T13:59:00Z,100,0.03,0.01
```

```csv
contract_id,underlying,currency,side,expiry,strike,quote_at,observed_at,bid,ask
APR-C100,DEMO:OPT,USD,call,2026-04-03T14:00:00Z,100,2025-04-03T14:00:00Z,2025-04-03T14:00:00Z,8.807321,8.847321
```

Open Historical replay → Open replay alerts → Start alert demo. First crossing shows one threshold alert. Correction observed shows the revised sample and its moving-average crossing. Full alert replay shows eight alerts. Save to alert inbox twice to verify eight saved records and zero new ones on the second save. Load Alert rules CSV and Alert observations CSV for your own data.

```csv
rule_id,revision_id,series_id,effective_at,observed_at,kind,direction,operand
LEVEL,R1,DEMO.CLOSE,2025-04-03T14:00:00Z,2025-04-03T14:00:00Z,threshold,either,5
```

```csv
observation_id,series_id,measured_at,observed_at,value
O2,DEMO.CLOSE,2025-04-03T14:02:00Z,2025-04-03T14:02:00Z,6
```

Open Historical replay → Open paper ledger → Start paper demo. Step from a 503 cash reserve through a unique partial fill that leaves 801.6 cash. Final account shows 663.7 cash and 13 realized profit after the later halt. Use Paper events CSV to replay your own simulated orders, fills and controls.

```csv
event_id,observed_at,kind,order_id,instrument,side,shares,price,source_id,price_at
OPEN,2025-04-03T14:00:00Z,submit,BUY,DEMO:AAA,buy,10,50,,
FILL1,2025-04-03T14:02:00Z,fill,BUY,,,4,49,Q1,2025-04-03T14:01:00Z
```

Open Historical replay → Open bar backtest → Start backtest demo. The 14:05 UTC signal places a buy order. The missing interval at 14:06 leaves it unfilled. The 14:07 close provides liquidity for two shares. Final backtest reports equity of 957.8. Use the session and bar CSVs to run the same strategy on local history.

In the bar backtest demo, run Walk-forward validation with the default six training bars and two test bars. The first complete fold appears at 14:09 UTC. Pair 1:2 wins the training search and stays fixed for both test bars, which start with a fresh account.

In the bar backtest demo, run Seeded scenarios with seed 20250403, 256 paths and eight moves per path. Baseline ending equity is 957.8 and median scenario ending equity is 997.6. The same cutoff, input and seed reproduce the risk table.

In the universe demo, load Delisting proceeds for BETA-001 and set both cutoffs to 14:35 UTC to see missing proceeds. At 14:37, ten shares give a 70 USD receivable. At 14:50, the cash ledger first posts 70 USD. Later corrections preserve earlier cutoffs and keep BETA-002 separate.

Open Start split revisions demo and choose Split-adjusted. On June 3 at 14:10 UTC, the revised effective time withdraws the old adjustment. At 14:20 two IDs compound. Canceling SPLIT-A at 14:30 preserves SPLIT-B and leaves the raw candles intact.

Open Start dividend entitlement demo. ALPHA starts with 100 entitled shares and rises to 120 when a late report arrives. BETA uses 40 shares. A later correction to 110 ALPHA shares reverses 3 USD after pay. Rewind to see the earlier balance.

In the universe demo, load Portfolio replay. BETA-001’s 14:10 UTC close appears only at the 14:12 knowledge cutoff. At 14:45 its 70 USD receivable is separate from BETA-002’s 225 EUR share value. At 14:50, USD share value and delisting cash total 284.

Choose Compare charts and select a comparison instrument. Link by UTC highlights the same visible timestamp in both panes. Zoom each pane independently. Workspace backup preserves both instruments, overlays and the link setting.

Choose Draw measurement and select an existing UTC bar and price for each endpoint. Zoom and pan to see the chart reproject the same stored line. The workspace backup keeps its coordinates and the app reports elapsed seconds, price change and percent change.

Open Indicators and set the SMA and EMA periods in bars for each pane. The chart shows the values for the selected UTC bar once enough closes are available. The periods carry across instruments, reloads and workspace backups.

Open Export CSV beneath a chart. Download OHLCV bars for reimport or include provenance and the enabled moving averages for research. Averages remain blank until enough closes are available.

Choose Close line in either pane's chart-type control. The line uses observed closes and keeps the volume chart and enabled indicators. An unobserved UTC bar has no linked crosshair. Workspace backups preserve the selected chart types.

Choose OHLC bars to see the high and low on a vertical stem, the open on the left and the close on the right. Each pane keeps its own chart type, and the linked cursor still follows exact UTC bars.

Open Timeframe in either pane and enter the source and target intervals in seconds. The chart and research CSV show observed source coverage. Workspace backups retain the original series.

Add a session calendar CSV in Timeframe to start each target bucket from the dated session open. The final bucket stops at the listed close, and research CSV records the calendar and source coverage.

Open Recorded tick bars and choose a trade count and observation cutoff. The chart keeps capture order for equal timestamps, identifies incomplete bars, and exports their exact sequence boundaries.

In Portfolio replay, load the dividend income demo or add a portfolio dividends CSV. The query uses holdings before the ex date, settles at the pay date, and applies later revisions at their observation times. Add the reported withholding column to show gross receivables, withholding and net paid separately.

In Universe screen, expand Relative returns after loading prices. Pick two listing IDs and an exact UTC baseline. Use the universe cutoffs to replay missing closes and revisions, then download the complete comparison as CSV.

Open Recorded market depth and load a depth CSV for the selected instrument. Step through observation cutoffs to inspect the bid and ask ladder, a sequence gap, and recovery at the next snapshot. Download all levels as CSV.

Open Recorded footprint and load the selected instrument's trades. Set the execution window and knowledge cutoff to inspect buy, sell and unknown volume by price bin. Download the full footprint and cumulative delta as CSV.

In Recorded footprint, expand Price profiles after running a query. Compare volume by price with the number of time brackets that traded at each price. Set a value-area target and download the full profiles as CSV.

Open Rolling risk beneath Relative returns. Set the UTC interval, window length and volatility scale to inspect each listing’s available returns and the paired sample count. Download the full rolling study as CSV.

In Universe screen, open Correlated portfolio scenarios after loading prices. Set the listing weights, seed and rebalance fee, inspect complete return coverage and path percentiles, and download every path as CSV.

In Universe screen, expand Cross-sectional paper replay and load a liquidity report. Set the first decision and rank settings, then inspect selections, orders, cash and turnover or download the full replay as CSV.

In Cross-sectional paper replay, open Corporate cash reports and load the applicable CSVs. Run the replay to inspect entitlement, payment revisions, restored positions and cash receipts. Download the corporate cash record as CSV.

In Bar backtest, expand Recorded trade execution and load a trade CSV. Set effective and known cutoffs to inspect delayed partial fills, exact capture IDs, cash and equity. Download the complete receipt and mark history as CSV.

Open Cross-sectional walk-forward after running a ranking replay. Compare lookback and listing-count candidates, inspect disjoint test results and incomplete marks, and export the scores and source details as CSV.

Select a chart and open Time-series formulas. Enter an OHLCV expression and an observation cutoff, then inspect exact values and unavailable rows. Export the formula, source, language version and results as CSV.

Open Formula paper backtest after loading a bar history. Set entry and exit expressions and both cutoffs. Compare bar-volume fills with recorded trades, inspect unavailable signals and export the complete receipts as CSV.

Download a strategy package from an accepted formula backtest. Load it in another workspace to restore both formulas, execution mode and exact paper settings, then reproduce the result with matching input data and cutoffs.

[docs/historical-replay.md](docs/historical-replay.md) · [replay-sessions.csv](crates/core/tests/fixtures/nyse-2025-replay-sessions.csv) · [replay-ohlcv.csv](crates/core/tests/fixtures/nyse-2025-replay-ohlcv.csv) · [corporate-actions.md](docs/corporate-actions.md) · [split-actions.csv](crates/core/tests/fixtures/synthetic-split-actions.csv) · [split-sessions.csv](crates/core/tests/fixtures/synthetic-split-sessions.csv) · [split-ohlcv.csv](crates/core/tests/fixtures/synthetic-split-ohlcv.csv) · [cash-dividends.md](docs/cash-dividends.md) · [cash-dividends.csv](crates/core/tests/fixtures/synthetic-cash-dividends.csv) · [universe-membership.md](docs/universe-membership.md) · [universe-membership.csv](crates/core/tests/fixtures/synthetic-universe.csv) · [universe-screen.md](docs/universe-screen.md) · [Rank comparison](docs/universe-screen.md#compare-ranks-at-two-cutoffs) · [universe-prices.csv](crates/core/tests/fixtures/synthetic-universe-prices.csv) · [sector-heatmap.md](docs/sector-heatmap.md) · [Sector heatmap comparison](docs/sector-heatmap.md#compare-heatmaps-at-two-cutoffs) Sector heatmaps count advancing, declining, unchanged and missing closes for each sector and for the full universe at both cutoffs. [Sector breadth](docs/sector-heatmap.md#sector-breadth) The native research command and Python SDK reproduce sector heatmaps and their breadth at independent cutoffs. [Native and Python sector heatmaps](docs/sector-heatmap.md#native-and-python-sector-heatmaps) The local research service serves sector heatmaps through REST, WebSocket and gRPC with full totals on each page. [Local service sector heatmaps](docs/local-rest-research.md#sector-heatmaps) · [Sector heatmaps through MCP](docs/local-mcp-research.md#sector-heatmaps) · [universe-sectors.csv](crates/core/tests/fixtures/synthetic-universe-sectors.csv) · [financial-statements.md](docs/financial-statements.md) · [financial-filings.csv](crates/core/tests/fixtures/synthetic-financial-filings.csv) · [financial-market-caps.csv](crates/core/tests/fixtures/synthetic-financial-market-caps.csv) · [macro-calendar.md](docs/macro-calendar.md) · [macro-calendar.csv](crates/core/tests/fixtures/synthetic-macro-calendar.csv) · [option-chain.md](docs/option-chain.md) · [option-underlying.csv](crates/core/tests/fixtures/synthetic-option-underlying.csv) · [option-quotes.csv](crates/core/tests/fixtures/synthetic-option-quotes.csv) · [replay-alerts.md](docs/replay-alerts.md) · [alert-rules.csv](crates/core/tests/fixtures/synthetic-alert-rules.csv) · [alert-observations.csv](crates/core/tests/fixtures/synthetic-alert-observations.csv) · [paper-ledger.md](docs/paper-ledger.md) · [paper-events.csv](crates/core/tests/fixtures/synthetic-paper-events.csv) · [bar-backtest.md](docs/bar-backtest.md) · [backtest-sessions.csv](crates/core/tests/fixtures/synthetic-backtest-sessions.csv) · [backtest-bars.csv](crates/core/tests/fixtures/synthetic-backtest-bars.csv) · [walk-forward.md](docs/walk-forward.md) · [seeded-scenarios.md](docs/seeded-scenarios.md) · [delisting-proceeds.md](docs/delisting-proceeds.md) · [split-revisions.csv](crates/core/tests/fixtures/synthetic-split-revisions.csv) · [dividend-positions.csv](crates/core/tests/fixtures/synthetic-dividend-positions.csv) · [portfolio-replay.md](docs/portfolio-replay.md) · [portfolio-holdings.csv](crates/core/tests/fixtures/synthetic-portfolio-holdings.csv) · [chart-workspace.md](docs/chart-workspace.md) · [relative-returns.md](docs/relative-returns.md) · [recorded-depth.md](docs/recorded-depth.md) · [recorded-footprint.md](docs/recorded-footprint.md) · [price-profiles.md](docs/price-profiles.md) · [listing-risk.md](docs/listing-risk.md) · [portfolio-scenarios.md](docs/portfolio-scenarios.md) · [cross-sectional-paper.md](docs/cross-sectional-paper.md) · [paper-corporate-cash.md](docs/paper-corporate-cash.md) · [recorded-trade-execution.md](docs/recorded-trade-execution.md) · [cross-sectional-walk-forward.md](docs/cross-sectional-walk-forward.md) · [time-series-language.md](docs/time-series-language.md) · [formula-paper-backtest.md](docs/formula-paper-backtest.md) · [formula-strategy-packages.md](docs/formula-strategy-packages.md) · [formula-walk-forward.md](docs/formula-walk-forward.md) · [Strategy training objectives](docs/formula-walk-forward.md#training-objective) · [formula-functions.md](docs/formula-functions.md) · [TypeScript SDK](packages/research/README.md) · [Python SDK](packages/python-research/README.md) · [MCP](docs/local-mcp-research.md) · [Research screen](docs/research-universe-screen.md) · [Rank comparison APIs](docs/research-universe-screen.md#compare-rank-snapshots) · [Local REST](docs/local-rest-research.md) · [REST rank comparison](docs/local-rest-research.md#compare-universe-ranks) · [Rank comparison stream](docs/local-rest-research.md#stream-rank-comparisons) · [gRPC rank comparison](docs/local-rest-research.md#rank-comparisons-over-grpc) · [WebSocket](docs/local-rest-research.md#websocket-streaming) · [gRPC](docs/local-rest-research.md#grpc-research) · [SQLite audit](docs/local-rest-research.md#sqlite-audit-receipts) · [Audit recovery](docs/local-rest-research.md#audit-backup-and-recovery) · [Concurrency](docs/local-rest-research.md#concurrency-and-retries) · [Managed credentials](docs/local-rest-research.md#managed-research-credentials) · [Localhost TLS](docs/local-rest-research.md#localhost-tls) · [Private research](docs/local-rest-research.md#private-interface-research) · [Research OCI image](docs/local-rest-research.md#research-oci-image) · [Docker Compose](docs/local-rest-research.md#private-docker-compose-deployment) · [Kubernetes](docs/local-rest-research.md#private-kubernetes-deployment) · [Health and metrics](docs/local-rest-research.md#loopback-health-and-metrics) · [Controlled shutdown](docs/local-rest-research.md#controlled-shutdown) · [Fresh-volume recovery](docs/local-rest-research.md#recover-audit-in-a-separate-compose-project) · [Audit snapshot verification](docs/local-rest-research.md#verify-a-portable-audit-snapshot) · [Restore with a SHA-256 digest](docs/local-rest-research.md#restore-with-a-trusted-sha-256-digest) · [Research readiness](docs/local-rest-research.md#research-readiness) · [Source permissions](docs/source-permissions.md) · [Chart export permission](docs/source-permissions.md#chart-csv-export) · [Formula use permission](docs/source-permissions.md#time-series-formulas) · [Formula export permission](docs/source-permissions.md#formula-csv-export) · [Provider history fixture](docs/provider-history-fixture.md) · [Provider CSV verification](docs/provider-history-fixture.md#verify-the-embedded-csv) · [Provider signature verification](docs/provider-history-fixture.md#verify-a-signed-provider-fixture) · [Provider verification records](docs/provider-history-fixture.md#provider-verification-records) · [Provider key registry](docs/provider-history-fixture.md#provider-key-registry) · [Provider key validity windows](docs/provider-history-fixture.md#provider-key-validity-windows) · [Provider revision replay](docs/provider-revisions.md) · [Provider bar withdrawals](docs/provider-revisions.md#withdraw-and-replace-a-bar) · [Provider replay chart](docs/provider-revisions.md#provider-replay-chart) · [Signed provider revisions](docs/provider-revisions.md#load-a-signed-provider-revision-fixture) · [Provider replay CSV](docs/provider-revisions.md#verify-the-source-and-download-the-replay) · [Quarterly financial filings](docs/financial-statements.md#quarterly-filings-and-trailing-twelve-months) · [Trailing valuation multiples](docs/financial-statements.md#choose-a-valuation-basis) · [Native financial snapshots](packages/python-research/README.md#financial-snapshots) · [MCP financial snapshots](docs/local-mcp-research.md#financial-snapshots) · [American exercise pricing](docs/option-chain.md#american-exercise-pricing) · [American implied volatility](docs/option-chain.md#american-implied-volatility) · [Discrete cash dividends](docs/option-chain.md#discrete-cash-dividends) · [Cash-dividend implied volatility](docs/option-chain.md#cash-dividend-implied-volatility) · [Native option snapshots](packages/python-research/README.md#option-chain-snapshots) · [Native American option valuations](packages/python-research/README.md#american-option-valuations) · [TypeScript option research](packages/research/README.md#option-snapshots-and-american-valuations) · [MCP option snapshots](docs/local-mcp-research.md#option-chain-snapshots) · [MCP American option valuations](docs/local-mcp-research.md#american-option-valuations) · [REST option snapshots](docs/local-rest-research.md#option-chain-snapshots) · [REST American option valuations](docs/local-rest-research.md#american-option-valuations) · [Option snapshots over WebSocket](docs/local-rest-research.md#option-snapshots-over-websocket) · [Option snapshots over gRPC](docs/local-rest-research.md#option-snapshots-over-grpc) · [American valuations over gRPC](docs/local-rest-research.md#american-valuations-over-grpc) · [Heikin-Ashi charts](docs/chart-workspace.md#heikin-ashi) · [Renko charts](docs/chart-workspace.md#renko) · [Three Line Break](docs/chart-workspace.md#three-line-break) · [Kagi charts](docs/chart-workspace.md#kagi) · [Point and Figure](docs/chart-workspace.md#point-and-figure) · [Recorded range bars](docs/chart-workspace.md#recorded-range-bars) · [Recorded volume bars](docs/chart-workspace.md#recorded-volume-bars) · [Wilder RSI](docs/chart-workspace.md#wilder-relative-strength-index) · [Wilder ATR](docs/chart-workspace.md#wilder-average-true-range) · [Bollinger Bands](docs/chart-workspace.md#bollinger-bands) · [Bollinger %B and BandWidth](docs/chart-workspace.md#bollinger-b-and-bandwidth) · [Donchian Channels](docs/chart-workspace.md#donchian-channels) · [Keltner Channels](docs/chart-workspace.md#keltner-channels) · [Stochastic Oscillator](docs/chart-workspace.md#stochastic-oscillator) · [Williams %R](docs/chart-workspace.md#williams-r) · [MACD](docs/chart-workspace.md#macd) · [On-Balance Volume and Accumulation/Distribution](docs/chart-workspace.md#cumulative-volume-studies) · [Chaikin studies](docs/chart-workspace.md#chaikin-studies) · [MFI and VWMA](docs/chart-workspace.md#money-flow-index-and-volume-weighted-moving-average) · [Directional Movement System](docs/chart-workspace.md#directional-movement-system) · [CCI and ROC](docs/chart-workspace.md#commodity-channel-index-and-rate-of-change) · [Aroon](docs/chart-workspace.md#aroon-and-aroon-oscillator) · [Price lines and UTC markers](docs/chart-workspace.md#horizontal-price-lines-and-utc-time-markers) · [Horizontal rays and trend lines](docs/chart-workspace.md#horizontal-rays-and-trend-lines) · [Rectangles and parallel channels](docs/chart-workspace.md#rectangles-and-parallel-channels) · [Polylines and Fibonacci retracements](docs/chart-workspace.md#polylines-and-fibonacci-retracements) · [Fibonacci price extensions](docs/chart-workspace.md#fibonacci-price-extensions) · [Fibonacci time zones](docs/chart-workspace.md#fibonacci-time-zones) · [Ellipses and triangles](docs/chart-workspace.md#ellipses-and-triangles) · [Chart notes and directional arrows](docs/chart-workspace.md#chart-notes-and-directional-arrows) · [Price and time ranges](docs/chart-workspace.md#price-and-time-range-highlights) · [Candlestick pattern replay](docs/candlestick-patterns.md) · [Candlestick pattern alerts](docs/replay-alerts.md#candlestick-pattern-alerts) · [Signed webhook delivery](docs/local-webhook-delivery.md) · [Webhook event export](docs/replay-alerts.md#export-a-webhook-event) · [Resume delivery](docs/local-webhook-delivery.md#resume-a-pending-delivery) · [Close area and step line](docs/chart-workspace.md#close-area-and-step-line) · [Baseline chart](docs/chart-workspace.md#baseline-chart) · [Close-change histogram](docs/chart-workspace.md#close-change-histogram) · [Volume-weighted candles](docs/chart-workspace.md#volume-weighted-candles) · [High-low band](docs/chart-workspace.md#high-low-band) · [Rebased percent change](docs/chart-workspace.md#rebased-percent-change) · [Peak-to-trough drawdown](docs/chart-workspace.md#peak-to-trough-drawdown) · [Confirmed close swings](docs/chart-workspace.md#confirmed-close-swings) · [Anchored VWAP](docs/chart-workspace.md#anchored-vwap) · [Pitchfork](docs/chart-workspace.md#pitchfork) · [Risk/reward drawing](docs/chart-workspace.md#riskreward-drawing) · [Regression channel](docs/chart-workspace.md#regression-channel)

<!-- section:04 -->
## Import and replay your own data

Choose Import CSV, enter a venue and symbol, and select UTF-8 OHLCV data you are entitled to store. Supply increasing UTC Unix seconds, UTC dates or UTC timestamps ending in Z. Use at most six decimal places, nonnegative volume, and high and low values that enclose open and close. One invalid row rejects the import. Enter the interval, source, usage grant and adjustment policy under Series details.

For replay, label bars by interval start. Open Historical replay, select the imported instrument, add a calendar CSV and enter the interval in whole seconds (1–86,400). Write exact UTC opens and closes, the offset at open in minutes, and regular or early in each calendar row. The opening anchors the grid. A short final slot ends at the scheduled close. Out-of-session and off-grid bars are rejected. Missing in-session slots advance time and preserve the previous bar and indicators.

The default browser import limit is 1,500,000 bytes and 100,000 bars per file. Deployments can change the limit at build time up to 8 MiB and 100,000 rows. The replay calendar accepts 1 MiB, 10,000 nonoverlapping segments and 200,000 replay events. Browser storage quotas apply separately.

```csv
time,open,high,low,close,volume
2025-11-28T14:30:00Z,10,12,9,11,200.000001
2025-11-28T15:00:00Z,11,13,10,12,150
```

```csv
date,open_utc,close_utc,utc_offset_minutes,kind
2025-11-28,2025-11-28T14:30:00Z,2025-11-28T18:00:00Z,-300,early
```

[apps/terminal/README.md](apps/terminal/README.md) · [crates/core/README.md](crates/core/README.md)

<!-- section:05 -->
## Back up, migrate and recover

Choose Workspace backup → Export workspace to save a versioned JSON bundle with original CSV text, provenance, hidden and visible histories, watchlist order, selection and overlay settings. On the target profile choose Backup file, review the verified counts and use Restore workspace. Restore replaces the destination catalog in one transaction. Export the destination first if it must be retained.

Serve an upgrade on the same scheme, host and port in the same browser profile. Version 0.1.0 workspaces migrate into IndexedDB with a verification readback and preservation of the original storage value. Close tabs still running the older app. Backups contain plaintext. SHA-256 verifies data integrity and callers control storage, access and retention according to the data grant.

[docs/workspace-backup.md](docs/workspace-backup.md) · [SECURITY.md](SECURITY.md)

<!-- section:06 -->
## Architecture and numerical contract

The Rust core validates identity, UTC dates and OHLCV, performs fixed-point calculations in integer millionths, and builds the session event plan. The same code compiles to Wasm for the React terminal. The browser uses Canvas for charts, IndexedDB transactions for committed history, and a service worker for static assets. Workspace revisions detect concurrent writes. Chart and replay state are scoped to the local profile and origin.

SMA uses an exact rolling sum. EMA seeds from the first full window and rounds each step to one millionth, with ties away from zero. Replay shows the indicator prefix of revealed closes across session boundaries and gaps. Scheduled slot end supplies historical availability. Provider arrival, revisions and intrabar times need separate input. Workspace source rows are immutable during replay.

[docs/adr/0002-transactional-history.md](docs/adr/0002-transactional-history.md) · [docs/adr/0003-session-replay.md](docs/adr/0003-session-replay.md)

<!-- section:07 -->
## Deployment and operating scope

Serve dist/ on HTTPS with current browser APIs or use the loopback launcher. Preserve an origin to preserve its local workspace. A different port, profile or private window opens a different storage context. For native evaluation, build the terminal first, install the Tauri system prerequisites, then run the desktop command. Hosted CI builds Windows Server 2022, macOS 15 and Ubuntu 24.04 and smokes the Linux window. Mobile, ARM and BSD support is tracked by target. Use desktop Chromium when reproducing the acceptance suite.

The current operating model is one local user per profile. Keep imported data and backups on approved devices. Hostnames, authentication, tenancy, monitoring, retention and recovery objectives belong in a separately validated deployment design. The supplied browser ZIP includes license notices and a runtime CycloneDX SBOM. The release-tag workflow includes artifact attestation.

```sh
npm ci
npm run build
cargo run --locked --manifest-path apps/desktop/Cargo.toml
```

[docs/platforms.md](docs/platforms.md) · [Tauri](https://v2.tauri.app/start/prerequisites/) · [CycloneDX](docs/dependencies.cdx.json)

<!-- section:08 -->
## Observe an external service

The independent TradingBotObserverV1 SDK can read runtime, status, account and portfolio from a separately configured trading-bot service. Use a trusted service origin, HTTPS outside loopback, and inject an authorized token via trusted process configuration. Interpret each observation using its own timestamp. An empty account snapshot or healthy service status conveys no additional data about balances or positions. Broker credentials, order control and execution remain with the independently operated upstream service.

```js
import { TradingBotObserverV1 } from "@marketweft/trading-bot";

const observer = new TradingBotObserverV1({
  baseUrl: process.env.TRADING_BOT_URL ?? "http://127.0.0.1:8000",
  token: process.env.TRADING_BOT_TOKEN,
});
const snapshot = await observer.account();
console.log(snapshot.observedAt, snapshot.totalBalance, snapshot.currency);
```

[docs/trading-bot.md](docs/trading-bot.md) · [trading-bot](https://github.com/Yunushan/trading-bot)

<!-- section:09 -->
## Build and verify from source

Use npm with Node.js 22.12 or later, Rustup with the toolchain pinned in rust-toolchain.toml, and Python 3.11 or later for packaging and license checks. Run from the repository root. Development uses the Vite URL printed by npm run dev, usually port 5173. Production uses the built assets served at port 4173. Install the locked Chromium build before running browser acceptance.

The verification suite covers native Rust, the compiled Wasm bridge, browser and SDK flows, loopback serving, dependency licensing, SBOM and advisories. Replay checks both averages against their batch prefixes after every event, including the DST transition, missing interval and early close. CI uploads the tested ZIP, waits for its exact artifact ID and verifies the downloaded bytes. Only matching release tags trigger attestation.

```sh
git clone https://github.com/Yunushan/marketweft.git
cd marketweft
npm ci
npm run dev
```

```sh
node scripts/build-wasm.mjs
npm run build
node scripts/serve-terminal.mjs
```

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace --locked
node --experimental-strip-types --test scripts/core-wasm.test.mjs
node --test scripts/serve-terminal.test.mjs
npx --no-install playwright install chromium
npm test
cargo fetch --locked --manifest-path apps/desktop/Cargo.toml
python -B scripts/test_supply_chain.py
python -B scripts/supply_chain.py --check
python -B scripts/check_readmes.py
npm audit --audit-level=high
python -B scripts/advisories.py
python -B scripts/package_browser.py
```

[verify.yml](.github/workflows/verify.yml) · [docs/native-advisories.md](docs/native-advisories.md)

<!-- section:10 -->
## Troubleshoot and reproduce

If localhost is busy, pass --port 4174 to the launcher. That port starts a different browser workspace, so use export and restore to move data between origins. If offline startup fails, first reopen the production build online and wait for Offline ready. If an import or replay is rejected, check the row named in the error, confirm interval-start timestamps and use the exact session calendar for the source venue and dates.

Preserve the source CSV and calendar, interval, MarketWeft Git revision, browser version and event timestamp for replay evidence. Report UI or build issues with an appropriate synthetic case and the first failing command or step. The verification record captures platform-specific evidence and the roadmap lists the next acceptance targets.

[docs/verification.md](docs/verification.md) · [ROADMAP.md](ROADMAP.md)

<!-- section:11 -->
## Repository, contributions and license

The Rust engine and fixtures live in crates/core, the browser and its tests in apps/terminal, the native host in apps/desktop, and the observation SDK in packages/trading-bot. Build, policy and packaging commands live in scripts. Keep changes small and backed by tests. Preserve source data rights and third-party notices, regenerate the locked inventory after dependency changes and report vulnerabilities privately.

MarketWeft’s original code uses the 0BSD license. Dependencies retain their own licenses. The README is published in the most widely spoken languages by total first- and second-language speakers from the 2026 Ethnologue ranking, with both languages shown at the rounded twentieth-place tie. The translations cover this entire README. Linked technical manuals and the application interface may use English.

[CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES) · [0BSD](LICENSE) · [Ethnologue 2026](https://www.ethnologue.com/insights/ethnologue200/) · [Ethnologue 2026 · L1 + L2](https://en.wikipedia.org/w/index.php?title=List_of_languages_by_total_number_of_speakers&oldid=1385320542#Ethnologue_(2026))
