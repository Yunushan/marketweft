# MarketWeft verification

## Historical research milestone

Windows x64 Chromium fixtures verify synchronized replay with different bar durations, a missing interval and a UTC offset change. Both charts reveal completed bars on one observation clock. The screener fixture saves combined close, return, volume and sector criteria and reruns them after a reload. The filing fixture confirms a delayed restatement updates trailing flows while preserving the latest quarter's closing equity. The calendar fixture checks country filtering, forecasts before release, delayed actuals, revised figures and rewind. [Browser fixtures](../apps/terminal/tests/historical-research.spec.mjs)

Native Rust fixtures cover prefix-invariant rebased returns, first-release and revision cutoffs, distinct annual and quarterly views, and incomplete or mixed-currency trailing inputs. Wasm fixtures cover quarterly lineage, calendar vintages, rebased returns and revised volume. [Native fixtures](../crates/core/tests/research.rs) · [Wasm fixtures](../scripts/core-wasm.test.mjs)

## Chart workspace milestone

Main adds two independent chart panes with a linked UTC cursor, three editable drawings, custom minute/hour/day/week intervals, line and area views, and Heikin Ashi candles. Chart layout, session calendar, drawings and indicator periods use the same catalog and backup path as imported history. The Windows x64 Chromium fixtures check the two-pane cursor and chart types, move drawing handles and test zoom, reopen saved settings, and restore the workspace in a clean browser profile. A separate fixture imports session bars and confirms interval changes leave the original CSV intact. [Browser fixtures](../apps/terminal/tests/chart-workspace.spec.mjs)

The dated session fixture crosses a change in UTC offset, omits an hourly bucket, and includes an early close. Native Rust and the shipped Wasm check aggregate OHLCV, Heikin Ashi and representative RSI, MACD, ATR, Bollinger Bands and session VWAP values. The period settings apply to real OHLCV, including when Heikin Ashi is displayed. VWAP uses the volume-weighted typical price of the original source bars and resets on each supplied session open or at UTC midnight without a calendar. Aggregation groups source bar starts and leaves empty buckets absent. [Native fixtures](../crates/core/tests/chart.rs) · [Wasm fixtures](../scripts/core-wasm.test.mjs)

## 0.9.1 release readiness

MarketWeft 0.9.1 has **90/100** as of December 11, 2026, using the ten release checks in the 0.9.0 assessment below. The open check is publisher signing and acceptance of the signed native packages.

On December 11, 2026, the Windows x64 browser build passed 39 Chromium terminal tests, six observation SDK tests, ten Wasm bridge tests and four portable launcher tests. The extracted 0.9.1 ZIP passed 13 Chromium, five Firefox and five WebKit tests. An offline Chromium upgrade from the attested 0.9.0 ZIP retained the imported 15.00 close and served the candidate Wasm. Two local builds of the 0.9.1 ZIP produced SHA-256 `2b65bdefeae62443d65b9cae1e78374638e8bffa91ce5c1a560c922448b524d7`.

Rust 1.99.1 on Ubuntu 26.04 x64 under WSL passed 29 native core tests, Rust formatting, native Clippy and Wasm Clippy. A locked Windows x64 build reproduced the checked-in Wasm, SHA-256 `df69f0bdc3be9d4f54d8f8b1a23ec0d0d97349358cfa2dab1eaeb087655e2989`.

The tagged browser ZIP has SHA-256 `00a91220eb0a6d4361b69b1d435eaf3d8893d11790eea4d8bf00112e1615c11a`. Independent GitHub verification confirmed its attestation was issued by `verify.yml` on a hosted runner for `refs/tags/v0.9.1` and source commit `23fdd636c4d36a9847f34adaf619f2a1390dbfd1`. Those bytes matched the hosted browser ZIP that preserved the imported close in the offline upgrade. [Tagged workflow](https://github.com/Yunushan/marketweft/actions/runs/48731298869) · [Candidate workflow](https://github.com/Yunushan/marketweft/actions/runs/48729024928)

The tag workflow passed the 0.9.0-to-0.9.1 desktop upgrades on Ubuntu 24.04 x64, Windows Server 2022 x64, and macOS 15 on Intel and Apple Silicon. The tag-built Windows installer, SHA-256 `fe2412db0bac865ac8436572a53f8bf5d103c37e8fdcc3d81cdd0f8da09327fb`, also passed native CSV import, workspace retention and uninstall on Windows 11 Enterprise Evaluation 26H2 x64 in VirtualBox, build `26300.9457`, using WebView2 `152.0.4191.66`. [Tagged native test packages](https://github.com/Yunushan/marketweft/actions/runs/48731298869)

The tag-built Ubuntu package, SHA-256 `fea9cfddb34d369b563e5de5e3e22d563f1e1211c8fd238d248c4dc64dbbe333`, also passed the unsigned upgrade fixture in a disposable Ubuntu 24.04 x64 WSL guest. The fixture preserved the exact imported OHLCV and saved EMA preference across the upgrade.

The remaining acceptance work requires the publisher-signed Ubuntu checksum, the timestamped Windows Authenticode installer and executable, and the Developer ID-signed and notarized macOS disk images. Run the native upgrade fixtures on those exact signed artifacts. [Signed package acceptance](platforms.md#verify-publisher-signed-native-packages)

## 0.9.0 release readiness

The 0.9.0 candidate for `main` has **90/100** on December 10, 2026. Each of the ten release checks below earns ten points when its acceptance evidence exists for the candidate. This assessment covers the local browser terminal, observation SDK and native desktop distribution scope on `main`.

| Release check | Status | Evidence or exit condition |
| --- | --- | --- |
| Rebuild from locked source | Pass | Rust 1.99.1 on Windows x64 and Ubuntu 26.04 x64 under WSL produced identical checked-in Wasm, SHA-256 `df69f0bdc3be9d4f54d8f8b1a23ec0d0d97349358cfa2dab1eaeb087655e2989`. A clean npm install and production build passed. |
| Financial and replay correctness | Pass | 29 native Rust fixture tests on Ubuntu x64 and ten compiled Wasm checks on Windows x64 passed. Formatting and native and Wasm Clippy passed. |
| Browser terminal acceptance | Pass | 38 Chromium production tests passed on Windows x64. Playwright Chromium 159.0.8154.6, Firefox 159.0 and WebKit 27.2 checked chart controls, import, offline reload and a 360-pixel viewport in the extracted ZIP. |
| Workspace durability and recovery | Pass | The extracted ZIP passed clean-profile backup restoration, interrupted migration and replacement, quota denial and stale-write checks. |
| Offline upgrade | Pass | Chromium rejected a new worker paired with stale HTML, kept existing tabs on the previous build and activated the repaired update after both tabs closed. The exact six-place imported close survived an offline reload. In a separate drill, the prior published 0.9.0 ZIP and the candidate's own launcher preserved an imported 15.00 close at the same origin and served the candidate Wasm offline. [Baseline artifact run](https://github.com/Yunushan/marketweft/actions/runs/46190462661) |
| Portable package | Pass | Two packaging runs produced the same ZIP, SHA-256 `46ac49408d6b2270fc6523c1fec4d277b79194fa6170cbc4147d45caae7a29c5`. The extracted launcher passed 12 Chromium terminal and recovery tests and four terminal tests each in Firefox and WebKit. All four Node launcher tests passed on Node 22.12.0 and 26.8.2. |
| Read-only account observation | Pass | Six SDK checks passed for endpoint observations, absent data, validation, redirects and timeouts. |
| Dependency and documentation checks | Pass | License and SBOM checks passed for 509 locked components. npm and OSV found zero open advisories after the desktop lockfile update. The README checker verified all 21 editions. |
| Hosted release provenance | Pass | The `v0.9.0` workflow passed. `gh attestation verify` independently verified the downloaded ZIP against the GitHub-hosted workflow, full source commit `f9572ab05d847e58e3cf5878d11387d8be5977d4`, and release tag. The verified ZIP SHA-256 is `eaf22d9d31320904e16ec2b66eb81240c5efaef5916218a789d6960908b641ab`. [Tagged run](https://github.com/Yunushan/marketweft/actions/runs/48493310321) |
| Native installer acceptance | Open | Ubuntu 24.04 x64, Windows Server 2022 x64, Windows 11 x64 and macOS 15 on Apple Silicon and Intel retained the exact imported OHLCV and EMA preference in 0.8.0-to-0.9.0 upgrades. The macOS runs imported through the native Open panel. Both Windows tests preserved a user-created file during uninstall. Publisher signing and acceptance of the signed packages remain pending. [Native upgrade workflow](https://github.com/Yunushan/marketweft/actions/runs/48501416446) |

The Windows client drill ran in a Windows 11 Enterprise Evaluation 26H2 x64 VirtualBox guest, build `26300.9457`, with WebView2 `152.0.4191.66`. The unsigned CI candidate came from `b9445dff5c756abfeab0aa46aaf48c6973fd7c05` and its installer SHA-256 was `31a31179ac32b2320f905703a3e67cb01c201e49842ba5501e6f1ec8612032f4`. The fixture verified the installed executable's hash and source revision, checked the saved EMA and fixture OHLCV (`O=27, H=30, L=26, C=29, volume=800`) after relaunch and upgrade, and checked uninstall cleanup. [Client test packages](https://github.com/Yunushan/marketweft/actions/runs/48497851757) · [Fixture instructions](platforms.md#verify-a-windows-11-x64-client-upgrade)

[Hosted verification](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml) · [Platform support](platforms.md) · [Native advisories](native-advisories.md)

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

