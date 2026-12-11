# Prioritized implementation backlog

See the [TradingView feature comparison](#tradingview-feature-comparison) for the 90% research-workflow target and the [reference comparison table](docs/references.md) for what's implemented and missing across the full product and project inventory. The [coverage matrix](docs/coverage.md) defines requirements and [verification](docs/verification.md) records release evidence. The long-term budgets of 600 indicators, 150 tools and 35 chart types are tracked separately. A parameter preset adds no new implementation to those counts.

| Priority | Milestone / requirements | Deliverable and exit condition |
| --- | --- | --- |
| Delivered · 0.2.0 | Versioned historical storage and recovery (MW-002, MW-007, MW-017, MW-029) | IndexedDB stores original histories and versioned series descriptors. Browser tests cover migration, read-back, competing tabs, an interrupted write, a denied quota, checksum validation and exact tick and identity comparison after clean-profile restore. [Backup format](docs/workspace-backup.md). |
| Delivered · 0.3.0 | Session-aware historical replay (MW-013, MW-017) | Rust and Wasm apply an explicit session calendar and observation clock. Browser replay exposes the revealed prefix. The verified example spans a DST change, an early close and a missing interval. [Replay contract](docs/historical-replay.md). |
| Delivered · 0.4.0 | Point-in-time stock splits (MW-013, MW-017, MW-029) | Raw and split-adjusted snapshots use announced, effective and observed times. Forward and reverse split ratios preserve source rows. Tests cover a delayed report, a ratio correction, and rewinding across the split. [Action contract](docs/corporate-actions.md). |
| Delivered · 0.5.0 | Point-in-time cash dividends (MW-013, MW-017, MW-029) | Stable IDs, ex and pay cutoffs, late reports and corrections drive gross receivables and signed cash postings by currency. Native and browser tests compare the ledger at successive cutoffs and verify raw and split-adjusted price views. [Dividend contract](docs/cash-dividends.md). |
| Delivered · 0.6.0 | Point-in-time universe membership (MW-017, MW-018) | Reconstruct effective, known membership from revisions and stable listing IDs. Browser and Rust tests verify additions, late removals, delistings, cancellations and reused tickers. [Universe contract](docs/universe-membership.md). |
| Delivered · 0.7.0 | Point-in-time universe screen (MW-018) | Rank the known effective membership by exact close-to-close price return. Verify absent and late closes, revisions, membership changes and deterministic ties. [Screen contract](docs/universe-screen.md). |
| Delivered · 0.8.0 | Point-in-time sector heatmap (MW-018) | Reconcile every tile to the historical screen and verify revised sectors, weight coverage, weighted returns and contributions. [Heatmap contract](docs/sector-heatmap.md). |
| Delivered · 0.9.0 | Statement vintages and valuation (MW-023) | Reproduce annual statements and price multiples at publication and observation boundaries. Verify original and restated filing selection, late older reports, market cap revisions and unavailable ratios. [Financial statement contract](docs/financial-statements.md). |
| Delivered · main | Chart workspace (MW-012, MW-013, MW-014) | Restore linked charts, drawings, selected intervals and chart types, and study parameters from a workspace backup. Verify aggregation and calculations through Rust and Wasm. [Chart workspace verification](docs/verification.md#chart-workspace-milestone). |
| P0 | Native release prerequisites (MW-010, MW-011) | Maintain the GTK compatibility backport until its upstream replacement lands. Collect OS-specific install and upgrade evidence, validate import and sandbox boundaries and ship corresponding notices. Sign and verify an installer on a second machine. |
| P1 | Market data provenance and broader corporate actions (MW-013, MW-017, MW-029) | Extend stock split identities for effective-time revisions and cancellation. Add delisting return data with explicit proceeds and missing-value treatment. Model per-distribution entitlement for trading and portfolio simulation. |
| P1 | Chart workspace extensions (MW-006, MW-012, MW-014) | Add chart data export and expand chart types, tools and studies using behavior-specific fixtures. |
| P1 | Simulation and research (MW-020, MW-021, MW-025) | Implement paper cash and fills with fees, reasoned rejections, idempotent event IDs and kill switch. Backtest against the same event contract. Check prefix invariance, delayed fills and out-of-sample splits. |
| P2 | Strategy language and extension model (MW-015, MW-016, MW-028) | Publish an independent time-series language spec, bounded interpreter and isolated Wasm execution. Test determinism, quotas and schema compatibility across SDKs. Start MCP with read-only research queries. |
| P2 | Fundamental and event-driven research (MW-023, MW-024, MW-026, MW-027) | Add macro releases, option-chain analytics and deduplicated notifications with fixtures per domain. Extend the verified annual filing workflow with quarterly/TTM aggregation and authorized source ingestion. |
| P2 | Order flow and specialized visualization (MW-012, MW-019) | Add authorized trade and depth streams, sequence recovery, trade-side classification and profiles. Benchmark Canvas against WebGL/wgpu with identical traces before adopting another renderer. |
| P3 | Enterprise and authorized live execution (MW-022, MW-028, MW-030) | Introduce a headless Rust service, SQLite/DuckDB persistence, authenticated APIs and audited operations. Add external stores/queues only after load tests justify them. Prove quota enforcement and disaster recovery before a hosted rollout. Require explicit authorization and deterministic pre-trade risk for any live route. |

## TradingView feature comparison

MarketWeft meets **9 of 20 workflows (45%)** on main, up from **4 of 20 (20%)** in the tagged 0.9.1 baseline. The target is **18 of 20 (90%)**. The denominator is a fixed set of research and trading workflows selected for MarketWeft, informed by TradingView's public product documentation. It measures defined tasks with MarketWeft acceptance criteria. TradingView plan limits, its global feed inventory, community and publishing features, and mobile apps are outside this scope. MarketWeft's [release-readiness score](docs/verification.md#091-release-readiness) uses a separate release checklist.

TradingView references include [plan features](https://www.tradingview.com/pricing/), [screeners](https://www.tradingview.com/support/solutions/43000718885-tradingview-screeners-walkthrough/), [calendar](https://www.tradingview.com/support/solutions/43000707391-tradingview-calendar-key-economic-and-corporate-events/), [strategy reports](https://www.tradingview.com/support/solutions/43000764138-tradingview-strategy-report-how-to-start/) and [paper trading](https://www.tradingview.com/support/solutions/43000516466-paper-trading-main-functionality/). MarketWeft evidence and requirement IDs are in the [coverage matrix](docs/coverage.md).

Each row earns one point when the stated workflow is available on main and passes its acceptance test through the terminal. Partial implementations, mock feeds, and design documents earn zero points. Link the verification evidence before marking a row verified. Changes to the benchmark require a documented scope revision and a recalculated baseline.

| # | Reference workflow | MarketWeft main | Acceptance criterion |
| --- | --- | --- | --- |
| 01 | Interactive candlestick chart | Verified · MW-006 | Show imported candles and volume, change the visible range, and inspect an exact OHLCV bar. |
| 02 | Watchlist and saved workspace | Verified · MW-007, MW-008 | Import instruments, switch symbols, and reopen the same watchlist and overlays after reload. |
| 03 | Single-chart bar replay | Verified · MW-013 | Step and rewind one historical series across real session boundaries without exposing later bars. |
| 04 | Sector heatmap | Verified · MW-018 | Group imported equities by as-of sector and reconcile displayed returns, weights and contribution to the screen. |
| 05 | Saved multi-chart layout | Verified · MW-012 | Restore at least two independent chart panes with synchronized UTC crosshairs after a reload. |
| 06 | Drawing tools | Verified · MW-014 | Create, move and restore a trend line, horizontal level and measurement in chart coordinates across zoom and reload. |
| 07 | Custom chart intervals | Verified · MW-013 | Aggregate authorized bars into user-selected minute, hour, day and week intervals with fixtures for gaps, early closes and DST. |
| 08 | Alternate chart types | Verified · MW-012 | Switch to line, area and Heikin Ashi views and verify each against expected points or bars. |
| 09 | Built-in technical studies | Verified · MW-003, MW-004, MW-014 | Add RSI, MACD, ATR, Bollinger Bands and session VWAP, with reusable parameters and Rust/Wasm golden vectors. |
| 10 | Multi-symbol comparison and replay | Partial · single-series replay exists (MW-013, MW-017) | Compare rebased returns from at least two symbols and replay them on one observation clock despite different sessions or missing bars. |
| 11 | Equity screener | Partial · historical return ranking exists (MW-018) | Save and rerun a screen with combined price, return, volume and sector filters and stable results for a fixed cutoff. |
| 12 | Financial statements and valuation | Partial · annual statements and P/E, P/S and P/B exist (MW-023) | Browse annual, quarterly and trailing twelve-month values with filing provenance and restatement-aware calculations. |
| 13 | Economic calendar | Missing · MW-024 | Filter dated events and show forecasts, actuals and revisions only from their observation times. |
| 14 | User-defined chart studies | Missing · MW-015, MW-016 | Write, save and run an independent MarketWeft study on a chart with deterministic outputs and enforced execution limits. |
| 15 | Price and indicator alerts | Missing · MW-027 | Trigger price and indicator crossings while a workspace is active, persist an audit history, and deduplicate notifications after reconnect or replay. |
| 16 | Strategy backtest and report | Missing · MW-020, MW-025 | Run a deterministic strategy and show fills, fees, slippage, equity and drawdown. Verify that an order cannot fill on the bar that generated it. |
| 17 | Paper trading | Missing · MW-021 | Place and cancel simulated market and limit orders on replay or an authorized live stream, with cash and position reconciliation and duplicate-event tests. |
| 18 | Live market quotes and chart updates | Missing · Borsa İstanbul source links exist (MW-029) | From a rights-cleared feed available to MarketWeft users, reconcile the symbol directory against the official BIST equity and index lists, including BIST 30 and BIST 100. In a live session, check advancing source timestamps and chart updates against the authorized reference for active stocks and both indices. Test feed latency, gaps, reconnects, and delayed or stale labels. |
| 19 | Depth and order-flow charts | Missing · MW-019 | Recover an authorized depth stream from a sequence gap and reconcile a footprint and volume profile against its trades. |
| 20 | Live broker trading | Missing · SDK observes accounts only (MW-009, MW-022) | With an authorized broker, submit, cancel and reconcile orders through an isolated execution adapter and verify pre-trade controls. |

### Milestones to 90%

| Milestone | Workflows to complete | Cumulative target |
| --- | --- | --- |
| Chart workspace · delivered | Linked layouts, drawings, interval aggregation, alternate chart types and the core study set (05–09). [Acceptance evidence](docs/verification.md#chart-workspace-milestone) | 9/20 · 45% |
| Historical research | Reuse session and aggregation rules for cross-symbol replay. Extend screens and fundamentals and ship the point-in-time economic calendar (10–13). The calendar can start immediately as the next research milestone. | 13/20 · 65% |
| Studies, alerts and simulation | Ship bounded user studies and auditable alerts. Use a shared execution model for backtesting and paper trading, and keep account observation isolated (14–17). | 17/20 · 85% |
| Live Borsa İstanbul | Start the provider and entitlement work in parallel with chart development. Validate symbol completeness and the live-session acceptance checks before counting the feed (18). | 18/20 · 90% |

The live Borsa İstanbul milestone depends on a provider agreement that covers the intended display, storage and distribution to MarketWeft users. Use fixtures for development and keep live coverage pending until the licensed feed passes acceptance. At 90%, depth and order flow (19) and broker execution (20) remain on the backlog.

## Handoff for the next change

The [0.9.1 release readiness assessment](docs/verification.md#091-release-readiness) records the tagged browser ZIP attestation and desktop workspace upgrades. Publisher signing and acceptance of the signed packages remain open.

The next research milestone records dated macroeconomic calendars and releases. Verify that the known forecast can appear before release, the initial actual appears only at observation, and historical revisions remain reproducible with their lineage.

