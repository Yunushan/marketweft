# Feature options and parity backlog

The long-term target is **100% of the tracked public options** across the [23 reference products and projects](references.md). The December 11, 2026 baseline records 321 comparison rows from TradingView's published plan comparison and detailed product guides, plus the workflows and options in the linked reference inventory. Expand it as additional public options are identified and record the baseline date when changing the denominator. Product internals, unpublished options and changing catalogs cannot be measured from public documentation alone.

**Implemented** means the listed option works in MarketWeft. **Partial** records the supported subset. **Missing** identifies a distinct gap. Count a capability toward the 100% target only after its acceptance behavior is tested. Shared capabilities count once even when several products provide them. For features tied to a particular vendor's code, brand, content or data, implement the equivalent workflow independently and track availability and entitlements explicitly. A broader feature family stays partial while its documented options are incomplete. [Requirements](coverage.md) · [Verification](verification.md) · [Delivery milestones](../ROADMAP.md#milestones-to-90)

## TradingView replay options

Reference behavior is documented in the [Bar Replay guide](https://www.tradingview.com/support/solutions/43000712747-bar-replay-how-and-why-to-test-a-strategy-in-the-past/), [interval controls](https://www.tradingview.com/support/solutions/43000739158-how-to-select-replay-interval-for-the-bar-replay/), and [historical order simulation](https://www.tradingview.com/support/solutions/43000691889-learn-to-trade-on-historical-data/).

| Option | MarketWeft | Current behavior or next acceptance |
| --- | --- | --- |
| Replay one chart | Implemented | Advance a single imported instrument on its session clock. MW-013 |
| Replay linked charts together | Implemented | Two independently configured instruments share the same UTC cutoff. MW-013 |
| Different source intervals during synchronized replay | Implemented | Each series reveals completed bars on its own schedule. MW-013 |
| Independent replay in a larger layout | Partial | Dedicated one- and two-symbol modes. Add per-pane replay mode in larger layouts. MW-012, MW-013 |
| Change the replay interval independently of chart resolution | Missing | Choose replay cadence and chart aggregation independently during an active run. MW-013 |
| Automatically choose common replay resolution | Missing | Derive and expose a valid shared resolution for the selected panes. MW-013 |
| Start from the first available event | Implemented | Start before the first known session event or reset to that boundary. MW-013 |
| Pick a date or time to start | Partial | Seek by observation position with the UTC timestamp displayed. Add direct date/time entry. MW-013 |
| Pick or change the start by clicking a chart bar | Missing | Select a bar visually and restore the corresponding observation cutoff. MW-013 |
| Random starting bar | Missing | Sample only valid replay positions and support reproducible seeds when requested. MW-013 |
| Play and pause | Implemented | Both replay modes advance on a controllable clock. MW-013 |
| Adjustable playback speed | Implemented | Select the rate at which observations are revealed. MW-013 |
| Forward by one step | Implemented | Advance one observation without disclosing the next one. MW-013 |
| Backward step and seek | Implemented | Rewind or scrub; reconstruct the visible price prefix. MW-013 |
| Visible replay time and mode | Implemented | Display the observation clock and session state. MW-013 |
| Save and resume an interrupted replay | Missing | Restore instruments, intervals and the last observed time after reopening. MW-007, MW-013 |
| Return to live data | Missing | Reconnect an authorized live feed and show its freshness. MW-029 |
| Daily and higher-timeframe historical replay | Partial | Replay imported series on dated sessions. Add explicit weekly/monthly availability semantics. MW-013 |
| Minute history replay | Implemented | Use the imported bars and supplied session calendar within the supported limits. MW-013 |
| Second history replay | Partial | The scheduler accepts second-based intervals for imported bars within its event limit. Add coverage and history controls for long second-resolution runs. MW-013 |
| Trade-tick replay | Missing | Reveal ordered individual trades and handle feed gaps. MW-013, MW-019 |
| Replay indicators | Partial | SMA and EMA recalculate from the disclosed single-series prefix. Extend supported study settings to both replay modes. MW-013, MW-014 |
| Drawing tools during replay and carryover on exit | Missing | Use persistent timestamp/price drawings while a replay is active. MW-013, MW-014 |
| Simulated orders on historical prices | Missing | Place, amend and cancel orders against an isolated historical fill model. MW-021 |
| Replay trading history and report | Missing | Reconcile fills, orders, P&L and export to the same simulation ledger. MW-020, MW-021 |
| Real-time quotes and live alerts while replaying | Missing | Keep independent live quotes and rule processing clearly labeled. MW-027, MW-029 |

## TradingView platform options

The plan options below use the [published comparison](https://www.tradingview.com/pricing/) and [screener documentation](https://www.tradingview.com/support/solutions/43000718885-tradingview-screeners-walkthrough/). Subscription counts and marketing tiers are tracked as capability or capacity gaps where they affect the workflow.

| Option | MarketWeft | Current behavior or next acceptance |
| --- | --- | --- |
| Candle, line, area and Heikin Ashi views | Implemented | Render all four modes against fixtures. MW-012 |
| Additional chart styles and intraday price-built bars | Partial | Four tested chart styles. Add remaining bar constructions including Renko and range bars. MW-012 |
| Multiple charts per tab | Partial | Two linked panes. Extend tested layout capacity. MW-012 |
| Multiple named saved layouts | Partial | One catalog-backed layout. Add multiple selectable layouts. MW-007, MW-012 |
| Multiple simultaneous chart data connections | Missing | Verify limits and isolation across authorized streams. MW-029 |
| Intraday charts and custom minute intervals | Implemented | Aggregate authorized source bars on UTC or dated session boundaries. MW-013 |
| Custom hour intervals | Implemented | Aggregate source bars from the session open. MW-013 |
| Custom day intervals | Implemented | Aggregate by dated trading day. MW-013 |
| Custom week intervals | Implemented | Aggregate by Monday-start trading weeks. MW-013 |
| Custom month intervals | Missing | Aggregate by trading month without filling gaps. MW-013 |
| Preset and custom second chart intervals | Missing | Add explicit chart aggregation for seconds. MW-013 |
| Tick-based chart intervals | Missing | Build bars from ordered trade ticks. MW-013, MW-019 |
| Custom price range bars | Missing | Verify threshold crossings against trades. MW-012, MW-019 |
| Spread charts | Missing | Align leg observations and define spread units. MW-013 |
| Chart data export | Missing | Export the displayed series and identify its transformation and rights. MW-012, MW-029 |
| Symbol performance comparison | Partial | Two replay charts report exact rebased returns. Add same-axis comparison and a configurable base time. MW-013 |
| Split-adjusted prices | Implemented | Reconstruct split-adjusted historical views with source-time cutoffs. MW-017 |
| Dividend-adjusted price and total-return views | Partial | Point-in-time cash dividend ledger. Add dividend-adjusted price and total-return series. MW-017 |
| Corporate event markers and related news | Partial | Splits and dividends available in replay workflows. Add interactive chart event markers and authorized news. MW-017, MW-024 |
| Extended-session chart toggle | Partial | Supplied calendar defines the observed sessions. Add explicit regular versus extended session controls. MW-013 |
| Annual statement history | Implemented | View imported annual filing vintages. MW-023 |
| Quarterly statement history | Implemented | View imported discrete-quarter filing vintages. MW-023 |
| Trailing twelve-month results | Implemented | Sum flows over four contiguous known quarters and use the latest closing equity. MW-023 |
| Built-in study library | Partial | SMA, EMA, RSI, MACD, ATR, Bollinger Bands and VWAP. Expand individually tested studies. MW-014 |
| Community study library | Missing | Add a distribution and review workflow for authorized independent studies. MW-015, MW-030 |
| Study applied to another study | Missing | Verify dependency ordering and missing values across studies. MW-014, MW-015 |
| Concurrent studies per chart | Partial | Seven built-in study types. Add multiple instances and verify resource limits. MW-014 |
| Financial metrics overlaid on a chart | Missing | Align statement vintages to chart observation times. MW-023 |
| Named indicator templates | Partial | Saved settings for the current workspace. Add named reusable study sets. MW-014 |
| Trend line drawing | Implemented | Editable timestamp/price anchors persist. MW-014 |
| Horizontal level drawing | Implemented | Editable price level persists. MW-014 |
| Price and time measurement | Implemented | Measure and retain exact timestamp/price endpoints. MW-014 |
| Additional drawings, larger capacity and nested groups | Partial | Three drawing types and a documented saved-workspace limit. Add tool coverage and hierarchical groups. MW-014 |
| Colored or volume-width candles | Partial | Direction-colored candles and separate volume bars. Add variable-width volume candles. MW-012 |
| Study and strategy scripting | Missing | Implement an independent bounded language and editor. MW-015 |
| Runtime calculation limits for user programs | Missing | Enforce deterministic instruction, memory and time budgets. MW-015 |
| Candlestick pattern recognition | Missing | Verify pattern signals without future bars. MW-014, MW-027 |
| Automatic Fibonacci retracement | Missing | Define confirmed pivots and subdivision rules. MW-014 |
| Automatic chart patterns | Missing | Validate pattern detection and confirmation cutoffs. MW-027 |
| Same-pane multi-timeframe studies | Missing | Link higher-timeframe completed values without leaking future bars. MW-013 |
| Volume profile | Missing | Reconcile traded volume by price against an authorized trade feed. MW-019 |
| Time-price opportunity profiles | Missing | Validate session and price bucket counts. MW-019 |
| Volume footprint | Missing | Reconcile per-price bid/ask or classified trade volume. MW-019 |
| Basic backtest report | Missing | Report fills, P&L and drawdown from deterministic simulations. MW-020 |
| Advanced strategy metrics | Missing | Verify exposure, risk and robust out-of-sample diagnostics. MW-025 |
| Export backtest trades to CSV | Missing | Match exported fills and fees to the report. MW-020 |
| Export strategy reports to XLSX | Missing | Preserve report numbers and data types across export. MW-020 |
| Long-history backtests | Missing | Benchmark reproducible performance on large histories. MW-020, MW-025 |
| Intrabar fill resolution | Missing | Replay underlying observations over a higher-timeframe strategy. MW-020 |
| Tick-by-tick strategy simulation | Missing | Verify tick event ordering, timing and fills. MW-019, MW-020 |
| Multiple watchlists | Partial | One persistent watchlist. Add independent lists and list management. MW-007 |
| Large watchlists | Partial | Local instrument list. Verify large-list behavior and capacity. MW-007 |
| Color flags on watchlists and screen results | Missing | Persist symbol tags across views. MW-007, MW-018 |
| Standalone watchlist import and export | Partial | Full workspace backup includes the watchlist. Add list-only import/export. MW-007 |
| Custom watchlist columns and sorting | Missing | Configure and sort by typed values. MW-007, MW-018 |
| Portfolio creation and multiple portfolios | Missing | Keep separate durable ledgers. MW-021, MW-025 |
| Portfolio holdings | Partial | Read open upstream positions through the SDK. Add user-managed holdings and capacity tests. MW-009, MW-025 |
| Transaction history | Missing | Reconcile transactions against cash and holdings. MW-021 |
| Broker account linking for portfolios | Missing | Implement authorized account linking and reconciliation. MW-009, MW-022 |
| Price alerts | Missing | Trigger and deduplicate a threshold crossing. MW-027 |
| Technical alerts | Missing | Evaluate study signals from observable bars. MW-027 |
| Watchlist alerts | Missing | Evaluate lists with stable instrument identity. MW-027 |
| Alert durations and expiry | Missing | Enforce expiration and configurable persistence. MW-027 |
| Webhook notifications | Missing | Deliver with bounded retries and traceable deduplication. MW-027 |
| Multi-condition alerts | Missing | Verify combinations and evaluation time semantics. MW-027 |
| Financial metric alerts | Missing | Evaluate using known filing vintages. MW-023, MW-027 |
| Second-resolution alerts | Missing | Drive alert evaluation from authorized second observations. MW-027, MW-029 |
| AI-generated alerts | Missing | Generate reviewable rules with deterministic execution. MW-027, MW-028 |
| Stock screener | Implemented | Rank and filter imported holdings at a historical cutoff. MW-018 |
| ETF, bond and crypto screeners | Missing | Validate instrument-specific fields and universe rules. MW-018 |
| Separate centralized and decentralized crypto pair screens | Missing | Represent venue and pair semantics and test filters per venue type. MW-018, MW-029 |
| Cross-market and multi-exchange screening | Partial | User-supplied venue-qualified histories. A comparable global corpus needs licensed sources and normalization. MW-001, MW-018, MW-029 |
| Fundamental and technical field inventory | Partial | Filter close, return, volume and sector. Add statement and study-based filters and columns. MW-018, MW-023 |
| Screen chart view | Missing | Show a chart grid of filtered results. MW-018 |
| Screen heatmap view | Partial | Historical sector heatmap shares as-of inputs with the screen. Add filter-sensitive maps and additional asset classes. MW-018 |
| Watchlist as a screen input | Missing | Use a saved watchlist as the research universe. MW-018 |
| AI screener scans | Missing | Translate suggested filters into reviewable rules. MW-018, MW-028 |
| Auto-refresh for screens | Missing | Recalculate when authorized inputs advance. MW-018, MW-029 |
| Screen result export | Missing | Export rows with their cutoffs and source fields. MW-018 |
| Screen timeframe controls | Partial | Select exact baseline and target times. Add predefined multi-timeframe study scans. MW-013, MW-018 |
| User-scripted scans | Missing | Run bounded user studies as scan filters. MW-015, MW-018 |
| Saved screens | Partial | Save and rerun one combined filter set. Add multiple named screens. MW-018 |
| Manual and multiple simultaneous filters | Implemented | Combine minimum/maximum close, return, volume and sector. MW-018 |
| Custom screener columns | Missing | Save user-selected fields and sort order. MW-018 |
| Custom chart grid, time range and study overlays in a screen | Missing | Restore grid preferences across screen runs. MW-012, MW-018 |
| Low-latency streaming quotes | Missing | Verify latency, data age and resynchronization. MW-029 |
| Market data subscriptions and professional entitlements | Missing | Handle authorized subscriptions, per-user rights and expiry. MW-029 |
| Historical bar inventory | Partial | Load up to 100,000 supplied bars per series. Add licensed history coverage and explicit completeness metrics. MW-002, MW-029 |
| Fundamental stock data feed | Partial | Imported annual, quarterly and trailing statements and valuation. Add authorized provider ingestion. MW-023, MW-029 |
| Global economic reference data | Partial | Imported releases and revisions. Add authorized coverage and provider freshness checks. MW-024, MW-029 |
| News flow and source selection | Missing | Ingest authorized timestamped news without revealing later revisions early. MW-024, MW-029 |
| Hotlists and market movers | Partial | As-of price-return rankings. Add live licensed scans and display freshness. MW-018, MW-029 |
| Economic calendar | Implemented | Filter imported releases by range, country and event; inspect forecast, actual and prior revisions. MW-024 |
| Earnings calendar | Missing | Show scheduled and actual reporting events. MW-023, MW-024 |
| Dividend calendar | Partial | Replay dividend events. Add an across-instrument calendar view. MW-017, MW-024 |
| IPO calendar | Missing | Track dated offering announcements and revisions. MW-024 |
| Yield curves | Missing | Compare authorized curve observations across maturities. MW-024 |
| Macro maps | Missing | Group comparable dated indicators by region with clear units. MW-024 |
| Fundamental graphs | Partial | See as-of statements and multiples in a report. Add metric histories and charting. MW-023 |
| Live broker trading | Missing | Verify permissions, pre-trade controls, execution and reconciliation. MW-022 |
| Paper trading | Missing | Submit orders to an isolated simulation ledger. MW-021 |
| Order entry on charts | Missing | Connect verified order tickets and chart actions to the selected trading mode. MW-021, MW-022 |
| Trading from depth of market | Missing | Separate depth display from authorized execution controls. MW-019, MW-022 |
| Private and public trading contests | Missing | Provide contest controls and independently auditable simulated performance. MW-021, MW-030 |
| Saved options strategies | Missing | Define and restore positions and payoff inputs. MW-026 |
| Options volume profiles | Missing | Aggregate authorized options trades by price or strike. MW-019, MW-026 |
| Options expected move | Missing | Document model assumptions and verify inputs and outputs. MW-026 |
| MCP research API | Missing | Expose read-only versioned research operations with limits. MW-028 |
| AI copilot | Missing | Build independently and enforce explicit action permissions. MW-028 |
| Community badges and profile fields | Missing | Add independently designed public profiles and permissions. MW-030 |
| Invite-only and protected study publishing | Missing | Verify access control for independently authored code. MW-015, MW-030 |
| Public ideas, scripts, video and short posts | Missing | Build original publishing and moderation workflows. MW-030 |
| Comments on research and scripts | Missing | Add threaded feedback and moderation. MW-030 |
| Ad-free charting | Implemented | Local terminal displays no ads. |
| Ad-free social workspace | Missing | A social workspace has yet to be built. MW-030 |
| Mobile applications | Partial | Responsive browser terminal. Native Android and iOS apps are open. MW-030 |
| Device sync | Partial | Transfer verified backups explicitly. Add cross-device synchronization. MW-007, MW-030 |
| Native push notifications | Missing | Deliver audited alerts on supported mobile platforms. MW-027, MW-030 |
| Mobile widgets | Missing | Build rights-aware native glanceable watchlists or alerts. MW-029, MW-030 |
| Desktop terminal | Implemented | Tauri wraps the browser terminal on the documented build targets. [Platform evidence](platforms.md) |
| Native multi-monitor support and linked windows | Missing | Persist independent windows and link symbol selection across displays. MW-010, MW-012 |
| Dedicated and priority product support | Missing | Define and verify the support workflow and response levels. MW-030 |


## TradingView chart and drawing options

The individual chart types and drawing workflows below follow the [chart type guide](https://www.tradingview.com/support/solutions/43000703407-chart-types-available-on-tradingview/) and [drawing tools guide](https://www.tradingview.com/support/solutions/43000703396-drawing-tools-available-on-tradingview/). Distinct drawing variants need their own geometry or interaction fixture.

| Option | MarketWeft | Current behavior or next acceptance |
| --- | --- | --- |
| Candlestick | Implemented | Plot open, high, low, close and direction for each time bar. MW-012 |
| Close line | Implemented | Connect closes at observed bar positions. MW-012 |
| Close area | Implemented | Fill the space beneath the close series. MW-012 |
| Heikin Ashi | Implemented | Use the shared core's synthetic open and close. MW-012 |
| Line with markers | Missing | Render visible markers at measured chart points. MW-012 |
| Step line | Missing | Hold each value until its next observation. MW-012 |
| High-low-close area | Missing | Render the three price series and their ranges. MW-012 |
| Baseline area | Missing | Split the series around a user-selected level. MW-012 |
| OHLC bars | Missing | Support open and close markers on a high-low stem. MW-012 |
| High-low bars | Missing | Display endpoints independently of open and close. MW-012 |
| Hollow candle | Missing | Test fill and direction against the documented rule. MW-012 |
| Volume-width candle | Missing | Derive candle width from comparable volume. MW-012 |
| Renko | Missing | Verify threshold-based bricks and reversal handling. MW-012 |
| Line break | Missing | Verify reversals against preceding lines. MW-012 |
| Kagi | Missing | Verify turns, thresholds and line changes. MW-012 |
| Point and figure | Missing | Build box columns and preserve reversal thresholds. MW-012 |
| Range bars | Missing | Close bars at a defined price span. MW-012 |
| Footprint chart | Missing | Render verified price-level trade attribution. MW-019 |
| Time-price opportunity chart | Missing | Reconcile the auction profile to time and price buckets. MW-019 |
| Session volume profile chart | Missing | Reconcile per-session volume by price. MW-019 |
| Trend line and horizontal level | Implemented | Edit and persist price and timestamp anchors. MW-014 |
| Combined price and date measurement | Implemented | Display elapsed seconds and price difference. MW-014 |
| Price-only and date-only measurement modes | Partial | Combined measurement supports both dimensions. Add dedicated tools and display settings. MW-014 |
| Alternate cursors and magnet snapping | Missing | Test configurable snap targets and pointer modes. MW-014 |
| Drawings on indicator panels | Missing | Anchor geometry in each study's units. MW-014 |
| Drawing grouping, locking and visibility | Missing | Persist grouped edits and visibility through reload. MW-014 |
| Rectangle | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Rotated rectangle | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Circle | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Ellipse | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Triangle shape | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Path | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Polyline | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Arc | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Single curve | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Double curve | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Brush | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Highlighter | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Arrow | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Arrow marker | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Directional arrow mark | Missing | Verify geometric annotation geometry and persistence. MW-014 |
| Ray | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Extended line | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Horizontal ray | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Vertical line | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Cross line | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Parallel channel | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Regression trend | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Flat top or bottom channel | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Disjoint channel | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Standard pitchfork | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Inside pitchfork | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Schiff pitchfork | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Modified Schiff pitchfork | Missing | Verify technical drawing anchors and persistence. MW-014 |
| Fibonacci retracement | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Trend-based Fibonacci extension | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Fibonacci channel | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Fibonacci time zones | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Fibonacci resistance fan | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Trend-based Fibonacci time | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Fibonacci circles | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Fibonacci spiral | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Fibonacci arcs | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Fibonacci wedge | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Fibonacci pitchfan | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Gann box | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Fixed Gann square | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Gann square | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| Gann fan | Missing | Verify fibonacci or gann construction and persistence. MW-014 |
| ABCD pattern | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| XABCD pattern | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| Cypher pattern | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| Head and shoulders | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| Triangle pattern | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| Three drives | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| Elliott wave patterns | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| Cyclic lines | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| Time cycles | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| Sine wave | Missing | Verify pattern or cycle annotation and persistence. MW-014 |
| Long position projection | Missing | Verify forecast anchors or volume inputs and persistence. MW-014 |
| Short position projection | Missing | Verify forecast anchors or volume inputs and persistence. MW-014 |
| Price forecast | Missing | Verify forecast anchors or volume inputs and persistence. MW-014 |
| Historical bar pattern projection | Missing | Verify forecast anchors or volume inputs and persistence. MW-014 |
| Ghost feed projection | Missing | Verify forecast anchors or volume inputs and persistence. MW-014 |
| Sector projection | Missing | Verify forecast anchors or volume inputs and persistence. MW-014 |
| Anchored VWAP drawing | Missing | Verify forecast anchors or volume inputs and persistence. MW-014 |
| Fixed-range volume profile | Missing | Verify forecast anchors or volume inputs and persistence. MW-014 |
| Anchored volume profile | Missing | Verify forecast anchors or volume inputs and persistence. MW-014 |
| Chart text | Missing | Verify chart annotation content and anchors and persistence. MW-014 |
| Chart note | Missing | Verify chart annotation content and anchors and persistence. MW-014 |
| Price note | Missing | Verify chart annotation content and anchors and persistence. MW-014 |
| Chart pin | Missing | Verify chart annotation content and anchors and persistence. MW-014 |
| Chart table | Missing | Verify chart annotation content and anchors and persistence. MW-014 |
| Callout | Missing | Verify chart annotation content and anchors and persistence. MW-014 |
| Chart comment | Missing | Verify chart annotation content and anchors and persistence. MW-014 |
| Price label | Missing | Verify chart annotation content and anchors and persistence. MW-014 |
| Signpost | Missing | Verify chart annotation content and anchors and persistence. MW-014 |
| Icons and emoji | Missing | Verify chart annotation content and anchors and persistence. MW-014 |

## Other reference options

Each row covers one option from the named product's [source documentation](references.md). Where the same workflow appears in several products, use one implementation and one acceptance test.

| Reference | Option | MarketWeft | Current behavior or gap |
| --- | --- | --- | --- |
| TrendSpider | Higher-timeframe study on a lower-timeframe chart | Missing | Two differently configured panes are available. Same-pane study projection is open. MW-013 |
| TrendSpider | Higher-timeframe trendlines on a lower-timeframe chart | Missing | Drawings persist per pane and instrument. Add cross-timeframe drawing projection. MW-014 |
| TrendSpider | Timeframe-specific scans | Missing | The existing screen filters imported snapshots. Add multi-timeframe conditions. MW-018 |
| TrendSpider | Timeframe-specific alerts | Missing | Add observable multi-timeframe rule evaluation. MW-027 |
| GoCharting | Footprint columns by price | Missing | Source bar volume exists. Add trade-side classification and footprints. MW-019 |
| GoCharting | Auction or market profile | Missing | Add volume- and time-by-price profiles. MW-019 |
| TakeProfit | Study editor and independent runtime | Missing | Add bounded study authoring. MW-015 |
| TakeProfit | Editable indicator inputs | Implemented | Reusable parameters for supported built-in studies. MW-014 |
| TakeProfit | Plot study outputs | Partial | Built-in outputs plot on charts. User-scripted plots are open. MW-015 |
| TakeProfit | Strategy authoring | Missing | Add simulation-ready programmatic signals. MW-015, MW-020 |
| Webull | Simulated account and virtual cash | Missing | Build an isolated paper ledger. MW-021 |
| Webull | Paper order types and simulated fills | Missing | Verify market and limit simulation first. MW-021 |
| Webull | Paper account performance | Missing | Reconcile positions and P&L. MW-021, MW-025 |
| Investing.com | Calendar range and country filters | Implemented | Browse imported releases by UTC date range and country. MW-024 |
| Investing.com | Economic event search | Implemented | Filter by event name. MW-024 |
| Investing.com | Forecast, actual and previous values | Implemented | Display the selected known revision and its source. MW-024 |
| Investing.com | Live calendar updates and broad provider coverage | Missing | Add authorized ingestion and freshness evidence. MW-024, MW-029 |
| Barchart | Combined technical screening conditions | Partial | Exact price, return and volume criteria exist. Study conditions are open. MW-018 |
| Barchart | Fundamental screener criteria | Missing | Connect valuation and statement fields to the screener at the same cutoff. MW-018, MW-023 |
| Barchart | Save a filtered universe for repeat research | Partial | One saved filter set runs against a supplied universe. Add named sets and result export. MW-018 |
| StockCharts | Technical scan criteria | Partial | Historical rank and numeric filters exist. Add scan expressions and technical conditions. MW-018 |
| StockCharts | Recurring evaluation | Missing | Schedule repeatable rules and preserve observation cutoffs. MW-027 |
| StockCharts | Alert delivery | Missing | Add audited notifications and deduplication. MW-027 |
| Koyfin | Watchlist-level price and historical metric columns | Partial | Saved watchlist and screen close, return and volume columns. User-configurable shared columns are open. MW-007, MW-018 |
| Koyfin | Profit margin comparisons | Missing | Define comparable metric periods and field coverage. MW-023 |
| Koyfin | Historical valuation multiples | Partial | P/E, P/S and P/B at an exact valuation time for one issuer. Add cross-universe multiples and chart history. MW-023 |
| ProRealTime | Trading-system authoring | Missing | Add strategy authoring through an independent interface. MW-015, MW-020 |
| ProRealTime | Simulate on price history | Missing | Add an execution-aware backtester. MW-020 |
| ProRealTime | Activate in paper mode | Missing | Verify the separate simulation account. MW-021 |
| ProRealTime | Activate in automatic live mode | Missing | Verify authorization and pre-trade risk independently. MW-022 |
| Finviz | Color and size equity market map | Implemented | As-of sector map has return color and weight sizing. MW-018 |
| Finviz | Interactive group drilldown | Partial | Expand sector tiles and view listing contributions. Add selectable industry nesting. MW-018 |
| Finviz | Live market-wide performance | Missing | Validate a complete entitled universe and fresh prices. MW-018, MW-029 |
| OpenAlgo | Quotes through a common API | Missing | Add a versioned rights-aware quote API. MW-028, MW-029 |
| OpenAlgo | Balance and position reads | Partial | A separate service supplies read-only observations via the SDK. Expand the provider interface. MW-009 |
| OpenAlgo | Common order routing | Missing | Isolate order submission and cancellation from observation. MW-022 |
| OpenAlgo | Multiple normalized broker adapters | Missing | Verify order and account semantics for each authorized venue. MW-022, MW-028 |
| Tradoor | Crypto depth and order book | Missing | Add sequenced updates and recovery. MW-019 |
| Tradoor | Footprint visualization | Missing | Reconcile attributed trades. MW-019 |
| Tradoor | Time-price opportunity chart | Missing | Validate auction profile reconstruction. MW-019 |
| Tradoor | Custom scripts | Missing | Add an independent interpreter. MW-015 |
| Tradoor | Paper account | Missing | Verify balances and execution in simulation. MW-021 |
| Quant Terminal | Alternate bar constructions | Partial | Heikin Ashi and OHLC aggregation are implemented. Event-based bars are open. MW-012 |
| Quant Terminal | Multiple chart panes | Implemented | Two panes with independent symbols and options. MW-012 |
| Quant Terminal | Custom intervals | Implemented | Custom minute, hour, day and week aggregation. MW-013 |
| Quant Terminal | Replay across symbols | Implemented | Two series disclose bars on one clock. MW-013 |
| Quant Terminal | Order simulation | Missing | Add and reconcile simulated orders. MW-021 |
| Freqtrade | Full strategy backtest | Missing | Implement deterministic strategy signals and fills. MW-020 |
| Freqtrade | Sliced backtest lookahead diagnostic | Partial | Prefix-invariance fixtures cover indicators and replay. A reusable strategy-bias diagnostic is open. MW-020 |
| Hummingbot | Configurable strategy controllers | Missing | Define a shared event model and settings. MW-016 |
| Hummingbot | Separate execution components | Partial | Observation is already isolated. Execution work remains open. MW-009, MW-022 |
| Hummingbot | Swappable live market and venue connectors | Missing | Authorize and verify connector normalization and permissions. MW-022, MW-028, MW-029 |
| Jesse | Historical strategy fills and fees | Missing | Model fills, costs and slippage. MW-020 |
| Jesse | Drawdown and risk report | Missing | Reconcile metrics with the simulation ledger. MW-025 |
| Jesse | Monte Carlo by trade reshuffling | Missing | Check reproducibility with a seed. MW-025 |
| Jesse | Monte Carlo by market path | Missing | Document the scenario model and validate assumptions. MW-025 |
| Kandle | Read chart state through MCP | Missing | Expose a versioned read-only chart context. MW-028 |
| Kandle | Add drawings through MCP | Partial | Manual drawings work. Programmatic management needs explicit authorization. MW-014, MW-028 |
| Kandle | Inspect and configure studies through MCP | Partial | Manual study configuration exists. The research API is open. MW-015, MW-028 |
| Aggr.trade | Normalize and aggregate live trades from multiple venues | Missing | Ingest authorized ordered trades and retain venue identity. MW-019, MW-029 |
| Aggr.trade | Trade flow chart | Missing | Rebuild flow from classified trade events. MW-019 |
| OpenCharts | Self-hosted chart terminal | Implemented | Serve the offline-capable browser assets. MW-008, MW-030 |
| OpenCharts | Editable chart drawings | Implemented | Trend line, horizontal level and measurement are saved and editable. MW-014 |
| OpenCharts | Indicator overlays | Implemented | Multiple built-in overlays in the browser chart. MW-014 |
| TradeOps | Chart-based crypto data | Partial | Chart imported crypto history. A licensed live feed is open. MW-006, MW-029 |
| TradeOps | Simulated trading account | Missing | Add paper balances, orders and fills. MW-021 |
| TradeOps | On-chain analytics | Missing | Track as an upstream roadmap item, then specify rights and query semantics before implementation. MW-029 |
| Opentern | Local charts | Implemented | Local-first chart workspace. MW-006 |
| Opentern | Replayable research | Implemented | Single-series, synchronized comparison, universe, and filing views. MW-013, MW-018, MW-023 |
| Opentern | Script editor | Missing | Add bounded authoring. MW-015 |
| Opentern | Strategy reports | Missing | Add deterministic backtests and report metrics. MW-020 |
| Opentern | Rule-based alerts | Missing | Evaluate and deliver replay-safe alerts. MW-027 |
| Wickline | Desktop research interface | Implemented | A Tauri window runs the local terminal. MW-010 |
| Wickline | JavaScript studies and strategies | Missing | Add a bounded, independent study and strategy runtime. MW-015 |
| Wickline | Integrated desktop backtesting | Missing | Run a verified simulation through the same terminal. MW-020 |
