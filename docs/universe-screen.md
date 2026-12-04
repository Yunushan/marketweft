# Point-in-time universe screen

Open **Historical replay → Open universe replay → Start universe demo**, then choose **Load demo prices** in **Universe screen**. The screen shares the replay's effective and known times. Set **Baseline time (UTC)** and select **Set baseline** to change the first price time. The baseline defaults to the first membership replay cutoff.

The example starts at 14:00 UTC on June 2, 2025. Use **Next cutoff** for the synchronized membership timeline. To inspect a price report or revision between membership checkpoints, use **Run as-of query** with the times in this table.

| Effective UTC | Known UTC | Ranked and unranked members |
| --- | --- | --- |
| 14:05 | 14:05 | ALFA-001 leads at +1%. BETA's available close is outside the effective membership. |
| 14:10 | 14:10 | ALFA-001 leads at +2%. BETA-001 joins and is unranked because its target close is late. |
| 14:10 | 14:12 | BETA-001 leads at +12%, followed by ALFA-001 at +2%. |
| 14:10 | 14:16 | The corrected BETA-001 close reduces its return to +1%, behind ALFA-001's +2%. |
| 14:20 | 14:24:59 | BETA-001 leads at +8%, followed by ALFA-001 at +4%. |
| 14:20 | 14:25 | Only BETA-001 remains, ranked first at +8%. ALFA's late removal report is now visible. |
| 14:35 | 14:35 | No members remain after BETA-001's delisting is known. |
| 14:45 | 14:45 | BETA-002 is a member and has a target close. It is unranked because its own baseline is missing. |

Restore an earlier known time to reconstruct the corresponding rank, prices and missing values.

## Price input

Load a [membership CSV](universe-membership.md) first, then choose **Universe prices CSV → Load prices**. Use the same universe ID and stable listing IDs in both files. The portable build includes `universe-membership.csv` and `universe-prices.csv`. [Generated price fixture](../crates/core/tests/fixtures/synthetic-universe-prices.csv).

```csv
universe,listing_id,price_at,observed_at,close
DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:12:00Z,56
```

- Supply UTF-8 with exact `YYYY-MM-DDTHH:MM:SSZ` times, a positive close up to 2,000,000,000 and at most six decimal places. Reports may be unordered. The limit is 20,000 rows and 2 MiB. A header-only file represents no prices.
- `price_at` identifies the close. `observed_at` is when that value was available and must be at or after `price_at`. Revise a close by adding a row for the same listing and price time with a later observation time. Duplicate listing, price and observation keys are errors.
- Use the same currency and price basis for both endpoints of a listing. Feed any point-in-time adjustments as input revisions. The screen calculates price return and has no dividend cash flows, FX conversion or delisting proceeds.

## Close withdrawals

Choose **Load close withdrawal demo** in Universe screen. Use the existing membership file and keep the 14:00 UTC baseline. For the 14:10 UTC target, BETA-001 ranks first at 12% when its close arrives at 14:12. The correction at 14:16 moves it to second. At 14:17 the close is withdrawn, so BETA-001 stays in the results with its original baseline, a withdrawal timestamp, and no return or rank. Its 14:18 replacement restores first place at 14%. At 14:19, a withdrawal of the baseline leaves the target close visible and makes the ranking unavailable again. The baseline returns at 14:21. Rewinding restores the original listing, close and rank evidence. [Generated withdrawal fixture](../crates/core/tests/fixtures/synthetic-universe-close-withdrawals.csv)

To import withdrawals, use the six-column price header with `action` before `close`.

```csv
universe,listing_id,price_at,observed_at,action,close
DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:12:00Z,upsert,56
DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:17:00Z,withdraw,
DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:18:00Z,upsert,57
```

An `upsert` requires a valid positive close. A `withdraw` requires an empty close. The latest visible report for the exact listing and price time controls the selected close. Breadth counts the affected listing as missing. A withdrawal at an interior close also interrupts gross and net linked returns. At effective 14:20, BETA-001's 14:23 withdrawal of the 14:10 close makes its linked return unavailable until the 14:24 replacement. [SDK and wire format](research-universe-screen.md#native-process-protocol) · [Scoped screen pages](local-rest-research.md#market-breadth-in-universe-pages)

## Ranking contract

1. Select memberships effective at the target from revisions known at the inclusive observation cutoff. A new member can rank using its own pre-membership baseline if that close was known. A removed or delisted listing stays outside the screen.
2. Require a close at each exact endpoint. At each time, select the latest report observed by the knowledge cutoff. The baseline can equal the target. An absent endpoint leaves the listing visible with that endpoint marked **Missing**, no rank and no return. There is no stale-price carry-forward.
3. Rank descending by `(target / baseline − 1) × 100`. Compare the exact ratios with integer cross-products. Exact ties share rank and leave a gap before the next rank. Listing ID orders ties and unranked rows. Display percentages round to four decimal places with halfway values away from zero. The screen shows each selected close and when it became known.

Screening is local and available offline after the app installs its asset cache. Membership reports and close prices stay in the current replay view. Use the sector heatmap below the screen to add dated classifications, coverage and attribution for the same listings. [Relative returns](relative-returns.md) · [Sector heatmap](sector-heatmap.md) · [Architecture decision](adr/0007-point-in-time-screen.md).

## Market breadth

The **Market breadth** readout counts advancing, declining, unchanged and missing listings among members effective at the target and known by the selected cutoff. Direction compares the exact stored close ticks, so a price move can count even when the displayed return rounds to zero. A missing endpoint counts toward **Missing**. A delisted or removed member leaves all four counts once that change is effective and known.

Net advances equals advancing minus declining. A balanced result or a flat comparison can produce zero. The readout says **unavailable** when no member has both closes. The ranking rows beneath the counts retain each selected close and its observation time. [Nasdaq’s definition of advance–decline](https://www.nasdaq.com/glossary/b/ad).

With the 14:00 UTC baseline, query effective 14:10 UTC on June 2, 2025. At a known cutoff of 14:11:59, there is one advance and one missing close. At 14:12:00, there are two advances and no missing closes. Effective 14:45 UTC after the delisting and new listing gives one missing baseline and unavailable net advances. Restoring the earlier cutoff restores the earlier counts. [TypeScript report](research-universe-screen.md#market-breadth-report).

## Market breadth history

Expand **Market breadth history**, set **Breadth interval (seconds)**, and choose **Run breadth history**. The selected baseline anchors a regular UTC grid and the effective cutoff ends it. Each completed interval compares its exact starting and ending closes. Membership is effective at each interval end. The shared known cutoff controls both membership reports and the close versions used throughout the history.

The chart accumulates advancing minus declining listings over covered intervals. The table retains advancing, declining, unchanged and missing counts for every interval. If no listing has both closes, the chart leaves a gap and the CSV leaves net advances and cumulative values blank for that interval. At the next covered interval, the cumulative calculation resumes from the preceding covered value. A covered interval can have a genuine net or cumulative zero. [Fidelity’s advance–decline definition](https://www.fidelity.com/learning-center/trading-investing/advance-decline).

For the packaged example, use the initial 14:00 UTC baseline, an effective cutoff of 14:27 and the default 300-second interval. The 14:10 cumulative count is 2 when known through 14:11:59 and 3 when the reported close arrives at 14:12:00. With knowledge through 14:25, the revised price gives a cumulative count of 1 at 14:10. Gaps at 14:15 and 14:20 precede a genuine cumulative zero at 14:25. **Download breadth history** records both UTC endpoints, the knowledge cutoff, data source names and the exact interval counts. The limit is 1,000 completed intervals. [TypeScript SDK](research-universe-screen.md#cumulative-market-breadth).

## Compare ranks at two cutoffs

Open **Compare ranks at two cutoffs** after loading the price reports. Enter a separate effective time and known time for **Before** and **After**, or copy the current replay pair into either side. Both sides use the selected screen baseline. Each rank calculation uses the reports known at its own cutoff, including revisions to the baseline close.

The table joins the active listings from both sides by listing ID. It shows additions, retained members, removals and delistings. An unranked member displays which exact close is missing. Places gained is the before rank minus the after rank, and appears only when a listing is ranked on both sides. A reused ticker keeps separate rows for its listing IDs.

Download the comparison CSV for both cutoffs, exact close prices, their observation times, and the effective and known timestamps of the selected membership change. Results are ordered by listing ID. The prior comparison remains available after a malformed query. Changing the baseline or either source requires a new comparison.

### Compare withdrawn closes

Load the close withdrawal demo, open **Compare ranks at two cutoffs**, and set both effective times to 14:10 UTC on June 2, 2025. Use 14:17 for **Before known (UTC)** and 14:19 for **After known (UTC)**. BETA-001 shows a withdrawn target on the before side and a withdrawn baseline on the after side. Each side keeps its other available close. Rank movement is unavailable because both sides are unranked.

Set the after knowledge cutoff to 14:18 to see the replacement put BETA-001 first at 14%. Set it back to 14:19 to restore the earlier comparison. If either snapshot contains a withdrawal, the CSV appends four withdrawal timestamp columns for the baseline and target of each side, with empty fields wherever a withdrawal is absent. [Withdrawal report format](#close-withdrawals) · [SDK and native evidence](research-universe-screen.md#compare-rank-snapshots)

## Gross total-return ranking

In Universe screen, expand **Gross total-return ranking** and choose **Load total-return ranking demo**. Keep the baseline at 14:00:00 UTC on June 2, 2025. Set the effective and known times in the surrounding universe replay and run the as-of query. The rank uses members effective at the target close. It can use prices from before a listing joined when those prices were already known by the query cutoff.

| Effective UTC | Known UTC | Expected ranking |
| --- | --- | --- |
| 14:05:00 | 14:05:00 | ALFA-001 is first at 1%. |
| 14:10:00 | 14:11:59 | ALFA-001 is first at 2%. BETA-001 has a missing target close. |
| 14:10:00 | 14:12:00 | BETA-001 is first at 13% after its two-for-one split and 0.25 USD gross dividend. ALFA-001 is second at 2%. |
| 14:10:00 | 14:16:00 | The corrected BETA-001 close puts both listings at 2% and rank 1. |
| 14:10:00 | 14:18:00 | A revised dividend lifts BETA-001 to 4% and rank 1. |
| 14:20:00 | 14:24:59 | BETA-001 is first at 11.207921%. ALFA-001 is second at 4%. |
| 14:20:00 | 14:25:00 | The known removal leaves BETA-001 in first place. |
| 14:30:00 | 14:34:59 | BETA-001 is unranked because the 14:25:00 close is missing. Its baseline and target still appear in the CSV. |
| 14:30:00 | 14:35:00 | The known delisting leaves an empty universe. |
| 14:45:00 | 14:45:00 | BETA-002 uses the reused ticker and has a missing baseline under its own listing ID. |

The baseline and target must match closes in the supplied chronological session calendar. Every scheduled close in that window needs its own positive raw quote under the listing ID. The price file uses the existing universe price header and selects the latest report known by the query for each exact close. The baseline starts at an index of 100. Each next close links the prior index by the return on the split-adjusted shares plus gross ex-date cash, reinvested at that close. The session engine treats each exact close as an observation of the final one-second interval. An event effective exactly at the close belongs to the following interval. Future-effective events and reports after the known cutoff are excluded. Ranking uses index values in trillionths of an index point. Equal index values share a rank and leave the corresponding gap in the following rank. The terminal shows return percentages with up to six decimal places.

For authorized sources, apply a session calendar, raw closes, a common uppercase quote currency and optional split and dividend reports. Use the [split](corporate-actions.md) and [dividend](cash-dividends.md#replay-your-own-dividend-reports) CSV formats with a leading `listing_id` column. Each listing can have its own revisions. A known applicable dividend in another currency leaves the listing unranked. The screen keeps declared gross cash in the common currency and does no FX conversion. Membership and prices retain their respective 1 MiB and 2 MiB limits. The calendar and each actions file accept up to 1 MiB.

**Download total-return rankings CSV** requires permission to redistribute the selected evidence. It records the exact linked index, reported endpoint closes, rank, membership report, missing close time, latest applied action observations and source names. Returning to the same cutoffs with the same sources reproduces the file. [TypeScript API](research-universe-screen.md#gross-total-return-ranking).

### Linked return withdrawal evidence

In **Gross total-return ranking**, choose **Load linked close withdrawal demo**. Keep the baseline at 14:00 UTC and set the effective time to 14:20 UTC on June 2, 2025. Expand **Net total-return ranking** to use the same close history and calendar. The demonstration has no dividend or split reports.

| Known UTC | BETA-001 in both linked rankings |
| --- | --- |
| 14:22:59 | Rank 1 at 5.882353%. |
| 14:23:00 | Unranked. The scheduled 14:10 close is missing and its withdrawal became known at 14:23. |
| 14:24:00 | Rank 1 at 5.882353% after the replacement. |

An absent baseline close takes priority, followed by an absent target close and then the first absent interior close. If the latest report for that exact missing close withdrew it, the row includes the withdrawal observation time. An absent close with no known report has only its scheduled close time. The same evidence appears under the listing in both sector heatmaps and on the affected side of a sector comparison. The rank CSVs, net sector heatmap CSV and sector comparison CSVs add a final `missing_close_withdrawn_at` column when at least one included row has a known withdrawal. Rewinding restores the earlier evidence and exact CSV bytes.

[SDK and native fields](research-universe-screen.md#linked-close-withdrawal-fields).

### Compare total-return ranks

Apply the ranking inputs and open **Compare total-return ranks at two cutoffs**. Choose gross or net total return and enter an effective and known time for each side. Both sides use the same baseline, currency and source files. The result includes every listing active on either side and joins them by stable listing ID. A removed or delisted listing retains the known membership report. An active listing with unavailable return remains visible with its own missing-close, withdrawal, currency or withholding evidence.

Places gained equals before rank minus after rank. Return change equals the after return minus the before return in millionths of a percentage point. Both require complete returns on both sides. The comparison shows an explicit zero when a listing and its return are unchanged.

| Demo | Before | After | Expected result |
| --- | --- | --- | --- |
| Linked close withdrawal | Effective 14:05, known 14:05 | Effective 14:20, known 14:24 | BETA-001 joins and ranks first at 5.882353%. |
| Linked close withdrawal | Effective 14:20, known 14:22:59 | Effective 14:20, known 14:23 | BETA-001 stays a member and loses its rank. The after side records its 14:10 close withdrawal. |
| Linked close withdrawal | Effective 14:20, known 14:24 | Effective 14:20, known 14:25 | ALFA-001 is removed and BETA-001 retains rank 1 and the same return. |
| Net total return | Effective 14:10, known 14:12 | Effective 14:10, known 14:13 | BETA-001 goes from unknown withholding to first at 12.6%. |
| Net total return | Effective 14:10, known 14:13 | Effective 14:10, known 14:18 | BETA-001 loses one place and its net return changes by −11 percentage points. |

The times are UTC on June 2, 2025. When the applied sources permit redistribution, **Download total-return comparison CSV** emits paired before and after rows with both cutoffs, exact rank and return movements, endpoint close observations, report times and source names. Returning to the same cutoffs and inputs reproduces the file byte for byte. [SDK and native protocol](research-universe-screen.md#compare-linked-return-ranks).

## Net total-return ranking

In **Gross total-return ranking**, expand **Net total-return ranking**. Use the same baseline, effective and knowledge cutoffs, authorized raw closes, calendar and corporate reports. The net ranking links close-to-close returns after subtracting the withholding amount from each applicable dividend per share. Both rankings use the reported split basis and reinvest the appropriate cash at the applicable close. The reported payment date remains part of the source report. [Dividend report format](cash-dividends.md#reported-withholding).

For universe reports, prefix each dividend row with its `listing_id` and add `withholding_per_share` to the dividend header. Each amount is in the reported dividend currency, between zero and the gross amount. A blank field and the legacy gross-only format record unknown withholding. A zero field explicitly records zero withholding. The latest dividend revision visible at the cutoff supplies both amounts, including a blank that supersedes a known amount. A positive dividend with unknown withholding leaves the linked window unranked and names the affected close. A window with no applicable positive distribution links its price and split return. Net cash requiring currency conversion leaves the listing unranked. Explicit full withholding yields zero cash.

Load the net demo. With the 14:00 UTC baseline and effective time at 14:10 UTC on June 2, 2025, advance the known cutoff through the report sequence.

| Known UTC | BETA-001 result |
| --- | --- |
| 14:11:59 | Missing the target close. |
| 14:12:00 | Both closes are visible. Withholding is unknown, so the net return is unavailable. |
| 14:13:00 | Reported withholding gives 12.6% net and first rank. |
| 14:16:00 | Explicit zero withholding and the revised close leave both listings tied at 2%. |
| 14:18:00 | A revised dividend and withholding give 1.6% net and second rank. Gross return is 4%. |
| 14:19:00 | Full withholding leaves 1% net. |
| 14:21:00 | A revised report withdraws the withholding amount and the net result becomes unavailable. |
| 14:23:00 | The latest terms give 3.4% net and first rank. |

**Download net total-return rankings CSV** uses the same redistribution grant as the gross view. The file records the reported close and action evidence, stable listing identity, the exact linked index and net return, and the first affected close in `missing_withholding_at` where applicable. Returning to the same inputs and cutoffs reproduces the file byte for byte. [Net fixture](../crates/core/tests/fixtures/synthetic-universe-net-total-return-dividends.csv) · [Net ranking SDKs and command](research-universe-screen.md#net-total-return-ranking).

## Total-return ranking history

Apply closes, a calendar and any split or dividend reports in **Gross total-return ranking**, then open **Total-return ranking history**. Enter a first decision at a scheduled close, use the surrounding effective cutoff for the last scheduled close, and choose a lookback of 1–252 sessions. Choose gross or reported net and up to 64 listings per decision. The calendar needs enough preceding closes to reach the first baseline. The history covers up to 512 decisions.

Each decision uses its scheduled close for both effective and knowledge time. The surrounding knowledge cutoff controls which decisions appear. A delayed observation can contribute to a later decision while the earlier decision remains fixed. Every decision shows the ranked and unranked counts, the selected listings and the latest applied corporate-action observation times. The download preserves these fields with exact returns, endpoint close evidence and source names when the redistribution grant permits it.

For the synthetic ranking demo on June 2, 2025, set the first decision to 14:05 UTC, the last to 14:25 UTC and the lookback to one session. At 14:10 knowledge, the history has two decisions. ALFA is the sole member at 14:05. BETA joins by 14:10 and is unranked because its close arrives at 14:12. Advance knowledge to 14:30 to reveal four decisions. Both listings rank at 14:20. At 14:25 ALFA's removal is known and BETA's close is missing, so the decision has zero ranked and one unranked listing. Rewinding to 14:10 reproduces the first download.

Run the same signals against a split-aware ledger in [Total-return paper strategies](cross-sectional-paper.md#total-return-paper-strategies).

## Gross screening with capital returns

In **Gross total-return ranking**, load a **Gross ranking capital returns CSV** with the raw closes and session calendar. The file uses the [paper capital-return CSV](paper-corporate-cash.md#paper-capital-returns) format. Apply the sources and use **Effective time** and **Known time** to reconstruct the screen. The return window ends at the effective session close. Only reports visible at the known time affect the window.

The gross screen reinvests same-currency capital returns at the applicable close alongside dividends. A positive distribution in another currency leaves the member unranked. With permission to redistribute the sources, export the exact result, capital-return report time and source filename as CSV. The TypeScript SDK accepts the same file contents as `capitalReturnsCsv` in `universeTotalReturnScreen`.

## Gross ranking history with capital returns

Load a **Gross ranking capital returns CSV** with the raw closes, session calendar and any split and dividend reports. The capital-return source uses the [paper capital-return CSV](paper-corporate-cash.md#paper-capital-returns) format. Run **Total-return ranking history** with **History return basis** set to **Gross**. An authorization to export every selected source is required for the history CSV.

Each decision uses the latest terms known at its own close. The engine reinvests same-currency capital returns at the applicable ex-time close, alongside ordinary dividends. If a split takes effect at the same time, both distributions use post-split units. A foreign-currency positive payment leaves the affected listing unranked. An explicit zero revision removes the cash amount and retains its latest observation as evidence. The history records the capital-return source, action count and latest observation separately from dividends.

Load the portable archive's **gross-capital-ranks-membership.csv** and **gross-capital-ranks-prices.csv** in Universe Replay. Use the matching calendar, splits, dividends and capital-return sources. Set the first decision to 14:02 UTC, the effective cutoff to 14:04 UTC and the lookback to two sessions on June 2, 2025.

- At 14:02, A is the sole ranked listing with −1%. B's close arrives at 14:02:15, after that decision.
- At 14:03, A ranks first at 4%. The late reports contribute one dividend and one capital return. B ranks second and newly added C ranks third.
- At 14:04, B has left the universe. A's positive EUR capital return leaves it unranked, and C is the sole ranked listing.
- Rewind the knowledge cutoff to 14:02:29 to reproduce the first decision and its CSV.

The same fixture can drive [gross paper strategy replay](cross-sectional-paper.md#strategy-gross-capital-return-rankings).
