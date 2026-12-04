# MarketWeft verification

## 0.418.0 · Gross capital-return screening

- Native Rust and TypeScript reconstruct the screen before and after a capital-return report. The native fixture also checks a missing close, an added and a removed member, a foreign-currency distribution and an explicit zero revision.
- The offline terminal checks the ranking at the report boundary, exports the dated capital-return evidence and reproduces the earlier CSV byte for byte after rewind.

## 0.417.0 · Windows WebKit portable upgrade

- The Windows x64 workflow extracts the release ZIP and uses its bundled launcher. The fixture retries the service-worker update request while the replacement is online, then verifies that it installed and is waiting.
- With both launchers stopped, the original tab loads its own replay chunk. A fresh tab in the same profile loads the replacement entry and replay chunk, keeps the imported quote at 14.00 and sees only the replacement cache.

## 0.416.0 · Gross capital-return ranking

- Rust verifies a missing close, stable decision prefixes, a same-time split, distinct earnings and capital-return reports, membership addition and removal, foreign-currency exclusion and an explicit zero revision. The strategy test checks that the new signal produces an accepted fill on subsequent raw liquidity.
- The TypeScript SDK and offline Chromium verify the report time, rankings and selection evidence, including byte-identical ranking history CSV rewind. The portable archive includes the full fixture set.

## 0.415.0 · Split-aware strategy capital returns

- Rust verifies the split-price and total-return paths across ex-time, receivable, payment, a late split and its withdrawal, a currency revision and explicit zero. A split and fill at the exact ex-time exercise the claim and receipt evidence.
- The TypeScript SDK and offline Chromium verify original payments, split adjustments, separate USD and EUR movements and byte-identical CSV rewind. The portable archive includes the dated capital-return fixture.

## 0.414.0 · Total-return strategy successor deliveries

- Native replay checks successor terms becoming known, a previously delivered rational quantity, a split and its withdrawal while retired, a later successor ratio revision and delisting cancellation. It verifies marks and receipt provenance at each cutoff.
- The TypeScript SDK and offline Chromium verify preserved earlier deliveries, an incremental share adjustment and the exact reversal. The browser reproduces the earlier journal CSV byte for byte after rewind. The portable archive includes the source fixture.

## 0.413.0 · Total-return strategy delisting cash

- Native replay verifies payment for the original retired shares, recalculation on a late split, withdrawal of the split while retired, and reversal of proceeds when the delisting is canceled.
- The TypeScript SDK and offline Chromium verify the original receipt prefix, the paid-claim change, later terms, restored share basis and exact cutoff rewind. The browser bundle includes both dated source fixtures.

## 0.412.0 · Delayed strategy fills across splits

- Native replay checks out-of-order observations across a moved split, a fill priced exactly at a late split, and a previously paid dividend whose ex-date falls between execution and observation. It verifies original receipts, recalculated basis and cash, cancellation, and cutoff rewind.
- TypeScript and offline Chromium replay the delayed liquidity fixture, including revised whole-share and fractional basis, cash-in-lieu reversals and replay at the earlier cutoff. The portable archive includes the delayed liquidity fixture.

## 0.411.0 · First-time late strategy split reports

- Native replay verifies insertion of a previously unknown split before accepted buys and a sale, including a fill exactly at the effective time. It checks adjusted whole-share and fractional basis through a later split, reversal and restoration of the paid claim, and the dividend adjustment. Boundary ambiguity and insufficient historical shares stay explicit.
- The TypeScript SDK and offline Chromium verify the late receipt, preserved decisions and fills, exact cash and equity and byte-identical rewind. The portable archive includes the two source fixtures.

## 0.410.0 · Strategy backdated split replacements

- Native replay verifies an atomic move when a standalone withdrawal would leave an accepted sale uncovered. It also verifies moving an effective time across a sale, updated basis and dividends, cash-in-lieu reversal, and rejection of delayed fills with observations on the other side of the new boundary.
- The TypeScript SDK and offline Chromium verify the one replacement receipt, the revised effective time, original execution receipt, exact cash and equity, and byte-identical CSV rewind. The portable archive includes the source fixture.

## 0.409.0 · Strategy revisions across later splits

- Native replay verifies earlier ratio changes and cancellations through a later reverse split, independent report and posting observations, an unchanged fill prefix, and amended dividend and cash-in-lieu postings. The ledger fixtures cover two paid fractions sharing an amendment receipt, simultaneous source revisions and retention of an unchanged settlement.
- The TypeScript SDK and offline Chromium verify the revised fraction and basis, both active split rows and an exact cash-in-lieu rewind. The portable archive includes the split-chain fixture and its settlement inputs.

## 0.408.0 · Strategy split revisions after fills

- Native replay verifies unchanged accepted buys, sales, fees and original receipts, exact basis and realized amendments, and a cash-in-lieu reversal after trades. The strategy rejects a revised position that cannot cover a recorded sale.
- The native strategy and TypeScript SDK verify successive revisions and cancellation, original dividend evidence, adjusted gross and withheld amounts, and late terms. Offline Chromium verifies the resulting position and cash, the realized adjustment in the paper CSV and byte-identical rewind. The portable archive includes the source fixture.

## 0.407.0 · Strategy split cancellations and rescheduling

- Native replay verifies withdrawal of a paid split, restoration of shares and basis, working-order release, backdating with eligible and conflicting fills, and dividend entitlement during the gap between postings. A later withdrawal preserves the original session-boundary validation.
- The TypeScript SDK checks separate observation and effective cutoffs, the old payment reversal, a rescheduled payment, cancellation and reinstatement. Offline Chromium verifies the withdrawal receipt, restored position and byte-identical rewind. The portable archive carries both source CSVs.

## 0.406.0 · Point-in-time strategy split ratio corrections

- Native strategy replay verifies revised whole shares, original cost basis, release of working-order reserves and the exact reversal and replacement of a settled cash-in-lieu amount. A correction observed before a decision changes that decision's ranking while preserving earlier decisions. A correction after an accepted fill reports a reconciliation error.
- The TypeScript SDK running the rebuilt Wasm verifies the posted ratio, receipt and exact cash movements across both corrections. Offline Chromium uploads the same split revision fixture and reproduces the earlier movement CSV byte for byte on rewind.

## 0.398.0 · Point-in-time sector valuation ranks

- Native and WebAssembly match across 96 annual and trailing sector valuation requests. The fixtures cover late capitalization, reclassification, membership removal, ticker reuse and exact ties. A separate fixture verifies one-round medians where averaging displayed multiples would give a different value.
- Offline terminal and portable archive checks reproduce sector rank exports byte for byte on rewind. The browser keeps valuation evidence visible when source rights disable downloads.
- Scoped REST, resumed WebSocket and typed gRPC preserve the same listings and full sector aggregates at each offset. REST and read-only MCP match across 132 sector valuation pages.

## 0.397.0 · Point-in-time universe valuation screen

- Native and WebAssembly responses match across 96 requests spanning annual and trailing P/E, P/S and P/B. The fixtures verify late issuer links and capitalization, restatements, membership changes, missing denominators and stable listing identity. A separate fixture verifies distinct exact ranks for two ratios that display the same rounded multiple.
- Offline terminal and portable archive checks reproduce the valuation CSV byte for byte on rewind. The terminal continues to show evidence when the source grant disables downloads.
- Scoped REST, resumed WebSocket and typed gRPC return identical rank and filing evidence. REST and read-only MCP match across 132 valuation pages.

## 0.396.0 · Compare point-in-time total-return ranks

- Native and WebAssembly comparison rows match across 44 gross and net requests. The fixtures cover additions, removals, delistings, ticker reuse, empty selections, close withdrawals, replacement and unknown withholding. Reversed cutoffs reverse signed movements.
- The terminal and portable archive restore the earlier comparison CSV byte for byte on rewind. The offline terminal keeps evidence visible when the source grant disables downloads.
- Scoped REST, resumed WebSocket and typed gRPC agree on exact rows and offsets. REST and read-only MCP return identical evidence across 88 comparison pages.

## 0.395.0 · Linked close withdrawal evidence

- Native and WebAssembly ranking rows match across 30 gross and net requests. The fixtures cover missing closes without reports, baseline and target priority, an interior withdrawal, its replacement, known membership changes and rewind.
- Offline browser tests verify the withdrawal timestamp even when the listing loses its rank. Rewinding restores the earlier net rank, net heatmap and net sector comparison CSVs byte for byte. TypeScript verifies the timestamp on the affected side of both sector comparisons. The Python SDK preserves it, and scoped REST, resumed WebSocket, typed gRPC and read-only MCP preserve it across ranking pages.

## 0.394.0 · Compare withdrawn closes

- Native and WebAssembly rank comparisons match across 18 cutoff pairs, including reversed cutoffs, replacements and reused ticker identity. The portable browser restores both sides' evidence CSV byte for byte on rewind.
- Scoped REST, resumed WebSocket and typed gRPC preserve the withdrawal time on the affected side. REST and read-only MCP match across 17 comparison pages. Legacy reports retain their existing fields.

## 0.393.0 · Universe close withdrawals

- The offline screen verifies rank order before a withdrawal, while BETA-001 stays unranked, after the replacement, and after a known removal. Rewind restores the earlier close and rank. Gross and net linked ranks treat a withdrawn interior close as a gap until replacement.
- Native and WebAssembly screen evidence agree across 16 cutoff requests. The Python SDK, read-only MCP, scoped REST, resumed WebSocket and typed gRPC preserve optional withdrawal timestamps and the same breadth counts.

## 0.392.0 · Net returns with price observations

- Native and WebAssembly rows match across 20 requests with single, paired, and mixed price histories. Tests distinguish absent closes, corrections, withdrawals and missing withholding at the same cutoff.
- The standalone browser archive restores net observation CSV bytes on rewind. Python, read-only MCP, scoped REST, resumed WebSocket and typed gRPC verify the price and withholding evidence across pages.

## 0.391.0 · Net benchmark comparison

- Native and WebAssembly paired rows match across 17 requests. The fixture preserves independent withholding gaps, exact zero active return, signed changes, and missing closes without rewriting earlier cutoff evidence.
- The offline terminal restores the same benchmark CSV byte for byte on rewind. The Python SDK, read-only MCP, scoped REST, resumed WebSocket and typed gRPC verify the same cutoff and page evidence.

## 0.390.0 · Point-in-time net session total returns

- Native and WebAssembly rows match across 15 requests. The fixtures cover the shortened close, missing, zero, full and revised withholding, foreign-currency cash, and a missing close that interrupts the linked index.
- Offline replay restores the earlier missing-withholding CSV byte for byte after a later report restores the index. Scoped REST, resumed WebSocket, typed gRPC, the Python SDK and read-only MCP reproduce the cutoff and paging evidence.

## 0.389.0 · Compare net sector cutoffs

- Native and WebAssembly comparison bodies match byte for byte across 15 cutoff pairs. REST, resumed WebSocket, typed gRPC and read-only MCP verify preserved ranks and sector totals, reversed cutoffs and pagination through an empty side.
- The offline terminal verifies separate close and withholding gaps, stable listing IDs across ticker reuse, a +0.64 percentage-point contribution change after revised withholding and exact CSV rewind. Export requires redistribution permission for all selected reports.

## 0.388.0 · Net sector research transports

- Scoped REST, resumed WebSocket and typed gRPC agree on the net rank, separate close and withholding gaps, and full aggregates when a sector spans pages. The fixture verifies exact zero contribution, membership changes, screen authorization and cutoff rewind.
- Read-only MCP agrees with the running service and browser WebAssembly across 16 cutoff queries and 26 net pages. The legacy gross sector route and gross MCP tool reproduce the same original ranking.

## 0.387.0 · Point-in-time net sector attribution

- Native and WebAssembly heatmap bodies match byte for byte across sixteen cutoff queries. Rust and the SDKs verify known versus covered weight, late closes and withheld amounts, the sector move, removals and delisting.
- Offline terminal replay verifies separate gap evidence, 6.24% contribution at the first withholding report and 1.84% weighted Technology return after revision. The CSV requires redistribution permission and rewinds byte for byte.

## 0.386.0 · Net total-return research transports

- Scoped REST, resumable WebSocket and typed gRPC agree across fourteen historical queries. The fixture verifies exact net ranks, missing withholding and close evidence, membership changes, screen authorization and byte-identical REST rewind.
- Read-only MCP agrees with the running REST service across twenty-five net pages, including the repeated cutoff. The gross ranking keeps its existing row format and returns 13% where the net rank is unavailable at the original cutoff.

## 0.385.0 · Point-in-time net universe ranks

- Native and Wasm return byte-identical net rank rows across fifteen cutoffs. Rust verifies missing, zero and full withholding, foreign-currency terms, cancellation, late and missing prices, removals, delisting and a reused ticker. The Python and TypeScript SDKs verify exact index and return evidence.
- The offline terminal verifies a 12.6% net return after the first withholding report, a tie after explicit zero withholding and second rank at 1.6% after a revision. Separate gross and net CSVs require the source redistribution grant. Rewind reproduces the original net CSV bytes.

## 0.384.0 · Gross sector comparisons over the research service and MCP

- REST, resumable WebSocket and typed gRPC match the original page on each side. Tests cover a sector split across pages, empty and unequal legs, reverse cutoffs, revisions, delisting and screen authorization.
- The official MCP client matches Wasm at twelve paired cutoff queries and twenty pages. The installed wheel and actual REST service verify the same evidence, exact decimal strings and complete snapshot totals through rewind.

## 0.383.0 · Compare gross sector heatmaps

- Rust and Wasm return identical ranked snapshot evidence across twelve paired cutoff queries. The native tests verify the versioned framing and independent observations. The installed TypeScript and Python packages reproduce each single snapshot and the reversed comparison.
- Offline Chromium verifies missing and late closes, revised classifications and dividends, an absent member and a reused ticker. The before and after contributions are 6.4% and 2.8%. Rewind reproduces the exact evidence CSV, and analysis-only sector reports disable the download.

## 0.382.0 · Gross total-return sector heatmaps over the research service

- REST, WebSocket and typed gRPC agree at eleven pairs of effective and knowledge cutoffs and on resumed pages. The fixture verifies a late close, revised classification and dividend, missing intermediate close, membership removal, delisting, reused listing identity and rewind.
- A sector split across pages repeats its complete contribution and breadth. The tests distinguish zero from unavailable values and preserve signed decimal strings beyond the signed 64-bit range. They also verify bearer scope, cutoff and pagination bounds, invalid fields and optional corporate reports.

## 0.381.0 · Native, Python and MCP gross sector heatmap

- The Rust CLI and installed Python wheel verify exact heatmap contribution, sector coverage and unrounded index evidence at the same cutoffs. Tests reject invalid byte framing, future classification timestamps and inconsistent aggregates.
- The official read-only MCP client matches Wasm field for field across 11 cutoff queries and 17 pages. The fixture includes two pages for one sector, late and missing closes, revised classifications and dividends, delisting, reused listing identity and deterministic rewind.

## 0.380.0 · Gross total-return sector heatmap

- Rust, Wasm and TypeScript verify exact sector weights, contributions, full linked rank evidence, revisions, missing and zero weight, and delisting. Rust verifies midpoint rounding after aggregation and wide index sums.
- Offline Chromium verifies classification and dividend revisions, a higher contribution after a late close, striped missing returns, reopen, replay rewind and preservation of the current map after an invalid file.

## 0.379.0 · Gross total-return universe ranks over the research service

- The point-in-time fixture verifies the addition, a missing and then observed target close, the split and dividend contribution, a corrected tie, a revised dividend and byte-identical REST rewind. After the late removal it detects a missing intermediate close and then the delisting and reused ticker.
- REST, WebSocket and unary gRPC match all pages at ten cutoff combinations and resume at the same offset. The tests also verify scope separation, invalid inputs, missing rank and window fields, empty pages, and exact index and percentage strings beyond the signed 64-bit range.

## 0.378.0 · Native, Python and MCP gross total-return ranks

- The Rust binary and installed Python wheel reproduce the original and revised return percentages, close timestamps, action counts, linked index and rank order. Tests reject inconsistent byte framing and altered evidence and retain available endpoints when an intermediate close is missing.
- The read-only MCP tool returns bounded pages with the same UTC cutoff pair and baseline, signed decimal strings, membership change IDs and missing-close or currency status. Tests rewind to the original page and reject unsupported input and pagination fields. The official MCP client matches the rebuilt Wasm SDK row for row across 11 cutoff queries.

## 0.377.0 · Point-in-time universe gross total-return ranks

- Rust, Wasm and TypeScript verify independent cutoffs, late and corrected closes, a two-for-one split and a revised gross dividend. They distinguish a missing target close, a missing intermediate close and a missing baseline under a reused ticker.
- Offline Chromium verifies the original 13% rank, a corrected tie at 2%, the revised 4% rank, membership removal, delisting and byte-identical CSV rewind. Separate browser checks verify authorized CSV import, redistribution controls and preservation of the prior ranks after an invalid baseline.

## 0.376.0 · Observed total returns over the research service

- The optimized service replays late and corrected final prices, withdrawals, replacements and exact rewind over REST. Tests verify authorized mixed sources, single-series use and rejection of unsupported request fields and source kinds.
- The WebSocket and gRPC tests match the REST evidence at each cutoff and resume from the returned offset. Formula credentials are refused by all three transports.

## 0.375.0 · Native provider price-observation replay

- Native wire tests exercise one and two histories, inclusive observation cutoffs, byte-length validation, distinct instrument identities and rejection of incomplete or unsupported input.
- The Python SDK verifies scheduled closes and the provider's separate effective and report times. It rejects altered evidence, future observations and incompatible source kinds. Read-only MCP preserves both evidence records, exact decimal strings and rewind across pages.

## 0.374.0 · Provider price observations in session total returns

- Rust and Wasm verify the exact shortened close, a late first price, independent corrections, provider withdrawals, replacement prices and cutoffs that reproduce the original evidence. A reported final bar stays unavailable until its scheduled close. Raw prices remain supported in both legs.
- The TypeScript SDK verifies a mixed raw and provider comparison. Offline Chromium verifies both bundled and uploaded tapes, the signed active percentages, exact provider timestamps, byte-identical rewind and separate redistribution permission for each leg.

## 0.373.0 · Benchmark-relative total returns over the research service

- The loopback service tests replay the early close, two independent dividend revisions, and a byte-identical rewind over REST. They verify screen scope and reject missing inputs, duplicate instruments, unexpected fields, null action sources and out-of-range pagination.
- Tests compare typed gRPC responses with REST and resume WebSocket streaming at the returned offset. Both linked indexes retain their history across pages, and a missing close or prior on either leg leaves the active percentage unavailable.

## 0.372.0 · Headless benchmark total returns

- Native wire tests verify both evidence rows, the exact negative active return and rejection of oversized, truncated, non-UTF-8 and ambiguous requests.
- The installed Python wheel and official MCP client reproduce independent report revisions, exact rewind and missing-leg evidence across pages. The Python SDK rejects altered or unavailable active values that disagree with their leg evidence.

## 0.371.0 · Benchmark-relative session total returns

- Rust, Wasm and TypeScript preserve independent leg statuses and round the active return from the exact fractions. The sub-tick fixture yields an active tick even though both displayed returns round to zero.
- Offline Chromium verifies the shortened close, the active return of 0.25 percentage points, revisions to 0.75 and −0.25, missing close evidence and byte-identical CSV rewind.

## 0.370.0 · Regression Prediction Error Band

- Native Rust verifies the eight exact fitted prices and prediction widths, zero-width exact fits, a prediction width above twice the supported price bound and a 100,000-close window.
- Wasm, TypeScript and offline Chromium reproduce the center width of 2.450931 and endpoint widths of 2.743107. Chromium verifies drawing geometry, both UTC anchors, source-bar rollup and workspace version 126 restoration.
- The iOS export and restore checks wait for an enabled, tappable Workspace backup button and verify the panel opens before attempting any file operation.

## 0.369.0 · Session total returns over the local research service

- REST, WebSocket and gRPC use the same Rust calculation and return exact decimal strings, available close and revision evidence, and a shared status.
- The optimized Linux binary reproduces the original and revised vintages and preserves gaps across REST and resumed WebSocket pages. gRPC matches the same page. Tests also verify screen access, currency mismatch, price-only replay and malformed requests.
- The iOS simulator harness uses a 45-second readiness window for its loopback server. A Linux loopback check admits a 17-second startup, reports a subprocess exit, rejects an unexpected HTTP body and confirms connection refusal after shutdown.

## 0.368.0 · Headless session total-return research

- The native process protocol reproduces the original and revised reports, supports omitted action files and rejects invalid lengths, encoding, identities and cutoffs.
- The installed Python wheel on Python 3.10 and 3.12 and the official MCP client reproduce exact returns and gaps, preserve the linked index across page boundaries and reject inconsistent evidence.

## 0.367.0 · Point-in-time session total returns

- Rust, Wasm and TypeScript verify initial, original and revised cutoffs for a 2-for-1 split and ex-date dividend. Native tests also separate distributions on either side of a split, withdrawals, foreign cash and off-grid split times.
- Offline Chromium reproduces the 101 and 101.5 index values, the 113.928571 following close, the missing-price chain break, redistribution controls and byte-identical CSV rewind.

## 0.366.0 · Forecast Oscillator

- Rust compares each observed close with the preceding window's one-step forecast. Tests verify signed half ticks, a genuine zero, an unavailable zero close and a maximum-length window that needs wide fractional arithmetic.
- Wasm, TypeScript and offline Chromium verify the change from −400% to 216.666667% at 14:07 UTC, exact output after rewind, independent comparison periods and workspace version 125 restoration.
- The Android build retry recognizes Maven Central HTTP 429 responses with the status on the following line. An offline command stub verifies both log formats, the attempt limit and immediate failure for unrelated statuses.

## 0.362.0 · Session returns by weekday

- Native Rust, Wasm and TypeScript verify the exact shortened close across the offset change, a missing final bar and its dependent return, a zero baseline, a rounded-zero advance and local trading dates across a UTC day boundary.
- Offline Chromium verifies the +30% cutoff, final Monday quartiles, the genuine unchanged session, byte-identical CSV rewind and the source redistribution gate.

## 0.361.0 · Mann–Kendall Trend Z-score

- Native Rust matches the rolling signed score and tied variance to direct pair enumeration across every window of the test history. It verifies an all-tied window, genuine zero, prefix equality and 100,000 observed closes.
- Wasm, TypeScript and offline Chromium reproduce −0.522233, 0 and 1.566699 at the exact cutoffs. Chromium also verifies distinct pane periods, byte-identical CSV rewind and workspace version 124 restoration.

## 0.360.0 · Regression Mean Error Band

- Native Rust verifies exact signed fits, variable half-widths, zero-width linear and constant fits, an absent final anchor and a 100,000-bar signed extreme window.
- Wasm, TypeScript and offline Chromium reproduce the exact 0.833999 center and 1.487659 endpoint half-widths. Chromium verifies the canvas geometry, exact UTC cutoff rewind, source-based timeframe projection and workspace version 123 restoration.

## 0.359.0 · Close Direction Runs Z-score

- Native Rust verifies exact signed values, unchanged moves, zero variance, genuine zero, the rolling window against standalone windows and 100,000 alternating closes.
- Wasm, TypeScript and offline Chromium reproduce the exact 14:07 UTC cutoff and the earlier CSV. Chromium verifies independent pane periods and workspace version 122 restoration.

## 0.358.0 · Formula walk-forward training objectives

- Native Rust verifies the original default, lowest maximum drawdown, deterministic strategy ID ties, untouched training evidence after a future bar changes, and a fresh test portfolio.
- Wasm, the TypeScript SDK and offline Chromium verify that the same history selects Rising by ending equity and Late by its 2.2 drawdown. Chromium verifies an incomplete fold, the accepted objective in the CSV and identical exports on rewind under each objective.

## 0.357.0 · Rolling regression diagnostics

- Native Rust verifies exact R² and residual standard deviation across signed windows, including near-flat prices at the supported bound and a 100,000-close window with alternating price extremes. Existing regression channels and forecast errors pass the same suite.
- Wasm, TypeScript and offline Chromium verify flat variance, a genuine zero slope, the exact UTC cutoff and a later perfect fit. Chromium verifies independent pane periods, byte-identical CSV rewind and workspace version 121 restoration.

## 0.356.0 · Read-only MCP sector heatmaps

- Isolated installations of the Python wheel pass 93 tests on Python 3.10 and 3.12. The sector test covers full aggregates during paging, missing and late closes, reclassification, rewind, exact zero weight and a one-tick decline whose displayed return rounds to zero.
- The official MCP client validates the advertised output schema and reproduces the exact 1.6% weighted return, continued pages and the empty post-delisting snapshot using the optimized Linux native engine.

## 0.355.0 · Sector heatmaps over the local research service

- Linux Rust integration tests verify 14:10 UTC missing coverage, the late Financials close at 14:12, the 14:16 reclassification with a 1.6% Technology weighted return, exact rewind, and an empty post-delisting snapshot.
- REST, resumable WebSocket and typed gRPC return the same listing evidence and full aggregates when a sector spans pages. Tests verify screen authorization, invalid input and terminal offsets alongside the existing formula, screen and option routes.

## 0.354.0 · Native and Python sector heatmaps

- Native Rust verifies byte framing, exact UTC cutoffs, empty snapshots, late closes, classification revisions and preservation of the original heatmap results on rewind.
- An isolated Python wheel install passes 92 tests on Python 3.10 and 3.12 with the optimized Linux research command. Sector tests verify missing versus zero breadth, zero-weight declines, independent cutoffs and malformed output rejection.

## 0.353.0 · Point-in-time sector breadth

- Native Rust reconciles every heatmap total with the point-in-time screen, checks a decline of one tick despite a rounded return of zero, and verifies zero-weight counts, missing closes, true unchanged and classification revisions.
- Wasm and TypeScript preserve exact counts and distinguish zero net advances from unavailable net advances. Offline Chromium verifies the full two-cutoff comparison, membership changes, rewind and the 360-pixel viewport.

## 0.352.0 · Quadratic Regression Channel

- Native Rust verifies exact five- and seven-close curves, signed half ticks, the enclosing residual, and the 100,000-observation signed price bound alongside other regression drawings.
- Wasm and TypeScript reproduce every rounded fitted source price. Offline Chromium verifies curve and band geometry, edited UTC anchors, cutoff rewind, rolled source projections and workspace version 120 restoration.

## 0.351.0 · Close Interquartile Range

- Native Rust verifies signed type 7 quartiles against independently sorted windows, one-round subtraction, genuine zero, the 100,000-close lookback and the existing seasonal and close distribution quartiles.
- Wasm, TypeScript and offline Chromium reproduce the exact cutoff fixture. Chromium verifies independent pane periods, byte-identical CSV rewind and workspace version 119 restoration.

## 0.350.0 · Close Median Absolute Deviation

- Native Rust verifies the rolling rank algorithm against an independent sorted-distance calculation, the 100,000-close test, exact half ticks, signed extrema and existing close statistics.
- Wasm, TypeScript and offline Chromium reproduce the signed fixture and distinguish the blank warm-up from genuine zero. Chromium verifies independent periods, exact cutoff rewind and workspace version 118 restoration.

## 0.349.0 · Parabolic SAR

- Native Rust verifies the acceleration cap, exact touch reversal, genuine zero, signed prices and every observed prefix on the generated history.
- Wasm and TypeScript reproduce the two exact reversal stops. Offline Chromium checks 21 stop dots, independent pane settings, byte-identical CSV on rewind and workspace version 117 restoration.

## 0.348.0 · Theil–Sen Regression drawing

- Native Rust verifies exact signed medians across UTC gaps and a close outlier, tick rounding and the 512-close limit alongside the existing least-squares and Raff fixtures.
- Wasm and TypeScript reproduce the five- and seven-observation fits. Offline Chromium verifies exact observed anchors, a rewind one second before the final close, rollups, invalid range rejection and workspace version 116 restoration.

## 0.347.0 · Annual return paths

- Native Rust verifies exact December baselines across years, month completion at the final UTC second, missing and zero baselines, wide values and regression coverage for the monthly calendar.
- Wasm, TypeScript and Chromium agree on the year-to-date values. Chromium verifies a visible gap, pending source evidence, genuine zero, byte-identical rewind, permissions and backup restore.

## 0.346.0 · Monthly seasonality

- Native Rust verifies monthly quartiles across years, the exact UTC close, unavailable and pending months, wide percentages and unchanged close distribution behavior.
- Wasm, TypeScript and Chromium verify the fourth January observation, exact quartiles, February coverage, chart geometry, CSV rewind and backup restore.

## 0.345.0 · Drawdown episodes

- Native Rust verifies the most recent equal peak, earliest tied trough, exact elapsed time, equal and exceeded recovery, negative and missing closes, and a zero-close full drawdown.
- Wasm, TypeScript and Chromium reproduce the historical episode states. Chromium checks exact CSV, bucket gaps, status geometry, redistribution and offline backup restore.

## 0.344.0 · Return lag correlation

- Native Rust verifies the paired sample at each lag, signed coefficients, genuine zero, unavailable results, first and last source UTC and 100,000 closes. Existing rolling listing-risk tests verify the shared moments remain consistent.
- Wasm, TypeScript and Chromium reproduce the coefficients at both historical cutoffs. Chromium verifies chart geometry, source times, missing windows, CSV and offline backup restore.

## 0.343.0 · Return lag scatter

- Native Rust verifies exact earlier and later source pairs, alternate lags, unavailable windows, wide signed returns, the history bound and genuine zero.
- Wasm, TypeScript and Chromium verify matching pairs and rewind. Chromium checks plot coordinates, fixed rollup gaps, the exact CSV, backup restore and export permissions.

## 0.342.0 · Cumulative return distribution

- Native Rust verifies exact ratio ties across different prior prices, near-zero returns with equal displayed values, signed wide values, the 99,999-pair limit and cutoff rewind.
- Wasm, TypeScript and Chromium verify cumulative shares on the historical fixture. Chromium also checks a tied jump, exact CSV and rewind, incomplete rollups, export permission and workspace backup restore.

## 0.341.0 · Native and Python Normal Q–Q

- The native command agrees with the Rust protocol and verifies exact cutoff echo, ranked source timestamps, empty results, invalid versions and request bounds.
- The installed Python wheel verifies wide returns above signed 64-bit range, exact rewind and rejection of inconsistent native evidence.

## 0.340.0 · Normal Q–Q

- Native Rust verifies the ranked source pairs, tie ordering before rounding, finite quantiles for 99,999 returns and unchanged results in the Return distribution chart.
- The Wasm and TypeScript suites verify the four- and eight-return cutoffs. Offline Chromium checks the plotted tail, exact-price CSV, incomplete rollups, permission checks, unchanged plot across evidence pages, backup and rewind.

## 0.339.0 · Candlestick scan transports

- Linux x64 Rust integration tests verify formula scope, an exact shortened close, empty results and matching REST, WebSocket and gRPC pages across resume and rewind.
- The installed Python wheel and the official MCP client verify the search schema, exact source indexes, the 40-second candle and a resumed page at the inclusive cutoff.

## 0.338.0 · Native and Python candle scans

- The native protocol and executable verify all three pattern sets, exact context indexes, original opening times and the shortened 14:03:40 UTC close.
- The installed Python wheel passes 85 tests. It verifies empty prefixes, exact rewind, the observed context and rejection of inconsistent native records.

## 0.337.0 · Long-shadow candlestick patterns

- Rust, Wasm and TypeScript verify all four shapes, signed prices, exact shadow boundaries, tied and missing trend context, and the inclusive shortened session close.
- Offline Chromium verifies pattern selection, rewind before the Shooting Star, and the persisted current OHLCV and three trend candles in the downloaded event.

## 0.336.0 · Return distribution transports

- Linux x64 Rust integration tests verify formula scope, exact signed bounds above 64-bit range, empty prefixes and matching REST, WebSocket and gRPC pages. Resumed pages carry the same full coverage counts.
- The installed Python wheel passes 82 tests. The official MCP client verifies read-only schemas, exact signed bins, page resume and rewind.

## 0.335.0 · Native and Python Return distribution

- The native protocol and executable emit the exact bin and query rows for the inclusive early cutoff, later observations and rewind. They also verify an empty prefix and reject invalid dates and protocol versions.
- The installed Python wheel passes 81 tests. It verifies early, late, empty and rewound reports, signed boundaries beyond 64-bit range and rejection of inconsistent native totals and evidence.

## 0.334.0 · Return distribution chart

- Rust, Wasm and TypeScript verify signed boundaries, a small loss below zero, an extreme return beyond signed 64-bit range, genuine unchanged closes and exact cutoff rewind.
- Offline Chromium verifies source and two-minute results, missing pairs, fixed scale across pages, redistribution checks, byte-identical CSV rewind and version 108 restoration.

## 0.333.0 · Ulcer Index

- Rust, Wasm and TypeScript verify both trailing windows against independent decimal reference values, with matching observed prefixes, an unavailable stretch after a zero close and an exact zero after recovery. Native Rust also verifies the full 100,000-bar history and extreme supported prices.
- Offline Chromium verifies independent pane periods and exact analysis CSV. Workspace version 107 restores both settings and supports restoring the earlier workspace without the study.

## 0.332.0 · Recorded price profile transports

- Linux x64 Rust integration tests verify screen scope, signed bins, the exact 20,000,000,000,000,000,000-tick volume, absent areas, pagination and parity across REST, WebSocket and gRPC.
- The installed Python wheel passes 78 tests. The official MCP client checks read-only discovery, unchanged whole-snapshot areas on resumed pages, empty results and exact cutoff rewind.

## 0.331.0 · Recorded price profile SDKs

- Rust compares the native executable output with the shared volume and opportunity rows at empty, early, late and rewound cutoffs. The TypeScript SDK, the Wasm fixture and offline Chromium reproduce the same signed bins and value areas.
- The independently installed Python wheel passes 77 tests. The profile tests check its echoed query settings, a volume above unsigned 64-bit range and rejection of inconsistent native evidence.

## 0.330.0 · Raff Regression Channel

- Rust, Wasm and TypeScript verify the exact close fit, the high-setting and low-setting widths, independent anchors, earlier received prefixes and the exclusion of prices beyond the range.
- Offline Chromium verifies the shared close centre line, distinct channel widths, exact-anchor validation, cutoff availability and version 106 restoration.

## 0.329.0 · Fibonacci arcs

- Offline Chromium verifies four exact signed baseline intersections through the shared Rust geometry, a zero-price intersection, both semicircle orientations, zoom, editable anchors and version 105 restoration.
- The Fibonacci circles and Ichimoku Lagging Span flows also pass in the same build.

## 0.328.0 · Ichimoku Lagging Span

- Rust, Wasm and TypeScript verify signed closes, observed prefixes and exact source and display positions across 26 observed bars spanning 42 UTC minutes.
- Offline Chromium verifies the missing prefix, earlier plotted pixels, a genuine zero at its source bar, exact source-aligned CSV with both times and version 104 workspace restore.

## 0.327.0 · Ichimoku Cloud leading spans

- Native Rust, Wasm and TypeScript verify source-bar availability, exact quarter-tick and half-tick rounding, genuine zero and the 100,000-bar limit.
- Offline Chromium draws both spans in the future bar slots, rejects price hover there, exports the exact source rows and restores workspace backups with and without the cloud.

## 0.326.0 · Cumulative breadth research transports

- The Linux x64 research service passes nine REST, nine WebSocket and thirteen gRPC integration tests. The cumulative breadth tests enforce screen scope, distinguish gaps from zero, and recover the same total at a resumed offset.
- The installed Python wheel and official MCP client verify the read-only schema, exact advance counts at the two knowledge cutoffs surrounding the late observation, resumption after a data gap and exact rewind.

## 0.325.0 · Native and Python cumulative breadth

- The native command verifies the exact UTC grid and evidence at late and revised cutoffs. It keeps both advance fields empty for an uncovered interval and returns zero when covered values balance.
- The independently installed Python wheel passes 73 tests on Python 3.12 and five screening tests on Python 3.10. Tests verify exact rewind, schedule validation and rejection of inconsistent cumulative totals. Offline Chromium and the TypeScript SDK verify the shared serializer.

## 0.324.0 · Ichimoku Conversion and Base

- Rust, Wasm and TypeScript verify signed half-tick rounding, separate warm-up periods, exact observed prefixes, genuine zero and the 100,000-bar limit.
- Offline Chromium verifies independent pane settings, price legend values, exact analysis CSV, version 102 restoration and restoration of the preceding workspace.

## 0.323.0 · Cumulative market breadth

- Rust reconciles every historical interval with the original screen across eight knowledge cutoffs. It verifies exact close pairs, membership additions and removals, missing observations, revisions, interval limits and genuine zero.
- Wasm and TypeScript verify signed counts and continued accumulation across gaps. Offline Chromium plots the covered rows, checks the same late and revised cutoffs and reproduces the exact previous export after rewind.

## 0.322.0 · Market breadth transports

- REST verifies screening authorization, exact counts across a two-page snapshot, late data, invalid flag rejection and rewind. WebSocket verifies the same counts on streamed and resumed pages.
- Typed gRPC preserves negative net advances and unavailable net advances. Read-only MCP verifies pagination, the late close, successor listing coverage and omission of the optional field unless requested.

## 0.321.0 · Native and Python market breadth

- The native protocol test compares the ranked rows byte for byte with the existing screen command and verifies inclusive cutoffs, signed and unavailable net counts, rewind and invalid protocol rejection.
- An independently installed Python wheel passes all 72 tests on Python 3.12 and the four screening tests on Python 3.10. Offline Chromium and TypeScript reproduce the same close and cutoff evidence using the rebuilt Wasm.

## 0.320.0 · Point-in-time market breadth

- Rust verifies all four counts and net advances from the exact close pairs. It covers one-tick moves that round to zero, missing prices, close revisions, delayed membership reports, delisting and a successor with no baseline.
- Wasm, TypeScript and offline Chromium verify late prices, empty and fully missing snapshots, exact ranking evidence and rewind at the same effective time.

## 0.319.0 · Inside and Outside Bars

- Rust, Wasm and TypeScript verify strict full-range containment and expansion, equal-boundary exclusion, missing intervals and inclusive candle observation cutoffs.
- Offline Chromium checks the shortened session close, rewind, the default Classic scanner and exported alerts with both signed raw candles after reload. The packaged example uses the same generated replay fixture and calendar.

## 0.318.0 · Gap and body contributions

- Rust, Wasm and TypeScript verify each exact prior observation and reconcile signed contributions across cutoffs. Opposing components at both price bounds cancel to a genuine zero.
- Offline Chromium verifies separated canvas segments, independent pane cutoffs, the missing previous bucket, exact research CSV on rewind and version 101 restoration.

## 0.317.0 · Upstream GLib for the desktop runtime

- Locked Linux x64 and ARM64 dependency graphs each resolve one registry GLib 0.22.11 through Tauri 2.13. The supply-chain inventory contains 612 locked components. The advisory query checked 522 external Cargo and Python build versions and reported the optional Chrono maintenance notice.
- On Debian 12 x64, the optimized native binary passes the GLib string-array iterator test in both directions and opens the chart, watchlist and import controls in GTK/WebKit through Xvfb. The Linux Tauri CLI reports 2.13.0.

## 0.316.0 · Forecast error studies

- Rust checks all observed prefixes against an independent rational fit, verifies unrounded mean absolute errors and exercises the maximum 100,000-bar history with alternating price bounds.
- Wasm and the TypeScript SDK preserve separate warm-ups and exact signed ticks. Chromium verifies independent pane periods, exact analysis CSV, genuine zero, and restoring both the preceding workspace and version 100 offline.

## 0.315.0 · Candle range breakdown

- Rust and Wasm verify both wicks, the signed body and the total at each observed prefix, including flat bars and prices on either side of zero. Rust checks both supported price extremes without losing a tick.
- The TypeScript SDK returns exact signed price ticks. Offline Chromium checks stacked viewport geometry, zero markers, an incomplete two-minute bucket, independent pane cutoffs, byte-identical rewind CSV and version 99 backup restoration.

## 0.314.0 · Bézier curve drawings

- Offline Chromium verifies exact signed prices through sub-tick midpoint resolution, fractional UTC times, projection onto irregular bars, edit persistence and version 98 restoration. The test also restores the previous backup and rejects a control outside the endpoint times.

## 0.313.0 · Adaptive and digital filters

- Rust matches independently calculated signed price ticks at every observed prefix, retains exact flat-price and zero responses over the maximum history, and rejects invalid periods and out-of-order bars.
- Wasm and the TypeScript SDK match the native results. Offline Chromium verifies both price overlays, signed filter panels, the exact analysis CSV, independent pane periods and restoration from the preceding workspace and version 97.

## 0.312.0 · Rolling log volatility

- Rust matches independent high-precision Parkinson, Yang–Zhang, Realized and Bipower results, verifies every observed prefix, and runs the largest supported history with wide log returns.
- Wasm, the TypeScript SDK and offline Chromium distinguish a range failure, a missing close and an exact zero. Chromium verifies independent periods, exact analysis CSV and restoration of both the preceding workspace and version 96.

## 0.311.0 · Recorded trade markout transports

- Screen-scoped REST, resumed WebSocket and typed gRPC return matching pages with exact half ticks, original quote evidence, unavailable values and cutoff rewind.
- The installed Python wheel and official MCP client verify the read-only tool, structured page schema, exact decimal strings, continuation and rewind.

## 0.310.0 · Native and Python trade markouts

- The native command checks exact UTC cutoffs, framed UTF-8 inputs, original book and quote stamps, zero and signed half ticks. The output reproduces the earlier result after rewind.
- The installed Python SDK verifies the same states and rejects a contradictory half-tick amount or a quote observed after its horizon.

## 0.309.0 · Recorded trade markouts

- Rust and Wasm preserve exact half ticks, distinguish the trade observation from its horizon quote, and verify the quote boundary before and after a late report. The fixtures exercise pending, zero, unknown side, stale, locked, incomplete, absent and out-of-sequence quotes.
- The packaged TypeScript SDK preserves original quote event and observation times. Offline Chromium verifies exact audited values, unchanged legacy classifications, identical CSV after rewind, and the same catalog contents after the run.

## 0.308.0 · Garman–Klass and Rogers–Satchell volatility

- Rust and Wasm match independent high-precision calculations, including every observed prefix, consecutive nonpositive bars, genuine zero and recovery after an extreme leaves the window. Rust also verifies the full 100,000-bar bound.
- The TypeScript SDK and offline Chromium reproduce exact percentage values. Chromium verifies independent pane periods, empty CSV cells for unavailable windows, explicit zeros, and restoration of both the preceding workspace and version 95.

## 0.307.0 · Session relative volume transports

- REST, resumed WebSocket and typed gRPC return identical screen-scoped pages, including the exact baseline sum, shortened interval, unavailable average and observed zero.
- The installed Python wheel and official MCP client verify read-only discovery, matching text and structured pages, validation and identical rewind.

## 0.306.0 · Native and Python session relative volume

- The native process verifies inclusive cutoff, validated UTF-8 calendar boundaries, exact shortened intervals and distinct missing and zero baselines.
- The installed Python wheel reconciles reported averages and ratios from the exact baseline sum and contributor count. It rejects a conflicting result and reproduces the same earlier rows after rewind.

## 0.305.0 · Session relative volume

- Rust and Wasm compare the matching duration and session offset across a UTC opening shift, an early close, omitted intervals, an empty session and observed zero volume. Every inclusive cutoff reproduces its historical prefix.
- Offline Chromium and the TypeScript SDK verify a 3× first-slot ratio, an unavailable zero baseline, a missing slot and a 0.7× ratio after an empty session enters the lookback. Rewinding restores the earlier evidence.

## 0.304.0 · Close waterfall

- Offline Chromium verifies the Canvas bar coordinates, upward and downward moves, a true zero mark and a missing interval. Adjacent bars meet at their shared close on the price axis.
- Independent pane cutoffs verify source observations, complete rolled buckets, blank transitions around incomplete buckets, exact CSV rewind and version 94 restore.

## 0.303.0 · Ease of Movement and Negative Volume Index

- Rust checks signed half-tick rounding, zero volume and range, every observed prefix and an exact 100,000-bar Ease of Movement calculation. The Negative Volume Index tests cover rising, equal and falling volume, an unavailable zero-close update and an out-of-range cumulative result.
- Wasm, the TypeScript SDK and offline Chromium agree on the sample's signed and blank values. Chromium checks exact CSV export, independent periods, and restoration of older and version 93 workspaces.

## 0.302.0 · Reported paper dividend withholding

- Rust, Wasm and the public TypeScript SDK verify entitlement from fills observed before ex. At pay, the sample's 4 USD gross and 1 USD withheld credit exactly 3 USD to the paper account.
- Offline Chromium and the paper cash CSV verify a withholding refund, USD reversal, fully withheld EUR payment and cancellation. Only nonzero net moves in the account currency have receipt IDs. Rewind reproduces the earlier CSV exactly.

## 0.301.0 · Reported portfolio dividend withholding

- Rust, Wasm and the public TypeScript SDK verify the gross receivable, net cash and reported withholding across two independent cutoffs. The fixtures cover a same-currency withholding revision, USD-to-CAD restatement, a fully withheld payment with zero net, a late holding correction, cancellation and exact rewind.
- Offline Chromium opens the extended CSV alongside the nine-column, foreign exchange and single-listing regressions. It verifies an unobserved dividend, a fully withheld payment, a cancellation, and separate CAD, EUR and USD subtotals.

## 0.300.0 · Dividend ledger transports

- REST, resumed WebSocket and typed gRPC verify screen authorization, matching pages, fixed and dated entitlements, exact cash and withholding, and reproducible rewind.
- The installed Python wheel and the official MCP client verify read-only discovery, matching text and structured pages, dated holdings corrections and recovery after an ambiguous query.

## 0.299.0 · Native and Python dividend replay

- The native process and installed Python wheel verify inclusive cutoff rewind, fixed and dated entitlements, exact currency reversals, and legacy gross reports. Python also rejects a supplied movement that fails to reconcile with the preceding balance.
- Offline Chromium replays the packaged withholding example using the shared event encoder.

## 0.298.0 · Reported dividend withholding

- Rust and Wasm verify gross receivables, exact net cash, reported withholding, revised currency reversals, late holdings corrections and cancellation after full withholding. The legacy eight-column path preserves gross balances.
- Offline Chromium and the installed TypeScript SDK verify the exact payment and correction evidence, including the zero net cash movement on cancellation.

## 0.297.0 · Rolling Median and Close Percentile Rank

- Rust checks both rolling results against direct sorts across signed values, duplicate closes, expired observations and a 100,000-bar window. Wasm and TypeScript verify exact warm-up, fixed-point output and observed prefixes.
- Offline Chromium verifies independent pane periods, research CSV and version 92 restoration.

## 0.296.0 · Time Underwater chart

- Rust and Wasm verify signed peaks, observed prefixes, elapsed UTC across gaps, exact timestamp bounds, and zero at an equal recovery.
- Offline Chromium verifies independent source and rolled cutoffs, a gap for incomplete buckets, the exact early session close, byte-identical rewind, and version 91 restore.

## 0.295.0 · Morning and Evening Stars

- Rust, Wasm and TypeScript verify the four star patterns, signed midpoint rules, missing intervals, session resets, third-close disclosure and reproducible rewind.
- Offline Chromium verifies the early-close alert and exports exact OHLCV from all three observed candles.

## 0.294.0 · Least Squares Moving Average

- Rust and Wasm verify the fitted price at the last observed index, all observed prefixes, signed rounding, wide values and unchanged one-bar forecasts.
- Offline Chromium verifies independent periods, exact research CSV, and restoration of both the older regression settings and current overlay settings.

## 0.293.0 · Close Standard Deviation

- Rust and Wasm verify exact trailing population dispersion on signed closes, observed prefixes, wide values and the distinction between zero and warm-up. Rust also verifies half-tick rounding and unchanged Bollinger Bands.
- Offline Chromium verifies independent periods, exact research CSV and workspace backup and restore.

## 0.292.0 · Recorded trade print transports

- REST, resumed WebSocket and typed gRPC verify screen authorization, exact page parity, delayed observation at the inclusive cutoff, signed prices, the maximum unsigned sequence and rewind.
- The isolated Python wheel and official MCP client verify read-only discovery, matching text and structured pages, decimal evidence and recovery after invalid input.

## 0.291.0 · Recorded print SDKs

- The native command and installed SDKs verify exact cutoff counts, delayed executions in capture order, signed price millionths, reported side, a full unsigned 64-bit sequence and deterministic rewind.
- Python checks echoed settings, cutoff bounds, increasing sequences, fixed-point ranges, and the allowed side values before returning the native response.

## 0.290.0 · Recorded time and sales

- Rust and Wasm verify inclusive observation time, capture order for an earlier execution observed late, exact signed prices and the full unsigned 64-bit sequence range. Six-column reports keep unknown sides.
- Offline Chromium verifies chart and keyboard selection, comparison instrument scope, paging and byte-identical CSV after rewinding and reimporting.

## 0.289.0 · True Range histogram

- Rust and Wasm verify exact nonnegative spans across signed prices and UTC gaps, genuine zeros, full signed price bounds and unchanged observed prefixes.
- Offline Chromium verifies bar geometry, prior close evidence, rolled bucket close cutoffs and missing coverage, byte-identical CSV after rewind and independent chart choices through version 88 restore.

## 0.288.0 · Listing downside risk over research transports

- REST, resumed WebSocket and typed gRPC verify screen authorization, matching pages and genuine zeros after the late close. The tests also verify missing evidence, the removal and the same earlier page on rewind.
- The installed MCP wheel and a protocol client verify read-only discovery, matching text and structured pages, unavailable metrics and recovery after invalid input.

## 0.287.0 · Rolling downside risk SDKs

- The native command verifies byte-bounded input, independent UTC cutoffs, version checks, exact window coverage and deterministic output after rewind.
- Installed Python and TypeScript packages reproduce the terminal’s zero and unavailable metrics, late-close loss counts and downside deviation. Python also checks echoed settings, window and coverage bounds and finite metrics before returning results.

## 0.286.0 · Point-in-time downside deviation

- Rust and Wasm verify loss counts, true zeros, unavailable returns and the effect of volatility scaling. They confirm the original rolling risk results are identical through the two Wasm layouts.
- Offline Chromium exercises the late B close, A’s removal and a window with no returns. It verifies both CSV layouts, including byte-identical output after rewind.

## 0.285.0 · Acceleration Bands

- Rust and Wasm verify signed lower bands, exact zero and wide price projections, missing windows, fixed-point rounding and identical outputs for observed prefixes.
- Offline Chromium checks periods two and three in separate panes, exact CSV with gaps and signed prices, and version 87 restoration after an earlier backup.

## 0.284.0 · Recorded notional bars over the research service

- The service verifies screen scope, exact observation cutoffs, bounded paging, an unchanged completed bar and the original earlier result on rewind. Decimal fields preserve a full unsigned 64-bit sequence, gross notional above signed 64-bit range and a summed volume one tick below the supported limit. A volume above that limit is rejected.
- Loopback tests compare the REST page with a resumed WebSocket stream and the typed gRPC response. They also check authorization on each transport and a clean stream close after the final page.

## 0.283.0 · Recorded notional bars over MCP

- The installed Python wheel and the official MCP client verify read-only discovery, exact pagination, unsigned 64-bit sequences as text, wide gross notional, and the same earlier result on rewind.
- The stdio tests also verify recovery after invalid limits, malformed cutoffs and unknown arguments.

## 0.282.0 · Recorded notional bar SDKs

- The native protocol and installed SDKs reproduce the provisional and completed bars at exact cutoffs, retain a full unsigned 64-bit capture sequence and a gross product above signed 64-bit range, and reproduce the earlier result on rewind.
- Python checks the echoed cutoff and target, row bounds, capture order and completion flags before returning the snapshot.

## 0.281.0 · Recorded notional bars

- Rust and Wasm verify exact trillionth-scale products, the capture order of same-second trades, signed and zero prices, inclusive cutoffs and unchanged completed prefixes. One test keeps a product above signed 64-bit range exact.
- Offline Chromium verifies provisional, exact-target and overshoot bars, twelve-place CSV evidence, a byte-identical rewind, and independent pane targets through version 86 restore.

## 0.280.0 · Triangular Moving Average and Tillson T3

- Rust and Wasm verify exact signed odd and even triangular windows, half-tick rounding, a genuine zero, and six successive EMA warm-up stages at factors 0, 7,000, and 10,000 basis points.
- Chromium verifies pane-specific periods and factors, full research CSV columns, rejected out-of-range settings, and offline restoration from version 85 after restoring version 56.

## 0.279.0 · Capped allocation SDKs and research service

- The native version 2 request echoes the cap and rejects unsupported bounds. Version 1 retains its original result layout. Python validates the echoed ceiling and rejects any result above it.
- The TypeScript and Python packages, read-only MCP tool, REST, WebSocket, and typed gRPC reproduce the same sparse coverage and exact capped weights of 4,000, zero, and 6,000 after the late close. The tests also check rewind and the original uncapped response.

## 0.278.0 · Allocation weight limits

- Rust verifies the capped analytical solution of 6,000, 3,200 and 800 basis points, and checks the rounding boundary at 3,334 and the fully allocated sixteen-listing case at 625. Rust and Wasm reject infeasible caps before estimation.
- The late-close fixture yields weights of 4,000, zero and 6,000 at a 6,000 cap. Chromium verifies sparse and complete coverage, the exact cap on each CSV row, and a byte-identical offline rewind.

## 0.277.0 · Harami and Harami Cross replay

- Rust and Wasm verify signed containment, strict price bounds, half-width rules, missing intervals, independent sessions and exact inclusive cutoffs. Starting from the observed prefix gives the same results.
- Offline Chromium verifies all four directional patterns, the early session close, rewind, duplicate suppression, and both raw candles in a saved alert export after reload.

## 0.276.0 · Schiff pitchfork variants

- Offline Chromium checks the two median origins, three parallel rays for each variant, a half-second UTC midpoint through an observed gap, and a signed half-tick price.
- Editing one drawing preserves the other geometry. A zero-direction Schiff drawing is rejected, and version 84 preserves both variants together with classic pitchforks after version 47 restoration and reload.

## 0.275.0 · Candle body and price-range studies

- Rust and Wasm verify signed candle bodies, accumulation through gaps and equal closes, and the midpoint-based oscillator's exact zero and undefined sum. Cumulative and weighted values beyond signed 64-bit range stay exact.
- Offline Chromium checks exact analysis CSV rows, separate Qstick settings by pane and version 83 restoration after restoring version 82.

## 0.274.0 · True Strength Index and Klinger Oscillator

- Rust and Wasm verify two-stage warm-up, exact signed momentum, flat denominators, tied direction, reversals and a wide volume input. Replaying observed prefixes keeps all earlier values.
- Offline Chromium verifies Klinger’s separate periods in the primary and comparison panes, exact signed CSV columns, and recovery of both studies from backup version 82 after restoring version 81.

## 0.273.0 · Portfolio allocation research transports

- The release Linux service verifies screen credentials and matching REST, WebSocket and gRPC results, rejects unknown fields and malformed data, and sends one report across the socket before closing.
- The installed Python wheel verifies MCP read-only discovery, input validation and session recovery after an invalid request.
- Both fixtures start with one common interval and no estimated weights. A late close restores a second interval and yields exact weights of 0, 0 and 10,000 basis points. Rewind restores the coverage-only report.

## 0.272.0 · Portfolio allocation research SDKs

- A native request test checks the version, byte boundaries, exact UTC echoes, interval grid and stable unique listing IDs.
- The isolated TypeScript and Python packages reproduce coverage and 50:50 weights for the two-listing fixture. Python also preserves explicit 0, 0 and 10,000 basis-point weights for three listings after the late observation.
- Python rejects native responses with different cutoffs, impossible coverage, non-finite estimates or weights that fail to total 10,000 basis points.

## 0.271.0 · Multi-listing minimum variance

- Rust verifies three uncorrelated assets with sample variances in a 1:4:16 ratio. The estimated weights are 7,619, 1,905 and 476 basis points. The flat and corner cases keep zero volatility.
- Wasm and offline Chromium use a supplied third listing with a late close. Coverage rises from one to two common intervals. The second sample yields weights of 0, 0 and 10,000 basis points, and rewind reproduces the coverage-only CSV.
- The portfolio scenario regression checks that sharing the input vectors keeps path values, fees, block coverage and cutoffs intact.

## 0.270.0 · Two-listing minimum variance

- Rust and Wasm check common-sample coverage, a late close and a later membership removal, source-order reversal, a 6,667-basis-point minimum, single-listing endpoints and zero volatility. Rolling risk and correlated scenario tests retain their previous results.
- The offline terminal shows 4, 6 and 4 paired intervals across the three knowledge cutoffs, preserves coverage with no estimate for a one-pair sample, and reproduces the source-labelled CSV on rewind.
- The terminal retains the accepted result when an invalid interval would put the end off the selected grid.

## 0.269.0 · Equity target drift comparison

- The Rust and Wasm tests join both cutoff results by currency and stable listing, preserve exact target observations and leave a change unavailable when a drift is missing.
- The offline Chromium test pins the 14:12 UTC evidence and checks BETA-001's exact revised drift change of −12.071349 percentage points at 14:16. It checks withdrawn USD and present EUR successor evidence at 14:45 and regenerates identical CSV bytes after rewind.
- The CSV preserves exact query and target times and distinguishes absence, unknown weight, withdrawal and zero. A rejected target import retains the baseline, and loading a valid replacement clears it.

## 0.268.0 · Equity target research transports

- The Linux research service test checks scope enforcement across REST, WebSocket and gRPC, equal paged results, malformed source rejection, UTF-8 byte limits and preservation of explicit zero targets and withdrawn reports.
- A subprocess test of the installed Python wheel checks local MCP argument limits, paging, known targets with missing marks, the exact signed revision and rewind, and continued service after an invalid query.
- At an effective cutoff of 14:10 UTC on June 2, 2025, BETA-001 has no visible mark at 14:11, then drifts by 13.298429 and 1.227080 percentage points at the 14:12 and 14:16 knowledge cutoffs. At 14:45 the EUR successor has zero drift and the old USD listing retains its withdrawn target report.

## 0.267.0 · Equity target research SDKs

- The native CLI echoes both cutoffs and returns identical equity evidence to Wasm. Invalid protocol versions and byte lengths are rejected.
- Independently installed TypeScript and Python packages reproduce 13.298429 and 1.22708 percentage points at the original and revised cutoffs. Both preserve the withdrawn USD target, explicit zero and the distinct EUR successor. Python rejects a response with a future target observation or an inconsistent drift.

[Equity target research SDKs](portfolio-replay.md#equity-target-research-sdks)

## 0.266.0 · Equity allocation targets

- Rust and Wasm preserve both UTC cutoffs, target-only evidence, exact zero and the withdrawal report. The original USD BETA-001 drift is 13.298429 percentage points. A later price and target revision reduce it to 1.22708 points, and rewind restores the earlier row exactly.
- Offline Chromium preserves the distinct EUR BETA-002 listing with zero drift and rejects an invalid replacement while retaining the loaded report. A target total over 100% is rejected only when those reports are visible at the cutoff.

[Equity allocation targets](portfolio-replay.md#equity-allocation-targets)

## 0.265.0 · Supertrend and Chandelier Exit

- Native and Wasm match every observed prefix. The signed fixture crosses above and below the active bands, preserves the direction on equality, and retains a genuine zero on the active band. Both Chandelier Exit levels follow the exact rolling extrema and shared Wilder ATR.
- Offline Chromium verifies independent trend bands of −11 and −0.929686, long and short levels of −12.517577 and 0.517577, exact CSV and restore of versions 80 and 81.

[Supertrend and Chandelier Exit](chart-workspace.md#supertrend-and-chandelier-exit)

## 0.264.0 · Rolling regression studies

- Rust and Wasm verify the exact signed slope and next-index estimate for every observed prefix. Half-tick slope rounding does not alter the unrounded fit used by the forecast. Both output fields preserve a true zero on flat bars and support values beyond the input price bounds.
- Chromium displays a three-bar slope of −0.5 and forecast of −4 alongside the two-bar equivalents of 1 and −2 in the comparison pane. Offline export preserves the exact signed values, and version 80 restores both studies with the earlier Sine line anchors.

[Rolling regression studies](chart-workspace.md#linear-regression-slope-and-time-series-forecast)

## 0.263.0 · Sine line drawing

- Offline Chromium checks both anchored extrema and the midpoint and closing crossings of a 240-second cycle. Editing the first extremum reverses the signed amplitude and moves the opposite extremum to the other side of the midline.
- Equal anchor prices and out-of-bound projections are rejected. Version 79 restore preserves both UTC and price anchors, and the offline reload reproduces the exact values.

[Sine line](chart-workspace.md#sine-line)

## 0.262.0 · Cyclic lines

- Chromium verifies an exact 90-second schedule through irregular bar intervals. It checks vertical canvas paths, UTC interpolation, a one-second interval in a dense viewport and the upper supported UTC boundary.
- Zooming one pane preserves the other pane’s viewport. An offline reload and version 78 restore recover both anchors and the same projected times.

[Cyclic lines](chart-workspace.md#cyclic-lines)

## 0.261.0 · Volume Rate of Change and Volume Oscillator

- Rust and Wasm verify each observed prefix with zero baselines, a genuine zero change, fractional volumes, one rounding of the difference of averages and a rate wider than signed 64-bit ticks.
- Chromium rejects reversed fast and slow periods, exports both studies offline and preserves the imported history through versions 76 and 77. The fixture returns −37.5% and −64.285714% for the independently configured rate panes, and 0.125 volume units for the oscillator.

[Volume Rate of Change and Volume Oscillator](chart-workspace.md#volume-rate-of-change-and-volume-oscillator)

## 0.260.0 · Vertical Horizontal Filter and Psychological Line

- Rust and Wasm verify every prefix of the same signed fixture. The Vertical Horizontal Filter distinguishes a zero span with a measurable price path from a flat, unavailable path. The Psychological Line preserves exact 33.333333% and genuine 0%.
- Chromium verifies 33.333333% and 50% in independently configured panes and exports exact values and blank warmup fields. Versions 75 and 76 restore the original imported bars and saved Price Volume Trend.

[Vertical Horizontal Filter and Psychological Line](chart-workspace.md#vertical-horizontal-filter-and-psychological-line)

## 0.259.0 · Export equity concentration comparisons

- The offline CSV contains both UTC cutoff pairs, exact marks and percentage weights, and independent states for absent equity and unavailable marks. The USD BETA-001 correction is `-2071349` millionths of a percentage point with rank improvement `0`.
- After the revised close and the later EUR listing, rewinding and downloading at the original cutoffs produces the same bytes.

[Concentration CSV](portfolio-replay.md#export-an-equity-comparison)

## 0.258.0 · Compare portfolio equity cutoffs

- Native Rust and Wasm preserve the original missing mark and the revised USD mark by stable listing ID. At an unchanged effective cutoff, BETA-001 falls from 73.298429% to 71.22708%, a change of −2.071349 percentage points with rank still at 1. Reversing the cutoffs reverses the sign.
- The offline charting terminal retains the pinned effective and knowledge cutoffs during rewind. It distinguishes the delisted USD BETA-001 from the separately added EUR BETA-002 and preserves genuine zero changes across the portable browser upgrade.

[Concentration comparison](portfolio-replay.md#compare-two-equity-cutoffs)

## 0.257.0 · Equity concentration research transports

- The installed Python wheel passes the read-only MCP tool tests and the official MCP client's offline stdio checks. Before the late close, BETA-001 has an unknown mark and rank. Its weight is 73.298429% after the close and 71.22708% after the revision.
- The scoped REST response, WebSocket page and gRPC response agree on currency, gross marks, stable listing IDs, weights and ranks. Rewinding restores the missing USD mark and ticker reuse retains the separate EUR listing.

[Concentration service](local-rest-research.md#equity-concentration) · [Concentration MCP tool](local-mcp-research.md#equity-concentration)

## 0.256.0 · Equity concentration research SDKs

- The installed Python and TypeScript packages reproduce known gross values of 204, 764 and 709 USD as price reports and revisions become visible. Rewinding restores the original missing mark. Both packages keep BETA-002 distinct in EUR after the earlier listing delists.
- The native CLI rejects malformed frames and invalid CSV byte lengths. The Python reader checks that the received cutoffs, ranks and weights reconcile with each ordered currency group.

[Equity concentration SDKs](portfolio-replay.md#equity-concentration-sdks)

## 0.255.0 · Point-in-time portfolio equity concentration

- At the fixed 14:10 UTC effective cutoff, the original mark leaves BETA-001 without rank. The late 14:12 report puts it first at 73.298429% of known USD gross. The 14:16 revision changes its weight to 71.22708%. Rewinding restores the original missing mark.
- At 14:45 UTC, BETA-002 has 100% of known EUR equity. BETA-001’s delisting receivable stays in the existing currency subtotal. Native tests also check equal magnitudes, signed values and undefined weights on zero gross.

[Equity concentration](portfolio-replay.md#equity-concentration)

## 0.254.0 · Price Volume Trend and ADX Rating

- Native and Wasm fixtures verify exact signed volumes and a contribution wider than a signed 64-bit integer. A zero prior close leaves a gap, and the next available contribution resumes the prior subtotal.
- ADX Rating waits for two available ADX values. Rust and Wasm reproduce 32.8125% on the signed fixture and preserve a true zero on flat observations.
- The offline browser verifies independent settings, signed CSV values, and version 74 and 75 restoration with both Fibonacci anchors retained.

[Price Volume Trend and ADX Rating](chart-workspace.md#price-volume-trend-and-adx-rating)

## 0.253.0 · Fibonacci circles

- Native and Wasm fixtures verify nine ratios and signed backwards time, including an elapsed offset of −21 seconds and a price of −1.876 at 0.236×. Coincident anchors are rejected, and pure horizontal and vertical projections keep exact amounts.
- Chromium verifies concentric radii in both panes, zoom behavior, a vertical edit and version 74 restoration. Earlier workspace versions remain readable.

[Fibonacci circles](chart-workspace.md#fibonacci-circles)

## 0.252.0 · Scoped portfolio FX service

- REST reproduces 70, 340 and 362.5 USD at independent cutoffs and returns to 70 USD on rewind. It distinguishes identity conversions from missing rates and retains exact signed 128-bit values.
- WebSocket streams the same two one-row currency pages as REST. gRPC returns the same reciprocal evidence and 278.846154 EUR known subtotal. All three transports reject the formula scope and requests without credentials.
- The service rejects unknown fields, explicit null pagination settings, malformed UTC cutoffs and out-of-range or numeric JSON subtotals.

[Portfolio FX service](local-rest-research.md#portfolio-currency-conversion)

## 0.251.0 · Mass Index and Detrended Price Oscillator

- Rust and Wasm reproduce a Mass Index of 2.863636 on an expanding range, keep undefined flat windows empty, and reconstruct the rolling sum when valid ranges resume. Maximum supported price ranges fit the fixed-point calculation.
- Detrended Price Oscillator emits signed values and an exact zero at the bar where the mean is available. Every observed prefix agrees with the corresponding prefix of the full series.
- The offline browser checks exact CSV values, independent pane periods and restoration of workspace versions 72 and 73 across reload.

[Mass Index and Detrended Price Oscillator](chart-workspace.md#mass-index-and-detrended-price-oscillator)

## 0.250.0 · Read-only portfolio FX over MCP

- The installed local MCP server returns two bounded currency pages and identifies a missing EUR conversion and USD identity conversion at 14:45 UTC. Earlier and revised observations produce exact known totals of 70, 340 and 362.5 USD, and rewinding restores the first page.
- An official MCP client validates the structured result, exact signed 128-bit decimal amounts, reciprocal evidence, and 351.25 USD after moving the effective cutoff forward while holding the observation cutoff fixed. Direct stdio tests also reject file path arguments, numeric instead of decimal-string subtotals, and overflows.

[Portfolio FX via MCP](local-mcp-research.md#portfolio-currency-conversion)

## 0.249.0 · Portfolio FX research SDKs

- The native CLI and installed Python and TypeScript SDKs reproduce known subtotals of 70, 340 and 362.5 USD as FX observations become visible. Rewinding restores 70 USD and the EUR subtotal with its missing rate.
- The SDKs preserve signed 128-bit subtotal precision and quote orientation. The Python package also rejects malformed protocol frames and mismatched result evidence.
- The offline portfolio suite checks 16 current and historical workflows with the same rebuilt Rust calculation.

[Portfolio FX research SDKs](portfolio-replay.md#portfolio-fx-research-sdks)

## 0.248.0 · Point-in-time portfolio FX translation

- Rust and Wasm verify effective and observation cutoffs, late rates and revisions, reciprocal evidence, signed half-tick rounding and the full signed integer range. Missing rates leave their currency subtotal visible without a converted value.
- Offline Chromium verifies the 70, 340 and 362.5 USD subtotals and recovers the earlier 70 USD subtotal on rewind. The inverse quote gives 278.846154 EUR, with the original positions and currency subtotals visible throughout.

[Portfolio FX translation](portfolio-replay.md#portfolio-currency-translation)

## 0.247.0 · Choppiness Index and Stochastic Momentum Index

- Rust and Wasm verify a gap-driven Choppiness value of 200, zero, missing flat windows, signed SMI values, half-tick midpoints and observed prefixes. The SMI signal restarts after a zero smoothed span.
- Offline Chromium checks independent pane periods, signed analysis CSV and restoration of versions 71 and 72 with the prior TWAP drawing intact.

[Choppiness Index and SMI](chart-workspace.md#choppiness-index-and-stochastic-momentum-index)

## 0.246.0 · Scoped portfolio scenario service

- REST verifies authorization, exact seed and path values, cutoff changes and rewind. Invalid fields, numeric seeds, missing complete blocks and unsupported pagination return the expected errors.
- The standalone service verifies that resumed WebSocket pages and the typed gRPC final page match REST, with all three transports requiring a screen credential.

[Portfolio scenario service](local-rest-research.md#portfolio-scenarios)

## 0.245.0 · Local MCP portfolio scenarios

- The installed wheel's stdio tests negotiate MCP, reject numeric or out-of-range seeds and unexpected file paths, and verify five exact paths across three pages while preserving earlier tool behavior.
- The official MCP SDK verifies the output schema, exact decimal strings, equal structured and text results, and block counts of one, four, two and one through cutoff changes and rewind.

[Portfolio scenarios over MCP](local-mcp-research.md#portfolio-scenarios)

## 0.244.0 · Portfolio scenario research SDKs

- The native CLI and both SDKs check five exact paths ending at 99.95 with 0.05% drawdown and 0.05 fees per path. The three-move block count follows a late close and a known membership removal from one to four to two, then rewinds to one.
- The installed Python wheel checks protocol versions, UTF-8 and CSV boundaries, duplicate evidence and truncated output. The packaged TypeScript SDK loads its bundled Wasm and preserves all integer path values.

[Portfolio scenario research SDKs](portfolio-scenarios.md#research-sdks)

## 0.243.0 · Portfolio scenario return blocks

- Rust and Wasm verify that a late close changes the count of eligible two-move blocks from two to five and a known membership removal brings it down to three. A single eligible three-move block preserves the drawdown and fees of its ordered moves and truncates the repeated block at a four-move horizon.
- Offline Chromium tests cutoff changes and rewind, reports unavailable longer blocks, and reproduces the original independent sampling CSV when the block size returns to one.

[Portfolio scenario return blocks](portfolio-scenarios.md#what-each-path-samples)

## 0.242.0 · Anchored TWAP

- Rust and Wasm check an anchor at an exact source observation, irregular intervals, signed half-tick rounding, absence before elapsed time and the full supported price and time ranges. Each observed prefix matches the corresponding portion of the full calculation.
- Offline Chromium checks the signed value and elapsed seconds, rejects a missing source timestamp, compares recorded and rolled exports, and restores versions 70 and 71 with the scatter pane retained.

[Anchored TWAP](chart-workspace.md#anchored-twap)

## 0.241.0 · Close and volume scatter

- Offline Chromium measures the signed close and volume coordinates, checks selection among equal-volume points, and verifies linked UTC, keyboard traversal and a zero-volume axis.
- The fixture covers rolled volume, exact chronological CSV including overlapping points, and restoration of versions 69 and 70 with earlier study preferences retained.

[Close–volume scatter](chart-workspace.md#close-and-volume-scatter)

## 0.240.0 · Percentage Price Oscillator and normalized ATR

- Rust and Wasm verify each observed prefix, signed denominators, a zero slow EMA and recovery of the PPO signal after that gap. A zero close leaves normalized ATR unavailable, while a nonzero close and zero range return 0%. Wide results remain exact beyond signed 64-bit bounds.
- Offline Chromium checks exact signed CSV, separate pane periods, and restoration of versions 68 and 69 with earlier settings retained.

[PPO and normalized ATR](chart-workspace.md#percentage-price-oscillator-and-normalized-atr)

## 0.239.0 · Piercing and Dark Cloud Cover

- Rust and Wasm verify signed gap and midpoint boundaries, inclusive observation times, missing intervals and session resets. Rust also checks half-tick comparisons at both fixed-point price limits.
- Offline Chromium verifies the early-close cutoff, deterministic rewind, deduplicated inbox entries and exported OHLCV for both observed candles.

[Piercing and Dark Cloud Cover](candlestick-patterns.md#piercing-and-dark-cloud-cover)

## 0.238.0 · Economic release service transports

- Native service tests verify formula-scope admission, independent release and knowledge cutoffs, exact decimal ticks and revision chains split across REST and resumable WebSocket pages.
- The typed gRPC result matches REST, retains optional fields and works with a managed formula credential over TLS. The standalone service smoke test checks the revision cutoff and rewind over loopback TCP.

[Economic release calendar](local-rest-research.md#economic-release-calendar)

## 0.237.0 · Economic releases over MCP

- The installed Python wheel and official MCP client verify independent publication and observation cutoffs, exact schedule and frozen forecast evidence, and a revision chain split across three pages.
- Read-only schema annotations, exact signed decimal strings, unavailable values, rejected path arguments and a deterministic rewind are checked over standard input and output.

[Economic releases over MCP](local-mcp-research.md#economic-releases)

## 0.236.0 · Economic release calendar SDKs

- Rust and the packaged SDKs use the synthetic browser fixture to verify independent cutoff equality, rescheduled events, a frozen pre-release forecast and recovery after an out-of-order observation.
- The native process, TypeScript and the installed Python wheel preserve a signed amount of `-9007199254740993` millionths and the exact superseded record ID. Tests also verify an empty earlier cutoff and malformed native responses.

[Economic calendar SDKs](macro-calendar.md#research-sdks)

## 0.235.0 · Stochastic RSI and Ultimate Oscillator

- Rust and Wasm verify every observed prefix of a signed fixture, flat ranges, exact weighted values through missing timestamps and genuine zeros. Rust also checks maximum-length windows and fixed-point price bounds.
- Offline Chromium verifies invalid period order, independent panes, exact percentage columns, version 67 compatibility and version 68 restoration.

[Stochastic RSI and Ultimate Oscillator](chart-workspace.md#stochastic-rsi-and-ultimate-oscillator)

## 0.234.0 · Point-in-time opening gaps

- Rust and Wasm check exact signed price differences, UTC provenance, stable observed prefixes and a genuine zero across a missing interval. Changing a candle's own close keeps its opening gap and changes the next observation's basis.
- Offline Chromium verifies rising and falling geometry, empty and zero cutoffs, incomplete rolled buckets, identical exports at the same cutoff and restoration with versions 66 and 67.

[Opening gaps](chart-workspace.md#opening-gaps)

## 0.233.0 · DeMarker and Relative Vigor

- Rust and Wasm check the exact signed series, observed-time gaps, zero denominators, genuine zeros and recovery of the four-value signal after flat bars. Rust also tests candles spanning the fixed-point price bounds.
- Offline Chromium checks exact CSV, per-pane periods and version 66 restore with a version 65 Fibonacci channel preserved.

[DeMarker and Relative Vigor](chart-workspace.md#demarker-and-relative-vigor-index)

## 0.232.0 · Fibonacci channels

- Rust and Wasm check signed offsets at all six ratios, a fractional tick at the width time, a wide price offset and rejection of out-of-range or collinear anchors.
- Offline Chromium measures six parallel clipped rails in a recorded pane and an EquiVolume pane, edits the width from positive to negative, and restores versions 64 and 65.

[Fibonacci channels](chart-workspace.md#fibonacci-channel)

## 0.231.0 · EquiVolume charts

- Offline Chromium measures adjacent widths in the ratio 1:6:3, high-low box heights, direction colors and the exact crosshair UTC time picked from a wide box. The comparison pane follows the linked timestamp.
- Rolled bars use their aggregated 7:3 volume ratio. An all-zero viewport divides the available width evenly. A 1,440-bar dense view retains its price spike. Versions 63 and 64 restore the saved settings and preserve the source history.

[EquiVolume charts](chart-workspace.md#equivolume)

## 0.230.0 · Elder-Ray Index and Coppock Curve

- Rust and Wasm check exact signed Bull Power and Bear Power from a shared EMA, both Coppock change windows, and renewed smoothing after an undefined zero baseline. Fixtures cover values beyond signed 64-bit percentage storage and prefix stability.
- Offline Chromium verifies exact CSV columns including blank warm-up rows, independent pane settings, and workspace versions 62 and 63.

[Elder-Ray and Coppock](chart-workspace.md#elder-ray-index-and-coppock-curve)

## 0.229.0 · Kaufman adaptive average and efficiency ratio

- Rust and Wasm verify signed seed and adaptive values, flat and reversing windows, a gap in the observed timestamps and exact equality across all recorded prefixes. The native fixture accumulates wide path lengths over a near-maximum window.
- Offline Chromium checks separate pane windows, every signed CSV price and bounded ratio, and workspace versions 61 and 62 with the existing Gann box preserved.

[Kaufman studies](chart-workspace.md#kaufman-adaptive-average-and-efficiency-ratio)

## 0.228.0 · Offline upgrades in Chromium, Firefox and WebKit

- All three Playwright Linux x64 engines verified an original build and a replacement fixture with different entry and lazy replay assets. Both caches were present when the update finished installing.
- After the test shut down the server, the original tab still loaded its replay module. Closing it allowed the new build to activate and remove the retired cache. The reopened pane loaded the replacement replay module and retained the imported 14.00 close with the server still stopped.

[Portable browser updates](platforms.md#upgrade-the-portable-browser-terminal)

## 0.227.0 · Firefox and WebKit offline verification

- The Linux x64 package checks exercise Playwright Firefox 159.0 and WebKit 27.2 with the loopback server stopped after cache installation. Both engines reload, import the fixture, read the exact close of 1.234567 and open the cached research view for a February return of +23.4567%.
- The backup file preserves the original CSV bytes, selected instrument and canonical SHA-256. The second browser profile restores it offline and reloads the same quote.

[Firefox and WebKit offline verification](platforms.md#firefox-and-webkit-offline-verification)

## 0.226.0 · Gann box

- Rust and Wasm verify both signed price directions, half-tick rounding, UTC offsets across the epoch, full price bounds and rejection of an invalid division count or insufficient span.
- Offline Chromium measures both price and time grid lines across a source gap, verifies projection in both panes, edits the price direction and division count, and restores versions 60 and 61.

[Gann box](chart-workspace.md#gann-box)

## 0.225.0 · Daily floor pivots

- Rust and Wasm verify each signed level, midnight and pre-epoch boundaries, dates without observations, a missing prior date, exact rounding and prices beyond the source bound.
- Offline Chromium compares recorded and rolled panes, measures the vertical price step, checks the exact analysis CSV and restores workspace versions 59 and 60.

[Daily floor pivots](chart-workspace.md#daily-floor-pivots)

## 0.224.0 · Elder Force Index and Chaikin Volatility

- Rust and Wasm verify observed-bar warm-up, exact signed ratios, wide force values and percentages, zero volume, and a missing zero baseline. Rust checks the 100,000-bar bound.
- Offline Chromium verifies different smoothing and comparison periods in two panes, exact signed CSV and restoration of versions 58 and 59 with the earlier oscillator settings preserved.

[Elder Force Index and Chaikin Volatility](chart-workspace.md#elder-force-index-and-chaikin-volatility)

## 0.223.0 · Native upgrade baseline download recovery

- Downloader fixtures reproduce a DNS error from the native upgrade job, a timeout, an interrupted archive transfer and temporary HTTP errors. They verify the retry limit, the prescribed delay for HTTP 429 and a complete restart after a partial transfer.
- Fixtures verify that the downloader preserves HTTPS redirects, keeps the bearer token on the GitHub API requests and stops on a digest mismatch or permanent failure. A failed check preserves the previous verified package.

[Native upgrade baselines](platforms.md#native-upgrade-baselines)

## 0.222.0 · Monthly returns over WebSocket and gRPC

- Actual loopback WebSocket sessions verify formula credentials, an earlier cutoff, disconnect and resume, late observations, empty evidence and final closure. The signed and zero results match REST.
- Typed gRPC requests verify expected authentication and input errors, exact optional close fields, deliberate zero returns and agreement with the corresponding REST page, including pagination metadata.

[Monthly returns transports](local-rest-research.md#monthly-returns-over-websocket-and-grpc)

## 0.221.0 · Monthly returns over scoped REST

- Local HTTP fixtures and a standalone loopback smoke test verify formula-scope authentication, exact close and return evidence and historical cutoffs. The route also checks origin, bounded pages, malformed fields and invalid dates.
- The local admission fixture verifies that the new endpoint shares capacity with the existing research routes and returns the same retry header while all slots are occupied.

[REST monthly returns](local-rest-research.md#monthly-returns)

## 0.220.0 · Monthly returns over local MCP

- The installed Python wheel advertises a read-only monthly returns tool with input and output schemas. A subprocess fixture negotiates MCP, advances and rewinds the cutoff and verifies exact signed string values, missing close evidence and repeatable page boundaries.
- A wide result survives JSON transport as a decimal string. Malformed tool arguments and a rejected date preserve the initialized connection, and text mirrors the structured page.

[MCP monthly returns](local-mcp-research.md#monthly-returns)

## 0.219.0 · Native and Python monthly returns

- The local Rust command and installed Python SDK use the browser's synthetic calendar history. Fixtures verify exact result parity at both cutoffs, missing and zero baselines, leap-day observations, supported year boundaries and a return wider than 64 bits.
- The native command rejects malformed UTF-8, protocols and cutoffs. Python checks that a truncated or inconsistent response raises an error before returning rows.

[Native and Python monthly returns](chart-workspace.md#native-and-python-monthly-returns)

## 0.218.0 · Vortex and Balance of Power

- Rust and Wasm verify signed price histories, observed-pair warm-up, zero true-range windows, signed one-third rounding, an actual zero and exact Vortex ratios beyond the 64-bit tick range. Rust verifies the maximum history length and rejects invalid bars and periods.
- Offline Chromium checks independent Vortex periods, unsmoothed Balance of Power, blank and zero CSV cells, and restore of both versions 57 and 58 with the Gann fan preserved.

[Vortex and Balance of Power](chart-workspace.md#vortex-and-balance-of-power)

## 0.217.0 · Gann fan

- Native Rust and Wasm verify all nine ratios, signed reference prices, exact half rounding, wide projection prices and rejected degenerate anchors.
- Offline Chromium measures the plotted rays at an interpolated UTC reference point. It checks falling edits, projection in both panes and exact version 57 restore alongside saved version 56 studies.

[Gann fan](chart-workspace.md#gann-fan)

## 0.216.0 · Time-price bracket chart

- Chromium verifies signed bins, duplicate executions contributing one opportunity, grouped gaps, late observations, execution bounds and byte-identical CSV after offline rewind. The plotted opportunities reconcile to the profile built by the same Rust footprint engine.
- A dense fixture checks independent price and time paging. The source remains local, and the chart fits a narrow viewport with an accessible scrollable table.

[Time-price bracket chart](price-profiles.md#time-price-bracket-chart)

## 0.215.0 · UTC monthly returns calendar

- The same synthetic price history drives Rust, Wasm and offline Chromium. It crosses December into January and includes a leap-day close, an empty month, a zero prior close, a flat return and both signs. Rust and Wasm also check ordered input, wide exact returns and bounded calendar ranges.
- Chromium verifies month-to-date and future labels, exact export evidence, byte-identical CSV after rewind, separate usage grants and keyboard focus return. The calendar leaves the saved workspace intact.

[Monthly returns calendar](chart-workspace.md#monthly-returns-calendar)

## 0.214.0 · Weighted, double, triple and Hull moving averages

- Rust and Wasm verify signed warm-up, exact rounding at each stage, prefix stability and period-one identity. An independent direct window scan checks the WMA recurrence, including a full 100,000-bar window at the price limit.
- Offline Chromium checks price-axis drawing, exact readouts and CSV values, independent pane settings and both version 55 and version 56 workspace restore.

[Weighted moving averages](chart-workspace.md#wma-dema-tema-and-hull-moving-average)

## 0.213.0 · Chande Momentum Oscillator and TRIX

- Native Rust and the Wasm bridge verify prefix stability, signed CMO and flat windows. They check each TRIX warm-up stage, exact millionth rounding, a zero baseline and a signed value beyond the 64-bit tick range.
- Offline Chromium verifies independent pane settings, gapped observations, exact CSV output and both version 54 and version 55 restore. The earlier close-distribution selection survives the upgrade.

[Chande Momentum Oscillator and TRIX](chart-workspace.md#chande-momentum-oscillator-and-trix)

## 0.212.0 · Native and Python plugin close series

- The installed Python SDK reproduces the browser's earlier cutoff, later observed close, empty range, exact signed outputs and fresh per-row state through the native executable.
- Native and Python transport fixtures verify the binary module length, protocol version, output row count, UTC order and integer bounds. Aggregate fuel exhaustion returns an error and a later valid run still succeeds. All 29 installed-wheel tests pass on both Python 3.10 and Python 3.12 against the same Linux x64 engine.

[Scalar plugins on observed closes](time-series-language.md#scalar-plugins-on-observed-closes)

## 0.211.0 · Scalar plugins on observed closes

- Native Rust and the Wasm bridge verify inclusive UTC ranges, gaps, signed millionths and independent state across observations. Each program fits the individual fuel budget in the aggregate-limit test. The series is rejected when the program uses too much fuel across the selected closes.
- Offline Chromium verifies the first cutoff, the later close, byte-identical CSV after rewind and the module digest. Separate tests cover automated-use and redistribution grants.

[Scalar plugins on observed closes](time-series-language.md#scalar-plugins-on-observed-closes)

## 0.210.0 · Native and Python scalar plugin conformance

- The local Rust research executable and Python SDK share the same scalar-module fixtures as the browser and TypeScript SDK. The tests preserve the signed 64-bit boundary and exact negative millionth output, isolate module state across calls and recover after rejected imports and exhausted fuel.
- Native process tests reject incompatible protocol versions, an out-of-range input, a missing header and an invalid module without writing a partial result. The 27 installed-wheel tests pass with Python 3.10 and 3.12 against the same Linux x64 release executable.

[Python and native scalar plugins](time-series-language.md#python-and-native-scalar-plugins)

## 0.209.0 · Scalar Wasm plugins

- Native Rust and the browser-facing Wasm bridge use the same fixtures for signed millionths, fresh instance state, denied imports, start sections, floating point, memory growth and fuel exhaustion.
- Offline Chromium checks a local module plus its SHA-256, the full signed input boundary, rejection of host imports, and formula evaluation after a plugin exceeds its fuel budget.

[Scalar Wasm plugins](time-series-language.md#scalar-wasm-plugins)

## 0.208.0 · Close distribution chart

- Rust and Wasm test signed quartile rounding, exact observation times and stable results through all observed prefixes.
- Chromium checks box and whisker geometry, a trailing partial group, incomplete two-minute buckets, exact analysis columns, unchanged OHLCV exports and version 54 mixed-pane restore.

[Close distribution chart](chart-workspace.md#close-distribution-chart)

## 0.207.0 · Private deployment quotas

- A separate TLS client exercises admissions and isolation across credentials in Compose and Kubernetes. It confirms that the quota service keeps the used allowance and continues the audit sequence after restart and restore.

[Private deployment quotas](local-rest-research.md#enable-quotas-in-private-deployments)

## 0.206.0 · Durable research quotas

- The hosted Rust fixture verifies that REST, WebSocket and gRPC spend the same quota per managed credential. Two service processes competing for the final admission produce one accepted request, and a separately issued credential retains its own allowance.
- Restart and audit recovery preserve the consumed allowance. The quota transaction rolls back if it cannot write its audit receipt. A later UTC minute resets the allowance, and a backward clock step retains the recorded window.
- The migration fixture opens a version 2 audit snapshot, upgrades it to version 3 and preserves the receipt sequence.

[Durable research quotas](local-rest-research.md#durable-research-quotas)

## 0.205.0 · Paper matching against recorded depth

- The Wasm and TypeScript SDK fixtures verify later quote eligibility, whole-share fills, price and time priority, repeated size, a sequence gap and matching resuming at a fresh snapshot. The fill receipts identify exact capture sequences above JavaScript’s safe integer range.
- Offline Chromium verifies CSV import and receipt export, reserves of 303.3 after the first fill, cash of 599.6 before recovery, cash of 697.5 after recovery, realized loss of 2.2, cancellation and halt at the same observation time as a depth frame. Rewind reproduces the earlier receipt CSV byte for byte.
- The local 0.204.0 to 0.205.0 portable upgrade preserved the saved quote and replayed the bundled paper controls and depth through recovery and halt while offline.

[Paper depth matching](paper-ledger.md#match-paper-orders-against-recorded-depth)

## 0.204.0 · Recorded trade-side classification

- The Rust fixture verifies strict quote timing across equal timestamps, independent execution and observation cutoffs, exact midpoint ties, quote-age rejection, locked books, gaps and recovery.
- Wasm and the TypeScript SDK preserve capture sequences and both quote stamps. A late trade keeps the earlier quote used at its execution, and a source-reported side survives a depth gap.
- Offline Chromium verifies the full audit, byte-identical export after rewind, unknown volume of 7.75 and cumulative delta changing from −4.500001 to 0.499999 when the late buy enters the footprint.
- The local 0.203.0 to 0.204.0 portable upgrade preserved the saved quote and plotted the classification from the trade and depth CSVs bundled in the new archive.

[Recorded trade classification](recorded-footprint.md#classify-trade-sides-from-recorded-quotes)

## 0.203.0 · Recorded depth sweeps

- Rust fixtures verify that buy and sell sweeps consume best-priced levels first, respect inclusive limits and keep exact signed notional through fractional quantities and large orders. The average price is rounded once, including ties at negative prices.
- Wasm and the packaged TypeScript SDK preserve exact sequence IDs and leave the execution result unavailable through gaps and crossed frames. A synchronized empty snapshot gives a defined zero fill.
- Offline Chromium verifies a partial fill of 3.25, an unavailable estimate through the gap, a recovery notional of −8, a two-level sell at an average of 99.3 and byte-identical CSV after rewind.
- The local 0.202.0 to 0.203.0 portable upgrade preserved the saved quote and reproduced the recorded gap and recovered sweep from the packaged input offline.

[Recorded depth sweeps](recorded-depth.md#simulate-a-depth-sweep)

## 0.202.0 · Paper capital returns

- The Rust and Wasm fixtures verify that two shares held before ex-time earn a 5 USD receivable, and the exactly-at-ex fill falls outside the entitlement. The known pay cutoff credits 5 USD, a later currency correction reverses it and records 6.000002 EUR, and cancellation reverses the foreign payment.
- The walk-forward fixture preserves the earlier training scores and posts the cash from its own test fills. The successor delivery journal resolves the same position receipt when capital return reports are included.
- Offline Chromium verifies CSV import, position and cash receipts, spendable cash, marked receivables, currency corrections and byte-identical export after returning to the earlier cutoffs.
- An offline upgrade from the hosted 0.201.0 archive to the locally built 0.202.0 archive preserved the saved quote and reproduced the USD and EUR cash movements from the packaged input.

[Paper capital returns](paper-corporate-cash.md#paper-capital-returns)

## 0.201.0 · Rights-aware crossing alert export

- Offline Chromium verifies that a threshold or moving-average alert exports its exact rule and observation evidence. The moving-average download matches the fixture sent by the native loopback webhook test.
- Chromium verifies digest mismatch rejection, migration of an existing inbox, preserved deduplication, grant withdrawal from another tab, atomic storage rejection, stale revision rejection, UTC expiry and the restriction captured when the alert was saved.
- The local 0.200.0 to 0.201.0 offline upgrade preserved a legacy crossing and downloaded the matching new event after loading the grant bundled in the archive.

[Crossing alert export](replay-alerts.md#export-crossing-alerts)

## 0.200.0 · Capital return comparison

- Rust verifies the transfer from receivable to cash at the payment cutoff, stable action matching, separate reversal and addition under a currency revision, and changes when either side lacks a known holding or basis.
- Wasm and offline Chromium preserve the exact USD and EUR amounts and keep unavailable amounts distinct from zero. Chromium exports both sides' source evidence and reproduces the original CSV byte for byte after rewind.
- The offline upgrade from the hosted 0.199.0 archive to the locally built 0.200.0 archive preserved the same saved workspace and reproduced both currency movements.

[Compare two cutoffs](portfolio-capital-returns.md#compare-two-cutoffs)

## 0.199.0 · Point-in-time returns of capital

- The Rust fixture covers independent ex-date, payment and observation cutoffs, a delayed holdings correction, a rescheduled payment in another currency, a zero distribution, and missing versus explicit zero holdings and basis.
- Wasm and offline Chromium show the reported 25 USD cash and 5 USD remaining basis, then the revised 24.000008 EUR cash and 15.875007 EUR above basis. Chromium loads returns without a basis or closes file, then adds basis and reproduces the prior export byte for byte on rewind.
- An offline upgrade from the hosted 0.198.0 archive to the locally built 0.199.0 archive preserved the same saved quote and reproduced both capital return results.

[Capital returns](portfolio-capital-returns.md)

## 0.198.0 · Subscription settlement journal

- The Rust fixtures verify selection between simultaneous reports, independence from source row order, and omission of a late revision to an older effective allocation.
- Wasm and offline Chromium post the initial two shares and USD cash debit, reconcile the cash correction to −39.000001 USD, and clear USD before charging 20.125001 EUR. Cancellation reverses the remaining share and EUR balance. Chromium reproduces the first settlement journal byte for byte on rewind.
- A same-profile upgrade between the local 0.197.0 and 0.198.0 archives preserved the saved quote and replayed the complete settlement journal offline.

[Subscription settlement journal](portfolio-rights.md#subscription-settlement-journal)

## 0.197.0 · Reported subscription exercises

- The Rust fixture covers independently observed requests, allocations, settlement revisions and cancellation. It checks invalid quantities, duplicate revisions, missing holdings, above-capacity requests and complete settlement reports supplied without earlier stages.
- Wasm and offline Chromium display the two-share allocation, 38.50 USD reported paid and the later correction to 39.000001 USD with a 0.500001 USD variance. The request at the original expiry remains outside the window known at its request time.
- Chromium accepts the three source CSVs without closes, preserves the prior replay when an upload fails, and reproduces the original settlement export byte for byte after rewind. An offline upgrade from the hosted 0.196.0 archive to the locally built 0.197.0 archive preserved the saved quote and replayed the settlement and revision.

[Exercise, allocation and settlement reports](portfolio-rights.md#exercise-allocation-and-settlement-reports)

## 0.196.0 · Point-in-time subscription rights

- Rust verifies separate announcement, observation, entitlement, opening and expiry cutoffs, a late holdings correction, and an observed cancellation. It checks all three whole-share policies and distinguishes unavailable holdings from explicit zero.
- Wasm and offline Chromium reproduce the original 10/3-share entitlement and 57.75 USD quote, then the revised four-share entitlement and 80.500004 EUR quote. Chromium exercises a rights-only CSV upload and reproduces the original export byte for byte after rewind.
- A same-profile upgrade from the hosted 0.195.0 archive to the locally built 0.196.0 archive preserved the saved chart and replayed both subscription quotes offline.

[Subscription rights](portfolio-rights.md)

## 0.195.0 · Paper successor delivery journal

- Rust verifies that the 4/3-share delivery cites the accepted fill that left four shares before the delisting. A fill observed at the effective delisting is excluded. Rust also verifies the exact net revision for an immediate delivery and an exact reversal when the delivery is rescheduled.
- Wasm and offline Chromium preserve the signed change, delivered balance, source names and receipt ID through the copy of the replay exported at each cutoff. Rewinding reproduces the earlier CSV byte for byte.
- An offline upgrade from the hosted 0.194.0 package to the locally built 0.195.0 package retained the saved 14.00 quote. It posted and reversed 4/3 simulated successor shares against the same accepted fill receipt.

[Paper successor delivery journal](paper-corporate-cash.md#paper-successor-delivery-journal)

## 0.194.0 · Successor delivery ledger

- Rust verifies separate economic and knowledge bounds, delayed terms, a late holding correction, an exact net quantity revision, reversal before a successor switch, and cancellation. Reports beyond the knowledge cutoff preserve the earlier replay.
- Wasm preserves a signed fractional change with a denominator larger than 32 bits. Offline Chromium checks the four fixture postings, both cutoffs, exact CSV numerators and denominators, and byte-identical export after rewind.
- A same-profile upgrade from the hosted 0.193.0 archive to the locally built 0.194.0 archive preserved the saved 14.00 quote and replayed all four stock postings and the 4/3-share paper claim offline.

[Successor delivery ledger](portfolio-replay.md#successor-delivery-ledger)

## 0.193.0 · Paper successor share claims

- Rust checks entitlement strictly before the effective delisting, excludes a fill observed at the boundary, and verifies delayed, delivered, revised, zero and canceled stock terms. An unavailable successor close leaves equity incomplete. The test window values only claims generated by its own simulated fills.
- Wasm verifies the 4/3 share claim and 97.2 USD mark through both the replay and walk-forward interfaces. Stock changes marked equity while the paper cash ledger reconciles independently.
- Offline Chromium uploads the packaged terms, exercises the receipt, missing mark, delivery, revision and cancellation, and reproduces the exact exported evidence after a rewind.
- A same-profile upgrade from the hosted 0.192.0 archive to the locally built 0.193.0 archive preserved the saved 14.00 quote, reopened the replay offline and marked the 4/3-share claim at 97.2 USD.

[Paper successor shares](paper-corporate-cash.md#successor-share-claims)

## 0.192.0 · Point-in-time delisting successor shares

- Rust and Wasm exercise independent delisting, terms, holding and delivery cutoffs. The fixtures check the original 10/3 BETA-002 shares, the revised six ALFA-001 shares, missing terms, an unscheduled delivery and a zero revision. Rust also verifies a cancellation of the underlying delisting.
- Offline Chromium checks the original and revised claims, stable IDs after ticker reuse, separate cash and positions, rewind and validation of a custom CSV. It verifies the catalog survives the rejected and accepted uploads.
- A same-profile upgrade from the hosted 0.191.0 browser archive to the locally built 0.192.0 archive retained the imported chart and replayed six delivered ALFA-001 shares offline.

[Delisting successor shares](portfolio-replay.md#delisting-successor-shares-csv).

## 0.191.0 · Offline portable browser upgrades

- Chromium verifies that an open page can still load its exact replay module offline while the replacement worker waits. It shows the pending update action after the replacement assets are cached.
- Closing the last tab activates the replacement and removes the retired cache. Reopening the same address retains the imported 14.00 close and loads the replacement replay module offline.
- An upgrade from the hosted 0.189.0 archive to the locally built 0.191.0 archive kept the original replay available while the update waited. The reopened profile retained the same quote and displayed the revised 900.000001 EUR parent basis and 300.000001 EUR child basis offline.

[Portable browser upgrades](platforms.md#upgrade-the-portable-browser-terminal).

## 0.190.0 · Point-in-time spin-off cost basis

- The compiled Wasm fixture verifies exact USD and EUR allocations, timing revisions, half-millionth rounding, cancellation and rewind. Each allocation preserves every millionth of the reported total.
- The offline browser fixture verifies the parent and child amounts through independent cutoffs and distinguishes delayed terms from a pending distribution.

[Spin-off cost basis](portfolio-replay.md#spin-off-basis-terms-csv).

## 0.189.0 · Spin-off cash in lieu

- Rust and Wasm fixtures verify the fractional remainder, both settlement dates, currency and rate revisions, whole-share zero settlement, single rounding and cancellation.
- The offline browser fixture compares unavailable terms, receivable and paid amounts across independent cutoffs, then rewinds to the original price and currency.

[Spin-off cash in lieu](portfolio-replay.md#spin-off-cash-in-lieu-csv).

## 0.188.0 · Point-in-time portfolio spin-offs

- Rust and Wasm fixtures distinguish unobserved holdings from reported zero and preserve exact child-share fractions across entitlement, distribution and late holding or terms revisions.
- The offline browser fixture rewinds a cancellation and verifies both stable listing IDs after ticker reuse alongside existing delisting, dividend and ranking replay.

[Portfolio spin-offs](portfolio-replay.md#portfolio-spin-off-csv).

## 0.187.0 · Fibonacci fan

- The browser fixture verifies three exact crossing prices on a signed move and projects the rays through a gap in observed timestamps.
- It changes the direction through an anchor edit, checks clipping and independent pane navigation, and restores the drawing and original history from a version 53 backup.

[Fibonacci fan](chart-workspace.md#fibonacci-fan).

## 0.186.0 · Android APK provenance

- A matching release tag gates the attestation job. The job requires a successful Android build and downloads both APKs by the artifact IDs that build returned.
- Before attestation, the job checks the paired package names and sidecars, the embedded commit, both ELF architectures and 16 KB alignment for ARM64.
- The job verifies both subjects against the repository, hosted workflow, exact source commit and release ref. The debug APKs, checksum sidecars and shared attestation bundle are published together.

[Verify Android debug APK provenance](platforms.md#verify-android-debug-apk-provenance).

## 0.184.0 · Android ARM64 debug package

- CI cross-compiles the Android terminal with the locked NDK, verifies the APK signature and ARM64 ELF machine, and checks both native segment and ZIP alignment for 16 KB pages.
- The package carries its source revision, native dependency inventory and SHA-256 sidecar. The ARM64 artifact has its own name and path.
- The attached-device check runs the existing native workspace acceptance on the ARM64 APK and records the actual Android API level and page size. ARM64 execution and Android distribution signing remain open.

[Android terminal](platforms.md#android-terminal) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.183.0 · Android workspace backup

- The installed APK opens Android's system document picker to save the workspace. The emulator checks cancellation and then saves to Downloads with the original fixture bytes and selected instrument.
- The test reinstalls the exact same APK and confirms that the fresh catalog opens on its sample chart. It selects the backup through the system picker, verifies its checksums and restores the original saved chart.
- The test relaunches the app and checks the exact original OHLCV again. The evidence includes the exported fixture backup and the restored accessibility hierarchy.

[Android terminal](platforms.md#android-terminal) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.182.0 · In-place Android emulator upgrade

- CI downloads the verified 0.177.0 Android APK from the successful workflow for its exact source commit and checks its source revision and ABI.
- Both debug APKs use the same disposable certificate for the upgrade test. The verifier compares every non-signature APK entry with its original, checks both certificates and requires the candidate version code to increase.
- On Android 35 in airplane mode, the baseline imports and reopens the synthetic chart. CI preserves an application document, installs the candidate over the same app, then checks the originally saved quote and document bytes under the installed candidate. The downloadable APK retains the signature from its regular debug build.

[Android terminal](platforms.md#android-terminal) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.181.0 · In-place iPhone and iPad Simulator upgrades

- CI retrieves the 0.178.0 Simulator archive from the successful workflow for its exact source revision and checks the workflow and package digests.
- XCTest imports a synthetic CSV and enables EMA on that earlier app, then proves the same app can reopen the saved workspace. CI places a document in the app’s data container and installs the candidate over the existing app.
- On both devices, CI verifies the exact installed replacement and the preserved document bytes. XCTest checks the saved EMA setting and original OHLCV under the replacement app before the clean-install tests run.

[iOS and iPadOS Simulator](platforms.md#ios-and-ipados-simulator) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.180.0 · iPhone and iPad workspace backup

- The iOS WebView writes terminal-generated downloads to the app's Files folder. The workspace test exports the imported history and selects the resulting backup through Files to verify its checksums.
- CI checks that the backup contains the exact two-row fixture and selected instrument, preserves the file in the separate test app, and confirms that reinstalling the identical binary creates a fresh data container.
- On both simulators, the fresh terminal checks the original chart is absent, selects the preserved backup through Files, confirms the checksum preview and restores the exact original chart. The uploaded evidence includes both restored fixture backups and the XCTest results.

[iOS and iPadOS Simulator](platforms.md#ios-and-ipados-simulator) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.179.0 · iPhone and iPad Files import and recovery

- Each iOS Simulator opens the unchanged terminal build, selects the authorized synthetic CSV through Files, and checks its exact OHLCV in WKWebView.
- The test verifies a TCP connection from the simulator to a runner-local listener before import. CI shuts down the listener, and the simulator must see a refused connection before relaunching the same app and checking the exact persisted chart.
- A separate test app exposes only the fixture file through Files. The simulator artifact contains MarketWeft and its notices. CI retains startup, import and recovery results for each device.

[iOS and iPadOS Simulator](platforms.md#ios-and-ipados-simulator) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.178.0 · iPhone and iPad simulator startup

- The hosted Apple Silicon job builds the same Tauri terminal as an ARM64 Simulator app and records its source and dependency notices in the bundle.
- Fresh iPhone 16 and iPad (A16) profiles install and launch that exact app. XCTest verifies the bundled WebView import action and the exact NVDA OHLCV on each profile.
- The job uploads the tested simulator app, checksum and both XCTest result bundles.

[iOS and iPadOS Simulator](platforms.md#ios-and-ipados-simulator) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.177.0 · Native Android CSV and workspace reload

- The Android 35 x86_64 emulator selects the synthetic CSV from Downloads through the system document picker, then submits the terminal form and compares the chart to the fixture's exact OHLCV.
- The job stops and reopens the same installed application and verifies the chart through the original Android WebView profile. Both UI hierarchies are retained as CI evidence.

[Android terminal](platforms.md#android-terminal) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.176.0 · Android terminal startup

- The hosted Ubuntu x64 job builds the terminal into an x86_64 Android APK from the shared Tauri Rust entry point and bundled frontend.
- The job verifies the debug signature, APK package metadata and native ELF ABI. It installs the APK on an Android 35 emulator, disables networking and checks the terminal chart and CSV action in the system WebView.
- A successful job uploads the tested APK and checksum. The launch, provider and UI hierarchy are available as test evidence.

[Android terminal](platforms.md#android-terminal) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.175.0 · macOS production file picker

- The Intel and Apple Silicon jobs verify the release archive checksum, source revision, bundle signature and executable architecture before launching the app with XCUIAutomation.
- The test opens the native file panel from the visible import form, selects the synthetic CSV and checks the imported chart's exact open, high, low, close and volume.
- The browser suite verifies that six-place prices and fractional volume remain available in the same accessible readout after reload.

[macOS native file picker](platforms.md#macos-native-file-picker) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.174.0 · macOS disk-image build provenance

- The tagged workflow checks the exact Intel and Apple Silicon images from verified hosted runs, including their checksums, mounted application signatures, embedded source commit and Mach-O architectures.
- The workflow attests both images and checks each against the GitHub-hosted signer workflow, full source commit and release tag.

[macOS disk-image provenance](platforms.md#verify-macos-disk-image-provenance) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.173.0 · macOS app upgrades

- The native macOS jobs mount the pinned baseline and candidate images, launch their release bundles at the same installation path and check that the upgrade preserves a user-created file.
- Native test bundles from both revisions reopen one isolated WKWebView profile. The tests seed and verify a close-line chart and exact OHLCV on the baseline, then verify them again on the candidate.

[macOS app upgrades](platforms.md#macos-app-upgrades) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.172.0 · macOS disk images

- The native macOS jobs build a compressed read-only disk image from the verified release bundle on Intel and Apple Silicon.
- The jobs check the image, mount it read-only, verify the Applications shortcut and copy the bundle to an isolated Applications directory. After ejecting the image, they verify the copy's contents, architecture and code signature, then launch the exact copy through Launch Services.
- Each successful job uploads its image and SHA-256 sidecar.

[macOS disk images](platforms.md#macos-disk-images) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.171.0 · macOS application archives

| Check | Evidence |
| --- | --- |
| Bundle identity and reproducibility | Each macOS job packages its release executable twice, compares the ZIP bytes, verifies the extracted ad hoc signature, and checks the Mach-O architecture, bundle metadata, source revision, icon and native dependency records. |
| Launch and CSV | Launch Services starts the extracted release bundle. An independently packaged test build opens WKWebView and verifies the exact shared CSV quote. |

[macOS application archives](platforms.md#macos-application-archives) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.170.0 · Windows installer build provenance

| Check | Evidence |
| --- | --- |
| Installer subjects | The tag job verifies the x64 and ARM64 installers against their SHA-256 sidecars, extracts their recorded Git revision and inspects the bundled desktop executables' PE machine fields. |
| Provenance | GitHub signs the build attestation for both Windows installer digests. The workflow verifies the exact repository, signer workflow, tag and commit before uploading the installers and bundle. |

[Windows installer provenance](platforms.md#verify-windows-installer-provenance) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.169.0 · Windows installer upgrades

| Check | Evidence |
| --- | --- |
| Baseline and installation | Each Windows runner checks the previous installer against its verified GitHub Actions archive and upgrades to the candidate in the same directory. The fixture compares release identity, architecture and the installed candidate bytes. |
| Persisted workspace | The fixture imports synthetic OHLCV, selects a close-line chart and reopens the same profile before and after upgrade. The x64 test uses the installed applications. ARM64 uses test builds of the pinned baseline and candidate sources to inspect the same WebView2 profile. |
| User files | The candidate and uninstaller preserve the user-created marker. Cleanup removes the desktop registration and shortcut. |

[Windows installers](platforms.md#windows-installers) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.168.0 · Windows ARM64 desktop installer

| Check | Evidence |
| --- | --- |
| Reproducible packaging | Windows 11 ARM64 builds two installers from the native release executable, compares their SHA-256 sidecars and checks the installed executable and native dependency notices. |
| Native WebView2 | The installed release opens an isolated WebView2 profile. A separate installer exercises the same CSV through an instrumented ARM64 build and verifies the exact chart values. Only the production installer is uploaded. |
| Uninstallation | The release and test installers remove their files, shortcut and registration while preserving a user-created file. |

[Windows installers](platforms.md#windows-installers) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.167.0 · Windows x64 desktop installer

| Check | Evidence |
| --- | --- |
| Reproducible packaging | The Windows job builds two NSIS installers from the same release executable and compares their SHA-256 digests and sidecars. |
| Clean installation | The fixture verifies the installed executable, source revision, notices, dependency records, uninstall entry and Start menu shortcut, then imports the shared CSV in native WebView2. |
| Uninstallation | The fixture checks that the registered installer files and entries are removed and that a user-created file remains. |

[Windows installers](platforms.md#windows-installers) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.166.0 · Windows 11 ARM64 native build and runtime verification

| Check | Evidence |
| --- | --- |
| Architecture | The Windows 11 job verifies its ARM64 host and native Node.js and Rust. The Windows jobs read the PE machine field in the research engine and desktop executable and compare it to the expected host architecture. |
| Native research SDK | The Windows ARM64 job exercises the built research executable through the shared Python SDK fixture. |
| WebView2 CSV import | A test build of the ARM64 desktop entry point opens a native WebView2 control, imports the shared CSV and verifies its exact candlestick quote. |

[Windows native verification](platforms.md#windows-native-verification) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.165.0 · Windows x64 WebView2 CSV import

| Check | Evidence |
| --- | --- |
| Native app | On Windows Server 2022 x64, the loopback Edge WebDriver opens the built MarketWeft executable with a temporary WebView2 data folder. The fixture checks the embedded Tauri origin and records the runtime version. |
| Exact chart result | The fixture selects the synthetic CSV through the file input and verifies the candlestick chart with open 27, high 30, low 26, close 29 and volume 800. The Ubuntu fixture now also checks the same exact candlestick quote during a fresh import. |

[Windows native verification](platforms.md#windows-native-verification) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.164.0 · macOS WKWebView CSV import

| Check | Evidence |
| --- | --- |
| Native renderer | The macOS jobs open the bundled terminal in an ephemeral WKWebView and drive the visible import form with the shared synthetic CSV. |
| Exact chart result | The probe checks the imported symbol, candlestick canvas, open 27, high 30, low 26, close 29 and volume 800. It fails on a missing chart, an import error or a mismatched quote. |

[macOS native builds](platforms.md#macos-native-builds) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.163.0 · macOS native build verification

| Check | Evidence |
| --- | --- |
| Intel and Apple Silicon | The macOS 15 jobs match the runner and machine architecture and independently inspect the desktop and research engine Mach-O binaries. |
| Python research SDK | Each job exercises the native binary through the Python SDK fixture before publishing its engine artifact. |

[macOS native builds](platforms.md#macos-native-builds) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.162.0 · Ubuntu desktop build provenance

| Check | Evidence |
| --- | --- |
| Package subject validation | Before signing, the workflow checks the package names, architectures, versions, digests and recorded Git commit. The local fixture uses the two published 0.160.0 packages and rejects a different source commit. |
| Release tag workflow | The release-tag job attests both packages after verification and checks each bundle against the exact GitHub workflow, tag, repository and source digest. |

[Ubuntu package provenance](platforms.md#verify-ubuntu-package-provenance) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.161.0 · Ubuntu desktop package upgrades

| Check | Evidence |
| --- | --- |
| Baseline identity | CI pins the successful 0.160.0 workflow, commit and artifact attempt. It validates the downloaded archive and package digests. When the verified archive has expired, it builds the same baseline source commit. |
| Upgrade | Ubuntu x64 and ARM64 install the baseline, import a fixture CSV, save a close-line preference, reopen the profile on the old version, and verify the same profile and exact OHLCV after an APT upgrade. |

[Ubuntu upgrade verification](platforms.md#verify-an-ubuntu-package-upgrade) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.160.0 · Ubuntu desktop packages

| Check | Evidence |
| --- | --- |
| Ubuntu package | CI packages the native amd64 and arm64 executables, checks Debian metadata, dynamic library dependencies, the launcher, attribution and source records, and confirms byte-identical packages for the same executable and revision. |
| Installation | The host installs the package with APT, verifies installed file digests, launches the installed command under X11, and imports a synthetic CSV through the native WebView. |

[Ubuntu desktop package](platforms.md#ubuntu-desktop-package) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.159.0 · Ubuntu Linux ARM64 desktop verification

| Check | Evidence |
| --- | --- |
| Architecture | The hosted runner confirms ARM64 and AArch64, builds the locked Rust and Tauri targets, and checks the desktop ELF machine type. |
| Native WebView | The Ubuntu x64 and ARM64 jobs run the GLib fixture and launch the app under X11. The smoke test exercises the visible import controls and reads an imported synthetic CSV in the chart. |

[Native platform support](platforms.md#linux-native-verification) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.158.0 · Fibonacci time zones

| Check | Evidence |
| --- | --- |
| UTC projections and plot | Chromium verifies ordered anchors, invalid timestamps, clipping at year 9999, exact times across gaps, and vertical lines that follow chart navigation. |
| Workspace backup | A version 51 backup retains both UTC anchors and the source history. The fixture also verifies restoration of an earlier backup and independent comparison-pane navigation. |

[Fibonacci time zones](chart-workspace.md#fibonacci-time-zones) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.157.0 · Fibonacci price extensions

| Check | Evidence |
| --- | --- |
| Signed projection and plot | Chromium verifies rejecting duplicate times and flat moves, labeled positive and negative price projections, common ray origins and horizontal geometry. |
| Workspace backup | A version 50 backup retains all three exact anchors, including a later edit. The test restores both the new drawing and an earlier backup and checks that zooming the primary leaves the comparison viewport in place. |

[Fibonacci price extensions](chart-workspace.md#fibonacci-price-extensions) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.156.0 · Point-in-time sector heatmap comparison

| Check | Evidence |
| --- | --- |
| Rust and Wasm | Comparison fixtures check parity with both standalone heatmaps, exact coverage and contribution after revisions, an empty snapshot and a relisted ID. |
| Chromium | Offline replay verifies missing returns, changed classifications and weights, report timestamps, a preserved result after invalid input, ticker reuse and the phone-width layout. |

[Sector heatmap comparison](sector-heatmap.md#compare-heatmaps-at-two-cutoffs) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.155.0 · gRPC rank comparison

| Check | Evidence |
| --- | --- |
| Protobuf and REST | Integration tests compare typed pages with REST and check optional membership, rank and close fields, exact returns above int64, pagination and credential scope. |
| TLS and managed credentials | The generated gRPC client uses a managed screen credential and compares its page with the matching authenticated WebSocket response. |

[gRPC rank comparison](local-rest-research.md#rank-comparisons-over-grpc) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.154.0 · Resumable rank comparison stream

| Check | Evidence |
| --- | --- |
| WebSocket process | Integration tests compare every stream page with REST, resume from the selected offset, reject an incorrect scope and reconnect after a rejected query. Rows distinguish missing closes, delisting and a reused ticker. |
| TLS and managed credentials | The TLS test uses a managed screen credential and checks the original and revised close ticks from an authenticated WebSocket page. |

[Rank comparison stream](local-rest-research.md#stream-rank-comparisons) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.153.0 · Private REST rank comparison

| Check | Evidence |
| --- | --- |
| REST router | Tests cover credential scopes, bounded pagination, exact close revisions, rank movement and a missing close. |
| Private TLS peer | The Compose verification exercises an authorized container peer, checks two pages and verifies when a late removal becomes visible. |

[REST rank comparison](local-rest-research.md#compare-universe-ranks) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.152.0 · Rank comparison SDKs and MCP

| Check | Evidence |
| --- | --- |
| TypeScript SDK | Public SDK tests check both rank snapshots, close observation revisions and exact tick values through the bundled Wasm. |
| Native wire | Protocol fixtures check both cutoffs, stable listing IDs, membership and close evidence, empty fields and invalid input. |
| Python and MCP | Tests check exact integer decoding, rejected pages, missing closes and stable pagination. The installed-consumer test exercises the actual native executable and checks the complete listing order across pages. |

[Rank comparison APIs](research-universe-screen.md#compare-rank-snapshots) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.151.0 · Point-in-time rank comparison

| Check | Evidence |
| --- | --- |
| Snapshot parity | Rust and Wasm fixtures verify an addition before its target close, an independently known price revision, delayed membership removal and separate identities after ticker reuse. |
| Offline screen and CSV | Chromium verifies rank movement and missing prices, audits the exact close and membership report timestamps, and keeps the last result after an invalid cutoff. |
| Workspace data | Changing the baseline invalidates the old comparison and the local catalog stays intact. |

[Rank comparison](universe-screen.md#compare-ranks-at-two-cutoffs) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.150.0 · Regression channel

| Check | Evidence |
| --- | --- |
| Fixed-point calculation | Fixtures verify exact anchor matching, observation-order spacing across time gaps, maximum residuals, flat windows and the 100,000-bar input limit. |
| Chromium drawing | The fitted line and residual rails share the same source columns. Rewinding before the second anchor withholds the fit, and rolling a flat series preserves the original sample count. |
| Workspace backup | The version 49 drawing restores both source anchors without changing the source history. |

[Regression channel](chart-workspace.md#regression-channel) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.149.0 · Risk/reward drawing

| Check | Evidence |
| --- | --- |
| Fixed-point calculation | The fixtures verify signed long and short levels, halfway rounding, invalid stops and targets, and ratios above the signed 64-bit range. |
| Chromium drawing | Both directions draw risk and reward on opposite sides of the entry. The zone heights agree with the calculated ratio and the other pane retains its viewport. |
| Workspace backup | Browser tests restore an earlier workspace and version 48, then edit a restored plan without changing the source histories. |

[Risk/reward drawing](chart-workspace.md#riskreward-drawing) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.148.0 · Three-anchor pitchfork

| Check | Evidence |
| --- | --- |
| Chromium drawing | The median passes through the exact time and price midpoint across an irregular timestamp gap. Rail slopes agree before and after pan and zoom. Collinear controls are rejected. |
| Workspace backup | Version 47 restores three signed data points and draws the three rays after reload. Version 46 restores an earlier workspace with an anchored VWAP drawing. The comparison viewport stays independent. |

[Pitchfork](chart-workspace.md#pitchfork) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.147.0 · Anchored VWAP drawing

| Check | Evidence |
| --- | --- |
| Rust and WebAssembly | The fixtures verify exact signed typical prices, the observed prefix, no weight on zero-volume bars and cumulative volume above signed 64-bit range. |
| Chromium chart and CSV | Linked panes share an exact anchor. The rolled pane uses the last observed source timestamp and preserves the original weights. CSV keeps the precise fields and rejects a restricted redistribution grant. |
| Workspace backup | Browser tests restore the drawing alongside the unmodified histories and also restore an earlier workspace without the drawing. |

[Anchored VWAP](chart-workspace.md#anchored-vwap) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.146.0 · Confirmed close swings

| Check | Evidence |
| --- | --- |
| Rust and WebAssembly | Tests compare streaming extrema against direct scans, verify signed close ticks, gaps, equal-price ties and every observed prefix. |
| Chromium chart and CSV | The chart and CSV withhold the pivot until confirmation, including one second before the close of a UTC bucket or shortened session bucket. The observed pivot and confirmation timestamps are exported independently. |
| Mixed workspace backup | A version 45 backup restores window settings and its mixed chart types. An earlier version 44 backup restores the original charts and source histories. |

[Confirmed close swings](chart-workspace.md#confirmed-close-swings) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.145.0 · Peak-to-trough drawdown

| Check | Evidence |
| --- | --- |
| Rust and WebAssembly | Tests compare every prefix and verify exact drawdowns, peak ties, recoveries, zero closes and ineligible prices. |
| Chromium chart and CSV | Tests inspect the segmented shading and readouts. CSV evidence preserves the original peak outside the viewport and excludes incomplete aggregate buckets. |
| Workspace backup | A version 44 backup restores the drawdown chart with the original history. An earlier version 43 backup restores its rebased chart. |

[Peak-to-trough drawdown](chart-workspace.md#peak-to-trough-drawdown) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.144.0 · Rebased percent change

| Check | Evidence |
| --- | --- |
| Rust and WebAssembly | Fixtures preserve earlier prefixes, signed bases, zero and missing anchors, half-away rounding and results beyond a signed 64-bit integer. |
| Chromium chart and CSV | Linked panes use independent UTC anchors and keep all return evidence blank before each anchor. The tests reconcile exact returns and withhold incomplete timeframe buckets. |
| Workspace backup | Chromium restores a version 42 backup and both version 43 anchor selections with identical source histories. It also verifies resetting one pane to the first close. |

[Rebased percent change](chart-workspace.md#rebased-percent-change) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.143.0 · High-low band

| Check | Evidence |
| --- | --- |
| Chromium chart | Tests compare the shaded boundaries with the observed high-low wick coordinates. The band and close line split at the gap, including when many observations share a pixel. |
| Workspace backup | Chromium restores both a version 41 workspace and a version 42 workspace with independently saved chart selections and intervals. The source history is identical in both backups. |

[High-low band](chart-workspace.md#high-low-band) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.142.0 · Volume-weighted candles

| Check | Evidence |
| --- | --- |
| Chromium chart | A fixture with volumes 1, 2, 0 and 4 verifies quarter-width, half-width and full-width candle bodies. The zero-volume bar retains its wick. All four wick coordinates match standard candlesticks. |
| Workspace backup | Chromium restores both an earlier version 40 workspace and a version 41 workspace with independent pane chart types. The source history is identical in both backups. |

[Volume-weighted candles](chart-workspace.md#volume-weighted-candles) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.141.0 · Close-change histogram

| Check | Evidence |
| --- | --- |
| Rust and WebAssembly | Fixtures cover exact millionths, signed and zero changes, duplicate timestamps, gaps and identical historical prefixes. |
| Chromium | Tests inspect bar geometry and readouts for gains, losses, zero and missing observations. The CSV identifies both closes for valid changes and leaves changes with incomplete bucket coverage blank. |
| Workspace backup | Chromium restores earlier version 39 data and independently saved version 40 pane intervals without editing the source histories. |

[Close-change histogram](chart-workspace.md#close-change-histogram) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.140.0 · Configurable baseline chart

| Check | Evidence |
| --- | --- |
| Browser chart | Chromium verifies signed, visibly distinct reference levels, a close trace that crosses the reference, and fill clips that meet at that line. |
| Workspace backup | The test verifies exact integer ticks in both panes, validation near the chart price limit, type switches, version 39 reload, and version 38 restoration. |

[Baseline chart](chart-workspace.md#baseline-chart) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.139.0 · Close-area and step-line charts

| Check | Evidence |
| --- | --- |
| Browser chart | Chromium traces the area fill and confirms each step moves vertically at the next observation column, including a gap in the source dates. |
| Workspace backup | The test verifies independent chart selections, the unchanged source series, annotations in the same version 38 backup, and restoration of an earlier two-pane workspace. |

[Close area and step line](chart-workspace.md#close-area-and-step-line) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.138.0 · Resumable webhook receipts

| Check | Evidence |
| --- | --- |
| Interruption and locking | A native receiver holds a request open while another attempt to resume is rejected. After cancellation, the next command records the interrupted slot and delivers with the original event ID, signature and JSON bytes. |
| Identity and attempt budget | The same test rejects a changed event, refuses a terminal receipt, and records the final interrupted slot without sending a fourth request. |

[Resume a pending delivery](local-webhook-delivery.md#resume-a-pending-delivery) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.137.0 · Rights-aware webhook event export

| Check | Evidence |
| --- | --- |
| Browser export | Chromium compares exact candle values and the saved observation time. It verifies later grant withdrawal and expiry, replacement by a same-ID history, and readable earlier records without an export grant. |
| Browser to receiver | Hosted CI passes the browser-downloaded event file to the native webhook command and checks the signed request bytes, stable event ID and delivered receipt from a loopback receiver. |

[Webhook event export](replay-alerts.md#export-a-webhook-event) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.136.0 · Signed HTTPS webhook delivery

| Check | Evidence |
| --- | --- |
| TLS receiver | The native integration test provisions a certificate for an explicit IP, verifies the signed request bytes and checks the persisted HTTPS receipt. |
| Certificate and destination | The tests reject an unrelated trust anchor, a mismatched hostname and an out-of-range port. TLS failures record a single rejection before the receiver handles any HTTP body. |

[Signed webhook delivery](local-webhook-delivery.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.135.0 · Signed loopback webhook delivery

| Check | Evidence |
| --- | --- |
| Local receiver | The Rust integration test returns 503, 429, and 204. It verifies the signature against the exact JSON bytes and checks that every attempt uses the same event ID and body. |
| Receipt and destination | The integration tests verify a query-free persisted receipt, no duplicate command on the same receipt path, and rejection of a non-loopback destination before delivery. |

[Local webhook delivery](local-webhook-delivery.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.134.0 · Candlestick pattern alerts

| Check | Evidence |
| --- | --- |
| Browser inbox | Offline Chromium verifies selected rules, exact current and prior OHLCV values, stable evidence after rewind, a mixed inbox with legacy crossing alerts, and reload. |
| Source permissions | Chromium scans a history with automated use granted and verifies that unconfirmed storage prevents it from saving alert evidence. |

[Candlestick pattern alerts](replay-alerts.md#candlestick-pattern-alerts) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.133.0 · Candlestick pattern replay

| Check | Evidence |
| --- | --- |
| Native and Wasm | Exact fixtures check both engulfing directions, equal-body rejection, the inclusive doji threshold, missing intervals, session resets, and cutoffs one second before each match. |
| Browser replay | Offline Chromium verifies all four discoveries, clearing the visible report at a different step, early-close disclosure, and earlier results after rewind. |
| Source permissions | Chromium denies scans on an imported restricted source and compares persisted catalog data before and after. |

[Candlestick pattern replay](candlestick-patterns.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.132.0 · Price and time range highlights

| Check | Evidence |
| --- | --- |
| Browser chart | Chromium verifies reversed input order, signed price bounds, chart picking, time interpolation, full-axis band geometry, and clipping at the history boundary. |
| Workspace backup | Chromium checks exact version 37 bounds, rejection of a rehashed zero-width range, version 31 restoration, and reload. |

[Price and time ranges](chart-workspace.md#price-and-time-range-highlights) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.131.0 · Chart notes and directional arrows

| Check | Evidence |
| --- | --- |
| Browser chart | Chromium checks blank note validation, exact Unicode labels at interpolated UTC coordinates, and arrowhead direction when the end precedes the start. |
| Workspace backup | Chromium checks version 36 note text and signed endpoints, version 31 restore and reload. |

[Chart notes and directional arrows](chart-workspace.md#chart-notes-and-directional-arrows) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.130.0 · Ellipses and triangles

| Check | Evidence |
| --- | --- |
| Browser chart | Chromium checks opposite corners in reverse order, an interpolated UTC vertex, exact ellipse bounds, and collinear point rejection. |
| Workspace backup | Chromium checks version 35 coordinates, rejection of a rehashed collinear triangle, version 31 restoration, and reload. |

[Ellipses and triangles](chart-workspace.md#ellipses-and-triangles) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.129.0 · Polylines and Fibonacci retracements

| Check | Evidence |
| --- | --- |
| Browser chart | Chromium checks point insertion and removal, consecutive-duplicate rejection, backward time order, chart picking, all seven retracement labels and a negative half-tick tie. |
| Workspace backup | Chromium checks exact ordered points and retracement anchors in version 34, prior version 31 restoration and reload. |

[Polylines and Fibonacci retracements](chart-workspace.md#polylines-and-fibonacci-retracements) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.128.0 · Rectangles and parallel channels

| Check | Evidence |
| --- | --- |
| Browser chart | Chromium verifies reversed rectangle corners, an interpolated UTC channel endpoint, the same signed shift on both edges, and validation of zero height and zero offset. |
| Workspace backup | Chromium verifies exact version 33 prices, times and channel offset, version 31 restore, reload, and rejection of shifted prices beyond the chart bounds. |

[Rectangles and parallel channels](chart-workspace.md#rectangles-and-parallel-channels) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.127.0 · Horizontal rays and trend lines

| Check | Evidence |
| --- | --- |
| Browser chart | Chromium checks a ray starting between observations and extending right, exact signed trend endpoints, cursor picks, zoom reprojection and rejection of identical endpoints. |
| Workspace backup | Chromium checks version 32 export and restore, version 31 compatibility, reload and removal. |
| Offline replay | The application loads the replay module when opened. The service worker precaches it with the other browser assets. The replay cases start offline and verify point-in-time results. |

[Horizontal rays and trend lines](chart-workspace.md#horizontal-rays-and-trend-lines) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.126.0 · Horizontal price lines and vertical UTC markers

| Check | Evidence |
| --- | --- |
| Browser chart | Chromium checks signed price ticks, UTC positions at and between observations, canvas picks, and annotation placement after zoom. |
| Concurrent edits | Chromium checks that both panes share the selected instrument's annotations, edits to different entries are preserved, and a stale edit to the same entry is rejected. |
| Workspace backup | Chromium checks independent entries with the same anchor, version 31 round trips, version 3 measurement restoration, and rejection of unknown instruments, duplicate IDs, and out-of-range coordinates. |

[Price lines and UTC markers](chart-workspace.md#horizontal-price-lines-and-utc-time-markers) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.125.0 · Aroon and Aroon Oscillator

| Check | Evidence |
| --- | --- |
| Native and Wasm | Fixtures cover the latest tied highs and lows, all observed prefixes, signed endpoints, and direct rounding of the oscillator. Native tests compare rolling extrema with direct window scans. |
| Browser chart and export | Offline Chromium checks both scales, tied extrema, blank warm-up values, and the exact research CSV. |
| Workspace | Version 30 stores separate Aroon and Oscillator periods. Version 29 restores its ROC settings. |

[Aroon](chart-workspace.md#aroon-and-aroon-oscillator) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.124.0 · Commodity Channel Index and Rate of Change

| Check | Evidence |
| --- | --- |
| Native and Wasm | Exact vectors cover each observed prefix, signed prices, flat and zero baselines, and returns beyond the signed 64-bit range. Native CCI results match direct window scans and the full 100,000-bar lookback. |
| Browser chart and export | Offline Chromium checks independent signed scales, the zero-baseline path break, all fixture CSV rows and an exact return beyond the signed 64-bit range. |
| Workspace | Version 29 saves separate periods in both panes. Version 28 restores its original DMI settings. |

[CCI and ROC](chart-workspace.md#commodity-channel-index-and-rate-of-change) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.123.0 · Directional Movement System

| Check | Evidence |
| --- | --- |
| Native and Wasm | Fixtures cover every observed prefix, each warm-up, gap-aware true range, exact ties, flat bars and the native source limits. |
| Browser chart and export | Offline Chromium checks the three lines against the common scale, verifies where ADX first appears, and compares every research CSV cell. |
| Workspace | Version 28 restores DI and ADX settings separately in both panes. Version 27 retains its original VWMA settings. |

[Directional Movement System](chart-workspace.md#directional-movement-system) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.122.0 · Money Flow Index and Volume-Weighted Moving Average

| Check | Evidence |
| --- | --- |
| Native and Wasm | Fixtures check each observed prefix, ties in typical price, signed prices, full warm-up, zero-volume windows, and exact results over 100,000 bars at the supported source limits. |
| Browser chart and export | Offline Chromium verifies the fixed MFI scale, VWMA on the price axis, path breaks through a zero-volume window, and every CSV output. |
| Workspace | Version 27 saves independent periods in both panes. Version 26 restores its saved Chaikin settings. |

[MFI and VWMA](chart-workspace.md#money-flow-index-and-volume-weighted-moving-average) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.121.0 · Chaikin studies

| Check | Evidence |
| --- | --- |
| Native and Wasm | Exact fixtures compare rolling volume and independent EMAs, flat bars, observed gaps, zero-volume windows, every earlier prefix, and oscillator values beyond 64 bits. |
| Browser chart and export | Offline Chromium checks the two zero lines, a zero-volume gap in Money Flow, continuous oscillator values and the exact research CSV. |
| Workspace | Version 26 stores independent periods and rejects an invalid EMA ordering. Version 25 restores its saved volume settings. |

[Chaikin studies](chart-workspace.md#chaikin-studies) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.120.0 · Cumulative volume studies

| Check | Evidence |
| --- | --- |
| Native and Wasm | Fixtures verify close ties, flat bars, zero and fractional volume, skipped timestamps, signed half-tick rounding and both signs beyond the signed 64-bit range. |
| Browser chart and export | Offline Chromium verifies two independent volume scales, values from earlier observed bars, every fixture CSV cell, and the final millionth beyond the signed 64-bit range. |
| Workspace | Version 25 saves the per-pane toggles for both studies. Version 24 restores its previous MACD settings. |

[Cumulative volume studies](chart-workspace.md#cumulative-volume-studies) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.119.0 · MACD

| Check | Evidence |
| --- | --- |
| Native and Wasm | Exact vectors compare EMA seeds, signal warm-up, earlier prefixes, both signs of the histogram and differences beyond the source-price magnitude. |
| Browser chart and export | Offline Chromium verifies line and signal warm-up, histogram bars above and below zero, and every research CSV value. |
| Workspace | Version 24 stores three periods separately in both panes and validates the fast and slow ordering. Version 23 still restores its Williams %R study. |

[MACD](chart-workspace.md#macd) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.118.0 · Williams %R

| Check | Evidence |
| --- | --- |
| Native and Wasm | Fixtures verify exact signed positions at both endpoints, earlier observed prefixes, warm-up, flat ranges, range validation and a negative half-tick. |
| Browser chart and export | Offline Chromium checks the −100% to 0% axis, a path break through a flat range, signed readouts and every research CSV value. |
| Workspace | The panes retain separate periods in a version 23 backup, and version 22 preserves its Stochastic settings on restore. |

[Williams %R](chart-workspace.md#williams-r) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.117.0 · Stochastic Oscillator

| Check | Evidence |
| --- | --- |
| Native and Wasm | Exact fixtures compare warm-up and every observed prefix across price extremes, flat windows and recovery, and validate the period bounds. |
| Browser chart and export | Offline Chromium verifies %K and %D on the same 0–100 scale, separate breaks through flat windows and exact CSV values and empty cells. |
| Workspace | Version 22 stores lookback, %K smoothing and %D smoothing separately in each pane. Version 21 still restores its saved Keltner settings. |

[Stochastic Oscillator](chart-workspace.md#stochastic-oscillator) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.116.0 · Keltner Channels

| Check | Evidence |
| --- | --- |
| Native and Wasm | Exact vectors vary the EMA and ATR periods independently, check observed close gaps, and verify warm-up, flat ranges, the full supported source-price span and prefix stability. |
| Browser chart and export | Offline Chromium checks the paths against price-axis bounds, reads exact values on hover and verifies every research CSV cell, including warm-up. |
| Workspace | Version 21 stores both periods per pane. Version 20 restores with its original Donchian settings. The controls reject a zero ATR period. |

[Keltner Channels](chart-workspace.md#keltner-channels) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.115.0 · Donchian Channels

| Check | Evidence |
| --- | --- |
| Native and Wasm | Synthetic OHLC checks missing warm-up rows, a skipped timestamp, repeated extrema, the expiration of highs and lows, both signed half-tick midpoints and every earlier history prefix. Native results match direct window scans. |
| Browser chart and export | Offline Chromium compares the three lines against the price-axis bounds alongside Bollinger Bands and verifies every research CSV value and warm-up cell. |
| Workspace | Both panes retain independent periods in a version 20 backup. A version 19 Bollinger workspace restores with its earlier studies. |

[Donchian Channels](chart-workspace.md#donchian-channels) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.114.0 · Bollinger %B and BandWidth

| Check | Evidence |
| --- | --- |
| Native and Wasm | Fixtures check %B at both bands and outside them, flat and zero-middle windows, signed BandWidth and a value above the i64 limit. Earlier prefixes preserve exact values. |
| Browser chart and export | Offline Chromium checks signed plot scales, path breaks at missing values and the complete decimal in a wider-than-i64 BandWidth export. |
| Workspace | The two studies store separate periods, coexist with the price overlay and restore from a version 19 backup. Version 18 still restores. |

[Bollinger measures](chart-workspace.md#bollinger-b-and-bandwidth) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.113.0 · Bollinger Bands

| Check | Evidence |
| --- | --- |
| Native and Wasm | Fixtures verify population deviation across signed and flat windows, exact half-tick rounding, full-window warm-up, prefix stability and the maximum native history. |
| Browser chart and export | Offline Chromium checks the upper and lower paths against the price axis, exact values at warm-up and a flat window, and typed CSV values for all three bands. |
| Workspace | Independent pane periods restore with ATR settings. A version 17 backup restores its studies. |

[Bollinger Bands](chart-workspace.md#bollinger-bands) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.112.0 · Wilder ATR

| Check | Evidence |
| --- | --- |
| Native and Wasm | A synthetic fixture distinguishes the current high-to-low range from the preceding-close gap. It verifies exact full-window values, the 4,000,000,000-unit signed span and each earlier prefix. |
| Browser chart and export | Offline Chromium checks separate ATR and RSI traces, linked readouts at warm-up and the gap, and exact research CSV values. |
| Workspace | ATR periods are independent for each pane. A legacy RSI-only backup restores and the shared study schema retains both studies. |

[Wilder ATR](chart-workspace.md#wilder-average-true-range) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.111.0 · Wilder RSI

| Check | Evidence |
| --- | --- |
| Native and Wasm | An independent rational reference fixes the first RSI after three changes and each subsequent six-place value. The native checks include signed bounds, flat and one-sided prices and every known prefix. |
| Browser chart and export | Offline Chromium verifies the plotted scale, both panes' exact linked values, and warm-up cells and RSI values in the research CSV. |
| Workspace | Separate 3- and 2-change settings restore with the exact source CSV. The legacy backup still restores. |

[Wilder RSI](chart-workspace.md#wilder-relative-strength-index) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.110.0 · Recorded volume bars

| Check | Evidence |
| --- | --- |
| Native and Wasm | The shared trade fixture fills a bar with one final millionth from a print. A later print fills several bars at one UTC timestamp, contributing exactly its recorded volume. Completed rows are stable at later cutoffs. |
| Browser chart and export | Offline Chromium checks the provisional and completed counts and exact allocated volumes and capture sequences in the CSV. Invalid sizes preserve the last accepted result. |
| Workspace | Primary and comparison volume targets restore independently. The prior range-settings backup still restores. |

[Recorded volume bars](chart-workspace.md#recorded-volume-bars) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.109.0 · Recorded range bars

| Check | Evidence |
| --- | --- |
| Native and Wasm | The shared trade fixture closes at its exact threshold, keeps a delayed gap print and preserves all completed bars when knowledge advances. Total trade count and volume reconcile. |
| Browser chart and export | Offline Chromium checks provisional and completed bars immediately before and at a cutoff, exports the exact gap overshoot and retains the accepted result after invalid input. |
| Workspace | Primary and comparison range sizes persist independently. The old workspace and the new settings backup both restore. |

[Recorded range bars](chart-workspace.md#recorded-range-bars) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.108.0 · Point and Figure chart

| Check | Evidence |
| --- | --- |
| Native and Wasm | The shared $2 box fixture fixes 17 X/O marks in four columns. A move of six price units reverses, a one-tick shortfall leaves the column unchanged, and prior prefixes preserve every box. |
| Browser chart | Offline Chromium inspects the X strokes and O rings, and hover distinguishes a grid level from its observed close. |
| Workspace | The original source CSV, primary box size and Kagi comparison persist and restore. A legacy Kagi workspace backup still restores. |

[Point and Figure](chart-workspace.md#point-and-figure) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.107.0 · Kagi chart

| Check | Evidence |
| --- | --- |
| Native and Wasm | A shared fixture fixes 15 observed moves in six columns. A reversal occurs exactly at its configured size. A one-tick break beyond a prior turning price changes weight, and earlier prefixes reproduce the same segments. |
| Browser chart | Offline Chromium checks five horizontal reversal connectors, thin and thick line geometry, and the UTC and six-place close of two segments in one column. |
| Workspace | A backup restores the Kagi size, the original CSV and a Three Line Break comparison pane. A version 11 backup still restores. |

[Kagi charts](chart-workspace.md#kagi) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.106.0 · Three Line Break chart

| Check | Evidence |
| --- | --- |
| Native and Wasm | A shared fixture fixes 14 output lines. Exact threshold touches are ignored, a one-tick break reverses the chart, and every history prefix reproduces its existing lines. |
| Browser chart | Offline Chromium checks colored rectangles, the precise six-place reversal open and close, and the original UTC source timestamp. |
| Workspace | A mixed Three Line Break and Renko layout restores its source CSV and independent Renko size. A legacy version 10 backup still restores. |

[Three Line Break](chart-workspace.md#three-line-break) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.105.0 · Fixed-size Renko chart

| Check | Evidence |
| --- | --- |
| Native and Wasm | The shared $2 brick fixture fixes ten bricks, including several at a single UTC source time and two near reversals that fall short by one tick. The native test reproduces all earlier bricks from each history prefix and checks the size, order and output limits. |
| Browser chart | Offline Chromium checks rendered direction, hover at repeated timestamps, the empty view for a large brick size, and unchanged source OHLCV export. |
| Workspace | The independent brick size and mixed Renko and line panes survive reload. The browser restores both a legacy Heikin-Ashi backup and the Renko backup with the original CSV. |

[Renko charts](chart-workspace.md#renko) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.104.0 · Heikin-Ashi chart

| Check | Evidence |
| --- | --- |
| Native and Wasm | A shared reference fixes open, high, low and close across intervals with gaps. Native checks cover signed half ticks, input validation and prefix invariance. |
| Browser chart | The rendered candle body matches the fixture's price geometry, the hover readout distinguishes derived and observed values, and CSV export preserves the observed rows. |
| Workspace | Mixed Heikin-Ashi and line panes persist after reload. Browser restores both the legacy OHLC backup and the new backup with the original imported CSV. |

[Heikin-Ashi charts](chart-workspace.md#heikin-ashi) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.103.0 · gRPC American valuations

| Check | Evidence |
| --- | --- |
| Model and transport parity | Loopback gRPC and REST agree on the USD 16.234568 midpoint, the USD 14.171952 price at supplied volatility of 0.25, and explicit zero-volatility mode. |
| Observation and presence | Tests cover the unreleased contract, dividend revisions and cancellation, exact per-share amounts, and the ex, pay and observation times. |
| Scope and bounds | The gRPC endpoint rejects missing credentials, screen credentials, out-of-range steps and nonfinite volatility. |

[American valuations over gRPC](local-rest-research.md#american-valuations-over-grpc) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.102.0 · gRPC option snapshots

| Check | Evidence |
| --- | --- |
| Transport parity | At three effective and known time pairs, loopback gRPC and WebSocket pages match REST row-for-row, including exact strikes, missing bids and the delayed American quote. |
| Presence and scope | Tests establish that explicit zero quote age differs from omission, that out-of-range limits fail, and that formula and screen credentials cannot open option snapshots. |

[Option snapshots over gRPC](local-rest-research.md#option-snapshots-over-grpc) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.101.0 · WebSocket option snapshots

| Check | Evidence |
| --- | --- |
| Credential scope | The loopback WebSocket test rejects unauthenticated upgrades and valid screen credentials. The options credential opens a stream. |
| Resume and parity | The client reads the first page, disconnects, and resumes at the returned offset. Its combined quote rows match the full REST result at both knowledge cutoffs. |
| Replay fields | The earlier stream omits the American contract and shows the exact USD 100 underlying. The revised stream reports USD 100.50 and includes the contract, and missing bids retain their distinct status. |

[Option snapshots over WebSocket](local-rest-research.md#option-snapshots-over-websocket) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.100.0 · REST American option valuations

| Check | Evidence |
| --- | --- |
| HTTP valuation | Standalone loopback requests reproduce USD 14.171952 at 25% and the USD 16.234568 midpoint with both known cash reports. The formula credential is rejected for the valuation route. |
| Point-in-time replay | Router tests verify quote visibility, revisions, exact amounts and UTC provenance, cancellation and replay rewind. A mismatched currency and invalid step count return explicit errors. |
| Native parity | The native and REST paths use the same American valuation method. The Python and MCP suites still reproduce the existing recorded cutoffs. |

[REST American option valuations](local-rest-research.md#american-option-valuations) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.99.0 · Scoped REST option snapshots

| Check | Evidence |
| --- | --- |
| REST replay | The standalone service over loopback TCP exposes exact quote fields, the delayed American contract, the corrected spread and the underlying revision. Offset pages reconstruct the same ordered snapshot. |
| Scope isolation | The integration tests verify missing credentials, rejection of a formula credential for options, rejection of an options credential for formulas, and managed credentials on private TLS. |
| SQLite compatibility | A version 1 credential database stays readable and safely adds the new scope on issuance. Upgrading version 1 audit receipts preserves the prior entries and the next receipt ID. Version 1 audit snapshots still verify and copy. |

[REST option snapshots](local-rest-research.md#option-chain-snapshots) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.98.0 · MCP American option valuations

| Check | Evidence |
| --- | --- |
| Price and IV | The official MCP client validated the installed Python 0.9.0 wheel and reproduced the unchanged USD 16.234568 midpoint before and after the cash revision. A manual 25% input reproduces USD 14.171952 at the revised cutoff. |
| Report provenance | The result preserves exact amounts, ex-date, pay date and observation time. The cancellation drops its report, and replay restores the first report and IV when rewound. |
| Tool errors | The tool exposes the missing-contract status before the first observed quote. It rejects file path fields, invalid volatility and lattice steps and malformed dates. |

[MCP American option valuations](local-mcp-research.md#american-option-valuations) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.97.0 · MCP option snapshots

| Check | Evidence |
| --- | --- |
| Tool discovery | The official MCP client verified the read-only option tool and its schemas against the installed Python 0.8.0 wheel. Formula, screen and financial tools were also present. |
| Cutoffs and prices | The MCP test verifies exact decimal-string strike and bid, the missing bid, the crossed quote and its correction, and the American contract with its distinct quote and observation times. |
| Pagination and errors | The bounded pages reconstruct the unpaged snapshot. Invalid paths, query values and cutoffs return errors, and a subsequent replay still restores the original snapshot. |

[MCP option snapshots](local-mcp-research.md#option-chain-snapshots) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.96.0 · TypeScript option research

| Check | Evidence |
| --- | --- |
| Snapshot replay | The bundled Wasm SDK retains fixed-point bids, checked source times, European analytics and the late American contract cutoff. |
| Valuation replay | TypeScript reproduces continuous-yield and cash-dividend prices and implied volatility, including exact applied amounts and cancellation. Rewinding restores the first reported amount. |
| Offline package | The verification workflow packs and installs the SDK into a separate consumer. That consumer reproduces the USD 16.234568 midpoint and 32.53% IV from the bundled engine. |

[TypeScript option research](../packages/research/README.md#option-snapshots-and-american-valuations) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.95.0 · Native American option valuations

| Check | Evidence |
| --- | --- |
| Continuous-yield lattice | The Python SDK reproduced USD 16.247756 and USD 16.614676 at 25% volatility before and after the underlying revision and preserved the unavailable status before the first American quote. |
| Cash-dividend lattice | The native executable matched browser prices at supplied volatility and solved the same USD 16.234568 midpoint through the first announcement, second report, revision, cancellation and rewind. It retained exact amounts and ex-date and payout provenance. |
| Input and quality checks | Native tests verify crossed or one-sided spreads, a European selection, a mismatched cash currency and an invalid volatility. |

[Native American option valuations](../packages/python-research/README.md#american-option-valuations) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.94.0 · Native option snapshots

| Check | Evidence |
| --- | --- |
| Native parity | Compared native and Wasm outputs over seven replay snapshots. All 56 quote rows matched on exact prices, identities, sources and statuses. The 182 modeled fields agreed within relative or absolute tolerance of 1e-10. |
| Python SDK | The real native executable returned the 20% European IV, the delayed American contract, and the revised underlying. It preserved unavailable analytics and quote statuses and returned an empty snapshot before the first report. |
| Browser | The same mixed exercise-style fixture retained the European analytics, visible American calculations and the late-quote cutoffs in offline Chromium. |

[Native option snapshots](../packages/python-research/README.md#option-chain-snapshots) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.93.0 · American implied volatility with discrete cash dividends

| Check | Evidence |
| --- | --- |
| Solver round trips | Native Rust inverted call and put prices at three volatilities with two off-grid dividends. The tests cover an empty schedule, the exercise boundary and prices below the boundary. |
| Observation cutoffs | Rust and Wasm reproduced one USD 16.234568 midpoint across the first report, revision, cancellation and rewind. Wasm also checked crossed and one-sided quotes. |
| Offline Chromium | The same midpoint displayed 23.82% before the first report, 31.18% with the first report and 32.53% after the revision when both reports were active. Rewinding restored the first report and its IV. |

[Cash-dividend implied volatility](option-chain.md#cash-dividend-implied-volatility) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.92.0 · Discrete cash dividends for American pricing

| Check | Evidence |
| --- | --- |
| Independent prices | Native Rust compared three stochastic prices with published cash-dividend benchmarks. It also checked immediate exercise before off-grid and final dividends on deterministic paths and used an independently evaluated two-step stochastic tree. |
| Point-in-time options | Native Rust and Wasm checked announcement visibility, a replacement amount, same-ex-date distributions, cancellation, and exclusion at the effective ex-date. A mismatched currency yields an explicit error. |
| Offline Chromium | The selected call reproduced the first and revised reports at their observation times and restored the first price after rewinding. The 360-pixel layout retained the source report table. |

[Discrete cash dividends](option-chain.md#discrete-cash-dividends) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.91.0 · American implied volatility

| Check | Observed result |
| --- | --- |
| Independent solve | The 60-digit reference solver gave volatility of 0.249590854657967033 and 0.238200742105657681 at the two observed spots. Rust and Wasm matched both. |
| Replay and quote eligibility | Offline Chromium displayed 24.96% at 14:02 UTC and 23.82% after 14:03 UTC against the same USD 16.234568 midpoint. Rewind restored the earlier result. Native tests rejected stale underlying and option quotes, missing sides and crossed spreads. |
| Lattice and price boundaries | Inversion recovered synthetic call and put inputs, including a one-step grid with a positive feasibility floor. A flat immediate-exercise premium returned unresolved volatility, and an out-of-bound premium returned a separate status. |

[American implied volatility](option-chain.md#american-implied-volatility) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.90.0 · American exercise pricing

| Check | Observed result |
| --- | --- |
| Independent lattice | Native Rust matched independent 60-digit decimal references for American calls and puts. The cases include immediate exercise, positive dividend yield and a negative interest rate. |
| Observation cutoffs | Wasm and offline Chromium hid the American contract before 14:02 UTC. At 25% volatility and 128 steps it priced at USD 16.247756 after the quote appeared and USD 16.614676 after the 14:03 UTC underlying report. |
| Compatibility and validation | European IV and Greeks still passed their existing fixtures. The tests rejected exercise-style changes for a contract ID and out-of-range lattice inputs. |

[American exercise pricing](option-chain.md#american-exercise-pricing) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.89.0 · MCP financial snapshots

| Check | Observed result |
| --- | --- |
| Official client | The official MCP TypeScript client 1.32.2 discovered all three read-only tools and validated the negotiated schema and structured output. Its parsed text result matched the structured response. |
| Exact cutoff results | The client observed three quarters at 14:04:59 UTC, all four at 14:05 UTC, and separate annual and quarterly restatements by 14:22 UTC. The revised P/S was `1500000` millionths and cash flow was `-250000000000005` millionths. |
| Precision and regression | The client retained a 27-digit trailing amount as a string and validated nulls and currency status. Python 3.10 passed 14 SDK and MCP tests, including the existing formula and screen tools and rejection of local file paths. |

[MCP financial snapshots](local-mcp-research.md#financial-snapshots) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.88.0 · Native financial snapshots

| Check | Observed result |
| --- | --- |
| Native and browser parity | The CLI and Python SDK reproduced the three-quarter state at 14:04:59 UTC, the complete four-quarter state at 14:05 UTC and the fourth-quarter restatement at 14:22 UTC. The same fixtures also passed the existing Wasm checks. |
| Exact values and statuses | Python preserved a trailing total above the signed 64-bit range, negative cash flow, missing report fields, gaps, currency mismatches and independent annual multiples. |
| Protocol and regressions | Rust rejected invalid framing, UTF-8 boundaries, unsupported protocol versions and invalid UTC times. The Python 3.10 SDK suite passed against the actual offline Linux executable, including the existing formula and screening paths. |

[Native financial snapshots](../packages/python-research/README.md#financial-snapshots) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.87.0 · Trailing valuation multiples

| Check | Observed result |
| --- | --- |
| Partial quarter coverage | Before the late second quarter arrives, trailing P/E and P/S are unavailable. The latest known common equity already gives 4× P/B. |
| Exact cutoffs and source vintage | The complete quarter set yields 10× P/E, 2× P/S and 4× P/B. The fourth-quarter restatement leaves P/E and P/B unavailable and yields 1.5× P/S. Offline Chromium confirms source IDs and restores the earlier multiples on rewind. |
| Currency and compatibility | The Rust fixtures distinguish mixed quarter currencies from a capitalization currency mismatch. Annual analysis, the Wasm bridge and the public TypeScript SDK preserve the existing annual values. |

[Valuation basis](financial-statements.md#choose-a-valuation-basis) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.86.0 · Quarterly financial replay

| Check | Observed result |
| --- | --- |
| Late observation | Native Rust, the Wasm bridge and offline Chromium reported three quarters before 14:05 UTC and four at the exact late second-quarter observation. Trailing revenue was USD 6,000,000,000.00001. |
| Independent restatements | The annual restatement was available at 14:20 UTC. The fourth-quarter restatement changed trailing revenue to USD 8,000,000,000.00001 and net income to missing at 14:22 UTC. Rewinding reproduced the earlier values. |
| Coverage and compatibility | Gap and currency fixtures returned explicit reasons. The legacy annual format and annual valuation checks still passed. The TypeScript SDK returned the exact quarter IDs and trailing integers from the packaged Wasm. |

[Financial statements](financial-statements.md#quarterly-filings-and-trailing-twelve-months) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.85.0 · Provider replay provenance and CSV

| Check | Observed result |
| --- | --- |
| Source evidence | Offline Chromium matched the displayed CSV digest and signer fingerprint to independent SHA-256 calculations. Replacing the signed source with the replay CSV removed both values. |
| Exact download and cutoff | A granted source exported the two eligible rows with exact observation times and OHLCV. Editing a cutoff without applying it had no effect on the downloaded data or filename. Reimport restored both rows. |
| Permission and absence | A restricted grant blocked the download. At midnight UTC after the last grant day and when the replay had zero observed bars, the download control disappeared. |

[Provider replay CSV](provider-revisions.md#verify-the-source-and-download-the-replay) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.84.0 · Signed provider revision fixtures

| Check | Observed result |
| --- | --- |
| Signature and exact bytes | Offline Chromium accepted the signed fixture after verifying the provider key and exact CSV digest. A changed price and altered grant reference each failed before changing the replay. |
| Identity and rights | A valid signature over a mismatched symbol failed. A fixture with restricted display also failed. A fixture granting display and restricting storage replayed without a catalog write. |
| Grant expiry | The fixture replayed at 23:59:59.999 UTC on the final day and the visible data disappeared at midnight UTC. |

[Signed provider revisions](provider-revisions.md#load-a-signed-provider-revision-fixture) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.83.0 · Bar observation history

| Check | Observed result |
| --- | --- |
| Exact observation cutoff | Native Rust retained the original `10.000001` close, the `10.250001` correction, the 14:06 withdrawal and the `10.400001` replacement in order. Rewinding recovered the earlier history. |
| Withdrawn bar inspection | Offline Chromium displayed the withdrawal even when the chart and replay table had no visible bar. The replacement preserved the earlier reports. |
| Effective cutoff and validation | The 14:01 bar's observation was hidden until the effective cutoff included the bar. A nonexistent calendar date left the last successful inspection available. |

[Bar observation history](provider-revisions.md#inspect-a-bars-observation-history) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.82.0 · Provider chart observation time

| Check | Observed result |
| --- | --- |
| Inspect an earlier bar | Offline Chromium showed the latest candle observed at 14:02 UTC. Moving the crosshair to the earlier, corrected candle showed its 14:04 UTC observation and close of `10.250001`, matching the 14:00 table row. |
| Replacement and rewind | The chart showed the replacement observed at 14:07 UTC. Rewinding the replay recovered the 14:04 UTC observation and its close. |

[Provider replay chart](provider-revisions.md#provider-replay-chart) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.81.0 · Provider replay chart

| Check | Observed result |
| --- | --- |
| Corrections and rewind | Offline Chromium checked the candlestick readout at the original close of `10.000001` and the corrected close of `10.250001`. Rewinding from the replacement restored the earlier close. |
| Withdrawal and replacement | The chart and table were empty at 14:06 UTC. At 14:07 both showed replacement close `10.400001` and volume `100.000003`. |
| Compact layout | The loaded replay chart and table fit a 360-pixel viewport without document overflow. |

[Provider replay chart](provider-revisions.md#provider-replay-chart) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.80.0 · Provider bar withdrawals

| Check | Observed result |
| --- | --- |
| Exact observation | The 14:00 close remains `10.250001` through 14:05:59 UTC. At the 14:06 observation the bar disappears. |
| Replacement and rewind | At 14:07 the replacement appears with a close of `10.400001` and volume of `100.000003`. Rewinding recovers the original version. |
| Robustness | Rust rejected a withdrawal with OHLCV values, an unknown action and a duplicate observation. Offline Chromium replayed the cutoffs and also accepted the earlier CSV format. |

[Provider bar withdrawals](provider-revisions.md#withdraw-and-replace-a-bar) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.79.0 · Provider OHLCV revision replay

| Check | Observed result |
| --- | --- |
| Before and after correction | The 14:00 close changes from `10.000001` to `10.250001` at the 14:04 observation. Moving the knowledge clock backward restores the original close. |
| Late and effective cutoffs | The 14:01 close of `11.750001` appears at its 14:05 observation. Moving the effective cutoff to 14:01 still excludes the 14:02 bar. |
| Boundaries and offline UI | Native Rust checks rejected duplicate, invalid and mixed-identity rows and reproduced the same output with reversed file order. Offline Chromium exercised the same values, invalid file rollback, focus return and a 360-pixel viewport. |

[Provider revision replay](provider-revisions.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.78.0 · Provider key validity windows

| Check | Observed result |
| --- | --- |
| UTC boundary | Chromium rejected a signed fixture at 13:59:59.999 UTC, accepted the same fixture at the inclusive 14:00 activation and rejected it at the exclusive 14:30 retirement. |
| Invalid entries | A nonexistent calendar date and a retirement equal to activation both failed before writing a history. |
| Persistence | Rejected attempts left the catalog intact. Existing registry rotation and backup restore checks continued to pass. |

[Provider key validity windows](provider-history-fixture.md#provider-key-validity-windows) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.77.0 · Provider key registry

| Check | Observed result |
| --- | --- |
| Provider scope | Chromium rejected a fixture if its provider had no key in the registry. A matching signer listed under a different provider also failed before import. |
| Key rotation | Independently signed histories imported with the original and replacement keys while each was authorized. Two overlapping entries selected the replacement key correctly and saved its exact fingerprint. |
| Retired key | After the registry supplied only the replacement key, the prior signature failed and the existing histories stayed intact. |

[Provider key registry](provider-history-fixture.md#provider-key-registry) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.76.0 · Provider verification provenance

| Check | Observed result |
| --- | --- |
| Exact provenance | Chromium showed a public key fingerprint that matched the independent SHA-256 of its DER bytes and the exact fixture CSV digest. |
| Versioned restore | A version 8 workspace backup restored both digests in a separate profile and reproduced the exact backup on export. |
| Altered content | Restore rejected a changed close price even after the workspace and series checksums were recomputed. The original catalog stayed intact because the CSV differed from its recorded provider digest. |

[Provider verification records](provider-history-fixture.md#provider-verification-records) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.75.0 · Signed provider history fixtures

| Check | Observed result |
| --- | --- |
| Independent signature | Chromium verified a P-256 signature generated by Node over the fixture provider, grant and CSV digest. The imported series retained its original grant and CSV. |
| Rejections | A missing key, a different key, a changed provider identifier, an altered permission and an unsigned packet with a key selected all failed before the catalog changed. |
| Compatibility | Version 1 and version 2 fixtures, existing checksums and workspace backups passed their browser regressions. |

[Provider signature verification](provider-history-fixture.md#verify-a-signed-provider-fixture) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.74.0 · Provider CSV integrity

| Check | Observed result |
| --- | --- |
| Independent digest | Chromium accepted a version 2 fixture using SHA-256 calculated independently by Node. Its persisted CSV matched the decoded packet exactly. |
| Corrupted transfer | A malformed digest, one altered closing price and changed line endings each failed before the catalog changed. |
| Compatibility | The version 1 fixture and earlier workspace recovery tests continued to pass. |

[Provider CSV verification](provider-history-fixture.md#verify-the-embedded-csv) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.73.0 · Provider history fixture preflight

| Check | Observed result |
| --- | --- |
| Preflight | Chromium rejected an invalid provider identifier, an empty grant, unconfirmed storage and a missing or expired UTC date before committing a history. |
| Exact cutoff | A packet imported at the last millisecond of its authorized UTC day. At the next midnight, an import with the same grant left the catalog intact. |
| Persistence | The version 7 workspace backup retained the exact provider identifier, grant and permissions. The catalog retained two source bars and their original CSV. |

[Provider history fixtures](provider-history-fixture.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.72.0 · Formula CSV redistribution permission

| Check | Observed result |
| --- | --- |
| Local calculation | A granted automated-use declaration produced an exact value of `1.000001` with each redistribution status. |
| Download permission | Chromium blocked the formula CSV when redistribution was restricted or unconfirmed. An authorized CSV contained the exact time and value. |
| UTC deadline | The displayed result remained visible when the UTC date advanced past the grant. The next download failed, and Chromium recorded exactly one successful CSV download across the test. |

[Formula export permission](source-permissions.md#formula-csv-export) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.71.0 · Formula automated-use permission

| Check | Observed result |
| --- | --- |
| Evaluation authorization | Chromium rejected restricted and unconfirmed automated-use declarations before producing values. A granted history evaluated to the exact close of `1.000001`. |
| UTC deadline | The granted formula ran in the last millisecond of its final UTC day. A retry at the next UTC midnight reported expiration and cleared the previous results. The catalog stayed intact. |
| Compatibility | The existing offline formula test preserved the observed prefix, exact decimal values and CSV export for a legacy history. Chart CSV checks still passed. |

[Formula use permission](source-permissions.md#time-series-formulas) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.70.0 · Chart CSV redistribution permission

| Check | Observed result |
| --- | --- |
| Permission | Chromium blocked chart CSV downloads for restricted and unconfirmed redistribution. A granted history produced the expected six-place OHLCV values. |
| UTC deadline | The last millisecond of the licensed day produced a CSV. The exact next UTC midnight blocked both bars-only and analysis downloads. The workspace backup still included the three histories and their declarations. |
| Compatibility | The comparison pane reimported an earlier history's exported CSV offline. The analysis CSV regression kept the expected signed values, visible range, provenance and overlays. |

[Chart CSV export](source-permissions.md#chart-csv-export) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.69.0 · Structured source permissions

| Check | Observed result |
| --- | --- |
| Import and provenance | Chromium recorded four source permission statuses and a UTC expiry for an imported series. Attempts with explicit display or storage restrictions left the catalog intact. The provenance panel showed the saved declaration. |
| Portable data | A version 7 backup restored the exact source permissions and history in a clean profile. An independently rehashed file with an impossible date failed before data could be replaced. Re-export reproduced the source workspace backup. |
| Existing workspace formats | The catalog regression suite also opened older histories and restored prior workspace backups. |

[Source permissions](source-permissions.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.68.0 · Research readiness

| Check | Observed result |
| --- | --- |
| Capacity and storage | The operations listener reported ready while a slot was free. It returned HTTP 503 under an exclusive SQLite lock, recovered when the lock was released and reported busy while a WebSocket held the only worker. |
| Drain and liveness | SIGTERM changed readiness to draining before the admitted request completed. Liveness stayed healthy while storage was locked, the worker was occupied and shutdown drained the admitted request. |

[Research readiness](local-rest-research.md#research-readiness) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.67.0 · Restore with an expected digest

| Check | Observed result |
| --- | --- |
| Rejected transfer | The CLI rejected a structurally valid SQLite snapshot after a receipt changed its digest. It also rejected a malformed digest. Neither attempt left a database or sidecars at the destination. |
| Successful retry | The original snapshot restored successfully at the same destination with its trusted digest. The Compose drill rejected an incorrect digest before restoring with the independently checked one and continued the receipt sequence. |

[Restore with a SHA-256 digest](local-rest-research.md#restore-with-a-trusted-sha-256-digest) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.66.0 · Portable audit snapshot verification

| Check | Observed result |
| --- | --- |
| Snapshot bytes | The verifier returned the expected schema, length, receipt counts and SHA-256 for an exact backup. The source remained byte-for-byte intact. |
| File and schema errors | The CLI rejected a WAL database, a standalone copy of its main file, a truncated snapshot, unrelated SQLite data and a snapshot with a journal sidecar. |
| Fresh deployment | The network-isolated Compose operator reported the same SHA-256 as the independent digest of the transferred snapshot before restoring it. The destination then continued the receipt sequence. |

[Audit snapshot verification](local-rest-research.md#verify-a-portable-audit-snapshot) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.65.0 · Fresh-volume audit recovery

| Check | Observed result |
| --- | --- |
| Snapshot transfer | The source Compose project exported a consistent SQLite snapshot with six completed receipts. A second project restored it to a new audit volume through a network-isolated operator, then started its own TLS listener. |
| Receipt continuity | The destination preserved all six original rows, including the receipt IDs, timestamps and outcomes. Its authorized peer then added completed receipts 7, 8 and 9. Both snapshots passed SQLite integrity checks. |

[Fresh-volume recovery](local-rest-research.md#recover-audit-in-a-separate-compose-project) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.64.0 · Controlled research shutdown

| Check | Observed result |
| --- | --- |
| Drain | A Linux SIGTERM closed research admission while a WebSocket held the only slot. A new REST request received HTTP 503. The admitted socket returned exactly `10000001` formula ticks before the process exited successfully. |
| Deadline and receipt persistence | With a one-second deadline, the service stopped while a second socket waited for work. The ledger reopened with the first receipt completed and the second unfinished. SQLite integrity checks passed. |

[Controlled shutdown](local-rest-research.md#controlled-shutdown) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.63.0 · Loopback health and metrics

| Check | Observed result |
| --- | --- |
| Listener isolation | Health and metrics are disabled by default. Enabling them creates a separate IPv4 loopback listener. The research port returns 404 for the metrics route. The operations listener rejects an unexpected Host or Origin. |
| Outcomes | The executable reports one completed query, one malformed request, one disconnected WebSocket and one overload denial while the socket holds the sole worker. An exclusive SQLite lock produces one audit write failure. The metrics body contains only the eight defined counters. |
| Restart | A fresh process starts with zero counters. The three audit receipts retain their completed, rejected and interrupted outcomes. |

[Health and metrics](local-rest-research.md#loopback-health-and-metrics) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.62.0 · Private Kubernetes deployment

| Check | Observed result |
| --- | --- |
| Private service | In a disposable Kubernetes cluster, the research container ran as UID 65532 behind a ClusterIP. A separate client pod verified the certificate, token scopes, exact formula and point-in-time universe ranks. |
| Persistent audit | A replacement pod retained the managed credentials and audit volume. The service backed up and restored six completed receipts, then reopened the restored ledger and added three receipts. All nine were complete. |
| Network policy | The manifests include a same-namespace ingress policy for labeled clients. Policy enforcement depends on the cluster's CNI. |

[Private Kubernetes deployment](local-rest-research.md#private-kubernetes-deployment) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.61.0 · Private Docker Compose deployment

| Check | Observed result |
| --- | --- |
| Private startup | The non-root OCI image became healthy on its internal Compose network. A separate client verified the certificate, scopes and point-in-time ranks. The service published zero host ports. |
| Restart and recovery | Restart preserved the credential and audit volumes. After two client passes, the backup and restore each reported six completed receipts. A replacement container reopened the restored database and recorded three more receipts. |

[Private Docker Compose deployment](local-rest-research.md#private-docker-compose-deployment).

## 0.60.0 · Non-root research OCI image

| Check | Observed result |
| --- | --- |
| Archive and native binary | The exporter created an OCI layout for Linux x64. Verification rehashed its manifest, image configuration and layers. After import, the executable digest matched the native package. |
| Runtime permissions | The process ran as UID 65532 with capabilities dropped, a read-only root and no new privileges. A distinct read-only volume supplied the managed credential, and a writable audit volume held the resulting receipt and snapshot. |
| Isolated request | A request inside the isolated container returned exactly `10000001` formula ticks. The service backed up its completed receipt to the external audit volume. |

[Research OCI image](local-rest-research.md#research-oci-image) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.59.0 · Private-interface research

| Check | Observed result |
| --- | --- |
| Separate client over TLS | A second Linux container reached a dedicated private address over an isolated Docker network. It trusted the test certificate and reproduced exact formula ticks and universe ranks before and after BETA’s late price. |
| Access and revocation | The client rejected an untrusted certificate. The server rejected a mismatched authority, an HTTP Origin and the wrong scope. A credential revoked while the server ran failed on the next call. |
| Startup and regression | The native tests reject non-private bindings, wildcard or mismatched authorities, static tokens on private interfaces and startup without TLS. All 27 research integration tests passed on Linux x64. |

[Private-interface research](local-rest-research.md#private-interface-research) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.58.0 · Localhost research TLS

| Check | Observed result |
| --- | --- |
| Trusted connections | A managed formula credential worked across HTTPS REST, secure WebSocket and gRPC over TLS. The WebSocket and gRPC clients received the exact formula result of `10000001` ticks. |
| Certificate and origin | Clients rejected an untrusted certificate and a certificate name mismatch. The HTTPS endpoint rejected an HTTP Origin. |
| Startup boundary | A certificate path without its matching key configuration stopped startup before the process printed a listener address. |
| Native regression suite | All 24 research integration tests passed on Linux x64. |

[Localhost TLS](local-rest-research.md#localhost-tls) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.57.0 · Managed research credentials

| Check | Observed result |
| --- | --- |
| Issuance and scope | The standalone executable issued independent formula and screen credentials. A service started with the credential store alone returned the exact formula result for the formula token and rejected the screen token on the formula route. |
| Expiration and revocation | The running service rejected the revoked token on the next gRPC call and WebSocket upgrade. Moving an unrevoked credential past its expiration denied the next gRPC call. |
| Storage and command bounds | SQLite retained a 32-byte digest and the requested lifetime. The file contained none of the issued bearer strings. Invalid operator inputs preserved absent paths and unrelated database contents. |
| Native regression suite | All 22 local integration tests passed on Linux x64. |

[Managed research credentials](local-rest-research.md#managed-research-credentials) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.56.0 · Shared research admission and replay recovery

| Check | Observed result |
| --- | --- |
| Saturated admission | A real localhost process held three configured WebSocket connections and rejected a fourth upgrade, a REST request and 32 concurrent gRPC calls. REST and WebSocket supplied HTTP 429 and a retry hint, and gRPC returned `ResourceExhausted`. |
| Disconnect and resume | Dropping one stalled socket freed a shared slot. The next gRPC call returned ALFA first at +2%. WebSocket resumed at the returned offset and retained BETA’s missing close and rank. |
| Configuration boundary | Zero, nine and the largest supported integer failed before the service opened an audit database. |

[Concurrency and retries](local-rest-research.md#concurrency-and-retries) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.55.0 · Audit database recovery

| Check | Observed result |
| --- | --- |
| Snapshot during a WAL write | The live source had two committed receipts and a third uncommitted write. The snapshot and restored database contained exactly the two committed receipts. The source accepted its third receipt after the snapshot. |
| Restored state and sequence | The restored service reopened the ledger with receipt 1 complete and receipt 2 unfinished. The next insert received ID 3. Both commands reported two verified receipts, including one unfinished. |
| Destination and source validation | Recovery rejected an occupied destination, a stale SQLite sidecar and a corrupt input. Existing files preserved their bytes and the rejected restore left no partial database. |

[Audit recovery](local-rest-research.md#audit-backup-and-recovery) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.54.0 · Local SQLite research audit

| Check | Observed result |
| --- | --- |
| Scoped receipts and restart | REST retained ordered completion and rejection receipts after reopening the same database. A valid WebSocket stream and invalid gRPC request recorded their transport, scope and outcome. Killing the process after a separate WebSocket upgrade preserved an unfinished receipt. |
| Data boundary | The ledger contains the receipt fields. It contained none of the fixture bearer tokens, formula text or CSV marker. An unauthorized scope attempt added zero rows. |
| Storage failure and ownership | A second connection held a write lock. The research request returned 503 and succeeded after the lock was released. The service rejected an unrelated database and preserved its schema and data. |
| Regression suite | All 16 local research integration tests passed on Linux x64. |

[SQLite audit receipts](local-rest-research.md#sqlite-audit-receipts) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.53.0 · Local gRPC research

| Check | Observed result |
| --- | --- |
| Historical formula over HTTP/2 | A generated Protobuf client paged the observed formula prefix. The last two values remained absent and exactly `14500000` ticks, respectively. |
| Point-in-time screen | The client reproduced ALFA alone before BETA joined, the missing BETA close at the addition, BETA first after the late report and ALFA’s removal once it became known. |
| Exact wide result | A one-tick baseline and the maximum supported close produced the intact decimal string `1999999999999999000000`, above the signed 64-bit range. Missing closes remained absent. |
| Limits and parity | Twelve Linux loopback integration tests passed across gRPC, WebSocket and REST. The gRPC tests reject missing credentials, the wrong scope and a foreign Origin. The existing REST JSON contract retained its null and pagination behavior. |

[gRPC research](local-rest-research.md#grpc-research) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.52.0 · Local WebSocket research

| Check | Observed result |
| --- | --- |
| Resumed formula | A native client obtained `next_offset: 3`, disconnected, and resumed from that offset with the same inputs. The terminal page retained one null and the exact value `14500000`. |
| Point-in-time rank stream | One-row pages preserved ALFA first and BETA unranked at 14:10 UTC. At the 14:12 knowledge cutoff, BETA led and ALFA ranked second. |
| Scope, limits and parity | Four WebSocket integration tests passed against the optimized Linux x64 executable. They covered bearer scopes, the upgrade origin, concurrent stream limits and an invalid-query error. Four REST integration tests and all 21 README editions passed. |

[WebSocket research](local-rest-research.md#websocket-streaming) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.51.0 · Local REST research service

| Check | Observed result |
| --- | --- |
| Exact results over TCP | A standalone Linux x64 process bound an automatically assigned IPv4 loopback port. The formula returned exactly `10000001` ticks. ALFA ranked alone before BETA entered. BETA stayed unranked until its close arrived, then ranked first at +12%. The same effective cutoff removed ALFA as soon as its removal became known. |
| Request and scope controls | Four REST integration tests passed. They cover the loopback authority and origin, bearer scopes, formula nulls and cutoffs, screen provenance, and byte and row limits. |
| Regression suite | All 87 browser, nine Node SDK, four launcher and 42 Wasm tests passed. The native Rust workspace and all 21 README editions passed. |

[Local REST research](local-rest-research.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.50.0 · Point-in-time screening for research clients

| Check | Observed result |
| --- | --- |
| Known-cutoff ranks | Before BETA joins, ALFA ranks alone. At the addition BETA remains unranked while its target close is missing. The late report puts BETA first at +12%, and the correction drops it behind ALFA at +1%. |
| Removals and missing endpoints | ALFA leaves only after its removal is known, the delisted universe is empty, and the relisted BETA remains unranked without a starting close. Rewinding reproduces the earlier snapshot. |
| Exact cross-client output | The native Python SDK, Wasm TypeScript SDK and official MCP client reproduce the terminal fixture. All three preserve an exact return beyond the signed 64-bit range. MCP pagination and structured result validation retain nulls and observation provenance. |
| Regression suite | All 87 browser, nine Node SDK and four launcher tests passed on Windows x64. All 105 native and ten Python tests passed on Linux x64, all 42 Wasm tests passed, and all 21 README editions passed parity. Both SDK packages passed offline installation. |

[Research universe screening](research-universe-screen.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.49.0 · Local MCP formula research

| Check | Observed result |
| --- | --- |
| Client interoperability | The official TypeScript MCP client 1.32.2 connected over stdio, negotiated protocol 2025-11-25, discovered the read-only tool and validated both result pages against the advertised output schema. |
| Exact cutoff and paging | At 14:04 UTC the fixture yields five rows with three unavailable values and a final value of 14.5. Repeated requests reconstruct the same sequence with different page sizes. |
| Errors and limits | The server rejects premature calls, unknown methods and arguments, invalid JSON and oversized frames. A rejected formula leaves the session usable. The installed wheel passes the same subprocess tests. |
| Regression suite | All 87 browser, eight Node SDK and four launcher tests passed on Windows x64. All 42 Wasm and six Python tests passed, and all 21 README editions passed parity. |

[Local MCP research](local-mcp-research.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.48.0 · Python research SDK

| Check | Observed result |
| --- | --- |
| Exact cutoff parity | The Python client and optimized native engine reproduce every prefix of the Rust and Wasm fixture. The full result retains its three unavailable values and ends at 16.833333. |
| Formula scopes | The client reproduces exact missing-value behavior for an ordered function library, rejects ambient fields and negative lags, and leaves no function names available to later requests. |
| Offline installation | A fresh Python environment installed the dependency-free wheel without network access and passed all three tests against the standalone Linux engine. The framing check verifies that an unsupported protocol returns an error without data on standard output. |
| Regression suite | All 87 browser, eight Node SDK and four launcher tests passed on Windows x64. All 105 native and three Python tests passed on Linux x64, all 42 Wasm tests passed, and all 21 README editions passed parity. |

[Python research SDK](../packages/python-research/README.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.47.0 · TypeScript research SDK

| Check | Observed result |
| --- | --- |
| Shared execution | The terminal and SDK use the same TypeScript bridge and Rust Wasm module. The packaged Wasm matches the checked-in terminal binary byte for byte. |
| Numerical agreement | The SDK reproduces every observed prefix in the synthetic formula fixture, including unavailable rows and exact integer millionths. Separate engines and formula calls keep custom function scopes independent. |
| Independent install | A fresh Node project installed the npm tarball offline, imported the public package, loaded the bundled Wasm and verified that close plus one millionth is exactly 10,000,001 ticks. |
| Regression suite | All 87 browser, eight SDK and four launcher tests passed on Windows x64. All 105 native tests passed on Linux x64, all 42 Wasm tests passed, and all 21 README editions passed parity. |

[TypeScript research SDK](../packages/research/README.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.46.0 · Portable strategy function scopes

| Check | Observed result |
| --- | --- |
| Portable replay | A version 2 strategy replay imported in a clean offline browser profile reproduces the original package and ledger CSV byte for byte. The sample ends with 957.8 in cash. |
| Independent candidate scopes | Two walk-forward candidates call the same function name with different definitions. The first training window reports 997.8 and 1,003.4 in equity. The ledger export identifies both definitions by candidate ID. |
| Execution and compatibility | Wasm verifies the exact last recorded-trade receipt, rejects a function that accesses an ambient bar field, and runs the supported CSV sizes together with multiple libraries. Version 1 packages retain their exact export. |
| Regression suite | All 87 browser, six SDK and four launcher tests passed on Windows x64. All 105 native tests passed on Linux x64, all 42 Wasm tests passed, and all 21 README editions passed parity. |

[Formula strategy packages](formula-strategy-packages.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.45.0 · Custom formula functions

| Check | Observed result |
| --- | --- |
| Function scope | Rust and Wasm verify that functions receive explicit inputs and resolve earlier declarations. The compiler rejects ambient bar fields, forward references, recursive calls and excessive expanded work. |
| Exact values | The bundled library reproduces the inline formula, including unavailable rows, and finishes at 14.5 at 14:04 UTC and 16.833333 at 14:05 UTC. |
| Offline evidence | Chromium verifies invalid library recovery, byte-identical CSV rewind, the exported library's SHA-256 and exact file bytes, and catalog preservation. |
| Regression suite | All 86 browser, six SDK and four launcher tests passed on Windows x64. All 105 native tests passed on Linux x64, all 41 Wasm tests passed, and all 21 README editions passed parity. |

[Custom formula functions](formula-functions.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.44.0 · Formula walk-forward validation

| Check | Observed result |
| --- | --- |
| Cutoff discipline | The synthetic example shows zero, one and two completed folds at 14:08, 14:09 and 14:11 UTC. Changing a test price leaves the training scores unchanged and moves the first test equity from 997.4 to 1,000. |
| Training and test accounting | Rising leads the first training window with equity 1,003.4. The test starts with 1,000 cash and an empty portfolio, carries the formula history forward, and ends at 997.4 with 60 in turnover and 2.6 in fees. The recorded-trade test has zero fills because the eligible print arrives after the fold cutoff. |
| Offline audit | Chromium verifies deterministic CSV rewind, cutoff behavior in both execution modes, atomic candidate-package import, shared paper settings and preservation of the workspace catalog. |
| Regression suite | All 85 browser, six SDK and four launcher tests passed on Windows x64. All 102 native tests passed on Linux x64, all 40 Wasm tests passed, and all 21 README editions passed parity. |

[Formula walk-forward validation](formula-walk-forward.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.43.0 · Formula strategy packages

| Check | Observed result |
| --- | --- |
| Versioned validation | Native and Wasm verification reject unknown language and package versions, invalid formulas, out-of-range execution and account settings, unexpected fields and oversized files. |
| Exact round trip | The bundled JSON and test cases retain exact decimal text, execution mode and both formulas. A clean offline Chromium profile reproduces the accepted ledger CSV and strategy JSON byte for byte using the same inputs. |
| Workspace separation | An invalid package preserves the accepted result. Switching to current backtest settings leaves the imported formulas editable and produces the expected change in the replay. The catalog remains unchanged. |
| Regression suite | All 84 browser, six SDK and four launcher tests passed on Windows x64. All 100 native tests passed on Linux x64, all 39 Wasm tests passed, and all 21 README editions passed parity. |

[Formula strategy packages](formula-strategy-packages.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.42.0 · Formula paper backtest

| Check | Observed result |
| --- | --- |
| Signal discipline | Missing conditions remain unavailable, and exit wins when both conditions are nonzero. Later input edits leave earlier evaluations and receipts intact. |
| Paper fills | The 14:05 submission has no fill, the missing 14:06 interval has no volume, and the 14:07 partial fill leaves 969.8. Both execution modes end at 957.8. The recorded tape preserves the exact final capture ID. |
| Offline audit | Chromium verifies both execution sources, syntax failure without losing accepted results, catalog preservation and byte-for-byte CSV rewind. |
| Regression suite | All 83 browser, six SDK and four launcher tests passed on Windows x64. All 99 native tests passed on Linux x64, all 38 Wasm tests passed, and all 21 README editions passed parity. |

[Formula paper backtest](formula-paper-backtest.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.41.0 · Time-series formulas

| Check | Observed result |
| --- | --- |
| Exact and causal evaluation | Native conformance tests cover every prefix of return, SMA, EMA, lowest and highest expressions. The fixtures preserve half-away rounding, divide-by-zero gaps, overflow gaps, exact fractional volume and conditional selection. |
| Grammar and limits | The parser rejects unknown names, forward-looking or dynamic periods, excessive source size, nested expressions and node counts. The evaluator checks its separate expression-row budget. |
| Offline terminal | Chromium imports the synthetic bars offline and verifies 14.5 at the earlier cutoff, 16.833333 after one additional row, unchanged accepted output on invalid input, a phone-width layout and byte-for-byte CSV rewind. |
| Regression suite | All 82 browser, six SDK and four launcher tests passed on Windows x64. All 97 native tests passed on Linux x64, all 37 Wasm tests passed, and all 21 README editions passed parity. |

[Time-series language](time-series-language.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.40.0 · Cross-sectional walk-forward

| Check | Observed result |
| --- | --- |
| Frozen training | Raising a test-window price changes first test equity from 999.1 to 1,023.1 while leaving its training scores intact. A later observed close leaves both completed folds and the earlier candidate ranking intact. |
| Missing marks and coverage | The one-listing candidate earns training equity of 999.3. The two-listing candidate has an unmarked holding at that boundary. The winning test runs with a fresh account and records turnover of 484 and fees of 0.9. |
| Corporate cash and offline export | Wasm verifies an out-of-sample settlement of 500 USD and test equity of 1,015.1. Chromium verifies zero, one and two completed windows, malformed candidate rejection, catalog preservation and byte-for-byte CSV rewind. |
| Regression suite | All 81 browser, six SDK and four launcher tests passed on Windows x64. All 94 native tests passed on Linux x64, all 36 Wasm tests passed, and all 21 README editions passed parity. |

[Cross-sectional walk-forward](cross-sectional-walk-forward.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.39.0 · Recorded trade execution

| Check | Observed result |
| --- | --- |
| Dual cutoff and session | The signal-time print, late pre-signal print and session-close print leave the ledger unchanged. A trade executed at 14:05:20 fills two shares only when the effective cutoff includes it and the receipt at 14:05:30 is known. |
| Exact fills | Five accepted prints reconcile cash from 1,000 to 957.8. The final three shares sell on a print executed at 14:10:10 and known at 14:11:10. Fractional volume, per-order fees, limits and observed-bar expiry use the paper ledger. |
| Offline receipts | Chromium checks the full capture sequence, execution and observation times, exact CSV after rewind, and retention of the accepted result on a malformed import. Wasm accepts an 8 MiB trade file alongside the bar and calendar data. |
| Regression suite | All 80 browser, six SDK and four launcher tests passed on Windows x64. All 92 native tests passed on Linux x64, all 35 Wasm tests passed, and all 21 README editions passed parity. |

[Recorded trade execution](recorded-trade-execution.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.38.0 · Paper corporate cash

| Check | Observed result |
| --- | --- |
| Dividend entitlement | Two shares held before ex-time earn 4 USD. The same-second execution has zero impact on that entitlement. A later report reverses the USD payment and records 6 EUR separately. |
| Delisting proceeds | Four shares retire when the effective delisting becomes known. Missing terms make equity incomplete. The 500 USD receivable moves to cash on the payment date, a revision adds 20 USD, and a cancellation reverses 520 USD and restores the original 463.4 cost basis. |
| Cutoffs and offline export | Tests with different effective and known times withhold future payments. Chromium verifies exact CSV receipts, malformed import rejection, catalog preservation and a byte-for-byte rewind. |
| Regression suite | All 79 browser, six SDK and four launcher tests passed on Windows x64. The native workspace suite passed on Linux x64, all 34 Wasm tests passed, and all 21 README editions passed parity. |

[Paper corporate cash](paper-corporate-cash.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.37.0 · Cross-sectional paper replay

| Check | Observed result |
| --- | --- |
| Historical ranks | Each decision uses exact closes and membership known at that instant. Native tests cover missing prices, late additions and unavailable marks. A late close leaves earlier decisions and receipts intact. |
| Delayed executions | The first cutoff shows one submitted order, no fill, and 484.9 reserved. Two later liquidity rows fill four shares. Executed principal is 462, fees are 1.4, cash is 536.6, and equity is 1,069 at the exact closing mark. |
| Offline export | Chromium checks exact 64-bit liquidity IDs, report column counts, matching CSV on rewind and catalog preservation. Invalid liquidity leaves the accepted replay available. |
| Regression suite | All 78 browser, six SDK and four launcher tests passed on Windows x64. The native workspace suite passed on Linux x64, all 33 Wasm tests passed, and all 21 README editions passed parity. |

[Cross-sectional paper replay](cross-sectional-paper.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.36.0 · Correlated portfolio scenarios

| Check | Observed result |
| --- | --- |
| Joint coverage | The six-interval demo supplies four complete vectors at 14:06 knowledge, six at 14:07 after a late close, and four at 14:08 after a removal. A third listing adds a joint vector only when both of its required closes are known. |
| Exact rebalancing | Opposite moves preserve a 100-unit fixed-weight portfolio without fees. A 100-basis-point fee on one eligible move changes each path to 99.95 with fees of 0.05 and a peak-to-trough drawdown of 0.05%. |
| Offline export | Chromium verifies complete vector and listing counts, a 64-bit seed above the safe JavaScript integer range, allocation validation and exact CSV after rewind. |
| Regression suite | All 77 browser, six SDK and four launcher tests passed on Windows x64. All 84 native tests passed on Linux x64, all 32 Wasm tests passed, and all 21 README editions passed parity. |

[Correlated portfolio scenarios](portfolio-scenarios.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.35.0 · Rolling listing risk

| Check | Observed result |
| --- | --- |
| Exact grid and coverage | A missing B close leaves the first three-interval window with one paired return. An off-grid close remains excluded. The late exact close increases coverage to three pairs at the next observation cutoff. |
| Numerical and membership cases | With all three returns, per-interval volatility is approximately 5.773503% for both synthetic listings and correlation is −1. A constant series has zero volatility and undefined correlation. A late removal reduces the last window to one pair. |
| Offline CSV | Chromium verifies explicit missing metrics, the shared knowledge cutoff, exact sample counts and an export that rewinds byte for byte. An off-grid end leaves the earlier accepted study intact. |
| Regression suite | All 76 browser, six SDK and four launcher tests passed on Windows x64. All 81 native tests passed on Linux x64, all 31 Wasm tests passed, and all 21 README editions passed parity. |

[Rolling listing risk](listing-risk.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.34.0 · Observed volume and time-price profiles

| Check | Observed result |
| --- | --- |
| Distinct opportunities | The negative price bin has two occupied time brackets, even after a late trade adds a third execution. A separate test verifies that occupying a previously untouched bin and bracket adds one opportunity. |
| Exact area selection | At the first cutoff the 70% volume area covers 5 of 6.5 units and the time-price area covers 3 of 4 opportunities. A later cutoff changes the volume area to 13.000001 of 16.600001 with the same time-price counts. Ties prefer lower prices and an exact 75% boundary is tested independently. |
| Offline CSV | Chromium verifies both points of control, full bin data, empty and restored cutoffs, and a 100% area. Invalid targets preserve the earlier data. Rewinding reproduces the same CSV. |
| Regression suite | All 75 browser, six SDK and four launcher tests passed on Windows x64. All 79 native tests passed on Linux x64, all 30 Wasm tests passed, and all 21 README editions passed parity. |

[Price profiles](price-profiles.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.33.0 · Recorded footprint and cumulative delta

| Check | Observed result |
| --- | --- |
| Exact bins | A trade at −0.01 enters the inclusive bin from −0.5 to 0. A trade at 100.5 enters the bin beginning at 100.5. An in-bin sum of 13.000001 includes 3 units of unknown volume and preserves exact millionths. |
| Cutoff replay | The execution window ends at 00:01:00 UTC. Advancing knowledge by one second adds two late observations to earlier buckets and changes the final cumulative delta from −1 to 8.900001. A trade executed after the window stays excluded. Rewinding reproduces the earlier CSV byte for byte. |
| Exact export and range | Native tests preserve a fixed-point volume of 10,000,000,000,000,000,000 ticks. Offline Chromium verifies price-bin totals, exact capture sequences and observation times. An invalid increment leaves the previous result and catalog intact. |
| Regression suite | All 74 browser, six SDK and four launcher tests passed on Windows x64. All 76 native tests passed on Linux x64, all 29 Wasm tests passed, and all 21 README editions passed parity. |

[Recorded footprint](recorded-footprint.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.32.0 · Recorded market depth

| Check | Observed result |
| --- | --- |
| Exact frame replay | The first eligible snapshot appears at 14:00:02 UTC. The next update removes the old best bid and yields a best bid of 99.5 with size 4, and a best ask of 100.25 with size 3.25. Observation and event timestamps remain distinct. |
| Gap and recovery | At 14:00:05 UTC the missing sequence 9007199254740995 suppresses both sides. At 14:00:09 UTC a full snapshot and a same-second update recover a signed bid with size 0.000001. A later crossed book stays unavailable until an explicit empty snapshot resets it. |
| Offline export | CSV preserves sequences above the JavaScript safe integer range, exact level sizes, source labels and the lack of levels during a gap. The ladder limits display to 50 levels per side while export retains all observations. Invalid files preserve the prior view and the saved catalog. |
| Regression suite | All 73 browser, six SDK and four launcher tests passed on Windows x64. All 74 native tests passed on Linux x64, all 28 Wasm tests passed, and all 21 README editions passed parity. |

[Recorded market depth](recorded-depth.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.31.0 · Aligned relative returns

| Check | Observed result |
| --- | --- |
| Exact observations | At the 14:12 UTC cutoff, ALFA returns 2.9412% and BETA has no same-time close. Advancing knowledge one minute reveals BETA's 1.7857% return and a spread of 1.1555 percentage points. |
| Revisions and membership | A later baseline revision changes that spread to −9.9301 percentage points. The 14:20 removal first appears at 14:25. Rewinding knowledge reproduces the earlier CSV byte for byte. A delisted ID stops contributing regardless of ticker reuse. |
| Browser export | Offline Chromium verifies exact dates, listing IDs, quote observation times, spreadsheet-safe source labels, missing fields and full-window export beyond the first 50 rows. The catalog is unchanged. |
| Regression suite | All 71 browser, six SDK and four launcher tests passed on Windows x64. All 72 native tests passed on Linux x64, all 27 Wasm tests passed, and all 21 README editions passed parity. |

[Relative returns](relative-returns.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.30.0 · Portfolio dividend income

| Check | Observed result |
| --- | --- |
| Ex-date entitlement | The first 2.50 USD receivable uses two shares effective before ex. A quantity reported at the ex timestamp does not change that entitlement. The amount is absent before either its effective or observation cutoff. |
| Delisting and ticker reuse | Late delisting evidence removes a post-delisting entitlement. At 14:37 UTC the portfolio shows 7.50 USD in dividend receivables and a separate delisting receivable of 70 USD. The two BETA listings retain separate dividends even when they share a ticker and dividend ID. |
| Payments and revisions | At 14:55 UTC, dividend cash is 5 USD and 8 EUR. A later holding correction changes USD cash to 4. A zero-rate revision removes it. Rewinding knowledge restores the 5 USD result. |
| Regression suite | All 69 browser and six SDK tests passed on Windows x64, 70 native tests passed on Linux x64, 26 Wasm tests passed, and all 21 README editions passed parity. |

[Portfolio replay](portfolio-replay.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.29.0 · Recorded tick bars

| Check | Observed result |
| --- | --- |
| Known prefix | No trades appear before the first observation. At the first cutoff, two trades observed in the same second form one complete bar, with open 5, high 5, low −2, close −2 and exact volume 0.000003. |
| Late trade | A trade executed earlier and observed five seconds later starts a provisional second bar. The complete first bar and its exported values are identical at both cutoffs. |
| Identity and provenance | Capture sequences above the JavaScript safe integer range remain exact in Wasm, chart readouts and CSV. A foreign instrument is rejected without replacing the preceding result. The browser workspace backup manifest is identical before and after tick research. |
| Regression suite | All 68 browser and six SDK tests passed on Windows x64, 68 native tests passed on Linux x64, 25 Wasm tests passed, and all 21 README editions passed parity. |

[Recorded tick bars](recorded-tick-bars.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.28.0 · Session-aware timeframes

| Check | Observed result |
| --- | --- |
| Session opens and DST | With a one-hour source interval and two-hour target, the October 31 bucket opens at 13:30 UTC and the November 3 bucket opens at 14:30 UTC. The first rolls open 5, high 8, low 1, close 7 and volume 0.000003. The second reports one observed source bar out of two. |
| Early close | On November 28 the final bucket runs from 16:30 to 18:00 UTC. It reports one observed bar out of two expected slots, including the final half-hour slot, and identifies the early session. |
| Offline workflow | The research CSV includes bucket close, session open, session kind, source counts and the selected calendar filename. A malformed calendar preserves the preceding chart. Returning to source restores all four bars, and export preserves the original backup manifest. |
| Regression suite | All 67 browser and six SDK tests passed on Windows x64, 66 native tests passed on Linux x64, 24 Wasm tests passed, and all 21 README editions passed parity. |

[Chart workspace](chart-workspace.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.27.0 · Fixed-duration UTC timeframes

| Check | Observed result |
| --- | --- |
| Exact OHLCV | For 60-second source data and a 180-second target, the first bucket has open −1, high 5, low −7, close −1 and volume 1.000002. The complete second bucket has volume 0.300001. Native and Wasm tests also cover signed opens before the Unix epoch and rejection of unaligned timestamps or unsupported durations. |
| Coverage and provenance | The browser exports the three observed buckets with coverage 2/3, 3/3 and 1/3, omits an empty bucket and includes both interval lengths. An invalid duration leaves the current view visible. |
| Original history | The offline workspace switches back from three aggregated bars to all six source bars. Its saved backup manifest compares equal before and after the rollup and CSV download. |
| Regression suite | All 66 browser and six SDK tests passed on Windows x64, 65 native tests passed on Linux x64, 23 Wasm tests passed, and all 21 README editions passed the parity check. |

[Chart workspace](chart-workspace.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.26.0 · OHLC bar chart

| Check | Observed result |
| --- | --- |
| Asymmetric geometry | A bar with open 10, high 21, low 1 and close 15 draws a vertical high-to-low stem. The open tick extends left at 55% of the high-to-low span and the close tick extends right at 30%. The test inspects the chart's Canvas strokes. |
| Range and linked cursor | Zooming and panning the comparison OHLC pane preserves the primary close-line range. The two panes link the hovered timestamp when both contain the same UTC bar. |
| Workspace recovery | Reload and a version 6 backup preserve OHLC. Restoring a version 5 backup restores the earlier close line. A mixed workspace exports separate line and OHLC selections for its two panes. |
| Regression suite | All 65 browser and six SDK tests passed on Windows x64, 63 native tests passed on Linux x64, 22 Wasm tests passed, and all 21 README editions passed the parity check. |

[Chart workspace](chart-workspace.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.25.0 · Close line chart

| Check | Observed result |
| --- | --- |
| Observed closes | The line rises from 10 to 30 and falls to 20 on the three-bar fixture. The browser checks the rendered pixels at all three positions, using OHLC bounds that differ from the closes. Switching chart type preserves the visible range. |
| Exact linked hover | The primary line and comparison candles share the crosshair on June 2. The comparison crosshair stays clear on June 3, when only the primary series reports a bar. |
| Persistence | Reload and a version 5 backup restore the primary pane as a line and the comparison pane as candles. A version 2 backup restores the original candle defaults. |
| Regression suite | All 63 browser and six SDK tests passed on Windows x64, 63 native tests passed on Linux x64, 22 Wasm tests passed, and all 21 README editions passed the parity check. |

[Chart workspace](chart-workspace.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.24.0 · Chart CSV export

| Check | Observed result |
| --- | --- |
| Exact offline reimport | The comparison pane exports both source timestamps as UTC Unix seconds. Signed OHLC values and fractional volumes remain exact through six places. The terminal reimports the file offline. The original source record stays byte-identical. |
| Visible and full ranges | After setting 30 bars and panning earlier in a 36-bar fixture, the visible research download contains the first 30 rows. The All bars variant contains all 36. |
| Indicator alignment and provenance | The first 19 SMA cells remain empty. The twentieth row reports 10.5 and the thirtieth 20.5. The export preserves quoted text, comma-containing source labels, interval, usage grant and adjustment policy, with a leading apostrophe on a formula-like source. |
| Regression suite | All 62 browser and six SDK tests passed on Windows x64, 63 native tests passed on Linux x64, 22 Wasm tests passed, and all 21 README editions passed the parity check. |

[Chart workspace](chart-workspace.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.23.0 · Independent moving-average periods

| Check | Observed result |
| --- | --- |
| Independent calculations | On closes of 10, 14, 20 and 32, the two-bar chart ends at SMA 26.00 and EMA 27.111111. The three-bar chart ends at SMA 22.00 and EMA 23.333334. |
| Warm-up and validation | Both panes show missing values at the first UTC bar. The form rejects a zero period before applying a change. |
| Offline persistence | Reload and a version 4 backup restore recover the custom periods. A version 2 backup restores the legacy periods and overlay settings. |
| Regression suite | All 60 browser and six SDK tests passed on Windows x64, 63 native tests passed on Linux x64, 22 Wasm tests passed, and all 21 README editions passed the parity check. |

[Chart workspace](chart-workspace.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.22.0 · Editable chart measurements

| Check | Observed result |
| --- | --- |
| Exact endpoints | On the two-bar import, a one-second span from −0.000001 to 1.000001 reports a 1.000002 price change and 100000200%. Changing the start to zero leaves the percentage unavailable. An endpoint with no matching UTC bar is rejected. |
| Plot projection and concurrent edits | Cursor selection records both times and prices. Zooming and panning move the rendered line within the plot while the readout and exported endpoint values stay identical. Both panes share a drawing when they display the same instrument. An older open editor cannot overwrite a newer save. |
| Offline persistence | Reload and a version 3 backup restore recover the drawing and linked-chart preferences. Removing the last line returns the two-pane export to version 2. Restoring a version 2 backup recovers its settings and catalog. The imported CSV remains byte-identical. |
| Regression suite | All 59 browser and six SDK tests passed on Windows x64, 63 native tests passed on Linux x64, 22 Wasm tests passed, and all 21 README editions passed the parity check. |

[Chart workspace](chart-workspace.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.21.0 · Linked chart panes

| Check | Observed result |
| --- | --- |
| UTC crosshair linking | NVDA and MSFT share a crosshair on an exact UTC bar. When the comparison instrument has a gap, its pane shows no linked crosshair. The reverse direction follows the same rule. |
| Independent panes | Zooming the primary pane leaves the comparison interval in place. Changing the primary symbol preserves the comparison symbol. Turning off linking leaves hover local to its pane. The panes align on a desktop display and fit a 360 px viewport. |
| Workspace persistence | Reload retains MSFT, its EMA setting and the link toggle. A version 2 backup restores comparison settings into a clean profile. Restoring the older version 1 backup returns to a single pane. |
| Regression suite | All 56 browser and six SDK tests passed on Windows x64, 61 native tests passed on Linux x64, 21 Wasm tests passed, and all 21 README editions passed the parity check. |

[Chart workspace](chart-workspace.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.20.0 · Point-in-time portfolio replay

| Check | Observed result |
| --- | --- |
| Late and revised closes | At effective 14:10 UTC, BETA-001 is unvalued at the same knowledge time. The 14:12 observation increases known USD share value from 204 to 764. The 14:16 correction gives 709 for the same effective time. Rewind recovers the original partial result. |
| Delisting claims | BETA-001 retains its pre-delisting quantity when proceeds are missing. At 14:45, its 70 USD receivable stays separate from 225 EUR of marked shares in BETA-002. The 14:50 USD subtotal is 284, including 70 in delisting cash. |
| Position and currency revisions | A late pre-delisting position correction lowers known USD cash to 64 at 14:58. Revised terms give a 72 EUR receivable and later cash, and an explicit zero correction removes that value. The open holding and the delisted claim remain distinct despite the shared symbol. |
| Regression suite | All 54 browser and six SDK tests passed on Windows x64, 61 native tests passed on Linux x64, 21 Wasm tests passed, and all 21 README editions passed the parity check. |

[Portfolio replay contract](portfolio-replay.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.19.0 · Dated dividend entitlements

| Check | Observed result |
| --- | --- |
| Ex-date selection | ALPHA starts at 100 shares and 25 USD receivable. A same-timestamp holding change and a later sale leave the earlier entitlement intact. BETA independently uses 40 shares and credits 4 EUR. |
| Late corrections | A late **pre-ex** position revision changes ALPHA to 120 and adds 5 USD to the receivable. The revised dividend pays 36 USD. A post-pay position correction to 110 shares reverses 3 USD. The later rate correction leaves 30.80 USD cash. Rewinding restores the older settled and receivable balances. |
| Missing, zero and changed ex-date | Native and Wasm tests distinguish a missing position from reported zero. Native tests move a dividend ex-date at the same cutoff as a position correction and confirm that both observations apply exactly once. |
| Regression suite | All 53 browser and six SDK tests passed on Windows x64, 58 native tests passed on Linux x64, 20 Wasm tests passed, and all 21 README editions passed the parity check. |

[Dividend entitlement contract](cash-dividends.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.18.0 · Split revisions and cancellations

| Check | Observed result |
| --- | --- |
| Effective-time revision | The original split changes the last pre-open close from 106.50 raw to 53.25 adjusted. The 14:10 UTC revision moves the effect to 14:20 and restores the raw prefix until then. |
| Distinct IDs and cancellation | Two IDs compound at 14:20 UTC, so the 14:10 candle closes at 17.833333 adjusted and 53.50 raw. Canceling SPLIT-A at 14:30 leaves SPLIT-B in force and the adjusted close becomes 35.666667. Candles starting on the new effective boundary retain their original basis. |
| Replay and legacy files | Rewinding restores the earlier exact view and keeps source prices and the saved workspace intact. The native suite rejects ambiguous revisions and verifies a withdrawal before the revised effect. The six-column imports and prior dividend and split replays still pass. |
| Regression suite | All 52 browser and six SDK tests passed on Windows x64, 55 native tests passed on Linux x64, 19 Wasm tests passed, and all 21 README editions passed the parity check. |

[Split contract and fixture](corporate-actions.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.17.0 · Point-in-time delisting proceeds

| Check | Observed result |
| --- | --- |
| Effective and known cutoffs | The holding retains ten ordinary shares through the 14:34 UTC knowledge cutoff. At 14:35, the delisting becomes known and the proceeds are unavailable. Terms received at 14:37 establish a 70 USD receivable and a −30% return. |
| Cash and currency revisions | The ledger credits 70 USD at 14:50 and 10 USD at 14:55, reverses 80 USD at 15:01, then credits 90 EUR at 15:04. An observed zero payment at 15:05 reverses 90 EUR. The return remains unavailable when the proceeds and reference close have different currencies. |
| Identity and cancellation | BETA-002 keeps its ordinary shares despite reusing the same symbol. Native tests verify that canceling the original delisting restores ordinary shares and reverses recognized cash. Earlier cutoffs preserve their original postings. |
| Regression suite | All 51 browser and six SDK tests passed on Windows x64, 53 native tests passed on Linux x64, 18 Wasm tests passed, and all 21 README editions passed the parity check. |

[Delisting proceeds contract](delisting-proceeds.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.16.0 · Seeded scenarios

| Check | Observed result |
| --- | --- |
| Default demo | Seed 20250403 with 256 paths, eight moves per path and the 14:11 UTC cutoff gives observed baseline equity of 957.8. Scenario ending equity is 975.1455 at the 5th percentile, 997.6 at the median, and 1020.476924 at the 95th percentile. A total of 145 paths end below starting cash. |
| Seed and cutoff | Repeated inputs preserve every ordered path and percentile. A different seed changes the sampled paths and preserves the observed baseline. Modifying a bar first observable after the cutoff leaves all outputs identical. Wasm accepts the largest unsigned 64-bit seed and rejects the next value. |
| Risk and recovery | A flat fixture keeps starting cash and yields zero drawdown and zero exposure in every path. The browser reproduces the default risk table offline, reports an insufficient horizon and retains its previous valid result. |
| Regression suite | All 50 browser and six SDK tests passed on Windows x64, 50 native tests passed on Linux x64, 17 Wasm tests passed, and all 21 README editions passed the parity check. |

[Scenario contract](seeded-scenarios.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.15.0 · Walk-forward validation

| Check | Observed result |
| --- | --- |
| Complete folds | The 14:08 UTC cutoff shows zero completed folds. At 14:09, the first appears with training ending at 14:07 and testing from 14:08 to 14:09. At 14:11, the second covers 14:10 to 14:11. |
| Training selection | Pair 1:2 ranks first at 1003.4 ending training equity and 2:3 ranks second at 997.8. Changing both first test closes changes its test marks and preserves both training scores and the winner. Ties favor the lower fast window, then the lower slow window. |
| Independent test ledger | Test cash starts at 1000 with zero shares, and every test receipt belongs to the test clock. Later folds preserve the full earlier test trace. The offline panel exposes each fold and rejects repeated candidate pairs. |
| Regression suite | All 49 browser and six SDK tests passed on Windows x64, 48 native tests passed on Linux x64, 16 Wasm tests passed, and all 21 README editions passed the parity check. |

[Walk-forward contract](walk-forward.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.14.0 · Session-aware bar backtest

| Check | Observed result |
| --- | --- |
| Delayed fills | The 14:05 crossover submits a buy and leaves holdings at zero. The missing 14:06 interval leaves the ledger unchanged. The 14:07 close supplies a two-share partial fill and the 14:08 close fills the remainder. |
| Liquidity and fees | The 10% participation cap determines whole-share fill sizes. The default run ends at 957.8 cash with realized loss of 42.2. A 100-basis-point adverse shift prices the first fill at 14.14 and makes the last sale violate its limit. |
| Prefix and import | Tests compare every cutoff's signals, equity marks and paper receipts against a longer run. Changing later quotes leaves the earlier prefix intact. Browser tests cover the offline chart, local import, rewind and unchanged workspace. |
| Regression suite | All 48 browser and six SDK tests passed on Windows x64, 46 native tests passed on Linux x64, 15 Wasm tests passed, and all 21 README editions passed the parity check. |

[Backtest contract and fixture](bar-backtest.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.13.0 · Paper cash and fill ledger

| Check | Observed result |
| --- | --- |
| Cash and reserves | The initial 503 reserve leaves 497 available. A unique four-share partial fill leaves 801.6 cash, 300.6 reserved and 501 available. Fees total 2.4 on the first fill and 0.6 on the second. |
| Position accounting | Selling three shares gives 13 realized profit and a 663.7 cash balance. Native tests reconcile fixed-point cost and profit through partial liquidation and final removal, including a residual millionth. |
| Risk and replay | Tests cover cash, position and exposure caps, insufficient shares, ineligible price time, limit prices, repeated fill IDs, cancellations and halting. Rewinding restores the earlier account and receipt prefix. |
| Regression suite | All 46 browser and six SDK tests passed on Windows x64, 44 native tests passed on Linux x64, 14 Wasm tests passed, and all 21 README editions passed the parity check. |

[Paper ledger contract and fixture](paper-ledger.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.12.0 · Replayable alerts and local inbox

| Check | Observed result |
| --- | --- |
| Exact crossing evidence | The demo has one threshold alert at 14:02. At 14:03 the revised observation crosses the level and the three-sample SMA. A stale report leaves rolling state unchanged. The full replay has eight distinct records. |
| Replay and durability | Two Chromium tabs concurrently save identical replay evidence. One commits eight records and the other commits zero. A rewind and repeat save keep all eight, including after offline reload. |
| Atomicity and retries | Conflicting evidence under the same ID aborts the whole batch. An interrupted write succeeds on the third attempt after two simulated interruptions. Three consecutive interruptions leave existing records intact and stop retrying. |
| Regression suite | All 44 browser and six SDK tests passed on Windows x64. Forty native tests passed on Linux x64 and 13 Wasm tests passed. All 21 README editions passed the parity check. |

[Alert contract and fixture](replay-alerts.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.11.0 · Point-in-time European option chains

| Check | Observed result |
| --- | --- |
| Independent pricing evidence | A 100-strike one-year fixture gives USD 8.827321 and USD 6.866891 for the 20% call and put. Tests compare a separate Gaussian calculation, dividend-adjusted parity and an out-of-the-money tail value. |
| Numerical sensitivity | Native tests invert 54 combinations of strike, expiry, volatility and side, then verify Delta, Gamma, Vega, Theta and Rho by finite differences. |
| Cutoff and invalid quotes | Rust, Wasm and Chromium verify the 14:02 delayed quote, 14:03 underlying update and 14:04 spread correction. One-sided, crossed, stale, expired and out-of-bounds rows retain typed reasons. |
| Offline surface and regressions | Chromium compares April and October IV points, rewinds checks and validates both local files while preserving the catalog. All 41 browser and six SDK tests passed on Windows x64. Thirty-seven native tests passed on Linux x64, twelve Wasm tests passed, and all 21 README editions passed the parity check. |

[Option-chain methods and fixture](option-chain.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.10.0 · Point-in-time economic release calendar

| Check | Observed result |
| --- | --- |
| Schedule and forecast | The synthetic inflation release moves from 14:10 UTC to 14:30 after the reschedule is observed. The pre-release forecast is 2.5 percent. |
| Independent actual gates | No actual appears with a publication cutoff of 14:29:59, even with later knowledge. Publication at 14:30 also produces no actual at knowledge cutoff 14:31:59. The report becomes visible at 14:32 with 2.7 percent. |
| Revisions and rewind | The first and second revisions show 2.6 and 2.8 percent. The official chain links each revision to its predecessor. The frozen forecast remains 2.5 percent, and rewinding restores the earlier view. |
| Imports and regression | Native tests cover reordered and incomplete lineage, malformed reports and missing releases. Chromium verifies offline replay, CSV validation, focus restoration, a 360-pixel viewport and an unchanged workspace catalog. All 39 browser and six SDK tests passed on Windows x64. Thirty-two native tests passed on Linux x64 and eleven Wasm tests passed. All 21 README editions passed the parity check. |

[Economic calendar contract and fixture](macro-calendar.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.9.0 · Point-in-time financial statements

| Check | Observed result |
| --- | --- |
| Original and restated filings | Keeping valuation fixed at 14:00 UTC, the original ALFA filing gives 10× P/E. The 14:20 observed restatement gives 15×. A preliminary filing arriving at 14:25 leaves the newer published restatement selected. |
| Market capitalization and rewind | The first capitalization is invisible until 14:01. Its revision at 14:35 lifts P/E to 20× without changing the selected filing. Rewinding restores the original filing and capitalization. |
| Unavailable ratios | Fixtures verify absent market cap, mismatched currencies, missing equity or revenue, and nonpositive net income. The UI preserves issuer, filing, fiscal period and both source times. |
| Import and regression | Chromium validates a filing-only CSV, invalid dates, offline queries, a 360-pixel viewport and an unchanged workspace catalog. All 37 browser and six SDK tests passed on Windows x64. Twenty-nine native tests passed on Linux x64 and ten Wasm checks passed. All 21 README editions passed the parity check. |

[Financial statement contract and fixtures](financial-statements.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.8.0 · Point-in-time sector heatmap

| Check | Observed result |
| --- | --- |
| Reconciliation | Native and Chromium tests compare listing identities to the screen at each selected cutoff, including unknown classifications, late removals, delisting and ticker reuse. |
| Covered weight and contribution | At effective 14:10 UTC the late close leaves 60% of 100% known weight covered with 1.2% observed contribution. At 14:12 coverage reaches 100% and observed contribution rises to 6%. |
| Sector revisions | The 14:16 correction moves BETA from Financials to Technology and the price revision yields a 1.6% weighted sector return. Rewinding restores the earlier sectors and weights. |
| Sparse data and validation | The new BETA listing first appears with missing sector, weight and return. Its later sector report leaves weight missing. Native tests distinguish zero from missing weight. Browser tests verify CSV validation, an unchanged stored catalog and a 360-pixel viewport. |
| Regression suite | 35 production Chromium and six SDK tests passed on Windows x64. Twenty-six native tests passed on Linux x64 and nine compiled Wasm checks passed. The README checker verified all 21 editions. |

[Heatmap contract and fixture](sector-heatmap.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.7.0 · Point-in-time universe screening

| Check | Observed result |
| --- | --- |
| Addition and late close | At 14:05 UTC ALFA alone ranks at +1%. BETA joins at 14:10 and stays unranked through 14:11:59. Its first visible close at 14:12 puts it first at +12%. |
| Price revision | Holding the effective cutoff at 14:10 and advancing the knowledge cutoff to 14:16 changes BETA to +1%, behind ALFA at +2%. Rewinding restores the earlier rank or missing price. |
| Membership removal and delisting | Holding the effective cutoff at 14:20 shows two ranked members at 14:24:59 and only BETA at 14:25. After delisting there are no members. BETA's later listing remains unranked with a missing baseline. |
| Exact ranking and inputs | Native checks cover tied ranks, equally displayed but unequal returns, signed tie rounding, values above JavaScript's safe integer limit, out-of-order reports, missing endpoints and rejected duplicates. Chromium verifies rejection of a foreign universe, custom baseline validation, offline replay, a 360-pixel viewport and an unchanged catalog. |
| Regression suite | 33 production Chromium and six SDK tests passed on Windows x64. Twenty-four native tests passed on Linux x64 and eight compiled Wasm checks passed. The README checker verified all 21 editions. |

[Screen contract and fixture](universe-screen.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.6.0 · Point-in-time universe membership and delistings

| Check | Observed result |
| --- | --- |
| Additions and removals | At 14:05 UTC BETA is known but still outside the universe. At 14:10 it becomes a member. ALFA's 14:20 removal appears at 14:25 when the report arrives. |
| Independent cutoffs | Holding the effective cutoff at 14:20 and advancing the knowledge cutoff from 14:24:59 to 14:25 changes ALFA from member to removed. Moving the effective cutoff back one second restores membership. |
| Delisting and ticker reuse | BETA-001's 14:30 delisting appears at 14:35. It stays delisted when BETA-002, a separate listing of the same ticker, enters at 14:45. ALFA reenters under its existing listing ID at 14:50. |
| Revisions and cancellation | The replay omits a superseded future effective time. A later cancellation removes its pending addition. Native tests also check same-time priority, row-order independence and malformed imports. |
| Browser replay | Chromium checked all 11 demo cutoffs, backward replay, offline CSV import, independent queries and a 360-pixel viewport. The imported catalog stayed intact. |
| Regression suite | 31 production Chromium tests and six SDK tests passed on Windows x64. Twenty native tests passed on Linux x64, and seven compiled Wasm tests passed. The README checker verified all 21 editions. |

The synthetic fixture uses explicit UTC times and stable listing IDs. [Universe contract and cutoff table](universe-membership.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.5.0 · Point-in-time cash dividends

| Check | Observed result |
| --- | --- |
| Cutoff ledger | Compared the synthetic 100-share ledger at all 35 browser replay events. Native tests also checked immediately before, at and after every dividend event and at the superseded pay time. |
| Ex-date and revisions | USD starts at zero, accrues 25.00 at ex-date and rises to 30.00 when the amount revision arrives. The old pay date produces no cash. The revised pay date closes the 30.00 receivable and credits USD 30.00. |
| Late and corrected reports | The late EUR record posts EUR 10.00 at observation. The post-payment correction posts a USD 2.00 debit and leaves USD 28.00. Rewinding restores USD 30.00 and the earlier postings. |
| Multi-currency and limits | Native tests exercise currency replacement, post-payment reversals, cancellation, coincident cutoffs, zero shares and exact totals above JavaScript's safe-integer limit. Browser tests verify validation and a custom seven-share scenario alongside raw and split-adjusted charts, with no catalog changes. |
| Packaged upgrade | The actual 0.4.0 and 0.5.0 browser archives opened the same workspace in an isolated profile. After upgrading, Chromium replayed the uploaded dividend fixture offline and kept the stored history and preferences intact. |
| Regression suite | 29 production Chromium and six SDK tests passed on Windows x64. Sixteen native tests passed on Linux x64, and six compiled Wasm tests passed. The README checker verified all 21 editions and their shared examples. |

The fixture is synthetic and uses explicit UTC times and an assumed whole-share entitlement. [Dividend ledger contract and cutoff table](cash-dividends.md) · [Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.4.0 · Point-in-time stock splits

| Check | Observed result |
| --- | --- |
| Before effect | The first raw and adjusted close is 101.00. At 14:20 UTC on June 2 the report becomes visible, but the 2-for-1 ratio becomes eligible at 14:00 UTC on June 3. |
| At and after effect | The last pre-split close is 106.50 raw and 53.25 adjusted. Its volume is 810.000001 raw and 1,620.000002 adjusted. The first post-split close is 53.00 in both views. |
| Clock-aware corrections | The browser keeps the historical close at 101.00 until a late report is observed, switches it to 50.50, and returns to 101.00 when rewound. Native Rust and Wasm also verify a later 3-for-1 ratio correction without exposing it at earlier cutoffs. |
| Numerical and file boundaries | Native tests cover reciprocal volume, rational composition, reverse splits, signed tie rounding and overflow rejection. Browser tests reject a mismatched instrument and a split inside a candle. The imported workspace database stays unchanged. |
| Packaged upgrade | Using both archives' own launchers, Chromium opened a 0.3.0 catalog under 0.4.0 on the same origin and ran the imported split offline. The raw CSV, catalog and preferences matched before and after the upgrade and replay. The split view fit a 360-pixel viewport. |
| Regression suite | All 27 production Chromium and six SDK tests passed on Windows x64. Twelve native tests passed on Linux x64. Five compiled Wasm checks passed. The README check verified all 21 editions and their shared runnable examples. |

The fixture uses synthetic prices, volumes and sessions. [Corporate actions contract](corporate-actions.md) · [Hosted verification history](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.3.0 · Session-aware historical replay

| Check | Observed result |
| --- | --- |
| Clock change | The NYSE fixture opens October 31, 2025 at 13:30 UTC (UTC−04:00) and November 3 at 14:30 UTC (UTC−05:00), both at 09:30 local. Each session uses its explicit UTC boundaries. |
| Thanksgiving and early close | November 27 emits no events. November 28 has seven half-hour candles and closes at 18:00 UTC (13:00 local). The test also verifies a shorter final interval using a one-hour grid. |
| Missing interval | The slot starting November 3 at 15:00 UTC is reported missing at 15:30 UTC. Its event reveals zero new bars and leaves the previous close visible. The engine rejects off-grid, duplicate and out-of-session bars. |
| Prefix correctness | Native Rust and the Wasm bridge checked SMA(20) and EMA(9) at every one of the 294 events against the corresponding prefix of the fixed-point batch result. The example contains 20 sessions, 253 observed candles and one missing slot. |
| Terminal behavior | Production Chromium ran through the demo with the network disabled. It verified the initial empty view, clock change, gap, last close, rewind and reset. A separate imported-series test exercised file selection, off-grid rejection, six-place quotes and an unchanged local catalog. The replay screen also fit a 360-pixel viewport. |
| Local regression counts | Eight native Rust tests ran on Linux x64 with toolchain 1.100.0. Four compiled Wasm, four launcher and two dependency-policy tests passed. Six SDK and 25 Playwright tests passed with Node 26.8.2, TypeScript 7.0.2 and the pinned Chrome Headless Shell on Windows x64. The Windows host's Application Control denied direct execution of the new native test binary. |
| Documentation | 21 complete README editions pass checks for 11 corresponding sections, identical runnable examples and valid navigation. The selection covers the 20 highest published positions by total speakers, including both languages listed at the rounded rank-20 boundary. |

The schedule uses published NYSE core hours and an explicit U.S. Eastern offset at each opening. The OHLCV fixture is synthetic. [Replay contract and source citations](historical-replay.md) · [Hosted workflow evidence](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.2.0 · Transactional history and workspace recovery

| Check | Observed result |
| --- | --- |
| Upgrade from the distributed 0.1.0 ZIP | Imported two histories through the previous terminal, hid one from the watchlist, selected the other and enabled EMA only. Opening 0.2.0 on the same origin upgraded the active service worker and migrated both histories. Chrome retained the original v1 storage value byte for byte. |
| Recovery without a network connection | Exported the upgraded workspace, installed the new terminal in a separate browser context and disconnected it before restoring. The recovered workspace matched all 25 timestamps and all 125 six-place OHLCV values, both instrument identities, watchlist membership, selection and overlay settings. Chrome reported zero page errors. |
| Migration failure and retry | Browser tests interrupt an IndexedDB transaction, change the legacy workspace while migration is in progress, deny legacy storage access and present orphaned records or an unknown schema. The terminal preserves the source and reports the failure. A retry after an interrupted migration succeeds. |
| Restore and concurrency | Tests cover altered digests, inconsistent counts or identifiers, invalid CSV, stale previews in another tab and an abort after writes have begun. Each rejected replacement leaves the prior catalog intact. A Chrome quota override applied before the database is opened exercises an actual out-of-quota write and verifies the committed workspace after reload. |
| Portable format | A separate Node implementation recalculates sample, manifest and series digests. A clean-profile restore compares integer timestamps and fixed-point OHLCV values, including negative prices and six-decimal volumes, and the imported metadata and preferences. |
| Chart after replacement | Two open tabs displayed a three-bar instrument. A restore replaced it with one bar under the same instrument ID while the second tab's crosshair was on the third bar. Both tabs immediately displayed the new one-bar chart and close, without a page error. |
| Preference durability | A second IndexedDB transaction held a pending indicator write while the user pressed Escape. The dialog reported that it was saving, closed when the transaction committed and retained the indicator after reload. |
| Local regression suite | A clean install with TypeScript 7.0.2 passed 23 production browser tests on Windows x64 using Playwright's pinned Chrome Headless Shell 159.0.8154.6. Six SDK tests, six native Rust tests, three Wasm tests, four launcher tests, two dependency-policy tests, Rust formatting and native/Wasm Clippy also passed. |
| Dependencies | The license and SBOM gate verified 509 locked external package versions. npm audit reported zero known vulnerabilities. The native advisory check queried 432 Cargo package versions, verified the GLib backport and reported two upstream maintenance notices. [Native dependency review](native-advisories.md). |
| Portable distribution | Two local packaging runs produced identical 157,228-byte ZIPs with SHA-256 `33bc652334db484b39ac252baaea9a180cbb01082b75af46787d37cf7ebb03a4`. The final drill ran each version's own launcher from its extracted ZIP and checked the embedded 0.2.0 SBOM and Wasm digest. |

These recovery drills exercise the production browser build on desktop Chromium. The hosted workflow also builds the native wrapper on Windows, macOS and Linux and runs a Linux window smoke test. A backup is unencrypted and anyone who can edit it can recompute its checksums. [Backup instructions](workspace-backup.md) · [Workflow runs by revision](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

## 0.1.0 · Initial milestone record

The results and recovery instructions below describe the original release.

### Browser and core

| Check | Observed result |
| --- | --- |
| Native Rust · Windows x64 and Debian 12 x64 | Six integration tests passed on each host, including fixed-point golden values, generated differential and prefix tests, UTC dates, identity, signed rounding and rejected imports. |
| Rust static checks | Workspace formatting and Clippy passed on Windows x64. Clippy also passed for the Wasm target with warnings treated as errors. |
| Compiled WebAssembly | Three Node integration tests passed, including a 100,000-bar import. Rebuilding in a fresh target directory with Rust 1.99.1 produced the same 39,413-byte module, SHA-256 `c18d40b49114abec2650aaf1415a4f3e696b6d9d4e5e21c24fda2999d7b505c5`. |
| Browser application | After a fresh `npm ci`, ten production Playwright tests passed with Chrome 158.0.8127.38 on Windows x64. Cases covered rendering actual candles and an SMA line, panning, zoom, crosshair inspection, invalid and valid imports, watchlist/overlay persistence, six-decimal prices and volume, offline reload, a 360px viewport, damaged workspace recovery, stale write detection and configurable import limits. |
| Quick-start launcher | Four Node tests passed, covering both ZIP and source layouts, loopback serving, asset MIME types, and the boundary around public assets. |
| Extracted browser ZIP | Launched the shipping server from a clean extraction. Chrome displayed the chart, installed its offline cache and imported the included reference CSV. The last close was 15.00 before and after an offline reload. No page errors were recorded. |
| Package reproducibility | Packaging the final built assets and updated third-party notices twice produced SHA-256 `4d5bac3b90b21b79f45136da7d8ef3aae0d8b8ec223240087d9a6412a44f3b2c`. The extracted archive passed the Chrome import and offline checks again. This tests local archive reproducibility. |
| Dependency checks | The inventory comprises 489 external package versions across the locks, including the native backport and optional targets. Two license-expression tests passed. npm audit reported zero known vulnerabilities. OSV queried 432 native package versions, confirmed the reviewed backport for the two aliases of one GLib advisory, and reported two maintenance warnings. [Native dependency review](native-advisories.md). |
| trading-bot SDK | Six SDK tests passed. Two additional scenarios called all four real FastAPI routes on a pinned upstream checkout inside an isolated Linux container. They distinguished an empty standalone process from timestamped, synthetic account and position snapshots. See [endpoints, commit and reproduction](trading-bot.md). |

### Desktop and benchmarks

A Debian GNU/Linux 12 x86_64 release-profile build completed against the final browser assets and patched GLib, with GTK 3.24.38, WebKitGTK 2.50.6, Rust 1.100.0 and Tauri 2.12.7. The optimized GLib consumer regression passed. In an unprivileged Xvfb/D-Bus session the 1440×900 native window exposed the chart and watchlist through AT-SPI. The smoke test opened Import CSV, expanded the format disclosure and read the configured 1,500,000-byte and 100,000-bar limits. The older vendored GTK binding produces nonfatal compiler warnings. Windows Application Control rejected unsigned dependency build executables (error 4551) on the local machine. Hosted Windows build evidence is recorded separately below.

The initial hosted run passed the browser verification job and built the desktop host on Windows Server 2022, macOS 15 and Ubuntu 24.04. Its separate advisory job failed on the dependency subsequently backported in the desktop workspace. The backport run passed the advisory gate. The workflow also exercises a Linux GLib consumer test and opens the embedded terminal under Xvfb. [Initial run](https://github.com/Yunushan/marketweft/actions/runs/45668657701) · [Backport run](https://github.com/Yunushan/marketweft/actions/runs/45669223098) · [Current run history](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml).

| Workload | Debian x64 native | Windows x64 Node/Wasm |
| --- | ---: | ---: |
| Parse 100,000 CSV bars | 27.37 ms | 62.06 ms |
| Compute SMA(20), 100,000 closes | 1.11 ms | 24.88 ms |
| Compute EMA(20), 100,000 closes | 1.17 ms | 23.92 ms |

Each figure is a mean across ten warm passes from one run. Browser-facing Wasm timings include JavaScript data transfer and result creation. Native Windows benchmark execution was blocked by Application Control. These measurements establish a baseline, not a service-level target.

### Production readiness and recovery at 0.1.0

- **Local research.** The existing data paths are generated histories, entitled user files and a separately configured trading-bot observer. Import checks and fixed-point calculations have release fixtures. There is no real-money or simulated order-entry path. Exchange sessions, corporate actions, feed entitlements for remote providers and point-in-time financial statements are backlog requirements.
- **Storage.** Each accepted import is persisted in the current browser origin. Quota failures are surfaced. On damaged storage the terminal salvages readable imports and preserves raw state under `marketweft.workspace.v1.recovery.N` before a later save. Retain original CSV files outside the profile. After a lost profile, relaunch on the same origin and re-import those files. Validated full-workspace export and restore is the next milestone.
- **Distribution.** Static assets contain npm notices and the Rust standard-library notices. The ZIP also contains a runtime SBOM. The repository SBOM covers the full npm and Cargo locks. CI defines provenance attestation for version-matched browser release tags. Local ZIPs have a digest and have not received a release signature. Native signing and notarization remain future work.
- **Deployment.** The loopback launcher is usable by one local operator. Authentication, authorization, audit retention, key storage, high availability, a recovery-time objective and restore drills are required before multi-tenant hosting. Installed PWA behavior and mobile/BSD native targets need device-specific evidence.

The [roadmap](../ROADMAP.md) gives the next executable milestone and the [coverage matrix](coverage.md) associates the longer-term requirements with acceptance tests.

