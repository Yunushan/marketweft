# Candlestick pattern replay

Open **Historical replay → Start candlestick pattern demo** or start a replay from a local OHLCV history and its session calendar. Step to an observation, expand **Candlestick patterns**, and choose **Scan observed candles**. Each result includes the pattern, when the candle opened, and the UTC time its price became known. The scanner reports the total and displays up to the 25 most recent matches at that replay step.

Patterns use the raw OHLCV prefix even when the chart displays split-adjusted candles. The scanner checks the automated-use permission and expiry on imported histories with a structured grant.

| Pattern | Rule |
| --- | --- |
| Doji | The high exceeds the low and the body is at most 10% of that range, including equality. |
| Bullish engulfing | A rising real body covers the previous falling real body and extends strictly beyond at least one of its ends. |
| Bearish engulfing | A falling real body covers the previous rising real body and extends strictly beyond at least one of its ends. |
| Piercing | After a falling candle, the next candle opens below the prior low and closes strictly above the prior body's midpoint and below its open. |
| Dark Cloud Cover | After a rising candle, the next candle opens above the prior high and closes strictly below the prior body's midpoint and above its open. |

A real body is the interval between open and close. Rules that use multiple candles require consecutive observed intervals in the same session. A missing interval or session boundary resets the comparison. The final partial interval becomes known at the calendar's early close. The rules use integer price ticks.

The demo discloses a bullish engulfing candle at 14:02 UTC and a bearish one at 14:03 UTC on January 12, 2026. There is no match across the missing interval. A doji appears at 14:06 UTC, and the last doji appears at the next day's 14:02:30 UTC early close. Rewind and scan again to reproduce the earlier result. [Synthetic bars](../crates/core/tests/fixtures/synthetic-candle-patterns.csv) · [Synthetic calendar](../crates/core/tests/fixtures/synthetic-candle-pattern-sessions.csv).

[Save and inspect pattern alerts](replay-alerts.md#candlestick-pattern-alerts).

## Piercing and Dark Cloud Cover

These rules classify two observed candles by their price gap and body penetration. The prior low or high must be crossed at the next open. The close must lie strictly inside the indicated half of the prior body. The midpoint comparison doubles the close in integer ticks so a half-tick boundary remains exact. The scanner uses this two-candle geometry with no separate trend or body-length filter. [Piercing](https://www.tradingview.com/support/solutions/43000592558-bullish-piercing-anticipating-a-trend-reversal-at-market-lows/) · [Dark Cloud Cover](https://www.tradingview.com/support/solutions/43000592563-bearish-dark-cloud-cover-how-to-read-a-failed-push-higher-in-an-uptrend/)

The portable archive includes `piercing-dark-cloud.csv` and `candle-pattern-sessions.csv`. Import the prices, select the session calendar with a 60-second interval, and start replay. The example shows Piercing at 14:02 UTC and Dark Cloud Cover at 14:03 UTC on January 12, 2026. A close equal to the midpoint and an open equal to the prior low leave the count unchanged. The January 13 Dark Cloud Cover appears at 14:02:30 UTC when the early session closes. Rewinding one event withholds it again. [Synthetic prices](../crates/core/tests/fixtures/synthetic-piercing-dark-cloud.csv) · [Synthetic calendar](../crates/core/tests/fixtures/synthetic-candle-pattern-sessions.csv)

## Harami and Harami Cross

MarketWeft checks two completed candles from consecutive intervals in one session. The first candle's body must cover at least half its high–low range. The second body must lie strictly inside the first body and cover at most half its width. A smaller candle with the opposite direction produces Harami. A candle that meets the existing Doji rule produces Harami Cross and is also listed as Doji. A falling first candle gives the bullish label and a rising first candle gives the bearish label. These fixed geometry rules use no moving average or trend filter. [TA-Lib Harami reference](https://ta-lib.org/functions/cdlharami.html) · [TA-Lib Harami Cross reference](https://ta-lib.org/functions/cdlharamicross.html)

Import the packaged `harami.csv` and `candle-pattern-sessions.csv` with a 60-second interval. On January 12, the bullish and bearish Harami appear at 14:02 and 14:04 UTC. A doji after the missing interval at 14:04 has no Harami Cross. The bullish cross appears at 14:08 UTC, and the bearish cross appears at 14:02:30 UTC at the January 13 early close. Rewind to hide the last match. Each Harami alert records both candles, including the exact signed OHLCV ticks and the second candle's observation time. [Synthetic prices](../crates/core/tests/fixtures/synthetic-harami.csv) · [Synthetic calendar](../crates/core/tests/fixtures/synthetic-candle-pattern-sessions.csv)

## Inside and outside bars

In **Candlestick patterns**, choose **Inside and outside bars** from **Pattern set**, then select **Scan observed candles**. An inside bar has a strictly lower high and strictly higher low than the preceding bar. An outside bar has a strictly higher high and strictly lower low. A tie at either boundary produces no range match. Both bars must belong to consecutive intervals of the same session. [Outside-bar range convention](https://www.tradingview.com/support/solutions/43000599887-outside-bar-strategy/)

The match becomes observable when the second candle closes. **Classic patterns** is the default set. Each saved range alert keeps the preceding and current candles, including both exact high-low pairs and their observation times. Export uses the source history's redistribution grant.

Import `inside-outside.csv` with `candle-pattern-sessions.csv` at a 60-second interval. The first inside and outside bars become observable at 14:02 and 14:03 UTC on January 12, 2026. The high tie and missing interval add no match. The last inside bar becomes observable at the January 13 early close, 14:02:30 UTC. Rewind one event to omit that match from the scan. [Synthetic prices](../crates/core/tests/fixtures/synthetic-inside-outside.csv) · [Synthetic calendar](../crates/core/tests/fixtures/synthetic-candle-pattern-sessions.csv)

## Long-shadow patterns

Choose **Long-shadow patterns** in **Pattern set**. The scanner checks a nonzero real body with one shadow at least twice the body and the opposite shadow no more than one-quarter of the body. It requires the preceding three closes in the same session to move strictly in one direction. A missing interval, a session boundary or a tied close breaks the trend context. These rules report the shape at the observed close as a potential reversal setup. [Long-shadow definitions](https://chartschool.stockcharts.com/table-of-contents/chart-analysis/candlestick-charts/introduction-to-candlesticks#long-shadow-reversals)

| Long shadow | Preceding closes fall | Preceding closes rise |
| --- | --- | --- |
| Lower | Hammer | Hanging Man |
| Upper | Inverted Hammer | Shooting Star |

Import `long-shadow-patterns.csv` and use `long-shadow-sessions.csv` with a 60-second interval. The first three sessions disclose the Hammer, Hanging Man and Inverted Hammer at 14:04 UTC. The June 12, 2025 Shooting Star appears exactly at the shortened 14:03:40 UTC close. Rewind before that close to recover the previous three matches.

A saved alert retains the exact current candle and all three chronologically ordered prior trend candles in `data.trend`. Each carries its opening and observed-close UTC times and integer OHLCV ticks. Discovery, saving and export use the existing source permissions. The TypeScript SDK runs the same rules with `replayCandlePatterns(calendar, interval, bars, cutoff, "long-shadow")`.

## Native and Python pattern scans

Build the local scanner with `cargo build --locked --release -p marketweft-core --bin marketweft-research`. The `candle-patterns` command accepts the family, nominal bar interval and exact inclusive UTC cutoff. Choose `classic`, `range` or `long-shadow`. The tab-delimited header ends with the calendar byte length. Follow it with a newline and the calendar and OHLCV files in that order.

```sh
calendar=crates/core/tests/fixtures/synthetic-long-shadow-sessions.csv
history=crates/core/tests/fixtures/synthetic-long-shadow-patterns.csv
calendar_bytes=$(wc -c < "$calendar" | tr -d '[:space:]')
{
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' \
    marketweft-candle-patterns 1 long-shadow 60 2025-06-12T14:03:40Z "$calendar_bytes"
  cat "$calendar" "$history"
} | target/release/marketweft-research candle-patterns
```

The response header gives the version and hit count. The `Q` row echoes the family, interval and cutoff in Unix seconds. Each `C` row gives the pattern, the match and first context indexes in the original zero-based input, the two opening times and the observed close in Unix seconds. A scan with no hits returns its query row and an empty result.

The installed Python SDK accepts the same CSV contents and returns typed hits. This example uses an initialized `ResearchEngine`.

```python
scan = engine.replay_candle_patterns(
    calendar_csv, history_csv, interval_seconds=60,
    known_at="2025-06-12T14:03:40Z", selection="long-shadow",
)
hit = scan.hits[-1]
assert (hit.kind, hit.context_start_index, hit.bar_index) == ("shooting-star", 12, 15)
```

At 14:03:39 UTC the scan has only the first three matches. The fourth includes the 14:00 UTC context start and the 14:03:00 UTC candle open. The native and Python interfaces use the same completed-session replay as the terminal and TypeScript SDK.

The same scan is available in the scoped REST, WebSocket and gRPC service and the read-only MCP process. Each page carries exact indexes and timestamps and the total match count. [Candlestick scan service](local-rest-research.md#candlestick-scans) · [Read-only MCP](local-mcp-research.md#candlestick-scans)

## Morning and Evening Stars

MarketWeft classifies three consecutive completed candles. The first real body must cover at least half its high–low range. The middle real body can be at most half the first body's width and must be separated from it by a strict price gap. The third real body must be wider than the middle, point in the opposite direction from the first, and close strictly past the first body's midpoint. A falling first candle with a gap below its body gives a Morning Star. A rising first candle with a gap above its body gives an Evening Star. A middle candle that meets the Doji rule selects the corresponding Doji Star. [Morning Star reference](https://ta-lib.org/functions/cdlmorningstar.html) · [Evening Star reference](https://ta-lib.org/functions/cdleveningstar.html)

Import `candle-stars.csv` and `candle-star-sessions.csv` with a 60-second interval. On January 12, the three matches become observable at 14:03, 14:07, and 14:14 UTC. A midpoint tie and a missing interval leave the counts unchanged. The Evening Doji Star becomes visible at the January 13 early close at 14:02:30 UTC. Rewind one event to hide it. Saved alerts include all three observed candles in order. [Synthetic prices](../crates/core/tests/fixtures/synthetic-candle-stars.csv) · [Synthetic calendar](../crates/core/tests/fixtures/synthetic-candle-star-sessions.csv)
