# Recorded footprint and cumulative volume delta

Select an instrument in the chart workspace and open **Recorded footprint**. Choose **Footprint trades CSV** and load that instrument's trades. The synthetic NVDA chart also offers **Load footprint demo**, using the packaged footprint-trades.csv.

Set the interval in whole seconds and the price increment to a positive decimal with at most six fractional digits. The **Execution from (UTC)** and **Execution through (UTC)** fields select an inclusive execution window. **Footprint known time (UTC)** limits the calculation to trades observed by that time. Choose **Query footprint** to apply the inputs. Step through populated buckets to inspect price bins and the corresponding exact cumulative delta. **Download footprint** includes every populated bin in the window. Expand **Price profiles** to aggregate that same window into volume and time-price opportunities. [Price profiles](price-profiles.md).

## Trade input

Use this exact header.

    instrument,executed_at,observed_at,sequence,price,size,aggressor

Use the selected instrument's canonical ID and UTC execution and observation times. The file also accepts Unix seconds. Observation times must be nondecreasing, and positive unsigned 64-bit capture sequences must increase strictly. The observation time must be at or after execution. Prices can be signed and each trade size must be positive. Both allow six fractional digits.

Set the aggressor to buy, sell or unknown using source evidence. Unknown volume contributes to total size and stays visible in the table and CSV. Only buy and sell volume contributes to signed delta.

## Aggregation and evidence

Time buckets start at UTC epoch multiples of the interval. Price bins start at multiples of the price increment. Each bin includes its lower boundary and excludes its upper boundary, including for negative prices. Only populated buckets and bins appear. The query window can include part of a bucket, whose listed start and end still describe the full interval.

Bucket delta equals eligible buy size minus eligible sell size. The cumulative delta begins at zero for the selected execution window and adds each bucket's delta in execution-time order. The chart plots that cumulative series at bucket boundaries. Exact per-bin totals, last observation, first and last capture sequence, and cutoffs remain available in the table or CSV. Sums use wide fixed-point integers.

Late trades join the bucket of their execution once observed. Advancing only the knowledge cutoff can recalculate an older bucket and later cumulative totals. Rewinding both inputs to a previously used query reproduces that query's CSV.

## Synthetic example

Use a 60-second interval, a price increment of 0.5, an execution start of 1969-12-31T23:59:59Z, and an execution end of 1970-01-01T00:01:00Z. At knowledge 1970-01-01T00:01:00Z, the cumulative delta ends at −1. The first trade at a negative price belongs to the bin from −0.5 to 0. Advance knowledge by one second to include two late trades. The middle bucket reports 3 units of unknown volume, and the window's cumulative delta ends at 8.900001.

The terminal reads the capture locally after its offline cache is ready. [Synthetic trade fixture](../crates/core/tests/fixtures/synthetic-footprint.csv).

## Classify trade sides from recorded quotes

Expand **Classify trade sides from recorded quotes** inside Recorded footprint. Load trade and [depth reports](recorded-depth.md) for the same instrument. The classification accepts the seven-field trade input above and the six-field form ending in `size`. Choose the execution window, independent knowledge time, and maximum quote age in seconds.

Source-reported buy and sell labels take precedence. For an unknown trade, the calculation reconstructs the latest book observed strictly before its execution. Both best quotes must have an event time within the maximum age. The calculation compares the exact transaction price with the bid–ask midpoint. Above the midpoint is inferred as buy, below as sell, and a midpoint tie stays unknown. Locked quotes, missing or stale best quotes, sequence gaps, and crossed books leave the side unknown. The audit gives the reason and the original event and observation times for each available quote.

Choose **Download classification audit** to retain the evidence and cutoffs. **Plot classified trades** sends the visible capture prefix to the footprint. Load new cutoffs in the classification and plot again to include later-observed rows.

The NVDA demo includes a trade executed at 14:00:04 UTC and observed at 14:00:08 UTC. Rewind knowledge to 14:00:07 UTC and plot the seven observed trades for a cumulative delta of −4.500001. Advance knowledge to 14:00:13 UTC and plot again. The late trade uses the quote observed at 14:00:03 UTC, adding 5 buy units. The footprint reports cumulative delta of 0.499999 and unknown volume of 7.75. [Synthetic trades](../crates/core/tests/fixtures/synthetic-trade-classification.csv)

## Recorded trade markouts

In the same panel, select **Load markout demo** or load your trade and depth CSVs. Enter a **Markout horizon** of 1–86,400 whole seconds and choose **Run trade markouts**. The execution window selects trades and **Classification known through** sets the latest observation the report can use. A trade first appears when its own report arrives.

The horizon is the execution time plus the requested delay. The benchmark uses the latest book observed at or before that exact horizon, and each best quote must meet the maximum age using its source event time. A later quote leaves that horizon's result intact even when the quote reports an earlier event. The status distinguishes a horizon still ahead of the knowledge cutoff, an unknown trade side, and an absent, unsynchronized, incomplete, stale or locked quote.

The report uses the trade's aggressor side. A buy's markout is the horizon bid–ask midpoint minus the execution price. A sell's markout is the execution price minus that midpoint. Values are per unit in the source price's currency. The engine preserves half ticks when the bid and ask sum to an odd tick. [Midpoint benchmark and markout formula](https://www.sec.gov/comments/s7-05-18/s70518-4406380-175663.pdf)

In the demo on June 2, 2025, set the knowledge cutoff to 14:00:02 UTC. The 14:00:01 buy is pending. At 14:00:03 UTC it reports 1.0000005. At 14:00:04 UTC the next buy reports 0.0000005. Advance to 14:00:06 UTC to see the late-ingested sell at −1.5000005 and a different sell at exactly zero. **Download markout audit** exports the trade, the cutoff and horizon, the result status, and the book and quote stamps. It writes empty values for unavailable results and `0` for zero. Rewind to 14:00:04 UTC to recover the original CSV. [Synthetic trades](../crates/core/tests/fixtures/synthetic-trade-markouts.csv) · [Synthetic depth](../crates/core/tests/fixtures/synthetic-trade-markout-depth.csv)

### Native and Python trade markouts

Use the Python SDK with the native research executable to reproduce the same horizon and quote evidence.

```python
snapshot = engine.recorded_trade_markouts(
    "NASDAQ:NVDA", trades_csv, depth_csv,
    from_at="2025-06-02T13:59:57Z", through_at="2025-06-02T14:00:15Z",
    known_at="2025-06-02T14:00:06Z",
    horizon_seconds=2, max_quote_age_seconds=4,
)
assert snapshot.rows[5].markout_half_ticks == -3_000_001
assert snapshot.rows[5].horizon_quote.sequence == 101
```

The snapshot includes both execution bounds, the inclusive knowledge cutoff, and the applied horizon and quote age. Markouts are signed integers in half ticks, each worth 0.0000005 price units. The SDK verifies the calculation from the original prices, side, and quote levels and preserves unavailable values as `None`. [Python SDK](../packages/python-research/README.md)

The `marketweft-research trade-markouts` command reads a UTF-8 request from standard input. Its first line contains five tab-separated fields, in order `marketweft-recorded-trade-markouts`, `1`, the trades CSV byte length, horizon seconds, and maximum quote age in seconds. Four newline-terminated lines follow with the canonical instrument, execution start, execution end and knowledge cutoff. Use exact UTC timestamps. Append the trade and depth CSV bytes in that order. Each CSV may contain up to 8 MiB.

The ASCII response starts with the protocol identifier, version, and trade count. The `C` row echoes the instrument, UTC seconds, horizon and age. Each `T` row carries execution and observation seconds, sequence, price, size, side and classification basis. A `Q` row gives the classification book with optional `B` and `A` bid and ask rows. The `M` row carries horizon UTC seconds, status and optional signed half ticks. A horizon quote uses `H`, `I` and `J` for the book, bid and ask. Quote rows retain sequence, event time and observation time. Book evidence includes its state and any sequence failure. Level evidence includes the exact price ticks.
