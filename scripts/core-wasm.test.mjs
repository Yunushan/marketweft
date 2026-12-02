import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import { instantiateMarketCore } from '../apps/terminal/src/market-core.ts';
import { parseFormulaStrategy, serializeFormulaStrategy } from '../apps/terminal/src/formula-strategy.ts';

const [wasm, csv] = await Promise.all([
  readFile(new URL('../apps/terminal/public/marketweft_core.wasm', import.meta.url)),
  readFile(new URL('../crates/core/tests/fixtures/reference.csv', import.meta.url), 'utf8'),
]);
const core = await instantiateMarketCore(Uint8Array.from(wasm).buffer);

test('long-shadow patterns keep the observed signed trend and shortened close cutoff', async () => {
  const [source, calendar] = await Promise.all(['patterns', 'sessions'].map(kind =>
    readFile(new URL('../crates/core/tests/fixtures/synthetic-long-shadow-' + kind + '.csv', import.meta.url), 'utf8')));
  const bars = core.parseCsv(source);
  const utc = at => Date.parse(at) / 1000;
  const scan = at => core.replayCandlePatterns(calendar, 60, bars, utc(at), 'long-shadow');
  const early = scan('2025-06-12T14:03:39Z');
  assert.deepEqual(early.map(hit => [hit.kind, hit.barIndex]), [
    ['hammer', 3], ['hanging-man', 7], ['inverted-hammer', 11],
  ]);
  const close = '2025-06-12T14:03:40Z';
  const late = scan(close);
  assert.deepEqual(late.at(-1), { kind: 'shooting-star', barIndex: 15, observedAt: utc(close) });
  assert.deepEqual(scan('2025-06-15T14:04:00Z'), late);
  assert.deepEqual(scan('2025-06-12T14:03:39Z'), early);
  assert.ok(core.replayCandlePatterns(calendar, 60, bars, utc(close)).every(hit => hit.kind !== 'shooting-star'));
});

test('Normal Q–Q uses signed ranks and exact cutoff evidence', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const early = core.observedNormalQq(bars.slice(0, 5));
  const late = core.observedNormalQq(bars);
  assert.deepEqual([early.points.length, early.unavailable, early.unchanged], [4, 0, 1]);
  assert.deepEqual([late.points.length, late.unavailable, late.unchanged], [8, 2, 1]);
  assert.deepEqual(early.points.map(point => point.quantile), [-998149, -291191, 291191, 998149]);
  assert.deepEqual(late.points[0], {
    quantile: -1385198, percent: -3921569n, priorAt: bars[6].time, priorClose: 102000000n,
    at: bars[7].time, close: 98000000n,
  });
  assert.deepEqual(core.observedNormalQq(bars.slice(0, 5)), early);
});

test('cumulative return steps retain exact ties and UTC rewind', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8')
  const bars = core.parseCsv(source)
  const early = core.observedReturnEcdf(bars.slice(0, 5))
  const late = core.observedReturnEcdf(bars)
  assert.deepEqual([early.pairs, early.unavailable, early.unchanged], [4, 0, 1])
  assert.deepEqual([late.pairs, late.unavailable, late.unchanged], [8, 2, 1])
  assert.deepEqual(late.steps[0], {
    change: -4000000n, priorClose: 102000000n, percent: -3921569n,
    count: 1, cumulative: 1, firstAt: bars[7].time, lastAt: bars[7].time,
  })
  assert.equal(late.steps.at(-1).cumulative, 8)
  assert.deepEqual(core.observedReturnEcdf(bars.slice(0, 5)), early)
  const tied = core.observedReturnEcdf([
    { time: 1, close: 100 }, { time: 2, close: 110 }, { time: 3, close: 121 },
  ])
  assert.deepEqual(tied.steps.map(step => [step.count, step.cumulative, step.percent]), [[2, 2, 10000000n]])
});

test('return lag points keep exact earlier and later closes through rewind', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8')
  const bars = core.parseCsv(source)
  const early = core.observedReturnLag(1, bars.slice(0, 5))
  const late = core.observedReturnLag(1, bars)
  assert.deepEqual([early.points.length, early.unavailable], [3, 0])
  assert.deepEqual([late.points.length, late.unavailable], [6, 3])
  assert.deepEqual(late.points[3], {
    earlier: { percent: -3921569n, priorAt: bars[6].time, priorClose: 102000000n, at: bars[7].time, close: 98000000n },
    later: { percent: 2040816n, priorAt: bars[7].time, priorClose: 98000000n, at: bars[8].time, close: 100000000n },
  })
  assert.deepEqual(core.observedReturnLag(1, bars.slice(0, 5)), early)
  const lagTwo = core.observedReturnLag(2, bars)
  assert.deepEqual([lagTwo.points.length, lagTwo.unavailable], [4, 4])
  assert.throws(() => core.observedReturnLag(0, bars), /lag from 1 to 32/)
});

test('lag correlations retain the signed coefficient and exact later close bounds', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8')
  const bars = core.parseCsv(source)
  const early = core.observedReturnLagCorrelation(4, bars.slice(0, 5))
  const late = core.observedReturnLagCorrelation(4, bars)
  const tuple = row => [row.pairs, row.unavailable, row.coefficient]
  assert.deepEqual(early.map(tuple), [[3, 0, 860165], [2, 0, -1000000], [1, 0, null], [0, 0, null]])
  assert.deepEqual(late.map(tuple), [[6, 3, -673486], [4, 4, 101298], [2, 5, 1000000], [0, 6, null]])
  assert.deepEqual([late[0].firstAt, late[0].lastAt], [bars[2].time, bars[10].time])
  assert.deepEqual([late[3].firstAt, late[3].lastAt], [null, null])
  assert.deepEqual(core.observedReturnLagCorrelation(4, bars.slice(0, 5)), early)
  assert.throws(() => core.observedReturnLagCorrelation(33, bars), /maximum lag from 1 to 32/)
});

test('drawdown episodes retain exact peak, trough, status and cutoff rewind', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-drawdown-episodes.csv', import.meta.url), 'utf8')
  const bars = core.parseCsv(source)
  const early = core.observedDrawdownEpisodes(bars.slice(0, 5))
  const late = core.observedDrawdownEpisodes(bars.slice(0, 13))
  assert.deepEqual(early.episodes[0], {
    status: 'open', durationSeconds: 240, depth: -8000000n,
    peak: { at: bars[1].time, ticks: 100000000n },
    trough: { at: bars[3].time, ticks: 92000000n }, end: { at: bars[4].time, ticks: 92000000n },
  })
  assert.equal(late.unavailable, 1)
  assert.deepEqual(late.episodes.map(row => [row.status, row.depth]), [
    ['recovered', -8000000n], ['interrupted', -100000000n],
    ['recovered', -4761905n], ['open', -7619048n],
  ])
  assert.equal(late.episodes[1].end.at, bars[7].time)
  const filled = core.observedDrawdownEpisodes(bars)
  assert.equal(filled.episodes[3].end.ticks, 106000000n)
  assert.equal(filled.episodes[3].status, 'recovered')
  assert.deepEqual(core.observedDrawdownEpisodes(bars.slice(0, 5)), early)
});

test('monthly seasonality admits completed months at their exact UTC boundaries', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-monthly-seasonality.csv', import.meta.url), 'utf8')
  const bars = core.parseCsv(source)
  const read = at => core.monthlySeasonality(bars, 2023, 2026, Date.parse(at) / 1000)
  const early = read('2025-02-01T00:00:00Z')
  const late = read('2026-01-31T23:59:59Z')
  assert.deepEqual(early[0], {
    month: 1, observed: 3, unavailable: 0, pending: 1, firstYear: 2023, lastYear: 2025,
    distribution: { minimum: -10000000n, lowerQuartile: 0n, median: 10000000n, upperQuartile: 15000000n, maximum: 20000000n },
  })
  assert.deepEqual(read('2026-01-31T23:59:58Z')[0], early[0])
  assert.deepEqual(late[0].distribution, {
    minimum: -10000000n, lowerQuartile: -2500000n, median: 5000000n, upperQuartile: 12500000n, maximum: 20000000n,
  })
  const february = read('2026-03-01T00:00:00Z')[1]
  assert.deepEqual([february.observed, february.unavailable, february.pending], [3, 1, 0])
  assert.deepEqual(read('2025-02-01T00:00:00Z'), early)
});

test('annual paths align completed UTC months to each exact prior December', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-monthly-seasonality.csv', import.meta.url), 'utf8')
  const bars = core.parseCsv(source)
  const read = at => core.annualReturnPaths(bars, 2023, 2026, Date.parse(at) / 1000)
  const earlier = read('2025-02-28T23:59:58Z')
  assert.deepEqual(earlier[1], {
    year: 2023, month: 2, window: 'complete', percent: 21000000n,
    baseline: { at: bars[0].time, ticks: 100000000n },
    current: { at: bars[2].time, ticks: 121000000n },
  })
  assert.deepEqual([earlier[13].window, earlier[13].percent], ['complete', null])
  assert.deepEqual([earlier[25].window, earlier[25].percent], ['month-to-date', null])
  const closed = read('2025-02-28T23:59:59Z')
  assert.deepEqual([closed[25].window, closed[25].percent], ['complete', -10000000n])
  assert.equal(closed[36].baseline, null)
  const late = read('2026-03-01T00:00:00Z')
  assert.deepEqual([late[36].percent, late[37].percent], [0n, 5000000n])
  assert.deepEqual(read('2025-02-28T23:59:58Z'), earlier)
});

test('return distribution uses exact signed ratios and reconciles availability before and after rewind', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const early = core.observedReturnDistribution(100, bars.slice(0, 5));
  assert.deepEqual([early.pairs, early.unavailable, early.unchanged], [4, 0, 1]);
  assert.deepEqual(early.bins.map(row => [row.lower, row.upper, row.count]), [
    [-1000000n, 0n, 1], [0n, 1000000n, 1], [1000000n, 2000000n, 2],
  ]);
  const late = core.observedReturnDistribution(100, bars);
  assert.deepEqual([late.pairs, late.unavailable, late.unchanged], [8, 2, 1]);
  assert.deepEqual(late.bins.map(row => [row.lower, row.count]), [
    [-4000000n, 1], [-1000000n, 2], [0n, 2], [1000000n, 2], [2000000n, 1],
  ]);
  assert.equal(late.bins[0].firstAt, bars[7].time);
  assert.deepEqual(core.observedReturnDistribution(100, bars.slice(0, 5)), early);
  const wide = core.observedReturnDistribution(1, [
    { time: 1, close: 2000000000 }, { time: 2, close: 1999999999.999999 }, { time: 3, close: null },
    { time: 4, close: 0.000001 }, { time: 5, close: 2000000000 },
  ]);
  assert.equal(wide.bins[0].lower, -10000n);
  assert.equal(wide.bins[1].lower, 199999999999999900000000n);
  assert.equal(wide.unavailable, 2);
  assert.throws(() => core.observedReturnDistribution(100, [{ ...bars[0], time: 1.5 }]));
});

test('Ulcer Index preserves rolling peak evidence, the warm-up, and genuine zero', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-ulcer-index.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const expected = [null, null, null, null, 13209300n, null, null, null, null, null,
    32274861n, 32274861n, 14433757n, 0n, 0n];
  assert.deepEqual(core.ulcerIndex(3, bars), expected);
  assert.deepEqual(core.ulcerIndex(3, bars.slice(0, 11)), expected.slice(0, 11));
  assert.deepEqual(core.ulcerIndex(2, bars).slice(5, 10), [null, null, null, 0n, 35355339n]);
  assert.throws(() => core.ulcerIndex(0, bars));
});

test('Raff regression fits exact closes and uses the furthest high or low inside the anchors', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-raff-regression.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const fit = core.raffRegressionChannel(bars[0].time, bars[4].time, bars);
  assert.deepEqual(fit, { observations: 5, startTicks: 2000000n, endTicks: 10000000n, residualTicks: 13000000n });
  assert.deepEqual(core.raffRegressionChannel(bars[0].time, bars[4].time, bars.slice(0, 5)), fit);
  assert.equal(core.raffRegressionChannel(bars[0].time, bars[2].time, bars).residualTicks, 8000000n);
  assert.equal(core.raffRegressionChannel(bars[0].time, bars[4].time, bars.slice(0, 4)), null);
});

test('quadratic regression keeps every fitted sample and requires both source anchors', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-quadratic-regression.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const run = (end, rows = bars) => core.quadraticRegressionChannel(bars[0].time, bars[end].time, rows);
  assert.deepEqual(run(4), { observations: 5, startTicks: -1000000n, endTicks: -1000000n, minimumTicks: -5000000n,
    residualTicks: 0n, fittedTicks: [-1000000n, -4000000n, -5000000n, -4000000n, -1000000n] });
  const late = run(6);
  assert.deepEqual(late, { observations: 7, startTicks: 71429n, endTicks: 17857143n, minimumTicks: -6285714n,
    residualTicks: 3214286n, fittedTicks: [71429n, -4642857n, -6285714n, -4857143n, -357143n, 7214286n, 17857143n] });
  assert.deepEqual(run(6, bars.slice(0, 7)), late);
  assert.equal(run(6, bars.slice(0, 6)), null);
  assert.throws(() => run(1), /at least three observed closes/);
});

test('Theil–Sen regression keeps exact signed endpoints and median close residuals', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-theil-sen-regression.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const fit = core.theilSenRegression(bars[0].time, bars[6].time, bars);
  assert.deepEqual(fit, { observations: 7, startTicks: -5000000n, endTicks: 9400000n, residualTicks: 600000n });
  assert.deepEqual(core.theilSenRegression(bars[0].time, bars[6].time, bars.slice(0, 7)), fit);
  assert.deepEqual(core.theilSenRegression(bars[0].time, bars[4].time, bars), {
    observations: 5, startTicks: -4500000n, endTicks: 4000000n, residualTicks: 500000n,
  });
  assert.equal(core.theilSenRegression(bars[0].time, bars[6].time, bars.slice(0, 6)), null);
  const tooLong = Array.from({ length: 513 }, (_, index) => ({ ...bars[0], time: bars[0].time + index }));
  assert.throws(() => core.theilSenRegression(tooLong[0].time, tooLong[512].time, tooLong), /512 observed closes/);
});

test('mean error band uses exact variable widths and both source anchors', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const run = (end, visible = bars) => core.regressionMeanErrorBand(bars[0].time, bars[end].time, visible);
  assert.equal(run(7, bars.slice(0, 7)), null);
  assert.throws(() => run(1), /at least three observed closes/);
  assert.deepEqual(run(2).standardErrorTicks, [0n, 0n, 0n]);
  const band = run(7);
  assert.deepEqual(band.fittedTicks, [-4583333n, -3595238n, -2607143n, -1619048n, -630952n, 357143n, 1345238n, 2333333n]);
  assert.deepEqual(band.standardErrorTicks, [1487659n, 1205961n, 973901n, 833999n, 833999n, 973901n, 1205961n, 1487659n]);
  assert.deepEqual(run(5, bars.slice(0, 6)), run(5));
});

test('forecast oscillator preserves exact one-step percent errors and signed replay prefixes', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const result = core.rollingForecastOscillator(3, bars);
  assert.deepEqual(result, [null, null, null, -200000000n, 93333333n, -400000000n, 216666667n, -13333333n]);
  assert.deepEqual(core.rollingForecastOscillator(3, bars.slice(0, 6)), result.slice(0, 6));
  assert.throws(() => core.rollingForecastOscillator(1, bars));
});

test('prediction error includes the residual variance on both sides of the fitted line', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const run = (end, visible = bars) => core.regressionPredictionErrorBand(bars[0].time, bars[end].time, visible);
  assert.equal(run(7, bars.slice(0, 7)), null);
  assert.deepEqual(run(2).standardErrorTicks, [0n, 0n, 0n]);
  const band = run(7);
  assert.deepEqual(band.fittedTicks, core.regressionMeanErrorBand(bars[0].time, bars[7].time, bars).fittedTicks);
  assert.deepEqual(band.standardErrorTicks, [2743107n, 2601125n, 2501998n, 2450931n, 2450931n, 2501998n, 2601125n, 2743107n]);
});

test('Mann–Kendall trend preserves tied variance, signed scores and exact observed prefixes', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const run = bars => core.rollingMannKendallTrend(3, bars);
  const expected = [null, null, null, 1224745n, -522233n, 0n, 1566699n, 1566699n];
  assert.deepEqual(run(bars), expected);
  assert.deepEqual(run(bars.slice(0, 6)), expected.slice(0, 6));
  assert.equal(core.rollingMannKendallTrend(4, bars).at(-1), 2038099n);
});

test('rolling close direction runs preserve signed scores, tied closes and exact prefixes', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-close-direction-runs.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const run = bars => core.rollingCloseDirectionRuns(6, bars);
  const expected = [null, null, null, null, null, -1000000n, 1000000n, 1000000n, 0n,
    -436436n, -436436n, -436436n, -1224745n, -707107n];
  assert.deepEqual(run(bars), expected);
  assert.deepEqual(run(bars.slice(0, 6)), expected.slice(0, 6));
  assert.equal(core.rollingCloseDirectionRuns(7, bars).at(-1), -1224745n);
});

test('rolling regression diagnostics preserve exact cutoff, flat variance and zero residual', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const run = bars => core.rollingCloseRegressionDiagnostics(3, bars);
  const expected = [
    [null, null], [null, null], [null, 0n], [75000000n, 816497n],
    [25000000n, 2449490n], [0n, 3265986n], [99324324n, 408248n], [100000000n, 0n],
  ].map(([rSquared, residualStandardDeviation]) => ({ rSquared, residualStandardDeviation }));
  assert.deepEqual(run(bars), expected);
  assert.deepEqual(run(bars.slice(0, 6)), expected.slice(0, 6));
  assert.equal(core.rollingCloseRegressionDiagnostics(2, bars).at(-1).residualStandardDeviation, null);
});

test('rolling close IQR keeps exact type 7 interpolation, warm-up and zeros', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-close-mad.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const run = bars => core.rollingCloseInterquartileRange(4, bars);
  const expected = [null, null, null, 27750000n, 25750000n, 25250000n, 0n, 750000n, 3750000n, 4500000n, 6250000n];
  assert.deepEqual(run(bars), expected);
  assert.deepEqual(run(bars.slice(0, 9)), expected.slice(0, 9));
  assert.equal(core.rollingCloseInterquartileRange(5, bars).at(-1), 6000000n);
});

test('rolling close MAD keeps exact half-tick rounding, warm-up and genuine zero', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-close-mad.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const run = source => core.rollingCloseMedianAbsoluteDeviation(4, source);
  const expected = [null, null, null, 2000000n, 1000000n, 0n, 0n, 0n, 1500000n, 3000000n, 3000001n];
  assert.deepEqual(run(bars), expected);
  assert.deepEqual(run(bars.slice(0, 9)), expected.slice(0, 9));
  assert.deepEqual(core.rollingCloseMedianAbsoluteDeviation(1, bars), Array(bars.length).fill(0n));
});

test('Parabolic SAR keeps the capped stop and observed reversals in exact ticks', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-parabolic-sar.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const full = core.parabolicSar(bars);
  assert.deepEqual(full[0], { up: null, down: null });
  assert.deepEqual(full[8], { up: -349965n, down: null });
  assert.deepEqual(full[13], { up: 17707747n, down: null });
  assert.deepEqual(full[14], { up: null, down: 35000000n });
  assert.deepEqual(full[19], { up: null, down: 23571206n });
  assert.deepEqual(full[20], { up: -19000000n, down: null });
  assert.deepEqual(core.parabolicSar(bars.slice(0, 14)), full.slice(0, 14));
});

test('Ichimoku Lagging Span preserves exact source and displayed UTC evidence', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-ichimoku-lagging.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const points = core.ichimokuLaggingSpan(bars);
  assert.equal(points.length, 31);
  assert.ok(points.slice(0, 26).every(point => point === null));
  assert.deepEqual(points[26], { close: -2000001n, sourceAt: bars[26].time, displayedAt: bars[0].time, displayedIndex: 0 });
  assert.equal(points[26].sourceAt - points[26].displayedAt, 42 * 60);
  assert.deepEqual(points[27], { close: 0n, sourceAt: bars[27].time, displayedAt: bars[1].time, displayedIndex: 1 });
  assert.deepEqual(core.ichimokuLaggingSpan(bars.slice(0, 28)), points.slice(0, 28));
});

test('Ichimoku leading spans retain source availability, exact rounding and signed zero', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-ichimoku-midpoints.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const values = core.ichimokuLeadingSpans(2, 3, 4, bars);
  assert.deepEqual(values.map(({ spanA, spanB }) => [spanA, spanB]), [
    [null, null], [null, null], [-2250000n, null], [0n, -1000000n],
    [1000001n, -500000n], [1n, 1n], [-1000000n, 0n],
  ]);
  assert.deepEqual(core.ichimokuLeadingSpans(2, 3, 4, bars.slice(0, 4)), values.slice(0, 4));
  assert.throws(() => core.ichimokuLeadingSpans(2, 3, 3, bars), /increase in that order/);
});

test('Ichimoku midpoint lines retain signed halves, genuine zero and each warm-up', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-ichimoku-midpoints.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const rows = core.ichimokuMidpoints(2, 3, bars);
  assert.deepEqual(rows.map(({ conversion, base }) => [conversion, base]), [
    [null, null], [-4000000n, null], [-2000000n, -2500000n], [500000n, -500001n],
    [1500001n, 500001n], [1n, 1n], [-2000001n, 0n],
  ]);
  for (let cut = 0; cut <= bars.length; cut++) {
    assert.deepEqual(core.ichimokuMidpoints(2, 3, bars.slice(0, cut)), rows.slice(0, cut));
  }
  assert.throws(() => core.ichimokuMidpoints(3, 3, bars), /conversion period must be shorter/);
});

test('cumulative market breadth skips uncovered intervals and follows observed revisions', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices] = await Promise.all([read('synthetic-universe'), read('synthetic-universe-prices')]);
  const utc = time => '2025-06-02T' + time + 'Z';
  const args = [membership, prices, utc('14:00:00'), utc('14:27:00')];
  const query = (time, step = 300) => core.marketBreadthSeries(...args, utc(time), step);
  const pending = query('14:11:59');
  assert.deepEqual(pending.map(point => point.cumulativeNetAdvances), [1, 2, null, null, null]);
  const late = query('14:12:00');
  assert.equal(late[1].cumulativeNetAdvances, 3);
  const revised = query('14:25:00');
  assert.deepEqual(revised.map(point => point.cumulativeNetAdvances), [1, 1, null, null, 0]);
  assert.equal(revised[2].breadth.missing, 2);
  assert.equal(revised[4].breadth.netAdvances, -1);
  assert.equal(revised[4].effectiveAt, Date.parse(utc('14:25:00')) / 1000);
  assert.deepEqual(query('14:11:59'), pending);
  assert.throws(() => query('14:25:00', 0), /positive whole number/);
  assert.throws(() => query('14:25:00', 1), /1,000 completed breadth intervals/);
});

test('universe breadth retains exact active coverage and the existing rank evidence', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices] = await Promise.all([read('synthetic-universe'), read('synthetic-universe-prices')]);
  const when = time => '2025-06-02T' + time + ':00Z';
  const query = (baseline, effective, known) => core.universeScreenReport(membership, prices,
    when(baseline), when(effective), when(known));
  const pending = query('14:00', '14:10', '14:11');
  assert.deepEqual(pending.breadth, { advancing: 1, declining: 0, unchanged: 0, missing: 1, netAdvances: 1 });
  assert.deepEqual(pending.rows, core.universeScreen(membership, prices, when('14:00'), when('14:10'), when('14:11')));
  assert.deepEqual(query('14:00', '14:10', '14:12').breadth,
    { advancing: 2, declining: 0, unchanged: 0, missing: 0, netAdvances: 2 });
  assert.deepEqual(query('14:20', '14:25', '14:25').breadth,
    { advancing: 0, declining: 1, unchanged: 0, missing: 0, netAdvances: -1 });
  assert.deepEqual(query('14:00', '14:35', '14:35'),
    { breadth: { advancing: 0, declining: 0, unchanged: 0, missing: 0, netAdvances: null }, rows: [] });
  assert.deepEqual(query('14:00', '14:45', '14:45').breadth,
    { advancing: 0, declining: 0, unchanged: 0, missing: 1, netAdvances: null });
  assert.deepEqual(query('14:00', '14:10', '14:11'), pending);
});

test('reported dividend withholding reconciles gross and net balances at each observed cutoff', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-dividend-withholding.csv', import.meta.url), 'utf8');
  const events = core.dividendLedger('DEMO:DIVIDEND', source, 100);
  const at = (known, currency) => events.filter(event => event.at <= Date.parse(known) / 1000)
    .flatMap(event => event.movements).filter(row => row.currency === currency).at(-1);
  const amounts = row => row && [row.receivable, row.cash, row.withholding];
  assert.equal(events[0].withholdingPerShare, 100000n);
  assert.equal(at('2025-06-03T13:59:59Z', 'USD'), undefined);
  assert.deepEqual(amounts(at('2025-06-03T14:00:00Z', 'USD')), [50000000n, 0n, 0n]);
  const pay = amounts(at('2025-06-04T14:00:00Z', 'USD'));
  assert.deepEqual(pay, [0n, 40000000n, 10000000n]);
  assert.deepEqual(amounts(at('2025-06-04T14:20:00Z', 'USD')), [0n, 43000000n, 7000000n]);
  assert.deepEqual(amounts(at('2025-06-04T14:40:00Z', 'USD')), [0n, 0n, 0n]);
  assert.deepEqual(amounts(at('2025-06-04T14:40:00Z', 'CAD')), [0n, 48000000n, 12000000n]);
  assert.deepEqual(amounts(at('2025-06-04T15:00:00Z', 'CAD')), [0n, 0n, 60000000n]);
  assert.equal(at('2025-06-04T15:15:00Z', 'CAD').withholdingDelta, -60000000n);
  assert.deepEqual(amounts(at('2025-06-04T14:00:00Z', 'USD')), pay);
  const positions = 'instrument,effective_at,observed_at,shares\n' +
    'DEMO:DIVIDEND,2025-06-03T13:50:00Z,2025-06-03T13:55:00Z,100\n' +
    'DEMO:DIVIDEND,2025-06-03T13:50:00Z,2025-06-04T14:30:00Z,120\n';
  const revised = core.dividendPositionLedger('DEMO:DIVIDEND', source, positions).find(event => event.kind === 'entitlement');
  assert.equal(revised.entitledShares, 120);
  assert.equal(revised.withholdingPerShare, 70000n);
  assert.deepEqual([revised.movements[0].cashDelta, revised.movements[0].withholdingDelta], [8600000n, 1400000n]);
  assert.throws(() => core.dividendLedger('DEMO:DIVIDEND', source.replace('0.100000', '0.500001'), 100), /between zero/);
});

test('rolling close order statistics preserve signed exact medians, ties and observed prefixes', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-close-order-statistics.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const values = [
    [null, null], [null, null], [-2000000n, 100000000n], [2000000n, 75000000n], [2000000n, 50000000n],
    [2000000n, 0n], [2000000n, 100000000n], [0n, 50000000n], [0n, 0n], [-1000000n, 25000000n],
  ].map(([median, percentileRank]) => ({ median, percentileRank }));
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.rollingCloseOrderStatistics(3, bars.slice(0, end)), values.slice(0, end));
  assert.deepEqual(core.rollingCloseOrderStatistics(4, bars).at(-1), { median: -500000n, percentileRank: 16666667n });
  assert.throws(() => core.rollingCloseOrderStatistics(1, bars), /100,000/);
});

test('Time Underwater retains signed peaks, elapsed UTC gaps and equal recoveries', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-time-underwater.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const full = core.observedTimeUnderwater(bars);
  assert.deepEqual(full.map(row => row.elapsedSeconds), [0, 60, 0, 120, 180, 0, 60, 180, 240, 300]);
  assert.deepEqual(full[1], { peakAt: 1748872800, peakClose: -3000000n, elapsedSeconds: 60 });
  assert.deepEqual(full[4], { peakAt: 1748872920, peakClose: 100000000n, elapsedSeconds: 180 });
  assert.deepEqual(full[5], { peakAt: 1748873160, peakClose: 100000000n, elapsedSeconds: 0 });
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.observedTimeUnderwater(bars.slice(0, end)), full.slice(0, end));
  assert.throws(() => core.observedTimeUnderwater([bars[0], bars[0]]), /later/);
});

test('rolling close standard deviation preserves warm-up, signed windows and exact ticks', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-close-dispersion.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const at = (size, end = bars.length) => core.rollingCloseStandardDeviation(size, bars.slice(0, end));
  const expected = [null, 3000000n, 0n, 1500000n, 0n];
  for (let end = 0; end <= bars.length; end++) assert.deepEqual(at(2, end), expected.slice(0, end));
  assert.deepEqual(at(3), [null, null, 2828427n, 1414214n, 1414214n]);
  assert.deepEqual(at(1), [0n, 0n, 0n, 0n, 0n]);
  const wide = [-2000000000, 2000000000].map((close, index) => ({ ...bars[index], close }));
  assert.deepEqual(core.rollingCloseStandardDeviation(2, wide), [null, 2000000000000000n]);
  assert.throws(() => at(0), /100,000/);
});

test('recorded trade prints preserve inclusive observation order, reported sides and full sequences', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-recorded-prints.csv', import.meta.url), 'utf8');
  const at = cutoff => core.recordedTradePrints('NASDAQ:NVDA', csv, cutoff);
  assert.deepEqual(at('2025-06-02T13:59:59Z'), []);
  const first = at('2025-06-02T14:00:00Z');
  assert.equal(first.length, 2);
  assert.deepEqual(first[0], { executedAt: 1748872798, observedAt: 1748872800, sequence: 9007199254740993n,
    priceTicks: -2000001n, sizeTicks: 1000001n, reportedSide: 'buy' });
  assert.deepEqual(first[1], { executedAt: 1748872799, observedAt: 1748872800, sequence: 9007199254740994n,
    priceTicks: 0n, sizeTicks: 250000n, reportedSide: 'unknown' });
  assert.deepEqual(at('2025-06-02T14:00:01Z'), first);
  const late = at('2025-06-02T14:00:02Z');
  assert.deepEqual(late.slice(0, 2), first);
  assert.equal(late[2].executedAt, 1748872797);
  assert.equal(late[2].observedAt, 1748872802);
  assert.equal(late[2].reportedSide, 'sell');
  assert.equal(at().at(-1).sequence, (1n << 64n) - 1n);
  assert.deepEqual(at('2025-06-02T14:00:00Z'), first);
  assert.throws(() => at('2025-06-02'), /exact UTC/);
  assert.throws(() => core.recordedTradePrints('NASDAQ:MSFT', csv), /match the selected chart/);
});

test('gap and body preserve prior close evidence and reconcile signed prices', async () => {
  const fixture = await readFile(new URL('../crates/core/tests/fixtures/synthetic-gap-and-body.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(fixture);
  const values = core.gapAndBody(bars);
  assert.equal(values[0], null);
  assert.deepEqual(values[1], { priorAt: bars[0].time, priorClose: 1000000n, gap: 1000000n, body: -4000000n, total: -3000000n });
  assert.deepEqual(values[3], { priorAt: bars[2].time, priorClose: 0n, gap: 0n, body: 0n, total: 0n });
  assert.deepEqual(values[5], { priorAt: bars[4].time, priorClose: -1000000n, gap: -2000000n, body: 5000000n, total: 3000000n });
  assert.deepEqual(core.gapAndBody(bars.slice(0, 7)), values.slice(0, 7));
});

test('Wasm decomposes signed candles using each observed bar independently', async () => {
  const fixture = await readFile(new URL('../crates/core/tests/fixtures/synthetic-candle-range-breakdown.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(fixture);
  const ranges = core.candleRanges(bars);
  assert.deepEqual(ranges.map(({ lowerWick, body, upperWick, total }) => [lowerWick, body, upperWick, total]), [
    [2000000n, 4000000n, 1000000n, 7000000n], [2000000n, -3000000n, 1000000n, 6000000n],
    [1000000n, 0n, 1000000n, 2000000n], [0n, 0n, 0n, 0n],
    [1000000n, -1000000n, 1000000n, 3000000n], [1000000n, 7000000n, 1000000n, 9000000n],
  ]);
  assert.deepEqual(core.candleRanges(bars.slice(0, 4)), ranges.slice(0, 4));
});

test('True Range keeps exact previous observations, including through UTC gaps', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-true-range.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const values = core.observedTrueRanges(bars);
  assert.deepEqual(values.map(row => row.rangeTicks), [4000000n, 7000000n, 0n, 8000000n, 0n, 5000000n, 0n]);
  assert.equal(values[0].prior, null);
  assert.deepEqual(values[1].prior, { at: 1748872800, close: -3000000n });
  assert.deepEqual(values[2].prior, { at: 1748872860, close: 3000000n });
  assert.deepEqual(values.at(-1).prior, { at: 1748873160, close: 0n });
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.observedTrueRanges(bars.slice(0, end)), values.slice(0, end));
  }
  assert.throws(() => core.observedTrueRanges([bars[0], bars[0]]), /later/);
  assert.equal(core.observedTrueRanges([{ ...bars[0], high: 2000000000, low: -2000000000 }])[0].rangeTicks, 4000000000000000n);
});

test('Acceleration Bands preserve observed prefixes, zero and signed prices, and wide ticks', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-acceleration-bands.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const band = (lower, middle, upper) => ({ lower, middle, upper });
  const expected = [
    null, band(800000n, 11000000n, 25800000n), band(-1000000n, 7500000n, 24000000n),
    null, null, band(-666667n, 3250000n, 11833333n), band(1333333n, 5000000n, 11333333n),
  ];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.accelerationBands(2, bars.slice(0, end)), expected.slice(0, end));
  }
  assert.deepEqual(core.accelerationBands(3, bars).at(-1), band(888889n, 3500000n, 9222222n));
  const wide = bars.slice(0, 2).map(bar => ({ ...bar, open: 0, high: 2000000000, low: 0, close: 0 }));
  assert.deepEqual(core.accelerationBands(2, wide), [null, band(0n, 0n, 10000000000000000n)]);
  assert.throws(() => core.accelerationBands(1, bars), /100,000/);
  assert.throws(() => core.accelerationBands(2, [bars[0], bars[0]]), /later/);
});

test('Qstick, Williams accumulation and Center of Gravity preserve exact signed outputs', () => {
  const bars = [[-2,1,-3,-1],[2,6,2,5],[6,8,4,5],[-3,-2,-5,-4],[1,2,0,1],[-1,1,-3,1],[2,4,0,0]].map(([open, high, low, close], index) =>
    ({ time: 1748872800 + index * 60, open, high, low, close, volume: 10 }));
  assert.deepEqual(core.qstick(2, bars), [null, 2000000n, 1000000n, -1000000n, -500000n, 1000000n, 0n]);
  assert.deepEqual(core.williamsAccumulationDistribution(bars), [0n, 6000000n, 6000000n, -3000000n, 2000000n, 2000000n, -2000000n]);
  const center = core.centerOfGravity(2, bars);
  assert.deepEqual(center.map(row => row.line), [null, -666667n, -1400000n, -3400000n, -2400000n, null, 0n]);
  assert.deepEqual(center[5], { line: null, signal: -2400000n });
  assert.deepEqual(center[6], { line: 0n, signal: null });
  for (let length = 0; length <= bars.length; length++) {
    assert.deepEqual(core.centerOfGravity(2, bars.slice(0, length)), center.slice(0, length));
  }
  const large = bars.slice(0, 2).map((bar, index) => {
    const close = index === 0 ? 2000000000 : -1999999999.999999;
    return { ...bar, open: close, high: close, low: close, close };
  });
  assert.deepEqual(core.centerOfGravity(2, large)[1], { line: -2000000000000001000000n, signal: null });
});

test('TSI and Klinger preserve warm-up, swing direction and exact signal values', () => {
  const bar = (close, index) => ({
    time: 1748872800 + index * 60, open: close,
    high: close + 1, low: close - 1, close, volume: 10,
  });
  const tsi = [0, 0, 0, 0, 2, 0, 2, 0, -2].map(bar);
  const strength = core.trueStrengthIndex(2, 3, 2, tsi);
  assert.deepEqual(strength.slice(0, 4), Array.from({ length: 4 }, () => ({ line: null, signal: null })));
  assert.deepEqual(strength[4], { line: 100000000n, signal: null });
  assert.deepEqual(strength[5], { line: -14285714n, signal: 42857143n });
  const bars = [10, 11, 12, 12, 11, 10].map(bar);
  const volume = core.klingerOscillator(1, 2, 2, bars);
  assert.deepEqual(volume[2], { line: 166666666n, signal: null });
  assert.deepEqual(volume[3], { line: 111111111n, signal: 138888889n });
  assert.deepEqual(volume[5], { line: -154320988n, signal: -116255144n });
  for (let length = 0; length <= bars.length; length++) {
    assert.deepEqual(core.klingerOscillator(1, 2, 2, bars.slice(0, length)), volume.slice(0, length));
  }
  const flatRange = bars.map(bar => ({ ...bar, high: bar.close, low: bar.close }));
  assert.deepEqual(core.klingerOscillator(1, 2, 2, flatRange)[4], { line: 0n, signal: 0n });
  assert.throws(() => core.trueStrengthIndex(3, 2, 2, tsi), /fast period/);
});

test('scalar plugins preserve exact signed values and enforce instance isolation and fuel in Wasm', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/scalar-plugins.txt', import.meta.url), 'utf8');
  const modules = new Map(source.trim().split(/\r?\n/).filter(line => !line.startsWith('#')).map(line => {
    const [name, hex] = line.split(' ');
    return [name, Buffer.from(hex, 'hex')];
  }));
  const run = (name, value = 0n) => core.evaluateScalarPlugin(modules.get(name), value);
  assert.equal(run('increment', -(1n << 63n)), -(1n << 63n) + 1n);
  assert.equal(run('state', 80n), 1n);
  assert.equal(run('state', 80n), 1n);
  assert.throws(() => run('increment', 1n << 63n), /signed 64-bit/);
  assert.throws(() => run('import'), /cannot import/);
  assert.throws(() => run('start'), /Invalid scalar plugin/);
  assert.throws(() => run('float'), /unsupported WebAssembly instructions/);
  assert.throws(() => run('memory'), /resource limits/);
  assert.throws(() => run('memory_grow'), /WebAssembly trap/);
  assert.throws(() => run('fuel'), /exhausted its execution budget/);
  assert.equal(run('increment', -123456789n), -123456788n);
});

test('the CMO and TRIX bridges preserve warm-up, signed values and six-place rounding', () => {
  const bars = ticks => ticks.map((tick, index) => {
    const close = tick / 1e6;
    return { time: index * 60, open: close, high: close, low: close, close, volume: 1 };
  });
  const closes = bars([-5, -1, -3, 5, 5, 5, -1, -3, 4]);
  const cmo = [null, null, 33333333n, 60000000n, 100000000n, 0n, -100000000n, -100000000n, 55555556n];
  for (let end = 0; end <= closes.length; end++)
    assert.deepEqual(core.chandeMomentumOscillator(2, closes.slice(0, end)), cmo.slice(0, end));
  assert.throws(() => core.chandeMomentumOscillator(1, closes), /2–100,000/);
  const smoothed = bars([0, 1, 2, 3, 4, 5]);
  const trix = [null, null, null, null, 33333333n, 25000000n];
  for (let end = 0; end <= smoothed.length; end++)
    assert.deepEqual(core.trix(2, smoothed.slice(0, end)), trix.slice(0, end));
  assert.deepEqual(core.trix(1, bars([0, -5, -4, 0, 1, 2e15])),
    [null, null, -20000000n, -100000000n, null, 199999999999999900000000n]);
});

test('scalar plugin series keeps inclusive UTC starting and ending rows and a shared fuel budget', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/scalar-plugins.txt', import.meta.url), 'utf8');
  const module = name => Buffer.from(source.match(new RegExp('^' + name + ' ([a-f0-9]+)$', 'm'))[1], 'hex');
  const point = (time, close) => ({ time, open: close, high: close, low: close, close, volume: 1 });
  const history = [point(60, -0.000005), point(180, 0.000003), point(240, -0.000001)];
  const increment = module('increment');
  const run = (from, through) => core.evaluateScalarPluginSeries(increment, history, from, through);
  assert.deepEqual(run(0, 59), []);
  assert.deepEqual(run(60, 60), [{ time: 60, close: -5n, value: -4n }]);
  assert.deepEqual(run(180, 241), [{ time: 180, close: 3n, value: 4n }, { time: 240, close: -1n, value: 0n }]);
  assert.deepEqual(core.evaluateScalarPluginSeries(module('state'), history, 0, 240).map(row => row.value), [1n, 1n, 1n]);
  assert.throws(() => run(180, 60), /ordered UTC range/);
  const window = Array.from({ length: 257 }, (_, time) => point(time, 5));
  assert.throws(() => core.evaluateScalarPluginSeries(increment, window, 0, 256), /256 observed closes/);
  assert.throws(() => core.evaluateScalarPluginSeries(module('counted'), window, 0, 255), /execution budget/);
  assert.deepEqual(run(60, 60), [{ time: 60, close: -5n, value: -4n }]);
});

test('ATR price overlays preserve signed bands, strict trend switches and exact rolling exits', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-atr-overlays.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const up = [null, 0n, 0n, 0n, null, null, null, null, null, -11000000n];
  const down = [0n, null, null, null, 5000000n, 5000000n, 5000000n, -7000000n, -7000000n, null];
  const long = [null, -500000n, -250000n, -125000n, -5562500n, -10281250n, -19140625n, -19070314n, -16035157n, -12517577n];
  const short = [null, 1500000n, 3250000n, 6125000n, 8562500n, 5281250n, 4140625n, -1929686n, -964843n, 517577n];
  for (let length = 0; length <= bars.length; length++) {
    const prefix = bars.slice(0, length);
    assert.deepEqual(core.supertrend(1, prefix), up.slice(0, length).map((level, index) => ({ up: level, down: down[index] })));
    assert.deepEqual(core.chandelierExit(2, prefix), long.slice(0, length).map((level, index) => ({ long: level, short: short[index] })));
  }
  const wide = core.parseCsv('time,open,high,low,close,volume\n0,0,2000000000,-2000000000,0,0\n');
  assert.deepEqual(core.chandelierExit(1, wide), [{ long: -10000000000000000n, short: 10000000000000000n }]);
  assert.deepEqual(core.supertrend(2, bars.slice(0, 1)), [{ up: null, down: null }]);
});

test('least squares moving average evaluates the last observed index without lookahead', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-rolling-regression.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const fitted = [null, null, 0n, 333333n, 0n, -1666667n, -4000000n, -3500000n];
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.leastSquaresMovingAverage(3, bars.slice(0, end)), fitted.slice(0, end));
  assert.equal(core.leastSquaresMovingAverage(4, bars).at(-1), -3900000n);
  assert.equal(core.rollingCloseRegression(3, bars).at(-1).forecast, -4000000n);
  assert.throws(() => core.leastSquaresMovingAverage(1, bars), /100,000/);
});

test('rolling regression keeps exact signed slopes and next-index forecasts across every prefix', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-rolling-regression.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const slopes = [null, null, 2000000n, 1000000n, 0n, -1000000n, -2000000n, -500000n];
  const forecasts = [null, null, 2000000n, 1333333n, 0n, -2666667n, -6000000n, -4000000n];
  for (let length = 0; length <= bars.length; length++) {
    const actual = core.rollingCloseRegression(3, bars.slice(0, length));
    assert.deepEqual(actual.map(row => row.slope), slopes.slice(0, length));
    assert.deepEqual(actual.map(row => row.forecast), forecasts.slice(0, length));
  }
  const wide = core.parseCsv('time,open,high,low,close,volume\n0,-2000000000,-2000000000,-2000000000,-2000000000,0\n60,2000000000,2000000000,2000000000,2000000000,0\n');
  assert.deepEqual(core.rollingCloseRegression(2, wide).at(-1), { slope: 4000000000000000n, forecast: 6000000000000000n });
  assert.throws(() => core.rollingCloseRegression(1, bars), /at least two/);
});

test('volume change studies preserve exact gaps, fractions, zero and observed prefixes', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-volume-change-studies.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const rates = [null, null, -100000000n, null, null, 0n, 75000000n, -37500000n];
  const oscillator = [null, null, -333333n, 333333n, 666667n, 0n, 250000n, 125000n];
  for (let length = 0; length <= bars.length; length++) {
    assert.deepEqual(core.volumeRateOfChange(2, bars.slice(0, length)), rates.slice(0, length));
    assert.deepEqual(core.volumeOscillator(2, 3, bars.slice(0, length)), oscillator.slice(0, length));
  }
  const wide = core.parseCsv('time,open,high,low,close,volume\n0,1,1,1,1,0.000001\n60,1,1,1,1,2000000000\n');
  assert.deepEqual(core.volumeRateOfChange(1, wide), [null, 199999999999999900000000n]);
  assert.throws(() => core.volumeOscillator(3, 2, bars), /fast period must be shorter/);
});

test('Vertical Horizontal Filter and Psychological Line preserve warmup, flat paths and exact ratios', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-directional-close-studies.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const expectedVhf = [null, null, null, 400000n, 500000n, 500000n, 0n, null, 1000000n, 500000n];
  const expectedPsy = [null, null, null, 33333333n, 33333333n, 33333333n, 33333333n, 0n, 0n, 33333333n];
  for (let length = 0; length <= bars.length; length++) {
    const prefix = bars.slice(0, length);
    assert.deepEqual(core.verticalHorizontalFilter(3, prefix), expectedVhf.slice(0, length));
    assert.deepEqual(core.psychologicalLine(3, prefix), expectedPsy.slice(0, length));
  }
  assert.throws(() => core.verticalHorizontalFilter(1, bars), /at least two/);
  assert.throws(() => core.psychologicalLine(0, bars), /period/i);
});

test('weighted, double, triple and Hull moving averages keep exact signed prefixes in Wasm', () => {
  const bars = [-5, -2, 4, 9, 3, -6, 0, 7, 11].map((tick, index) => {
    const close = tick / 1e6;
    return { time: index * 60, open: close, high: close, low: close, close, volume: 1 };
  });
  for (const [compute, period, expected] of [
    [core.linearlyWeightedAverage, 3, [null, null, 1n, 6n, 5n, -1n, -2n, 3n, 8n]],
    [core.doubleExponentialMovingAverage, 2, [null, null, 4n, 9n, 4n, -5n, -1n, 6n, 11n]],
    [core.tripleExponentialMovingAverage, 2, [null, null, null, 10n, 3n, -6n, -1n, 7n, 11n]],
    [core.hullMovingAverage, 4, [null, null, null, null, 7n, -3n, -5n, 4n, 12n]],
  ]) {
    for (let end = 0; end <= bars.length; end++)
      assert.deepEqual(compute(period, bars.slice(0, end)), expected.slice(0, end));
    assert.deepEqual(compute(1, bars), bars.map(bar => BigInt(Math.round(bar.close * 1e6))));
  }
});

test('triangular weights and Tillson T3 factors preserve signed observations in Wasm', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-triangular-t3.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const cases = [
    [observed => core.triangularMovingAverage(4, observed),
      [null, null, null, 166667n, -666667n, -666667n, -666667n, -1666667n, -2500000n]],
    [observed => core.triangularMovingAverage(5, observed),
      [null, null, null, null, 0n, -777778n, -555556n, -1444444n, -1777778n]],
    ...[
      [0, [-668039n, -2702180n, -1595743n]],
      [7000, [-1159883n, -4576575n, -974730n]],
      [10000, [-1438297n, -5592985n, -448994n]],
    ].map(([factor, tail]) => [
      observed => core.tillsonT3(2, factor, observed), [...Array(6).fill(null), ...tail],
    ]),
  ];
  for (const [compute, expected] of cases) {
    for (let end = 0; end <= bars.length; end++) {
      assert.deepEqual(compute(bars.slice(0, end)), expected.slice(0, end));
    }
  }
  for (const factor of [-1, 0.5, 10001]) assert.throws(() => core.tillsonT3(2, factor, bars), /whole T3 factor/);
});

test('anchored TWAP retains signed prices, exact elapsed time and prefix behavior in Wasm', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-anchored-twap.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const point = (price, elapsedSeconds) => ({ price, elapsedSeconds });
  const expected = [
    null, point(-3000000n, 60), point(-1666667n, 180), point(600000n, 300), point(166667n, 360), point(0n, 480),
  ];
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.anchoredTwap(bars[0].time, bars.slice(0, end)), expected.slice(0, end));
  assert.deepEqual(core.anchoredTwap(bars[2].time, bars),
    [null, null, null, point(4000000n, 120), point(2000000n, 180), point(1000000n, 300)]);
  assert.deepEqual(core.anchoredTwap(bars[0].time + 120, bars), Array(6).fill(null));
  assert.throws(() => core.anchoredTwap(0.5, bars), /whole UTC second/);
});

test('PVT and ADX Rating maintain exact signed volume, warmup and observed prefixes', async () => {
  const bars = core.parseCsv(await readFile(new URL(
    '../crates/core/tests/fixtures/synthetic-pvt-adxr.csv', import.meta.url,
  ), 'utf8'));
  const trend = [0n, -1250000n, -2500000n, null, -2500000n, -3500000n, -1000000n, -1000000n, -1000000n];
  const rating = [null, null, null, 100000000n, 75000000n, 62500000n, 81250000n, 65625000n, 32812500n];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.priceVolumeTrend(bars.slice(0, end)), trend.slice(0, end));
    assert.deepEqual(core.adxRating(1, 2, bars.slice(0, end)), rating.slice(0, end));
  }
  const wide = core.parseCsv('time,open,high,low,close,volume\n0,0.000001,0.000001,0.000001,0.000001,0\n60,2000000000,2000000000,2000000000,2000000000,2000000000\n');
  assert.equal(core.priceVolumeTrend(wide)[1], 3999999999999998000000000000000n);
  assert.throws(() => core.adxRating(1, 0, bars), /100,000 bars/);
});

test('Fibonacci circles return exact signed ray projections and reject coincident anchors', () => {
  const start = { time: 240, ticks: -4000000 };
  const end = { time: 150, ticks: 5000000 };
  const levels = core.fibonacciCircleLevels({ start, end });
  assert.deepEqual(levels.map(level => level.ratioThousandths), [236, 382, 500, 618, 786, 1000, 1272, 1618, 2618]);
  assert.deepEqual(levels[0], { ratioThousandths: 236, elapsedSeconds: -21, ticks: -1876000n });
  assert.deepEqual(levels[5], { ratioThousandths: 1000, elapsedSeconds: -90, ticks: 5000000n });
  assert.deepEqual(levels.at(-1), { ratioThousandths: 2618, elapsedSeconds: -236, ticks: 19562000n });
  assert.equal(core.fibonacciCircleLevels({ start: {time:0,ticks:-2e15}, end: {time:0,ticks:2e15} }).at(-1).ticks,
    8472000000000000n);
  assert.throws(() => core.fibonacciCircleLevels({ start, end: start }), /two different anchor points/);
});

test('Mass Index and Detrended Price Oscillator keep exact observed prefixes and signed values', async () => {
  const bars = core.parseCsv(await readFile(new URL(
    '../crates/core/tests/fixtures/synthetic-mass-index-dpo.csv', import.meta.url,
  ), 'utf8'));
  const dpo = [null, null, -2000000n, -2000000n, -2000000n, -333333n, 2000000n, 0n];
  assert.deepEqual(core.detrendedPriceOscillator(3, bars), dpo);
  const mass = core.massIndex(2, 2, bars);
  assert.deepEqual(mass.slice(0, 5), [null, null, null, null, 2863636n]);
  assert.deepEqual(core.massIndex(1, 2, bars), [null, null, null, null, 2000000n, 2000000n, 2000000n, 2000000n]);
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.detrendedPriceOscillator(3, bars.slice(0, end)), dpo.slice(0, end));
    assert.deepEqual(core.massIndex(2, 2, bars.slice(0, end)), mass.slice(0, end));
  }
  const wide = bars.map(row => ({ ...row, high: 2_000_000_000, low: -2_000_000_000 }));
  assert.equal(core.massIndex(2, 2, wide)[3], 2000000n);
  assert.throws(() => core.detrendedPriceOscillator(1, bars), /at least two bars/);
  assert.throws(() => core.massIndex(2, 0, bars), /100,000 bars/);
});

test('Choppiness and stochastic momentum keep exact observed gaps, wide ranges and signed values', async () => {
  const bars = core.parseCsv(await readFile(new URL(
    '../crates/core/tests/fixtures/synthetic-choppiness-and-smi.csv', import.meta.url,
  ), 'utf8'));
  const chop = core.choppinessIndex(2, bars);
  assert.deepEqual(chop, [null, 100000000n, 0n, 200000000n, 0n, null, null, 0n, 100000000n]);
  const unsmoothed = core.stochasticMomentumIndex(2, 1, 1, 2, bars);
  assert.deepEqual(unsmoothed.map(row => row.line),
    [null, 100000000n, 100000000n, 33333333n, 0n, null, null, -100000000n, 100000000n]);
  assert.deepEqual(unsmoothed.map(row => row.signal),
    [null, null, 100000000n, 55555555n, 18518518n, null, null, null, 0n]);
  const smoothed = core.stochasticMomentumIndex(2, 2, 2, 2, bars);
  assert.deepEqual(smoothed[3], { line: 88235294n, signal: null });
  assert.deepEqual(smoothed.at(-1), { line: 22112398n, signal: 7518532n });
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.choppinessIndex(2, bars.slice(0, end)), chop.slice(0, end));
    assert.deepEqual(core.stochasticMomentumIndex(2, 2, 2, 2, bars.slice(0, end)), smoothed.slice(0, end));
  }
  const wide = core.parseCsv('time,open,high,low,close,volume\n0,0,0.000001,0,0,0\n60,0,2000000000,-2000000000,2000000000,0\n');
  assert.deepEqual(core.stochasticMomentumIndex(1, 1, 1, 1, wide),
    [{ line: -100000000n, signal: -100000000n }, { line: 100000000n, signal: 100000000n }]);
  assert.throws(() => core.choppinessIndex(1, bars), /at least two bars/);
});

test('PPO and normalized ATR preserve signed wide percentages and independent zero behavior', async () => {
  const input = await readFile(new URL('../crates/core/tests/fixtures/synthetic-normalized-indicators.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(input);
  const ppo = [
    [null, null, null], [-100000000n, null, null], [200000000n, 50000000n, 150000000n],
    [null, null, null], [50000000n, null, null], [0n, 25000000n, -25000000n],
    [100000000n, 75000000n, 25000000n], [0n, 25000000n, -25000000n],
    [null, null, null], [50000000n, null, null], [0n, 25000000n, -25000000n], [0n, 8333333n, -8333333n],
  ].map(([line, signal, histogram]) => ({ line, signal, histogram }));
  const natr = [-33333333n, null, 133333333n, -800000000n, 150000000n, 50000000n, -175000000n,
    -100000000n, 300000000n, 66666667n, 50000000n, 0n];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.percentagePriceOscillator(1, 2, 2, bars.slice(0, end)), ppo.slice(0, end));
    assert.deepEqual(core.normalizedAverageTrueRange(1, bars.slice(0, end)), natr.slice(0, end));
  }
  const wide = core.parseCsv('time,open,high,low,close,volume\n' +
    '2025-01-01,-1999999999.999998,2000000000,-2000000000,-1999999999.999998,0\n' +
    '2025-01-02,2000000000,2000000000,-2000000000,2000000000,0\n');
  assert.equal(core.percentagePriceOscillator(1, 2, 1, wide)[1].line, 199999999999999900000000n);
  const oneTick = core.parseCsv('time,open,high,low,close,volume\n' +
    '2025-01-01,0,2000000000,-2000000000,0.000001,0\n');
  assert.deepEqual(core.normalizedAverageTrueRange(1, oneTick), [400000000000000000000000n]);
  assert.throws(() => core.percentagePriceOscillator(2, 2, 1, bars), /fast period shorter/);
});

test('Stochastic RSI and Ultimate Oscillator preserve warm-up, genuine zero and stable observed prefixes', async () => {
  const input = await readFile(new URL('../crates/core/tests/fixtures/synthetic-stochastic-rsi-ultimate.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(input);
  const k = [null, null, null, 0n, 0n, null, null, null, 100000000n, 0n, 100000000n, 0n, 0n, 0n];
  const d = [null, null, null, null, 0n, null, null, null, null, 50000000n, 50000000n, 50000000n, 0n, 0n];
  const stoch = k.map((percentK, index) => ({ percentK, percentD: d[index] }));
  const ultimate = [
    null, null, null, 64166667n, 21428571n, null, null, null, 75000000n, 21428571n,
    42857143n, 12380952n, 3571429n, 0n,
  ];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.stochasticRsi(2, 2, 1, 2, bars.slice(0, end)), stoch.slice(0, end));
    assert.deepEqual(core.ultimateOscillator(1, 2, 3, bars.slice(0, end)), ultimate.slice(0, end));
  }
  assert.throws(() => core.stochasticRsi(1, 2, 1, 2, bars), /RSI period from 2/);
  assert.throws(() => core.ultimateOscillator(1, 3, 2, bars), /increase strictly/);
});

test('opening gaps preserve exact source timestamps, missing history, true zero and signed differences', async () => {
  const input = await readFile(new URL('../crates/core/tests/fixtures/synthetic-opening-gaps.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(input);
  const gaps = core.openingGaps(bars);
  assert.deepEqual(gaps.map(row => row?.difference ?? null), [null, 3000000n, -3000000n, 0n, 4000000n, -9000000n, 2000000n]);
  assert.deepEqual(gaps[3], { priorAt: bars[2].time, priorClose: -1000000n, difference: 0n });
  for (let end = 0; end <= bars.length; end++) assert.deepEqual(core.openingGaps(bars.slice(0, end)), gaps.slice(0, end));
});

test('DeMarker and Relative Vigor preserve exact flat gaps, signed values and signal recovery in Wasm', async () => {
  const input = await readFile(new URL('../crates/core/tests/fixtures/synthetic-demarker-vigor.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(input);
  const range = core.demarker(2, bars);
  assert.deepEqual(range.slice(6, 16), [66666667n, 100000000n, null, null, null, null, null, 66666667n, 66666667n, 0n]);
  const vigor = core.relativeVigor(2, bars);
  assert.deepEqual(vigor.slice(10, 17), [
    { vigor: -40000000n, signal: -9381788n }, { vigor: null, signal: null },
    { vigor: null, signal: null }, { vigor: 50000000n, signal: null },
    { vigor: 20833333n, signal: null }, { vigor: 6250000n, signal: null },
    { vigor: 4545455n, signal: 18118687n },
  ]);
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.relativeVigor(2, bars.slice(0, end)), vigor.slice(0, end));
  assert.throws(() => core.demarker(0, bars), /indicator period/);
});

test('Fibonacci channel preserves signed rational offsets and exact wide price ticks in Wasm', () => {
  const levels = (time, ticks) => ({ time, ticks });
  assert.deepEqual(core.fibonacciChannelLevels([levels(0, 0), levels(2, 1), levels(1, 0)])
    .map(row => [row.ratioThousandths, row.offsetTicks]), [
    [0, 0n], [618, 0n], [1000, -1n], [1618, -1n], [2618, -1n], [4236, -2n],
  ]);
  assert.equal(core.fibonacciChannelLevels([levels(0, -2e15), levels(2, -2e15), levels(1, 2e15)]).at(-1).offsetTicks,
    16944000000000000n);
  assert.throws(() => core.fibonacciChannelLevels([levels(0, 0), levels(2, 2), levels(1, 1)]), /away from the baseline/);
  assert.throws(() => core.fibonacciChannelLevels([levels(0, 0), levels(2, 2), levels(3, 4)]), /increasing baseline/);
});

test('Elder-Ray and Coppock preserve signed, wide and undefined results in Wasm', () => {
  const bars = [-4, -2, 0, -2, 4, 2, 1, 3, 4, 8].map((close, index) => ({
    time: index * 60 + (index >= 6 ? 180 : 0), open: close, high: close + 1, low: close - 1, close, volume: 1,
  }));
  const first = [null, null, null, null, null, null, -166666667n, 125000000n, 305555555n, 288888889n];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.coppockCurve(2, 1, 2, bars.slice(0, end)), first.slice(0, end));
  }
  assert.deepEqual(core.elderRayIndex(2, bars).slice(0, 4), [
    null, { bull: 2000000n, bear: 0n }, { bull: 2000000n, bear: 0n }, { bull: 666667n, bear: -1333333n },
  ]);
  assert.deepEqual(core.elderRayIndex(2, bars).at(-1), { bull: 2505716n, bear: 505716n });
  assert.equal(core.coppockCurve(2, 2, 3, bars).at(-1), 711111111n);
  const wide = core.parseCsv('time,open,high,low,close,volume\n0,0.000001,0.000001,0.000001,0.000001,0\n60,2000000000,2000000000,2000000000,2000000000,0');
  assert.equal(core.coppockCurve(1, 1, 1, wide)[1], 399999999999999800000000n);
  assert.throws(() => core.coppockCurve(2, 0, 2, bars), /indicator period/);
});

test('Kaufman adaptive average and efficiency ratio keep exact observed prefixes and warm-up', () => {
  const bars = [-4, -2, 0, -2, 0, 0, 0, 4, 0, -2].map((close, index) => ({
    time: index * 60 + (index >= 6 ? 180 : 0), open: close, high: close, low: close, close, volume: 1,
  }));
  const averages = [null, -3000000n, -1666667n, -1668054n, -1661111n, -922839n, -918998n, 1267223n, 1261948n, -187807n];
  const ratios = [null, null, 100000000n, 0n, 0n, 100000000n, 0n, 100000000n, 0n, 100000000n];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.kaufmanAdaptiveMovingAverage(2, bars.slice(0, end)), averages.slice(0, end));
    assert.deepEqual(core.kaufmanEfficiencyRatio(2, bars.slice(0, end)), ratios.slice(0, end));
  }
  assert.equal(core.kaufmanAdaptiveMovingAverage(3, bars).at(-1), 1091786n);
  assert.equal(core.kaufmanEfficiencyRatio(3, bars).at(-1), 20000000n);
  assert.throws(() => core.kaufmanEfficiencyRatio(0, bars), /indicator period/);
});

test('Gann box levels preserve signed prices, time partitions and validation in Wasm', () => {
  const start = { time: -9, ticks: -13 };
  const end = { time: 0, ticks: 13 };
  assert.deepEqual(core.gannBoxLevels({ start, end, divisions: 4 }), [
    start, { time: -7, ticks: -7 }, { time: -4, ticks: 0 }, { time: -2, ticks: 7 }, end,
  ]);
  assert.deepEqual(core.gannBoxLevels({ start: { ...start, ticks: 13 }, end: { ...end, ticks: -13 }, divisions: 2 }),
    [{ time: -9, ticks: 13 }, { time: -4, ticks: 0 }, { time: 0, ticks: -13 }]);
  assert.throws(() => core.gannBoxLevels({ start, end, divisions: 3 }), /2, 4, or 8/);
  assert.throws(() => core.gannBoxLevels({ start, end: { ...end, time: -2 }, divisions: 8 }), /at least one second/);
  assert.throws(() => core.gannBoxLevels({ start, end: { ...end, ticks: 2e15 + 1 }, divisions: 8 }), /within/);
});

test('daily floor pivots use only the preceding observed UTC day and exact signed levels', () => {
  const bars = [[-30, 0, -6, -4], [-1, 3, -4, 0], [0, 10, 2, 8], [43200, 12, 1, 11], [259200, 110, 90, 95]]
    .map(([time, high, low, close]) => ({ time, high, low, close, open: close, volume: 1 }));
  const early = { priorCloseAt: -1, pivot: -1000000n, supportOne: -5000000n, supportTwo: -10000000n,
    resistanceOne: 4000000n, resistanceTwo: 8000000n };
  const later = { priorCloseAt: 43200, pivot: 8000000n, supportOne: 4000000n, supportTwo: -3000000n,
    resistanceOne: 15000000n, resistanceTwo: 19000000n };
  assert.deepEqual(core.dailyFloorPivots(bars, [-1, 0, 10, 86400, 172800, 259200]),
    [null, early, early, later, later, later]);
  assert.equal(core.dailyFloorPivots(bars, [345600])[0].pivot, 98333333n);
  assert.throws(() => core.dailyFloorPivots(bars, [86400, 0]), /ordered in-range UTC/);
  const exact = [{ time: 0, open: 0, high: 1, low: 0, close: 0, volume: 1 }];
  assert.equal(core.dailyFloorPivots(exact, [86400])[0].resistanceOne, 666667n);
});

test('Elder Force Index and Chaikin Volatility keep signed, wide and unavailable values in Wasm', () => {
  const bars = [[0, 1, 2, 0, 1, 1], [60, 1, 4, 0, 3, 2], [120, 3, 4, -2, -1, 1],
    [300, -1, 3, -1, 2, 3], [360, 2, 3, 1, 2, 0], [420, 2, 5, 1, 2, 2]].map(
      ([time, open, high, low, close, volume]) => ({ time, open, high, low, close, volume }));
  assert.deepEqual(core.elderForceIndex(2, bars), [null, null, 0n, 6000000n, 2000000n, 666667n]);
  assert.deepEqual(core.chaikinVolatility(2, 2, bars), [null, null, null, 44444433n, -44444440n, -17094001n]);
  const wide = core.parseCsv('time,open,high,low,close,volume\n0,-2000000000,-1999999999.999999,-2000000000,-2000000000,0\n1,2000000000,2000000000,-2000000000,2000000000,2000000000');
  assert.equal(core.elderForceIndex(1, wide)[1], 8000000000000000000000000n);
  assert.equal(core.chaikinVolatility(1, 1, wide)[1], 399999999999999900000000n);
  assert.throws(() => core.chaikinVolatility(2, 0, bars), /indicator period/);
});

test('Vortex and Balance of Power preserve signed bars and wide exact ratios in Wasm', () => {
  const bars = [[0, -4, -2, -5, -3], [60, -3, 0, -4, -1], [240, 1, 3, 0, 0],
    [300, 0, 0, 0, 0], [360, 0, 0, 0, 0], [500, 0, 2, -2, 0]].map(([time, open, high, low, close]) => ({
    time, open: open / 1e6, high: high / 1e6, low: low / 1e6, close: close / 1e6, volume: 1,
  }));
  assert.deepEqual(core.vortexIndicator(2, bars), [null, null, { positive: 1500000n, negative: 250000n },
    { positive: 1750000n, negative: 750000n }, null, { positive: 500000n, negative: 500000n }]);
  assert.deepEqual(core.balanceOfPower(bars), [333333n, 500000n, -333333n, null, null, 0n]);
  const wide = core.parseCsv('time,open,high,low,close,volume\n0,0,2000000000,-2000000000,0,1\n60,0,0.000001,0,0,1');
  assert.deepEqual(core.vortexIndicator(1, wide)[1], { positive: 2000000000000001000000n, negative: 2000000000000000000000n });
  assert.throws(() => core.vortexIndicator(1, [...bars].reverse()), /later than the previous/);
});

test('Gann fan bridge retains nine signed crossings and full exact tick precision', () => {
  const endpoints = (start, end) => ({ start: { time: 0, ticks: start }, end: { time: 120, ticks: end } });
  const fan = core.gannFanLevels(endpoints(-1000000, 1000000));
  assert.deepEqual(fan.map(({ priceUnits, timeUnits }) => [priceUnits, timeUnits]),
    [[1, 8], [1, 4], [1, 3], [1, 2], [1, 1], [2, 1], [3, 1], [4, 1], [8, 1]]);
  assert.deepEqual(fan.map(row => row.ticks), [-750000n, -500000n, -333333n, 0n, 1000000n, 3000000n, 5000000n, 7000000n, 15000000n]);
  assert.equal(core.gannFanLevels(endpoints(-1, -2))[3].ticks, -2n);
  assert.equal(core.gannFanLevels(endpoints(-2e15, 2e15))[8].ticks, 30000000000000000n);
  assert.throws(() => core.gannFanLevels(endpoints(0, 0)), /two different prices/);
});

test('monthly returns bridge preserves UTC windows, exact closes and wide signed returns', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-monthly-returns.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const utc = value => Date.parse(value) / 1000;
  const run = cutoff => core.monthlyReturns(bars, 2024, 2024, utc(cutoff));
  const early = run('2024-01-15T16:00:00Z');
  assert.deepEqual(early[0], { year: 2024, month: 1, window: 'month-to-date',
    prior: { at: bars[0].time, ticks: 80000000n }, current: { at: bars[1].time, ticks: 90000000n }, percent: 12500000n });
  assert.deepEqual(early[1], { year: 2024, month: 2, window: 'future', prior: null, current: null, percent: null });
  const late = run('2024-12-31T23:59:59Z');
  assert.deepEqual(late.map(row => row.percent),
    [25000000n, -25000000n, null, null, -100000000n, null, 0n, -200000000n, 100000000n, null, null, null]);
  assert.equal(late[5].prior.ticks, 0n);
  assert.deepEqual(run('2024-01-15T16:00:00Z'), early);
  assert.throws(() => core.monthlyReturns(bars, 1, 31, 0), /30 consecutive/);
  assert.throws(() => core.monthlyReturns([...bars].reverse(), 2024, 2024, 0), /later than the previous/);
  const wide = core.parseCsv(['time,open,high,low,close,volume',
    '2023-12-01,0.000001,0.000001,0.000001,0.000001,0',
    '2024-01-01,2000000000,2000000000,2000000000,2000000000,0'].join('\n'));
  assert.equal(core.monthlyReturns(wide, 2024, 2024, utc('2024-01-01'))[0].percent, 199999999999999900000000n);
});

test('subscription rights keep the fractional entitlement, whole exercise and exact cash requirement in Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, holdings, reports] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-rights-holdings.csv'), fixture('synthetic-subscription-rights.csv'),
  ]);
  const time = label => '2025-06-02T' + label + 'Z';
  const run = (effective, known, held = holdings) => core.portfolioRightsAsOf(membership, held, reports, time(effective), time(known));
  assert.deepEqual(run('14:40:00', '14:14:59'), []);
  const initial = run('14:40:00', '14:49:00');
  assert.equal(initial[0].phase, 'open');
  assert.equal(initial[0].terms.subscriptionPrice, 19250000n);
  assert.deepEqual(initial[0].entitlement.exactShares, { numerator: 10n, denominator: 3 });
  assert.equal(initial[0].entitlement.fullSubscriptionCost, 57750000n);
  assert.equal(run('14:55:00', '14:56:59')[0].phase, 'expired');
  const revised = run('15:00:00', '14:58:00')[0];
  assert.equal(revised.terms.currency, 'EUR');
  assert.equal(revised.entitlement.subscribableShares, 4n);
  assert.equal(revised.entitlement.fullSubscriptionCost, 80500004n);
  const cancelled = run('15:00:00', '15:03:00')[0];
  assert.equal(cancelled.phase, 'cancelled');
  assert.equal(cancelled.terms, null);
  assert.equal(cancelled.entitlement, null);
  assert.equal(run('14:40:00', '14:49:00', holdings.split(/\r?\n/)[0])[0].entitlement, null);
  assert.deepEqual(run('14:40:00', '14:49:00'), initial);
});


test('subscription exercise reports preserve dated allocations, cash revisions and request-time capacity in Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, holdings, rights, exercises] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-rights-holdings.csv'), fixture('synthetic-subscription-rights.csv'),
    fixture('synthetic-rights-exercises.csv'),
  ]);
  const time = label => '2025-06-02T' + label + 'Z';
  const run = (effective, known) => core.portfolioRightsExercisesAsOf(membership, holdings, rights, exercises, time(effective), time(known));
  assert.deepEqual(run('14:54:00', '14:44:59'), []);
  const requested = run('14:50:00', '14:51:59')[0];
  assert.equal(requested.stage, 'requested');
  assert.equal(requested.basicCapacity, 3n);
  assert.equal(requested.settlement, null);
  const allocated = run('14:54:00', '14:56:59')[0];
  assert.equal(allocated.stage, 'allocated');
  assert.deepEqual(allocated.allocation, { shares: 2n, currency: 'USD', unitPrice: 19250000n });
  assert.equal(allocated.settlement, null);
  const first = run('14:54:00', '14:57:00');
  assert.deepEqual(first[0].settlement, { shares: 2n, cashPaid: 38500000n, cashVariance: 0n });
  const revised = run('15:00:00', '14:59:00');
  assert.deepEqual(revised[0].settlement, { shares: 2n, cashPaid: 39000001n, cashVariance: 500001n });
  assert.equal(revised[0].basicCapacity, 3n);
  assert.equal(revised[1].assessment, 'outside-window');
  assert.equal(revised[1].basicCapacity, null);
  assert.deepEqual(run('14:59:59', '15:02:00'), revised);
  const cancelled = run('15:00:00', '15:02:00')[0];
  assert.equal(cancelled.stage, 'cancelled');
  assert.equal(cancelled.settlement, null);
  assert.deepEqual(run('14:54:00', '14:57:00'), first);
});


test('subscription settlement journal keeps exact signed changes and balances by asset in Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, rights, exercises] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-subscription-rights.csv'), fixture('synthetic-rights-journal.csv'),
  ]);
  const time = label => '2025-06-02T' + label + 'Z';
  const run = (effective, known) => core.portfolioRightsSettlementJournal(membership, rights, exercises, time(effective), time(known));
  assert.deepEqual(run('14:54:00', '14:56:59'), []);
  const original = run('14:54:00', '14:57:00');
  const all = run('15:00:00', '15:02:00');
  assert.deepEqual(all.map(row => [row.asset.currency ?? 'shares', row.delta, row.balance]), [
    ['shares', 2n, 2n], ['USD', -38500000n, -38500000n], ['USD', -500001n, -39000001n],
    ['shares', -1n, 1n], ['USD', 39000001n, 0n], ['EUR', -20125001n, -20125001n],
    ['shares', -1n, 0n], ['EUR', 20125001n, 0n],
  ]);
  assert.equal(all[5].exerciseId, 'EX-A');
  assert.equal(all[5].stage, 'settled');
  assert.equal(all[7].stage, 'cancelled');
  assert.deepEqual(run('14:59:59', '15:02:00'), all.slice(0, 6));
  assert.deepEqual(run('15:00:00', '15:01:59'), all.slice(0, 6));
  assert.deepEqual(run('14:54:00', '14:57:00'), original);
});


test('capital returns separate cash from basis at each independent cutoff in Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, holdings, returns, basis] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-rights-holdings.csv'), fixture('synthetic-capital-returns.csv'),
    fixture('synthetic-capital-return-basis.csv'),
  ]);
  const time = label => '2025-06-02T' + label + 'Z';
  const run = (effective, known, basisReports = basis) =>
    core.portfolioCapitalReturnsAsOf(membership, holdings, returns, basisReports, time(effective), time(known));
  assert.deepEqual(run('14:17:59', '14:49:00'), []);
  const pending = run('14:49:59', '14:49:00')[0];
  assert.equal(pending.state, 'receivable');
  assert.equal(pending.amount, 25000000n);
  assert.equal(pending.basis, null);
  const first = run('14:50:00', '14:49:00');
  assert.equal(first[0].basis.reduction, 25000000n);
  assert.equal(first[0].basis.remaining, 5000000n);
  assert.equal(run('14:50:00', '14:55:00')[0].basis.excess, 15000000n);
  const revised = run('15:00:00', '15:01:59')[0];
  assert.equal(revised.currency, 'EUR');
  assert.equal(revised.entitledShares, 8);
  assert.equal(revised.amount, 24000008n);
  assert.equal(revised.basis, null);
  assert.equal(run('15:00:00', '15:02:00')[0].basis.excess, 15875007n);
  assert.equal(run('15:00:00', '15:04:00')[0].state, 'no-payment');
  assert.equal(run('14:50:00', '14:49:00', '')[0].basis, null);
  assert.deepEqual(run('14:50:00', '14:49:00'), first);
});


test('capital return comparisons preserve separate currencies and unavailable values in Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, holdings, returns, basis] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-rights-holdings.csv'), fixture('synthetic-capital-returns.csv'),
    fixture('synthetic-capital-return-basis.csv'),
  ]);
  const cutoff = (effective, known) => ({ effectiveAt: '2025-06-02T' + effective + 'Z', knownAt: '2025-06-02T' + known + 'Z' });
  const run = (before, after, basisReports = basis) =>
    core.comparePortfolioCapitalReturns(membership, holdings, returns, basisReports, before, after);
  const pending = cutoff('14:49:59', '14:49:00');
  const old = cutoff('14:50:00', '14:49:00');
  const revised = cutoff('15:00:00', '15:02:00');
  assert.deepEqual(run(pending, old)[0].change, { receivable: -25000000n, cash: 25000000n, basisReduction: 25000000n, aboveBasis: 0n });
  const [eur, usd] = run(old, revised);
  assert.equal(eur.actionId, 'ALFA-ROC');
  assert.equal(eur.listingId, 'ALFA-001');
  assert.equal(eur.currency, 'EUR');
  assert.equal(eur.baseline.currency, 'USD');
  assert.equal(eur.comparison.currency, 'EUR');
  assert.deepEqual(eur.change, { receivable: 0n, cash: 24000008n, basisReduction: 8125001n, aboveBasis: 15875007n });
  assert.deepEqual(usd.change, { receivable: 0n, cash: -25000000n, basisReduction: -25000000n, aboveBasis: 0n });
  assert.equal(run(revised, old)[0].change.cash, -24000008n);
  const unknown = run(cutoff('15:00:00', '15:01:59'), revised)[0];
  assert.equal(unknown.change.cash, 0n);
  assert.equal(unknown.change.basisReduction, null);
  assert.equal(unknown.comparisonAmounts.basisReduction, 8125001n);
  assert.equal(run(old, revised, '')[0].change.basisReduction, null);
  const absent = cutoff('14:17:59', '14:49:00');
  assert.deepEqual(run(absent, absent), []);
  assert.equal(run(absent, pending)[0].baseline, null);
  assert.throws(() => run({ ...old, knownAt: '2025-06-02T14:49:60Z' }, revised), /portfolio cutoffs/);
});

test('successor share bridge keeps exact quantities and absence at both cutoffs', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, holdings, terms] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-portfolio-holdings.csv'), fixture('synthetic-successor-shares.csv'),
  ]);
  const time = label => '2025-06-02T' + label + 'Z';
  const query = (effective, known) => core.portfolioSuccessorSharesAsOf(membership, holdings, terms, time(effective), time(known));
  assert.deepEqual(query('14:29:59', '15:00:00'), []);
  assert.deepEqual(query('14:30:00', '14:34:59'), []);
  assert.equal(query('14:30:00', '14:36:59')[0].terms, null);
  const offer = query('14:48:59', '14:55:00')[0];
  assert.equal(offer.terms.listing, 'BETA-002');
  assert.equal(offer.state, 'receivable');
  assert.deepEqual(offer.successorShares, { numerator: 10n, denominator: 3 });
  assert.equal(query('14:49:00', '14:55:00')[0].state, 'delivered');
  assert.equal(query('14:59:59', '14:57:00')[0].terms.deliverAt, null);
  const revised = query('15:00:00', '15:00:00')[0];
  assert.equal(revised.terms.listing, 'ALFA-001');
  assert.equal(revised.entitledShares, 8);
  assert.deepEqual(revised.successorShares, { numerator: 6n, denominator: 1 });
  assert.equal(query('15:00:00', '15:02:00')[0].state, 'no-distribution');
});

test('successor delivery ledger transports signed rational changes and both cutoffs exactly', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, holdings, terms] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-portfolio-holdings.csv'), fixture('synthetic-successor-shares.csv'),
  ]);
  const time = label => '2025-06-02T' + label + 'Z';
  const run = (effective, known, csv = terms) => core.portfolioSuccessorDeliveryLedger(membership, holdings, csv, time(effective), time(known));
  assert.deepEqual(run('15:00:00', '14:48:59'), []);
  const original = run('15:00:00', '14:55:00');
  const all = run('15:00:00', '15:02:00');
  assert.deepEqual(all.map(row => [row.successor, row.delta.numerator, row.delta.denominator, row.balance.numerator]), [
    ['BETA-002', 10n, 3, 10n], ['BETA-002', -10n, 3, 0n], ['ALFA-001', 6n, 1, 6n], ['ALFA-001', -6n, 1, 0n],
  ]);
  assert.equal(all[2].positionObservedAt, Date.parse(time('14:58:00')) / 1000);
  assert.deepEqual(run('15:00:00', '14:55:00'), original);
  const large = terms.split(/\r?\n/).slice(0, 2).join('\n').replace(',1,3', ',1,999983')
    + '\nDEMO-BASKET,BETA-001,BETA-DELIST,BETA-002,2025-06-02T14:50:00Z,2025-06-02T14:49:00Z,1,999979\n';
  const [first, revision] = run('14:49:00', '14:50:00', large);
  assert.deepEqual(first.delta, { numerator: 10n, denominator: 999983 });
  assert.deepEqual(revision.delta, { numerator: 40n, denominator: 999983 * 999979 });
});

test('spin-off basis allocations retain every millionth across cutoff revisions in Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, holdings, reports, terms] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-portfolio-holdings.csv'),
    fixture('synthetic-portfolio-spin-offs.csv'), fixture('synthetic-spin-off-basis-terms.csv'),
  ]);
  const time = label => '2025-06-02T' + label + 'Z';
  const beta = (effective, known) => core.portfolioSpinOffBasisAsOf(membership, holdings, reports, terms,
    time(effective), time(known)).find(row => row.id === 'BETA-UNIT');
  assert.equal(beta('14:40:00', '14:27:59').state, 'missing-terms');
  assert.equal(beta('14:52:00', '14:52:00').state, 'awaiting-distribution');
  const first = beta('14:40:00', '14:49:59');
  assert.equal(first.terms.currency, 'USD');
  assert.deepEqual(first.allocation, { retainedParentBasis: 750000003n, childBasis: 250000001n });
  const revised = beta('14:55:00', '14:58:00');
  assert.equal(revised.terms.currency, 'EUR');
  assert.equal(revised.terms.childBasisFraction, 250000n);
  assert.deepEqual(revised.allocation, { retainedParentBasis: 900000001n, childBasis: 300000001n });
  assert.equal(revised.allocation.retainedParentBasis + revised.allocation.childBasis, revised.terms.originalParentBasis);
  assert.equal(beta('14:55:00', '15:02:00').allocation, null);
  assert.deepEqual(beta('14:40:00', '14:49:59'), first);
});

test('spin-off cash in lieu preserves exact fractional settlements and revisions in Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, holdings, reports, terms] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-portfolio-holdings.csv'),
    fixture('synthetic-portfolio-spin-offs.csv'), fixture('synthetic-spin-off-cash-terms.csv'),
  ]);
  const time = label => '2025-06-02T' + label + 'Z';
  const at = (effective, known) => core.portfolioSpinOffCashAsOf(membership, holdings, reports, terms,
    time(effective), time(known));
  const cash = (effective, known) => at(effective, known).find(row => row.id === 'BETA-UNIT');
  assert.equal(cash('14:25:00', '14:23:59').state, 'missing-terms');
  assert.equal(cash('14:48:00', '14:48:00').amount, 1000000n);
  const revised = cash('14:52:00', '14:52:00');
  assert.equal(revised.state, 'receivable');
  assert.equal(revised.terms.currency, 'EUR');
  assert.deepEqual(revised.fractionalShares, { numerator: 2n, denominator: 3 });
  assert.equal(revised.amount, 4000000n);
  assert.equal(cash('14:55:00', '14:58:00').amount, 2000000n);
  const wholeShares = at('14:55:00', '14:58:00').find(row => row.id === 'ALFA-UNIT');
  assert.equal(wholeShares.state, 'no-payment');
  assert.equal(wholeShares.amount, 0n);
  assert.equal(cash('14:55:00', '14:59:00').state, 'no-payment');
  assert.equal(cash('14:55:00', '15:00:00').amount, 1n);
  assert.equal(cash('14:55:00', '15:02:00').amount, 0n);
});

test('the portfolio spin-off bridge preserves fractional shares and point-in-time evidence', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const [membership, holdings, reports] = await Promise.all([
    fixture('synthetic-universe.csv'), fixture('synthetic-portfolio-holdings.csv'), fixture('synthetic-portfolio-spin-offs.csv'),
  ]);
  const utc = time => '2025-06-02T' + time + 'Z';
  const at = (effective, known) => core.portfolioSpinOffsAsOf(membership, holdings, reports, utc(effective), utc(known));
  const beta = (effective, known) => at(effective, known).find(row => row.id === 'BETA-UNIT');
  assert.deepEqual(at('14:20:00', '14:16:59'), []);
  assert.deepEqual(beta('14:40:00', '14:49:59').childShares, { numerator: 10n, denominator: 3 });
  assert.equal(beta('14:40:00', '14:50:00').state, 'receivable');
  const revised = beta('14:55:00', '14:58:00');
  assert.equal(revised.state, 'distributed');
  assert.equal(revised.entitledParentShares, 8);
  assert.equal(revised.positionObservedAt, Date.parse(utc('14:58:00')) / 1000);
  assert.deepEqual(revised.childShares, { numerator: 16n, denominator: 3 });
  assert.equal(beta('14:55:00', '15:02:00').state, 'no-distribution');
  const query = csv => core.portfolioSpinOffsAsOf(membership, csv, reports, utc('14:20:00'), utc('14:20:00'))[0];
  const missing = holdings.replace('14:06:00Z,2025-06-02T14:06:00Z,10', '14:20:00Z,2025-06-02T14:20:00Z,10');
  assert.equal(query(missing).state, 'unknown-position');
  assert.equal(query(missing).childShares, null);
  assert.deepEqual(query(holdings.replace('14:06:00Z,10,USD', '14:06:00Z,0,USD')).childShares,
    { numerator: 0n, denominator: 1 });
});

test('universe comparison preserves raw observations and both membership sets in Wasm', async () => {
  const path = name => new URL('../crates/core/tests/fixtures/synthetic-universe' + name + '.csv', import.meta.url);
  const [membership, prices] = await Promise.all([readFile(path(''), 'utf8'), readFile(path('-prices'), 'utf8')]);
  const utc = minute => '2025-06-02T14:' + minute + 'Z';
  const cutoff = (effective, known) => ({ effective: utc(effective), known: utc(known) });
  const compare = (before, after) => core.compareUniverseRanks(membership, prices, utc('00:00'), before, after);
  const early = compare(cutoff('05:00', '05:00'), cutoff('10:00', '11:59'));
  assert.equal(early[1].before.membership, null);
  assert.equal(early[1].after.membership.changeId, 'BETA-JOIN');
  assert.equal(early[1].after.current, null);
  assert.equal(early[1].after.baseline.ticks, 50000000n);
  const revised = compare(cutoff('10:00', '12:00'), cutoff('10:00', '16:00'));
  assert.deepEqual(revised.map(row => row.rankMove), [1, -1]);
  assert.equal(revised[1].before.returnUnits, 120000n);
  assert.equal(revised[1].after.returnUnits, 10000n);
  assert.equal(revised[1].before.current.observedAt, Date.parse(utc('12:00')) / 1000);
  const delist = compare(cutoff('20:00', '25:00'), cutoff('45:00', '45:00'));
  assert.deepEqual(delist.map(row => row.listingId), ['BETA-001', 'BETA-002']);
  assert.equal(delist[0].after.membership.state, 'delisted');
  assert.equal(delist[1].after.baseline, null);
  assert.equal(delist[1].after.current.ticks, 75000000n);
});

test('the regression channel fits exact observed anchors and ignores the number of missing intervals', () => {
  const from = 1735689600;
  const source = [[0, 900], [60, 1], [180, 3], [240, 2], [480, 6], [600, -300]];
  const bars = core.parseCsv(['time,open,high,low,close,volume', ...source.map(([offset, close]) =>
    [from + offset, close, close, close, close, 1].join(','))].join('\n'));
  const fit = { observations: 4, startTicks: 900000n, endTicks: 5100000n, residualTicks: 1700000n };
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.regressionChannel(from + 60, from + 480, bars.slice(0, end)), end < 5 ? null : fit);
  assert.equal(core.regressionChannel(from + 61, from + 480, bars), null);
  assert.throws(() => core.regressionChannel(from + 480, from + 60, bars), /increasing UTC anchors/);
  const flat = source.map(([offset]) => ({ time: from + offset, open: -2, high: -2, low: -2, close: -2, volume: 0 }));
  assert.deepEqual(core.regressionChannel(from + 60, from + 480, flat),
    { observations: 4, startTicks: -2000000n, endTicks: -2000000n, residualTicks: 0n });
  const maximum = Array.from({ length: 100000 }, (_, index) => {
    const price = index < 50000 ? -2e9 : 2e9;
    return { time: from + index, open: price, high: price, low: price, close: price, volume: 0 };
  });
  const full = core.regressionChannel(from, from + 99999, maximum);
  assert.equal(full.observations, 100000);
  assert.ok(full.startTicks < -2000000000000000n && full.endTicks > 2000000000000000n);
});

test('risk/reward uses exact signed levels and wide ratios through the Wasm drawing interface', () => {
  const result = (riskTicks, rewardTicks, rewardPerRiskMicros) => ({ riskTicks, rewardTicks, rewardPerRiskMicros });
  assert.deepEqual(core.measureRiskReward('long', -2000001, -3000001, 999999),
    result(1000000n, 3000000n, 3000000n));
  assert.deepEqual(core.measureRiskReward('short', -2000000, -1500000, -3250000),
    result(500000n, 1250000n, 2500000n));
  assert.deepEqual(core.measureRiskReward('long', 0, -2000000, 1), result(2000000n, 1n, 1n));
  assert.throws(() => core.measureRiskReward('long', 0, 0, 1), /stop below/);
  assert.throws(() => core.measureRiskReward('short', 0, 1, 2), /target below/);
  const max = 2000000000000000;
  assert.equal(core.measureRiskReward('long', -max + 1, -max, max).rewardPerRiskMicros, 3999999999999999000000n);
});

test('anchored VWAP preserves signed typical prices and wide cumulative volume in Wasm', () => {
  const anchor = 1735689600;
  const bars = core.parseCsv(['time,open,high,low,close,volume',
    [anchor - 60, 100, 100, 100, 100, 9], [anchor, 0, 0, 0, 0, 0], [anchor + 60, 11, 14, 5, 11, 2],
    [anchor + 120, -4, 8, -7, -4, 1], [anchor + 180, 20, 20, 20, 20, 0],
    [anchor + 240, 7, 7, 7, 7, 3],
  ].map(row => typeof row === 'string' ? row : row.join(',')).join('\n'));
  const point = (price, cumulativeVolume) => ({ price, cumulativeVolume });
  const expected = [null, null, point(10000000n, 2000000n), point(6333333n, 3000000n),
    point(6333333n, 3000000n), point(6666667n, 6000000n)];
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.anchoredVwap(anchor, bars.slice(0, end)), expected.slice(0, end));
  assert.deepEqual(core.anchoredVwap(anchor + 1, bars), Array(bars.length).fill(null));
  const heavy = Array.from({ length: 5000 }, (_, index) => ({
    time: anchor + index, open: -2e9, high: -2e9, low: -2e9, close: -2e9, volume: 2e9,
  }));
  assert.deepEqual(core.anchoredVwap(anchor, heavy).at(-1), point(-2000000000000000n, 10000000000000000000n));
});

test('close swings preserve the confirmation time, earliest tie and exact source close in Wasm', () => {
  const from = 1735689600;
  const observations = [[0, '0'], [1, '0.000005'], [2, '0.000005'], [3, '0'], [4, '-1'],
    [6, '10'], [7, '-0.000003'], [8, '-0.000003'], [9, '4'], [10, '2']];
  const bars = core.parseCsv(['time,open,high,low,close,volume',
    ...observations.map(([offset, price]) => [from + offset * 60, price, price, price, price, 1].join(',')),
  ].join('\n'));
  const point = (pivot, confirmed, close, side) =>
    ({ pivotAt: from + pivot * 60, confirmedAt: from + confirmed * 60, close, side });
  const expected = [null, null, point(1, 2, 5n, 'high'), null, null, null, null,
    point(7, 8, -3n, 'low'), null, point(9, 10, 4000000n, 'high')];
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.confirmedCloseSwings(1, 1, 60, bars.slice(0, end)), expected.slice(0, end));
  assert.throws(() => core.confirmedCloseSwings(1, 1001, 60, bars), /1–1,000/);
  assert.throws(() => core.confirmedCloseSwings(1, 1, 0, bars), /positive interval/);
});

test('confirmed swing deque agrees with direct scans across different window lengths', () => {
  const from = 1735689600;
  const values = Array.from({ length: 230 }, (_, index) => {
    const close = (17 * index * index + 31 * index) % 11 - 5;
    const at = from + (index + Math.floor(index / 37)) * 60;
    return [at, close, close, close, close, 1].join(',');
  });
  const bars = core.parseCsv(['time,open,high,low,close,volume', ...values].join('\n'));
  for (const [left, right] of [[1, 1], [2, 5], [6, 2], [7, 7]]) {
    const expected = bars.map((end, index) => {
      const first = index - left - right;
      if (first < 0 || end.time - bars[first].time !== (left + right) * 60) return null;
      const window = bars.slice(first, index + 1);
      const closes = window.map(bar => bar.close);
      const pivot = window[left];
      const side = closes.indexOf(Math.max(...closes)) === left ? 'high' :
        closes.indexOf(Math.min(...closes)) === left ? 'low' : null;
      return side === null ? null : {
        pivotAt: pivot.time, confirmedAt: end.time, close: BigInt(pivot.close) * 1000000n, side,
      };
    });
    assert.deepEqual(core.confirmedCloseSwings(left, right, 60, bars), expected);
  }
});

test('drawdown returns exact peak price and time without looking past each observed prefix', () => {
  const from = 1735689600;
  const prices = [-1, 0, 3, 2, 3, -1, 0, 4, 3];
  const bars = core.parseCsv(['time,open,high,low,close,volume', ...prices.map((price, index) =>
    [from + index * 60, price, price, price, price, 1].join(','))].join('\n'));
  const point = (index, peak, percent) => ({ peakAt: from + index * 60, peakClose: peak, percent });
  const expected = [null, null, point(2, 3000000n, 0n), point(2, 3000000n, -33333333n),
    point(2, 3000000n, 0n), null, point(2, 3000000n, -100000000n),
    point(7, 4000000n, 0n), point(7, 4000000n, -25000000n)];
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.observedDrawdown(bars.slice(0, end)), expected.slice(0, end));
});

test('close distributions keep signed quartiles exact and emit only completed prefixes', () => {
  const from = 1735689600;
  const ticks = [7, -5, -2, 0, 7, 1, -1, 4, 4];
  const times = ticks.map((_, index) => from + index * 60 + (index >= 4 ? 600 : 0));
  const bars = core.parseCsv(['time,open,high,low,close,volume', ...ticks.map((value, index) => {
    const price = (value / 1e6).toFixed(6);
    return [times[index], price, 1, -1, price, 1].join(',');
  })].join('\n'));
  const expected = [
    { firstAt: times[0], lastAt: times[3], minimum: -5n, lowerQuartile: -3n,
      median: -1n, upperQuartile: 2n, maximum: 7n },
    { firstAt: times[4], lastAt: times[7], minimum: -1n, lowerQuartile: 1n,
      median: 3n, upperQuartile: 5n, maximum: 7n },
  ];
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.observedCloseDistributions(bars.slice(0, end), 4), expected.slice(0, Math.floor(end / 4)));
  assert.throws(() => core.observedCloseDistributions(bars, 1), /2–10,000/);
});

test('per-pane rebased changes preserve wide values and earlier observation prefixes in Wasm', () => {
  const from = 1735689600;
  const observations = [[0, '1'], [60, '0.000001'], [120, '2000000000'], [240, '0']];
  const bars = core.parseCsv(['time,open,high,low,close,volume',
    ...observations.map(([offset, price]) => [from + offset, price, price, price, price, 1].join(',')),
  ].join('\n'));
  const expected = [null, 0n, 199999999999999900000000n, -100000000n];
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.rebasedPercentChanges(from + 60, bars.slice(0, end)), expected.slice(0, end));
  assert.deepEqual(core.rebasedPercentChanges(from + 180, bars), [null, null, null, null]);
  assert.deepEqual(core.rebasedPercentChanges(from + 240, bars), [null, null, null, null]);
  assert.throws(() => core.rebasedPercentChanges(from + 0.5, bars), /whole UTC second/);
  const halfTicks = core.parseCsv(['time,open,high,low,close,volume',
    ...['200', '200.000001', '199.999999'].map((price, index) =>
      [from + index * 60, price, price, price, price, 1].join(',')),
  ].join('\n'));
  assert.deepEqual(core.rebasedPercentChanges(from, halfTicks), [0n, 1n, -1n]);
});

test('close changes preserve signed ticks and observed prefixes across the Wasm boundary', () => {
  const observations = [[0, '-2000000000'], [1, '2000000000'], [2, '2000000000'],
    [4, '-1'], [5, '-0.999999'], [6, '-1']];
  const bars = core.parseCsv(['time,open,high,low,close,volume',
    ...observations.map(([offset, price]) => [1735689600 + 60 * offset, price, price, price, price, 1].join(',')),
  ].join('\n'));
  const expected = [null, 4000000000000000n, 0n, null, 1n, -1n];
  for (let end = 0; end <= bars.length; end++)
    assert.deepEqual(core.closeChanges(60, bars.slice(0, end)), expected.slice(0, end));
  assert.throws(() => core.closeChanges(0, bars), /positive whole-second/);
  assert.throws(() => core.closeChanges(60, [bars[0], bars[0]]), /later than the previous bar/);
});

test('paper replay and each walk-forward candidate compile in their own formula function scope', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-backtest-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, bars, trades] = await Promise.all([fixture('sessions'), fixture('bars'), fixture('trades')]);
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' },
    fastWindow: '2', slowWindow: '3', targetShares: '6', participation: '1000',
    slippage: '0', limitBuffer: '2000', maxWait: '3',
  };
  const cutoffs = { effective: '2025-04-03T14:11:10Z', known: '2025-04-03T14:11:10Z', config };
  const functions = [{ name: 'gate', parameters: ['x'], body: 'x >= 13' }];
  const query = { ...cutoffs, entry: 'gate(close)', exit: 'close <= 10', functions };
  const replay = (source, tape) => core.formulaBacktest('DEMO:SMA', calendar, bars, tape, 60, source);
  core.validateFormulaStrategy(1, query.entry, query.exit, config, functions);
  assert.throws(() => core.validateFormulaStrategy(1, query.entry, query.exit, config), /Unknown formula field or function/);
  const packageText = serializeFormulaStrategy({ languageVersion: 1, source: 'bars', ...query });
  assert.equal(JSON.parse(packageText).packageVersion, 2);
  assert.equal(serializeFormulaStrategy(parseFormulaStrategy(packageText, core)), packageText);
  const invalidPackage = JSON.parse(packageText);
  invalidPackage.functions[0].body = 'x + close';
  assert.throws(() => parseFormulaStrategy(JSON.stringify(invalidPackage), core), /explicit parameter/);
  assert.equal(replay(query, trades).backtest.ledger.receipts.at(-1).sourceId, 'TRADE-9007199254741000');
  assert.deepEqual(replay(query, ''), replay({ ...query, functions: undefined, entry: 'close >= 13' }, ''));

  const folds = core.formulaWalk('DEMO:SMA', calendar, bars, '', 60, { ...cutoffs,
    trainingBars: 6, testBars: 2, candidates: [
      { id: 'Late', entry: query.entry, exit: query.exit, functions },
      { id: 'Rising', entry: query.entry, exit: query.exit,
        functions: [{ name: 'gate', parameters: ['x'], body: 'x >\n lag(x, 1)' }] },
    ] });
  assert.deepEqual(folds[0].scores.map(score => [score.id, score.equity]), [['Rising', 1003400000n], ['Late', 997800000n]]);
  assert.equal(folds[0].testScore.equity, 997400000n);

  const boundedLibrary = Array.from({ length: 16 }, (_, index) => ({
    name: 'f' + index, parameters: ['x'], body: 'x'.padEnd(2048),
  }));
  const large = core.formulaWalk('DEMO:SMA', calendar.trimEnd().concat('\n').padEnd(1024 * 1024),
    bars.trimEnd().concat('\n').padEnd(8 * 1024 * 1024), trades.trimEnd().concat('\n').padEnd(8 * 1024 * 1024), 60, {
      ...cutoffs, trainingBars: 6, testBars: 2, candidates: Array.from({ length: 5 }, (_, index) => ({
        id: 'large-' + index, entry: 'f0(close) >= 13', exit: 'close <= 10', functions: boundedLibrary,
      })),
    });
  assert.equal(large[0].scores.length, 5);
});

test('custom formula functions run across the Wasm boundary in the supplied scope only', async () => {
  const fixture = await readFile(new URL('../crates/core/tests/fixtures/synthetic-formula-bars.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(fixture);
  const functions = [
    { name: 'gap', parameters: ['x'], body: 'if(x == 11, x / 0,\n x)' },
    { name: 'smooth', parameters: ['x'], body: 'ema(gap(x), 2)' },
  ];
  const expected = core.evaluateFormula('ema(if(close == 11, close / 0, close), 2)', bars);
  assert.deepEqual(core.evaluateFormula('smooth(close)', bars, functions), expected);
  assert.deepEqual(core.evaluateFormula('smooth(close)', bars.slice(0, 5), functions).values, expected.values.slice(0, 5));
  assert.throws(() => core.evaluateFormula('smooth(close)', bars), /Unknown formula field or function/);
  assert.throws(() => core.evaluateFormula('smooth(close)', bars, functions.toReversed()), /Unknown formula field or function/);
  assert.throws(() => core.evaluateFormula('f(close)', bars, [{ name: 'f', parameters: ['x'], body: 'x + high' }]), /explicit parameter/);
  assert.deepEqual(core.evaluateFormula('smooth(close)', bars, functions), expected);
});

test('formula walk-forward freezes rankings, warms the winner and resets paper cash in Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-backtest-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, bars, trades] = await Promise.all([fixture('sessions'), fixture('bars'), fixture('trades')]);
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' },
    fastWindow: '2', slowWindow: '3', targetShares: '6', participation: '1000',
    slippage: '0', limitBuffer: '2000', maxWait: '3',
  };
  const candidates = [
    { id: 'Late', entry: 'close >= 13', exit: 'close <= 10' },
    { id: 'Rising', entry: 'close >\n lag(close, 1)', exit: 'close <= 10' },
  ];
  const query = { config, trainingBars: 6, testBars: 2, candidates,
    effective: '2025-04-03T14:11:00Z', known: '2025-04-03T14:11:00Z' };
  const run = (overrides, source = bars, tape = '') => core.formulaWalk('DEMO:SMA', calendar, source, tape, 60, { ...query, ...overrides });
  assert.deepEqual(run({ known: '2025-04-03T14:08:00Z' }), []);
  const first = run({ known: '2025-04-03T14:09:00Z' });
  const all = run({});
  assert.equal(all.length, 2);
  assert.deepEqual(first, all.slice(0, 1));
  const fold = first[0];
  assert.deepEqual(fold.scores.map(row => [row.id, row.equity]), [['Rising', 1003400000n], ['Late', 997800000n]]);
  assert.equal(fold.report.evaluations[0].entry, 1000000n);
  assert.equal(fold.report.backtest.marks[0].cash, 1000000000n);
  assert.equal(fold.testScore.equity, 997400000n);
  assert.equal(fold.testScore.turnover, 60000000n);
  const differentBars = bars.replace('T14:07:00Z,15,15,15,15,40', 'T14:07:00Z,13,13,13,13,40');
  const revised = run({}, differentBars)[0];
  assert.deepEqual(revised.scores, fold.scores);
  assert.equal(revised.testScore.equity, 1000000000n);
  assert.equal(run({}, bars, trades)[0].testScore.fills, 0);
  assert.throws(() => run({ candidates: [candidates[0], candidates[0]] }), /unique ASCII strategy IDs/);
  const lowest = { objective: 'lowest-drawdown', known: '2025-04-03T14:09:00Z' };
  const risk = run(lowest)[0];
  assert.deepEqual(risk.scores.map(row => [row.id, row.drawdown]), [['Late', 2200000n], ['Rising', 2600000n]]);
  assert.equal(risk.testScore.id, 'Late');
  assert.deepEqual(run(lowest, differentBars)[0].scores, risk.scores);
  assert.deepEqual(run({ ...lowest, objective: 'ending-equity' }), first);
  assert.deepEqual(run({ ...lowest, known: '2025-04-03T14:08:00Z' }), []);
  assert.throws(() => run({ objective: 'drawdown,ending-equity' }), /supported formula walk-forward objective/);
});

test('formula strategy packages round-trip versioned rules and exact settings through Rust validation', async () => {
  const sample = await readFile(new URL('../crates/core/tests/fixtures/synthetic-formula-strategy.mwstrategy.json', import.meta.url), 'utf8');
  assert.equal(serializeFormulaStrategy(parseFormulaStrategy(sample, core)), sample);
  const strategy = { languageVersion: 1, entry: 'close >= sma(close, 3)', exit: 'close <= 10', source: 'trades',
    config: {
      fastWindow: '2', slowWindow: '3', targetShares: '0006', participation: '1000', slippage: '10', limitBuffer: '2000', maxWait: '3',
      paper: { startingCash: '1000.000001', positionLimit: '+10', exposureLimit: '1200', feePerShare: '0.100001', feePerOrder: '-0' },
    },
  };
  const text = serializeFormulaStrategy(strategy);
  assert.equal(serializeFormulaStrategy(parseFormulaStrategy(text, core)), text);
  const change = (key, value) => {
    const manifest = JSON.parse(text);
    manifest[key] = value;
    return JSON.stringify(manifest);
  };
  assert.throws(() => parseFormulaStrategy(change('packageVersion', 2), core), /package version/);
  assert.throws(() => parseFormulaStrategy(change('languageVersion', 2), core), /language version/);
  assert.throws(() => parseFormulaStrategy(change('formulas', { entry: '1', exit: 'lag(close,-1)' }), core), /Exit formula:/);
  assert.throws(() => parseFormulaStrategy(change('account', { ...strategy.config.paper, startingCash: '1\n2' }), core), /Invalid numeric strategy setting/);
  assert.throws(() => parseFormulaStrategy(change('execution', { ...JSON.parse(text).execution, participation: '10001' }), core), /participation/);
  assert.throws(() => parseFormulaStrategy(text.padEnd(32769, ' '), core), /32 KiB/);
  assert.throws(() => parseFormulaStrategy(change('unknown', 1), core), /Invalid formula strategy package fields/);
});

test('formula-driven paper backtests audit missing signals and fill through the shared engine', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-backtest-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, bars, trades] = await Promise.all([fixture('sessions'), fixture('bars'), fixture('trades')]);
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' },
    fastWindow: '2', slowWindow: '3', targetShares: '6', participation: '1000',
    slippage: '0', limitBuffer: '2000', maxWait: '3',
  };
  const query = { config, effective: '2025-04-03T14:11:00Z', known: '2025-04-03T14:11:00Z',
    entry: 'if(close >= 13,\n 1, 0 / 0)', exit: 'close <= 10' };
  const run = (changes, tape = '') => core.formulaBacktest('DEMO:SMA', calendar, bars, tape, 60, { ...query, ...changes });
  const early = run({ known: '2025-04-03T14:05:00Z' });
  assert.deepEqual(early.evaluations[0], { at: 1743688860, barIndex: 0, entry: null, exit: 1000000n, decision: 'sell' });
  assert.equal(early.evaluations.at(-1).decision, 'buy');
  assert.equal(early.backtest.ledger.cash, 1000000000n);
  assert.deepEqual(early.backtest.ledger.receipts.map(row => row.id), ['SUBMIT-4']);
  const later = run({});
  assert.deepEqual(later.evaluations.slice(0, early.evaluations.length), early.evaluations);
  assert.equal(later.backtest.ledger.cash, 957800000n);
  const precise = run({ known: '2025-04-03T14:11:10Z' }, trades);
  assert.equal(precise.backtest.ledger.cash, later.backtest.ledger.cash);
  assert.equal(precise.backtest.ledger.receipts.at(-1).sourceId, 'TRADE-9007199254741000');
  assert.throws(() => run({ exit: 'lag(close, -1)' }), /Exit formula:/);
});

test('time-series formulas preserve exact output, missing values and prefix rules in Wasm', async () => {
  const fixture = await readFile(new URL('../crates/core/tests/fixtures/synthetic-formula-bars.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(fixture);
  const source = 'ema(if(close == 11, close / 0, close), 2)';
  const result = core.evaluateFormula(source, bars);
  assert.equal(result.version, 1);
  assert.deepEqual(result.values, [null, 11000000n, null, null, 14500000n, 16833333n]);
  for (let end = 0; end <= bars.length; end += 1) {
    assert.deepEqual(core.evaluateFormula(source, bars.slice(0, end)).values, result.values.slice(0, end));
  }
  assert.deepEqual(core.evaluateFormula('coalesce(lag(volume, 1), 0)', bars).values,
    [0n, 100000000n, 150125000n, 80000000n, 110000000n, 105000000n]);
  assert.throws(() => core.evaluateFormula('lag(close, -1)', bars), /literal window or lag/);
  assert.throws(() => core.evaluateFormula('close'.padEnd(2049, ' '), bars), /2,048 source bytes/);
});

test('cross-sectional walk-forward freezes candidates and isolates corporate test replay', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [membership, actionMembership, prices, liquidity, dividends, delistings] = await Promise.all([
    fixture('synthetic-listing-risk-membership'), fixture('synthetic-cross-section-membership'),
    fixture('synthetic-listing-risk-prices'), fixture('synthetic-cross-section-walk-liquidity'),
    fixture('synthetic-cross-section-dividends'), fixture('synthetic-cross-section-delisting'),
  ]);
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z';
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  };
  const params = { trainingDecisions: '2', testDecisions: '2', candidates: '60:2,60:1' };
  const run = (known, marks = prices) => core.crossSectionWalk(membership, marks, liquidity,
    utc(1), utc(6), utc(known), config, params);
  assert.deepEqual(run(3), []);
  const folds = run(6);
  assert.equal(folds.length, 2);
  assert.deepEqual(run(4), folds.slice(0, 1));
  assert.deepEqual(run(7), folds);
  const [first] = folds;
  assert.deepEqual(first.trainingScores.map(row => [row.topListings, row.equity]), [[1, 999300000n], [2, null]]);
  assert.equal(first.testScore.equity, 999100000n);
  assert.equal(first.testScore.turnover, 484000000n);
  const revised = prices.replace('14:04:00Z,2025-06-02T14:04:00Z,121', '14:04:00Z,2025-06-02T14:04:00Z,127');
  const firstRevised = run(6, revised)[0];
  assert.deepEqual(firstRevised.trainingScores, first.trainingScores);
  assert.equal(firstRevised.testScore.equity, 1023100000n);
  const actions = core.crossSectionWalk(actionMembership, prices, liquidity,
    utc(1), utc(6), utc(8), config, { ...params, trainingDecisions: '3', testDecisions: '3' },
    { accountCurrency: 'USD', dividends, delistings });
  assert.equal(actions[0].testScore.equity, 1015100000n);
  assert.throws(() => core.crossSectionWalk(membership, prices, liquidity, utc(1), utc(6), utc(6),
    config, { ...params, candidates: '60:1,60:1' }), /distinct ranking candidates/);
});

test('recorded execution keeps exact trade sequence and late cutoff fills in Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-backtest-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, bars, trades] = await Promise.all([fixture('sessions'), fixture('bars'), fixture('trades')]);
  const utc = clock => '2025-04-03T' + clock + 'Z';
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' },
    fastWindow: '2', slowWindow: '3', targetShares: '6', participation: '1000',
    slippage: '0', limitBuffer: '2000', maxWait: '3',
  };
  const run = (known, effective = '14:11:00', tape = trades) => core.recordedBacktest('DEMO:SMA', calendar, bars, tape, 60, {
    effective: utc(effective), known: utc(known), config,
  });
  assert.equal(run('14:05:29').ledger.cash, 1000000000n);
  assert.equal(run('14:05:30', '14:05:19').ledger.cash, 1000000000n);
  const partial = run('14:05:30');
  assert.equal(partial.marks.at(-1).shares, 2n);
  assert.equal(partial.marks.at(-1).equity, 995800000n);
  assert.equal(run('14:07:10').ledger.cash, 924500000n);
  const end = run('14:11:10');
  assert.equal(end.ledger.cash, 957800000n);
  const executed = end.ledger.receipts.filter(row => row.kind === 'fill');
  assert.deepEqual(executed.map(row => [row.sourceId, row.shares]), [
    ['TRADE-9007199254740995', 2n], ['TRADE-9007199254740996', 3n], ['TRADE-9007199254740997', 1n],
    ['TRADE-9007199254740998', 3n], ['TRADE-9007199254741000', 3n],
  ]);
  const sideTagged = trades.trimEnd().split('\n').map((row, i) => row + (i ? ',unknown' : ',aggressor')).join('\n');
  assert.deepEqual(run('14:11:10', '14:11:00', sideTagged), end);
  assert.deepEqual(run('14:05:30'), partial);
  assert.throws(() => run('14:05:30', '14:11:00', trades.replaceAll('DEMO:SMA', 'DEMO:BAD')), /must match/);
  const fullSize = trades.padEnd(8 * 1024 * 1024, ' ');
  assert.deepEqual(run('14:05:30', '14:11:00', fullSize), partial);
  assert.throws(() => run('14:05:30', '14:11:00', fullSize + ' '), /Trade CSV exceeds 8 MiB/);
});

test('paper corporate cash preserves revised proceeds and exact dividend currency across cutoffs', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices, liquidity, dividends, delistings] = await Promise.all([
    fixture('synthetic-cross-section-membership'), fixture('synthetic-listing-risk-prices'),
    fixture('synthetic-cross-section-liquidity'), fixture('synthetic-cross-section-dividends'),
    fixture('synthetic-cross-section-delisting'),
  ]);
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z';
  const run = (known, through = 6) => core.crossSectionReplay(membership, prices, liquidity, utc(1), utc(through), utc(known), {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }, { accountCurrency: 'USD', dividends, delistings });
  assert.deepEqual(run(7, 4).delistingPostings, []);
  const receivable = run(5);
  assert.equal(Object.hasOwn(receivable, 'hasReportedDividendWithholding'), false);
  assert.equal(Object.hasOwn(receivable.dividendPostings[0], 'grossDelta'), false);
  assert.equal(receivable.cash, 540600000n);
  assert.equal(receivable.delistingClaims[0].state, 'receivable');
  assert.equal(receivable.delistingClaims[0].amount, 500000000n);
  assert.equal(receivable.dividendPostings[0].shares, 2n);
  const revised = run(7);
  assert.equal(revised.cash, 1056600000n);
  assert.deepEqual(revised.delistingPostings.map(row => row.cashDelta), [500000000n, 20000000n]);
  assert.deepEqual(revised.dividendPostings.map(row => [row.currency, row.cashDelta]), [
    ['USD', 4000000n], ['USD', -4000000n], ['EUR', 6000000n],
  ]);
  assert.equal(revised.dividendPostings[2].receiptId, null);
  assert.ok(revised.receipts.some(row => row.id === revised.delistingPostings[1].receiptId && row.cashDelta === 20000000n));
  const restored = run(8);
  assert.deepEqual(restored.delistingClaims, []);
  assert.equal(restored.positions[0].cost, 463400000n);
  assert.equal(restored.cash, 536600000n);
  assert.deepEqual(run(5), receivable);
});

test('paper Wasm separates gross, withheld and net dividend movements in each currency', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices, liquidity, dividends] = await Promise.all(
    ['listing-risk-membership', 'listing-risk-prices', 'cross-section-liquidity', 'paper-dividend-withholding'].map(fixture));
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z';
  const run = known => core.crossSectionReplay(membership, prices, liquidity, utc(1), utc(6), utc(known), {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }, { accountCurrency: 'USD', dividends, delistings: '' });
  assert.equal(run(4).hasReportedDividendWithholding, true);
  assert.deepEqual(run(4).dividendPostings, []);
  const paid = run(5);
  const corrected = run(8);
  assert.deepEqual(corrected.dividendPostings.map(row => [row.currency, row.grossDelta, row.withholdingDelta, row.cashDelta]), [
    ['USD', 4_000_000n, 1_000_000n, 3_000_000n], ['USD', 0n, -500_000n, 500_000n],
    ['USD', -4_000_000n, -500_000n, -3_500_000n], ['EUR', 6_000_000n, 6_000_000n, 0n],
    ['EUR', -6_000_000n, -6_000_000n, 0n],
  ]);
  assert.ok(corrected.dividendPostings.slice(-2).every(row => row.receiptId === null));
  assert.deepEqual(run(5), paid);
});

test('cross-sectional paper replay executes only later observed liquidity and reconciles turnover', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices, liquidity] = await Promise.all([
    fixture('synthetic-listing-risk-membership'), fixture('synthetic-listing-risk-prices'),
    fixture('synthetic-cross-section-liquidity'),
  ]);
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z';
  const run = (known, marks = prices) => core.crossSectionReplay(membership, marks, liquidity, utc(1), utc(6), utc(known), {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  });
  const first = run(1);
  assert.equal(first.decisions.length, 1);
  assert.equal(first.cash, 1000000000n);
  assert.equal(first.reservedCash, 484900000n);
  assert.deepEqual(first.positions, []);
  const later = run(6);
  assert.equal(later.turnover, 462000000n);
  assert.equal(later.fees, 1400000n);
  assert.equal(later.cash, 536600000n);
  assert.equal(later.equity, 1069000000n);
  const fills = later.receipts.filter(row => row.kind === 'fill');
  assert.deepEqual(fills.map(row => [row.listingId, row.side, row.sourceId, row.shares]), [
    ['A', 'buy', 'Q-9007199254740995', 2n], ['A', 'buy', 'Q-9007199254740996', 2n],
  ]);
  assert.deepEqual(run(7).decisions, later.decisions);
  assert.deepEqual(run(1), first);
  assert.equal(run(6, marksWithoutA(prices)).equity, null);
});

test('paper successor shares survive the replay and walk-forward Wasm boundaries', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices, liquidity, walkLiquidity, dividends, delistings, successorShares] = await Promise.all([
    fixture('synthetic-cross-section-membership'), fixture('synthetic-listing-risk-prices'),
    fixture('synthetic-cross-section-liquidity'), fixture('synthetic-cross-section-walk-liquidity'),
    fixture('synthetic-cross-section-dividends'), fixture('synthetic-cross-section-delisting'),
    fixture('synthetic-paper-successor-shares'),
  ]);
  const cfg = { paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000' };
  const start = '2025-06-02T14:01:00Z';
  const end = '2025-06-02T14:06:00Z';
  const base = { accountCurrency: 'USD', dividends, delistings };
  const actions = { ...base, successorShares };
  const before = core.crossSectionReplay(membership, prices, liquidity, start, end, '2025-06-02T14:05:29Z', cfg, actions);
  assert.deepEqual(before.successorClaims, []);
  const { equity, cash, successorClaims: [claim] } = core.crossSectionReplay(membership, prices, liquidity, start, end, end, cfg, actions);
  assert.equal(equity, 1137800000n);
  assert.equal(cash, 1040600000n);
  assert.deepEqual([claim.state, claim.ratio, claim.shares, claim.mark, claim.value], ['delivered', '1/3', '4/3', 72900000n, 97200000n]);
  const walk = { trainingDecisions: '2', testDecisions: '4', candidates: '60:1,60:2' };
  const [baseline] = core.crossSectionWalk(membership, prices, walkLiquidity, start, end, end, cfg, walk, base);
  const [observed] = core.crossSectionWalk(membership, prices, walkLiquidity, start, end, end, cfg, walk, actions);
  assert.deepEqual(observed.trainingScores, baseline.trainingScores);
  assert.equal(observed.testScore.equity, baseline.testScore.equity + 97200000n);
  assert.equal(observed.testScore.cash, baseline.testScore.cash);
});

test('paper successor delivery journal transports holding receipts and signed changes through Wasm', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices, liquidity, dividends, delistings, successorShares] = await Promise.all([
    fixture('synthetic-cross-section-membership'), fixture('synthetic-listing-risk-prices'),
    fixture('synthetic-cross-section-liquidity'), fixture('synthetic-cross-section-dividends'),
    fixture('synthetic-cross-section-delisting'), fixture('synthetic-paper-successor-shares'),
  ]);
  const cfg = { paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000' };
  const from = '2025-06-02T14:01:00Z';
  const through = '2025-06-02T14:06:00Z';
  const actions = { accountCurrency: 'USD', dividends, delistings, successorShares };
  const journal = (known, reports = actions) =>
    core.crossSectionSuccessorDeliveryJournal(membership, prices, liquidity, from, through, known, cfg, reports);
  assert.throws(() => journal(through, { ...actions, successorShares: '' }), /Supply successor share terms/);
  assert.deepEqual(journal('2025-06-02T14:05:30Z'), []);
  const first = journal(through);
  assert.equal(first[0].positionObservedAt, Date.parse('2025-06-02T14:03:00Z') / 1000);
  const report = core.crossSectionReplay(membership, prices, liquidity, from, through, through, cfg, actions);
  const receipt = report.receipts.find(row => row.id === first[0].positionReceiptId);
  assert.equal(receipt.sourceId, 'Q-9007199254740996');
  const rows = journal('2025-06-02T14:08:00Z');
  assert.deepEqual(rows.map(row => [row.delta.numerator, row.delta.denominator, row.balance.numerator, row.positionReceiptId]), [
    [4n, 3, 4n, receipt.id], [-4n, 3, 0n, receipt.id],
  ]);
  assert.deepEqual(journal(through), first);
});

test('paper depth matching enforces later quotes, shared liquidity, resync and control priority', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [controls, depth] = await Promise.all([fixture('synthetic-paper-depth-controls'), fixture('synthetic-paper-depth-liquidity')]);
  const instrument = 'NASDAQ:NVDA';
  const config = { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' };
  const at = seconds => '2025-06-02T14:00:0' + seconds + 'Z';
  const query = (seconds, events = controls) => core.paperDepthReplay(instrument, events, depth, at(seconds), config);
  assert.deepEqual(core.paperDepthIndex(instrument, controls, depth), [0, 2, 3, 4, 5, 6, 7, 8, 9].map(sec => Date.parse(at(sec)) / 1000));
  assert.equal(query(0).ledger.cash, 1000000000n);
  const first = query(2);
  assert.equal(first.ledger.cash, 799800000n);
  assert.equal(first.ledger.reserved, 303300000n);
  assert.deepEqual(query(3).ledger, first.ledger);
  const expansion = query(4).ledger;
  assert.equal(expansion.cash, 599600000n);
  assert.deepEqual(expansion.receipts.filter(row => row.kind === 'fill').map(row => [row.orderId, row.shares, row.sourceId]), [
    ['B', 2n, 'DEPTH-9007199254740994-1'], ['B', 1n, 'DEPTH-9007199254740996-1'], ['A', 1n, 'DEPTH-9007199254740996-1'],
  ]);
  const earlier = query(2, controls.replace('buy,3,101', 'buy,3,100'));
  assert.equal(earlier.ledger.receipts.at(-1).orderId, 'A');
  const gap = query(6);
  assert.equal(gap.ledger.cash, expansion.cash);
  assert.deepEqual(gap.depthStatus, { kind: 'sequence-gap', expected: 9007199254740997n, received: 9007199254740998n });
  assert.equal(gap.lastDepth.sequence, 9007199254740999n);
  const recovered = query(7);
  assert.equal(recovered.ledger.cash, 697500000n);
  assert.equal(recovered.ledger.realized, -2200000n);
  assert.equal(recovered.ledger.positions[0].cost, 300300000n);
  assert.equal(query(8).ledger.orders[0].status, 'canceled');
  assert.equal(query(9).ledger.halted, true);
  assert.equal(query(9).ledger.cash, recovered.ledger.cash);
  assert.deepEqual(query(2), first);
  assert.throws(() => query(4, controls.replace('ORDER-A', 'DEPTH-F-12-1')), /reserved DEPTH-F-/);
});

test('paper capital returns transport pre-ex fill evidence, exact cash and isolated fold scores', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices, liquidity, walkLiquidity, dividends, delistings, successorShares, capitalReturns] = await Promise.all([
    fixture('synthetic-cross-section-membership'), fixture('synthetic-listing-risk-prices'),
    fixture('synthetic-cross-section-liquidity'), fixture('synthetic-cross-section-walk-liquidity'),
    fixture('synthetic-cross-section-dividends'), fixture('synthetic-cross-section-delisting'),
    fixture('synthetic-paper-successor-shares'), fixture('synthetic-paper-capital-returns'),
  ]);
  const cfg = { paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000' };
  const utc = minute => `2025-06-02T14:0${minute}:00Z`;
  const base = { accountCurrency: 'USD', dividends, delistings };
  const actions = { ...base, capitalReturns };
  const replay = (effective, known, reports = actions) =>
    core.crossSectionReplay(membership, prices, liquidity, utc(1), utc(effective), utc(known), cfg, reports);
  assert.deepEqual(replay(6, 2).capitalReturnClaims, []);
  const before = replay(4, 4);
  const [claim] = before.capitalReturnClaims;
  assert.deepEqual([claim.actionId, claim.shares, claim.amount, claim.state], ['ROC-1', 2n, 5000000n, 'receivable']);
  assert.equal(before.cash, 536600000n);
  assert.equal(before.equity, 1025600000n);
  assert.equal(before.receipts.find(row => row.id === claim.positionReceiptId).sourceId, 'Q-9007199254740995');
  const revised = replay(6, 7);
  assert.equal(revised.cash, 1056600000n);
  assert.deepEqual(revised.capitalReturnPostings.map(row => [row.currency, row.cashDelta]), [
    ['USD', 5000000n], ['USD', -5000000n], ['EUR', 6000002n],
  ]);
  assert.equal(revised.capitalReturnPostings[2].receiptId, null);
  for (const row of revised.capitalReturnPostings.slice(0, 2)) {
    const receipt = revised.receipts.find(receipt => receipt.id === row.receiptId);
    assert.equal(receipt.cashDelta, row.cashDelta);
  }
  const canceled = replay(6, 8);
  assert.equal(canceled.capitalReturnClaims[0].state, 'no-payment');
  assert.equal(canceled.capitalReturnPostings[3].cashDelta, -6000002n);
  assert.deepEqual(replay(4, 4), before);
  const both = { ...actions, successorShares };
  const [delivery] = core.crossSectionSuccessorDeliveryJournal(membership, prices, liquidity, utc(1), utc(6), utc(6), cfg, both);
  const combined = replay(6, 6, both);
  assert.equal(combined.receipts.find(row => row.id === delivery.positionReceiptId).sourceId, 'Q-9007199254740996');
  const walk = { trainingDecisions: '3', testDecisions: '3', candidates: '60:1,60:2' };
  const fold = reports => core.crossSectionWalk(membership, prices, walkLiquidity, utc(1), utc(6), utc(8), cfg, walk, reports)[0];
  const baseline = fold(base);
  const shifted = capitalReturns.replaceAll(utc(5), utc(6)).replaceAll(utc(3), utc(5));
  const withReturn = fold({ ...base, capitalReturns: shifted });
  assert.deepEqual(withReturn.trainingScores, baseline.trainingScores);
  assert.equal(withReturn.testScore.cash, baseline.testScore.cash + 10000000n);
  assert.equal(withReturn.testScore.equity, baseline.testScore.equity + 10000000n);
});

function marksWithoutA(prices) {
  return prices.split('\n').filter(line => !line.startsWith('RISK,A,2025-06-02T14:06:00Z')).join('\n');
}

test('portfolio scenarios resample whole vectors and reconcile exact fee paths', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-listing-risk-' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices] = await Promise.all([fixture('membership'), fixture('prices')]);
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z';
  const allocations = [{ listingId: 'A', weightBasisPoints: 5000 }, { listingId: 'B', weightBasisPoints: 5000 }];
  const defaults = { from: utc(0), through: utc(6), known: utc(6), intervalSeconds: 60, startingValue: '100',
    feeBasisPoints: 0, seed: 9007199254740993n, paths: 10, horizon: 12 };
  const run = changes => core.portfolioScenarios(membership, prices, allocations, { ...defaults, ...changes });
  const earlier = run({});
  assert.equal(earlier.expectedVectors, 6);
  assert.equal(earlier.eligibleVectors, 4);
  assert.deepEqual([earlier.blockSize, earlier.eligibleBlocks], [1, 4]);
  assert.deepEqual(run({ blockSize: 1 }), earlier);
  assert.deepEqual(earlier.coverage.map(row => row.knownReturns), [6, 4]);
  assert.ok(earlier.paths.every(path => path.endingValue === 100000000n && path.drawdownMillionths === 0n));
  assert.equal(run({ known: utc(7) }).eligibleVectors, 6);
  assert.deepEqual(run({ known: utc(8) }).coverage.map(row => row.knownReturns), [4, 6]);
  assert.deepEqual(run({}), earlier);
  const fee = run({ through: utc(1), known: utc(1), horizon: 1, feeBasisPoints: 100 });
  assert.deepEqual(fee.endingValue, [99950000n, 99950000n, 99950000n]);
  assert.deepEqual(fee.drawdownMillionths, [500n, 500n, 500n]);
  assert.deepEqual(fee.fees, [50000n, 50000n, 50000n]);
  assert.equal(fee.lossPaths, 10);
  assert.throws(() => run({ seed: -1n }), /unsigned 64-bit seed/);
  assert.throws(() => run({ known: utc(0) }), /No interval has observed adjacent closes/);
  const block = run({ blockSize: 2 });
  assert.deepEqual([block.blockSize, block.eligibleBlocks], [2, 2]);
  assert.equal(run({ blockSize: 2, known: utc(7) }).eligibleBlocks, 5);
  assert.equal(run({ blockSize: 2, known: utc(8) }).eligibleBlocks, 3);
  assert.deepEqual(run({ blockSize: 2 }), block);
  assert.throws(() => run({ blockSize: 4 }), /No complete return block/);
  assert.throws(() => run({ blockSize: 13 }), /block size from one/);
  const revised = prices
    .replace('14:04:00Z,2025-06-02T14:04:00Z,121', '14:04:00Z,2025-06-02T14:04:00Z,242')
    .replace('14:04:00Z,2025-06-02T14:04:00Z,81', '14:04:00Z,2025-06-02T14:04:00Z,162');
  const ordered = core.portfolioScenarios(membership, revised, allocations,
    { ...defaults, horizon: 4, blockSize: 3, feeBasisPoints: 100 });
  assert.equal(ordered.eligibleBlocks, 1);
  assert.deepEqual(ordered.paths, Array(10).fill({
    endingValue: 199900000n, drawdownMillionths: 500250n, fees: 50000n,
  }));
});

test('multi-listing portfolio allocation uses common intervals and keeps zero weights', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-listing-risk-' + name + '.csv', import.meta.url), 'utf8');
  const [members, closes] = await Promise.all([fixture('membership'), fixture('prices')]);
  const membership = members.trimEnd() + '\nRISK,C-ADD,C,DEMO:GAMMA,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,add\n';
  const prices = closes.trimEnd().replaceAll(',90\n', ',120\n') + '\n' + [
    'RISK,C,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,10',
    'RISK,C,2025-06-02T14:01:00Z,2025-06-02T14:01:00Z,10',
    'RISK,C,2025-06-02T14:02:00Z,2025-06-02T14:07:00Z,10',
  ].join('\n');
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z';
  const at = (known, order = ['C', 'A', 'B'], maximumWeightBasisPoints) => core.portfolioAllocation(membership, prices, order, {
    from: utc(0), through: utc(6), known: utc(known), intervalSeconds: 60, maximumWeightBasisPoints,
  });
  const early = at(6);
  assert.equal(early.expectedReturns, 6);
  assert.equal(early.commonReturns, 1);
  assert.equal(early.sample, null);
  assert.deepEqual(early.listings.map(x => [x.listingId, x.knownReturns, x.optimizedBasisPoints]),
    [['A', 6, null], ['B', 4, null], ['C', 1, null]]);
  const later = at(7);
  assert.equal(later.commonReturns, 2);
  assert.equal(later.sample.optimizedVolatility, 0);
  assert.equal(later.sample.varianceGap, 0);
  assert.ok(later.sample.equalVolatility > 0);
  assert.deepEqual(later.listings.map(x => x.optimizedBasisPoints), [0, 0, 10000]);
  assert.deepEqual(at(7, ['B', 'C', 'A']), later);
  assert.deepEqual(at(6), early);
  assert.throws(() => at(6, ['A', 'A', 'B']), /distinct/);
  const capped = at(7, undefined, 6000);
  assert.deepEqual(capped.listings.map(x => x.optimizedBasisPoints), [4000, 0, 6000]);
  assert.ok(Math.abs(capped.sample.optimizedVolatility - 0.02 * Math.SQRT2) < 1e-14);
  assert.ok(capped.sample.varianceGap < 1e-14);
  assert.deepEqual(at(7, ['B', 'C', 'A'], 6000), capped);
  assert.deepEqual(at(7, undefined, 10000), later);
  assert.deepEqual(at(6, undefined, 6000), early);
  assert.throws(() => at(6, undefined, 3333), /fully allocated/);
  for (const invalid of [0, 10001, 6000.5, NaN]) {
    assert.throws(() => at(6, undefined, invalid), /whole maximum weight/);
  }
});

test('portfolio variance uses common returns, quantizes allocations and keeps cutoff coverage', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-listing-risk-' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices] = await Promise.all([fixture('membership'), fixture('prices')]);
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z';
  const at = (known, source = prices, left = 'A', right = 'B') =>
    core.portfolioVariance(membership, source, left, right, { from: utc(0), through: utc(6), known: utc(known), intervalSeconds: 60 });
  assert.deepEqual(at(1), { expectedReturns: 6, leftReturns: 1, rightReturns: 1, pairedReturns: 1, sample: null });
  const original = at(6);
  assert.equal(original.pairedReturns, 4);
  assert.equal(original.leftReturns, 6);
  assert.equal(original.rightReturns, 4);
  assert.deepEqual(original.sample.minimum, { leftBasisPoints: 5000, meanReturn: 0, volatility: 0 });
  assert.ok(Math.abs(original.sample.covariance + 1 / 300) < 1e-14);
  assert.equal(at(7).pairedReturns, 6);
  const removed = at(8);
  assert.deepEqual([removed.leftReturns, removed.rightReturns, removed.pairedReturns], [4, 6, 4]);
  assert.deepEqual(at(6), original);
  const altered = prices.replaceAll(',90\n', ',80\n').replaceAll(',81\n', ',64\n').replaceAll(',72.9\n', ',51.2\n');
  const minimum = at(7, altered).sample.minimum;
  assert.equal(minimum.leftBasisPoints, 6667);
  assert.ok(minimum.volatility < at(7, altered).sample.equal.volatility);
  assert.equal(at(7, altered, 'B', 'A').sample.minimum.leftBasisPoints, 3333);
  assert.throws(() => core.portfolioVariance(membership, prices, 'A', 'A',
    { from: utc(0), through: utc(6), known: utc(7), intervalSeconds: 60 }), /distinct/i);
});

test('listing risk pairs exact adjacent intervals and preserves missing and zero-variance values', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-listing-risk-' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices] = await Promise.all([fixture('membership'), fixture('prices')]);
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z';
  const at = (known, source = prices) => core.listingRisk(membership, source, 'A', 'B', {
    from: utc(0), through: utc(6), known: utc(known), intervalSeconds: 60, windowPeriods: 3, volatilityPeriods: 1,
  });
  const early = at(6);
  assert.equal(early[0].expectedReturns, 3);
  assert.equal(early[0].pairedReturns, 1);
  assert.equal(early[0].rightVolatility, null);
  assert.equal(early[0].correlation, null);
  assert.deepEqual(early.map(row => row.pairedReturns), [1, 1, 2, 3]);
  const observed = at(7);
  assert.ok(observed.every(row => row.pairedReturns === 3 && Math.abs(row.correlation + 1) < 1e-14));
  assert.ok(Math.abs(observed[0].leftVolatility - 0.1 / Math.sqrt(3)) < 1e-14);
  assert.equal(at(8).at(-1).leftVolatility, null);
  assert.deepEqual(at(6), early);
  const constant = prices.replace(/^RISK,A,(.*),[^,\r\n]+$/gm, 'RISK,A,$1,100');
  assert.ok(at(7, constant).every(row => row.leftVolatility === 0 && row.correlation === null));
});

test('rolling downside risk preserves its available denominator and earlier risk rows', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-listing-risk-' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices] = await Promise.all([fixture('membership'), fixture('prices')]);
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z';
  const query = minute => ({
    from: utc(0), through: utc(6), known: utc(minute), intervalSeconds: 60, windowPeriods: 3, volatilityPeriods: 1,
  });
  const at = minute => core.listingDownsideRisk(membership, prices, 'A', 'B', query(minute));
  assert.ok(at(0).every(row => row.leftDownside === null && row.rightDownside === null));
  const early = at(6);
  assert.deepEqual([early[0].leftDownside, early[0].leftLossReturns, early[0].rightReturns, early[0].rightLossReturns], [0, 0, 1, 1]);
  assert.ok(Math.abs(early[0].rightDownside - 0.1) < 1e-14);
  const revised = at(7);
  assert.deepEqual([revised[0].rightReturns, revised[0].rightLossReturns], [3, 2]);
  assert.ok(Math.abs(revised[0].rightDownside - 0.1 * Math.sqrt(2 / 3)) < 1e-14);
  assert.deepEqual([at(8).at(-1).leftReturns, at(8).at(-1).leftDownside], [1, 0]);
  assert.deepEqual(at(6), early);
  const legacy = core.listingRisk(membership, prices, 'A', 'B', query(7));
  assert.deepEqual(revised.map(({ leftLossReturns, rightLossReturns, leftDownside, rightDownside, ...risk }) => risk), legacy);
});

test('observed price profiles preserve distinct TPO brackets and exact volume value areas', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-footprint.csv', import.meta.url), 'utf8');
  const instrument = 'NASDAQ:NVDA';
  const utc = seconds => new Date(seconds * 1000).toISOString().replace('.000Z', 'Z');
  const at = (known, target = 7000) => core.recordedPriceProfile(instrument, csv, {
    bucketSeconds: 60, priceWidth: '0.5', from: utc(-1), through: utc(60), known: utc(known),
  }, target);
  assert.deepEqual(at(-1), {
    levels: [], volume: null, timeOpportunities: null, observedBrackets: 0, valueAreaBasisPoints: 7000,
  });
  const early = at(60);
  assert.equal(early.observedBrackets, 3);
  assert.deepEqual(early.levels.map(row => row.opportunities), [2, 1, 1]);
  assert.deepEqual(early.volume, {
    pointOfControlFrom: 100500000n, pointOfControlTo: 101000000n,
    valueFrom: 100500000n, valueTo: 101500000n, covered: 5000000n, total: 6500000n,
  });
  assert.deepEqual(early.timeOpportunities, {
    pointOfControlFrom: -500000n, pointOfControlTo: 0n,
    valueFrom: -500000n, valueTo: 101000000n, covered: 3n, total: 4n,
  });
  const late = at(61);
  assert.equal(late.volume.covered, 13000001n);
  assert.equal(late.volume.total, 16600001n);
  assert.equal(late.levels[0].volume.trades, 3);
  assert.deepEqual(late.timeOpportunities, early.timeOpportunities);
  assert.deepEqual(at(65), late);
  assert.deepEqual(at(60), early);
  assert.throws(() => at(61, 10001), /1 to 10,000 basis points/);
});

test('recorded footprint decodes execution buckets, unknown volume and exact cumulative deltas', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-footprint.csv', import.meta.url), 'utf8');
  const instrument = 'NASDAQ:NVDA';
  const utc = seconds => new Date(seconds * 1000).toISOString().replace('.000Z', 'Z');
  assert.deepEqual(core.footprintWindow(instrument, csv), {
    firstExecution: -1, lastExecution: 65, lastObserved: 65,
  });
  const at = known => core.recordedFootprint(instrument, csv, {
    bucketSeconds: 60, priceWidth: '0.5', from: utc(-1), through: utc(60), known: utc(known),
  });
  assert.deepEqual(at(-1), []);
  const old = at(60);
  assert.deepEqual(old.map(b => b.cumulativeDelta), [1250000n, 1000000n, -1000000n]);
  assert.deepEqual(old[0].levels[0], {
    priceFrom: -500000n, priceTo: 0n, volume: { buy: 1250000n, sell: 0n, unknown: 0n, trades: 1 },
  });
  const revised = at(61);
  assert.equal(revised[0].lastSequence, 9007199254740997n);
  assert.equal(revised[0].lastObservedAt, 61);
  assert.equal(revised[1].levels[1].volume.unknown, 3000000n);
  assert.equal(revised[1].levels[1].volume.buy, 10000001n);
  assert.equal(revised[2].cumulativeDelta, 8900001n);
  assert.deepEqual(at(65), revised);
  assert.deepEqual(at(60), old);
  assert.throws(() => core.footprintWindow('NASDAQ:MSFT', csv), /Instrument must match/);
});

test('recorded depth verifies atomic frames, exact sequences and recovery at the known cutoff', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-depth.csv', import.meta.url), 'utf8');
  const instrument = 'NASDAQ:NVDA';
  const at = seconds => '2025-06-02T14:00:' + String(seconds).padStart(2, '0') + 'Z';
  const timeline = core.depthCheckpoints(instrument, csv);
  assert.deepEqual(timeline, [0, 2, 3, 5, 6, 9, 10, 11, 12].map(value => Date.parse(at(value)) / 1000));
  const query = seconds => core.recordedDepth(instrument, csv, at(seconds));
  assert.deepEqual(query(0).status, { kind: 'awaiting-snapshot' });
  const first = query(2);
  assert.deepEqual(first.snapshot, { sequence: 9007199254740993n, eventAt: timeline[0] + 1, observedAt: timeline[1] });
  assert.deepEqual(first.bids[0], { priceTicks: 99125000n, sizeTicks: 10000001n });
  assert.deepEqual(query(4).bids[0], { priceTicks: 99500000n, sizeTicks: 4000000n });
  assert.deepEqual(query(6).status, { kind: 'sequence-gap', expected: 9007199254740995n, received: 9007199254740996n });
  assert.deepEqual(query(6).bids, []);
  const recovered = query(9);
  assert.equal(recovered.snapshot.sequence, 9007199254741000n);
  assert.equal(recovered.received.sequence, 9007199254741001n);
  assert.deepEqual(recovered.bids[0], { priceTicks: -4000000n, sizeTicks: 1n });
  assert.deepEqual(query(11).status, { kind: 'crossed', sequence: 9007199254741002n });
  assert.deepEqual(query(12).status, { kind: 'synchronized' });
  assert.deepEqual(query(12).asks, []);
  assert.deepEqual(query(2), first);
  assert.throws(() => core.depthCheckpoints('NASDAQ:MSFT', csv), /Instrument must match/);
  assert.throws(() => core.recordedDepth(instrument, csv, '2025-06-02'), /exact UTC observation cutoff/);
});

test('recorded trade markouts preserve exact half ticks and both observation boundaries', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-trade-markout' + name + '.csv', import.meta.url), 'utf8');
  const [trades, depth] = await Promise.all([fixture('s'), fixture('-depth')]);
  const time = seconds => '2025-06-02T14:00:' + String(seconds).padStart(2, '0') + 'Z';
  const query = { from: '2025-06-02T13:59:57Z', through: time(15), known: time(17), maxQuoteAgeSeconds: 4, horizonSeconds: 2 };
  const run = known => core.recordedTradeMarkouts('NASDAQ:NVDA', trades, depth, { ...query, known: time(known) });
  assert.equal(run(2)[1].status, 'pending');
  assert.equal(run(3)[1].markoutHalfTicks, 2_000_001n);
  assert.equal(run(4)[2].markoutHalfTicks, 1n);
  const later = run(6);
  assert.deepEqual(later[2], run(4)[2]);
  assert.equal(later[3].horizonQuote.stamp.sequence, 102n);
  assert.equal(later[3].markoutHalfTicks, 0n);
  assert.equal(later[5].markoutHalfTicks, -3_000_001n);
  assert.equal(later[5].trade.quote.stamp.sequence, 100n);
  assert.equal(later[5].horizonQuote.stamp.sequence, 101n);
  const full = run(17);
  assert.deepEqual(full.map(row => row.status), ['no-depth', 'available', 'available', 'available',
    'unsynchronized-depth', 'available', 'locked-quote', 'unknown-side', 'available', 'available',
    'stale-quote', 'incomplete-quote']);
  assert.equal(full[4].horizonQuote.status.kind, 'sequence-gap');
  assert.deepEqual(full.map(row => row.trade), core.classifyRecordedTrades('NASDAQ:NVDA', trades, depth, query));
  assert.throws(() => core.recordedTradeMarkouts('NASDAQ:NVDA', trades, depth, { ...query, horizonSeconds: 0 }), /horizon/);
});

test('recorded trade classification preserves reported sides, both quote stamps and strict cutoffs', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [trades, depth] = await Promise.all([fixture('synthetic-trade-classification'), fixture('synthetic-depth')]);
  const at = seconds => '2025-06-02T14:00:' + String(seconds).padStart(2, '0') + 'Z';
  const query = (known, maxQuoteAgeSeconds = 10) =>
    core.classifyRecordedTrades('NASDAQ:NVDA', trades, depth, { from: at(0), through: at(13), known: at(known), maxQuoteAgeSeconds });
  const result = query(13);
  assert.equal(result.length, 12);
  assert.deepEqual(query(7), result.slice(0, 7));
  assert.deepEqual(result.slice(2, 6).map(row => [row.side, row.basis]), [
    ['buy', 'quote-midpoint'], ['unknown', 'at-midpoint'], ['sell', 'quote-midpoint'], ['unknown', 'unsynchronized-depth'],
  ]);
  assert.equal(result[2].quote.stamp.sequence, 9007199254740993n);
  assert.deepEqual(result[4].quote.ask, {
    sequence: 9007199254740994n, priceTicks: 100250000n,
    eventAt: Date.parse(at(0)) / 1000, observedAt: Date.parse(at(3)) / 1000,
  });
  assert.equal(result[5].quote.status.expected, 9007199254740995n);
  assert.equal(result[6].basis, 'reported');
  assert.equal(result[6].quote, null);
  assert.equal(result[7].quote.stamp.sequence, 9007199254740994n);
  assert.equal(result[9].basis, 'locked-quote');
  assert.equal(result[10].quote.status.kind, 'crossed');
  assert.equal(result[11].basis, 'incomplete-quote');
  assert.equal(query(13, 2)[4].basis, 'stale-quote');
  assert.throws(() => query(13, 0), /positive whole-second maximum quote age/);
  assert.deepEqual(query(13), result);
});

test('depth sweeps keep exact level quantities, cutoffs and signed notional through Wasm', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-depth.csv', import.meta.url), 'utf8');
  const sweep = (seconds, side = 'buy', limit = '', size = '5') => core.recordedDepthSweep(
    'NASDAQ:NVDA', csv, '2025-06-02T14:00:' + String(seconds).padStart(2, '0') + 'Z', side, size, limit);
  assert.equal(sweep(0).execution, null);
  assert.equal(sweep(2).execution.notionalUnits, 501250000000000n);
  const partial = sweep(3, 'buy', '100.25');
  assert.equal(partial.received.sequence, 9007199254740994n);
  assert.deepEqual(partial.execution, {
    filledTicks: 3250000n, remainingTicks: 1750000n, notionalUnits: 325812500000000n, meanPriceTicks: 100250000n,
    fills: [{ priceTicks: 100250000n, sizeTicks: 3250000n }],
  });
  const sell = sweep(3, 'sell', '98.5').execution;
  assert.deepEqual(sell.fills.map(fill => [fill.priceTicks, fill.sizeTicks]), [[99500000n, 4000000n], [98500000n, 1000000n]]);
  assert.equal(sell.meanPriceTicks, 99300000n);
  assert.equal(sweep(5).status.expected, 9007199254740995n);
  assert.equal(sweep(5).execution, null);
  assert.equal(sweep(9).execution.notionalUnits, -8000000000000n);
  assert.equal(sweep(10).execution, null);
  assert.deepEqual(sweep(12).execution, { filledTicks: 0n, remainingTicks: 5000000n, notionalUnits: 0n, meanPriceTicks: null, fills: [] });
  assert.throws(() => sweep(3, 'buy', '', '0'), /positive sweep size/);
  assert.throws(() => sweep(3, 'buy', '10.0000001'), /limit price with up to six decimals/);
  assert.deepEqual(sweep(3, 'buy', '100.25'), partial);
});

test('tick bars keep exact sequence identities and observation-time prefixes', () => {
  const csv = [
    'instrument,executed_at,observed_at,sequence,price,size',
    'LOCAL:TICK,0,0,9007199254740993,5,0.000001',
    'LOCAL:TICK,0,0,9007199254740994,-2,0.000002',
    'LOCAL:TICK,-1,5,9007199254740995,7,0.1',
  ].join('\n');
  const prior = core.recordedTickBars('LOCAL:TICK', csv, 2, '0');
  assert.deepEqual(prior, [{
    bar: { time: 0, open: 5, high: 5, low: -2, close: -2, volume: 0.000003 },
    availableAt: 0, firstSequence: 9007199254740993n, lastSequence: 9007199254740994n,
    observedTrades: 2, targetTrades: 2,
  }]);
  const after = core.recordedTickBars('LOCAL:TICK', csv, 2, '5');
  assert.deepEqual(after.slice(0, 1), prior);
  assert.equal(after[1].bar.open, 7);
  assert.equal(after[1].observedTrades, 1);
  assert.equal(after[1].availableAt, 5);
  assert.throws(() => core.recordedTickBars('LOCAL:OTHER', csv, 2), /Instrument must match/);
});

test('timeframe Wasm rolls exact signed OHLCV, omits empty buckets and reports coverage', () => {
  const source = core.parseCsv([
    'time,open,high,low,close,volume',
    '-60,-10,-5,-11,-7,0.000001',
    '0,-7,-6,-8,-6,0.1',
    '120,-6,1,-9,0,0.000002',
    '360,2,2,2,2,3',
  ].join('\n'));
  const rolled = core.aggregateTimeframe(source, 60, 180);
  assert.deepEqual(rolled, [
    { bar: { ...source[0], time: -180 }, observedBars: 1, expectedBars: 3 },
    { bar: { time: 0, open: -7, high: 1, low: -9, close: 0, volume: 0.100002 },
      observedBars: 2, expectedBars: 3 },
    { bar: source[3], observedBars: 1, expectedBars: 3 },
  ]);
  assert.deepEqual(core.aggregateTimeframe(source.slice(0, 3), 60, 180), rolled.slice(0, 2));
  assert.throws(() => core.aggregateTimeframe(source, 60, 181), /larger whole multiple/);
});

test('session timeframe Wasm anchors to the supplied open and preserves a clipped close', () => {
  const calendar = 'date,open_utc,close_utc,utc_offset_minutes,kind\n' +
    '2025-11-28,2025-11-28T14:30:00Z,2025-11-28T18:00:00Z,-300,early';
  const bars = core.parseCsv('time,open,high,low,close,volume\n' +
    '2025-11-28T17:30:00Z,-1,3,-2,1,0.000001');
  const sec = t => Date.parse('2025-11-28T' + t + 'Z') / 1000;
  assert.deepEqual(core.aggregateSessionTimeframe(calendar, bars, 3600, 7200), [{
    bar: { ...bars[0], time: sec('16:30:00') }, observedBars: 1, expectedBars: 2,
    closeTime: sec('18:00:00'), sessionOpen: sec('14:30:00'), earlyClose: true,
  }]);
  assert.throws(() => core.aggregateSessionTimeframe(calendar, [{ ...bars[0], time: sec('18:30:00') }],
    3600, 7200), /outside a session/);
});

test('drawing Wasm retains signed measurement and percentages outside the safe JS integer range', () => {
  assert.deepEqual(core.measureDrawing({
    start: { time: 10, ticks: 1 }, end: { time: 5, ticks: 2_000_000_000_000_000 },
  }), {
    elapsedSeconds: -5, priceTicks: 1_999_999_999_999_999n,
    returnPctMicros: 199_999_999_999_999_900_000_000n,
  });
  assert.equal(core.measureDrawing({
    start: { time: 0, ticks: 0 }, end: { time: 1, ticks: -1 },
  }).returnPctMicros, null);
  assert.throws(() => core.measureDrawing({
    start: { time: 0, ticks: 0 }, end: { time: 253_402_300_800, ticks: 0 },
  }), /supported UTC timestamp/);
});

test('backtest Wasm waits for observed liquidity and preserves marks and paper receipts across prefixes', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-backtest-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, bars] = await Promise.all([read('sessions'), read('bars')]);
  const paper = { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' };
  const policy = { paper, fastWindow: '2', slowWindow: '3', targetShares: '6', participation: '1000',
    slippage: '0', limitBuffer: '2000', maxWait: '3' };
  const iso = t => '2025-04-03T' + t + 'Z';
  const run = time => core.backtest('DEMO:SMA', calendar, bars, 60, iso(time), policy);
  assert.equal(core.backtestIndex(calendar, bars, 60).length, 11);
  const submitted = run('14:05:00');
  assert.deepEqual(run('14:06:00'), submitted);
  assert.equal(submitted.ledger.orders[0].status, 'open');
  assert.equal(submitted.ledger.positions.length, 0);
  const partial = run('14:07:00');
  assert.equal(partial.ledger.orders[0].status, 'partial');
  assert.equal(partial.ledger.positions[0].shares, 2n);
  const end = run('14:11:00');
  assert.equal(end.ledger.cash, 957800000n);
  assert.equal(end.ledger.realized, -42200000n);
  assert.equal(end.marks.length, 10);
  assert.deepEqual(end.marks.slice(0, partial.marks.length), partial.marks);
});

test('walk-forward Wasm decodes complete chronological folds and training-only scores', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-backtest-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, bars] = await Promise.all([read('sessions'), read('bars')]);
  const paper = { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' };
  const execution = { paper, fastWindow: '2', slowWindow: '3', targetShares: '6', participation: '1000',
    slippage: '0', limitBuffer: '2000', maxWait: '3' };
  const config = { trainingBars: '6', testBars: '2', candidates: '2:3, 1:2' };
  const run = (at, settings = config) => core.walkForward('DEMO:SMA', calendar, bars, 60,
    '2025-04-03T' + at + 'Z', execution, settings);
  assert.deepEqual(run('14:08:00'), []);
  const [first] = run('14:09:00');
  assert.deepEqual(first.selected, { fast: 1, slow: 2 });
  assert.deepEqual(first.scores.map(score => [score.fast, score.slow, score.equity, score.fills]), [
    [1, 2, 1003400000n, 1], [2, 3, 997800000n, 1],
  ]);
  assert.equal(first.test.marks[0].cash, 1000000000n);
  assert.deepEqual(first.test.marks.map(mark => mark.at), [first.testStart, first.testEnd]);
  const final = run('14:11:00');
  assert.equal(final.length, 2);
  assert.deepEqual(final[0], first);
  assert.ok(final[1].testStart > first.testEnd);
  assert.throws(() => run('14:11:00', { ...config, candidates: '1:2, 1:2' }), /unique SMA pairs/);
});

test('seeded scenario Wasm preserves path order, cutoff and unsigned 64-bit seeds', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-backtest-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, bars] = await Promise.all([read('sessions'), read('bars')]);
  const paper = { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' };
  const execution = { paper, fastWindow: '1', slowWindow: '2', targetShares: '6', participation: '1000',
    slippage: '10', limitBuffer: '2000', maxWait: '3' };
  const cutoff = '2025-04-03T14:10:00Z';
  const seed = '18446744073709551615';
  const run = (history, value = seed, at = cutoff) => core.scenarios('DEMO:SMA', calendar, history, 60, at,
    execution, { seed: value, paths: '64', horizon: '5' });
  const result = run(bars);
  assert.equal(result.seed, BigInt(seed));
  assert.equal(result.eligibleMoves, 8);
  assert.equal(result.anchor, Date.parse('2025-04-03T14:04:00Z') / 1000);
  assert.equal(result.lastObserved, Date.parse(cutoff) / 1000);
  assert.equal(result.paths.length, 64);
  assert.deepEqual(result.baseline, { endingEquity: 1000000000n, maxDrawdown: 0n, maxExposure: 0n });
  assert.deepEqual(result.endingEquity, { p05: 976234700n, p50: 1000000000n, p95: 1019746068n });
  assert.deepEqual(result.maxDrawdown, { p05: 0n, p50: 2637560n, p95: 23765300n });
  assert.deepEqual(result.maxExposure, { p05: 0n, p50: 40444434n, p95: 105300000n });
  assert.deepEqual(result.paths[0], { endingEquity: 997353920n, maxDrawdown: 2646080n, maxExposure: 46080000n });
  const rows = bars.trimEnd().split('\n');
  const later = rows[rows.length - 1].split(',');
  later[later.length - 1] = '0';
  rows[rows.length - 1] = later.join(',');
  assert.deepEqual(run(rows.join('\n')), result);
  const different = run(bars, '0');
  assert.deepEqual(different.baseline, result.baseline);
  assert.notDeepEqual(different.paths, result.paths);
  assert.equal(result.lossPaths, result.paths.filter(path => path.endingEquity < result.startingCash).length);
  assert.throws(() => run(bars, (BigInt(seed) + 1n).toString()), /unsigned 64-bit/);
  assert.throws(() => run(bars, seed, '2025-04-03T14:02:00Z'), /anchor and every horizon bar/);
});

test('paper replay Wasm reconciles cash, fees and observed unique fills', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-paper-events.csv', import.meta.url), 'utf8');
  const config = { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' };
  const at = time => core.paperReplay(csv, '2025-04-03T' + time + 'Z', config);
  assert.equal(core.paperIndex(csv).length, 9);
  const partial = at('14:02:00');
  assert.equal(partial.cash, 801600000n);
  assert.equal(partial.reserved, 300600000n);
  assert.deepEqual(partial.receipts.map(entry => [entry.id, entry.status, entry.fee]), [
    ['OPEN', 'accepted', 0n], ['EARLY', 'price-time', 0n], ['FILL1', 'accepted', 2400000n],
  ]);
  const end = at('14:08:00');
  assert.equal(end.cash, 663700000n);
  assert.equal(end.realized, 13000000n);
  assert.equal(end.halted, true);
  assert.equal(end.receipts.at(-1).status, 'halted');
  assert.equal(end.orders.find(order => order.id === 'PENDING').status, 'canceled');
  assert.deepEqual(at('14:02:00'), partial);
});

test('alert replay Wasm returns auditable and stable crossing IDs at each cutoff', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-alert-' + name + '.csv', import.meta.url), 'utf8');
  const [rules, observations] = await Promise.all([read('rules'), read('observations')]);
  const iso = t => '2025-04-03T' + t + 'Z';
  const run = (at, known) => core.alertReplay(rules, observations, iso(at), iso(known));
  assert.equal(core.alertIndex(rules, observations), Date.parse(iso('14:08:00')) / 1000);
  assert.deepEqual(run('14:08:00', '14:02:00').map(record => record.id), ['LEVEL/R1/O2']);
  const records = run('14:08:00', '14:08:00');
  assert.equal(records.length, 8);
  assert.equal(records[2].id, 'MEAN/R1/O2C');
  assert.equal(records[2].previous.ticks, '6000000');
  assert.equal(records[2].previous.comparisonNumerator, '15000000');
  assert.equal(records[2].current.comparisonNumerator, '12000000');
  assert.equal(records[2].current.comparisonCount, 3);
  assert.deepEqual(run('14:08:00', '14:08:00'), records);
});

test('option chain Wasm exposes correct IV, gated underlying and invalid spread reasons', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-option-' + name + '.csv', import.meta.url), 'utf8');
  const [underlying, quotes] = await Promise.all([read('underlying'), read('quotes')]);
  const iso = t => '2025-04-03T' + t + 'Z';
  assert.deepEqual(core.optionIndex(underlying, quotes), {
    instrument: 'DEMO:OPT', currency: 'USD', firstObservedAt: Date.parse(iso('13:59:00')) / 1000,
  });
  const snapshot = (effective, known, age = 300) => core.optionSnapshot(underlying, quotes, iso(effective), iso(known), age);
  const current = snapshot('14:00:00', '14:00:00');
  const row = id => current.options.find(item => item.id === id);
  assert.equal(current.underlying.spot, 100000000n);
  assert.equal(row('APR-C100').exerciseStyle, 'european');
  assert.ok(Math.abs(row('APR-C100').result.volatility - 0.2) < 2e-8);
  assert.ok(Math.abs(row('APR-P100').result.delta + 0.416553855) < 2e-8);
  assert.equal(row('APR-C100').bid, 8807321n);
  assert.equal(row('APR-P110').result, 'crossed');
  assert.equal(row('APR-C105').result, 'missing-bid-ask');
  assert.equal(row('APR-C90'), undefined);
  assert.ok(snapshot('14:00:00', '14:02:00').options.some(item => item.id === 'APR-C90'));
  assert.equal(snapshot('14:00:00', '14:05:00').underlying.spot, 100500000n);
  assert.equal(snapshot('14:01:00', '14:05:00').underlying.spot, 101000000n);
  assert.equal(snapshot('14:00:00', '14:00:00', 0).options.find(item => item.id === 'APR-C100').result, 'stale-underlying');
  assert.throws(() => snapshot('14:00:00', '14:00:00', -1), /Maximum quote age/);
});

test('American option Wasm pricing uses the observed contract and underlying at separate cutoffs', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-option-' + name + '.csv', import.meta.url), 'utf8');
  const [underlying, quotes] = await Promise.all([read('underlying'), read('exercise-quotes')]);
  const iso = t => '2025-04-03T' + t + 'Z';
  const value = (known, contract = 'APR-AM-C90') =>
    core.americanOptionPrice(underlying, quotes, contract, iso('14:00:00'), iso(known), 300, 0.25, 128);
  assert.equal(value('14:01:59'), 'missing-contract');
  assert.equal(value('14:02:00', 'APR-C100'), 'european-contract');
  const snapshot = core.optionSnapshot(underlying, quotes, iso('14:00:00'), iso('14:02:00'), 300);
  const american = snapshot.options.find(row => row.id === 'APR-AM-C90');
  assert.equal(american.exerciseStyle, 'american');
  assert.equal(american.result, 'american-volatility-required');
  const before = value('14:02:00');
  assert.ok(Math.abs(before - 16.24775629746149) < 1e-10);
  assert.ok(value('14:03:00') > before);
  assert.equal(value('14:02:00'), before);
  const implied = (known, age = 300) =>
    core.americanOptionImplied(underlying, quotes, 'APR-AM-C90', iso('14:00:00'), iso(known), age, 128);
  assert.equal(implied('14:01:59'), 'missing-contract');
  assert.equal(implied('14:02:00', 0), 'stale-underlying');
  const first = implied('14:02:00');
  const revised = implied('14:03:00');
  assert.ok(Math.abs(first.volatility - 0.249590854657967) < 1e-10);
  assert.ok(Math.abs(revised.volatility - 0.238200742105658) < 1e-10);
  assert.ok(Math.abs(first.price - 16.234568) < 1e-10);
  assert.deepEqual(implied('14:02:00'), first);
});

test('American cash-dividend Wasm replay selects exact revision amounts and keeps payout provenance', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-option-' + name + '.csv', import.meta.url), 'utf8');
  const [underlying, quotes, cash] = await Promise.all([read('underlying'), read('exercise-quotes'), read('cash-dividends')]);
  const iso = time => '2025-04-03T' + time + 'Z';
  const price = (known, data = cash, effective = iso('14:00:00'), age = 300) =>
    core.americanOptionCashPrice(underlying, quotes, data, 'APR-AM-C90', effective, known, age, 0.25, 128);
  const early = price(iso('14:03:59'));
  assert.deepEqual(early.dividends, []);
  assert.equal(early.price, core.americanOptionPrice(
    underlying, quotes, 'APR-AM-C90', iso('14:00:00'), iso('14:03:59'), 300, 0.25, 128,
  ));
  const first = price(iso('14:04:00'));
  const combined = price(iso('14:05:00'));
  const revised = price(iso('14:06:00'));
  const cancelled = price(iso('14:07:00'));
  assert.deepEqual(revised.dividends.map(row => [row.id, row.amountPerShare]), [['EXTRA', 1000000n], ['MAIN', 9000000n]]);
  assert.equal(revised.dividends[1].payAt, Date.parse('2025-10-08T14:00:00Z') / 1000);
  assert.equal(revised.dividends[1].observedAt, Date.parse(iso('14:06:00')) / 1000);
  assert.ok(early.price > first.price && first.price > combined.price && combined.price > revised.price);
  assert.ok(cancelled.price > revised.price);
  assert.deepEqual(price(iso('14:04:00')), first);
  const exAt = '2025-10-03T14:00:00Z';
  assert.equal(price(exAt, cash, '2025-10-03T13:59:59Z', 0xffffffff).dividends.length, 1);
  assert.deepEqual(price(exAt, cash, exAt, 0xffffffff).dividends, []);
  assert.throws(() => price(iso('14:04:00'), cash.replaceAll(',USD,', ',EUR,')), /dividend currency/);
});

test('American cash-dividend implied volatility reprices the observed midpoint after revisions', async () => {
  const read = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-option-' + name + '.csv', import.meta.url), 'utf8');
  const [underlying, quotes, cash] = await Promise.all([read('underlying'), read('exercise-quotes'), read('cash-dividends')]);
  const iso = time => '2025-04-03T' + time + 'Z';
  const solve = (known, data = quotes) => core.americanOptionCashImplied(
    underlying, data, cash, 'APR-AM-C90', iso('14:00:00'), iso(known), 300, 128,
  );
  assert.equal(solve('14:01:59'), 'missing-contract');
  const before = solve('14:03:59');
  assert.deepEqual(before.dividends, []);
  assert.equal(before.volatility, core.americanOptionImplied(
    underlying, quotes, 'APR-AM-C90', iso('14:00:00'), iso('14:03:59'), 300, 128,
  ).volatility);
  const initial = solve('14:04:00');
  const revised = solve('14:06:00');
  const cancelled = solve('14:07:00');
  assert.deepEqual(revised.dividends.map(row => [row.id, row.amountPerShare]), [['EXTRA', 1000000n], ['MAIN', 9000000n]]);
  assert.deepEqual(cancelled.dividends.map(row => row.id), ['MAIN']);
  assert.ok(before.volatility < initial.volatility && initial.volatility < cancelled.volatility && cancelled.volatility < revised.volatility);
  for (const [time, value] of [['14:04:00', initial], ['14:06:00', revised], ['14:07:00', cancelled]]) {
    assert.ok(Math.abs(value.price - 16.234568) < 1e-10);
    assert.equal(core.americanOptionCashPrice(
      underlying, quotes, cash, 'APR-AM-C90', iso('14:00:00'), iso(time), 300, value.volatility, 128,
    ).price, value.price);
  }
  assert.deepEqual(solve('14:04:00'), initial);
  const withSpread = spread => quotes.replace(/^(APR-AM-C90,[^\r\n]*),16\.214568,16\.254568$/m, '$1,' + spread);
  assert.equal(solve('14:04:00', withSpread('17,16')), 'crossed');
  assert.equal(solve('14:04:00', withSpread(',16')), 'missing-bid-ask');
});

test('macro calendar Wasm preserves public and observed times and revision lineage', async () => {
  const data = await readFile(new URL('../crates/core/tests/fixtures/synthetic-macro-calendar.csv', import.meta.url), 'utf8');
  const iso = t => '2025-04-03T' + t + 'Z';
  const asOf = (published, known) => core.macroAsOf(data, iso(published), iso(known));
  assert.equal(core.macroIndex(data), Date.parse(iso('13:02:00')) / 1000);
  assert.deepEqual(asOf('14:30:00', '14:31:59')[0].actualHistory, []);
  assert.deepEqual(asOf('14:29:59', '14:52:00')[0].actualHistory, []);
  assert.deepEqual(asOf('14:30:00', '14:32:00')[0].actualHistory.map(r => r.value), [2700000n]);
  const revised = asOf('14:52:00', '14:52:00')[0];
  assert.equal(revised.forecast.value, 2500000n);
  assert.deepEqual(revised.actualHistory.map(r => [r.recordId, r.value, r.supersedes]), [
    ['CPI-A0', 2700000n, null], ['CPI-A1', 2600000n, 'CPI-A0'], ['CPI-A2', 2800000n, 'CPI-A1'],
  ]);
  assert.throws(() => core.macroIndex(data.replace('2.8,CPI-A1', '2.8,CPI-A0')), /linear revision chain/);
});

test('financial Wasm bridge returns exact balances and revision-specific multiples', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-financial-' + name + '.csv', import.meta.url), 'utf8');
  const [filings, caps] = await Promise.all([fixture('filings'), fixture('market-caps')]);
  const iso = t => '2025-04-03T' + t + 'Z';
  assert.deepEqual(core.financialIndex(filings, caps).map(row => row.id), ['DEMO-ALFA', 'DEMO-BETA']);
  const at = (known, issuer = 'DEMO-ALFA') => core.financialAsOf(filings, caps, issuer, iso('14:00:00'), iso(known));
  const original = at('14:19:59');
  assert.deepEqual(original.priceEarnings, { kind: 'value', units: 10000000n });
  assert.equal(original.marketCap.ticks, 12000000000000000n);
  const revised = at('14:20:00');
  assert.equal(revised.filing.sourceId, 'ALFA-FY24-A1');
  assert.equal(revised.filing.operatingCashFlow, -250000000000000n);
  assert.deepEqual(revised.priceEarnings, { kind: 'value', units: 15000000n });
  assert.deepEqual(revised.priceBook, { kind: 'missing-denominator' });
  assert.deepEqual(at('14:25:00'), revised);
  assert.deepEqual(at('14:35:00').priceEarnings, { kind: 'value', units: 20000000n });
  assert.deepEqual(at('14:35:00', 'DEMO-BETA').priceEarnings, { kind: 'nonpositive-denominator' });
  assert.throws(() => at('14:00:00', 'UNKNOWN'), /Select an issuer/);
});

test('quarterly Wasm replay keeps publication vintages and exact trailing amounts independent of annual multiples', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-financial-' + name + '.csv', import.meta.url), 'utf8');
  const [filings, caps] = await Promise.all([fixture('periods'), fixture('market-caps')]);
  const snapshot = (time, reports = filings) => core.financialSnapshot(
    reports, caps, 'DEMO-ALFA', '2025-04-03T14:00:00Z', '2025-04-03T' + time + 'Z');
  const early = snapshot('14:04:59');
  assert.deepEqual(early.quarters.map(row => row.sourceId), ['ALFA-Q1', 'ALFA-Q3', 'ALFA-Q4']);
  assert.deepEqual(early.trailing, { kind: 'insufficient-quarters' });
  assert.deepEqual(early.quarterlyValuation, {
    priceEarnings: null, priceSales: null, priceBook: { kind: 'value', units: 4000000n },
  });
  const complete = snapshot('14:05:00');
  assert.deepEqual(complete.trailing, { kind: 'available', currency: 'USD',
    revenue: 6000000000000010n, commonNetIncome: 1200000000000010n, operatingCashFlow: 700000000000003n });
  assert.deepEqual(complete.quarterlyValuation.priceEarnings, { kind: 'value', units: 10000000n });
  const revised = snapshot('14:22:00');
  assert.equal(revised.filing.sourceId, 'ALFA-FY24-A1');
  assert.equal(revised.quarters[3].sourceId, 'ALFA-Q4-A1');
  assert.deepEqual(revised.trailing, { kind: 'available', currency: 'USD',
    revenue: 8000000000000010n, commonNetIncome: null, operatingCashFlow: -250000000000005n });
  assert.deepEqual(revised.quarterlyValuation, {
    priceEarnings: { kind: 'missing-denominator' },
    priceSales: { kind: 'value', units: 1500000n },
    priceBook: { kind: 'missing-denominator' },
  });
  assert.deepEqual(snapshot('14:05:00').trailing, complete.trailing);
  assert.equal(snapshot('14:05:00', filings.replace('14:05:00Z,USD', '14:05:00Z,EUR')).trailing.kind, 'currency');
  assert.equal(snapshot('14:05:00', filings.replace('2024-04-01,2024-06-30', '2024-04-02,2024-06-30')).trailing.kind, 'noncontiguous');
});

test('point-in-time sector breadth uses exact closes even when percentage and weight are zero', async () => {
  const [membership, prices, sectors] = await Promise.all(['universe', 'universe-prices', 'universe-sectors'].map(name =>
    readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')));
  const start = '2025-06-02T14:00:00Z';
  const effective = '2025-06-02T14:10:00Z';
  const revision = prices.trimEnd() + '\nDEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:13:00Z,49.999999\n';
  const metadata = sectors.replace('Financials,0.4', 'Financials,0');
  const query = known => core.sectorHeatmap(membership, revision, metadata, start, effective, known);
  const before = query(effective);
  assert.deepEqual(before.breadth, { advancing: 1, declining: 0, unchanged: 0, missing: 1, netAdvances: 1 });
  assert.deepEqual(before.groups.find(group => group.sector === 'Financials').breadth,
    { advancing: 0, declining: 0, unchanged: 0, missing: 1, netAdvances: null });
  const known = '2025-06-02T14:13:00Z';
  const after = query(known);
  const financials = after.groups.find(group => group.sector === 'Financials');
  assert.equal(financials.listings[0].returnUnits, 0n);
  assert.equal(financials.knownWeight, 0);
  assert.deepEqual(financials.breadth, { advancing: 0, declining: 1, unchanged: 0, missing: 0, netAdvances: -1 });
  assert.deepEqual(after.breadth, { advancing: 1, declining: 1, unchanged: 0, missing: 0, netAdvances: 0 });
  assert.deepEqual(core.compareSectorHeatmaps(membership, revision, metadata, start,
    { effective, known: effective }, { effective, known }), { before, after });
  assert.deepEqual(query(effective), before);
});

test('sector heatmap Wasm bridge groups the screen and preserves weighted coverage', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-universe' + name + '.csv', import.meta.url), 'utf8');
  const [members, prices, sectors] = await Promise.all([fixture(''), fixture('-prices'), fixture('-sectors')]);
  const iso = t => '2025-06-02T' + t + 'Z';
  const map = (end, known) => core.sectorHeatmap(members, prices, sectors, iso('14:00:00'), iso(end), iso(known));
  const added = map('14:10:00', '14:10:00');
  assert.deepEqual([added.knownWeight, added.coveredWeight, added.contribution], [1000000, 600000, 12000n]);
  assert.deepEqual(added.groups.map(group => [group.sector, group.weightedReturn, group.listings[0].listingId]), [
    ['Technology', 20000n, 'ALFA-001'], ['Financials', null, 'BETA-001'],
  ]);
  assert.equal(map('14:10:00', '14:12:00').contribution, 60000n);
  const revised = map('14:10:00', '14:16:00').groups;
  assert.deepEqual(revised.map(group => [group.sector, group.weightedReturn]), [['Technology', 16000n]]);
  const latest = revised[0].listings[1];
  assert.deepEqual(latest, {
    listingId: 'BETA-001', instrument: 'DEMO:BETA', rank: 2, returnUnits: 10000n,
    weight: 400000, effectiveAt: Date.parse(iso('14:05:00')) / 1000,
    observedAt: Date.parse(iso('14:16:00')) / 1000, contribution: 4000n,
  });
  assert.deepEqual(map('14:35:00', '14:35:00'), { knownWeight: 0, coveredWeight: 0, contribution: null, groups: [],
    breadth: { advancing: 0, declining: 0, unchanged: 0, missing: 0, netAdvances: null } });
  const relisted = map('14:45:00', '14:45:00').groups[0];
  assert.equal(relisted.sector, null);
  assert.equal(relisted.listings[0].weight, null);
});

test('sector comparison Wasm bridge preserves both heatmaps and empty snapshots', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-universe' + name + '.csv', import.meta.url), 'utf8');
  const [members, prices, sectors] = await Promise.all([fixture(''), fixture('-prices'), fixture('-sectors')]);
  const metadata = sectors.replace('Technology,0.4', 'Technology,0.25');
  const iso = t => '2025-06-02T' + t + 'Z';
  const baseline = iso('14:00:00');
  const makeCutoff = (effective, known) => ({ effective: iso(effective), known: iso(known) });
  const before = makeCutoff('14:10:00', '14:10:00');
  const after = makeCutoff('14:10:00', '14:16:00');
  const compare = (left, right) => core.compareSectorHeatmaps(members, prices, metadata, baseline, left, right);
  const single = ({ effective, known }) => core.sectorHeatmap(members, prices, metadata, baseline, effective, known);
  const result = compare(before, after);
  assert.deepEqual(result, { before: single(before), after: single(after) });
  assert.equal(result.before.groups[1].listings[0].returnUnits, null);
  assert.deepEqual([result.after.knownWeight, result.after.coveredWeight, result.after.contribution], [850000, 850000, 17059n]);
  const empty = makeCutoff('14:35:00', '14:35:00');
  const relisted = makeCutoff('14:45:00', '14:45:00');
  assert.deepEqual(compare(empty, relisted), { before: single(empty), after: single(relisted) });
  assert.equal(compare(empty, relisted).after.groups[0].listings[0].listingId, 'BETA-002');
});

test('screen Wasm bridge retains missing ends, revisions and precise rank units', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-universe' + name + '.csv', import.meta.url), 'utf8');
  const [membership, prices] = await Promise.all([fixture(''), fixture('-prices')]);
  const iso = t => '2025-06-02T' + t + 'Z';
  const rows = (end, known) => core.universeScreen(membership, prices, iso('14:00:00'), iso(end), iso(known));
  assert.deepEqual(rows('14:10:00', '14:11:59').map(r => [r.listingId, r.rank, r.returnUnits]), [
    ['ALFA-001', 1, 20000n], ['BETA-001', null, null],
  ]);
  assert.deepEqual(rows('14:10:00', '14:12:00')[0], {
    listingId: 'BETA-001', instrument: 'DEMO:BETA', rank: 1, returnUnits: 120000n,
    baseline: { ticks: 50000000n, observedAt: Date.parse(iso('14:00:00')) / 1000 },
    current: { ticks: 56000000n, observedAt: Date.parse(iso('14:12:00')) / 1000 },
  });
  assert.equal(rows('14:10:00', '14:16:00')[0].listingId, 'ALFA-001');
  assert.equal(rows('14:20:00', '14:25:00').length, 1);
  assert.deepEqual(rows('14:35:00', '14:35:00'), []);
  assert.equal(rows('14:50:00', '14:50:00')[1].current, null);
  assert.throws(() => core.universeScreen(membership, prices, iso('14:12:00'), iso('14:10:00'), iso('14:12:00')), /Baseline/);
  assert.throws(() => core.universeScreen(membership, prices.replace('DEMO-BASKET', 'WRONG'), iso('14:00:00'), iso('14:10:00'), iso('14:16:00')), /IDs must match/);
});

test('relative series Wasm bridge preserves missing points, revisions and listing state', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-universe' + name + '.csv', import.meta.url), 'utf8');
  const [membership, quotes] = await Promise.all([fixture(''), fixture('-prices')]);
  const prices = quotes +
    'DEMO-BASKET,ALFA-001,2025-06-02T14:12:00Z,2025-06-02T14:12:00Z,105\n' +
    'DEMO-BASKET,BETA-001,2025-06-02T14:12:00Z,2025-06-02T14:13:00Z,57\n';
  const iso = t => '2025-06-02T' + t + 'Z';
  const series = (end, known, rightId = 'BETA-001') => core.relativeSeries(
    membership, prices, 'ALFA-001', rightId, iso('14:10:00'), iso(end), iso(known),
  );
  const missing = series('14:12:00', '14:12:00');
  assert.equal(missing.length, 2);
  assert.equal(missing[0].spreadUnits, 0n);
  assert.deepEqual(missing[1].right, { membership: 'member', close: null, returnUnits: null });
  assert.equal(missing[1].spreadUnits, null);
  const observed = series('14:12:00', '14:13:00')[1];
  assert.deepEqual(observed.right, {
    membership: 'member', close: { ticks: 57000000n, observedAt: Date.parse(iso('14:13:00')) / 1000 },
    returnUnits: 17857n,
  });
  assert.equal(observed.spreadUnits, 11555n);
  assert.equal(series('14:12:00', '14:16:00')[1].spreadUnits, -99301n);
  const removed = series('14:20:00', '14:25:00').at(-1);
  assert.equal(removed.effectiveAt, Date.parse(iso('14:20:00')) / 1000);
  assert.deepEqual(removed.left, { membership: 'removed', close: null, returnUnits: null });
  assert.equal(removed.spreadUnits, null);
  assert.throws(() => series('14:12:00', '14:16:00', 'ALFA-001'), /distinct listing IDs/);
  assert.throws(() => series('14:12:00', '14:16:00', 'BETA-001\n'), /valid listing IDs/);
});

test('Wasm universe queries gate each listing by knowledge and effective time', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-universe.csv', import.meta.url), 'utf8');
  const iso = t => '2025-06-02T' + t + 'Z';
  const state = (end, known) => core.universeAsOf(csv, iso(end), iso(known))
    .map(row => [row.listingId, row.status, row.changeId]);
  const book = core.universeIndex(csv);
  assert.equal(book.name, 'DEMO-BASKET');
  assert.equal(book.checkpoints.length, 11);
  assert.deepEqual(state('13:59:59', '15:20:00'), []);
  assert.deepEqual(state('14:10:00', '14:04:59'), [['ALFA-001', 'member', 'ALFA-BASE']]);
  assert.deepEqual(state('14:10:00', '14:05:00'), [['ALFA-001', 'member', 'ALFA-BASE'], ['BETA-001', 'member', 'BETA-JOIN']]);
  assert.deepEqual(state('14:20:00', '14:25:00')[0], ['ALFA-001', 'removed', 'ALFA-REMOVE']);
  const delisted = core.universeAsOf(csv, iso('14:30:00'), iso('14:35:00')).at(-1);
  assert.deepEqual(delisted, { listingId: 'BETA-001', instrument: 'DEMO:BETA', status: 'delisted', changeId: 'BETA-DELIST',
    effectiveAt: Date.parse(iso('14:30:00')) / 1000, observedAt: Date.parse(iso('14:35:00')) / 1000 });
  assert.deepEqual(state('14:45:00', '14:45:00').at(-1), ['BETA-002', 'member', 'BETA-NEW']);
  assert.deepEqual(state('15:20:00', '15:04:59')[0], ['ALFA-001', 'removed', 'ALFA-PLANNED']);
  assert.deepEqual(state('15:20:00', '15:05:00')[0], ['ALFA-001', 'member', 'ALFA-RETURN']);
  assert.throws(() => core.universeAsOf(csv, '2025-06-31T14:00:00Z', iso('14:35:00')), /UTC timestamps/);
});

test('portfolio FX replays exact source currency evidence without translating unavailable rates', async () => {
  const rates = await readFile(new URL('../crates/core/tests/fixtures/synthetic-portfolio-fx.csv', import.meta.url), 'utf8');
  const at = time => '2025-06-02T14:' + time + ':00Z';
  const amounts = [{ currency: 'USD', subtotal: 70000000n }, { currency: 'EUR', subtotal: 225000000n },
    { currency: 'JPY', subtotal: 1000000n }];
  const run = (known, reporting = 'USD', effective = '45') => core.portfolioFxAsOf(rates, reporting, at(effective), at(known), amounts);
  const early = run('45');
  assert.equal(early.knownSubtotal, 70000000n);
  assert.deepEqual(early.rows.map(row => [row.currency, row.converted, row.rate]), [
    ['EUR', null, null], ['JPY', null, null], ['USD', 70000000n, null],
  ]);
  const original = run('46');
  assert.equal(original.knownSubtotal, 340000000n);
  assert.deepEqual(original.rows[0].rate, {
    baseCurrency: 'EUR', quoteCurrency: 'USD', rateAt: Date.parse(at('40')) / 1000,
    observedAt: Date.parse(at('46')) / 1000, rateTicks: 1200000n, inverted: false,
  });
  assert.equal(run('49').knownSubtotal, 362500000n);
  assert.deepEqual(run('50'), run('49'));
  assert.deepEqual(run('45'), early);
  assert.equal(run('49', 'USD', '46').knownSubtotal, 351250000n);
  const inverse = run('49', 'EUR');
  assert.equal(inverse.knownSubtotal, 278846154n);
  assert.equal(inverse.rows[2].converted, 53846154n);
  assert.equal(inverse.rows[2].rate.inverted, true);
  assert.equal(run('49', 'CAD').knownSubtotal, null);
  const wide = (1n << 127n) - 1n;
  const amount = [{ currency: 'EUR', subtotal: wide }];
  assert.equal(core.portfolioFxAsOf(rates.replace('1.2\n', '1\n'), 'USD', at('45'), at('46'), amount).knownSubtotal, wide);
  assert.throws(() => core.portfolioFxAsOf(rates, 'USD', at('45'), at('46'), amount), /exceeds the supported fixed-point range/);
});

test('point-in-time total returns keep exact split and dividend revisions and replay gaps', async () => {
  const fixture = kind => readFile(new URL('../crates/core/tests/fixtures/synthetic-total-return-' + kind + '.csv', import.meta.url), 'utf8');
  const [calendar, history, splitsCsv, dividendsCsv] = await Promise.all(['sessions', 'bars', 'splits', 'dividends'].map(fixture));
  const bars = core.parseCsv(history);
  const source = { instrument: 'DEMO:TOTAL', currency: 'USD', splitsCsv, dividendsCsv };
  const at = timestamp => Date.parse(timestamp) / 1000;
  const report = (timestamp, inputs = source) => core.sessionTotalReturns(calendar, 60, bars, at(timestamp), inputs);
  assert.equal(report('2025-06-03T14:01:29Z').length, 1);
  const before = report('2025-06-03T14:01:30Z');
  assert.deepEqual([before[1].prior.ticks, before[1].current.ticks, before[1].splitNumerator,
    before[1].splitDenominator, before[1].cashTicks, before[1].percent, before[1].indexTicks],
  [100000000n, 49000000n, 2n, 1n, 3000000n, 1000000n, 101000000n]);
  assert.deepEqual(report('2025-06-04T14:00:14Z'), before);
  const after = report('2025-06-04T14:00:15Z')[1];
  assert.deepEqual([after.dividendReportAt, after.cashTicks, after.percent, after.indexTicks],
    [at('2025-06-04T14:00:15Z'), 3500000n, 1500000n, 101500000n]);
  const final = report('2025-06-09T14:02:00Z');
  assert.equal(final[2].indexTicks, 113928571n);
  assert.deepEqual(final.slice(3).map(row => row.status), ['missing-close', 'missing-prior', 'complete']);
  assert.deepEqual([final[5].percent, final[5].indexTicks], [5000000n, null]);
  assert.equal(report('2025-06-04T14:02:00Z', { ...source, currency: 'EUR' })[1].status, 'currency-mismatch');
  assert.deepEqual(report('2025-06-03T14:01:30Z'), before);
});

test('benchmark session returns apply independent reports at the shared cutoff', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-total-return-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, source, splitsCsv, dividendsCsv, benchmarkBars, benchmarkDividends] =
    await Promise.all(['sessions', 'bars', 'splits', 'dividends', 'benchmark-bars', 'benchmark-dividends'].map(fixture));
  const series = { instrument: 'DEMO:TOTAL', bars: core.parseCsv(source), splitsCsv, dividendsCsv };
  const benchmark = { instrument: 'DEMO:BENCHMARK', bars: core.parseCsv(benchmarkBars), dividendsCsv: benchmarkDividends };
  const at = timestamp => Date.parse(timestamp) / 1000;
  const run = (time, input = benchmark) => core.compareSessionTotalReturns(calendar, 60, at(time), 'USD', series, input);
  const original = run('2025-06-03T14:01:30Z');
  assert.equal(run('2025-06-03T14:01:29Z').length, 1);
  assert.equal(original[1].activePercent, 250000n);
  assert.equal(run('2025-06-04T14:00:15Z')[1].activePercent, 750000n);
  const revised = run('2025-06-04T14:01:00Z')[1];
  assert.deepEqual([revised.series.percent, revised.benchmark.percent, revised.activePercent], [1500000n, 1750000n, -250000n]);
  assert.equal(revised.benchmark.dividendReportAt, at('2025-06-04T14:01:00Z'));
  const final = run('2025-06-09T14:02:00Z');
  assert.equal(final[3].series.status, 'missing-close');
  assert.equal(final[4].benchmark.status, 'missing-close');
  assert.deepEqual([final[5].series.percent, final[5].benchmark.percent, final[5].activePercent], [5000000n, null, null]);
  assert.deepEqual(run('2025-06-03T14:01:30Z'), original);
  assert.throws(() => run('2025-06-03T14:01:30Z', series), /different instruments/);
});

test('provider prices preserve the final-bar time and the independently reported evidence', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-total-return-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, seriesCsv, benchmarkCsv, splitsCsv, dividendsCsv, benchmarkCash] =
    await Promise.all(['sessions', 'provider-series', 'provider-benchmark', 'splits', 'dividends', 'benchmark-dividends'].map(fixture));
  const series = { instrument: 'DEMO:TOTAL', prices: { kind: 'provider', csv: seriesCsv }, splitsCsv, dividendsCsv };
  const benchmark = { instrument: 'DEMO:BENCHMARK', prices: { kind: 'provider', csv: benchmarkCsv }, dividendsCsv: benchmarkCash };
  const at = text => Date.parse(text) / 1000;
  const run = seconds => core.compareObservedSessionTotalReturns(calendar, 60,
    at('2025-06-03T' + seconds + 'Z'), 'USD', series, benchmark);
  assert.deepEqual(core.providerHistoryIdentity(seriesCsv), { instrument: 'DEMO:TOTAL', provider: 'synthetic-series' });
  assert.equal(run('14:01:29').length, 1);
  const late = run('14:01:30')[1];
  assert.equal(late.series.status, 'missing-close');
  assert.equal(late.series.currentPriceObservation, null);
  assert.equal(late.benchmark.current.at, at('2025-06-03T14:01:30Z'));
  assert.equal(late.benchmark.currentPriceObservation.observedAt, at('2025-06-03T14:01:20Z'));
  const original = run('14:01:40');
  assert.equal(original[1].activePercent, 250000n);
  assert.deepEqual(original[1].series.currentPriceObservation, {
    barAt: at('2025-06-03T14:01:00Z'), observedAt: at('2025-06-03T14:01:40Z'), action: 'upsert',
  });
  assert.equal(run('14:01:50')[1].activePercent, 1250000n);
  const withdrawn = run('14:02:00')[1];
  assert.deepEqual([withdrawn.benchmark.current, withdrawn.benchmark.status, withdrawn.activePercent],
    [null, 'missing-close', null]);
  assert.equal(withdrawn.benchmark.currentPriceObservation.action, 'withdraw');
  assert.equal(run('14:02:10')[1].activePercent, 750000n);
  assert.deepEqual(run('14:01:40'), original);
  const single = core.observedSessionTotalReturns(calendar, 60, at('2025-06-03T14:01:40Z'), 'USD', series);
  assert.deepEqual(single[1], original[1].series);
  assert.throws(() => core.observedSessionTotalReturns(calendar, 60, at('2025-06-03T14:01:40Z'), 'USD',
    { ...series, instrument: 'DEMO:OTHER' }), /must match/);
});

test('session weekday returns retain DST, missing final bars and venue trading dates', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-weekday-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, source] = await Promise.all([fixture('sessions'), fixture('bars')]);
  const bars = core.parseCsv(source);
  const at = text => Date.parse(text) / 1000;
  const run = text => core.sessionWeekdayReturns(calendar, 60, bars, at(text));
  const before = run('2025-03-10T13:31:29Z');
  const through = run('2025-03-10T13:31:30Z');
  assert.equal(before.weekdays[0].observed, 0);
  assert.equal(before.weekdays[0].pending, 3);
  assert.equal(through.sessions[1].percent, 30000000n);
  const last = run('2025-03-23T23:56:30Z');
  assert.deepEqual(last.sessions.map(row => row.percent), [null, 30000000n, null, null, -10000000n, 0n, 25000000n]);
  assert.equal(last.sessions[3].prior, null);
  assert.equal(last.sessions.at(-1).weekday, 1);
  assert.equal(last.sessions.at(-1).tradingDate, at('2025-03-24T00:00:00Z'));
  assert.deepEqual(last.weekdays[0].distribution, {
    minimum: 0n, lowerQuartile: 12500000n, median: 25000000n, upperQuartile: 27500000n, maximum: 30000000n,
  });
  assert.deepEqual(run('2025-03-10T13:31:29Z'), before);
});

test('session relative volume Wasm preserves aligned evidence and exact observation cutoffs', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-session-volume-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, csv] = await Promise.all([fixture('calendar'), fixture('bars')]);
  const bars = core.parseCsv(csv);
  const known = value => Date.parse(value) / 1000;
  const run = cutoff => core.sessionRelativeVolume(calendar, 60, bars, 2, known(cutoff));
  assert.equal(run('2025-11-05T14:30:59Z').length, 7);
  const rows = run('2025-11-05T14:33:00Z');
  const point = rows[7];
  assert.deepEqual(point, { barIndex: 7, observedAt: known('2025-11-05T14:31:00Z'),
    offsetSeconds: 0, durationSeconds: 60, previousSessions: 2, contributingSessions: 2,
    volume: 450_000_000n, average: 150_000_000n, relative: 3_000_000n });
  assert.deepEqual([rows[6].durationSeconds, rows[6].contributingSessions, rows[6].relative], [30, 0, null]);
  assert.deepEqual([rows[8].average, rows[9].average, rows[9].relative], [null, 0n, null]);
  assert.deepEqual(run('2025-11-05T14:31:00Z'), rows.slice(0, 8));
  assert.equal(run('2025-11-07T14:31:00Z').at(-1).relative, 700_000n);
});

test('volume movement Wasm keeps warm-up, genuine zero and unavailable index updates distinct', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-volume-movement.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const raw = core.easeOfMovement(1, bars);
  assert.deepEqual(raw, [null, 2_000_000n, 2_000_000n, -3_000_000n, -4_000_000n, 0n, 0n, -18_000_000n, 8_000_000n, 8_000_000n, 0n]);
  const averaged = core.easeOfMovement(3, bars);
  assert.deepEqual(averaged, [null, null, null, 333_333n, -1_666_667n, -2_333_333n, -1_333_333n,
    -6_000_000n, -3_333_333n, -666_667n, 5_333_333n]);
  const index = core.negativeVolumeIndex(bars);
  assert.deepEqual(index, [1_000_000_000n, 1_200_000_000n, 1_200_000_000n, 1_200_000_000n, 1_066_666_667n,
    1_066_666_667n, 1_200_000_000n, 1_200_000_000n, null, 1_800_000_000n, 1_800_000_000n]);
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.easeOfMovement(3, bars.slice(0, end)), averaged.slice(0, end));
    assert.deepEqual(core.negativeVolumeIndex(bars.slice(0, end)), index.slice(0, end));
  }
});

test('portfolio income keeps dividend and delisting subtotals separate across observation vintages', async () => {
  const sources = await Promise.all(['universe', 'portfolio-holdings', 'universe-prices',
    'delisting-terms', 'portfolio-dividends'].map(name => readFile(
    new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8'
  )));
  const [membership, holdings, prices, terms, dividends] = sources;
  const utc = minute => '2025-06-02T14:' + minute + ':00Z';
  const query = (effective, known) => core.portfolioAsOf(membership, holdings, prices, terms,
    utc(effective), utc(known), dividends);
  const open = query('37', '37');
  assert.equal(open.totals.find(row => row.currency === 'USD').receivable, 70_000_000n);
  assert.equal(open.income.totals.find(row => row.currency === 'USD').receivable, 7_500_000n);
  const paid = query('55', '55');
  assert.equal(Object.hasOwn(paid.income, 'hasReportedWithholding'), false);
  assert.equal(Object.hasOwn(paid.income.dividends[0], 'withholdingPerShare'), false);
  assert.equal(Object.hasOwn(paid.income.totals[0], 'withholding'), false);
  assert.equal(paid.income.totals.find(row => row.currency === 'EUR').cash, 8_000_000n);
  assert.equal(paid.income.totals.find(row => row.currency === 'USD').cash, 5_000_000n);
  const corrected = query('55', '58');
  assert.equal(corrected.income.totals.find(row => row.currency === 'USD').cash, 4_000_000n);
  const repeated = paid.income.dividends.filter(row => row.id === 'BETA-PAYOUT');
  assert.deepEqual(repeated.map(row => [row.listing, row.entitledShares]), [['BETA-001', 10], ['BETA-002', 3]]);
  assert.deepEqual(query('55', '55'), paid);
});

test('portfolio Wasm decodes reported dividend withholding, zero net and cutoff rewind', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8');
  const [membership, holdings, prices, terms, dividends] = await Promise.all(
    ['universe', 'portfolio-holdings', 'universe-prices', 'delisting-terms', 'portfolio-dividend-withholding'].map(fixture));
  const time = minute => '2025-06-02T14:' + minute + ':00Z';
  const query = (effective, known = effective) => core.portfolioAsOf(membership, holdings, prices, terms, time(effective), time(known), dividends).income;
  assert.deepEqual(query('09', '10'), { totals: [], dividends: [], hasReportedWithholding: true });
  const ex = query('10').dividends[0];
  assert.deepEqual([ex.amount, ex.withholdingPerShare, ex.paidWithholding, ex.netPaid], [2_500_000n, 250_000n, null, null]);
  const paid = query('50');
  const full = paid.dividends.find(row => row.listing === 'BETA-001');
  assert.deepEqual([full.state, full.paidWithholding, full.netPaid], ['paid', 5_000_000n, 0n]);
  assert.deepEqual(paid.totals.find(row => row.currency === 'USD'), {
    currency: 'USD', receivable: 0n, cash: 2_300_000n, withholding: 5_200_000n,
  });
  const revised = query('55', '58');
  assert.deepEqual(revised.totals.map(row => [row.currency, row.cash, row.withholding]), [
    ['CAD', 1_600_000n, 400_000n], ['EUR', 5_400_000n, 600_000n], ['USD', 0n, 4_000_000n],
  ]);
  assert.deepEqual(query('50'), paid);
});

test('portfolio Wasm keeps late closes and delisting cash separate by listing and currency', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8');
  const [universe, holdings, prices, terms] = await Promise.all(
    ['universe', 'portfolio-holdings', 'universe-prices', 'delisting-terms'].map(fixture));
  const time = value => '2025-06-02T' + value + ':00Z';
  const value = (effective, known = effective) => core.portfolioAsOf(universe, holdings, prices, terms, time(effective), time(known));
  assert.equal(value('14:10').unvaluedPositions, 1);
  assert.equal(value('14:10').holdings[1].value, null);
  const missing = value('14:10').equityConcentration;
  assert.deepEqual(missing, [{ currency: 'USD', grossMark: 204000000n, positions: [
    { listing: 'ALFA-001', mark: 204000000n, rank: 1, weightMicros: 100000000n },
    { listing: 'BETA-001', mark: null, rank: null, weightMicros: null },
  ] }]);
  const observed = value('14:10', '14:12').equityConcentration[0];
  assert.equal(observed.grossMark, 764000000n);
  assert.deepEqual(observed.positions.map(row => [row.listing, row.weightMicros]), [['BETA-001', 73298429n], ['ALFA-001', 26701571n]]);
  assert.equal(value('14:10', '14:16').equityConcentration[0].positions[0].weightMicros, 71227080n);
  assert.deepEqual(value('14:10').equityConcentration, missing);
  assert.equal(value('14:10', '14:12').holdings[1].value, 560000000n);
  assert.equal(value('14:35').holdings[1].state, 'missing-proceeds');
  const reused = value('14:45');
  assert.equal(reused.holdings[1].instrument, reused.holdings[2].instrument);
  assert.equal(reused.holdings[1].value, 70000000n);
  assert.equal(reused.holdings[2].value, 225000000n);
  assert.deepEqual(reused.equityConcentration.map(group => [group.currency, group.grossMark, group.positions[0].listing]),
    [['EUR', 225000000n, 'BETA-002'], ['USD', null, 'ALFA-001']]);
  assert.deepEqual(value('14:50').totals[0], { currency: 'USD', sharesValue: 214000000n, receivable: 0n, cash: 70000000n });
  assert.equal(value('14:58').totals[0].cash, 64000000n);
  assert.deepEqual(value('15:04').totals[0], { currency: 'EUR', sharesValue: 0n, receivable: 0n, cash: 72000000n });
  assert.equal(value('15:05').holdings[1].value, 0n);
});

test('Wasm reconciles versioned equity targets and actual weights independently at both cutoffs', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8');
  const reports = await Promise.all(['universe', 'portfolio-holdings', 'universe-prices', 'delisting-terms', 'equity-targets'].map(fixture));
  const time = minute => '2025-06-02T14:' + minute + ':00Z';
  const query = (effective, known = effective) => core.equityTargetDriftAsOf(...reports, time(effective), time(known));
  const early = query('10');
  assert.deepEqual(early.map(row => [row.listing, row.actualWeightMicros, row.target?.weightMicros, row.driftMicros]), [
    ['ALFA-001', 100000000n, 40000000n, 60000000n], ['BETA-001', null, undefined, null],
  ]);
  assert.equal(query('10', '11')[1].target.weightMicros, 60000000n);
  assert.equal(query('10', '11')[1].driftMicros, null);
  const original = query('10', '12');
  assert.deepEqual(original.map(row => row.driftMicros), [-13298429n, 13298429n]);
  assert.deepEqual(query('10', '16').map(row => row.driftMicros), [-1227080n, 1227080n]);
  assert.deepEqual(query('10', '12'), original);
  assert.deepEqual(query('10'), early);
  const reused = query('45');
  assert.deepEqual(reused.map(row => [row.listing, row.currency, row.inEquity, row.target?.weightMicros, row.driftMicros]), [
    ['BETA-002', 'EUR', true, 100000000n, 0n], ['ALFA-001', 'USD', true, 0n, null], ['BETA-001', 'USD', false, null, null],
  ]);
  assert.equal(reused[1].target.observedAt, 1748875440);
  const [membership, holdings, prices, terms, targets] = reports;
  assert.throws(() => core.equityTargetDriftAsOf(membership, holdings, prices, terms,
    targets.replace(',60', ',61'), time('10'), time('12')), /Known USD equity targets exceed 100%/);
});

test('Wasm compares exact equity target drift and preserves both report vintages', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8');
  const reports = await Promise.all(['universe', 'portfolio-holdings', 'universe-prices', 'delisting-terms', 'equity-targets'].map(fixture));
  const time = minute => '2025-06-02T14:' + minute + ':00Z';
  const cutoff = (effective, known = effective) => ({ effectiveAt: time(effective), knownAt: time(known) });
  const pending = cutoff('10', '11');
  const original = cutoff('10', '12');
  const revised = cutoff('10', '16');
  const change = (before, after) => core.compareEquityTargets(...reports, before, after);
  assert.deepEqual(change(pending, revised)[1], {
    currency: 'USD', listing: 'BETA-001',
    before: { inEquity: true, actualWeightMicros: null, target: { effectiveAt: 1748872800, observedAt: 1748873460, weightMicros: 60000000n }, driftMicros: null },
    after: { inEquity: true, actualWeightMicros: 71227080n, target: { effectiveAt: 1748872800, observedAt: 1748873760, weightMicros: 70000000n }, driftMicros: 1227080n },
    driftChangeMicros: null,
  });
  assert.equal(change(original, revised)[1].driftChangeMicros, -12071349n);
  assert.equal(change(revised, original)[1].driftChangeMicros, 12071349n);
  assert.equal(change(original, original)[1].driftChangeMicros, 0n);
  const [successor, zero, withdrawn] = change(original, cutoff('45'));
  assert.equal(successor.before, null);
  assert.equal(successor.after.driftMicros, 0n);
  assert.equal(zero.after.target.weightMicros, 0n);
  assert.deepEqual(withdrawn.after, {
    inEquity: false, actualWeightMicros: null,
    target: { effectiveAt: 1748874900, observedAt: 1748874900, weightMicros: null }, driftMicros: null,
  });
  assert.equal(withdrawn.driftChangeMicros, null);
  assert.throws(() => change({ ...original, knownAt: '2025-02-29T14:12:00Z' }, revised), /portfolio cutoffs/);
});

test('Wasm compares exact equity concentration fields across independent cutoffs', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8');
  const reports = await Promise.all(['universe', 'portfolio-holdings', 'universe-prices', 'delisting-terms'].map(fixture));
  const time = minute => '2025-06-02T14:' + minute + ':00Z';
  const cutoff = (effective, known = effective) => ({ effectiveAt: time(effective), knownAt: time(known) });
  const missing = cutoff('10');
  const late = cutoff('10', '12');
  const revised = cutoff('10', '16');
  const change = (before, after) => core.compareEquityConcentration(...reports, before, after);
  assert.deepEqual(change(missing, late)[1], {
    currency: 'USD', listing: 'BETA-001',
    before: { mark: null, rank: null, weightMicros: null },
    after: { mark: 560000000n, rank: 1, weightMicros: 73298429n },
    weightChangeMicros: null, rankImprovement: null,
  });
  assert.equal(change(late, revised)[1].weightChangeMicros, -2071349n);
  assert.equal(change(revised, late)[1].weightChangeMicros, 2071349n);
  assert.equal(change(late, late)[1].rankImprovement, 0);
  const [successor, , predecessor] = change(late, cutoff('45'));
  assert.equal(successor.before, null);
  assert.equal(successor.currency, 'EUR');
  assert.equal(successor.listing, 'BETA-002');
  assert.equal(predecessor.after, null);
  assert.equal(predecessor.listing, 'BETA-001');
  assert.deepEqual(change(cutoff('00'), { effectiveAt: '2025-06-02T13:59:59Z', knownAt: time('00') })
    .map(row => [row.listing, row.after]), [['ALFA-001', null]]);
  const empty = { effectiveAt: '2025-06-02T13:59:59Z', knownAt: time('00') };
  assert.deepEqual(change(empty, empty), []);
  assert.throws(() => change({ ...late, knownAt: '2025-02-29T14:12:00Z' }, revised), /portfolio cutoffs/);
});

test('delisting Wasm separates the two cutoffs and preserves exact cash reversals', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8');
  const [membership, reports] = await Promise.all([fixture('universe'), fixture('delisting-terms')]);
  const time = hhmm => '2025-06-02T' + hhmm + ':00Z';
  const value = (effective, known = effective, listing = 'BETA-001') =>
    core.delistingAsOf(membership, reports, listing, 10, time(effective), time(known));
  assert.equal(value('14:37', '14:34').ordinaryShares, 10);
  assert.equal(value('14:35').state, 'missing-proceeds');
  assert.equal(value('14:35').offer, undefined);
  assert.equal(value('14:37').offer.total, 70000000n);
  assert.equal(value('14:37').returnPctMicros, -30000000n);
  assert.equal(value('14:50').ledger.length, 1);
  assert.deepEqual(value('15:04').ledger.map(row => [row.currency, row.delta, row.balance]), [
    ['USD', 70000000n, 70000000n], ['USD', 10000000n, 80000000n], ['USD', -80000000n, 0n], ['EUR', 90000000n, 90000000n],
  ]);
  assert.equal(value('15:04').returnPctMicros, undefined);
  assert.equal(value('15:05').offer.total, 0n);
  assert.equal(value('15:05').returnPctMicros, -100000000n);
  assert.equal(value('15:05', '15:05', 'BETA-002').state, 'shares');
});

test('dated dividend entitlement Wasm preserves unknown, zero and revised cash', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8');
  const [dividends, positions] = await Promise.all([fixture('cash-dividends'), fixture('dividend-positions')]);
  const ledger = core.dividendPositionLedger('DEMO:DIVIDEND', dividends, positions);
  assert.equal(ledger[0].entitledShares, null);
  assert.equal(ledger[1].entitledShares, 100);
  assert.equal(ledger[1].movements[0].receivable, 25000000n);
  const exposure = ledger.filter(event => event.kind === 'entitlement');
  assert.deepEqual(exposure.map(event => [event.entitledShares, event.movements[0].receivableDelta, event.movements[0].cashDelta]), [
    [120, 5000000n, 0n], [110, 0n, -3000000n],
  ]);
  const beta = ledger.find(event => event.id === 'BETA');
  assert.equal(beta.entitledShares, 40);
  assert.equal(beta.movements[0].cash, 4000000n);
  assert.equal(ledger.at(-1).movements[0].cash, 30800000n);
  const zero = 'instrument,effective_at,observed_at,shares\nDEMO:DIVIDEND,2025-06-03T13:59:00Z,2025-06-03T14:10:00Z,0\n';
  const missing = core.dividendPositionLedger('DEMO:DIVIDEND', dividends, zero);
  assert.deepEqual(missing.slice(0, 3).map(event => [event.kind, event.entitledShares]), [
    ['report', null], ['ex', null], ['entitlement', 0],
  ]);
  assert.throws(() => core.dividendPositionLedger('DEMO:DIVIDEND', dividends,
    positions.replace('DEMO:DIVIDEND', 'DEMO:WRONG')), /Invalid instrument/);
});

test('Wasm dividend events and cash balances survive the bridge without losing precision', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-cash-dividends.csv', import.meta.url), 'utf8');
  const events = core.dividendLedger('DEMO:DIVIDEND', csv, 100);
  assert.deepEqual(events.map(e => [e.kind, e.id]), [
    ['report', 'ALPHA'], ['ex', 'ALPHA'], ['report', 'ALPHA'], ['report', 'ALPHA'],
    ['report', 'BETA'], ['pay', 'ALPHA'], ['report', 'ALPHA'],
  ]);
  assert.deepEqual(events[1].movements[0], { currency: 'USD', receivableDelta: 25000000n, cashDelta: 0n, receivable: 25000000n, cash: 0n });
  assert.equal(events[3].movements.length, 0);
  assert.equal(events[3].payAt, Date.parse('2025-06-04T14:00:00Z') / 1000);
  assert.deepEqual(events.slice(-3).map(e => [e.currency, e.movements[0].cashDelta, e.movements[0].cash]), [
    ['EUR', 10000000n, 10000000n], ['USD', 30000000n, 30000000n], ['USD', -2000000n, 28000000n],
  ]);
  const large = csv.split('\n').slice(0, 2).join('\n').replace('0.250000', '1999999999.999999');
  assert.equal(core.dividendLedger('DEMO:DIVIDEND', large, 1000000).at(-1).movements[0].cash, 1999999999999999000000n);
  assert.throws(() => core.dividendLedger('DEMO:DIVIDEND', csv, -1), /whole entitled shares/);
  assert.throws(() => core.dividendLedger('DEMO:WRONG', csv, 100), /selected VENUE:SYMBOL/);
});

test('Wasm split snapshots gate all fields and revisions by replay observation time', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-split-' + name + '.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(await fixture('ohlcv'));
  const saved = structuredClone(bars);
  const actionText = await fixture('actions');
  const splits = core.splitBook('DEMO:SPLIT', actionText);
  const [split] = splits;
  const asOf = split.effectiveAt;
  assert.throws(() => core.splitBook('LOCAL:SPLIT', actionText), /selected VENUE:SYMBOL/);
  assert.deepEqual(core.adjustSplits(bars.slice(0, 12), splits, asOf - 1), bars.slice(0, 12));
  const adjusted = core.adjustSplits(bars.slice(0, 13), splits, asOf + 600);
  assert.deepEqual(adjusted[11], {
    time: bars[11].time, open: 52.75, high: 53.75, low: 52.25,
    close: 53.25, volume: 1620.000002,
  });
  assert.deepEqual(adjusted[12], bars[12]);
  const delayed = { ...split, observedAt: asOf + 610 };
  const revision = { ...delayed, observedAt: asOf + 620, newShares: 3 };
  assert.deepEqual(core.adjustSplits(bars.slice(0, 13), [delayed, revision], asOf + 609), bars.slice(0, 13));
  assert.equal(core.adjustSplits(bars.slice(0, 13), [delayed, revision], asOf + 610)[11].close, 53.25);
  assert.equal(core.adjustSplits(bars.slice(0, 13), [delayed, revision], asOf + 620)[11].close, 35.5);
  assert.deepEqual(core.adjustSplits(bars.slice(0, 13), [delayed, revision], asOf + 609), bars.slice(0, 13));
  assert.deepEqual(bars, saved);
});

test('split revision Wasm composes same-time IDs and rewinds a canceled action', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-split-' + name + '.csv', import.meta.url), 'utf8');
  const [raw, csv] = await Promise.all([fixture('ohlcv'), fixture('revisions')]);
  const bars = core.parseCsv(raw);
  const original = structuredClone(bars);
  const revisions = core.splitBook('DEMO:SPLIT', csv);
  assert.deepEqual(revisions.map(row => [row.actionId, row.canceled]), [
    ['SPLIT-A', false], ['SPLIT-A', false], ['SPLIT-A', true], ['SPLIT-B', false],
  ]);
  const open = bars[12].time;
  const at = (minutes, count) => core.adjustSplits(bars.slice(0, count), revisions, open + 60 * minutes);
  assert.equal(at(0, 12)[11].close, 53.25);
  assert.deepEqual(at(10, 13), bars.slice(0, 13));
  const changed = at(20, 14);
  assert.equal(changed[0].close, 33.666667);
  assert.equal(changed[13].close, 17.833333);
  assert.equal(at(30, 15)[13].close, 35.666667);
  assert.deepEqual(at(30, 15)[14], bars[14]);
  assert.deepEqual(at(20, 14), changed);
  assert.deepEqual(bars, original);
  assert.throws(() => core.splitBook('DEMO:SPLIT', csv.replace(',cancel,,', ',cancel,2,1')), /counts blank/);
});

test('Wasm replay schedules the expected UTC cutoffs and every indicator prefix', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name, import.meta.url), 'utf8');
  const bars = core.parseCsv(await fixture('nyse-2025-replay-ohlcv.csv'));
  const calendar = await fixture('nyse-2025-replay-sessions.csv');
  const events = core.replay(calendar, 1800, bars);
  assert.equal(events.length, 294);
  const utc = text => Date.parse(text) / 1000;
  const opens = events.filter(event => event.kind === 'open');
  assert.deepEqual(opens.slice(0, 2).map(event => [event.eventTime, event.utcOffsetMinutes]), [
    [utc('2025-10-31T13:30:00Z'), -240], [utc('2025-11-03T14:30:00Z'), -300],
  ]);
  assert.deepEqual(events.filter(event => event.kind === 'missing').map(event => [event.eventTime, event.observedAt, event.barIndex]), [
    [utc('2025-11-03T15:00:00Z'), utc('2025-11-03T15:30:00Z'), null],
  ]);
  assert.equal(events.at(-1).observedAt, utc('2025-11-28T18:00:00Z'));
  assert.equal(events.at(-1).earlyClose, true);
  const batch = [['sma', 20], ['ema', 9]].map(([kind, period]) => [kind, period, core.indicator(kind, period, bars)]);
  const visible = [];
  for (const event of events) {
    if (event.barIndex !== null) {
      assert.equal(event.barIndex, visible.length);
      assert.equal(event.observedAt, bars[event.barIndex].time + 1800);
      visible.push(bars[event.barIndex]);
    }
    for (const [kind, period, expected] of batch) {
      assert.deepEqual(core.indicator(kind, period, visible), expected.slice(0, visible.length));
    }
  }
  assert.equal(visible.length, bars.length);
  assert.throws(() => core.replay(calendar, 1800, [{ ...bars[0], time: bars[0].time + 1 }]), /off the interval grid/);
});

test('the shipped wasm asset reproduces the native golden reference', () => {
  const bars = core.parseCsv(csv);
  assert.equal(core.instrument(' xnas', 'aapl '), 'XNAS:AAPL');
  assert.deepEqual(bars[0], { time: 1708905600, open: 9, high: 11, low: 8, close: 10, volume: 100.01 });
  assert.deepEqual(core.indicator('sma', 3, bars), [null, null, 10, 11, 10.666667, 12.333333, 12, 13.666667]);
  assert.deepEqual(core.indicator('ema', 3, bars), [null, null, 10, 11.5, 10.75, 12.375, 12.1875, 13.59375]);
});

test('errors preserve their messages and the calculation engine remains usable', () => {
  const bars = core.parseCsv(csv);
  assert.throws(() => core.parseCsv(csv + '0,0,0,0,0,0\n'), /increase strictly/);
  assert.throws(() => core.instrument('A:A', 'b'), /instrument component/);
  assert.throws(() => core.indicator('sma', 1.5, bars), /100,000/);
  assert.throws(() => core.indicator('ema', 1, [{ ...bars[0], close: NaN }]), /finite/);
  assert.throws(() => core.indicator('ema', 1, [{ ...bars[0], close: 0.0000001 }]), /six-place/);
  assert.deepEqual(core.indicator('ema', 1, []), []);
  assert.equal(core.parseCsv(csv).length, 8);
});

test('large import survives memory growth and preserves extreme six-place ticks', () => {
  const n = 100_000;
  const rows = Array.from({ length: n }, (_, i) => i + ',-1999999999.999999,1999999999.99999,-2000000000,1999999999.999989,0.123456');
  const bars = core.parseCsv(['time,open,high,low,close,volume', ...rows].join('\n'));
  assert.equal(bars.length, n);
  assert.equal(bars[n - 1].open, -1999999999.999999);
  assert.equal(bars[n - 1].volume, 0.123456);
  assert.equal(core.indicator('sma', n, bars)[n - 1], 1999999999.999989);
  assert.equal(core.parseCsv(csv)[0].close, 10);
});

test('Heikin-Ashi Wasm matches the fixed-point reference across gaps', async () => {
  const source = core.parseCsv(await readFile(new URL('../crates/core/tests/fixtures/synthetic-heikin-ashi.csv', import.meta.url), 'utf8'));
  const derived = core.heikinAshi(source);
  assert.deepEqual(derived.map(({ open, high, low, close }) => [open, high, low, close]), [
    [12, 20, 4, 12], [12, 26, 12, 22], [17, 17, 7, 10],
  ]);
  assert.deepEqual(derived.map(({ time, volume }) => [time, volume]), source.map(({ time, volume }) => [time, volume]));
  assert.deepEqual(core.heikinAshi(source.slice(0, 2)), derived.slice(0, 2));
  assert.throws(() => core.heikinAshi(source.toReversed()), /later than the previous bar/);
});

test('Renko Wasm keeps source identity and exact brick prices through gaps and reversals', async () => {
  const bars = core.parseCsv(await readFile(new URL('../crates/core/tests/fixtures/synthetic-renko.csv', import.meta.url), 'utf8'));
  const bricks = core.renko(bars, 2000000n);
  assert.deepEqual(bricks.map(({ sourceIndex, openTicks, closeTicks }) =>
    [sourceIndex, openTicks / 1000000n, closeTicks / 1000000n]), [
    [2,100n,102n], [2,102n,104n], [2,104n,106n], [4,104n,102n],
    [5,102n,100n], [5,100n,98n], [5,98n,96n], [7,98n,100n], [8,100n,102n], [8,102n,104n],
  ]);
  assert.equal(bricks[0].sourceTime, bars[2].time);
  assert.equal(bricks[0].sourceCloseTicks, 106000000n);
  assert.deepEqual(core.renko(bars.slice(0, 5), 2000000n), bricks.slice(0, 4));
  assert.throws(() => core.renko(bars, 1n), /Increase the brick size/);
});
test('three-line break uses strict six-place thresholds with a prefix-stable source map', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-three-line-break.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const lines = core.threeLineBreak(bars);
  assert.deepEqual(lines.map(line => line.sourceIndex), [2, 4, 6, 7, 9, 11, 12, 14, 15, 16, 18, 19, 20, 22]);
  assert.deepEqual(lines[4], {
    sourceTime: bars[9].time, sourceIndex: 9, openTicks: 106_000_000n,
    closeTicks: 101_999_999n, sourceCloseTicks: 101_999_999n,
  });
  assert.deepEqual(lines.at(-1), {
    sourceTime: bars[22].time, sourceIndex: 22, openTicks: 100_000_000n,
    closeTicks: 111_000_001n, sourceCloseTicks: 111_000_001n,
  });
  assert.deepEqual(core.threeLineBreak(bars.slice(0, 9)), lines.slice(0, 4));
});
test('kagi uses signed six-place turns and switches weight only after a prior extreme is crossed', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-kagi.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const lines = core.kagi(bars, 2_000_000n);
  assert.deepEqual(lines.map(line => line.column), [0, 0, 1, 1, 2, 2, 3, 3, 3, 4, 4, 4, 5, 5, 5]);
  assert.deepEqual(lines.filter(line => line.weightChangeTicks !== null).map(line => [
    line.sourceIndex, line.sourceTime, line.thickBefore, line.weightChangeTicks, line.toTicks,
  ]), [
    [11, bars[11].time, true, 101_000_000n, 100_999_999n],
    [14, bars[14].time, false, 105_000_000n, 105_000_001n],
    [17, bars[17].time, true, 100_999_999n, 100_999_998n],
  ]);
  assert.deepEqual(core.kagi(bars.slice(0, 11), 2_000_000n), lines.slice(0, 8));
  assert.throws(() => core.kagi(bars, 0n), /positive/);
});
test('point and figure maps exact X and O boxes to the close that formed them', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-point-and-figure.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const boxes = core.pointAndFigure(bars, 2_000_000n);
  assert.deepEqual(boxes.map(box => [box.sourceIndex, box.column, box.mark]), [
    [2, 0, 'X'], [2, 0, 'X'], [2, 0, 'X'], [3, 0, 'X'],
    [5, 1, 'O'], [5, 1, 'O'], [5, 1, 'O'], [6, 1, 'O'],
    [8, 2, 'X'], [8, 2, 'X'], [8, 2, 'X'], [10, 2, 'X'], [10, 2, 'X'], [10, 2, 'X'],
    [11, 3, 'O'], [11, 3, 'O'], [11, 3, 'O'],
  ]);
  assert.deepEqual(boxes.slice(4, 7).map(box => [box.levelTicks, box.sourceCloseTicks, box.sourceTime]), [
    [106_000_000n, 102_000_000n, bars[5].time],
    [104_000_000n, 102_000_000n, bars[5].time],
    [102_000_000n, 102_000_000n, bars[5].time],
  ]);
  assert.deepEqual(core.pointAndFigure(bars.slice(0, 5), 2_000_000n), boxes.slice(0, 4));
  assert.throws(() => core.pointAndFigure(bars, 1n), /Increase the box size/);
});
test('recorded range bars reveal only observed trades and preserve gaps without artificial fills', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-range-bars.csv', import.meta.url), 'utf8');
  assert.deepEqual(core.recordedRangeBars('LOCAL:RANGE', csv, 2_000_000n, '9'), []);
  const early = core.recordedRangeBars('LOCAL:RANGE', csv, 2_000_000n, '10');
  assert.equal(early[0].observedRangeTicks, 1_999_999n);
  assert.equal(early[0].complete, false);
  const final = core.recordedRangeBars('LOCAL:RANGE', csv, 2_000_000n);
  assert.deepEqual(final.map(row => [row.observedRangeTicks, row.complete, row.availableAt]), [
    [2_000_000n, true, 11], [8_000_000n, true, 14], [2_000_000n, true, 17], [0n, false, 18],
  ]);
  assert.deepEqual(final[1], {
    bar: { time: 12, open: 0, high: 8, low: 0, close: 8, volume: 2.25 },
    availableAt: 14, firstSequence: 9_007_199_254_740_996n,
    lastSequence: 9_007_199_254_740_997n, observedTrades: 2, complete: true,
    targetRangeTicks: 2_000_000n, observedRangeTicks: 8_000_000n,
  });
});

test('recorded volume bars keep exact split contributions and cutoff evidence', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-volume-bars.csv', import.meta.url), 'utf8');
  const bars = cutoff => core.recordedVolumeBars('LOCAL:VOLUME', csv, 2_500_000n, cutoff);
  assert.deepEqual(bars('9'), []);
  assert.equal(bars('10')[0].volumeTicks, 2_499_999n);
  assert.equal(bars('10')[0].complete, false);
  const exact = bars('11');
  assert.equal(exact[0].lastContributionTicks, 1n);
  assert.equal(exact[0].lastSequence, exact[1].firstSequence);
  assert.equal(exact[1].firstContributionTicks, 500_000n);
  const split = bars('14');
  assert.deepEqual(split.map(bar => [bar.volumeTicks, bar.complete, bar.availableAt]), [
    [2_500_000n, true, 11], [2_500_000n, true, 14], [2_500_000n, true, 14], [1_500_000n, false, 14],
  ]);
  assert.deepEqual(split[2], {
    bar: { time: 14, open: 8, high: 8, low: 8, close: 8, volume: 2.5 },
    availableAt: 14, firstSequence: 9_007_199_254_740_996n, lastSequence: 9_007_199_254_740_996n,
    contributingTrades: 1, complete: true, volumeTicks: 2_500_000n, targetVolumeTicks: 2_500_000n,
    firstContributionTicks: 2_500_000n, lastContributionTicks: 2_500_000n,
  });
  assert.deepEqual(bars().slice(0, 3), split.slice(0, 3));
  assert.equal(bars().reduce((sum, bar) => sum + bar.volumeTicks, 0n), 10_750_000n);
  assert.throws(() => core.recordedVolumeBars('LOCAL:VOLUME', csv, 1n), /100,000/);
});

test('recorded notional bars preserve whole trades and exact 128-bit quote products', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-notional-trades.csv', import.meta.url), 'utf8');
  const at = cutoff => core.recordedNotionalBars('NASDAQ:NVDA', csv, 5_000_000n, String(1748872800 + cutoff));
  assert.deepEqual(at(-1), []);
  const provisional = at(0);
  assert.equal(provisional[0].grossNotionalTrillionths, 2_000_003_000_001n);
  assert.equal(provisional[0].complete, false);
  assert.equal(provisional[0].lastSequence, 9_007_199_254_740_994n);
  const full = at(5);
  assert.deepEqual(full.map(bar => [bar.grossNotionalTrillionths, bar.complete, bar.volumeTicks]), [
    [5_000_003_000_001n, true, 2_250_001n], [5_000_000_000_000n, true, 1_000_000n],
    [5_250_000_500_000n, true, 500_000n], [800_000_800_000n, false, 800_000n],
  ]);
  for (let cutoff = 2; cutoff <= 5; cutoff++) assert.deepEqual(at(cutoff), full.slice(0, cutoff - 1));
  assert.equal(full[2].firstSequence, full[2].lastSequence);
  assert.deepEqual(at(0), provisional);
  assert.throws(() => core.recordedNotionalBars('NASDAQ:NVDA', csv, 0n), /positive six-place notional/);
  const wide = csv.split('\n')[0] + '\nNASDAQ:NVDA,1748872800,1748872800,1,-2000000000,2000000000\n';
  assert.equal(core.recordedNotionalBars('NASDAQ:NVDA', wide, 1n)[0].grossNotionalTrillionths, (2_000_000_000_000_000n) ** 2n);
});

test('Wilder RSI uses a full window of changes, exact scaled values and neutral flat prices', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-rsi.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const expected = [null, null, null, 77.777778, 66.666667, 66.666667, 88.617886, 66.666667, 26.814268];
  assert.deepEqual(core.indicator('rsi', 3, bars), expected);
  assert.deepEqual(core.indicator('rsi', 3, bars.slice(0, 6)), expected.slice(0, 6));
  assert.deepEqual(core.indicator('rsi', 2, bars.map(bar => ({...bar, close: 0 }))).slice(0, 4),
    [null, null, 50, 50]);
  assert.throws(() => core.indicator('rsi', 1, bars), /2–100,000/);
});

test('Wilder ATR includes gaps and preserves exact values at each source prefix', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-atr.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  assert.deepEqual(core.indicator('atr', 1, bars), [4, 9, 5, 18, 7, 0, 0.000001]);
  const expected = [null, null, 6, 10, 9, 6, 4];
  assert.deepEqual(core.indicator('atr', 3, bars), expected);
  assert.deepEqual(core.indicator('atr', 3, bars.slice(0, 4)), expected.slice(0, 4));
  assert.equal(core.indicator('atr', 1, [{
    time: 0, open: 0, high: 2_000_000_000, low: -2_000_000_000, close: 0, volume: 0,
  }])[0], 4_000_000_000);
  assert.throws(() => core.indicator('atr', 3, [bars[0], bars[0]]), /later/);
});

test('Bollinger Bands preserve exact signed tick boundaries and missing warm-up', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-bollinger.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const band = (lower, middle, upper) => ({ lower, middle, upper });
  assert.deepEqual(core.bollingerBands(3, bars), [
    null, null, band(-2_552_285n, -666_667n, 1_218_951n), band(0n, 0n, 0n),
    band(-3_656_854n, 2_000_000n, 7_656_854n), band(-9_797_959n, 0n, 9_797_959n),
  ]);
  assert.deepEqual(core.bollingerBands(2, [{...bars[0], close: -0.000001}, {...bars[1], close: 0}]),
    [null, band(-2n, -1n, 1n)]);
  assert.throws(() => core.bollingerBands(0, bars), /100,000/);
});

test('Bollinger measures expose signed, missing and wider-than-i64 percentages', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-bollinger.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const values = core.bollingerMeasures(3, bars);
  assert.deepEqual(values, [
    { percentB: null, bandwidth: null }, { percentB: null, bandwidth: null },
    { percentB: 67_677_679n, bandwidth: -565_685_117n }, { percentB: null, bandwidth: null },
    { percentB: 85_355_341n, bandwidth: 565_685_400n }, { percentB: 19_381_378n, bandwidth: null },
  ]);
  assert.deepEqual(core.bollingerMeasures(3, bars.slice(0, 5)), values.slice(0, 5));
  const wide = core.bollingerMeasures(2, [
    { ...bars[0], close: 2_000_000_000 },
    { ...bars[1], close: -1_999_999_999.999998 },
  ]);
  assert.equal(wide[1].bandwidth, 799_999_999_999_999_600_000_000n);
});

test('Donchian Channels consume observed OHLC and preserve exact signed window boundaries', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-donchian.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const band = (lower, middle, upper) => ({ lower, middle, upper });
  const expected = [
    null, null,
    band(-22_000_000n, -5_000_000n, 12_000_001n), band(-8_000_001n, -3_000_001n, 2_000_000n),
    band(-4_000_000n, 1_500_001n, 7_000_001n), band(-3_000_000n, 2_000_001n, 7_000_001n),
    band(-3_000_000n, 2_000_001n, 7_000_001n), band(-3_000_000n, -500_000n, 2_000_000n),
  ];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.donchianChannels(3, bars.slice(0, end)), expected.slice(0, end));
  }
  assert.throws(() => core.donchianChannels(3, [bars[0], bars[0]]), /later/);
  assert.throws(() => core.donchianChannels(1, [{ ...bars[0], high: -4 }]), /OHLCV/i);
  assert.throws(() => core.donchianChannels(0, bars), /100,000/);
});

test('Keltner Channels combine separate close EMA and Wilder ATR windows', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-atr.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const band = (lower, middle, upper) => ({ lower, middle, upper });
  const expected = [null, null, band(2_500_000n, 14_000_000n, 25_500_000n),
    band(-17_750_000n, 6_000_000n, 29_750_000n), band(-19_375_000n, -500_000n, 18_375_000n),
    band(-13_187_500n, -3_750_000n, 5_687_500n), band(-10_093_752n, -5_375_000n, -656_248n)];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.keltnerChannels(3, 2, bars.slice(0, end)), expected.slice(0, end));
  }
  assert.deepEqual(core.keltnerChannels(1, 3, bars)[2], band(2_000_000n, 14_000_000n, 26_000_000n));
  assert.deepEqual(core.keltnerChannels(1, 1, [{
    time: 0, open: 2e9, high: 2e9, low: -2e9, close: 2e9, volume: 0,
  }]), [band(-6_000_000_000_000_000n, 2_000_000_000_000_000n, 10_000_000_000_000_000n)]);
  assert.throws(() => core.keltnerChannels(1, 0, bars), /100,000/);
});

test('Stochastic Oscillator preserves exact %K and %D and restarts smoothing after a flat range', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-stochastic.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const points = (percentK, percentD) => ({ percentK, percentD });
  const expected = [
    points(null, null), points(null, null), points(50_000_000n, null),
    points(20_000_000n, 35_000_000n), points(45_000_000n, 32_500_000n),
    points(null, null), points(null, null), points(75_000_000n, null),
    points(62_500_000n, 68_750_000n), points(37_500_000n, 50_000_000n),
  ];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.stochasticOscillator(2, 2, 2, bars.slice(0, end)), expected.slice(0, end));
  }
  assert.throws(() => core.stochasticOscillator(2, 0, 2, bars), /100,000/);
  assert.throws(() => core.stochasticOscillator(2, 2, 2, [bars[0], bars[0]]), /later/);
});

test('Williams %R uses the signed distance from the observed high and rounds negative ties directly', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-stochastic.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const expected = [
    null, 0n, -100_000_000n, -60_000_000n, -50_000_000n,
    null, -50_000_000n, 0n, -75_000_000n, -50_000_000n,
  ];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.williamsPercentR(2, bars.slice(0, end)), expected.slice(0, end));
  }
  const tie = { time: 0, open: 0, high: 200, low: 0, close: 199.999999, volume: 0 };
  assert.deepEqual(core.williamsPercentR(1, [tie]), [-1n]);
  assert.equal(core.stochasticOscillator(1, 1, 1, [tie])[0].percentK, 100_000_000n);
  assert.throws(() => core.williamsPercentR(0, bars), /100,000/);
  assert.throws(() => core.williamsPercentR(3, [bars[0], bars[0]]), /later/);
});

test('MACD exposes exact signed price distances through each close and signal warm-up', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-atr.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const point = (line, signal, histogram) => ({ line, signal, histogram });
  const expected = [
    point(null, null, null), point(4_000_000n, null, null), point(0n, 2_000_000n, -2_000_000n),
    point(-5_333_333n, -2_888_889n, -2_444_444n), point(-3_444_444n, -3_259_259n, -185_185n),
    point(-1_148_148n, -1_851_852n, 703_704n), point(-382_716n, -872_428n, 489_712n),
  ];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.macd(1, 2, 2, bars.slice(0, end)), expected.slice(0, end));
  }
  const extreme = bars.slice(0, 3).map((bar, index) => ({ ...bar, close: index === 2 ? -2e9 : 2e9 }));
  assert.deepEqual(core.macd(1, 3, 1, extreme)[2], point(-2_666_666_666_666_667n, -2_666_666_666_666_667n, 0n));
  assert.throws(() => core.macd(2, 2, 1, bars), /shorter/);
  assert.throws(() => core.macd(1, 2, 0, bars), /100,000/);
});

test('cumulative volume keeps both signed totals exact through ties, flat ranges and large histories', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-cumulative-volume.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const row = (onBalance, accumulationDistribution) => ({ onBalance, accumulationDistribution });
  const expected = [
    row(0n, 0n), row(2_500_000n, 2_500_000n), row(2_500_000n, 1_500_000n),
    row(-1_625_000n, -2_625_000n), row(375_000n, -2_625_000n), row(375_000n, -2_625_000n),
    row(374_999n, -2_625_001n), row(375_004n, -2_624_996n),
  ];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.cumulativeVolume(bars.slice(0, end)), expected.slice(0, end));
  }
  for (const direction of [1, -1]) {
    const wide = Array.from({ length: 4_621 }, (_, time) => {
      const close = direction * (time + 1) / 1e6;
      return { time, open: 0, high: Math.max(close, 0), low: Math.min(close, 0), close,
        volume: time === 4_620 ? 0.000001 : 2e9 };
    });
    const sign = BigInt(direction);
    assert.deepEqual(core.cumulativeVolume(wide).at(-1),
      row(sign * 9_238_000_000_000_000_001n, sign * 9_240_000_000_000_000_001n));
  }
  assert.throws(() => core.cumulativeVolume([bars[0], bars[0]]), /later/);
});

test('Chaikin studies distinguish zero reported volume from a defined zero oscillator', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-cumulative-volume.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const flow = [null, 20_000_000n, 27_272_722n, -71_929_814n, -67_346_939n, 0n, -100_000_000n, 66_666_667n];
  const oscillator = [null, 1_250_000n, 83_333n, -1_347_222n, -449_074n, -149_691n, -49_897n, -16_631n];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.chaikinMoneyFlow(2, bars.slice(0, end)), flow.slice(0, end));
    assert.deepEqual(core.chaikinOscillator(1, 2, bars.slice(0, end)), oscillator.slice(0, end));
  }
  const zero = bars.map(bar => ({ ...bar, volume: 0 }));
  assert.equal(core.chaikinMoneyFlow(2, zero).at(-1), null);
  assert.equal(core.chaikinOscillator(1, 2, zero).at(-1), 0n);
  const large = Array.from({ length: 10_000 }, (_, time) => {
    const close = -(time + 1) / 1e6;
    return { time, open: 0, high: 0, low: close, close, volume: 2e9 };
  });
  assert.equal(core.chaikinOscillator(1, 10_000, large).at(-1), -9_999_000_000_000_000_000n);
  assert.equal(core.chaikinMoneyFlow(10_000, large).at(-1), -100_000_000n);
  assert.throws(() => core.chaikinOscillator(2, 1, bars), /shorter/);
});

test('Money Flow Index and VWMA distinguish signed flow, ties, zero volume and missing warm-up', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-weighted-volume.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const mfi = [null, null, 100_000_000n, 0n, 0n, null, 100_000_000n, 89_552_239n, 0n];
  const vwma = [null, -7_000_000n, -6_500_000n, -7_800_000n, -9_000_000n, null, 6_000_000n, 5_000_000n, 500_000n];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.moneyFlowIndex(2, bars.slice(0, end)), mfi.slice(0, end));
    assert.deepEqual(core.volumeWeightedAverage(2, bars.slice(0, end)), vwma.slice(0, end));
  }
  const large = Array.from({ length: 100_000 }, (_, time) => {
    const close = time % 2 ? 2e9 : -2e9;
    return { time, open: close, high: close, low: close, close, volume: 2e9 };
  });
  assert.equal(core.moneyFlowIndex(99_999, large).at(-1), 50_000_500n);
  assert.equal(core.volumeWeightedAverage(100_000, large).at(-1), 0n);
  assert.throws(() => core.moneyFlowIndex(0, bars), /100,000/);
  assert.throws(() => core.volumeWeightedAverage(2, [bars[0], bars[0]]), /later/);
});

test('Directional Movement keeps exact signed-gap inputs and independent DI and ADX warm-up', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-directional.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const point = (plusDi, minusDi, adx) => ({ plusDi, minusDi, adx });
  const expected = [
    point(null, null, null),
    point(null, null, null),
    point(50000000n, 21428571n, null),
    point(14000000n, 74000000n, 54090909n),
    point(8974359n, 67948718n, 65378788n),
    point(8974359n, 67948718n, 71022727n),
    point(8974378n, 67948704n, 73844673n),
    point(4929587n, 37323931n, 75255646n),
    point(4929587n, 37323931n, 75961133n),
    point(89567231n, 4095827n, 83607629n),
  ];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.directionalMovement(2, 2, bars.slice(0, end)), expected.slice(0, end));
  }
  assert.deepEqual(core.directionalMovement(1, 3, bars).at(-1), point(100_000_000n, 0n, 56_378_601n));
  const flat = bars.map(bar => ({ ...bar, open: 0, high: 0, low: 0, close: 0 }));
  assert.deepEqual(core.directionalMovement(2, 3, flat)[4], point(0n, 0n, 0n));
  assert.throws(() => core.directionalMovement(2, 0, bars), /100,000/);
  assert.throws(() => core.directionalMovement(2, 2, [bars[0], bars[0]]), /later/);
});

test('CCI and ROC preserve signed windows, zero denominators and wide ROC through Wasm', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-price-momentum.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const cci = [null, null, 50000000n, -100000000n, -40000000n, 100000000n, 100000000n, 16666667n, -85714286n, -33333333n, 100000000n, -100000000n];
  const roc = [null, null, -12500000n, 80000000n, 14285714n, -77777778n, -175000000n, -150000000n, -100000000n, 0n, null, -400000000n];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.commodityChannelIndex(3, bars.slice(0, end)), cci.slice(0, end));
    assert.deepEqual(core.rateOfChange(2, bars.slice(0, end)), roc.slice(0, end));
  }
  const wide = [{ ...bars[0], close: 0.000001 }, { ...bars[1], close: 2e9 }];
  assert.equal(core.rateOfChange(1, wide).at(-1), 199_999_999_999_999_900_000_000n);
  assert.equal(core.commodityChannelIndex(2, bars)[2], null);
  assert.throws(() => core.rateOfChange(0, bars), /100,000/);
  assert.throws(() => core.commodityChannelIndex(3, [bars[0], bars[0]]), /later/);
});

test('Aroon uses observed ages, latest tied extrema and one rounding of the oscillator', async () => {
  const csv = await readFile(new URL('../crates/core/tests/fixtures/synthetic-aroon.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(csv);
  const point = (up, down, oscillator) => ({ up, down, oscillator });
  const expected = [
    null, null, null, point(100_000_000n, 0n, 100_000_000n), point(100_000_000n, 0n, 100_000_000n),
    point(66_666_667n, 100_000_000n, -33_333_333n), point(33_333_333n, 100_000_000n, -66_666_667n),
    point(0n, 100_000_000n, -100_000_000n), point(0n, 100_000_000n, -100_000_000n),
    point(100_000_000n, 100_000_000n, 0n), point(100_000_000n, 66_666_667n, 33_333_333n),
    point(66_666_667n, 33_333_333n, 33_333_333n),
  ];
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.aroon(3, bars.slice(0, end)), expected.slice(0, end));
  }
  assert.deepEqual(core.aroon(2, bars).at(-1), point(50_000_000n, 0n, 50_000_000n));
  assert.throws(() => core.aroon(0, bars), /100,000/);
  assert.throws(() => core.aroon(5, [bars[0], bars[0]]), /later/);
});

test('inside and outside are opt-in and disclose only at exact observed closes', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, source] = await Promise.all([fixture('synthetic-candle-pattern-sessions'), fixture('synthetic-inside-outside')]);
  const bars = core.parseCsv(source);
  const at = clock => Date.parse(clock) / 1000;
  const through = at('2026-01-13T14:02:30Z');
  const exact = core.replayCandlePatterns(calendar, 60, bars, through, 'range');
  assert.deepEqual(exact, [
    { kind: 'inside-bar', barIndex: 1, observedAt: at('2026-01-12T14:02:00Z') },
    { kind: 'outside-bar', barIndex: 2, observedAt: at('2026-01-12T14:03:00Z') },
    { kind: 'inside-bar', barIndex: 5, observedAt: at('2026-01-12T14:07:00Z') },
    { kind: 'outside-bar', barIndex: 8, observedAt: at('2026-01-13T14:02:00Z') },
    { kind: 'inside-bar', barIndex: 9, observedAt: through },
  ]);
  assert.deepEqual(core.replayCandlePatterns(calendar, 60, bars, through - 1, 'range'), exact.slice(0, -1));
  assert.ok(core.replayCandlePatterns(calendar, 60, bars, through).every(hit => !['inside-bar', 'outside-bar'].includes(hit.kind)));
  assert.throws(() => core.replayCandlePatterns(calendar, 60, bars, through, 'other'), /classic, range or long-shadow/);
});

test('candle pattern replay retains exact observation cutoffs across missing bars and an early close', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const calendar = await fixture('synthetic-candle-pattern-sessions');
  const bars = core.parseCsv(await fixture('synthetic-candle-patterns'));
  const utc = value => Date.parse(value) / 1000;
  const expected = [
    { kind: 'bullish-engulfing', barIndex: 1, observedAt: utc('2026-01-12T14:02:00Z') },
    { kind: 'bearish-engulfing', barIndex: 2, observedAt: utc('2026-01-12T14:03:00Z') },
    { kind: 'doji', barIndex: 4, observedAt: utc('2026-01-12T14:06:00Z') },
    { kind: 'doji', barIndex: 9, observedAt: utc('2026-01-13T14:02:30Z') },
  ];
  for (const [index, hit] of expected.entries()) {
    assert.deepEqual(core.replayCandlePatterns(calendar, 60, bars, hit.observedAt - 1), expected.slice(0, index));
    assert.deepEqual(core.replayCandlePatterns(calendar, 60, bars, hit.observedAt), expected.slice(0, index + 1));
  }
  assert.throws(() => core.replayCandlePatterns(calendar, 0, bars, expected[0].observedAt), /Replay interval/);
});

test('piercing and dark cloud cover use observed signed gaps and the exact prior midpoint', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, source] = await Promise.all([
    fixture('synthetic-candle-pattern-sessions'), fixture('synthetic-piercing-dark-cloud'),
  ]);
  const bars = core.parseCsv(source);
  const expected = [
    ['piercing', 1, '2026-01-12T14:02:00Z'],
    ['dark-cloud-cover', 2, '2026-01-12T14:03:00Z'],
    ['bearish-engulfing', 6, '2026-01-12T14:08:00Z'],
    ['dark-cloud-cover', 9, '2026-01-13T14:02:30Z'],
  ].map(([kind, barIndex, time]) => ({ kind, barIndex, observedAt: Date.parse(time) / 1000 }));
  for (const [index, hit] of expected.entries()) {
    assert.deepEqual(core.replayCandlePatterns(calendar, 60, bars, hit.observedAt - 1), expected.slice(0, index));
    assert.deepEqual(core.replayCandlePatterns(calendar, 60, bars, hit.observedAt), expected.slice(0, index + 1));
  }
});

test('star patterns use exact signed candle bodies and appear only at the third close', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, source] = await Promise.all([
    fixture('synthetic-candle-star-sessions'), fixture('synthetic-candle-stars'),
  ]);
  const bars = core.parseCsv(source);
  const expected = [
    ['morning-star', 2, '2026-01-12T14:03:00Z'],
    ['evening-star', 5, '2026-01-12T14:07:00Z'],
    ['morning-doji-star', 11, '2026-01-12T14:14:00Z'],
    ['evening-doji-star', 17, '2026-01-13T14:02:30Z'],
  ].map(([kind, barIndex, time]) => ({ kind, barIndex, observedAt: Date.parse(time) / 1000 }));
  const at = (known, source = bars) => core.replayCandlePatterns(calendar, 60, source, known)
    .filter(hit => hit.kind.endsWith('-star'));
  for (const [index, { barIndex, observedAt }] of expected.entries()) {
    assert.deepEqual(at(observedAt - 1), expected.slice(0, index));
    assert.deepEqual(at(observedAt), expected.slice(0, index + 1));
    assert.deepEqual(at(observedAt, bars.slice(0, barIndex + 1)), expected.slice(0, index + 1));
  }
  assert.deepEqual(at(expected[0].observedAt), expected.slice(0, 1));
});

test('harami and harami cross use both bodies and close-time observation without bridging gaps', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, source] = await Promise.all([
    fixture('synthetic-candle-pattern-sessions'), fixture('synthetic-harami'),
  ]);
  const bars = core.parseCsv(source);
  const expected = [
    ['bullish-harami', 1, '2026-01-12T14:02:00Z'],
    ['bearish-harami', 3, '2026-01-12T14:04:00Z'],
    ['doji', 4, '2026-01-12T14:06:00Z'],
    ['doji', 6, '2026-01-12T14:08:00Z'],
    ['bullish-harami-cross', 6, '2026-01-12T14:08:00Z'],
    ['doji', 9, '2026-01-13T14:02:30Z'],
    ['bearish-harami-cross', 9, '2026-01-13T14:02:30Z'],
  ].map(([kind, barIndex, time]) => ({ kind, barIndex, observedAt: Date.parse(time) / 1000 }));
  for (const { observedAt, barIndex } of expected) {
    for (const cutoff of [observedAt - 1, observedAt]) {
      const visible = expected.filter(hit => hit.observedAt <= cutoff);
      assert.deepEqual(core.replayCandlePatterns(calendar, 60, bars, cutoff), visible);
      assert.deepEqual(core.replayCandlePatterns(calendar, 60, bars.slice(0, barIndex + 1), cutoff), visible);
    }
  }
});

test('forecast errors compare the realized close with a forecast made at the previous observation', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-forecast-errors.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const res = core.rollingCloseForecastErrors(3, bars);
  assert.deepEqual(res[2], { fittedResidual: 166667n, forecastError: null, meanAbsoluteError: null });
  assert.deepEqual(res[3], { fittedResidual: -1000000n, forecastError: -5333335n, meanAbsoluteError: null });
  assert.deepEqual(res[4], { fittedResidual: 666667n, forecastError: 0n, meanAbsoluteError: null });
  assert.deepEqual(res[5], { fittedResidual: 0n, forecastError: 2666667n, meanAbsoluteError: 2666667n });
  assert.deepEqual(res.at(-1), { fittedResidual: 0n, forecastError: 0n, meanAbsoluteError: 1111111n });
  assert.deepEqual(core.rollingCloseForecastErrors(3, bars.slice(0, 8)), res.slice(0, 8));
});

test('digital filters round exact signed ticks after calculating the complete observed prefix', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-digital-filters.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const adaptive = core.fractalAdaptiveMovingAverage(4, bars);
  const paired = core.digitalCloseFilters(4, bars);
  const roof = core.roofingFilter(3, 5, bars);
  assert.deepEqual(adaptive.slice(0, 4), [null, null, null, 3_094_329n]);
  assert.deepEqual(paired.at(-1), { superSmoother: 1_313_225n, highPass: 2_674_707n });
  assert.equal(adaptive.at(-1), 2_101_229n);
  assert.deepEqual(roof.slice(0, 5), [null, null, null, null, -1_889_571n]);
  assert.equal(roof.at(-1), -189_554n);
  assert.equal(core.roofingFilter(3, 6, bars).at(-1), -598_389n);
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.roofingFilter(3, 5, bars.slice(0, end)), roof.slice(0, end));
  }
  assert.throws(() => core.fractalAdaptiveMovingAverage(3, bars));
  assert.throws(() => core.roofingFilter(5, 5, bars));
});

test('log volatility keeps range and close availability independent and rewinds each estimate', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-rolling-log-volatility.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const result = core.rollingLogVolatility(2, bars);
  assert.deepEqual(result[2], { parkinson: 2_627_571n, yangZhang: 2_786_610n, closeRealized: 2_493_560n, bipower: 2_988_191n });
  assert.deepEqual(result[4], { parkinson: null, yangZhang: null, closeRealized: 670_248n, bipower: 0n });
  assert.deepEqual(result[8], { parkinson: null, yangZhang: null, closeRealized: null, bipower: null });
  assert.deepEqual(result[11], { parkinson: 0n, yangZhang: 0n, closeRealized: 0n, bipower: 0n });
  assert.deepEqual(result.at(-1), { parkinson: 2_612_214n, yangZhang: 2_651_254n, closeRealized: 2_609_510n, bipower: 3_269_979n });
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.rollingLogVolatility(2, bars.slice(0, end)), result.slice(0, end));
  }
});

test('OHLC volatility returns the exact rounded pair for each complete observed window', async () => {
  const source = await readFile(new URL('../crates/core/tests/fixtures/synthetic-ohlc-volatility.csv', import.meta.url), 'utf8');
  const bars = core.parseCsv(source);
  const result = core.rollingOhlcVolatility(2, bars);
  assert.deepEqual(result.map(({ garmanKlass, rogersSatchell }) => [garmanKlass, rogersSatchell]), [
    [null, null], [17_264_331n, 16_785_301n], [10_425_941n, 9_834_238n], [0n, 0n],
    [null, null], [null, null], [null, null], [3_911_744n, 0n], [12_373_140n, 11_969_673n], [13_207_976n, 13_417_559n],
  ]);
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(core.rollingOhlcVolatility(2, bars.slice(0, end)), result.slice(0, end));
  }
  assert.throws(() => core.rollingOhlcVolatility(0, bars), /period/);
});

test('total-return screens keep listed identities, revisions and missing closes at each cutoff', async () => {
  const [membership, prices, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all(
    ['universe', ...['prices', 'calendar', 'splits', 'dividends'].map(kind => 'universe-total-return-' + kind)]
      .map(name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')),
  );
  const utc = time => '2025-06-02T' + time + 'Z';
  const screen = (effective, known) => core.universeTotalReturnScreen(membership, prices, {
    calendarCsv, currency: 'USD', baselineAt: utc('14:00:00'), effectiveAt: utc(effective), knownAt: utc(known),
    splitsCsv, dividendsCsv,
  });
  const pending = screen('14:10:00', '14:11:59');
  assert.deepEqual(pending.map(row => [row.listingId, row.rank, row.status]), [
    ['ALFA-001', 1, 'complete'], ['BETA-001', null, 'missing-target'],
  ]);
  const [first] = screen('14:10:00', '14:12:00');
  assert.equal(first.listingId, 'BETA-001');
  assert.equal(first.window.indexTicks, 113000000000000n);
  assert.equal(first.window.splitCount, 1);
  assert.equal(first.window.dividendCount, 1);
  assert.deepEqual(screen('14:10:00', '14:16:00').map(row => [row.rank, row.window.percentTicks]), [
    [1, 2000000n], [1, 2000000n],
  ]);
  assert.equal(screen('14:10:00', '14:18:00')[0].window.percentTicks, 4000000n);
  assert.deepEqual(screen('14:20:00', '14:25:00').map(row => row.listingId), ['BETA-001']);
  const [gap] = screen('14:30:00', '14:34:59');
  assert.equal(gap.status, 'missing-interior');
  assert.equal(gap.missingCloseAt, Date.parse(utc('14:25:00')) / 1000);
  assert.deepEqual(screen('14:30:00', '14:35:00'), []);
  const [reidentified] = screen('14:45:00', '14:45:00');
  assert.deepEqual([reidentified.listingId, reidentified.status], ['BETA-002', 'missing-baseline']);
  assert.deepEqual(screen('14:10:00', '14:11:59'), pending);
});

test('gross sector heatmap attributes the exact ranked windows and replays revisions', async () => {
  const fixture = name => readFile(new URL('../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8');
  const [membership, sectors, prices, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all(
    ['universe', 'universe-sectors', ...['prices', 'calendar', 'splits', 'dividends'].map(kind => 'universe-total-return-' + kind)].map(fixture),
  );
  const at = time => '2025-06-02T' + time + 'Z';
  const query = (effective, known) => ({ calendarCsv, splitsCsv, dividendsCsv, currency: 'USD',
    baselineAt: at('14:00:00'), effectiveAt: at(effective), knownAt: at(known) });
  const run = (effective, known) => core.sectorTotalReturnHeatmap(membership, prices, sectors, query(effective, known));
  const pending = run('14:10:00', '14:11:59');
  assert.deepEqual([pending.knownWeight, pending.coveredWeight, pending.contribution], [1000000, 600000, 1200000n]);
  assert.deepEqual(pending.breadth, { advancing: 1, declining: 0, unchanged: 0, missing: 1, netAdvances: 1 });
  const arrived = run('14:10:00', '14:12:00');
  assert.equal(arrived.contribution, 6400000n);
  assert.equal(arrived.groups[1].weightedReturn, 13000000n);
  const ranks = core.universeTotalReturnScreen(membership, prices, query('14:10:00', '14:12:00'));
  assert.deepEqual(arrived.groups[1].listings[0].ranking, ranks[0]);
  assert.equal(run('14:10:00', '14:16:00').groups[0].weightedReturn, 2000000n);
  assert.equal(run('14:10:00', '14:18:00').groups[0].weightedReturn, 2800000n);
  assert.equal(run('14:20:00', '14:25:00').knownWeight, 400000);
  const gap = run('14:30:00', '14:34:59');
  assert.deepEqual([gap.coveredWeight, gap.contribution, gap.breadth.missing], [0, null, 1]);
  assert.equal(gap.groups[0].listings[0].ranking.status, 'missing-interior');
  assert.deepEqual(run('14:30:00', '14:35:00').groups, []);
  assert.deepEqual(run('14:10:00', '14:11:59'), pending);
});
