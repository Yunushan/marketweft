## What's new

- Compare two independently configured charts with a linked UTC crosshair. Save trend lines, horizontal levels and measurements with the workspace.
- Aggregate imported bars into custom minute, hour, day and week intervals. Use candles, line, area or Heikin Ashi and add RSI, MACD, ATR, Bollinger Bands or session VWAP.
- Replay two historical instruments on one observation clock, with independent session calendars and bar intervals.
- Save and rerun combined close, return, volume and sector filters. Browse annual, quarterly and trailing statements with their filing vintages.
- Filter imported economic releases by date, country and event. Inspect forecasts, actuals, prior values and revisions at the time they became known.

The [roadmap](https://github.com/Yunushan/marketweft/blob/v0.10.0/ROADMAP.md#tradingview-feature-comparison) records 13 of 20 verified research workflows. The [feature comparison](https://github.com/Yunushan/marketweft/blob/v0.10.0/docs/feature-options.md) tracks the broader options across 23 reference products.

## Download and run

Download `MarketWeft-browser-0.10.0.zip` and its `.sha256` checksum from **Assets**. Extract the ZIP and keep `dist/` beside the launcher. Run the following from that directory with Node.js 22.12 or newer, then open `http://127.0.0.1:4173/` in your browser.

```sh
node serve-terminal.mjs
```

If you are upgrading, export a workspace backup first and serve the new folder from the same origin. Close the existing MarketWeft tabs before opening the updated terminal.

## Verify the portable package

```sh
gh attestation verify MarketWeft-browser-0.10.0.zip \
  --repo Yunushan/marketweft \
  --signer-workflow Yunushan/marketweft/.github/workflows/verify.yml \
  --source-ref refs/tags/v0.10.0 \
  --deny-self-hosted-runners
```

Windows x64, macOS Intel and Apple Silicon, and Ubuntu amd64 installers will be attached when publisher signing and acceptance testing of the signed files are complete. [Platform support and signed-package acceptance](https://github.com/Yunushan/marketweft/blob/v0.10.0/docs/platforms.md#verify-publisher-signed-native-packages)
