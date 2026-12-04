# Cross-sectional paper replay

Open **Historical replay → Open universe replay** and load the membership and price reports. Expand **Cross-sectional paper replay** in Universe screen, then load an execution liquidity CSV. The **Start listing risk demo** workspace also offers **Use sample liquidity**.

Set the first decision in the replay form. The effective time in Universe replay is the last point on that UTC decision grid. The grid supports up to 512 decisions. The known time controls which decisions and observed executions appear. At each decision, the replay ranks members by return across the specified lookback using exact closes and information available at that decision. The decision table reports ranked and missing listings and the selected IDs. Each selected listing targets the same configured number of shares.

## Valuation-ranked paper replay

Select **Price to earnings**, **Price to sales** or **Price to book** in **Paper ranking signal**, then choose the annual or trailing basis. Supply the issuer-link, financial-filing and market-capitalization CSVs described in [Universe valuation screen](financial-statements.md#valuation-screen). Use the same stable listing IDs as the membership and price inputs.

Each decision sets **both** the effective and knowledge cutoffs to that decision's UTC second. A member needs a visible issuer link, the required positive denominator and an exact market capitalization observed by that second. The replay takes the lowest complete multiples first and uses stable listing IDs to order ties. The decision table counts members without a complete valuation separately. A selected member still needs a visible exact close to submit an order. The existing paper limits, fees, liquidity matching and optional corporate cash reports apply.

Open **Selected valuation evidence** to see the issuer, multiple, filing and capitalization sources. **Download paper replay** includes the ranking settings and source names, each selected capitalization and filing observation, and the decision and receipt rows. [Valuation walk-forward](cross-sectional-walk-forward.md#valuation-walk-forward) compares candidate metrics, reporting bases and listing counts. The successor delivery journal view is available for the price-return signal. Corporate cash, delisting and successor claims still appear in valuation replay when supplied.

### Verify valuation decisions and fills offline

Start the listing risk demo, expand **Cross-sectional paper replay**, and choose **Use sample valuation reports**. Use 2025-06-02T14:01:00Z as the first decision, 14:04 UTC as the effective cutoff and the default settings for shares and fees.

| Known time (UTC) | Expected result |
| --- | --- |
| 14:01:00 | A ranks first at 10×. B's capitalization arrives 30 seconds later. The account reserves cash for A, and the quote at 14:01:00 produces no fill. |
| 14:02:00 | B ranks first at 8×. A has no exact capitalization. B's exact close arrives at 14:07, so the decision submits no buy for B. |
| 14:03:01 | B still leads at 8×. A's revision is now observed and A ranks at 20×. The account holds four B shares after three fills, with cash of 669.3, fees of 2.7 and turnover of 1,208. |
| 14:07:00 | A was selected at 14:04 at 12×. The 14:01 capitalization revision and B's late 14:02 close leave the earlier decisions and orders intact. |

Rewind knowledge to 14:01:00 to reproduce the initial download. The sample reports are synthetic and may be redistributed under the repository's [0BSD license](../LICENSE).

## Orders and fills

Each decision cancels pending orders and submits orders for the difference between the target and current shares when an exact close is available. Sells are submitted first. A listing removed from the universe can still be sold while it is listed and the necessary prices are available. The shared long-only paper account applies cash reserves, share and committed cost limits, and per-share and per-order fees. A limit buffer raises buy limits and lowers sell limits from the decision close.

The execution liquidity header is:

```csv
universe,listing_id,price_at,observed_at,sequence,price,shares
```

Use the same universe as the membership and price reports. Each row supplies an effective price time, observation time, unique positive unsigned 64-bit sequence, positive price and whole available shares. Time fields use UTC. A fill can use a row only after its observation, with a price time strictly later than order submission and within the effective cutoff. Order limits and the participation cap apply to fills. Participation is rounded down to whole shares. At each decision time, visible liquidity is processed before the new orders are submitted.

Use prices and cash on a common currency and adjustment basis. Ending equity is cash plus the value of open positions at exact closes. An unavailable mark, including for a delisted holding, leaves ending equity unavailable. Cash, reserved cash, fees, executed principal and known position values are still reported. Enable [corporate cash in paper replay](paper-corporate-cash.md) to retire delisted holdings, value their claims and post dated payments.

## Verify the offline sample

Start the listing risk demo and load the sample liquidity. Keep the default 60-second grid and lookback, one ranked listing, four target shares, and starting cash of 1,000. Use 2025-06-02T14:01:00Z as the first decision and 2025-06-02T14:06:00Z as the effective cutoff.

- At knowledge 14:01 UTC the replay shows one decision and one submitted order. Cash is 1,000, with 484.9 reserved and no fills.
- At knowledge 14:06 UTC it shows six decisions and two fills. Turnover is 462, fees are 1.4, cash is 536.6, and ending equity is 1,069 at the exact mark of 133.1.
- Moving knowledge to 14:07 UTC reveals a late close while preserving the prior decisions and receipts. Returning to 14:01 UTC reproduces the earlier download.

**Download paper replay** exports the source labels, cutoffs, settings, rankings, open positions and paper receipts. Each receipt includes its ledger outcome and any source liquidity ID. The packaged browser build includes the three synthetic reports and works offline once the terminal cache is ready.

[Cross-sectional walk-forward](cross-sectional-walk-forward.md) ranks alternative lookbacks and listing counts with the accepted paper settings.

## Split-adjusted strategy replay

Choose **Split-adjusted price return** in **Cross-sectional paper replay**. Supply the listing-prefixed split CSV used by [Universe total-return ranking](universe-screen.md#gross-total-return-ranking), exact raw closes and raw execution liquidity. The ordinary seconds-based decision grid and price lookback still apply. Each decision compares exact split-adjusted returns using the reports visible at that decision. Orders use the raw decision close and can fill only on eligible later raw quotes.

An action posts at the later of its effective time and observation time. A revision or cancellation observed by activation supersedes earlier terms. Before processing liquidity at that same observation, the ledger cancels the pre-split working order, releases its reserves and rescales the held shares. The postings export gives separate report observation, effective and ledger posting times. A split report dated before the simulation window can affect ranking baselines across its effective time. The account starts flat at the first decision.

Strategy replay supports [ratio corrections](#strategy-split-ratio-corrections), [cancellations and effective-time changes](#strategy-split-cancellations-and-rescheduling), [backdated replacements](#strategy-backdated-split-replacements), [first-time late reports](#strategy-first-time-late-split-reports), and [delayed fills across splits](#strategy-delayed-fills-across-splits). An unsettled fractional claim leaves ending equity unavailable while cash, receipts, whole-share marks and cost remain visible. Use the session calendar for the [gross and reported-net strategy modes](#total-return-paper-strategies). Use a [cash-in-lieu report](#strategy-cash-in-lieu) to settle a fractional claim.

### Verify the split strategy demo

Open **Historical replay → Open universe replay → Start split strategy demo**. Expand **Cross-sectional paper replay** and choose **Use sample split reports and liquidity**. Keep the first decision at 14:01 UTC and set the effective cutoff to 14:04 UTC on June 2, 2025.

- At 14:01:30 the account holds three shares bought at 120. The earlier ratio has been revised, and the split has yet to post.
- At 14:02 the revised 2-for-1 split has posted. A still ranks first across the split. The old pending buy is canceled before the raw 62 quote, and the strategy submits a sell for two excess shares.
- At 14:03:01 the account holds four shares with 762.5 cash and 484 turnover. The canceled second split generated no posting.
- At 14:04 the 1-for-3 reverse split leaves one whole share and a one-third claim. Rewinding to 14:01:30 reproduces the original replay CSV.

## Total-return paper strategies

Choose **Gross total return** or **Reported-net total return** in **Paper ranking signal**. Supply recorded raw closes and liquidity, a [session calendar](historical-replay.md), a quote currency and a lookback in sessions. Optional split and dividend CSVs use the listing-prefixed [Universe total-return formats](universe-screen.md#gross-total-return-ranking). The first and last decision must be exact scheduled closes. Each scheduled close is a decision, including shortened sessions. The strategy's knowledge at each decision ends at that close.

The ranking links exact closes across the lookback and includes reported splits and eligible gross or net dividends. Reinvestment is part of the ranking index. The account holds simulated positions, executes orders at raw quotes and posts actual reported dividend terms for eligible shares. Both ranking modes apply the same cash accounting rules. Cash reported at a dividend ex-time that coincides with a split uses the post-split share count. For reported-net strategies or reports with a withholding column, a due payment with unknown withholding defers a new cash movement and leaves equity incomplete until a report resolves it. Any previously observed payment remains recorded until an updated amount can be reconciled. The gross input format supplies gross cash when there is no withholding column.

Use a calendar and raw data that agree on the side of each split. The linked window uses the final interval's price. When a posting falls exactly at a decision close, replay requires the source boundary to be resolved before using that close for both ranking and orders. Use a [cash-in-lieu report](#strategy-cash-in-lieu) to settle a split fraction. Other corporate distributions remain separate. The download includes the selected link evidence, source labels, cutoffs, orders and receipts. The dividend movements and split postings also have ledger exports.

### Verify the total-return strategy demo

Use **Start split strategy demo** and choose a total-return signal, then **Use sample total-return reports and liquidity**. Keep the first decision at 14:01 UTC, the effective cutoff at 14:04 UTC and the lookback at one session on June 2, 2025.

- At 14:02 the revised split has posted, the ranked listing is A and its position has six shares. The next raw fill sells two shares at 62.
- At 14:03 there is no scheduled decision. Cash is 762.5 while the dividend withholding is still unknown.
- At 14:03:15 the report supplies gross cash of 8 and withholding of 7 for the four entitled shares. Cash reaches 763.5.
- At 14:04 reported net selects A and gross selects B. Both accounts report the same cash. The reverse split leaves a fractional claim. Rewind the reported-net strategy to 14:03 to reproduce the earlier export.

## Strategy cash-in-lieu

In a split-adjusted price-return or total-return strategy, attach a **Cash-in-lieu reports CSV** alongside the split reports. Use the paper account currency for split-price replay or the strategy currency for total-return replay. The report joins by stable listing ID and split action ID. Legacy split files use `S-<effective UTC Unix second>` as the generated split ID.

```csv
listing_id,split_id,report_id,observed_at,action,pay_at,currency,amount_per_share
A,A-REVERSE,CIL-PAY,2025-06-02T14:04:05Z,pay,2025-06-02T14:04:00Z,USD,31
```

- A `pay` report supplies the amount per whole post-split share in its reported currency. Replay multiplies it by the entitled fraction and rounds once to six decimal places. Payment is eligible once the report is observed, its pay time is at or after the split and within the effective horizon, and the ledger has posted the split.
- Later versions supersede earlier reports by observation time. A repricing posts the difference and preserves realized basis. A later foreign-currency report, withdrawn report or postponed pay date reverses any previous payment and restores the fractional basis. Pending claims keep equity incomplete. A `withdraw` row leaves payment fields blank. Zero is an explicit settlement.
- The movement export records the source reports, report observation, payment and posting times, currencies, fraction, cash change and realized change.

Use the [total-return strategy demo](#verify-the-total-return-strategy-demo), choose **Use sample cash-in-lieu reports** and keep the effective cutoff at 14:04. At 14:04:04 the one-third claim is pending and cash is 763.5. At 14:04:05 a 31-per-share payment adds 10.333333. At 14:04:10 a revision adds 4.666667. At 14:04:20 a foreign-currency report reverses 15 and reopens the claim. At 14:04:40 a reported zero closes it and marked equity is 953.5. Rewind to 14:04:05 to reproduce the first movement download.

## Strategy split ratio corrections

Submit another revision with the same listing, action ID and effective time and a later observation. At that observation the ledger recomputes whole shares and the fractional basis from the original pre-split position. It cancels affected working orders, reverses any previous cash-in-lieu payment and reapplies the latest eligible terms to the corrected fraction. The movement CSV includes the original fraction on the reversal and the corrected fraction on the new payment. The paper receipt CSV identifies the correction as `correct-split`. Past rankings and fill receipts are preserved.

When the position has traded since the split, replay [revalues the remaining basis through the accepted fills](#strategy-split-revisions-after-fills) and [recalculates later split postings](#strategy-revisions-across-later-splits). Cash delisting and successor claims follow the [delisting cash](#strategy-delisting-cash-after-split-corrections) and [successor delivery](#strategy-successor-deliveries-after-split-revisions) rules.

In the reported-net demo with cash-in-lieu reports, upload [the split corrections CSV](../crates/core/tests/fixtures/synthetic-cross-section-return-split-corrections.csv) as **Paper split reports CSV**. The portable archive includes it as `cross-section-return-split-corrections.csv`. Keep the effective cutoff at 14:04 UTC on June 2, 2025.

- At knowledge 14:04:07, one whole share and the paid one-third claim leave cash at 773.833333.
- At 14:04:08, the 2-for-3 correction leaves two whole shares and a two-thirds claim. The movement CSV records a reversal of 10.333333 and a new payment of 20.666667. Cash becomes 784.166667.
- At 14:04:12, the 1-for-2 correction leaves two whole shares and no fractional claim. It reverses the 30 paid after the rate revision at 14:04:10. Cash returns to 763.5. Rewind before 14:04:08 to reproduce the earlier movement CSV.

## Strategy split cancellations and rescheduling

Use a new revision with the same listing and split action ID. A `cancel` row withdraws its posting at observation. A `split` row with a changed effective time withdraws the old posting at observation and posts the replacement at the later of the new effective time and the revision's observation. A later `split` report can also reinstate a canceled action. The replacement still needs to fall within the effective cutoff.

A `withdraw-split` receipt restores the pre-split shares and basis, releases affected working orders and reverses any cash-in-lieu payment. If the revised split creates a fraction, it stays pending until an eligible payment report has a pay time at or after the new effective time. Reversals remain in the cash-in-lieu export after the old posting disappears from the active split ledger.

An accepted fill may be carried through a withdrawal under the [rules for split revisions after fills](#strategy-split-revisions-after-fills). An already-effective revision to the date uses a [backdated replacement](#strategy-backdated-split-replacements). A later withdrawal preserves checks for an earlier split that fell exactly on a scheduled decision close.

Upload the [split revisions](../crates/core/tests/fixtures/synthetic-cross-section-return-split-withdrawals.csv) and [cash-in-lieu reports](../crates/core/tests/fixtures/synthetic-cross-section-split-rescheduled-settlements.csv) in the reported-net demo. Both files are in the portable archive. Keep the effective cutoff at 14:04 UTC on June 2, 2025. At knowledge 14:04:07 the original split and 10.333333 payment are visible. At 14:04:08 the revision restores four shares and cash of 763.5. Advancing knowledge without changing the effective cutoff leaves the rescheduled split outside the replay. Rewind to 14:04:07 to reproduce the earlier export.

To see the rescheduled split, append a session from 14:04:30 to 14:05 with exact 14:05 closes of 190 for A and 102 for B, then set the effective cutoff to 14:05. At knowledge 14:04:25 the split posts and the one-third claim is pending. A newly observed report pays 15 at 14:04:30. Cancellation at 14:04:35 reverses that payment. Reinstatement at 14:04:40 posts it again.

## Strategy split revisions after fills

A ratio correction or withdrawal can apply after the account has traded the listing. Replay keeps each accepted fill's quantity, price, fee, cash and original receipt. It rebuilds the position from the original pre-split shares and basis, applies the revised split terms, and carries forward accepted buys and sales in their recorded units. Sales use the same average-cost allocation as ordinary fills. The correction or withdrawal receipt records the realized adjustment at observation.

Replay also recomputes affected dividend entitlements. A previously recorded payment keeps its receipt. Any additional or reversed net cash appears as a new posting at the split revision's observation time, with the original dividend report and gross and withholding movements in the dividend journal. A cash-in-lieu reversal separately reports the fractional basis and cash attributable to that payment.

If the revised position cannot cover an accepted sale, replay identifies the conflict at observation. See [delisting cash after split corrections](#strategy-delisting-cash-after-split-corrections) for the treatment of retired holdings. Prior cutoff results remain reproducible.

In the reported-net demo, upload the [split revision fixture](../crates/core/tests/fixtures/synthetic-cross-section-return-split-fill-reconciliation.csv) as **Paper split reports CSV**. Keep the effective cutoff at 14:04 UTC on June 2, 2025. The portable archive includes the fixture as `cross-section-return-split-fill-reconciliation.csv`.

- At knowledge 14:03:29, the sale of two shares is recorded, four shares remain with 240.533334 of basis, and cash is 763.5.
- At 14:03:30, the 3-for-1 correction leaves seven shares with 280.622223 of basis. The correction records 40.088889 in adjusted realized gain and the dividend journal adds 0.75, bringing cash to 764.25.
- At 14:03:35, a second ratio correction leaves ten shares and brings cash to 765. At 14:03:40, the cancellation leaves one share with 120.266667 of basis, and reverses 2.25 in dividend cash. Rewind to 14:03:29 to reproduce the original replay CSV.

## Strategy revisions across later splits

When a correction or cancellation affects an earlier split, the ledger rebuilds later active splits for the listing in order through the accepted fills. Each later split uses its own reported ratio and the revised whole shares that reached its effective time. The split-posting CSV records the later action's original report time and the amendment's new posting time. Multiple affected rows can share one amendment receipt.

A paid fractional claim is reversed and recalculated when its fraction or basis changes. The cash-in-lieu CSV identifies each affected split even when one receipt reverses multiple payments. Terms that still apply can settle the new claim at the amendment's observation. Unchanged downstream settlements keep their existing receipts. Dividend adjustments and retained fill receipts follow the same rules as [revisions after fills](#strategy-split-revisions-after-fills).

In the reported-net demo, load the [split-chain fixture](../crates/core/tests/fixtures/synthetic-cross-section-return-split-chain-reconciliation.csv) as **Paper split reports CSV** and the [rescheduled settlements fixture](../crates/core/tests/fixtures/synthetic-cross-section-split-rescheduled-settlements.csv) as **Cash-in-lieu reports CSV**. Both are in the portable archive. Keep the effective cutoff at 14:04 UTC on June 2, 2025.

- At knowledge 14:04:07, four shares enter the reverse split. The one-third claim has basis of 60.133333 and has paid 10.333333.
- At 14:04:08, the earlier ratio is corrected. Seven shares enter the reverse split, leaving two whole shares and the same one-third claim with basis of 40.088889. Replay reverses and reapplies the 10.333333 payment and adds 0.75 in dividend cash.
- At 14:04:12, cancellation of the earlier split leaves one share entering the reverse split and a fully fractional position. Cash is 773.083333 after the fractional settlement and dividend adjustment. Rewind to 14:04:07 to reproduce the original cash-in-lieu CSV.

Historical sales must fit within the recalculated whole-share holdings. The [delisting cash workflow](#strategy-delisting-cash-after-split-corrections) supports amendments to a split that took effect while the holding was active.

## Strategy backdated split replacements

When a report moves a split to an already-effective time within the replay horizon, strategy replay uses one `move-split` receipt at observation. It replaces the prior split, carries accepted fills through the new boundary, and recalculates later splits, basis, cash in lieu and dividend entitlements. A previously withdrawn split can also be reinstated at an already-effective time. An amendment to a date still in the future withdraws the old split and waits for the replacement to take effect.

The rebuilt ledger applies the split before fills at its new effective time. Execution quantities, prices, fees, cash movements and original receipts are preserved. An accepted fill priced before the boundary enters the rebuilt holdings before the split even when it was observed later. The ledger also rejects revised holdings that cannot cover a historical sale. Cash delisting claims follow the [retired holdings and delisting settlement rules](#strategy-delisting-cash-after-split-corrections).

In the reported-net demo, upload the [backdated split CSV](../crates/core/tests/fixtures/synthetic-cross-section-return-backdated-split.csv) as **Paper split reports CSV** and set the effective cutoff to 14:04 UTC on June 2, 2025. The portable archive contains the same CSV.

- At knowledge 14:03:29 the two-share sale is recorded after the 14:01:59 split. Four shares remain and cash is 763.5.
- At 14:03:30 the replacement moves the split to 14:02:15, after that sale. Three shares remain with 120.266667 of basis. The dividend cash adjustment is −0.25 and cash is 763.25.
- At 14:04 the later reverse split leaves one whole share, worth 190 at the recorded close. Marked equity is 953.25. Rewind to 14:03:29 to reproduce the pre-revision CSV.

## Strategy first-time late split reports

When replay first learns about an already-effective split, it can insert the split ahead of accepted fills, booked dividends, and later active splits within the effective horizon. A `late-split` receipt records the restatement at the report's observation time. Earlier ranking decisions and execution receipts retain their original amounts. A late split with no dependent entries can post as an ordinary `split` receipt.

The ledger applies the split before fills at its effective time, then revises cost basis, dividend entitlements and cash in lieu at the observation cutoff. Any historical sale must fit within the recomputed whole shares. Cash delisting claims follow the [retired holdings and delisting settlement rules](#strategy-delisting-cash-after-split-corrections).

In the reported-net demo, upload the [first-time late split fixture](../crates/core/tests/fixtures/synthetic-cross-section-return-late-split.csv) and the [settlement fixture](../crates/core/tests/fixtures/synthetic-cross-section-split-rescheduled-settlements.csv). Keep the effective cutoff at 14:04 UTC on June 2, 2025.

- At knowledge 14:04:07, the earlier 3-for-1 split is still unknown. The accepted buys and sale leave two shares entering the reverse split, which produces a paid two-thirds claim. Cash is 721.566667.
- At 14:04:08, the 3-for-1 split is observed with an effective time of 14:01:59. Eight shares now enter the reverse split. The two-thirds claim's basis changes from 211.45 to 84.58, and replay reverses and reapplies the 20.666667 payment. An additional 1.5 of dividend cash brings cash to 723.066667, with two whole shares worth 380.
- At 14:04:12, cancellation restores the original cash and fractional position. Rewind to 14:04:07 to reproduce the original cash-in-lieu CSV.

## Strategy delayed fills across splits

An accepted fill has an execution price time and an observation time. Replay accepts and exposes fills at observation. When a late or revised split restates an affected listing, the ledger rebuilds its holdings from accepted fills available at that cutoff. It orders these fills by execution price time, uses acceptance order to break ties, and applies a split before fills priced exactly at its effective time.

Accepted fills keep their original timestamps, shares, prices, fees and receipts. Revised basis, dividend entitlements and cash-in-lieu adjustments become visible at the split report's observation time. The same reconstruction covers dividends whose ex-date fell after a delayed fill's execution but before its observation. If the rebuilt position cannot cover a recorded sale, the amendment still requires reconciliation.

In the reported-net demo, keep the split and settlement fixtures from the previous section and upload the [delayed execution fixture](../crates/core/tests/fixtures/synthetic-cross-section-split-delayed-liquidity.csv) as **Execution liquidity CSV**. The portable archive contains this fixture. Keep the effective cutoff at 14:04 UTC on June 2, 2025.

- At knowledge 14:04:07, the fill priced at 14:01:50 and observed at 14:02 has been accepted. The earlier split is still unknown. There are no whole shares left and cash is 721.566667.
- At 14:04:08, the 3-for-1 split effective at 14:01:59 is observed. Four shares enter that split and ten shares reach the later reverse split. Replay keeps three whole shares with basis of 317.175001 and replaces the 20.666667 cash-in-lieu payment with 10.333333. A dividend adjustment of 2 brings cash to 713.233333 and marked equity to 1283.233333.
- At 14:04:12, the late split is canceled and cash returns to 721.566667. Rewind to 14:04:07 to reproduce the earlier replay and cash-in-lieu CSV.

## Strategy delisting cash after split corrections

Gross and reported-net total-return strategies accept the existing [cash delisting terms](paper-corporate-cash.md) format through **Strategy delisting terms CSV**. Universe membership supplies the delisting and cancellation observations. The terms supply per-share cash, currency and pay time. These terms affect paper holdings and cash, while ranking still uses the session return inputs available at each decision.

When an earlier split is reported, corrected or withdrawn, replay recomputes the retired share quantity and cost basis from accepted fills. A paid cash claim posts the difference at the split report's observation. An unpaid claim updates its receivable and pays only when the terms are visible and the pay time is reached. Foreign-currency movements retain their original currency. When a delisting is canceled, replay reverses proceeds and reopens the recalculated whole shares and cost. The original execution, retirement and cash receipts remain available in the replay. The effective time of a rebuilt split must fall in an active holding interval.

To reproduce the example, load the portable archive's **cross-section-membership.csv** and **cross-section-split-prices.csv** in Universe Replay. In reported-net strategy replay, upload **cross-section-split-delayed-liquidity.csv**, **cross-section-return-calendar.csv**, **cross-section-return-dividends.csv**, **cross-section-return-delisting-splits.csv** and **cross-section-return-delisting-terms.csv**. Set the first decision to 14:01 UTC and the effective cutoff to 14:04 UTC on June 2, 2025.

- At knowledge 14:06:29, two retired shares have already paid 250 USD under the observed terms.
- At 14:06:30, the late split raises the retired quantity to ten, and replay posts an additional 1000 USD. The linked dividend adjustment adds 2 USD.
- At 14:07, the observed per-share change from 125 to 130 adds 50 USD. At 14:08, the delisting is canceled. Replay reverses 1300 USD and restores ten whole shares with 352.416667 of basis.
- At 14:09, the split withdrawal restores two active shares with 211.45 of basis. Rewind to 14:06:29 to reproduce the original corporate cash export.

## Strategy successor deliveries after split revisions

Gross and reported-net strategies accept [successor share terms](paper-corporate-cash.md) through **Strategy successor share terms CSV**. Keep the ordinary delisting, cash terms and price inputs for the rest of the account. Successor claims carry their own observed terms and exact rational quantities. Their marked value contributes to ending equity when the successor has a visible close. The account tracks successor claims separately from positions opened by fills.

The **Strategy successor delivery journal** records deliveries once the reported schedule and observation allow them. It preserves each original posting and adds a signed difference when a split revision changes the pre-delisting holding. Each entry identifies the holding's effective time, when that quantity became known and the receipt that supplies the evidence. If terms are revised or canceled later, replay applies the difference at that observation. The same rule applies when a delisting is canceled. Earlier cutoffs reproduce the original delivery and its receipt.

Use the preceding delisting example and also upload **cross-section-return-successors.csv** from the portable archive. Keep the effective cutoff at 14:04 UTC on June 2, 2025.

- At knowledge 14:05:29 the successor terms are still unknown. At 14:05:30 they become visible. The original two-share holding delivers 2/3 successor shares, marked at 68 USD.
- At 14:06:30 the late split makes the pre-delisting holding ten shares. A new journal entry adds 8/3 successor shares, bringing the delivered balance to 10/3 and its marked value to 340 USD.
- At 14:07 the terms change to one successor share for every two old shares. The journal adds 5/3, leaving a balance of five. At 14:08 the delisting cancellation reverses all five shares and restores the original listing's revised position.
- Rewind to 14:06:29 to reproduce the CSV containing the original 2/3 delivery.

## Strategy capital returns after split revisions

Split-adjusted price, gross total-return and reported-net total-return strategies accept the [paper capital-return terms](paper-corporate-cash.md#paper-capital-returns) format through **Strategy capital returns CSV**. These terms supply gross distributions for the paper account. Gross strategies can also use the reports for [ranking](#strategy-gross-capital-return-rankings). Acquisition basis follows the existing fill and split rules.

The claim uses the holding immediately before the ex-time, in post-split units if a split takes effect in the same second. A fill priced at that boundary follows the entitlement calculation. The claim and payment use the same quantity and the claim links to the holding receipt. A late split that changes an already paid claim preserves the original cash receipt and posts the difference at the split report's observation. A same-currency receivable contributes to equity until payment. Currency revisions record the reversal and the replacement separately, and foreign movements retain their currency without increasing available account cash.

Use the preceding delisting example and upload **cross-section-return-capital-returns.csv** from the portable archive. Keep the effective cutoff at 14:04 UTC on June 2, 2025.

- At knowledge 14:03:59, three shares are entitled to a 7.5 USD receivable. At 14:04 replay credits that payment.
- At 14:06:30 the late split makes twelve shares eligible at the ex-time. The claim becomes 30 USD, and a separate receipt credits the additional 22.5 USD.
- At 14:07 a revision changes the currency and per-share amount. Replay reverses 30 USD and records a 36.000012 EUR movement. At 14:07:30 the zero revision reverses the EUR movement.
- Rewind to 14:06:29 to reproduce the original capital-return CSV. The split-adjusted price strategy uses the same entitlement and payment rules.

## Strategy gross capital-return rankings

Select **Gross total return**, supply **Strategy capital returns CSV**, and check **Include capital returns in gross rankings** to use the [gross rank signal](universe-screen.md#gross-ranking-history-with-capital-returns). The ledger uses the same file for dated capital-return claims and payments. Signal reinvestment occurs at the applicable close, while paper cash posts under the payment and observation cutoffs.

Use the gross ranking history fixtures and **gross-capital-ranks-liquidity.csv**. Start at the 14:02 UTC close with a two-session lookback. The first decision still picks A with B unranked. Including capital returns makes A the 14:03 selection, and replay fills four shares from the later raw liquidity. The strategy export records the ranking source and the capital-return observation for that decision.
