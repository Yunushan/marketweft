"""Build a portable browser distribution from the locally verified Vite output."""
import hashlib
import json
from pathlib import Path
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "apps/terminal/dist"
APP_VERSION = json.loads((ROOT / "package.json").read_text(encoding="utf-8"))["version"]
OUTPUT = ROOT / f"reports/MarketWeft-browser-{APP_VERSION}.zip"
START = f"""MarketWeft {APP_VERSION} | Local research terminal

Extract this entire archive, keep dist/ next to serve-terminal.mjs, then run:

    node serve-terminal.mjs

Open http://127.0.0.1:4173/ in a current browser. Node.js 22.12 or newer
is required for the launcher. No npm install, build, API key or account is needed.
Alternatively serve the contents of dist/ on a static HTTPS host. Opening
index.html directly as a file does not provide the HTTP origin needed by Wasm
and the offline service worker.

The initial quotes are generated examples. To try your own history, choose
Import CSV, enter a venue and symbol, and select a file. You can start with
example.csv and the symbol DEMO. The first line is:
time,open,high,low,close,volume

Times are UTC. Prices and volume accept up to six decimal places. The source
files remain yours. Chart, watchlist and imported data belong to this origin
and browser profile. Keep your original files. Wait for Offline ready before
disconnecting. Use the same launcher port to reopen your saved workspace.

Choose Workspace backup to export all imported histories and chart settings.
On another profile or device, select the backup file, review the verified
counts and confirm Restore workspace to replace that profile's catalog.
Opening a 0.1.0 workspace on the same browser origin migrates it to IndexedDB.

Use Compare charts to choose a second instrument and link exact UTC bars.
A two-pane workspace includes both instruments and overlays in its backup.
Choose Draw measurement to anchor a line to two UTC bars and exact prices.
Its coordinates stay with the instrument and are included in workspace backups.
Open Indicators to save separate SMA and EMA periods for each pane. The chart
readout shows the results at the selected bar when enough closes are available.
Open Export CSV beneath either pane to download visible or all bars. The
research format also includes provenance and enabled moving averages.
Import triangular-t3.csv to try symmetric TRIMA windows and the Tillson T3
factor in the Indicators menu. Use a two-bar T3 and a factor of 7000 bp.
Import acceleration-bands.csv and enable Acceleration Bands with a two-bar
window. The all-zero bar leaves a gap until two supported bars are observed.
Import close-dispersion.csv and enable Close Standard Deviation with a two-bar
window. Two equal closes give zero, and the first bar has no complete window.
Import close-order-statistics.csv and enable Rolling Median and Close
Percentile Rank with a three-bar period. The last result is -1 and 25 percent.
Import volume-movement.csv and enable Ease of Movement and Negative Volume
Index. A three-move window ends at 5.333333 and the index ends at 1800.
Import ohlc-volatility.csv and enable Garman–Klass Volatility and
Rogers–Satchell Volatility. Two-bar windows end at 13.207976 and 13.417559
percent. Windows containing zero or negative prices leave blank rows.
Import return-distribution.csv and choose Return distribution. The 1 percent
bins include eight returns and identify two unavailable pairs in the sample.
Choose Normal Q–Q with the same file. The lowest of eight returns is
-3.921569 percent at a standard normal quantile of -1.385198.
Choose Cumulative return distribution to see 1 of 8 returns at or below
-3.921569 percent and all eight at or below 2.040816 percent.
Choose Return lag scatter with lag 1. The later cutoff contains six
paired returns and three unavailable windows. The -3.921569 percent
return ending at 14:09 UTC precedes 2.040816 percent at 14:10 UTC.
Choose Return lag correlation. The first lag changes from 0.860165
through 14:04 UTC to -0.673486 through 14:12 UTC.
Import drawdown-episodes.csv and choose Drawdown episodes. Through 14:05 UTC
the first episode is open at -8 percent. It recovers one minute later,
with the same trough and a total duration of 300 seconds.
Import monthly-seasonality.csv and choose Monthly seasonality. Apply years
2023 through 2026. The January median changes from 10 to 5 percent at
the exact close of January 2026.
Choose Annual return paths with the same file. February 2023 is 21 percent
above the preceding December close, and missing months interrupt the line.
Import ulcer-index.csv and enable Ulcer Index with a three-bar period.
The first result is 13.2093 percent and the recovered close window returns zero.
Import rolling-log-volatility.csv and enable Parkinson, Yang–Zhang, Realized
and Bipower Volatility. Compare two-observation windows to see the range
studies leave a blank while the close-based studies still have valid prices.
Import digital-filters.csv and enable FRAMA, SuperSmoother, Two-Pole High-Pass
and Roofing. Use period four for the first three and three and five for
Roofing to compare the exact signed results in the analysis CSV.
Import bezier-drawings.csv to try the quadratic and cubic curves in Chart
drawings. The chart workspace guide lists exact anchors and midpoint values.
The same sample can be used for Fibonacci arcs. Set a starting price of -5
at 14:00:00 UTC and an ending price of 5 at 14:07:00 UTC to check the signed intersections.
Import candle-range-breakdown.csv and choose Candle range breakdown for exact
lower wick, signed body, upper wick and total range values at each cutoff.
Import ichimoku-midpoints.csv to compare the two Ichimoku lines. Use two
and three bars in one pane. The final conversion is -2.000001 and the base
is zero. Export the exact values and save both pane settings in a backup.
Import ichimoku-lagging.csv and enable Ichimoku Lagging Span to compare
26 observed bars of displacement across gaps with exact source and display times.
Import forecast-errors.csv and enable the three regression error studies with
period three to compare separate warm-ups, signed errors and exact CSV.
Import raff-regression.csv and use the Raff Regression Channel from June 3
14:00 to 14:07 UTC to reproduce a 13-price-unit half-width from the observed low.
Import theil-sen-regression.csv and use Theil–Sen Regression from June 3
14:00 to 14:11 UTC to reproduce the signed fit and 0.6-price-unit half-width.
Import quadratic-regression.csv and set Quadratic Regression Channel anchors
from June 3 at 14:00 to 14:11 UTC. The minimum fitted close is -6.285714.
Import parabolic-sar.csv and enable Parabolic SAR. Compare 14:15 UTC with
14:16 UTC on June 3, 2025 to see the first exact stop reversal.
Import close-mad.csv and enable Close Median Absolute Deviation with period
four. It reports 1.5 at 14:10 UTC and 3 at 14:11 UTC on June 3, 2025.
Try Close Interquartile Range with period four on the same closes. The
first complete window reports 27.75, and the final window reports 6.25.
Import close-direction-runs.csv and enable Close Direction Runs Z-score with
period six. Compare 14:06 UTC with 14:07 UTC on June 9, 2025. The score moves
from -1 to +1, then reaches zero at 14:09 UTC.
For gross total return replay, choose Start total-return demo, or import
total-return-bars.csv as DEMO:TOTAL with total-return-sessions.csv and a 60-second
interval. Supply total-return-splits.csv and total-return-dividends.csv and apply
USD in Session total returns. The June 3 close gives an index of 101. The June 4
dividend report revises that level to 101.5. Rewind for the original evidence.
For cash after reported withholding, choose Start net total-return demo, or
apply session-net-total-return-dividends.csv with the same bars, calendar and
splits and select the net session return basis. The June 3 close has missing
withholding. The first June 4 report gives a net index of 101 and the next
gives 101.5 with explicit zero withholding. Rewind to restore the earlier CSV.
In the net demo, open Compare with a benchmark and load its example.
At 14:01 UTC on June 4 the benchmark's withholding becomes unavailable.
At 14:02 both legs return 1.5 percent for June 3, giving zero active return.
The archive includes session-net-total-return-benchmark-dividends.csv.
Open Compare with a benchmark and choose Load benchmark demo for a second
gross-return history. The June 3 active return changes from 0.25 percentage
points to -0.25 after both revisions. The benchmark CSVs are also included.
Open Price observation history and load the price observation demo. On June 3,
the series close arrives at 14:01:40 UTC. Active return moves from 0.25 to 1.25
percentage points at 14:01:50, becomes unavailable at 14:02:00, then returns
at 0.75 at 14:02:10. Both provider CSVs are included for manual import.
In the net demo, load the same price observation example. The series close
arrives with withholding unknown. On June 4 at 14:00:15 UTC the active return
is 0.9 percentage points. The benchmark's withholding report restores the
active return to 0.5 percentage points at 14:02 UTC.
Import weekday-bars.csv with automated use and redistribution granted, then
replay it with weekday-sessions.csv and a 60-second interval. Open Session
returns by weekday. The March 10 shortened close adds 30 percent at 13:31:30
UTC. The March 23 UTC close belongs to the next local trading date.
Import regression-diagnostics.csv and enable Regression R² and Regression
Residual Standard Deviation with period three. At 14:07 UTC on June 5, 2025
they report 99.324324 percent and 0.408248 price units.
The same file supplies two anchors for the Regression Mean Error Band.
Use June 5 at 14:00 and 14:08 UTC to see the maximum standard error of
1.487659 at the endpoints and a narrow center at 0.833999.
Use those anchors for the Regression Prediction Error Band to see
2.743107 at the endpoints and 2.450931 near the center.
Enable Mann–Kendall Trend Z-score with period three on the same closes.
At 14:07 UTC on June 5 the score moves from zero to 1.566699.
Enable Forecast Oscillator with period three on regression-diagnostics.csv.
At 14:07 UTC on June 5, the next observed close changes it from -400 percent
to 216.666667 percent. The later close gives -13.333333 percent.
Import gap-and-body.csv and choose Gap and body contributions to compare the
opening gap, signed candle body and exact prior-close evidence at each cutoff.
Import rolling-regression.csv and enable Least Squares Moving Average with a
three-bar period. The last fitted close is -3.5.
Import true-range.csv and choose True Range histogram to inspect exact
range and prior close evidence. Try a cutoff at 14:04 UTC on June 2, 2025.
Import close-waterfall.csv, choose Close waterfall and apply a 60-second
close-change interval. Compare 14:03, 14:05 and 14:06 UTC to see the flat
mark, the broken interval and the signed move after the gap.
Import time-underwater.csv and choose Time Underwater. The source chart
reports 180 seconds at 14:05 UTC on June 2, 2025 and zero at 14:06 UTC.
Choose Close line to plot observed closing prices, or Candles for OHLC.
Choose OHLC bars for a high-low stem with left-open and right-close ticks.
Choose a chart type independently in each pane.
Open Timeframe in either pane to roll aligned source bars into a larger
fixed-duration UTC bucket. Research CSV includes observed and expected counts.
Add a Session calendar CSV in Timeframe to anchor bars to exchange opens and
clip the final bucket at each listed close. Try the supplied split-sessions.csv.

Open Recorded tick bars with NASDAQ:NVDA selected and load tick-trades.csv.
Use two trades per bar and compare cutoffs at 2025-06-02T14:00:00Z and
2025-06-02T14:00:05Z. The complete first bar is identical at both cutoffs.
For recorded notional bars, load notional-trades.csv for NASDAQ:NVDA and set
a target of 5 quote units. Advance from 14:00:01 to 14:00:02 UTC on June 2,
2025 to see the provisional bar complete on the next observed trade.
Open Recorded time and sales for NASDAQ:NVDA with recorded-prints.csv.
Compare 14:00:00 and 14:00:02 UTC to see the earlier execution arrive late.

Choose Historical replay and Start demo for the NYSE session example. Replay
reveals each bar at its scheduled close and marks missing intervals in-session.
For session relative volume, import session-volume-bars.csv with automated
use granted, then replay it with session-volume-calendar.csv and a 60-second
interval. Apply a two-session lookback and step to November 5 at 14:31 UTC.
For Piercing and Dark Cloud Cover, import piercing-dark-cloud.csv, then choose
candle-pattern-sessions.csv and 60 seconds in Historical replay. Scan observed
candles after 14:02 UTC on January 12 and the January 13 early close.
With the same calendar and interval, import harami.csv for bullish and bearish
Harami and Harami Cross matches, including the exact 14:02:30 UTC early close.
Import candle-stars.csv with candle-star-sessions.csv to scan Morning and
Evening Stars and Doji Stars at the close of the third candle.
Import long-shadow-patterns.csv with long-shadow-sessions.csv, then select
Long-shadow patterns. The Shooting Star appears at 14:03:40 UTC on June 12.
Import inside-outside.csv with candle-pattern-sessions.csv and choose Inside
and outside bars in the Candlestick patterns panel.
To replay your own import, choose a matching UTC session calendar and bar
interval. The replay-*.csv files let you try the import workflow with the demo.

Choose Start split demo to compare point-in-time splits in the raw and
split-adjusted views. The split-*.csv files supply the same raw history,
calendar and actions for a 600-second imported replay under DEMO:SPLIT.
Use Start split revisions demo or import split-revisions.csv to follow
a rescheduled split, two IDs sharing an effective time, and a cancellation.

Choose Start dividend demo to follow receivables and cash at each cutoff.
The cash-dividends.csv file uses DEMO:DIVIDEND with split-ohlcv.csv and
split-sessions.csv, a 600-second interval and 100 entitled shares.
Choose Start dividend entitlement demo or upload dividend-positions.csv to
derive each distribution's share entitlement from dated position reports.
Use dividend-withholding.csv with the same split history, calendar and
share count to follow reported gross paid, withholding and net cash.

Open Universe replay under Historical replay to step through an addition,
late removal and delisting. Upload universe-membership.csv to exercise the
same file path and query independent effective and known times.
In Universe screen choose Load demo prices, or pair universe-membership.csv
with universe-prices.csv. Keep the initial 14:00 UTC baseline. At 14:10
BETA is unranked until its close is observed at 14:12 UTC. Market breadth
shows one advance and one missing close before 14:12, then two advances.
Choose Load close withdrawal demo, or use universe-close-withdrawals.csv.
At effective 14:10 UTC, BETA's 14:17 withdrawal leaves the listing unranked.
The 14:18 replacement returns it to first place. Rewind to recover the
original close and rank.
In Compare ranks at two cutoffs, use effective 14:10 UTC on both sides.
Before known 14:17 shows the withdrawn target. After known 14:19 shows
the withdrawn baseline. The comparison CSV carries both timestamps.
Expand Market breadth history and run the 300-second grid through 14:27.
At known 14:11:59 the 14:10 cumulative reading is 2. At known 14:12 it is 3.
Download the exact interval counts and rewind to reproduce the earlier CSV.
Expand Gross total-return ranking and load its demo. With the 14:00 UTC
baseline and effective 14:10 UTC, query known 14:12 to rank BETA-001 first
at 13%. At known 14:16 the close correction gives both listings rank 1
at 2%. The known 14:18 dividend revision lifts BETA-001 to 4%. Effective
14:30 with known 14:34:59 leaves BETA-001 unranked for a missing interior
close. For the same inputs by file, use universe-membership.csv and the four
files universe-total-return-calendar.csv, universe-total-return-prices.csv,
universe-total-return-splits.csv and universe-total-return-dividends.csv.
Inside the gross ranking, expand Gross total-return sector heatmap and choose
Load demo total-return sectors, or load universe-sectors.csv. At effective
14:10 UTC and known 14:11:59, covered weight is 60% and contribution is 1.2%.
At known 14:12, Financials returns 13% and contribution across both sectors
is 6.4%. At known 14:18, both members are in Technology, returning 2.8%.
Load the net ranking demo and select Net total return under Sector return
basis. With the same sectors, query effective 14:10 and known 14:12 to see
60% covered weight and BETA-001 missing withholding. Known 14:13 gives
6.24% observed contribution. At known 14:18 Technology returns 1.84%.
Download the net sector heatmap CSV and rewind to reproduce its bytes.
Expand Compare net sector heatmaps at two cutoffs. With both effective
times at 14:10, compare known 14:12 and 14:18. Contribution increases by
0.64 percentage points. Export both snapshots, reverse the cutoffs and
rewind to reproduce the original net comparison CSV.
Choose Load linked close withdrawal demo to inspect the reported close gap.
At effective 14:20 UTC, BETA ranks first with a known cutoff of 14:22:59.
At known 14:23 it is unranked with a missing 14:10 close and a visible
withdrawal timestamp. At known 14:24 the replacement restores first rank.
The same calendar and prices drive both gross and net rankings.
Expand Valuation ranking in the universe screen and load the valuation demo.
At effective 14:10 UTC, BETA is missing capitalization at known 14:11:59
and ranks first at 9x at known 14:12. At effective 14:20 and known 14:23
both members share rank 1 at 15x. Known 14:25 removes ALFA from that result.
The archive includes the separate universe-valuation links, filings and
market-cap files. Rewind to reproduce the valuation CSV.
Load the sector valuation demo in Valuation ranking to add sector ranks.
At effective 14:10 and known 14:12, BETA ranks in Financials with a 9x median.
At known 14:16 it moves to Technology and the combined median is 9.5x.
Use universe-sectors.csv with the valuation files to supply the same classifications.
Expand Compare total-return ranks at two cutoffs to compare linked rankings.
With the close withdrawal demo, compare the 14:20 UTC effective close at
known 14:22:59 and 14:23. BETA-001 becomes unranked on the after side.
At known 14:24 the replacement restores rank. With the net demo at effective
14:10, compare known 14:13 with 14:18 to see one place lost and an 11 percentage
point decrease. Rewind to reproduce the same exported comparison CSV.
Expand Relative returns to compare two listing IDs. Select ALFA-001 and
BETA-001 at an effective and known time of 14:20 UTC. Use 14:10 UTC as
the comparison baseline and advance knowledge to 14:25 UTC to see the
gap caused by the removal. Download relative returns for the full window.
Start listing risk demo under Universe replay, or open the matching
listing-risk-membership.csv and listing-risk-prices.csv files. Compare A
and B, then expand Rolling risk. Use an effective time of 14:06 UTC and
compare knowledge at 14:06, 14:07 and 14:08 to inspect paired coverage.
Enable Show downside deviation to compare loss counts and downside risk
as the late close and removal become known.
Expand Two-listing minimum variance after comparing A and B. Use a
60-second interval to estimate and export the allocation for those cutoffs.
Use Portfolio minimum variance under Universe screen to estimate weights
for up to 16 listings on historical intervals they all share.
Expand Correlated portfolio scenarios in the same view. Choose A and B
with 5,000 basis points each. Run the same windows, then use 14:01 UTC
for one move with a 100-basis-point rebalance fee to reconcile net value.
Open Cross-sectional paper replay and use the sample liquidity, or load
cross-section-liquidity.csv with the listing risk membership and prices.
For the split strategy demo, use the same membership and the three cross-section-split CSVs.
For valuation-ranked paper replay, load the same membership and price files
and the four cross-section-valuation CSVs (issuer links, financial filings,
market capitalizations and execution liquidity).
Rewind knowledge from 14:06 to 14:01 UTC to compare reserved cash and fills.
For walk-forward optimization, choose Use walk-forward sample liquidity
or load cross-section-walk-liquidity.csv with the listing risk inputs.
Run the ranking replay, then expand Cross-sectional walk-forward. Hold
effective time at 14:06 and compare knowledge at 14:03, 14:04 and 14:06 UTC
to see zero, one and two completed test windows.
Start corporate cash demo to load the matching membership and prices. Add
sample liquidity and sample corporate reports in Cross-sectional paper replay.
Keep effective time at 2025-06-02T14:06:00Z, then advance knowledge from
14:04 to 14:08 UTC to see the receivable, payment, terms revision and
cancellation. The cross-section membership, dividend and delisting CSVs
support the same workflow through file uploads.
Replace the sample dividends with paper-dividend-withholding.csv to
follow gross payment, withholding, net cash and currency reversals.
Download corporate cash at known 14:05 and again after rewinding there.
Add the sample successor share terms or upload paper-successor-shares.csv.
With effective time at 14:06, compare knowledge at 14:06 and 14:07 UTC to
see a delivered 4/3 shares become a receivable of two shares after revision.
Expand Paper successor delivery journal to see the 4/3-share delivery,
the matching reversal and the original simulated position receipt.
Choose Use sample capital returns or upload paper-capital-returns.csv.
Set both cutoffs to 14:04 UTC for the 5 USD claim on two pre-ex shares,
then set effective time to 14:06 UTC and move knowledge from 14:06 to
14:08 UTC to follow payment, the currency correction and cancellation.
Expand Compare gross sector heatmaps at two cutoffs. Set both effective times
to 14:10 UTC on June 2, 2025, with known times of 14:12 and 14:18 UTC. Compare
the 6.4% and 2.8% universe contributions and download both snapshots as CSV.

Inside Gross total-return ranking, open Net total-return ranking and load its
demo or apply universe-net-total-return-dividends.csv with the gross ranking
calendar, raw closes and splits. Set effective time to 14:10 UTC on June 2,
2025. Compare known 14:12 and 14:13 UTC to see missing withholding become a
12.6% net return. Rewind to reproduce the earlier net ranking and CSV.

Select the NVDA chart and open Recorded market depth. Choose Load depth demo
or open depth.csv. Inspect the sequence gap at 14:00:05 UTC and the recovered
book at 14:00:09 UTC. Download depth snapshot to save the exact levels and
the source's observation and sequence evidence.
Expand Simulate a depth sweep and buy 5 at 14:00:03 UTC. Compare 3.25
filled there with the unavailable sweep at 14:00:05 UTC and the recovered
2-share sweep at 14:00:09 UTC.

Select the NVDA chart and open Recorded footprint. Load the demo or open
footprint-trades.csv. The price bins keep labeled buy, sell and unknown size.
Within Recorded footprint, expand Classify trade sides from recorded quotes.
Load the classification demo or use trade-classification.csv and depth.csv.
Set the execution window to 2025-06-02T14:00:00Z through 14:00:13 UTC.
At knowledge 14:00:07 UTC the late buy is still absent. At 14:00:13 UTC,
plot the classified trades to see cumulative delta of 0.499999.
Select Load markout demo or use trade-markouts.csv and trade-markout-depth.csv
with a two-second horizon and a four-second maximum quote age. Advance the
knowledge cutoff from 14:00:02 UTC to 14:00:03 UTC to see a 1.0000005 markout.
The cumulative delta follows the execution window and changes when a late
trade reaches the selected knowledge cutoff. Expand Price profiles to
compare total trade size and distinct time-price opportunities over that
same window, and export both profiles and their value areas.
Under Delisting proceeds, load the demo or import delisting-terms.csv.
Set both universe cutoffs to 14:35 UTC to see missing proceeds, 14:37
for the USD receivable, and 14:50 for the first cash posting.
Portfolio replay combines portfolio-holdings.csv and universe-prices.csv.
Add delisting-terms.csv for delisting proceeds and portfolio-dividends.csv
for gross dividend income at the universe replay cutoffs.
Use portfolio-dividend-withholding.csv to compare gross receivables, net
payments and reported withholding. At effective and known 14:45 UTC, ALFA
pays 2 USD net. Advance knowledge to 14:48 for the revised 2.30 USD amount.
Expand Equity allocation targets and load equity-targets.csv or its demo.
Pin the target baseline and run another query to download the drift comparison.
Keep effective time at 14:10 UTC and advance knowledge from 14:11 to 14:12
to compare an observed target with its first priced weight. At 14:16 the
revised target and close reduce BETA-001's drift to 1.22708 percentage points.
Load the successor shares demo or upload successor-shares.csv with the
portfolio reports. Expand Successor delivery ledger. With effective time
at 15:00 UTC, step knowledge from 14:49 to 15:02 to inspect the signed stock
postings and export the exact quantities.
Load the subscription rights demo or upload subscription-rights.csv and
rights-holdings.csv. Compare effective 14:40 and known 14:49 with effective
15:00 and known 14:58 to see the revised currency, holding and cash requirement.
Load the subscription exercise demo or add rights-exercises.csv. Hold
effective time at 14:54 UTC and advance knowledge from 14:56:59 to 14:57
to see the reported cash settlement. At effective 15:00 and known 14:59,
compare the revised cash and the separate request at the original expiry.
Load the settlement journal demo or supply rights-journal.csv as the
exercise reports file. Expand Subscription settlement journal. At effective
15:00 UTC, advance knowledge through 14:57, 14:59, 15:01 and 15:02 to replay
the initial settlement, cash correction, currency change and cancellation.
Load the capital return demo or upload capital-returns.csv,
capital-return-basis.csv and rights-holdings.csv. At effective 14:50 UTC,
advance knowledge from 14:49 to 14:55 to compare the USD basis reports.
At effective 15:00 and known 15:02, inspect the reported EUR basis.
Open Compare capital returns at two cutoffs in the same sample. Compare
effective 14:50 and known 14:49 against effective 15:00 and known 15:02
to see the USD reversal and EUR payment on separate rows.
Below the rankings, choose Load demo sectors or upload universe-sectors.csv
with the matching membership and price reports. The Sector heatmap shows
each listing's sector, weight, price return and observed contribution.
Compare sector breadth at effective 14:10 UTC on June 2, 2025 with two known
cutoffs. At 14:10 one close is missing. At 14:16 both advances are in Technology.

Open Financial statements under Historical replay. Start financial demo,
or import financial-filings.csv and financial-market-caps.csv. Compare the
original filing, observed restatement and revised capitalization.

Open Economic calendar under Historical replay, then Start calendar demo
or import macro-calendar.csv. Check the forecast before release and review
the first published actual and the two later revisions.

Open Option chain under Historical replay and Start option demo, or load
option-underlying.csv and option-quotes.csv. Inspect the late quotes,
unavailable observations, Greeks and implied volatility surface.

Open Replay alerts under Historical replay and Start alert demo, or load
alert-rules.csv and alert-observations.csv with alert-observation-grant.json.
Save the full replay to the local inbox and open Show evidence to download
a threshold or moving-average webhook event.

Open Paper ledger under Historical replay and Start paper demo, or load
paper-events.csv. Step through reserves, partial fills, fees and the halt.
Choose Start paper split demo or upload paper-split-events.csv for share splits and cash-in-lieu.
Choose Start paper depth demo or upload paper-depth-controls.csv and
paper-depth-liquidity.csv with NASDAQ:NVDA. Step through 14:00:02 UTC
for the first two-share fill, 14:00:05 for the sequence gap and 14:00:07
for the recovered sell. Download paper depth receipts to audit the fills.

Open Bar backtest under Historical replay and Start backtest demo, or load
backtest-sessions.csv and backtest-bars.csv with a 60-second bar interval.
Check how a missing interval delays the first partial fill.
Expand Formula walk-forward validation inside the bar backtest demo.
At the 14:09 UTC knowledge cutoff on April 3, 2025, highest ending equity
selects Rising and lowest maximum drawdown selects Late.
Expand Formula paper backtest to use the default entry and exit expressions.
Hold effective time at 2025-04-03T14:11:00Z, then compare knowledge at
14:05, 14:07 and 14:11 UTC. For exact trade receipts, select Recorded trades,
load backtest-trades.csv and advance knowledge to 14:11:10 UTC.
Load formula-strategy.mwstrategy.json in Formula paper backtest to apply
the sample's four-share target and 1,100.25 starting cash. Download the
strategy package after replay to reproduce the validated settings elsewhere.
Import formula-bars.csv in the workspace and open Time-series formulas.
Load formula-library.mwformula.json under Custom formula functions and
evaluate smooth(close) for exact values and an exportable library checksum.
To use that library for paper signals, load it under Backtest formula
functions and evaluate gap(close) >= 13 as the entry. Download the
strategy package to carry the definitions into another workspace.
Under Scalar Wasm plugin, load scalar-increment.wasm and enter -123.456789.
The result is -123.456788 and includes the module SHA-256.
Use the same module in Scalar plugin on observed closes. With formula-bars.csv
selected, choose 2025-04-03T14:00:00Z through 2025-04-03T14:01:00Z to see
10.000001 and 12.000001 with their original close timestamps.
Expand Recorded trade execution and load backtest-trades.csv or use the
sample execution trades. Set effective time to 2025-04-03T14:11:00Z.
Compare knowledge at 14:05:29, 14:05:30 and 14:11:10 UTC, then export the
receipt history with exact capture sequences and execution times.
Walk-forward validation ranks candidates on training bars and shows the
results of each completed test fold. Seeded scenarios repeats the same
strategy on sampled price moves and volumes. The default 256 paths give
a median ending equity of 997.6 against observed baseline equity of 957.8.

The chart supports panning, zooming, a crosshair and moving-average overlays.
For a custom formula, import formula-bars.csv, select the imported chart and
open Time-series formulas. Evaluate ema(if(close == 11, close / 0, close), 2)
through 2025-04-03T14:05:00Z. The last value is 16.833333 after the missing row
resets the average. Download the values and their source timestamps as CSV.
This build has no broker connection or order entry. Press Ctrl+C in the
launcher's terminal to stop serving the application.
"""


def main():
    required = ["index.html", "marketweft_core.wasm", "manifest.webmanifest", "sw.js",
                "icon-192.png", "icon-512.png", "THIRD-PARTY.txt", "WASM-THIRD-PARTY.txt",
                "rust-library-notices.html"]
    for filename in required:
        if not (DIST / filename).is_file():
            raise SystemExit(f"Missing {filename}. Run npm run build before packaging.")
    files = {f"dist/{p.relative_to(DIST).as_posix()}": p.read_bytes()
             for p in DIST.rglob("*") if p.is_file()}
    for name, source in {"LICENSE": "LICENSE", "THIRD_PARTY_NOTICES": "THIRD_PARTY_NOTICES",
                         "serve-terminal.mjs": "scripts/serve-terminal.mjs",
                         "example.csv": "crates/core/tests/fixtures/reference.csv"}.items():
        files[name] = (ROOT / source).read_bytes()
    files["START-HERE.txt"] = START.encode("utf-8")
    fixture = ROOT / "crates/core/tests/fixtures"
    files["replay-sessions.csv"] = (fixture / "nyse-2025-replay-sessions.csv").read_bytes()
    files["replay-ohlcv.csv"] = (fixture / "nyse-2025-replay-ohlcv.csv").read_bytes()
    for name in ("sessions", "bars", "splits", "dividends", "benchmark-bars", "benchmark-dividends",
                 "provider-series", "provider-benchmark"):
        files[f"total-return-{name}.csv"] = (fixture / f"synthetic-total-return-{name}.csv").read_bytes()
    files["session-net-total-return-dividends.csv"] = (
        fixture / "synthetic-session-net-total-return-dividends.csv"
    ).read_bytes()
    files["session-net-total-return-benchmark-dividends.csv"] = (
        fixture / "synthetic-session-net-total-return-benchmark-dividends.csv"
    ).read_bytes()
    files["weekday-bars.csv"] = (fixture / "synthetic-weekday-bars.csv").read_bytes()
    files["weekday-sessions.csv"] = (fixture / "synthetic-weekday-sessions.csv").read_bytes()
    files["session-volume-bars.csv"] = (fixture / "synthetic-session-volume-bars.csv").read_bytes()
    files["session-volume-calendar.csv"] = (fixture / "synthetic-session-volume-calendar.csv").read_bytes()
    files["tick-trades.csv"] = (fixture / "synthetic-tick-trades.csv").read_bytes()
    files["notional-trades.csv"] = (fixture / "synthetic-notional-trades.csv").read_bytes()
    files["recorded-prints.csv"] = (fixture / "synthetic-recorded-prints.csv").read_bytes()
    files["formula-bars.csv"] = (fixture / "synthetic-formula-bars.csv").read_bytes()
    files["formula-strategy.mwstrategy.json"] = (fixture / "synthetic-formula-strategy.mwstrategy.json").read_bytes()
    files["formula-library.mwformula.json"] = (fixture / "synthetic-formula-library.mwformula.json").read_bytes()
    increment = next(line.split()[1] for line in (fixture / "scalar-plugins.txt").read_text(encoding="utf-8").splitlines()
                     if line.startswith("increment "))
    files["scalar-increment.wasm"] = bytes.fromhex(increment)
    files["depth.csv"] = (fixture / "synthetic-depth.csv").read_bytes()
    files["footprint-trades.csv"] = (fixture / "synthetic-footprint.csv").read_bytes()
    files["trade-classification.csv"] = (fixture / "synthetic-trade-classification.csv").read_bytes()
    files["trade-markouts.csv"] = (fixture / "synthetic-trade-markouts.csv").read_bytes()
    files["trade-markout-depth.csv"] = (fixture / "synthetic-trade-markout-depth.csv").read_bytes()
    for kind in ("actions", "ohlcv", "sessions"):
        files[f"split-{kind}.csv"] = (fixture / f"synthetic-split-{kind}.csv").read_bytes()
    files["cash-dividends.csv"] = (fixture / "synthetic-cash-dividends.csv").read_bytes()
    files["dividend-withholding.csv"] = (fixture / "synthetic-dividend-withholding.csv").read_bytes()
    files["dividend-positions.csv"] = (fixture / "synthetic-dividend-positions.csv").read_bytes()
    files["universe-membership.csv"] = (fixture / "synthetic-universe.csv").read_bytes()
    files["delisting-terms.csv"] = (fixture / "synthetic-delisting-terms.csv").read_bytes()
    files["portfolio-holdings.csv"] = (fixture / "synthetic-portfolio-holdings.csv").read_bytes()
    files["equity-targets.csv"] = (fixture / "synthetic-equity-targets.csv").read_bytes()
    files["successor-shares.csv"] = (fixture / "synthetic-successor-shares.csv").read_bytes()
    files["subscription-rights.csv"] = (fixture / "synthetic-subscription-rights.csv").read_bytes()
    files["rights-holdings.csv"] = (fixture / "synthetic-rights-holdings.csv").read_bytes()
    files["rights-exercises.csv"] = (fixture / "synthetic-rights-exercises.csv").read_bytes()
    files["rights-journal.csv"] = (fixture / "synthetic-rights-journal.csv").read_bytes()
    files["capital-returns.csv"] = (fixture / "synthetic-capital-returns.csv").read_bytes()
    files["capital-return-basis.csv"] = (fixture / "synthetic-capital-return-basis.csv").read_bytes()
    files["portfolio-dividends.csv"] = (fixture / "synthetic-portfolio-dividends.csv").read_bytes()
    files["portfolio-dividend-withholding.csv"] = (fixture / "synthetic-portfolio-dividend-withholding.csv").read_bytes()
    files["split-revisions.csv"] = (fixture / "synthetic-split-revisions.csv").read_bytes()
    files["universe-prices.csv"] = (fixture / "synthetic-universe-prices.csv").read_bytes()
    files["universe-close-withdrawals.csv"] = (fixture / "synthetic-universe-close-withdrawals.csv").read_bytes()
    for kind in ("calendar", "prices", "splits", "dividends"):
        name = f"universe-total-return-{kind}.csv"
        files[name] = (fixture / f"synthetic-{name}").read_bytes()
    files["universe-net-total-return-dividends.csv"] = (
        fixture / "synthetic-universe-net-total-return-dividends.csv"
    ).read_bytes()
    files["listing-risk-membership.csv"] = (fixture / "synthetic-listing-risk-membership.csv").read_bytes()
    files["listing-risk-prices.csv"] = (fixture / "synthetic-listing-risk-prices.csv").read_bytes()
    files["cross-section-liquidity.csv"] = (fixture / "synthetic-cross-section-liquidity.csv").read_bytes()
    for name in ("links", "filings", "market-caps", "liquidity"):
        key = f"cross-section-valuation-{name}.csv"
        files[key] = (fixture / f"synthetic-{key}").read_bytes()
    for report in ("prices", "liquidity", "delayed-liquidity", "reports", "settlements", "rescheduled-settlements"):
        key = f"cross-section-split-{report}.csv"
        files[key] = (fixture / f"synthetic-{key}").read_bytes()
    for report in (
        "calendar", "dividends", "splits", "split-corrections",
        "split-withdrawals", "split-fill-reconciliation", "split-chain-reconciliation",
        "backdated-split", "late-split", "delisting-splits", "delisting-terms", "successors", "capital-returns",
    ):
        key = f"cross-section-return-{report}.csv"
        files[key] = (fixture / f"synthetic-{key}").read_bytes()
    for report in ("membership", "prices", "calendar", "splits", "dividends", "capital-returns", "liquidity"):
        key = f"gross-capital-ranks-{report}.csv"
        files[key] = (fixture / f"synthetic-{key}").read_bytes()
    files["cross-section-walk-liquidity.csv"] = (fixture / "synthetic-cross-section-walk-liquidity.csv").read_bytes()
    files["cross-section-membership.csv"] = (fixture / "synthetic-cross-section-membership.csv").read_bytes()
    files["cross-section-dividends.csv"] = (fixture / "synthetic-cross-section-dividends.csv").read_bytes()
    files["paper-dividend-withholding.csv"] = (fixture / "synthetic-paper-dividend-withholding.csv").read_bytes()
    files["cross-section-delisting.csv"] = (fixture / "synthetic-cross-section-delisting.csv").read_bytes()
    files["paper-successor-shares.csv"] = (fixture / "synthetic-paper-successor-shares.csv").read_bytes()
    files["paper-capital-returns.csv"] = (fixture / "synthetic-paper-capital-returns.csv").read_bytes()
    files["universe-sectors.csv"] = (fixture / "synthetic-universe-sectors.csv").read_bytes()
    for name in ("links", "filings", "market-caps"):
        key = f"universe-valuation-{name}.csv"
        files[key] = (fixture / f"synthetic-{key}").read_bytes()
    files["financial-filings.csv"] = (fixture / "synthetic-financial-filings.csv").read_bytes()
    files["financial-market-caps.csv"] = (fixture / "synthetic-financial-market-caps.csv").read_bytes()
    files["macro-calendar.csv"] = (fixture / "synthetic-macro-calendar.csv").read_bytes()
    files["piercing-dark-cloud.csv"] = (fixture / "synthetic-piercing-dark-cloud.csv").read_bytes()
    files["harami.csv"] = (fixture / "synthetic-harami.csv").read_bytes()
    files["inside-outside.csv"] = (fixture / "synthetic-inside-outside.csv").read_bytes()
    files["candle-stars.csv"] = (fixture / "synthetic-candle-stars.csv").read_bytes()
    files["candle-star-sessions.csv"] = (fixture / "synthetic-candle-star-sessions.csv").read_bytes()
    files["triangular-t3.csv"] = (fixture / "synthetic-triangular-t3.csv").read_bytes()
    files["acceleration-bands.csv"] = (fixture / "synthetic-acceleration-bands.csv").read_bytes()
    files["close-dispersion.csv"] = (fixture / "synthetic-close-dispersion.csv").read_bytes()
    files["close-order-statistics.csv"] = (fixture / "synthetic-close-order-statistics.csv").read_bytes()
    files["volume-movement.csv"] = (fixture / "synthetic-volume-movement.csv").read_bytes()
    files["rolling-regression.csv"] = (fixture / "synthetic-rolling-regression.csv").read_bytes()
    files["raff-regression.csv"] = (fixture / "synthetic-raff-regression.csv").read_bytes()
    files["theil-sen-regression.csv"] = (fixture / "synthetic-theil-sen-regression.csv").read_bytes()
    files["quadratic-regression.csv"] = (fixture / "synthetic-quadratic-regression.csv").read_bytes()
    files["parabolic-sar.csv"] = (fixture / "synthetic-parabolic-sar.csv").read_bytes()
    files["close-direction-runs.csv"] = (fixture / "synthetic-close-direction-runs.csv").read_bytes()
    files["regression-diagnostics.csv"] = (fixture / "synthetic-regression-diagnostics.csv").read_bytes()
    files["close-mad.csv"] = (fixture / "synthetic-close-mad.csv").read_bytes()
    files["true-range.csv"] = (fixture / "synthetic-true-range.csv").read_bytes()
    files["close-waterfall.csv"] = (fixture / "synthetic-close-waterfall.csv").read_bytes()
    files["ohlc-volatility.csv"] = (fixture / "synthetic-ohlc-volatility.csv").read_bytes()
    files["rolling-log-volatility.csv"] = (fixture / "synthetic-rolling-log-volatility.csv").read_bytes()
    files["digital-filters.csv"] = (fixture / "synthetic-digital-filters.csv").read_bytes()
    files["bezier-drawings.csv"] = (fixture / "synthetic-bezier-drawings.csv").read_bytes()
    files["candle-range-breakdown.csv"] = (fixture / "synthetic-candle-range-breakdown.csv").read_bytes()
    files["forecast-errors.csv"] = (fixture / "synthetic-forecast-errors.csv").read_bytes()
    files["ulcer-index.csv"] = (fixture / "synthetic-ulcer-index.csv").read_bytes()
    files["return-distribution.csv"] = (fixture / "synthetic-return-distribution.csv").read_bytes()
    files["drawdown-episodes.csv"] = (fixture / "synthetic-drawdown-episodes.csv").read_bytes()
    files["monthly-seasonality.csv"] = (fixture / "synthetic-monthly-seasonality.csv").read_bytes()
    files["long-shadow-patterns.csv"] = (fixture / "synthetic-long-shadow-patterns.csv").read_bytes()
    files["long-shadow-sessions.csv"] = (fixture / "synthetic-long-shadow-sessions.csv").read_bytes()
    files["ichimoku-midpoints.csv"] = (fixture / "synthetic-ichimoku-midpoints.csv").read_bytes()
    files["ichimoku-lagging.csv"] = (fixture / "synthetic-ichimoku-lagging.csv").read_bytes()
    files["gap-and-body.csv"] = (fixture / "synthetic-gap-and-body.csv").read_bytes()
    files["time-underwater.csv"] = (fixture / "synthetic-time-underwater.csv").read_bytes()
    files["candle-pattern-sessions.csv"] = (fixture / "synthetic-candle-pattern-sessions.csv").read_bytes()
    for kind in ("underlying", "quotes"):
        files[f"option-{kind}.csv"] = (fixture / f"synthetic-option-{kind}.csv").read_bytes()
    for kind in ("rules", "observations"):
        files[f"alert-{kind}.csv"] = (fixture / f"synthetic-alert-{kind}.csv").read_bytes()
    files["alert-observation-grant.json"] = (json.dumps({
        "format": "marketweft-observation-grant",
        "version": 1,
        "provider": "marketweft.demo",
        "grant": "synthetic-alert-observations",
        "observation_sha256": hashlib.sha256(files["alert-observations.csv"]).hexdigest(),
        "revision": 1,
        "rights": {
            "display": "granted", "storage": "granted",
            "automatedUse": "granted", "redistribution": "granted",
        },
    }, indent=2) + "\n").encode("utf-8")
    files["paper-events.csv"] = (fixture / "synthetic-paper-events.csv").read_bytes()
    files["paper-split-events.csv"] = (fixture / "synthetic-paper-split-events.csv").read_bytes()
    for kind in ("controls", "liquidity"):
        files[f"paper-depth-{kind}.csv"] = (fixture / f"synthetic-paper-depth-{kind}.csv").read_bytes()
    for kind in ("sessions", "bars", "trades"):
        files[f"backtest-{kind}.csv"] = (fixture / f"synthetic-backtest-{kind}.csv").read_bytes()
    inventory = json.loads((ROOT / "docs/dependencies.cdx.json").read_text(encoding="utf-8"))
    inventory["components"] = [item for item in inventory["components"]
                               if any(p["value"] in {"web-runtime", "core"} for p in item["properties"])]
    toolchain = tomllib.loads((ROOT / "rust-toolchain.toml").read_text(encoding="utf-8"))
    core = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]
    inventory["components"].append({
        "type": "library", "name": "marketweft_core.wasm", "version": core["version"],
        "hashes": [{"alg": "SHA-256", "content": hashlib.sha256(files["dist/marketweft_core.wasm"]).hexdigest()}],
        "properties": [{"name": "marketweft:rust-toolchain", "value": toolchain["toolchain"]["channel"]},
                       {"name": "marketweft:standard-library-notices", "value": "dist/rust-library-notices.html"},
                       {"name": "marketweft:dependency-notices", "value": "dist/WASM-THIRD-PARTY.txt"}],
    })
    files["SBOM.cdx.json"] = (json.dumps(inventory, indent=2) + "\n").encode("utf-8")
    OUTPUT.parent.mkdir(exist_ok=True)
    with zipfile.ZipFile(OUTPUT, "w") as archive:
        for name in sorted(files):
            info = zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            archive.writestr(info, files[name], compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
    print(OUTPUT)


if __name__ == "__main__":
    main()
