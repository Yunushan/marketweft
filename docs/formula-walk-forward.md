# Formula walk-forward validation

Open **Historical replay**, choose **Open bar backtest**, then load a synthetic or authorized bar history. Expand **Formula walk-forward validation** to enter candidate formulas or use **Add strategy packages** to bring in entry and exit formulas from saved packages. Give each candidate a unique strategy ID. The run uses the current bar backtest’s paper account settings, execution parameters and the execution source chosen in this panel. All candidates start each training window with the same cash and an empty portfolio.

Set an effective cutoff, a known cutoff and the number of observed bars per training and test window. The earlier cutoff bounds the visible bars. A fold appears once both windows are complete. The next fold advances by the test window size. Missing intervals consume no observed bars. Supply 2–16 candidates and 2–5,000 observed bars per window. A run can return up to 64 completed folds within the engine’s evaluation budget.

The engine applies the selected objective and freezes its choice at the training endpoint. The winner can use training history to warm its indicators, and begins the test with fresh cash, no positions and no pending orders. Signals become actionable after the close where they were evaluated. For recorded-trade execution, each window accepts only eligible prints visible through its own endpoint.

The result shows each candidate’s training equity, maximum drawdown, turnover, fees, accepted fills and unavailable conditions. Select a completed fold for the winner’s test score and paper receipts. **Download formula walk-forward** exports the inputs, all completed folds, test marks, receipts and condition evaluations in one CSV. Importing a malformed package or submitting invalid inputs preserves the accepted result and export.

## Training objective

**Highest ending equity** is the default. It ranks candidates by descending exact ending training equity and then by ascending strategy ID. **Lowest maximum drawdown** ranks by the smallest observed peak-to-trough decline in training equity, counting starting cash as an initial peak. It breaks ties by higher ending equity, then ascending strategy ID. A strategy that stays in cash has zero drawdown and can win.

The selected objective applies to completed training windows. The test still starts with fresh cash and an empty portfolio. The drawdown-ranked CSV includes `training_objective` on every row. An equity-ranked CSV uses the original columns. The report and CSV retain the objective of the accepted run while you edit the form.

The TypeScript SDK exposes `formulaWalk(instrument, calendar, bars, trades, interval, query)`. Pass `objective: 'lowest-drawdown'` or omit the objective to rank by ending equity. Supply an empty trade CSV string to use bar volume. Test and training amounts are exact `bigint` values in millionths. The Rust API adds `walk_forward_formulas_ranked`. Omit the explicit objective by calling `walk_forward_formulas`.

## Verify the bundled demo

Start the bar backtest demo, keep the two default candidates and leave the effective cutoff at 2025-04-03T14:11:00Z. With six training bars and two test bars, a known cutoff at 14:08 UTC shows zero completed folds. At 14:09 there is one fold. Rising ranks first with training equity 1,003.4 and finishes its test at 997.4, including 2.6 in fees and 60 in turnover. At 14:11 a second fold appears and the first training scores stay the same. Rewind to 14:09 to reproduce the first CSV byte for byte.

At the 14:09 cutoff, switch **Training objective** to **Lowest maximum drawdown** and rerun. Late ranks first with a drawdown of 2.2, ahead of Rising at 2.6. Set knowledge back to 14:08 for zero completed folds, then return to 14:09 to reproduce the drawdown-ranked CSV. Restore the highest-equity objective before the recorded-trade check.

Switch to **Recorded trades**, select **Use validation sample trades**, and rerun at 14:09. The first test has zero accepted fills. The included print that would fill the order is observed after the fold’s last bar.
