# Universe screening through the research interfaces

The Python SDK, TypeScript SDK and local MCP server use the terminal’s point-in-time ranking engine. Supply the same membership and price CSV contents and the same three UTC times to reproduce a terminal snapshot. The source files remain under the caller’s control. [Universe screen and fixture](universe-screen.md).

| Field | Meaning |
| --- | --- |
| Baseline | Exact time of the starting close |
| Effective | Target close time and effective membership time |
| Known | Inclusive cutoff for membership reports and close revisions |

Supplying a later known cutoff can reveal a close, correction or removal while leaving the effective time fixed. Both endpoints use exact price times. An unavailable endpoint leaves the listing unranked and the missing close empty.

## Python and TypeScript

Use the native research executable with the Python SDK and provide the CSV strings.

```python
result = engine.screen_universe(
    membership_csv, prices_csv,
    baseline_at="2025-06-02T14:00:00Z",
    effective_at="2025-06-02T14:10:00Z",
    known_at="2025-06-02T14:12:00Z",
)
print([(row.listing_id, row.rank, row.return_units) for row in result.rows])
```

The TypeScript SDK uses the bundled Wasm and exposes the equivalent calculation.

```ts
const rows = research.universeScreen(
  membershipCsv, pricesCsv,
  '2025-06-02T14:00:00Z', '2025-06-02T14:10:00Z', '2025-06-02T14:12:00Z',
)
```

With the bundled fixtures, BETA-001 ranks first with a return of 120,000 units, followed by ALFA-001 with 20,000. Each unit represents 0.0001 percentage points. Python exposes integers and TypeScript exposes `bigint` for exact returns, including values beyond the JavaScript safe-integer range.

## Market breadth report

The TypeScript SDK provides the counts alongside the same ranked evidence as `universeScreen`.

```ts
const { breadth, rows } = research.universeScreenReport(
  membershipCsv, pricesCsv,
  '2025-06-02T14:00:00Z', '2025-06-02T14:10:00Z', '2025-06-02T14:12:00Z',
)
// breadth = { advancing: 2, declining: 0, unchanged: 0, missing: 0, netAdvances: 2 }
```

Counts use exact closes at both endpoints. `netAdvances` is `null` when every active listing is missing an endpoint or when the universe is empty. [Market breadth rules](universe-screen.md#market-breadth).

## Cumulative market breadth

Use `marketBreadthSeries` in TypeScript with the same reports, an exact start and end, an independent knowledge cutoff and a whole-number interval in seconds.

```ts
const points = research.marketBreadthSeries(
  membershipCsv, pricesCsv,
  '2025-06-02T14:00:00Z', '2025-06-02T14:27:00Z', '2025-06-02T14:25:00Z', 300,
)
// points.map(row => row.cumulativeNetAdvances) returns [1, 1, null, null, 0]
```

Each row returns `baselineAt` and `effectiveAt` as integer UTC seconds, the full `breadth` count object, and `cumulativeNetAdvances`. The two advance values are `null` when no close pair is available for the row. [Market breadth history in the terminal](universe-screen.md#market-breadth-history).

## Native and Python cumulative breadth

The Python `market_breadth_series` method returns the universe ID and immutable interval points. It uses the same two report files, an exact UTC grid and an independent knowledge cutoff.

```python
result = engine.market_breadth_series(
    membership_csv, prices_csv,
    from_at="2025-06-02T14:00:00Z",
    through_at="2025-06-02T14:27:00Z",
    known_at="2025-06-02T14:25:00Z",
    interval_seconds=300,
)
assert tuple(point.cumulative_net_advances for point in result.points) == (1, 1, None, None, 0)
```

Run `marketweft-research breadth-series` with a tab-separated header ending in LF. The fields are `marketweft-breadth-series`, protocol `1`, membership CSV byte length, start UTC, end UTC, known UTC and interval seconds. Append the exact membership CSV bytes followed by the exact prices CSV bytes.

The response header contains the identifier, protocol and universe ID. Each interval row includes start and end as UTC seconds, advancing, declining, unchanged, missing, signed net advances and cumulative net advances. The last two fields are empty for an uncovered interval. The command emits at most 1,000 completed intervals, and a final partial interval is excluded. [Terminal breadth history](universe-screen.md#market-breadth-history).

## Cumulative breadth through the research service

Query the same regular grid through authenticated REST, WebSocket and gRPC or the read-only MCP tool. Pagination retains all earlier covered intervals in the cumulative sum. [REST, WebSocket and gRPC](local-rest-research.md#cumulative-market-breadth) · [MCP](local-mcp-research.md#cumulative-market-breadth).

## Native and Python market breadth

The Python SDK returns an immutable report with the universe ID, market breadth and the ranked rows with both membership and price evidence.

```python
report = engine.screen_universe_report(
    membership_csv, prices_csv,
    baseline_at="2025-06-02T14:00:00Z",
    effective_at="2025-06-02T14:10:00Z",
    known_at="2025-06-02T14:11:59Z",
)
assert report.breadth.advancing == 1
assert report.breadth.missing == 1
assert report.breadth.net_advances == 1
```

The native command is `marketweft-research screen-report`. Use the standard screening request fields with the identifier `marketweft-screen-report` and protocol `1`. The response starts with the same identifier, protocol and universe ID. The next line contains tab-separated advancing, declining, unchanged, missing and net advance counts. The final count is an empty field when every price comparison is unavailable. The rest of the response uses the existing screening row format. [Market breadth rules and fixture](universe-screen.md#market-breadth).

## MCP

Call `screen_universe_as_of` with `membership_csv`, `prices_csv`, `baseline_at`, `effective_at` and `known_at`. Each MCP row includes the selected membership change and its effective and observation times, the two close observations, rank and return. Close ticks and return units are decimal strings. Unavailable closes, returns or ranks are `null`.

Set `include_breadth` to `true` to get the full-snapshot counts in `breadth`. The same counts accompany every page and `net_advances` can be `null` when no listing has both prices. Reuse the flag and both input CSVs and cutoffs when requesting the next page. [REST, WebSocket and gRPC](local-rest-research.md#market-breadth-in-universe-pages).

Set `limit` to page up to 1,000 rows. For subsequent pages, pass the returned `next_offset` as `offset` with the same data and cutoffs. Ranks are computed before pagination. Input limits are 1 MiB for membership and 2 MiB for prices. [MCP configuration](local-mcp-research.md).

## Native process protocol

The Python client invokes `marketweft-research screen`. It sends a UTF-8 header with six tab-separated fields and a trailing newline. The fields are `marketweft-screen`, protocol `1`, membership byte size, baseline UTC, effective UTC and known UTC. The membership CSV bytes follow the header, then the prices CSV bytes.

The response header contains the identifier, protocol and universe ID. Each following line contains the listing ID, instrument, membership change ID, membership effective and observed UTC seconds, optional rank and return units, and each endpoint’s optional close ticks and observed UTC seconds. Fields use tabs and missing numbers use empty fields. On failure, the executable exits with a diagnostic on standard error.

A row with a withdrawal adds two trailing fields for the baseline and target withdrawal times in Unix seconds. The other field is empty if only one close was withdrawn. Rows without withdrawals retain eleven fields. TypeScript exposes `baselineWithdrawnAt` and `currentWithdrawnAt` when present. The Python screening methods use `baseline_withdrawn_at` and `current_withdrawn_at`, with `None` when unavailable. [Close withdrawal CSV and replay](universe-screen.md#close-withdrawals)

## Compare rank snapshots

Use one baseline close time and supply independent effective and known UTC times for each snapshot. Each comparison row joins the listings that were active in either snapshot, ordered by stable listing ID. An effective membership change becomes visible only when its report is known. Returns use the exact closes available under that side’s known cutoff. A missing close stays empty. Rank movement is the before rank minus the after rank and is available when both ranks exist. [Offline comparison](universe-screen.md#compare-ranks-at-two-cutoffs).

The TypeScript SDK returns an array with each listing’s before and after evidence. Prices and returns use exact `bigint` values.

```ts
const rows = research.compareUniverseRanks(
  membershipCsv, pricesCsv, '2025-06-02T14:00:00Z',
  { effective: '2025-06-02T14:10:00Z', known: '2025-06-02T14:12:00Z' },
  { effective: '2025-06-02T14:10:00Z', known: '2025-06-02T14:18:00Z' },
)
```

The Python SDK returns the universe ID and rows. Price ticks and return units use exact integers.

```python
report = engine.compare_universe_ranks(
    membership_csv, prices_csv,
    baseline_at="2025-06-02T14:00:00Z",
    before_effective_at="2025-06-02T14:10:00Z",
    before_known_at="2025-06-02T14:12:00Z",
    after_effective_at="2025-06-02T14:10:00Z",
    after_known_at="2025-06-02T14:18:00Z",
)
```

Call read-only MCP `compare_universe_ranks_as_of` with the same named fields as the Python method. The result includes all five applied times, the universe ID, total rows and the requested page. Close ticks and return units are decimal strings. Missing values are JSON `null`. The default page has up to 200 rows and `limit` accepts 1–1,000. To continue, keep the same CSV contents and times and pass `next_offset` as `offset`. Offsets run from 0 to 5,000. Membership remains bounded to 1 MiB and prices to 2 MiB.

With the action-aware close CSV, each side exposes its own baseline and target withdrawal times in Unix seconds. In TypeScript the optional fields are `baselineWithdrawnAt` and `currentWithdrawnAt`. Python uses `baseline_withdrawn_at` and `current_withdrawn_at`, with `None` for absent evidence. MCP includes either field only while the withdrawal is visible on that side. [Offline withdrawal comparison](universe-screen.md#compare-withdrawn-closes)

### Native rank comparison protocol

The Python SDK invokes `marketweft-research rank-compare`. Send eight tab-separated header fields followed by a newline and the membership and prices CSV bytes. The fields are `marketweft-rank-comparison`, `1`, membership byte size, baseline UTC, before effective UTC, before known UTC, after effective UTC and after known UTC.

The response header contains the identifier, protocol and universe ID. Each row starts with 13 tab-separated fields. The listing ID and instrument come first, then five fields for the before snapshot and five for the after snapshot, followed by rank movement. Each snapshot contains its membership evidence, rank, return units, baseline close and target close. Membership evidence is a comma-separated action code, change ID, effective UTC seconds and observed UTC seconds. Action codes are 0 for member, 1 for removed and 2 for delisted. Each close contains its integer ticks and observed UTC seconds separated by a comma. Empty fields represent unavailable values. A row with a withdrawal appends four Unix timestamp fields for the before baseline, before target, after baseline and after target. Fields without a withdrawal are empty.

## Gross total-return ranking

Use `universeTotalReturnScreen` from the TypeScript research engine to rank members at an independent effective and knowledge cutoff. Supply the universe membership CSV, raw close revision CSV, session calendar and common quote currency. Optional corporate reports use the split or dividend headers with `listing_id` prepended. [Input examples and cutoff walkthrough](universe-screen.md#gross-total-return-ranking).

```ts
const ranks = engine.universeTotalReturnScreen(membershipCsv, pricesCsv, {
  calendarCsv,
  currency: 'USD',
  baselineAt: '2025-06-02T14:00:00Z',
  effectiveAt: '2025-06-02T14:10:00Z',
  knownAt: '2025-06-02T14:12:00Z',
  splitsCsv,
  dividendsCsv,
})
```

The example places BETA-001 first with `window.percentTicks === 13000000n` and `window.indexTicks === 113000000000000n`. Return percentage ticks have six decimal places and index ticks have twelve. Each row carries its stable listing ID, membership change and observation times, exact endpoint close ticks and their observation times if present. Completed rows also include split and dividend counts and their latest applied report times. Incomplete rows have `null` rank and window. A missing close provides the first relevant `missingCloseAt` UTC timestamp in seconds. A currency mismatch leaves that field `null`. Ranked rows come first, with listing ID ordering for ties and the unranked remainder.

### Native and Python gross total-return ranking

With the native Rust research executable installed, call `screen_universe_total_return` from the Python SDK. Use the membership and four universe total-return fixtures from the portable archive.

```python
report = engine.screen_universe_total_return(
    membership_csv, prices_csv, calendar_csv,
    currency="USD",
    baseline_at="2025-06-02T14:00:00Z",
    effective_at="2025-06-02T14:10:00Z",
    known_at="2025-06-02T14:12:00Z",
    splits_csv=splits_csv,
    dividends_csv=dividends_csv,
)
assert report.rows[0].listing_id == "BETA-001"
assert report.rows[0].window.percent_ticks == 13_000_000
assert report.rows[0].window.index_ticks == 113_000_000_000_000
```

The result returns the three applied cutoffs in UTC seconds, the common quote currency and the full set of ranked and unranked member rows. Each complete window includes its split and dividend counts and the observation time of its latest applied report of each type. Missing windows, endpoints and observation times use `None`. [Read-only MCP paging](local-mcp-research.md#universe-gross-total-return-ranks).

`marketweft-research universe-total-return` accepts a UTF-8 header line with 11 tab-separated fields. Send `marketweft-universe-total-return`, `1`, the five CSV byte lengths in order, the baseline, effective and known timestamps in `YYYY-MM-DDTHH:MM:SSZ` form, and the uppercase quote currency. After the newline concatenate membership, raw prices, calendar, split and dividend CSV bytes in that order. Supply a zero length for either omitted corporate reports file. Membership, calendar and each corporate file accept up to 1 MiB each. Prices accept up to 2 MiB.

The response starts with the protocol, version and universe ID. The second line contains `H`, the three applied UTC seconds and the currency. Each row begins with 16 tab-separated fields in this order.

1. Listing ID, instrument, membership change ID, effective second and observed second.
2. Rank, status and missing-close second.
3. Baseline and target close. Each present close consists of positive millionth ticks and observation seconds separated by a comma.
4. Linked index in trillionths of an index point, gross return in millionths of a percentage point, split count, dividend count, latest split report second and latest dividend report second.

Empty fields represent unavailable values. See the browser contract for coverage priority, the action boundary and competition ranks. [Gross total-return methodology](universe-screen.md#gross-total-return-ranking).

## Net total-return ranking

The Rust method `PriceBook::net_total_return_screen(query)` uses the existing universe return query and selects the reported net dividend cash basis. From TypeScript, call `universeNetTotalReturnScreen(membershipCsv, pricesCsv, query)`. The Python equivalent is `screen_universe_net_total_return`. All three use the same calculation and keep the gap time separate from the missing-close time. [Withholding inputs and fixture](universe-screen.md#net-total-return-ranking).

Run `marketweft-research universe-net-total-return` with the `marketweft-universe-net-total-return` version 1 frame. Use the same five byte lengths, timestamps, quote currency and CSV order as the gross ranking. The response echoes the net protocol, universe and `H` line. Its rows carry the same first sixteen fields followed by a seventeenth field, `missing_withholding_at`, in Unix seconds. It is present for the `missing-withholding` status and empty otherwise. The status retains the observed endpoint prices and leaves the linked return and rank empty. Complete rows report net return in millionths of a percentage point and index in trillionths of an index point. [Gross ranking wire fields](#native-and-python-gross-total-return-ranking) · [Python usage](../packages/python-research/README.md#universe-net-total-return-ranking).

The same result is available via scoped REST, paged WebSocket, typed gRPC and read-only MCP. [Service methods](local-rest-research.md#universe-net-total-return-ranks) · [MCP tool](local-mcp-research.md#universe-net-total-return-ranks).

### Linked close withdrawal fields

Each gross rank has 16 base wire fields. Each net rank has 17, including the withholding slot. A rank with a known withdrawal for the selected missing close appends one Unix-seconds field after those base fields. The withdrawal timestamp gives the report's observation time. The existing missing-close field gives the scheduled close time. Sector listing rows embed the same ranking suffix, including in both independently evaluated sides of a comparison.

TypeScript exposes `missingCloseWithdrawnAt` on the rank. Python exposes `missing_close_withdrawn_at` as an integer or `None`. Scoped REST, resumed WebSocket and read-only MCP include `missing_close_withdrawn_at` only when known. Typed gRPC exposes it as an optional 64-bit integer. [Replay fixture](universe-screen.md#linked-return-withdrawal-evidence).

## Compare linked return ranks

In Rust, call `PriceBook::compare_total_return_ranks` or `compare_net_total_return_ranks` with the before query and the after cutoff. In TypeScript, call `compareUniverseTotalReturnRanks(membershipCsv, pricesCsv, query, before, after)` or `compareUniverseNetTotalReturnRanks`. The common query holds `calendarCsv`, `currency`, `baselineAt` and optional `splitsCsv` and `dividendsCsv`. Each cutoff has `effective` and `known` UTC timestamps. Python exposes `compare_universe_total_return_ranks` with explicit before and after cutoff keywords and optional `net=True`.

Run `marketweft-research universe-total-return-compare` or `universe-net-total-return-compare`. The UTF-8 header starts with `marketweft-universe-total-return-comparison` or `marketweft-universe-net-total-return-comparison` and version 1. Follow with the five single-rank CSV byte lengths, the baseline, before effective, before known, after effective and after known UTC timestamps, and currency. Concatenate the five CSVs after the newline in the same order as the ranking request.

The response echoes the protocol and universe ID, then a `C` line with the five cutoff seconds and currency. Each listing uses three lines. The first starts with `R` and gives the listing ID, instrument, places gained and signed return change in millionths of a percentage point. The next two lines contain the before and after membership evidence as `state,change_id,effective_at,observed_at` with state 0 for member, 1 for removed and 2 for delisted. Unknown membership leaves the field empty. If the listing is active on that side, a tab and the corresponding gross or net ranking fields follow. Both delta fields are empty when either return is unavailable. Rows sort by stable listing ID. [Terminal comparison](universe-screen.md#compare-total-return-ranks) · [Scoped service](local-rest-research.md#compare-universe-total-return-ranks) · [Read-only MCP](local-mcp-research.md#compare-universe-total-return-ranks).

## Valuation screen

Rust exposes `screen_universe_valuation` with a parsed universe and financial book, link CSV, and a query. In TypeScript, call `universeValuationScreen(membershipCsv, issuerLinksCsv, filingsCsv, capitalizationCsv, query)` with `effectiveAt`, `knownAt`, `metric` and `basis`. Python exposes `screen_universe_valuation` with equivalent source arguments and snake-case query keywords. The metric is `price-earnings`, `price-sales` or `price-book`. The basis is `annual` or `trailing`.

Run `marketweft-research universe-valuation`. Send a UTF-8 tab-delimited header containing `marketweft-universe-valuation`, version 1, the four CSV byte lengths, effective and known UTC timestamps, metric and basis. After the newline concatenate membership, issuer links, filings and capitalization CSVs in order. The response begins with the protocol, version and universe ID, followed by an `H` line with both cutoff seconds, metric and basis. Each listing begins with an `R` line containing the following fields after its tag.

1. Listing ID, instrument, membership report ID, membership effective and observed seconds.
2. Issuer ID, link effective second and link observed second.
3. Rank, coverage status, multiple ticks and denominator ticks.
4. Capitalization report ID, effective and observed seconds, currency and amount ticks.
5. The count of following `F` lines. Each gives the filing ID, fiscal start and end, publication and observation seconds, currency, revenue, common net income, common equity and operating cash flow.

Empty fields indicate unavailable evidence. Amounts use millionths of the reported currency. The multiple uses millionths of one turn. The same issuer and capitalization evidence is available through REST, resumed WebSocket, typed gRPC and read-only MCP. [Valuation fixture and export](financial-statements.md#valuation-screen).

## Sector valuation ranks

Use `screen_sector_valuation` in Rust or `sectorValuationScreen(membershipCsv, issuerLinksCsv, filingsCsv, capitalizationCsv, sectorsCsv, query)` in TypeScript. Python exposes `screen_sector_valuation` with the same source arguments and snake-case query keywords. Each report gives membership and valuation coverage totals, sector summaries and the original universe valuation rows with sector rank and classification times.

The `marketweft-research sector-valuation` command uses protocol `marketweft-sector-valuation` and version 1. Start with the sector CSV byte length, then the four valuation CSV byte lengths, effective, known, metric and basis. Concatenate sectors, membership, issuer links, filings and capitalization after the newline. The response begins with the protocol, version, universe and valuation cutoff line. Each group has a `G` row with sector, active count, valued count and median ticks. Named groups sort by sector, followed by the optional unclassified group with an empty sector field and no median.

The existing valuation listing and filing lines follow in universe rank order. An `S` line before each listing carries the sector, sector rank and classification effective and observed seconds. An explicit classification with no sector can carry its times. Empty fields represent unavailable evidence. [Valuation rank wire fields](#valuation-screen) · [Cutoff fixture and median methodology](financial-statements.md#sector-valuation-ranks).
