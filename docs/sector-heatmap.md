# Point-in-time sector heatmap

Open **Historical replay → Open universe replay → Start universe demo → Load demo prices**. In **Sector heatmap**, choose **Load demo sectors**. For custom data, load membership and price reports first, then upload **Sector and weight CSV**. All three input files are included in the portable build.

The heatmap uses the screening baseline and the same effective and known cutoffs. Each tile shows the listing, price return and reported weight. Tile width follows weight within a group with a minimum width for legibility. Color shows the direction and magnitude of the displayed return. Color intensity saturates at a 10% move, and striped tiles denote a missing return. Open a tile to see its screen rank, attribution and classification report times. [Screen inputs and ranking](universe-screen.md).

## Reports

```csv
universe,listing_id,effective_at,observed_at,sector,weight
DEMO-BASKET,BETA-001,2025-06-02T14:05:00Z,2025-06-02T14:16:00Z,Technology,0.4
```

Use the universe and listing IDs from the membership file, exact UTC timestamps and a nonnegative fractional weight from 0 to 1 with up to six decimal places. A blank weight means missing. Zero is a reported weight. Sector labels contain up to 40 ASCII letters, digits, spaces or `._-/&`. Blank or absent sectors appear in **Unclassified**. Reports may arrive before or after their effective times. Rows can be unordered. The import limit is 10,000 rows and 1 MiB of UTF-8. [Synthetic sector reports](../crates/core/tests/fixtures/synthetic-universe-sectors.csv).

For each listing, select the latest effective report at or before the target that has at least one visible revision. At that effective time take the latest revision observed by the known cutoff, inclusive. Later observations can correct or clear either field. Each row is a full replacement of both fields. Duplicate listing, effective and observation keys fail validation. Weights remain as supplied, so the displayed sum can differ from 100% when data are incomplete or membership changes.

## Weight coverage and attribution

- The heatmap preserves every member returned by the screen, including unranked members. Removed and delisted listings therefore contribute no tiles or weight.
- Known weight sums the reported weights of members. Covered weight sums weights for members with both a weight and a ranked return. The heatmap also counts missing weights.
- Sector weighted return is the sum of weight × return divided by that sector's covered weight. Contribution divides the same observed numerator by known weight across the universe. Missing inputs provide no contribution, and their known weights stay in the coverage denominator.
- Both measures show a dash when their denominator is zero. Observed contribution is partial when coverage is incomplete. Contributions aggregate from the same unrounded numerators. Displayed rows can differ from a displayed total by rounding. The engine rounds each price ratio to 12 decimal places before weighting, then displays returns and contributions to four decimal percentage places with midpoint rounding away from zero.

## Sector breadth

The **Sector heatmap** counts advancing, declining, unchanged and missing members for each sector and for the entire snapshot. These counts compare the exact baseline and target close ticks. A listing belongs to the sector report visible at the target’s effective and known cutoffs. A listing with either close absent counts as missing. Listings with a blank weight or a reported zero weight still count when their closes are available.

At an effective time of 14:10 UTC on June 2, 2025 and a known time of 14:10 UTC, Technology has one advancing member and Financials has one missing member. Advance the known time to 14:12 UTC for one advancing member in each sector. At 14:16 UTC both advancing members appear in Technology after the classification revision. Rewind to 14:10 UTC to recover the original sector counts and missing close.

The two-cutoff comparison shows breadth in each sector and the universe total on both sides. In the TypeScript SDK, `sectorHeatmap` and `compareSectorHeatmaps` expose `breadth` for the totals and for every group. The SDK returns `null` for net advances when no member has both closes. An observed balance of advancing and declining members yields zero.

## Verified demo cutoffs

| Effective UTC | Known UTC | Sector and weight evidence |
| --- | --- | --- |
| 14:10 | 14:10 | ALFA in Technology and BETA in Financials. BETA's close is late. Covered weight is 60% of 100% known and observed contribution is 1.2%. |
| 14:10 | 14:12 | Full weight coverage and 6% observed contribution. Financials returns 12% and contributes 4.8 percentage points. |
| 14:10 | 14:16 | BETA moves to Technology after the sector revision. Its price revision makes the group's weighted return 1.6%. |
| 14:20 | 14:25 | Only BETA remains after ALFA's removal becomes known. Its 40% known weight is fully covered. |
| 14:35 | 14:35 | The heatmap is empty after BETA-001 is delisted. |
| 14:45 | 14:45 | BETA-002 appears in Unclassified with missing weight and return. |
| 14:50 | 14:50 | ALFA has moved to Industrials. The now-classified new BETA remains missing its weight. |

Times are UTC on June 2, 2025. Rewind to restore earlier classifications, prices and coverage. [Architecture decision](adr/0008-sector-attribution.md).

## Compare heatmaps at two cutoffs

Load sector and weight reports, then open **Compare sector heatmaps at two cutoffs**. Enter an effective and known UTC time for each side, or copy the current replay cutoffs. Both sides share the screen baseline. The table shows covered and known weight, weighted return and contribution for each sector, including sectors that appear on only one side.

Open **Listing evidence** to see the sector, reported weight, price return and classification timestamps for each side. The comparison joins listings by their stable IDs. A reused ticker appears under separate listing IDs. A missing classification appears as Unclassified, and a missing weight or return appears as a dash. Select **Compare sectors** again after changing an input file or the baseline.

For the demo, hold both effective times at 14:10 UTC on June 2, 2025. Compare a known time of 14:10 to 14:16. The first snapshot covers 60% of known weight, with BETA in Financials and a missing target close. The second has full coverage and places BETA in Technology after the revised classification and price become known. Technology’s revised weighted return is 1.6%.

## Native and Python sector heatmaps

The `marketweft-research sector-heatmap` and `marketweft-research sector-compare` commands use the same classifier and breadth counts as the offline browser. The Python SDK exposes `ResearchEngine.sector_heatmap` and `ResearchEngine.compare_sector_heatmaps`. Each accepts membership, prices and sector CSV text plus a shared baseline UTC timestamp. The single query accepts one effective and known cutoff. The comparison accepts an independent effective and known cutoff for each side.

Each snapshot includes universe and sector breadth, covered and known weights, and each listing’s return, rank and classification timestamps. Weights are fractional millionths. Returns and contributions use 0.0001 percentage-point units. `None` represents missing evidence. A zero weight, zero return or zero net advances remains an observed value.

For a direct command, send a tab-separated header ending in a line feed, followed by the exact bytes of the membership, price and sector reports. The header fields are `marketweft-sector-heatmap`, protocol `1`, membership byte length, price byte length, baseline UTC, effective UTC and known UTC. The comparison uses `marketweft-sector-comparison` and the same version, lengths and baseline, followed by before effective and known times, then after effective and known times. Exact UTC values use the `YYYY-MM-DDTHH:MM:SSZ` format. The response begins with the protocol, version and universe ID. Each snapshot has an `H` total row, `S` sector rows and their `L` listing rows. A blank line separates the two comparison snapshots.

The demo starts with one advancing listing and one missing close at 14:10 UTC. Keep the effective time and advance the known cutoff to 14:16 UTC. Both advancing listings now belong to Technology and its weighted return is 1.6%. Repeating the earlier query gives the original snapshot, including the missing Financials close.

## Local service sector heatmaps

The screen-scoped service returns the same snapshot through REST, resumable WebSocket and typed gRPC. Each page carries full breadth and weight totals, sector aggregates and the selected membership, price and classification evidence for the listed rows. [Local sector heatmap requests](local-rest-research.md#sector-heatmaps)

The read-only MCP tool `sector_heatmap_as_of` pages the same breadth and weight totals with exact classification, rank and contribution fields. [Sector heatmaps through MCP](local-mcp-research.md#sector-heatmaps)

## Gross total-return sector heatmap

In **Gross total-return ranking**, load its demo or apply your authorized calendar, raw closes and corporate reports. Expand **Gross total-return sector heatmap** and choose **Load demo total-return sectors**. For custom input, apply the sector and weight CSV using the same header as the price heatmap. The portable build includes `universe-sectors.csv`, `universe-membership.csv` and the four `universe-total-return-*.csv` files. The map uses the ranking's baseline, quote currency and replay cutoffs. [Gross ranking inputs](universe-screen.md#gross-total-return-ranking).

Each sector retains every current member, including any unranked tile. The sector and weight come from the report effective at the target and visible at the known cutoff. A tile shows weight, return and screen rank. Open it to see the classification timestamps, raw endpoint evidence, applied reports and any missing scheduled close. The group's breadth compares each complete linked index to its base of 100. A member with a missing price window or a currency mismatch counts as missing even if both endpoint closes are present.

Known weight sums the effective members' reported weights. Covered weight uses only members with a complete return and a reported weight. Sector weighted return divides the sum of weight × gross return by the sector's covered weight. Contribution divides by the known weight of the entire universe. A sector with no positive covered weight has no reported weighted return or contribution. Blank weights leave individual attribution unavailable. A valid zero weight shows zero listing contribution when the universe has positive known weight. The engine weights each index in trillionths of an index point and rounds the final measures to six decimal percentage places, with midpoint rounding away from zero.

The demo uses a 14:00:00 UTC baseline on June 2, 2025.

| Effective UTC | Known UTC | Verified result |
| --- | --- | --- |
| 14:10:00 | 14:11:59 | Technology and Financials are visible. BETA's late close leaves 60% covered and 1.2% observed contribution. |
| 14:10:00 | 14:12:00 | Financials returns 13% and contributes 5.2 percentage points. Total contribution is 6.4%. |
| 14:10:00 | 14:16:00 | BETA's sector revision moves it to Technology. Both listings tie at 2%. |
| 14:10:00 | 14:18:00 | BETA's dividend revision lifts Technology's weighted return to 2.8%. |
| 14:20:00 | 14:25:00 | ALFA's removal leaves 40% known weight. Technology returns 11.207921%. |
| 14:30:00 | 14:34:59 | The missing 14:25 close leaves BETA uncovered even though both endpoints are known. |
| 14:30:00 | 14:35:00 | The known delisting leaves an empty heatmap. |

In the TypeScript research SDK, call `sectorTotalReturnHeatmap(membershipCsv, pricesCsv, sectorsCsv, query)` using the same query as `universeTotalReturnScreen`. Each sector contains the complete ranking evidence for its listings, classification times and weights. Aggregate returns and contributions are nullable `bigint` ticks in millionths of a percentage point. The weights are integer millionths of a fraction. [TypeScript gross ranking query](research-universe-screen.md#gross-total-return-ranking).

### Native and Python gross sector heatmaps

Run `marketweft-research sector-total-return` or call `sector_total_return_heatmap` from the Python research engine. The Python method takes the same inputs and cutoffs as `screen_universe_total_return` plus the sector and weight CSV.

```python
report = engine.sector_total_return_heatmap(
    membership_csv, prices_csv, sectors_csv, calendar_csv,
    currency="USD",
    baseline_at="2025-06-02T14:00:00Z",
    effective_at="2025-06-02T14:10:00Z",
    known_at="2025-06-02T14:12:00Z",
    splits_csv=splits_csv,
    dividends_csv=dividends_csv,
)
assert report.contribution == 6_400_000
assert report.groups[1].sector == "Financials"
assert report.groups[1].weighted_return == 13_000_000
```

For the CLI, send a UTF-8 header with 12 tab-separated fields and a line feed. Send the protocol `marketweft-sector-total-return`, version `1`, the six CSV byte lengths, the baseline, effective and known UTC timestamps and the uppercase quote currency. Append the six CSVs in this order. Use a zero byte length for either omitted corporate report.

1. Sector and weight reports
2. Universe membership
3. Raw exact closes
4. Session calendar
5. Split reports
6. Dividend reports

The response begins with the protocol, version and universe ID. A line beginning with `H` reports the applied baseline, effective and known seconds and currency. The next line begins with `H` and reports known weight, covered weight, contribution and five breadth fields. Each group begins with `S`, its sector, known weight, covered weight, weighted return, contribution and the same breadth fields. Breadth gives advances, declines, unchanged, missing and net advances. Lines beginning with `L` give the member's reported weight, classification effective and observed seconds and contribution, followed by the 16 native gross ranking fields and the optional close withdrawal timestamp. An empty field indicates unavailable evidence. [Gross ranking wire fields](research-universe-screen.md#native-and-python-gross-total-return-ranking).

Python returns integer millionths of a fraction for weights and integer millionths of a percentage point for weighted returns and contributions. Dates are UTC seconds. The result includes the full original rank evidence under each listing. Exchange the same inputs and cutoff sequence with the read-only MCP tool for pages with identical weights, contributions and ranks. [MCP gross sector heatmap](local-mcp-research.md#gross-total-return-sector-heatmap).

## Gross sector heatmaps over the research service

With a screen credential, send the same six inputs and three cutoffs to the local research service. REST and unary gRPC return one bounded page. WebSocket streams the same pages and can resume by listing offset. Each page repeats the full snapshot totals and the full totals for every sector shown on that page. [REST, WebSocket and gRPC contract](local-rest-research.md#gross-total-return-sector-heatmaps).

## Compare two gross sector heatmaps

Apply total-return ranking and sector reports, then expand **Compare gross sector heatmaps at two cutoffs**. Enter the effective and known UTC times for each side. Use **Use current as before** or **Use current as after** to copy the surrounding replay cutoff into that side. Both sides use the same baseline, currency, calendar and source reports. Each side selects membership, closes, corporate actions and sector evidence using its own cutoffs. Either side can represent the earlier cutoff.

Compare the full universe contribution, each sector's covered weight, weighted return and contribution, and both sides' breadth. Open **Gross sector listing evidence** to compare each listing's original full-universe rank, classification, contribution, return and coverage. Rows match stable listing IDs. A removed member and a replacement using the same ticker retain their own rows. An absent side shows **Out of universe**, and an incomplete return still shows its most specific coverage status.

With the demonstration's 14:00 UTC baseline on June 2, set both effective times to 14:10. Compare known 14:12 against 14:18 UTC. The universe moves from 6.4% to 2.8%, a change of −3.6 percentage points. BETA-001 moves from Financials to Technology and its reported gross return drops from 13% to 4% on the revised close and dividend. Earlier cutoffs recover the prior classification and the missing-close state. Reversing the inputs reverses the reported changes.

**Download gross sector comparison CSV** requires permission to redistribute the ranking and sector reports. The file contains before and after rows for the universe, each sector and each listing. The `present` field is 0 when a sector or listing is absent on that side. A blank sector with a present listing represents unclassified evidence. Returns, contributions and their changes are exact integer millionths of a percentage point. Changes subtract the reported before value from the reported after value, and stay blank when either value is unavailable. Positive rank movement means a better rank. The file retains both cutoffs, full linked index ticks, close and report times, action counts, and source names. Repeating the same comparison with the same inputs reproduces the exact CSV.

### Compare gross sectors from the SDKs and CLI

From TypeScript, call `compareSectorTotalReturnHeatmaps(membershipCsv, pricesCsv, sectorsCsv, query, before, after)`. The shared query takes `calendarCsv`, `currency`, `baselineAt`, and optional `splitsCsv` and `dividendsCsv`. Each cutoff takes `effective` and `known` as exact UTC strings. Both sides return the same typed snapshot as a separate `sectorTotalReturnHeatmap` call.

The Python method takes the same four source CSVs as the single snapshot. Pass `currency`, `baseline_at`, `before_effective_at`, `before_known_at`, `after_effective_at` and `after_known_at`. The split and dividend CSVs are optional. The return contains the two validated snapshots in `before` and `after`. [Python example](../packages/python-research/README.md#compare-gross-sector-heatmaps).

For the native command, run `marketweft-research sector-total-return-compare`. Send the UTF-8 header tag `marketweft-sector-total-return-comparison`, version `1`, the same six CSV byte lengths and then the baseline, before effective, before known, after effective and after known UTC timestamps, followed by the quote currency. Separate the 14 fields with tabs and append one line feed and the six CSVs in the [single-snapshot order](#native-and-python-gross-sector-heatmaps). The response echoes the protocol and universe ID. Its `C` line gives the five cutoffs as integer UTC seconds and the currency. The before and after snapshots have the same `H`, `S` and `L` rows as the single-snapshot report and are separated by one empty line.

### Scoped comparison and read-only MCP

Use the same five UTC cutoffs in the scoped service or read-only MCP. The paired result pages each snapshot in its original sector and listing order. Full aggregates stay available when one side uses fewer pages. Collect both sides and match rows by `listing_id` to reproduce the comparison. [REST, WebSocket and gRPC](local-rest-research.md#compare-gross-total-return-sector-heatmaps) · [Read-only MCP](local-mcp-research.md#compare-gross-sector-heatmaps).

## Net total-return sector heatmap

In **Gross total-return ranking**, load the net ranking demo or apply authorized raw closes, sessions, splits and dividend reports with withholding. Open the sector heatmap, select **Net total return** under **Sector return basis**, and load the demo sectors or an authorized sector and weight CSV. Both bases use the same selected sector report, replay cutoffs and quote currency. [Net ranking inputs](universe-screen.md#net-total-return-ranking).

The map groups the net ranking by the classifications visible at the effective and knowledge cutoffs. Known weight includes the reported weights of all effective members. Covered weight requires a complete linked net return and a reported weight. A listing with an unavailable return remains in its sector with the first missing close or withholding time and any observed endpoint closes. A weighted sector return divides the covered return numerator by the sector's covered weight. Sector and listing contributions use the whole universe's known weight. All calculations use the full linked index before rounding to a millionth of a percentage point. Zero weight contributes zero when the universe has weight and the listing has a return. A weighted return with zero covered weight appears as unavailable.

| Knowledge time on June 2, 2025 (UTC) | Result with baseline 14:00 and effective 14:10 |
| --- | --- |
| 14:11:59 | BETA-001 is missing its target close. Known weight is 100%, covered weight is 60%, and the observed contribution is 1.2%. |
| 14:12:00 | The close arrives. BETA-001 is missing withholding at the 14:10 close and the same weight gap remains. |
| 14:13:00 | BETA-001 ranks first with 12.6% in Financials. Its contribution is 5.04%, and the universe contribution is 6.24%. |
| 14:16:00 | The classification revision groups both listings in Technology. Both rank first at 2%. |
| 14:18:00 | BETA-001 ranks second at 1.6%, and Technology's weighted net return is 1.84%. |
| 14:21:00 | The latest BETA-001 report leaves withholding blank. Technology still has 100% known weight and 60% covered weight. |

The **Download net sector heatmap CSV** action requires redistribution permission for the ranking and sector inputs. The CSV contains universe, sector and listing records with weight and exact integer return ticks, evidence times, status and source labels. Rewind to 14:12:00 to reproduce the original bytes.

### Native CLI and SDKs

Use `PriceBook::sector_net_total_return_heatmap` in Rust, `sectorNetTotalReturnHeatmap` in TypeScript, and `ResearchEngine.sector_net_total_return_heatmap` in Python. They return the same grouped net ranks, contributions, classification times and missing-withholding evidence. [TypeScript SDK](../packages/research/README.md#net-total-return-sector-heatmap) · [Python SDK](../packages/python-research/README.md#net-total-return-sector-heatmap).

Send the CLI `sector-net-total-return` command the `marketweft-sector-net-total-return` version 1 frame. Use the gross sector input order and its six byte lengths. The response echoes the net protocol, universe, cutoffs and quote currency, then emits the existing heatmap summary and sector records. Each listing record has one extra trailing field for `missing_withholding_at`, an integer UTC epoch second when present. The remaining records use the same exact decimal units as the gross heatmap. [Gross sector wire fields](#native-and-python-gross-sector-heatmaps).

The same snapshot is available over scoped REST, resumable WebSocket, typed gRPC, and read-only MCP. [Net sector API](local-rest-research.md#net-total-return-sector-heatmaps) · [Net sector MCP](local-mcp-research.md#net-total-return-sector-heatmap).

## Compare two net sector heatmaps

Select **Net total return** in the sector heatmap and expand **Compare net sector heatmaps at two cutoffs**. The before and after sides share the baseline, currency and applied reports. Each side uses its own effective and knowledge cutoffs for membership, closes, classification and withholding. Under **Net sector listing evidence**, a member with a missing close or missing withholding keeps its earliest affected session time. An absent member appears as **Out of universe**.

With the fixture baseline at 14:00 and both sides effective at 14:10 UTC on June 2, 2025, compare known 14:12 with known 14:18. The reported universe contribution moves from 1.2% to 1.84%, a change of +0.64 percentage points. BETA-001 is initially in Financials with a withholding gap. It ranks second in Technology after the revised dividend report. Set before known to 14:13 to see its return move from 12.6% to 1.6% and its rank move from first to second. Reversing the cutoffs reverses the signed changes when both values are available.

Download the net comparison CSV when the source permissions allow redistribution. The CSV includes both cutoffs and rows for universe totals, sectors and stable listing IDs. It records `missing_close_at` and `missing_withholding_at` separately, along with exact net return ticks and the signed change where both returns are known. Repeating a cutoff pair with the same inputs reproduces the CSV bytes.

Use `PriceBook::compare_sector_net_total_return_heatmaps` in Rust, `compareSectorNetTotalReturnHeatmaps` in TypeScript or `ResearchEngine.compare_sector_net_total_return_heatmaps` in Python. Send the native command `sector-net-total-return-compare` a `marketweft-sector-net-total-return-comparison` version 1 frame with the shared source sizes, baseline and four cutoff times as in the gross comparison. Both returned snapshots use net listing records, with the additional withholding-gap field. [Gross framing](#compare-two-gross-sector-heatmaps) · [Scoped service](local-rest-research.md#compare-net-total-return-sector-heatmaps) · [Read-only MCP](local-mcp-research.md#compare-net-sector-heatmaps).
