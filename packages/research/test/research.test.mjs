import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import { createResearchEngine, MARKET_CORE_WASM_URL, RESEARCH_SDK_VERSION } from '../dist/index.js'

const sample = new URL('../../../crates/core/tests/fixtures/synthetic-formula-bars.csv', import.meta.url)
const checkedInCore = new URL('../../../apps/terminal/public/marketweft_core.wasm', import.meta.url)
const [csv, wasm, expectedWasm] = await Promise.all([
  readFile(sample, 'utf8'), readFile(new URL(MARKET_CORE_WASM_URL)), readFile(checkedInCore),
])

test('long-shadow patterns keep the observed signed trend and shortened close cutoff', async () => {
  const [source, calendar] = await Promise.all(['patterns', 'sessions'].map(kind =>
    readFile(new URL('../../../crates/core/tests/fixtures/synthetic-long-shadow-' + kind + '.csv', import.meta.url), 'utf8')))
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const utc = at => Date.parse(at) / 1000
  const scan = at => engine.replayCandlePatterns(calendar, 60, bars, utc(at), 'long-shadow')
  const early = scan('2025-06-12T14:03:39Z')
  assert.deepEqual(early.map(hit => [hit.kind, hit.barIndex]), [
    ['hammer', 3], ['hanging-man', 7], ['inverted-hammer', 11],
  ])
  const close = '2025-06-12T14:03:40Z'
  const late = scan(close)
  assert.deepEqual(late.at(-1), { kind: 'shooting-star', barIndex: 15, observedAt: utc(close) })
  assert.deepEqual(scan('2025-06-15T14:04:00Z'), late)
  assert.deepEqual(scan('2025-06-12T14:03:39Z'), early)
  assert.ok(engine.replayCandlePatterns(calendar, 60, bars, utc(close)).every(hit => hit.kind !== 'shooting-star'))
})

test('point-in-time sector breadth uses exact closes even when percentage and weight are zero', async () => {
  const [membership, prices, sectors] = await Promise.all(['universe', 'universe-prices', 'universe-sectors'].map(name =>
    readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')))
  const engine = await createResearchEngine(wasm)
  const start = '2025-06-02T14:00:00Z'
  const effective = '2025-06-02T14:10:00Z'
  const revision = prices.trimEnd() + '\nDEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:13:00Z,49.999999\n'
  const metadata = sectors.replace('Financials,0.4', 'Financials,0')
  const query = known => engine.sectorHeatmap(membership, revision, metadata, start, effective, known)
  const before = query(effective)
  assert.deepEqual(before.breadth, { advancing: 1, declining: 0, unchanged: 0, missing: 1, netAdvances: 1 })
  assert.deepEqual(before.groups.find(group => group.sector === 'Financials').breadth,
    { advancing: 0, declining: 0, unchanged: 0, missing: 1, netAdvances: null })
  const known = '2025-06-02T14:13:00Z'
  const after = query(known)
  const financials = after.groups.find(group => group.sector === 'Financials')
  assert.equal(financials.listings[0].returnUnits, 0n)
  assert.equal(financials.knownWeight, 0)
  assert.deepEqual(financials.breadth, { advancing: 0, declining: 1, unchanged: 0, missing: 0, netAdvances: -1 })
  assert.deepEqual(after.breadth, { advancing: 1, declining: 1, unchanged: 0, missing: 0, netAdvances: 0 })
  assert.deepEqual(engine.compareSectorHeatmaps(membership, revision, metadata, start,
    { effective, known: effective }, { effective, known }), { before, after })
  assert.deepEqual(query(effective), before)
})

test('the installed SDK ranks Normal Q–Q evidence at two cutoffs', async () => {
  const engine = await createResearchEngine(wasm);
  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8');
  const bars = engine.parseBars(csv);
  const early = engine.observedNormalQq(bars.slice(0, 5));
  const late = engine.observedNormalQq(bars);
  assert.deepEqual([early.points.length, early.unavailable, early.unchanged], [4, 0, 1]);
  assert.deepEqual([late.points.length, late.unavailable, late.unchanged], [8, 2, 1]);
  assert.deepEqual(early.points.map(point => point.quantile), [-998149, -291191, 291191, 998149]);
  assert.deepEqual(late.points[0], {
    quantile: -1385198, percent: -3921569n, priorAt: bars[6].time, priorClose: 102000000n,
    at: bars[7].time, close: 98000000n,
  });
  assert.deepEqual(engine.observedNormalQq(bars.slice(0, 5)), early);
});

test('the public SDK reproduces cumulative return steps and exact ties', async () => {
  const engine = await createResearchEngine(wasm)

  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8')
  const bars = engine.parseBars(source)
  const early = engine.observedReturnEcdf(bars.slice(0, 5))
  const late = engine.observedReturnEcdf(bars)
  assert.deepEqual([early.pairs, early.unavailable, early.unchanged], [4, 0, 1])
  assert.deepEqual([late.pairs, late.unavailable, late.unchanged], [8, 2, 1])
  assert.deepEqual(late.steps[0], {
    change: -4000000n, priorClose: 102000000n, percent: -3921569n,
    count: 1, cumulative: 1, firstAt: bars[7].time, lastAt: bars[7].time,
  })
  assert.equal(late.steps.at(-1).cumulative, 8)
  assert.deepEqual(engine.observedReturnEcdf(bars.slice(0, 5)), early)
  const tied = engine.observedReturnEcdf([
    { time: 1, close: 100 }, { time: 2, close: 110 }, { time: 3, close: 121 },
  ])
  assert.deepEqual(tied.steps.map(step => [step.count, step.cumulative, step.percent]), [[2, 2, 10000000n]])
})

test('the public SDK reproduces lag pairs and unavailable windows', async () => {
  const engine = await createResearchEngine(wasm)

  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8')
  const bars = engine.parseBars(source)
  const early = engine.observedReturnLag(1, bars.slice(0, 5))
  const late = engine.observedReturnLag(1, bars)
  assert.deepEqual([early.points.length, early.unavailable], [3, 0])
  assert.deepEqual([late.points.length, late.unavailable], [6, 3])
  assert.deepEqual(late.points[3], {
    earlier: { percent: -3921569n, priorAt: bars[6].time, priorClose: 102000000n, at: bars[7].time, close: 98000000n },
    later: { percent: 2040816n, priorAt: bars[7].time, priorClose: 98000000n, at: bars[8].time, close: 100000000n },
  })
  assert.deepEqual(engine.observedReturnLag(1, bars.slice(0, 5)), early)
  const lagTwo = engine.observedReturnLag(2, bars)
  assert.deepEqual([lagTwo.points.length, lagTwo.unavailable], [4, 4])
  assert.throws(() => engine.observedReturnLag(0, bars), /lag from 1 to 32/)
})

test('the public SDK reproduces signed lag correlations and missing windows', async () => {
  const engine = await createResearchEngine(wasm)

  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8')
  const bars = engine.parseBars(source)
  const early = engine.observedReturnLagCorrelation(4, bars.slice(0, 5))
  const late = engine.observedReturnLagCorrelation(4, bars)
  const tuple = row => [row.pairs, row.unavailable, row.coefficient]
  assert.deepEqual(early.map(tuple), [[3, 0, 860165], [2, 0, -1000000], [1, 0, null], [0, 0, null]])
  assert.deepEqual(late.map(tuple), [[6, 3, -673486], [4, 4, 101298], [2, 5, 1000000], [0, 6, null]])
  assert.deepEqual([late[0].firstAt, late[0].lastAt], [bars[2].time, bars[10].time])
  assert.deepEqual([late[3].firstAt, late[3].lastAt], [null, null])
  assert.deepEqual(engine.observedReturnLagCorrelation(4, bars.slice(0, 5)), early)
  assert.throws(() => engine.observedReturnLagCorrelation(33, bars), /maximum lag from 1 to 32/)
})

test('the public SDK reproduces drawdown episodes and interrupted evidence', async () => {
  const engine = await createResearchEngine(wasm)

  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-drawdown-episodes.csv', import.meta.url), 'utf8')
  const bars = engine.parseBars(source)
  const early = engine.observedDrawdownEpisodes(bars.slice(0, 5))
  const late = engine.observedDrawdownEpisodes(bars.slice(0, 13))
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
  const filled = engine.observedDrawdownEpisodes(bars)
  assert.equal(filled.episodes[3].end.ticks, 106000000n)
  assert.equal(filled.episodes[3].status, 'recovered')
  assert.deepEqual(engine.observedDrawdownEpisodes(bars.slice(0, 5)), early)
})

test('the public SDK preserves monthly boxes, coverage and cutoff rewind', async () => {
  const engine = await createResearchEngine(wasm)

  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-monthly-seasonality.csv', import.meta.url), 'utf8')
  const bars = engine.parseBars(source)
  const read = at => engine.monthlySeasonality(bars, 2023, 2026, Date.parse(at) / 1000)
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
})

test('the SDK exposes annual paths, missing months and exact boundaries', async () => {
  const engine = await createResearchEngine(wasm)

  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-monthly-seasonality.csv', import.meta.url), 'utf8')
  const bars = engine.parseBars(source)
  const read = at => engine.annualReturnPaths(bars, 2023, 2026, Date.parse(at) / 1000)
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
})

test('return distribution uses exact signed ratios and reconciles availability before and after rewind', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const early = engine.observedReturnDistribution(100, bars.slice(0, 5))
  assert.deepEqual([early.pairs, early.unavailable, early.unchanged], [4, 0, 1])
  assert.deepEqual(early.bins.map(row => [row.lower, row.upper, row.count]), [
    [-1000000n, 0n, 1], [0n, 1000000n, 1], [1000000n, 2000000n, 2],
  ])
  const late = engine.observedReturnDistribution(100, bars)
  assert.deepEqual([late.pairs, late.unavailable, late.unchanged], [8, 2, 1])
  assert.deepEqual(late.bins.map(row => [row.lower, row.count]), [
    [-4000000n, 1], [-1000000n, 2], [0n, 2], [1000000n, 2], [2000000n, 1],
  ])
  assert.equal(late.bins[0].firstAt, bars[7].time)
  assert.deepEqual(engine.observedReturnDistribution(100, bars.slice(0, 5)), early)
  const wide = engine.observedReturnDistribution(1, [
    { time: 1, close: 2000000000 }, { time: 2, close: 1999999999.999999 }, { time: 3, close: null },
    { time: 4, close: 0.000001 }, { time: 5, close: 2000000000 },
  ])
  assert.equal(wide.bins[0].lower, -10000n)
  assert.equal(wide.bins[1].lower, 199999999999999900000000n)
  assert.equal(wide.unavailable, 2)
  assert.throws(() => engine.observedReturnDistribution(100, [{ ...bars[0], time: 1.5 }]))
})

test('Ulcer Index preserves rolling peak evidence, the warm-up, and genuine zero', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-ulcer-index.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const expected = [null, null, null, null, 13209300n, null, null, null, null, null,
    32274861n, 32274861n, 14433757n, 0n, 0n]
  assert.deepEqual(engine.ulcerIndex(3, bars), expected)
  assert.deepEqual(engine.ulcerIndex(3, bars.slice(0, 11)), expected.slice(0, 11))
  assert.deepEqual(engine.ulcerIndex(2, bars).slice(5, 10), [null, null, null, 0n, 35355339n])
  assert.throws(() => engine.ulcerIndex(0, bars))
})

test('the installed research API returns exact recorded profile cutoffs and opportunity counts', async () => {
  const engine = await createResearchEngine(wasm)
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-footprint.csv', import.meta.url), 'utf8')
  const utc = seconds => new Date(seconds * 1000).toISOString().replace('.000Z', 'Z')
  const query = known => engine.recordedPriceProfile('NASDAQ:NVDA', source, {
    bucketSeconds: 60, priceWidth: '0.5', from: utc(-1), through: utc(60), known: utc(known),
  }, 7000)
  assert.deepEqual(query(-1), { levels: [], volume: null, timeOpportunities: null, observedBrackets: 0, valueAreaBasisPoints: 7000 })
  const early = query(60)
  assert.deepEqual(early.levels.map(row => [row.priceFrom, row.opportunities]), [[-500000n, 2], [100500000n, 1], [101000000n, 1]])
  assert.equal(early.volume.total, 6500000n)
  assert.equal(early.timeOpportunities.pointOfControlFrom, -500000n)
  const late = query(61)
  assert.equal(late.volume.total, 16600001n)
  assert.equal(late.volume.covered, 13000001n)
  assert.deepEqual(late.timeOpportunities, early.timeOpportunities)
  assert.deepEqual(query(65), late)
  assert.deepEqual(query(60), early)
})

test('Raff regression fits exact closes and uses the furthest high or low inside the anchors', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-raff-regression.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const fit = engine.raffRegressionChannel(bars[0].time, bars[4].time, bars)
  assert.deepEqual(fit, { observations: 5, startTicks: 2000000n, endTicks: 10000000n, residualTicks: 13000000n })
  assert.deepEqual(engine.raffRegressionChannel(bars[0].time, bars[4].time, bars.slice(0, 5)), fit)
  assert.equal(engine.raffRegressionChannel(bars[0].time, bars[2].time, bars).residualTicks, 8000000n)
  assert.equal(engine.raffRegressionChannel(bars[0].time, bars[4].time, bars.slice(0, 4)), null)
})

test('quadratic regression keeps every fitted sample and requires both source anchors', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-quadratic-regression.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const run = (end, rows = bars) => engine.quadraticRegressionChannel(bars[0].time, bars[end].time, rows)
  assert.deepEqual(run(4), { observations: 5, startTicks: -1000000n, endTicks: -1000000n, minimumTicks: -5000000n,
    residualTicks: 0n, fittedTicks: [-1000000n, -4000000n, -5000000n, -4000000n, -1000000n] })
  const late = run(6)
  assert.deepEqual(late, { observations: 7, startTicks: 71429n, endTicks: 17857143n, minimumTicks: -6285714n,
    residualTicks: 3214286n, fittedTicks: [71429n, -4642857n, -6285714n, -4857143n, -357143n, 7214286n, 17857143n] })
  assert.deepEqual(run(6, bars.slice(0, 7)), late)
  assert.equal(run(6, bars.slice(0, 6)), null)
  assert.throws(() => run(1), /at least three observed closes/)
})

test('Theil–Sen regression keeps exact signed endpoints and median close residuals', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-theil-sen-regression.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const fit = engine.theilSenRegression(bars[0].time, bars[6].time, bars)
  assert.deepEqual(fit, { observations: 7, startTicks: -5000000n, endTicks: 9400000n, residualTicks: 600000n })
  assert.deepEqual(engine.theilSenRegression(bars[0].time, bars[6].time, bars.slice(0, 7)), fit)
  assert.deepEqual(engine.theilSenRegression(bars[0].time, bars[4].time, bars), {
    observations: 5, startTicks: -4500000n, endTicks: 4000000n, residualTicks: 500000n,
  })
  assert.equal(engine.theilSenRegression(bars[0].time, bars[6].time, bars.slice(0, 6)), null)
  const tooLong = Array.from({ length: 513 }, (_, index) => ({ ...bars[0], time: bars[0].time + index }))
  assert.throws(() => engine.theilSenRegression(tooLong[0].time, tooLong[512].time, tooLong), /512 observed closes/)
})

test('formula walk-forward selects the training objective through the public SDK', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-backtest-' + name + '.csv', import.meta.url), 'utf8')
  const [calendar, bars] = await Promise.all([fixture('sessions'), fixture('bars')])
  const sdk = await createResearchEngine(wasm)
  const query = {
    effective: '2025-04-03T14:11:00Z', known: '2025-04-03T14:09:00Z', trainingBars: 6, testBars: 2,
    candidates: [
      { id: 'Late', entry: 'close >= 13', exit: 'close <= 10' },
      { id: 'Rising', entry: 'close > lag(close, 1)', exit: 'close <= 10' },
    ],
    config: {
      paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' },
      fastWindow: '2', slowWindow: '3', targetShares: '6', participation: '1000', slippage: '0', limitBuffer: '2000', maxWait: '3',
    },
  }
  const run = overrides => sdk.formulaWalk('DEMO:SMA', calendar, bars, '', 60, { ...query, ...overrides })
  const defaultRank = run()
  assert.equal(defaultRank[0].testScore.id, 'Rising')
  assert.deepEqual(run({ objective: 'ending-equity' }), defaultRank)
  const risk = run({ objective: 'lowest-drawdown' })[0]
  assert.deepEqual(risk.scores.map(score => [score.id, score.drawdown]), [['Late', 2200000n], ['Rising', 2600000n]])
  assert.equal(risk.testScore.id, 'Late')
  assert.equal(risk.report.backtest.marks[0].cash, 1000000000n)
  assert.deepEqual(run({ objective: 'lowest-drawdown', known: '2025-04-03T14:08:00Z' }), [])
  assert.throws(() => run({ objective: null }), /supported formula walk-forward objective/)
})

test('mean error band uses exact variable widths and both source anchors', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const run = (end, visible = bars) => engine.regressionMeanErrorBand(bars[0].time, bars[end].time, visible)
  assert.equal(run(7, bars.slice(0, 7)), null)
  assert.throws(() => run(1), /at least three observed closes/)
  assert.deepEqual(run(2).standardErrorTicks, [0n, 0n, 0n])
  const band = run(7)
  assert.deepEqual(band.fittedTicks, [-4583333n, -3595238n, -2607143n, -1619048n, -630952n, 357143n, 1345238n, 2333333n])
  assert.deepEqual(band.standardErrorTicks, [1487659n, 1205961n, 973901n, 833999n, 833999n, 973901n, 1205961n, 1487659n])
  assert.deepEqual(run(5, bars.slice(0, 6)), run(5))
})

test('the public forecast oscillator preserves signed percentages and exact prefixes', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const values = engine.rollingForecastOscillator(3, bars)
  assert.deepEqual(values, [null, null, null, -200000000n, 93333333n, -400000000n, 216666667n, -13333333n])
  assert.deepEqual(engine.rollingForecastOscillator(3, bars.slice(0, 6)), values.slice(0, 6))
  assert.equal(engine.rollingForecastOscillator(4, bars).at(-1), 60000000n)
})

test('the SDK prediction error band preserves the original fitted prices and exact prediction widths', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const run = (end, visible = bars) => engine.regressionPredictionErrorBand(bars[0].time, bars[end].time, visible)
  assert.equal(run(7, bars.slice(0, 7)), null)
  assert.deepEqual(run(5, bars.slice(0, 6)), run(5))
  const band = run(7)
  assert.deepEqual([band.startTicks, band.endTicks, band.minStandardErrorTicks, band.maxStandardErrorTicks],
    [-4583333n, 2333333n, 2450931n, 2743107n])
})

test('Mann–Kendall trend preserves tied variance, signed scores and exact observed prefixes', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const run = bars => engine.rollingMannKendallTrend(3, bars)
  const expected = [null, null, null, 1224745n, -522233n, 0n, 1566699n, 1566699n]
  assert.deepEqual(run(bars), expected)
  assert.deepEqual(run(bars.slice(0, 6)), expected.slice(0, 6))
  assert.equal(engine.rollingMannKendallTrend(4, bars).at(-1), 2038099n)
})

test('rolling close direction runs preserve signed scores, tied closes and exact prefixes', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-close-direction-runs.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const run = bars => engine.rollingCloseDirectionRuns(6, bars)
  const expected = [null, null, null, null, null, -1000000n, 1000000n, 1000000n, 0n,
    -436436n, -436436n, -436436n, -1224745n, -707107n]
  assert.deepEqual(run(bars), expected)
  assert.deepEqual(run(bars.slice(0, 6)), expected.slice(0, 6))
  assert.equal(engine.rollingCloseDirectionRuns(7, bars).at(-1), -1224745n)
})

test('rolling regression diagnostics preserve exact cutoff, flat variance and zero residual', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const run = bars => engine.rollingCloseRegressionDiagnostics(3, bars)
  const expected = [
    [null, null], [null, null], [null, 0n], [75000000n, 816497n],
    [25000000n, 2449490n], [0n, 3265986n], [99324324n, 408248n], [100000000n, 0n],
  ].map(([rSquared, residualStandardDeviation]) => ({ rSquared, residualStandardDeviation }))
  assert.deepEqual(run(bars), expected)
  assert.deepEqual(run(bars.slice(0, 6)), expected.slice(0, 6))
  assert.equal(engine.rollingCloseRegressionDiagnostics(2, bars).at(-1).residualStandardDeviation, null)
})

test('rolling close IQR keeps exact type 7 interpolation, warm-up and zeros', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-close-mad.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const run = bars => engine.rollingCloseInterquartileRange(4, bars)
  const expected = [null, null, null, 27750000n, 25750000n, 25250000n, 0n, 750000n, 3750000n, 4500000n, 6250000n]
  assert.deepEqual(run(bars), expected)
  assert.deepEqual(run(bars.slice(0, 9)), expected.slice(0, 9))
  assert.equal(engine.rollingCloseInterquartileRange(5, bars).at(-1), 6000000n)
})

test('rolling close MAD keeps exact half-tick rounding, warm-up and genuine zero', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-close-mad.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const run = source => engine.rollingCloseMedianAbsoluteDeviation(4, source)
  const expected = [null, null, null, 2000000n, 1000000n, 0n, 0n, 0n, 1500000n, 3000000n, 3000001n]
  assert.deepEqual(run(bars), expected)
  assert.deepEqual(run(bars.slice(0, 9)), expected.slice(0, 9))
  assert.deepEqual(engine.rollingCloseMedianAbsoluteDeviation(1, bars), Array(bars.length).fill(0n))
})

test('Parabolic SAR keeps the capped stop and observed reversals in exact ticks', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-parabolic-sar.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const full = engine.parabolicSar(bars)
  assert.deepEqual(full[0], { up: null, down: null })
  assert.deepEqual(full[8], { up: -349965n, down: null })
  assert.deepEqual(full[13], { up: 17707747n, down: null })
  assert.deepEqual(full[14], { up: null, down: 35000000n })
  assert.deepEqual(full[19], { up: null, down: 23571206n })
  assert.deepEqual(full[20], { up: -19000000n, down: null })
  assert.deepEqual(engine.parabolicSar(bars.slice(0, 14)), full.slice(0, 14))
})

test('Ichimoku Lagging Span preserves exact source and displayed UTC evidence', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-ichimoku-lagging.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const points = engine.ichimokuLaggingSpan(bars)
  assert.equal(points.length, 31)
  assert.ok(points.slice(0, 26).every(point => point === null))
  assert.deepEqual(points[26], { close: -2000001n, sourceAt: bars[26].time, displayedAt: bars[0].time, displayedIndex: 0 })
  assert.equal(points[26].sourceAt - points[26].displayedAt, 42 * 60)
  assert.deepEqual(points[27], { close: 0n, sourceAt: bars[27].time, displayedAt: bars[1].time, displayedIndex: 1 })
  assert.deepEqual(engine.ichimokuLaggingSpan(bars.slice(0, 28)), points.slice(0, 28))
})

test('Ichimoku leading spans retain source availability, exact rounding and signed zero', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-ichimoku-midpoints.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const values = engine.ichimokuLeadingSpans(2, 3, 4, bars)
  assert.deepEqual(values.map(({ spanA, spanB }) => [spanA, spanB]), [
    [null, null], [null, null], [-2250000n, null], [0n, -1000000n],
    [1000001n, -500000n], [1n, 1n], [-1000000n, 0n],
  ])
  assert.deepEqual(engine.ichimokuLeadingSpans(2, 3, 4, bars.slice(0, 4)), values.slice(0, 4))
  assert.throws(() => engine.ichimokuLeadingSpans(2, 3, 3, bars), /increase in that order/)
})

test('the public SDK preserves independently warmed Ichimoku ranges and exact signed midpoints', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-ichimoku-midpoints.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const rows = engine.ichimokuMidpoints(2, 3, bars)
  assert.deepEqual(rows[0], { conversion: null, base: null })
  assert.deepEqual(rows[1], { conversion: -4000000n, base: null })
  assert.deepEqual(rows[3], { conversion: 500000n, base: -500001n })
  assert.deepEqual(rows[4], { conversion: 1500001n, base: 500001n })
  assert.deepEqual(rows.at(-1), { conversion: -2000001n, base: 0n })
  assert.deepEqual(engine.ichimokuMidpoints(2, 3, bars.slice(0, 5)), rows.slice(0, 5))
})

test('the public SDK returns matched breadth history and preserves earlier evidence on rewind', async () => {
  const read = name => readFile(new URL('../../../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices] = await Promise.all([read('synthetic-universe'), read('synthetic-universe-prices')])
  const engine = await createResearchEngine(wasm)
  const utc = time => '2025-06-02T' + time + 'Z'
  const query = known => engine.marketBreadthSeries(membership, prices, utc('14:00:00'), utc('14:27:00'), utc(known), 300)
  const early = query('14:11:59')
  assert.equal(early[1].breadth.missing, 1)
  assert.equal(early[1].cumulativeNetAdvances, 2)
  assert.equal(query('14:12:00')[1].cumulativeNetAdvances, 3)
  const revised = query('14:25:00')
  assert.deepEqual(revised.map(point => point.cumulativeNetAdvances), [1, 1, null, null, 0])
  assert.deepEqual(revised[4].breadth, engine.universeScreenReport(membership, prices,
    utc('14:20:00'), utc('14:25:00'), utc('14:25:00')).breadth)
  assert.deepEqual(query('14:11:59'), early)
})

test('the public SDK reports exact market breadth and preserves the ranking rows on rewind', async () => {
  const read = name => readFile(new URL('../../../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices] = await Promise.all([read('synthetic-universe'), read('synthetic-universe-prices')])
  const engine = await createResearchEngine(wasm)
  const when = time => '2025-06-02T' + time + ':00Z'
  const args = [membership, prices, when('14:00'), when('14:10')]
  const early = engine.universeScreenReport(...args, when('14:11'))
  assert.deepEqual(early.breadth, { advancing: 1, declining: 0, unchanged: 0, missing: 1, netAdvances: 1 })
  assert.deepEqual(early.rows, engine.universeScreen(...args, when('14:11')))
  assert.deepEqual(engine.universeScreenReport(...args, when('14:12')).breadth,
    { advancing: 2, declining: 0, unchanged: 0, missing: 0, netAdvances: 2 })
  assert.deepEqual(engine.universeScreenReport(...args, when('14:11')), early)
  assert.deepEqual(engine.universeScreenReport(membership, prices, when('14:00'), when('14:00'), when('14:00')).breadth,
    { advancing: 0, declining: 0, unchanged: 1, missing: 0, netAdvances: 0 })
})

test('the public SDK opts into consecutive inside and outside ranges at exact cutoffs', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8')
  const [calendar, source] = await Promise.all([fixture('synthetic-candle-pattern-sessions'), fixture('synthetic-inside-outside')])
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const through = Date.parse('2026-01-13T14:02:30Z') / 1000
  const hits = engine.replayCandlePatterns(calendar, 60, bars, through, 'range')
  assert.deepEqual(hits.map(hit => hit.kind), ['inside-bar', 'outside-bar', 'inside-bar', 'outside-bar', 'inside-bar'])
  assert.deepEqual(hits.at(-1), { kind: 'inside-bar', barIndex: 9, observedAt: through })
  assert.deepEqual(engine.replayCandlePatterns(calendar, 60, bars, through - 1, 'range'), hits.slice(0, -1))
})

test('the public SDK keeps prior UTC evidence for opposing gap and body contributions', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-gap-and-body.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const rows = engine.gapAndBody(bars)
  assert.equal(rows[0], null)
  assert.deepEqual(rows[6], { priorAt: bars[5].time, priorClose: 2000000n, gap: 1000000n, body: -4000000n, total: -3000000n })
  assert.deepEqual(rows[7], { priorAt: bars[6].time, priorClose: -1000000n, gap: 0n, body: 0n, total: 0n })
  assert.deepEqual(engine.gapAndBody(bars.slice(0, 5)), rows.slice(0, 5))
})

test('the public SDK keeps timing and unrounded averaging for exact forecast errors', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-forecast-errors.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const rows = engine.rollingCloseForecastErrors(3, bars)
  assert.deepEqual(rows[3], { fittedResidual: -1000000n, forecastError: -5333335n, meanAbsoluteError: null })
  assert.deepEqual(rows.at(-1), { fittedResidual: 0n, forecastError: 0n, meanAbsoluteError: 1111111n })
  assert.equal(engine.rollingCloseForecastErrors(4, bars).at(-1).meanAbsoluteError, 1000000n)
})

test('the public SDK returns exact candle wicks, signed body and total range', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-candle-range-breakdown.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const rows = engine.candleRanges(bars)
  assert.deepEqual(rows[1], { lowerWick: 2000000n, body: -3000000n, upperWick: 1000000n, total: 6000000n })
  assert.deepEqual(rows[3], { lowerWick: 0n, body: 0n, upperWick: 0n, total: 0n })
  assert.deepEqual(engine.candleRanges(bars.slice(0, 2)), rows.slice(0, 2))
})

test('the public SDK returns adaptive, low-pass, high-pass and roofing ticks', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-digital-filters.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  assert.equal(engine.fractalAdaptiveMovingAverage(4, bars).at(-1), 2_101_229n)
  assert.deepEqual(engine.digitalCloseFilters(4, bars).at(-1), { superSmoother: 1_313_225n, highPass: 2_674_707n })
  assert.equal(engine.roofingFilter(3, 5, bars).at(-1), -189_554n)
  assert.equal(engine.roofingFilter(3, 6, bars).at(-1), -598_389n)
})

test('the public SDK distinguishes four rolling log volatility estimates in percentage millionths', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-rolling-log-volatility.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const results = engine.rollingLogVolatility(3, bars)
  assert.deepEqual(results[2], { parkinson: 2_254_703n, yangZhang: null, closeRealized: null, bipower: null })
  assert.deepEqual(results[4], { parkinson: null, yangZhang: null, closeRealized: 1_237_864n, bipower: 0n })
  assert.deepEqual(results.at(-1), { parkinson: 2_132_864n, yangZhang: 2_175_758n, closeRealized: 2_130_656n, bipower: 2_312_224n })
  assert.deepEqual(engine.rollingLogVolatility(3, bars.slice(0, 9)), results.slice(0, 9))
})

test('the public SDK returns both intrabar volatility estimates in percentage millionths', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-ohlc-volatility.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const values = engine.rollingOhlcVolatility(2, bars)
  assert.deepEqual(values.map(({ garmanKlass, rogersSatchell }) => [garmanKlass, rogersSatchell]), [
    [null, null], [17_264_331n, 16_785_301n], [10_425_941n, 9_834_238n], [0n, 0n],
    [null, null], [null, null], [null, null], [3_911_744n, 0n], [12_373_140n, 11_969_673n], [13_207_976n, 13_417_559n],
  ])
  assert.deepEqual(engine.rollingOhlcVolatility(2, bars.slice(0, 7)), values.slice(0, 7))
})

test('point-in-time total returns keep exact split and dividend revisions and replay gaps', async () => {
  const engine = await createResearchEngine(wasm);
  const fixture = kind => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-total-return-' + kind + '.csv', import.meta.url), 'utf8');
  const [calendar, history, splitsCsv, dividendsCsv] = await Promise.all(['sessions', 'bars', 'splits', 'dividends'].map(fixture));
  const bars = engine.parseBars(history);
  const source = { instrument: 'DEMO:TOTAL', currency: 'USD', splitsCsv, dividendsCsv };
  const at = timestamp => Date.parse(timestamp) / 1000;
  const report = (timestamp, inputs = source) => engine.sessionTotalReturns(calendar, 60, bars, at(timestamp), inputs);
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

test('net session returns distinguish missing and reported withholding at the historical cutoff', async () => {
  const engine = await createResearchEngine(wasm);
  const fixture = name => readFile(new URL(`../../../crates/core/tests/fixtures/synthetic-${name}.csv`, import.meta.url), 'utf8');
  const [calendar, history, splitsCsv, dividendsCsv] = await Promise.all([
    'total-return-sessions', 'total-return-bars', 'total-return-splits', 'session-net-total-return-dividends',
  ].map(fixture));
  const bars = engine.parseBars(history);
  const inputs = { instrument: 'DEMO:TOTAL', currency: 'USD', splitsCsv, dividendsCsv };
  const report = timestamp => engine.sessionNetTotalReturns(calendar, 60, bars, Date.parse(timestamp) / 1000, inputs);
  const cutoff = '2025-06-03T14:01:30Z';
  const original = report(cutoff);
  const evidence = row => [row.status, row.cashTicks, row.percent, row.indexTicks];
  assert.deepEqual(evidence(original[1]), ['missing-withholding', null, null, null]);
  assert.equal(original[1].current.ticks, 49000000n);
  assert.deepEqual(evidence(report('2025-06-04T14:00:15Z')[1]), ['complete', 3000000n, 1000000n, 101000000n]);
  assert.deepEqual(evidence(report('2025-06-04T14:00:30Z')[1]), ['complete', 3500000n, 1500000n, 101500000n]);
  assert.deepEqual(evidence(report('2025-06-05T14:00:15Z')[1]), ['complete', 0n, -2000000n, 98000000n]);
  const revised = report('2025-06-09T14:02:00Z');
  assert.deepEqual(evidence(revised[1]), ['complete', 2500000n, 500000n, 100500000n]);
  assert.equal(revised[2].indexTicks, 112806122n);
  assert.deepEqual(revised.slice(3).map(row => row.status), ['missing-close', 'missing-prior', 'complete']);
  assert.equal(revised[5].indexTicks, null);
  assert.deepEqual(report(cutoff), original);
});

test('the net benchmark SDK preserves exact active returns as withholding changes on either leg', async () => {
  const engine = await createResearchEngine(wasm);
  const ref = name => readFile(new URL(`../../../crates/core/tests/fixtures/synthetic-${name}.csv`, import.meta.url), 'utf8');
  const [calendar, history, benchmark, splitsCsv, primaryCash, benchmarkCash] = await Promise.all([
    'total-return-sessions', 'total-return-bars', 'total-return-benchmark-bars', 'total-return-splits',
    'session-net-total-return-dividends', 'session-net-total-return-benchmark-dividends',
  ].map(ref));
  const source = { instrument: 'DEMO:TOTAL', bars: engine.parseBars(history), splitsCsv, dividendsCsv: primaryCash };
  const reference = { instrument: 'DEMO:BENCHMARK', bars: engine.parseBars(benchmark), dividendsCsv: benchmarkCash };
  const compare = cutoff => engine.compareSessionNetTotalReturns(calendar, 60, Date.parse(cutoff) / 1000, 'USD', source, reference);
  const first = compare('2025-06-03T14:01:30Z');
  assert.deepEqual([first[1].series.status, first[1].benchmark.cashTicks, first[1].activePercent],
    ['missing-withholding', 200000n, null]);
  assert.equal(compare('2025-06-04T14:00:15Z')[1].activePercent, 400000n);
  const gap = compare('2025-06-04T14:01:00Z')[1];
  assert.deepEqual([gap.series.indexTicks, gap.benchmark.status, gap.activePercent], [101500000n, 'missing-withholding', null]);
  assert.equal(compare('2025-06-04T14:02:00Z')[1].activePercent, 0n);
  assert.equal(compare('2025-06-05T14:00:15Z')[1].activePercent, -3500000n);
  assert.deepEqual(compare('2025-06-03T14:01:30Z'), first);
});

test('the benchmark SDK reports an active return rounded from exact underlying returns', async () => {
  const fixture = kind => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-total-return-' + kind + '.csv', import.meta.url), 'utf8');
  const calendar = await fixture('sessions');
  const engine = await createResearchEngine(wasm);
  const make = (instrument, close) => ({
    instrument,
    bars: engine.parseBars([
      'time,open,high,low,close,volume', '2025-06-02T14:01:00Z,250,250,250,250,1',
      ['2025-06-03T14:01:00Z', close, close, close, close, 1].join(','),
    ].join('\n')),
  });
  const series = make('DEMO:SERIES', '250.000001');
  const benchmark = make('DEMO:BENCHMARK', '249.999999');
  const run = (series, benchmark) => engine.compareSessionTotalReturns(
    calendar, 60, Date.parse('2025-06-03T14:01:30Z') / 1000, 'USD', series, benchmark);
  const rows = run(series, benchmark);
  assert.equal(rows[0].activePercent, null);
  assert.deepEqual([rows[1].series.percent, rows[1].benchmark.percent, rows[1].activePercent], [0n, 0n, 1n]);
  assert.equal(run(benchmark, series)[1].activePercent, -1n);
});

test('the public research SDK compares a raw history with a corrected provider close', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-total-return-' + name + '.csv', import.meta.url), 'utf8');
  const [calendar, source, provider, splitsCsv, dividendsCsv, benchmarkCash] =
    await Promise.all(['sessions', 'bars', 'provider-benchmark', 'splits', 'dividends', 'benchmark-dividends'].map(fixture));
  const engine = await createResearchEngine(wasm);
  const primary = { instrument: 'DEMO:TOTAL', prices: { kind: 'raw', bars: engine.parseBars(source) }, splitsCsv, dividendsCsv };
  const benchmark = { instrument: 'DEMO:BENCHMARK', prices: { kind: 'provider', csv: provider }, dividendsCsv: benchmarkCash };
  const at = text => Date.parse('2025-06-03T' + text + 'Z') / 1000;
  const run = cutoff => engine.compareObservedSessionTotalReturns(calendar, 60, at(cutoff), 'USD', primary, benchmark);
  assert.equal(run('14:01:30')[1].activePercent, 250000n);
  const withdrawn = run('14:02:00')[1];
  assert.equal(withdrawn.activePercent, null);
  assert.equal(withdrawn.series.currentPriceObservation, null);
  assert.equal(withdrawn.benchmark.currentPriceObservation.action, 'withdraw');
  assert.equal(run('14:02:10')[1].activePercent, -250000n);
  assert.deepEqual(engine.observedSessionTotalReturns(calendar, 60, at('14:02:00'), 'USD', primary)[1], withdrawn.series);
});

test('observed net session returns retain corrected prices, withholding gaps and mixed-source evidence', async () => {
  const ref = name => readFile(new URL(`../../../crates/core/tests/fixtures/synthetic-${name}.csv`, import.meta.url), 'utf8');
  const [calendar, raw, seriesCsv, benchmarkCsv, splitsCsv, dividendsCsv, benchmarkCash] = await Promise.all([
    'total-return-sessions', 'total-return-bars', 'total-return-provider-series', 'total-return-provider-benchmark',
    'total-return-splits', 'session-net-total-return-dividends', 'session-net-total-return-benchmark-dividends',
  ].map(ref));
  const engine = await createResearchEngine(wasm);
  const series = { instrument: 'DEMO:TOTAL', prices: { kind: 'provider', csv: seriesCsv }, splitsCsv, dividendsCsv };
  const benchmark = { instrument: 'DEMO:BENCHMARK', prices: { kind: 'provider', csv: benchmarkCsv }, dividendsCsv: benchmarkCash };
  const at = cutoff => Date.parse('2025-06-' + cutoff + 'Z') / 1000;
  const run = (cutoff, primary = series) => engine.compareObservedSessionNetTotalReturns(calendar, 60, at(cutoff), 'USD', primary, benchmark);
  const first = run('03T14:01:40');
  assert.deepEqual([first[1].series.status, first[1].series.current.ticks, first[1].activePercent],
    ['missing-withholding', 49000000n, null]);
  assert.equal(run('03T14:01:50')[1].series.current.ticks, 49500000n);
  assert.equal(run('03T14:02:00')[1].benchmark.currentPriceObservation.action, 'withdraw');
  assert.equal(run('04T14:00:15')[1].activePercent, 900000n);
  assert.equal(run('04T14:01:00')[1].benchmark.status, 'missing-withholding');
  const recovered = run('04T14:02:00');
  assert.equal(recovered[1].activePercent, 500000n);
  assert.deepEqual(engine.observedSessionNetTotalReturns(calendar, 60, at('04T14:02:00'), 'USD', series)[1], recovered[1].series);
  const mixed = run('04T14:00:15', { ...series, prices: { kind: 'raw', bars: engine.parseBars(raw) } })[1];
  assert.deepEqual([mixed.series.currentPriceObservation, mixed.activePercent], [null, -100000n]);
  assert.deepEqual(run('03T14:01:40'), first);
});

test('session weekday returns retain DST, missing final bars and venue trading dates', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-weekday-' + name + '.csv', import.meta.url), 'utf8')
  const [calendar, source] = await Promise.all([fixture('sessions'), fixture('bars')])
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const at = text => Date.parse(text) / 1000
  const run = text => engine.sessionWeekdayReturns(calendar, 60, bars, at(text))
  const before = run('2025-03-10T13:31:29Z')
  const through = run('2025-03-10T13:31:30Z')
  assert.equal(before.weekdays[0].observed, 0)
  assert.equal(before.weekdays[0].pending, 3)
  assert.equal(through.sessions[1].percent, 30000000n)
  const last = run('2025-03-23T23:56:30Z')
  assert.deepEqual(last.sessions.map(row => row.percent), [null, 30000000n, null, null, -10000000n, 0n, 25000000n])
  assert.equal(last.sessions[3].prior, null)
  assert.equal(last.sessions.at(-1).weekday, 1)
  assert.equal(last.sessions.at(-1).tradingDate, at('2025-03-24T00:00:00Z'))
  assert.deepEqual(last.weekdays[0].distribution, {
    minimum: 0n, lowerQuartile: 12500000n, median: 25000000n, upperQuartile: 27500000n, maximum: 30000000n,
  })
  assert.deepEqual(run('2025-03-10T13:31:29Z'), before)
})

test('the public SDK aligns session relative volume with prior observed slots and skips shorter intervals', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-session-volume-' + name + '.csv', import.meta.url), 'utf8')
  const [calendar, reports] = await Promise.all([fixture('calendar'), fixture('bars')])
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(reports)
  const run = (lookback, cutoff) => engine.sessionRelativeVolume(calendar, 60, bars, lookback, Date.parse(cutoff) / 1000)
  const cutoff = '2025-11-05T14:33:00Z'
  const rows = run(2, cutoff)
  assert.deepEqual(rows.slice(-3).map(row => [row.contributingSessions, row.average, row.relative]), [
    [2, 150_000_000n, 3_000_000n], [0, null, null], [1, 0n, null],
  ])
  assert.equal(run(1, cutoff)[7].relative, null)
  assert.deepEqual(run(2, '2025-11-04T14:31:30Z'), rows.slice(0, 7))
})

test('the public SDK returns signed Ease of Movement and the causal Negative Volume Index', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-volume-movement.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const movement = engine.easeOfMovement(3, bars)
  const index = engine.negativeVolumeIndex(bars)
  assert.deepEqual(movement.slice(0, 5), [null, null, null, 333_333n, -1_666_667n])
  assert.deepEqual(engine.easeOfMovement(1, bars).slice(5, 8), [0n, 0n, -18_000_000n])
  assert.deepEqual(index.slice(5, 10), [1_066_666_667n, 1_200_000_000n, 1_200_000_000n, null, 1_800_000_000n])
  assert.deepEqual(engine.easeOfMovement(3, bars.slice(0, 8)), movement.slice(0, 8))
  assert.deepEqual(engine.negativeVolumeIndex(bars.slice(0, 8)), index.slice(0, 8))
})

test('the public SDK connects net paper dividends to cash receipts and retains full withholding', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, dividends] = await Promise.all(
    ['listing-risk-membership', 'listing-risk-prices', 'cross-section-liquidity', 'paper-dividend-withholding'].map(fixture))
  const engine = await createResearchEngine(wasm)
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z'
  const run = known => engine.crossSectionReplay(membership, prices, liquidity, utc(1), utc(6), utc(known), {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }, { accountCurrency: 'USD', dividends, delistings: '' })
  const paid = run(5)
  const payment = paid.dividendPostings[0]
  assert.equal(paid.cash, 539_600_000n)
  assert.equal(paid.receipts.find(row => row.id === payment.receiptId).cashDelta, 3_000_000n)
  assert.equal(run(6).cash, 540_100_000n)
  const reversed = run(7)
  assert.equal(reversed.cash, 536_600_000n)
  const foreign = reversed.dividendPostings.at(-1)
  assert.deepEqual([foreign.currency, foreign.grossDelta, foreign.withholdingDelta, foreign.cashDelta, foreign.receiptId],
    ['EUR', 6_000_000n, 6_000_000n, 0n, null])
  assert.deepEqual(run(5), paid)
})

test('the public SDK values net portfolio dividends with the withholding known at each cutoff', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, holdings, closes, terms, dividends] = await Promise.all(
    ['universe', 'portfolio-holdings', 'universe-prices', 'delisting-terms', 'portfolio-dividend-withholding'].map(fixture))
  const engine = await createResearchEngine(wasm)
  const query = (minute, known = minute) => engine.portfolioAsOf(membership, holdings, closes, terms,
    '2025-06-02T14:' + minute + ':00Z', '2025-06-02T14:' + known + ':00Z', dividends)
  const original = query('45')
  assert.deepEqual(original.income.totals, [{ currency: 'USD', receivable: 5000000n, cash: 2000000n, withholding: 500000n }])
  const revised = query('55', '58')
  assert.equal(revised.income.hasReportedWithholding, true)
  assert.deepEqual(revised.income.dividends.map(row => [row.listing, row.entitledShares, row.amount, row.paidWithholding, row.netPaid]), [
    ['ALFA-001', 2, 2000000n, 400000n, 1600000n],
    ['BETA-001', 8, 4000000n, 4000000n, 0n],
    ['BETA-002', 3, 6000000n, 600000n, 5400000n],
  ])
  assert.deepEqual(query('45'), original)
})

test('the public SDK replays reported withholding without altering legacy dividend fields', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8')
  const [source, legacy] = await Promise.all([fixture('synthetic-dividend-withholding'), fixture('synthetic-cash-dividends')])
  const engine = await createResearchEngine(wasm)
  const events = engine.dividendLedger('DEMO:DIVIDEND', source, 100)
  const initial = events.find(event => event.kind === 'pay')
  assert.equal(initial.withholdingPerShare, 100000n)
  assert.deepEqual([initial.movements[0].cash, initial.movements[0].withholding], [40000000n, 10000000n])
  const transfer = events.find(event => event.currency === 'CAD')
  assert.deepEqual(transfer.movements.map(row => [row.currency, row.cashDelta, row.withholdingDelta]),
    [['USD', -43000000n, -7000000n], ['CAD', 48000000n, 12000000n]])
  const earlier = engine.dividendLedger('DEMO:DIVIDEND', legacy, 100)
  assert.ok(earlier.every(event => !Object.hasOwn(event, 'withholdingPerShare')))
  assert.ok(earlier.flatMap(event => event.movements).every(row => !Object.hasOwn(row, 'withholding')))
})

test('the public SDK returns exact medians and percent ranks with duplicate closes', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-close-order-statistics.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const rolling = engine.rollingCloseOrderStatistics(3, bars)
  assert.deepEqual(rolling[0], { median: null, percentileRank: null })
  assert.deepEqual(rolling[3], { median: 2000000n, percentileRank: 75000000n })
  assert.deepEqual(rolling[8], { median: 0n, percentileRank: 0n })
  assert.deepEqual(engine.rollingCloseOrderStatistics(4, bars).at(-1), { median: -500000n, percentileRank: 16666667n })
  assert.deepEqual(engine.rollingCloseOrderStatistics(3, bars.slice(0, 7)), rolling.slice(0, 7))
})

test('the public SDK measures Time Underwater in whole UTC seconds with signed peak evidence', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-time-underwater.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const report = engine.observedTimeUnderwater(bars)
  assert.deepEqual(report[1], { peakAt: 1748872800, peakClose: -3000000n, elapsedSeconds: 60 })
  assert.deepEqual(report[5], { peakAt: 1748873160, peakClose: 100000000n, elapsedSeconds: 0 })
  assert.equal(report.at(-1).elapsedSeconds, 300)
  assert.deepEqual(engine.observedTimeUnderwater(bars.slice(0, 5)), report.slice(0, 5))
})

test('the public SDK scans completed star patterns at an inclusive observation cutoff', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/' + name + '.csv', import.meta.url), 'utf8')
  const [calendar, source] = await Promise.all([fixture('synthetic-candle-star-sessions'), fixture('synthetic-candle-stars')])
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const at = known => engine.replayCandlePatterns(calendar, 60, bars, Date.parse(known) / 1000)
    .filter(hit => hit.kind.endsWith('-star'))
  const early = at('2026-01-12T14:03:00Z')
  assert.deepEqual(early.map(hit => [hit.kind, hit.barIndex]), [['morning-star', 2]])
  assert.equal(at('2026-01-13T14:02:29Z').length, 3)
  const full = at('2026-01-13T14:02:30Z')
  assert.deepEqual(full.map(hit => [hit.kind, hit.barIndex]),
    [['morning-star', 2], ['evening-star', 5], ['morning-doji-star', 11], ['evening-doji-star', 17]])
  assert.deepEqual(at('2026-01-12T14:03:00Z'), early)
})

test('the public SDK gives the fitted close at each observed index', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-rolling-regression.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const expected = [null, null, 0n, 333333n, 0n, -1666667n, -4000000n, -3500000n]
  assert.deepEqual(engine.leastSquaresMovingAverage(3, bars), expected)
  assert.deepEqual(engine.leastSquaresMovingAverage(3, bars.slice(0, 6)), expected.slice(0, 6))
  assert.equal(engine.leastSquaresMovingAverage(4, bars).at(-1), -3900000n)
})

test('the public SDK returns exact close dispersion, warm-up and genuine zeros', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-close-dispersion.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const bars = engine.parseBars(source)
  const whole = engine.rollingCloseStandardDeviation(2, bars)
  assert.deepEqual(whole, [null, 3000000n, 0n, 1500000n, 0n])
  assert.deepEqual(engine.rollingCloseStandardDeviation(2, bars.slice(0, 3)), whole.slice(0, 3))
  assert.deepEqual(engine.rollingCloseStandardDeviation(3, bars), [null, null, 2828427n, 1414214n, 1414214n])
  assert.throws(() => engine.rollingCloseStandardDeviation(0, bars), /100,000/)
})

test('the public SDK captures raw prints inclusive of the cutoff and keeps full sequences', async () => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-recorded-prints.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const at = cutoff => engine.recordedTradePrints('NASDAQ:NVDA', source, cutoff)
  assert.deepEqual(at('2025-06-02T13:59:59Z'), [])
  const early = at('2025-06-02T14:00:00Z')
  assert.deepEqual(early.map(row => [row.sequence, row.priceTicks, row.reportedSide]),
    [[9007199254740993n, -2000001n, 'buy'], [9007199254740994n, 0n, 'unknown']])
  const late = at('2025-06-02T14:00:02Z').at(-1)
  assert.deepEqual([late.executedAt, late.observedAt, late.reportedSide], [1748872797, 1748872802, 'sell'])
  const last = at().at(-1)
  assert.deepEqual([last.sequence, last.priceTicks, last.sizeTicks], [(1n << 64n) - 1n, -10500001n, 500000n])
  assert.deepEqual(at('2025-06-02T14:00:00Z'), early)
  assert.throws(() => engine.recordedTradePrints('nasdaq:nvda', source), /canonical recorded instrument/)
})

test('the public SDK builds recorded notional bars with exact wide values and cutoff rewind', async () => {
  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-notional-trades.csv', import.meta.url), 'utf8')
  const engine = await createResearchEngine(wasm)
  const at = known => engine.recordedNotionalBars('NASDAQ:NVDA', csv, 5_000_000n, known)
  const early = at('2025-06-02T14:00:01Z')
  assert.equal(early[0].complete, false)
  assert.equal(early[0].grossNotionalTrillionths, 2_000_003_000_001n)
  assert.equal(early[0].lastSequence, 9_007_199_254_740_994n)
  const full = at()
  assert.deepEqual(full.map(row => [row.complete, row.grossNotionalTrillionths]),
    [[true, 5_000_003_000_001n], [true, 5_000_000_000_000n], [true, 5_250_000_500_000n], [false, 800_000_800_000n]])
  assert.deepEqual(at('2025-06-02T14:00:02Z'), full.slice(0, 1))
  assert.deepEqual(at('2025-06-02T14:00:01Z'), early)
  const wide = csv.split('\n')[0] + '\nNASDAQ:NVDA,1748872800,1748872800,18446744073709551615,-2000000000,2000000000\n'
  const [bar] = engine.recordedNotionalBars('NASDAQ:NVDA', wide, 1n)
  assert.equal(bar.firstSequence, (1n << 64n) - 1n)
  assert.equal(bar.grossNotionalTrillionths, (2_000_000_000_000_000n) ** 2n)
})

test('the public SDK reproduces downside risk at independent observed cutoffs', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-listing-risk-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, closes] = await Promise.all([fixture('membership'), fixture('prices')])
  const engine = await createResearchEngine(wasm)
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z'
  const at = (minute, overrides = {}) => engine.listingDownsideRiskAsOf(membership, closes, 'A', 'B', {
    from: utc(0), through: utc(6), known: utc(minute), intervalSeconds: 60, windowPeriods: 3,
    volatilityPeriods: 1, ...overrides,
  })
  const first = at(6)
  assert.deepEqual([first.leftListingId, first.rightListingId, first.fromAt, first.throughAt, first.knownAt],
    ['A', 'B', 1748872800, 1748873160, 1748873160])
  assert.deepEqual(first.rows.map(row => row.pairedReturns), [1, 1, 2, 3])
  assert.equal(first.rows[0].leftDownside, 0)
  assert.equal(first.rows[0].rightLossReturns, 1)
  assert.ok(Math.abs(first.rows[0].rightDownside - 0.1) < 1e-14)
  const observed = at(7).rows[0]
  assert.equal(observed.rightLossReturns, 2)
  assert.ok(Math.abs(observed.rightDownside - 0.1 * Math.sqrt(2 / 3)) < 1e-14)
  assert.equal(at(8).rows.at(-1).leftReturns, 1)
  assert.ok(at(0).rows.every(row => row.leftDownside === null && row.rightDownside === null))
  assert.deepEqual(at(6), first)
  assert.throws(() => at(6, { intervalSeconds: 70 }), /interval boundary/)
})

test('the public SDK preserves allocation cutoffs and common coverage through a late close', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-listing-risk-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices] = await Promise.all([fixture('membership'), fixture('prices')])
  const engine = await createResearchEngine(await readFile(new URL(MARKET_CORE_WASM_URL)))
  const time = minute => '2025-06-02T14:0' + minute + ':00Z'
  const at = known => engine.portfolioAllocationAsOf(membership, prices, ['B', 'A'], {
    from: time(0), through: time(6), known: time(known), intervalSeconds: 60,
  })
  const original = at(6)
  assert.deepEqual([original.fromAt, original.throughAt, original.knownAt, original.intervalSeconds],
    [1748872800, 1748873160, 1748873160, 60])
  assert.equal(original.commonReturns, 4)
  assert.deepEqual(original.listings.map(row => [row.listingId, row.knownReturns, row.optimizedBasisPoints]),
    [['A', 6, 5000], ['B', 4, 5000]])
  assert.equal(original.sample.optimizedVolatility, 0)
  assert.equal(at(7).commonReturns, 6)
  assert.equal(at(1).sample, null)
  assert.equal(at(1).listings[0].optimizedBasisPoints, null)
  assert.deepEqual(at(6), original)
  assert.equal(Object.hasOwn(original, 'maximumWeightBasisPoints'), false)

  const members = membership + `RISK,C-ADD,C,DEMO:GAMMA,${time(0)},${time(0)},add\n`
  const closes = prices.replaceAll(',90\n', ',120\n') + [[0, 0], [1, 1], [2, 7]]
    .map(([at, known]) => `RISK,C,${time(at)},${time(known)},10\n`).join('')
  const capped = (known, maximumWeightBasisPoints = 6000) =>
    engine.portfolioAllocationAsOf(members, closes, ['C', 'A', 'B'], {
      from: time(0), through: time(6), known: time(known), intervalSeconds: 60, maximumWeightBasisPoints,
    })
  const cappedEarly = capped(6)
  assert.equal(cappedEarly.maximumWeightBasisPoints, 6000)
  assert.equal(cappedEarly.sample, null)
  assert.deepEqual(capped(7).listings.map(row => row.optimizedBasisPoints), [4000, 0, 6000])
  assert.deepEqual(capped(7, 10000).listings.map(row => row.optimizedBasisPoints), [0, 0, 10000])
  assert.throws(() => capped(6, 3333), /fully allocated/)
  assert.deepEqual(capped(6), cappedEarly)
})

test('equity target drift matches the terminal across original, revised and withdrawn reports', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const reports = await Promise.all(['universe', 'portfolio-holdings', 'universe-prices', 'delisting-terms', 'equity-targets'].map(fixture))
  const research = await createResearchEngine(wasm)
  const utc = minute => '2025-06-02T14:' + minute + ':00Z'
  const query = (known, effective = 10) => research.equityTargetDriftAsOf(...reports, utc(effective), utc(known))
  const missing = query(11)
  assert.equal(missing.effectiveAt, Date.parse(utc(10)) / 1000)
  assert.equal(missing.knownAt, Date.parse(utc(11)) / 1000)
  assert.deepEqual(missing.rows[1], { currency: 'USD', listing: 'BETA-001', inEquity: true, actualWeightMicros: null,
    target: { effectiveAt: 1748872800, observedAt: 1748873460, weightMicros: 60000000n }, driftMicros: null })
  assert.deepEqual([query(12), query(16), query(12)].map(report => report.rows[1].driftMicros), [13298429n, 1227080n, 13298429n])
  assert.deepEqual(query(45, 45).rows.map(row => [row.currency, row.listing, row.inEquity, row.target.weightMicros, row.driftMicros]),
    [['EUR', 'BETA-002', true, 100000000n, 0n], ['USD', 'ALFA-001', true, 0n, null], ['USD', 'BETA-001', false, null, null]])
  const [members, holdings, prices, , targets] = reports
  assert.throws(() => research.equityTargetDriftAsOf(members, holdings, prices, 'X'.repeat(1024 * 1024 + 1), targets, utc(10), utc(10)),
    /delisting terms exceed 1 MiB/)
})

test('point-in-time equity concentration matches the terminal in the public TypeScript SDK', async () => {
  const [membership, holdings, closes] = await Promise.all(['universe', 'portfolio-holdings', 'universe-prices'].map(name =>
    readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')))
  const research = await createResearchEngine(wasm)
  const utc = minute => '2025-06-02T14:' + minute + ':00Z'
  const run = (known, effective = 10) => research.equityConcentrationAsOf(membership, holdings, closes, utc(effective), utc(known))
  const early = run(10)
  assert.equal(early.effectiveAt, Date.parse(utc(10)) / 1000)
  assert.equal(early.knownAt, early.effectiveAt)
  assert.deepEqual(early.groups[0].positions.map(row => [row.listing, row.rank, row.weightMicros]),
    [['ALFA-001', 1, 100000000n], ['BETA-001', null, null]])
  assert.deepEqual([early, run(12), run(16), run(10)].map(row => row.groups[0].grossMark),
    [204000000n, 764000000n, 709000000n, 204000000n])
  assert.equal(run(12).groups[0].positions[0].weightMicros, 73298429n)
  assert.equal(run(16).groups[0].positions[0].weightMicros, 71227080n)
  assert.deepEqual(run(45, 45).groups.map(group => [group.currency, group.grossMark, group.positions[0].listing]),
    [['EUR', 225000000n, 'BETA-002'], ['USD', null, 'ALFA-001']])
})

test('portfolio FX uses exact subtotal ticks and both evidence cutoffs in the public TypeScript SDK', async () => {
  const rates = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-portfolio-fx.csv', import.meta.url), 'utf8')
  const research = await createResearchEngine(wasm)
  const utc = minute => '2025-06-02T14:' + minute + ':00Z'
  const amounts = [{ currency: 'USD', subtotal: 70000000n }, { currency: 'EUR', subtotal: 225000000n }]
  const run = (known, reporting = 'USD') => research.portfolioFxAsOf(rates, reporting, utc(45), utc(known), amounts)
  const before = run(45)
  assert.deepEqual(before.rows.map(row => [row.currency, row.converted]), [['EUR', null], ['USD', 70000000n]])
  assert.deepEqual([run(46).knownSubtotal, run(49).knownSubtotal, run(50).knownSubtotal], [340000000n, 362500000n, 362500000n])
  assert.deepEqual(run(45), before)
  const inverse = run(49, 'EUR')
  assert.equal(inverse.knownSubtotal, 278846154n)
  assert.equal(inverse.rows[1].rate.inverted, true)
  assert.equal(inverse.rows[1].rate.observedAt, Date.parse(utc(49)) / 1000)
  const wide = (1n << 127n) - 1n
  assert.equal(research.portfolioFxAsOf(rates, 'USD', utc(45), utc(45), [{ currency: 'USD', subtotal: wide }]).knownSubtotal, wide)
})

test('the public TypeScript SDK runs exact contiguous portfolio paths at independent cutoffs', async () => {
  const reports = kind => readFile(new URL(
    '../../../crates/core/tests/fixtures/synthetic-listing-risk-' + kind + '.csv', import.meta.url,
  ), 'utf8')
  const [research, membership, prices] = await Promise.all([createResearchEngine(wasm), reports('membership'), reports('prices')])
  const utc = minute => '2025-06-02T14:0' + minute + ':00Z'
  const allocations = [{ listingId: 'A', weightBasisPoints: 5000 }, { listingId: 'B', weightBasisPoints: 5000 }]
  const run = known => research.portfolioScenarios(membership, prices, allocations, {
    from: utc(0), through: utc(6), known: utc(known), intervalSeconds: 60, startingValue: '100',
    feeBasisPoints: 100, seed: 9007199254740993n, paths: 5, horizon: 4, blockSize: 3,
  })
  const original = run(6)
  assert.equal(original.eligibleBlocks, 1)
  assert.deepEqual(original.paths, Array(5).fill({ endingValue: 99950000n, drawdownMillionths: 500n, fees: 50000n }))
  assert.equal(run(7).eligibleBlocks, 4)
  assert.equal(run(8).eligibleBlocks, 2)
  assert.deepEqual(run(6), original)
})

test('the TypeScript SDK uses the shipped Wasm and preserves exact formula prefixes', async () => {
  assert.deepEqual(wasm, expectedWasm)
  const research = await createResearchEngine(wasm)
  assert.equal(research.version, RESEARCH_SDK_VERSION)
  const bars = research.parseBars(csv)
  const expected = [null, 11000000n, null, null, 14500000n, 16833333n]
  const expression = 'ema(if(close == 11, close / 0, close), 2)'
  assert.deepEqual(research.evaluateFormula(expression, bars), { version: 1, values: expected })
  for (let end = 0; end <= bars.length; end++) {
    assert.deepEqual(research.evaluateFormula(expression, bars.slice(0, end)).values, expected.slice(0, end))
  }
})

test('the packaged SDK evaluates a bounded scalar plugin with exact bigint input', async () => {
  const file = new URL('../../../crates/core/tests/fixtures/scalar-plugins.txt', import.meta.url)
  const [source, research] = await Promise.all([readFile(file, 'utf8'), createResearchEngine(wasm)])
  const module = name => Buffer.from(source.match(new RegExp('^' + name + ' ([a-f0-9]+)$', 'm'))[1], 'hex')
  assert.equal(research.evaluateScalarPlugin(module('increment'), -123456789n), -123456788n)
  assert.throws(() => research.evaluateScalarPlugin(module('fuel'), 0n), /execution budget/)
  assert.equal(research.evaluateScalarPlugin(module('increment'), 0n), 1n)
  assert.match(await readFile(new URL('../dist/WASM-THIRD-PARTY.txt', import.meta.url), 'utf8'), /wasmi 2\.0\.3/)
})

test('the packaged SDK exports exact plugin series at separate UTC cutoffs', async () => {
  const file = new URL('../../../crates/core/tests/fixtures/scalar-plugins.txt', import.meta.url)
  const [source, research] = await Promise.all([readFile(file, 'utf8'), createResearchEngine(wasm)])
  const increment = Buffer.from(/^increment ([a-f0-9]+)$/m.exec(source)[1], 'hex')
  const at = '2025-06-03T14:00:00Z'
  const first = Date.parse(at) / 1000
  const bars = research.parseBars('time,open,high,low,close,volume\n' +
    at + ',-0.000005,-0.000005,-0.000005,-0.000005,1\n' +
    '2025-06-03T14:03:00Z,0.000003,0.000003,0.000003,0.000003,1\n')
  assert.deepEqual(research.evaluateScalarPluginSeries(increment, bars, first - 120, first - 1), [])
  const one = { time: first, close: -5n, value: -4n }
  assert.deepEqual(research.evaluateScalarPluginSeries(increment, bars, first, first), [one])
  assert.deepEqual(research.evaluateScalarPluginSeries(increment, bars, first, first + 180),
    [one, { time: first + 180, close: 3n, value: 4n }])
})

test('the packaged SDK supplies exact monthly price evidence at a historical cutoff', async () => {
  const fixture = new URL('../../../crates/core/tests/fixtures/synthetic-monthly-returns.csv', import.meta.url)
  const [history, research] = await Promise.all([readFile(fixture, 'utf8'), createResearchEngine(wasm)])
  const bars = research.parseBars(history)
  const first = research.monthlyReturns(bars, 2024, 2024, bars[1].time)
  assert.equal(first.length, 12)
  assert.deepEqual(first[0], { year: 2024, month: 1, window: 'month-to-date',
    prior: { at: bars[0].time, ticks: 80000000n }, current: { at: bars[1].time, ticks: 90000000n }, percent: 12500000n })
  const later = research.monthlyReturns(bars, 2024, 2024, bars[3].time)
  assert.equal(later[0].percent, 25000000n)
  assert.equal(later[1].percent, -25000000n)
  assert.deepEqual(research.monthlyReturns(bars, 2024, 2024, bars[1].time), first)
})

test('the packaged SDK replays economic reports and their evidence at independent UTC cutoffs', async () => {
  const fixture = new URL('../../../crates/core/tests/fixtures/synthetic-macro-calendar.csv', import.meta.url)
  const [reports, research] = await Promise.all([readFile(fixture, 'utf8'), createResearchEngine(wasm)])
  const utc = time => '2025-04-03T' + time + 'Z'
  const query = (published, known, data = reports) => research.macroAsOf(data, utc(published), utc(known))
  assert.equal(research.macroIndex(reports), Date.parse(utc('13:02:00')) / 1000)
  assert.deepEqual(query('12:00:00', '14:52:00'), [])
  assert.deepEqual(query('14:29:59', '14:32:00')[0].actualHistory, [])
  assert.deepEqual(query('14:30:00', '14:31:59')[0].actualHistory, [])
  const original = query('14:30:00', '14:32:00')
  assert.deepEqual(original[0].actualHistory, [{
    recordId: 'CPI-A0', publishedAt: 1743690600, observedAt: 1743690720,
    scheduledAt: null, value: 2700000n, supersedes: null,
  }])
  assert.equal(original[0].forecast.recordId, 'CPI-F2')
  assert.equal(original[1].forecast, null)
  const revised = query('14:50:00', '14:52:00')
  assert.deepEqual(revised[0].actualHistory.map(row => [row.recordId, row.value, row.supersedes]), [
    ['CPI-A0', 2700000n, null], ['CPI-A1', 2600000n, 'CPI-A0'], ['CPI-A2', 2800000n, 'CPI-A1'],
  ])
  const wide = reports.replace('2.8,CPI-A1', '-9007199254.740993,CPI-A1')
  assert.equal(query('14:50:00', '14:52:00', wide)[0].actualHistory[2].value, -9007199254740993n)
  const late = reports.replace('14:32:00Z,,2.7', '14:49:00Z,,2.7')
  assert.deepEqual(query('14:45:00', '14:48:00', late)[0].actualHistory, [])
  assert.deepEqual(query('14:30:00', '14:32:00'), original)
  assert.throws(() => research.macroAsOf(reports, '2025-02-29T14:30:00Z', utc('14:32:00')), /UTC timestamps/)
})

test('the packaged SDK reports depth sweep cutoffs and exact fixed-point execution', async () => {
  const depth = new URL('../../../crates/core/tests/fixtures/synthetic-depth.csv', import.meta.url)
  const [reports, research] = await Promise.all([readFile(depth, 'utf8'), createResearchEngine(wasm)])
  const sweep = known => research.recordedDepthSweep('NASDAQ:NVDA', reports, known, 'buy', '5', '100.25')
  const partial = sweep('2025-06-02T14:00:03Z')
  assert.equal(partial.received.sequence, 9007199254740994n)
  assert.equal(partial.execution.filledTicks, 3250000n)
  assert.equal(partial.execution.notionalUnits, 325812500000000n)
  assert.equal(sweep('2025-06-02T14:00:05Z').execution, null)
  assert.deepEqual(sweep('2025-06-02T14:00:03Z'), partial)
})

test('the packaged SDK reports causal markout half ticks and exact matching quote evidence', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-trade-markout' + name + '.csv', import.meta.url), 'utf8')
  const [trades, depth, engine] = await Promise.all([fixture('s'), fixture('-depth'), createResearchEngine(wasm)])
  const run = known => engine.recordedTradeMarkouts('NASDAQ:NVDA', trades, depth, {
    from: '2025-06-02T13:59:57Z', through: '2025-06-02T14:00:15Z', known: '2025-06-02T14:00:' + known + 'Z',
    maxQuoteAgeSeconds: 4, horizonSeconds: 2,
  })
  assert.deepEqual(run('02').slice(1).map(row => row.status), ['pending', 'pending'])
  const beforeReplacement = run('04')
  assert.equal(beforeReplacement[2].markoutHalfTicks, 1n)
  const afterReplacement = run('06')
  assert.deepEqual(afterReplacement[2], beforeReplacement[2])
  assert.equal(afterReplacement[3].markoutHalfTicks, 0n)
  assert.equal(afterReplacement[5].trade.sequence, 9007199254740998n)
  assert.equal(afterReplacement[5].markoutHalfTicks, -3_000_001n)
  assert.equal(afterReplacement[5].horizonQuote.ask.priceTicks, 102_000_001n)
  assert.deepEqual(run('04'), beforeReplacement)
})

test('the packaged SDK keeps declared and inferred trade sides with their earlier quote evidence', async () => {
  const fixture = name => new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url)
  const [trades, depth, research] = await Promise.all([
    readFile(fixture('trade-classification'), 'utf8'), readFile(fixture('depth'), 'utf8'), createResearchEngine(wasm),
  ])
  const query = { from: '2025-06-02T14:00:00Z', through: '2025-06-02T14:00:13Z',
    known: '2025-06-02T14:00:07Z', maxQuoteAgeSeconds: 10 }
  const known = research.classifyRecordedTrades('NASDAQ:NVDA', trades, depth, query)
  const later = research.classifyRecordedTrades('NASDAQ:NVDA', trades, depth, { ...query, known: query.through })
  assert.deepEqual(known, later.slice(0, 7))
  assert.equal(known[2].quote.stamp.sequence, 9007199254740993n)
  assert.equal(known[6].basis, 'reported')
  assert.equal(later[7].side, 'buy')
  assert.equal(later[7].quote.stamp.sequence, 9007199254740994n)
})

test('the packaged SDK distinguishes paper fills, a gap and recovered depth', async () => {
  const fixture = name => new URL('../../../crates/core/tests/fixtures/synthetic-paper-depth-' + name + '.csv', import.meta.url)
  const [controls, depth, research] = await Promise.all([
    readFile(fixture('controls'), 'utf8'), readFile(fixture('liquidity'), 'utf8'), createResearchEngine(wasm),
  ])
  const config = { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' }
  const time = sec => '2025-06-02T14:00:0' + sec + 'Z'
  const query = sec => research.paperDepthReplay('NASDAQ:NVDA', controls, depth, time(sec), config)
  assert.equal(research.paperDepthIndex('NASDAQ:NVDA', controls, depth).length, 9)
  assert.equal(query(4).ledger.positions[0].shares, 4n)
  assert.equal(query(6).depthStatus.kind, 'sequence-gap')
  assert.equal(query(7).ledger.cash, 697500000n)
  assert.equal(query(9).ledger.halted, true)
})

test('function libraries stay scoped to each evaluation and engine', async () => {
  const [first, second] = await Promise.all([
    createResearchEngine(wasm), createResearchEngine(wasm.buffer.slice(wasm.byteOffset, wasm.byteOffset + wasm.byteLength)),
  ])
  const bars = first.parseBars(csv)
  const functionWith = body => [{ name: 'adjust', parameters: ['price'], body }]
  assert.deepEqual(first.evaluateFormula('adjust(close)', bars.slice(0, 2), functionWith('price + 1')).values,
    [11000000n, 13000000n])
  assert.deepEqual(second.evaluateFormula('adjust(close)', bars.slice(0, 2), functionWith('price - 1')).values,
    [9000000n, 11000000n])
  assert.throws(() => first.evaluateFormula('adjust(close)', bars), /Unknown formula field or function/)
  assert.throws(() => second.evaluateFormula('adjust(close)', bars, functionWith('price + high')), /explicit parameter/)
})

test('the TypeScript SDK preserves target and baseline withdrawal times at independent cutoffs', async () => {
  const read = name => readFile(new URL(`../../../crates/core/tests/fixtures/synthetic-${name}.csv`, import.meta.url), 'utf8');
  const [membership, prices] = await Promise.all(['universe', 'universe-close-withdrawals'].map(read));
  const engine = await createResearchEngine(wasm);
  const utc = time => '2025-06-02T' + time + 'Z';
  const report = (time, effective = '14:10:00') =>
    engine.universeScreenReport(membership, prices, utc('14:00:00'), utc(effective), utc(time));
  const beta = snapshot => snapshot.rows.find(row => row.listingId === 'BETA-001');
  const original = report('14:12:00');
  assert.equal(beta(original).rank, 1);
  assert.equal(beta(report('14:11:59')).currentWithdrawnAt, undefined);
  const withdrawal = report('14:17:00');
  assert.equal(withdrawal.breadth.missing, 1);
  assert.deepEqual([beta(withdrawal).rank, beta(withdrawal).current, beta(withdrawal).currentWithdrawnAt],
    [null, null, Date.parse(utc('14:17:00')) / 1000]);
  assert.equal(beta(report('14:18:00')).returnUnits, 140000n);
  assert.equal(beta(report('14:19:00')).baselineWithdrawnAt, Date.parse(utc('14:19:00')) / 1000);
  assert.deepEqual(report('14:25:00', '14:20:00').rows.map(row => row.listingId), ['BETA-001']);
  assert.deepEqual(report('14:12:00'), original);
});

test('rank comparisons carry withdrawals independently and preserve a later replacement', async () => {
  const read = name => readFile(new URL(`../../../crates/core/tests/fixtures/synthetic-${name}.csv`, import.meta.url), 'utf8');
  const [membership, prices] = await Promise.all(['universe', 'universe-close-withdrawals'].map(read));
  const engine = await createResearchEngine(wasm);
  const utc = time => '2025-06-02T' + time + 'Z';
  const instant = time => Date.parse(utc(time)) / 1000;
  const cutoff = (known, effective = '14:10:00') => ({ effective: utc(effective), known: utc(known) });
  const run = (left, right) => engine.compareUniverseRanks(membership, prices, utc('14:00:00'), left, right)
    .find(row => row.listingId === 'BETA-001');
  const withdrawn = cutoff('14:17:00');
  const restored = cutoff('14:18:00');
  const baseline = cutoff('14:19:00');
  const both = run(withdrawn, baseline);
  assert.deepEqual([both.before.currentWithdrawnAt, both.after.baselineWithdrawnAt, both.rankMove],
    [instant('14:17:00'), instant('14:19:00'), null]);
  assert.deepEqual(run(baseline, withdrawn).before, both.after);
  assert.equal(run(withdrawn, restored).after.returnUnits, 140000n);
  assert.equal(run(withdrawn, restored).after.currentWithdrawnAt, undefined);
  assert.equal(run(withdrawn, cutoff('14:45:00', '14:45:00')).after.membership.state, 'delisted');
  assert.deepEqual(run(withdrawn, baseline), both);
});

test('the TypeScript SDK screens effective members at an independent known cutoff', async () => {
  const fixture = name => new URL('../../../crates/core/tests/fixtures/synthetic-universe' + name, import.meta.url)
  const [membership, prices, research] = await Promise.all([
    readFile(fixture('.csv'), 'utf8'), readFile(fixture('-prices.csv'), 'utf8'), createResearchEngine(wasm),
  ])
  const utc = time => '2025-06-02T' + time + 'Z'
  const query = (effective, known) => research.universeScreen(membership, prices, utc('14:00:00'), utc(effective), utc(known))
  const ranks = rows => rows.map(row => [row.listingId, row.rank, row.returnUnits])
  assert.deepEqual(ranks(query('14:05:00', '14:05:00')), [['ALFA-001', 1, 10_000n]])
  const pending = query('14:10:00', '14:10:00')
  assert.deepEqual(ranks(pending), [['ALFA-001', 1, 20_000n], ['BETA-001', null, null]])
  assert.equal(pending[1].current, null)
  assert.deepEqual(ranks(query('14:10:00', '14:12:00')), [['BETA-001', 1, 120_000n], ['ALFA-001', 2, 20_000n]])
  assert.deepEqual(ranks(query('14:10:00', '14:16:00')), [['ALFA-001', 1, 20_000n], ['BETA-001', 2, 10_000n]])
  assert.deepEqual(ranks(query('14:20:00', '14:25:00')), [['BETA-001', 1, 80_000n]])
  assert.deepEqual(query('14:35:00', '14:35:00'), [])
  assert.equal(query('14:45:00', '14:45:00')[0].baseline, null)
  assert.deepEqual(query('14:10:00', '14:10:00'), pending)
  const extreme = [
    'universe,listing_id,price_at,observed_at,close',
    'DEMO-BASKET,ALFA-001,2025-06-02T14:00:00Z,2025-06-02T14:00:00Z,0.000001',
    'DEMO-BASKET,ALFA-001,2025-06-02T14:05:00Z,2025-06-02T14:05:00Z,2000000000',
  ].join('\n')
  const [large] = research.universeScreen(membership, extreme, utc('14:00:00'), utc('14:05:00'), utc('14:05:00'))
  assert.equal(large.returnUnits, (2_000_000_000_000_000n - 1n) * 1_000_000n)
})

test('the public SDK preserves both rank snapshots and the revised observation evidence', async () => {
  const fixture = name => new URL('../../../crates/core/tests/fixtures/synthetic-universe' + name, import.meta.url)
  const [membership, prices, research] = await Promise.all([
    readFile(fixture('.csv'), 'utf8'), readFile(fixture('-prices.csv'), 'utf8'), createResearchEngine(wasm),
  ])
  const utc = time => '2025-06-02T' + time + 'Z'
  const effective = utc('14:10:00')
  const rows = research.compareUniverseRanks(membership, prices, utc('14:00:00'),
    { effective, known: utc('14:12:00') }, { effective, known: utc('14:16:00') })
  assert.deepEqual(rows.map(row => [row.listingId, row.before.rank, row.after.rank, row.rankMove]), [
    ['ALFA-001', 2, 1, 1], ['BETA-001', 1, 2, -1],
  ])
  assert.equal(rows[1].before.membership.changeId, 'BETA-JOIN')
  assert.deepEqual(rows[1].after.current, { ticks: 50500000n, observedAt: Date.parse(utc('14:16:00')) / 1000 })
})

test('the public TypeScript SDK reads quarterly evidence from its packaged engine', async () => {
  const fixture = name => new URL('../../../crates/core/tests/fixtures/synthetic-financial-' + name + '.csv', import.meta.url)
  const [filings, caps, research] = await Promise.all([
    readFile(fixture('periods'), 'utf8'), readFile(fixture('market-caps'), 'utf8'), createResearchEngine(wasm),
  ])
  assert.equal(research.financialIndex(filings, caps)[0].id, 'DEMO-ALFA')
  const result = research.financialSnapshot(filings, caps, 'DEMO-ALFA', '2025-04-03T14:00:00Z', '2025-04-03T14:22:00Z')
  assert.equal(result.quarters[3].sourceId, 'ALFA-Q4-A1')
  assert.equal(result.trailing.revenue, 8000000000000010n)
  assert.equal(result.trailing.commonNetIncome, null)
  assert.deepEqual(result.quarterlyValuation.priceSales, { kind: 'value', units: 1500000n })
})


test('the TypeScript SDK preserves point-in-time option quotes, analytics and dividend revisions', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-option-' + name + '.csv', import.meta.url), 'utf8')
  const [underlying, quotes, cash, research] = await Promise.all([
    fixture('underlying'), fixture('exercise-quotes'), fixture('cash-dividends'), createResearchEngine(wasm),
  ])
  const iso = time => '2025-04-03T' + time + 'Z'
  const at = iso('14:00:00')
  const contract = 'APR-AM-C90'
  const source = research.optionIndex(underlying, quotes)
  assert.equal(source.instrument, 'DEMO:OPT')
  assert.equal(source.currency, 'USD')
  const before = research.optionSnapshot(underlying, quotes, at, at, 300)
  assert.equal(before.underlying.spot, 100_000_000n)
  assert.ok(!before.options.some(row => row.id === contract))
  const call = before.options.find(row => row.id === 'APR-C100')
  assert.equal(call.bid, 8_807_321n)
  assert.equal(call.result.volatility.toFixed(4), '0.2000')
  const visible = research.optionSnapshot(underlying, quotes, at, iso('14:02:00'), 300)
  assert.equal(visible.options.find(row => row.id === contract).result, 'american-volatility-required')
  assert.equal(research.americanOptionPrice(underlying, quotes, contract, at, iso('14:02:00'), 300, .25, 128).toFixed(6), '16.247756')
  assert.equal(research.americanOptionImplied(underlying, quotes, contract, at, iso('14:03:00'), 300, 128).price.toFixed(6), '16.234568')
  const price = known => research.americanOptionCashPrice(underlying, quotes, cash, contract, at, iso(known), 300, .25, 128)
  const implied = known => research.americanOptionCashImplied(underlying, quotes, cash, contract, at, iso(known), 300, 128)
  assert.equal(price('14:04:00').price.toFixed(6), '14.437394')
  const initial = implied('14:04:00')
  const revised = implied('14:06:00')
  const cancelled = implied('14:07:00')
  assert.deepEqual(revised.dividends.map(row => [row.id, row.amountPerShare]), [
    ['EXTRA', 1_000_000n], ['MAIN', 9_000_000n],
  ])
  assert.deepEqual(cancelled.dividends.map(row => row.id), ['MAIN'])
  assert.equal(revised.price.toFixed(6), '16.234568')
  assert.equal((revised.volatility * 100).toFixed(2), '32.53')
  assert.deepEqual(implied('14:04:00'), initial)
})

test('universe total-return ranks expose exact ticks and visible action evidence', async () => {
  const [membership, prices, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all(
    ['universe', ...['prices', 'calendar', 'splits', 'dividends'].map(kind => 'universe-total-return-' + kind)]
      .map(name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')),
  )
  const engine = await createResearchEngine(wasm)
  const utc = time => '2025-06-02T' + time + 'Z'
  const query = { calendarCsv, currency: 'USD', baselineAt: utc('14:00:00'),
    effectiveAt: utc('14:10:00'), knownAt: utc('14:12:00') }
  const priceOnly = engine.universeTotalReturnScreen(membership, prices, query)
  assert.deepEqual(priceOnly.map(row => [row.listingId, row.window.percentTicks]), [
    ['ALFA-001', 2000000n], ['BETA-001', -44000000n],
  ])
  const [adjusted] = engine.universeTotalReturnScreen(membership, prices, { ...query, splitsCsv, dividendsCsv })
  assert.equal(adjusted.listingId, 'BETA-001')
  assert.equal(adjusted.baseline.ticks, 50000000n)
  assert.equal(adjusted.current.ticks, 28000000n)
  assert.equal(adjusted.current.observedAt, Date.parse(query.knownAt) / 1000)
  assert.equal(adjusted.window.percentTicks, 13000000n)
  const [revised] = engine.universeTotalReturnScreen(membership, prices, {
    ...query, splitsCsv, dividendsCsv, knownAt: utc('14:18:00'),
  })
  assert.equal(revised.window.dividendReportAt, Date.parse(utc('14:18:00')) / 1000)
  assert.equal(revised.window.percentTicks, 4000000n)
})

test('the installed API exposes gross sector weights, full member evidence and cutoff replay', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, sectors, prices, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all(
    ['universe', 'universe-sectors', ...['prices', 'calendar', 'splits', 'dividends'].map(kind => 'universe-total-return-' + kind)].map(fixture),
  )
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T' + time + 'Z'
  const query = { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv,
    baselineAt: at('14:00:00'), effectiveAt: at('14:10:00'), knownAt: at('14:12:00') }
  const original = engine.sectorTotalReturnHeatmap(membership, prices, sectors, query)
  assert.deepEqual(original.groups.map(group => [group.sector, group.weightedReturn, group.contribution]), [
    ['Technology', 2000000n, 1200000n], ['Financials', 13000000n, 5200000n],
  ])
  const [beta] = original.groups[1].listings
  assert.equal(beta.weight, 400000)
  assert.equal(beta.ranking.window.indexTicks, 113000000000000n)
  assert.equal(beta.observedAt, Date.parse(at('14:09:00')) / 1000)
  const foreign = engine.sectorTotalReturnHeatmap(membership, prices, sectors, {
    ...query, dividendsCsv: dividendsCsv.replaceAll('USD', 'EUR'),
  })
  assert.equal(foreign.groups[1].listings[0].ranking.status, 'currency-mismatch')
  assert.equal(foreign.groups[1].contribution, null)
  assert.equal(foreign.breadth.missing, 1)
  assert.deepEqual(engine.sectorTotalReturnHeatmap(membership, prices, sectors, query), original)
})

test('net sector heatmaps preserve exact contribution and independent gap evidence', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, sectors, prices, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all([
    'universe', 'universe-sectors', ...['prices', 'calendar', 'splits'].map(kind => 'universe-total-return-' + kind),
    'universe-net-total-return-dividends',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T' + time + 'Z'
  const settings = (known, effective) => ({ currency: 'USD', calendarCsv, splitsCsv, dividendsCsv,
    baselineAt: at('14:00:00'), effectiveAt: at(effective), knownAt: at(known) })
  const net = (known, effective = '14:10:00') => engine.sectorNetTotalReturnHeatmap(
    membership, prices, sectors, settings(known, effective))
  const unknown = net('14:12:00')
  const pending = unknown.groups[1].listings[0]
  assert.deepEqual([unknown.knownWeight, unknown.coveredWeight, unknown.contribution], [1000000, 600000, 1200000n])
  assert.equal(pending.ranking.status, 'missing-withholding')
  assert.equal(pending.ranking.missingWithholdingAt, Date.parse(at('14:10:00')) / 1000)
  assert.equal(pending.ranking.missingCloseAt, null)
  assert.equal(pending.contribution, null)
  assert.equal(net('14:11:59').groups[1].listings[0].ranking.status, 'missing-target')
  assert.equal(net('14:13:00').contribution, 6240000n)
  assert.equal(net('14:16:00').groups[0].weightedReturn, 2000000n)
  const revised = net('14:18:00')
  const group = revised.groups[0]
  assert.deepEqual([group.sector, group.weightedReturn, group.contribution], ['Technology', 1840000n, 1840000n])
  const ranks = engine.universeNetTotalReturnScreen(membership, prices, settings('14:18:00', '14:10:00'))
  assert.deepEqual(group.listings.map(tile => tile.ranking), ranks)
  assert.equal(group.listings[1].contribution, 640000n)
  assert.equal(net('14:21:00').coveredWeight, 600000)
  assert.equal(net('14:25:00', '14:20:00').knownWeight, 400000)
  assert.equal(net('14:34:59', '14:30:00').groups[0].listings[0].ranking.status, 'missing-interior')
  assert.deepEqual(net('14:35:00', '14:30:00').groups, [])
  assert.deepEqual(net('14:12:00'), unknown)
})

test('net sector comparisons reproduce both independent heatmaps and reverse without borrowing evidence', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, sectors, prices, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all([
    'universe', 'universe-sectors', ...['prices', 'calendar', 'splits'].map(kind => 'universe-total-return-' + kind),
    'universe-net-total-return-dividends',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const utc = time => '2025-06-02T' + time + 'Z'
  const query = { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, baselineAt: utc('14:00:00') }
  const cutoff = (effective, known) => ({ effective: utc(effective), known: utc(known) })
  const first = cutoff('14:10:00', '14:12:00')
  const revised = cutoff('14:10:00', '14:18:00')
  const compare = (before, after) => engine.compareSectorNetTotalReturnHeatmaps(membership, prices, sectors, query, before, after)
  const standalone = ({ effective, known }) => engine.sectorNetTotalReturnHeatmap(
    membership, prices, sectors, { ...query, effectiveAt: effective, knownAt: known })
  const report = compare(first, revised)
  assert.deepEqual(report, { before: standalone(first), after: standalone(revised) })
  assert.deepEqual(compare(revised, first), { before: report.after, after: report.before })
  assert.equal(report.before.groups[1].listings[0].ranking.status, 'missing-withholding')
  assert.equal(report.before.groups[1].listings[0].ranking.missingWithholdingAt, Date.parse(first.effective) / 1000)
  assert.equal(report.after.groups[0].weightedReturn, 1840000n)
  assert.equal(report.after.groups[0].listings[1].ranking.rank, 2)
  const gap = compare(cutoff('14:30:00', '14:34:59'), cutoff('14:30:00', '14:35:00'))
  assert.equal(gap.before.groups[0].listings[0].ranking.status, 'missing-interior')
  assert.deepEqual(gap.after.groups, [])
  assert.deepEqual(compare(first, revised), report)
})

test('gross sector comparisons preserve both ranked snapshots and reverse without new knowledge', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, sectors, prices, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all(
    ['universe', 'universe-sectors', ...['prices', 'calendar', 'splits', 'dividends'].map(kind => 'universe-total-return-' + kind)].map(fixture),
  )
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T' + time + 'Z'
  const basis = { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, baselineAt: at('14:00:00') }
  const cutoff = (effective, known) => ({ effective: at(effective), known: at(known) })
  const original = cutoff('14:10:00', '14:12:00')
  const revised = cutoff('14:10:00', '14:18:00')
  const compare = (before, after) => engine.compareSectorTotalReturnHeatmaps(membership, prices, sectors, basis, before, after)
  const { before, after } = compare(original, revised)
  const current = ({ effective, known }) => engine.sectorTotalReturnHeatmap(membership, prices, sectors,
    { ...basis, effectiveAt: effective, knownAt: known })
  assert.deepEqual({ before, after }, { before: current(original), after: current(revised) })
  assert.deepEqual(compare(revised, original), { before: after, after: before })
  assert.equal(before.contribution, 6400000n)
  assert.equal(after.contribution, 2800000n)
  assert.equal(after.groups[0].listings[0].ranking.window.dividendReportAt, Date.parse(revised.known) / 1000)
  const removed = compare(cutoff('14:20:00', '14:24:59'), cutoff('14:20:00', '14:25:00'))
  assert.equal(removed.before.coveredWeight, 1000000)
  assert.equal(removed.after.coveredWeight, 400000)
  const reused = compare(cutoff('14:30:00', '14:34:59'), cutoff('14:45:00', '14:45:00'))
  assert.equal(reused.before.groups[0].listings[0].ranking.status, 'missing-interior')
  assert.equal(reused.after.groups[0].listings[0].ranking.listingId, 'BETA-002')
  assert.throws(() => compare(original, cutoff('14:10:01', '14:18:00')), /exact session close/)
})

test('linked ranks and both sector comparisons preserve the selected close withdrawal', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, sectors, calendarCsv] = await Promise.all(
    ['universe', 'universe-close-withdrawals', 'universe-sectors', 'universe-total-return-calendar'].map(fixture),
  )
  const engine = await createResearchEngine(wasm)
  const utc = time => '2025-06-02T' + time + 'Z'
  const second = time => Date.parse(utc(time)) / 1000
  const basis = { currency: 'USD', calendarCsv, baselineAt: utc('14:00:00') }
  const cutoff = time => ({ effective: utc('14:20:00'), known: utc(time) })
  const beta = rows => rows.find(row => row.listingId === 'BETA-001')
  const sectorBeta = snapshot => beta(snapshot.groups.flatMap(group => group.listings.map(listing => listing.ranking)))
  for (const [screen, compare] of [
    ['universeTotalReturnScreen', 'compareSectorTotalReturnHeatmaps'],
    ['universeNetTotalReturnScreen', 'compareSectorNetTotalReturnHeatmaps'],
  ]) {
    const run = time => beta(engine[screen](membership, prices, {
      ...basis, effectiveAt: cutoff(time).effective, knownAt: cutoff(time).known,
    }))
    const original = run('14:22:59')
    assert.equal(original.rank, 1)
    assert.equal(original.window.percentTicks, 5882353n)
    assert.equal(Object.hasOwn(original, 'missingCloseWithdrawnAt'), false)
    const withdrawn = run('14:23:00')
    assert.equal(withdrawn.status, 'missing-interior')
    assert.equal(withdrawn.missingCloseAt, second('14:10:00'))
    assert.equal(withdrawn.missingCloseWithdrawnAt, second('14:23:00'))
    const replacement = run('14:24:00')
    assert.equal(replacement.window.percentTicks, original.window.percentTicks)
    assert.equal(Object.hasOwn(replacement, 'missingCloseWithdrawnAt'), false)
    const report = engine[compare](membership, prices, sectors, basis, cutoff('14:23:00'), cutoff('14:24:00'))
    assert.deepEqual(sectorBeta(report.before), withdrawn)
    assert.deepEqual(sectorBeta(report.after), replacement)
    assert.deepEqual(run('14:22:59'), original)
  }
})

test('net universe SDK ranks only known withholding and replays zero, missing and revised amounts', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all(
    ['universe', 'universe-total-return-prices', 'universe-total-return-calendar', 'universe-total-return-splits',
      'universe-net-total-return-dividends'].map(fixture),
  )
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T' + time + 'Z'
  const query = (known, effective = '14:10:00') => ({ currency: 'USD', calendarCsv, splitsCsv, dividendsCsv,
    baselineAt: at('14:00:00'), effectiveAt: at(effective), knownAt: at(known) })
  const run = (known, effective) => engine.universeNetTotalReturnScreen(membership, prices, query(known, effective))
  const missing = run('14:12:00')
  assert.deepEqual(missing.map(row => [row.listingId, row.rank, row.status]), [
    ['ALFA-001', 1, 'complete'], ['BETA-001', null, 'missing-withholding'],
  ])
  assert.equal(missing[1].missingWithholdingAt, Date.parse(at('14:10:00')) / 1000)
  assert.equal(missing[1].missingCloseAt, null)
  assert.equal(run('14:13:00')[0].window.indexTicks, 112600000000000n)
  assert.equal(run('14:16:00')[1].rank, 1)
  const revised = run('14:18:00')[1]
  assert.equal(revised.window.percentTicks, 1600000n)
  assert.equal(revised.rank, 2)
  assert.equal(run('14:19:00')[1].window.percentTicks, 1000000n)
  assert.equal(run('14:21:00')[1].status, 'missing-withholding')
  assert.equal(run('14:25:00', '14:20:00').length, 1)
  assert.equal(run('14:34:59', '14:30:00')[0].status, 'missing-interior')
  assert.deepEqual(run('14:35:00', '14:30:00'), [])
  assert.deepEqual(run('14:12:00'), missing)
  assert.equal(engine.universeTotalReturnScreen(membership, prices, query('14:18:00'))[0].window.percentTicks, 4000000n)
})

test('linked universe rank comparisons preserve both snapshots, membership and exact signed movements', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, withdrawn, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all(
    ['universe', 'universe-total-return-prices', 'universe-close-withdrawals', 'universe-total-return-calendar',
      'universe-total-return-splits', 'universe-net-total-return-dividends'].map(fixture))
  const engine = await createResearchEngine(wasm)
  const utc = time => '2025-06-02T' + time + 'Z'
  const cutoff = (effective, known) => ({ effective: utc(effective), known: utc(known) })
  const basis = { calendarCsv, currency: 'USD', baselineAt: utc('14:00:00') }
  const before = cutoff('14:20:00', '14:22:59')
  const after = cutoff('14:20:00', '14:23:00')
  const gross = (left, right) => engine.compareUniverseTotalReturnRanks(membership, withdrawn, basis, left, right)
  const rows = gross(before, after)
  assert.deepEqual(rows.map(row => row.listingId), ['ALFA-001', 'BETA-001'])
  for (const [side, { effective, known }] of [['before', before], ['after', after]]) {
    const single = engine.universeTotalReturnScreen(membership, withdrawn, { ...basis, effectiveAt: effective, knownAt: known })
    assert.deepEqual(rows.map(row => row[side].ranking).sort((left, right) => left.listingId.localeCompare(right.listingId)),
      single.sort((left, right) => left.listingId.localeCompare(right.listingId)))
  }
  assert.equal(rows[1].after.ranking.missingCloseWithdrawnAt, Date.parse(after.known) / 1000)
  assert.equal(rows[1].returnChangeTicks, null)
  assert.deepEqual(gross(after, before)[1].before, rows[1].after)
  assert.deepEqual(gross(before, after), rows)
  const reused = gross(before, cutoff('14:45:00', '14:45:00'))
  assert.equal(reused[1].after.membership.state, 'delisted')
  assert.equal(reused[1].after.ranking, null)
  assert.equal(reused[2].after.ranking.status, 'missing-baseline')
  assert.equal(reused[2].before.membership, null)
  const empty = cutoff('14:30:00', '14:35:00')
  assert.deepEqual(gross(empty, empty), [])
  assert.throws(() => gross(before, cutoff('14:20:01', '14:23:00')), /exact session close/)

  const net = (left, right) => engine.compareUniverseNetTotalReturnRanks(membership, prices,
    { ...basis, splitsCsv, dividendsCsv }, cutoff('14:10:00', left), cutoff('14:10:00', right))
  assert.equal(net('14:12:00', '14:13:00')[1].before.ranking.status, 'missing-withholding')
  const change = net('14:13:00', '14:18:00')[1]
  assert.equal(change.returnChangeTicks, -11000000n)
  assert.equal(change.rankMove, -1)
  const reverse = net('14:18:00', '14:13:00')[1]
  assert.equal(reverse.returnChangeTicks, 11000000n)
  assert.equal(reverse.rankMove, 1)
  assert.deepEqual(reverse.before, change.after)
})

test('universe valuation SDK preserves exact caps, restated filings, and late issuer links', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, links, filings, caps] = await Promise.all(
    ['universe', 'universe-valuation-links', 'universe-valuation-filings', 'universe-valuation-market-caps'].map(fixture))
  const engine = await createResearchEngine(wasm)
  const utc = time => '2025-06-02T' + time + 'Z'
  const screen = (effective, known, metric = 'price-earnings', basis = 'annual') => engine.universeValuationScreen(
    membership, links, filings, caps, { effectiveAt: utc(effective), knownAt: utc(known), metric, basis })
  const unavailable = screen('14:10:00', '14:11:59')
  assert.equal(unavailable.rows[1].status, 'missing-cap')
  assert.equal(unavailable.rows[1].issuerLink.observedAt, Date.parse(utc('14:11:00')) / 1000)
  assert.equal(screen('14:10:00', '14:12:00').rows[0].listingId, 'BETA-001')
  const tie = screen('14:20:00', '14:23:00')
  assert.deepEqual(tie.rows.map(r => [r.listingId, r.rank, r.multipleTicks]), [
    ['ALFA-001', 1, 15000000n], ['BETA-001', 1, 15000000n],
  ])
  assert.equal(tie.rows[0].filings[0].sourceId, 'ALFA-RESTATED')
  assert.equal(tie.rows[1].marketCap.sourceId, 'BETA-CAP-20-R1')
  assert.equal(screen('14:25:00', '14:25:00').rows[0].issuerLink.issuerId, null)
  const ttm = screen('14:10:00', '14:15:00', 'price-sales', 'trailing')
  assert.deepEqual(ttm.rows[0].filings.map(f => f.sourceId), ['ALFA-Q1', 'ALFA-Q2', 'ALFA-Q3', 'ALFA-Q4'])
  assert.equal(ttm.rows[0].denominatorTicks, 6000000000000000n)
  assert.equal(ttm.rows[0].multipleTicks, 2000000n)
  assert.equal(screen('14:45:00', '14:46:00').rows[0].status, 'nonpositive-denominator')
  assert.deepEqual(screen('14:10:00', '14:11:59'), unavailable)
})

test('sector valuation SDK preserves reclassifications, coverage and exact peer ranks', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, links, filings, caps, sectors] = await Promise.all(
    ['universe', 'universe-valuation-links', 'universe-valuation-filings', 'universe-valuation-market-caps', 'universe-sectors'].map(fixture))
  const engine = await createResearchEngine(wasm)
  const utc = time => '2025-06-02T' + time + 'Z'
  const screen = (effective, known, metric = 'price-earnings', basis = 'annual') => engine.sectorValuationScreen(
    membership, links, filings, caps, sectors, { effectiveAt: utc(effective), knownAt: utc(known), metric, basis })
  const missing = screen('14:10:00', '14:11:59')
  assert.deepEqual(missing.groups.map(row => [row.sector, row.coveredCount, row.medianTicks]), [
    ['Financials', 0, null], ['Technology', 1, 10000000n],
  ])
  const moved = screen('14:10:00', '14:16:00')
  assert.equal(moved.groups[0].medianTicks, 9500000n)
  assert.deepEqual(moved.groups[0].listings.map(row => [row.ranking.listingId, row.sectorRank, row.ranking.rank]), [
    ['BETA-001', 1, 1], ['ALFA-001', 2, 2],
  ])
  assert.equal(moved.groups[0].listings[0].classificationObservedAt, Date.parse(utc('14:16:00')) / 1000)
  assert.equal(screen('14:20:00', '14:23:00').groups[0].medianTicks, 15000000n)
  assert.equal(screen('14:20:00', '14:25:00').memberCount, 1)
  assert.deepEqual(screen('14:30:00', '14:35:00').groups, [])
  assert.deepEqual(screen('14:10:00', '14:11:59'), missing)
  const ttm = screen('14:10:00', '14:16:00', 'price-sales', 'trailing')
  assert.equal(ttm.groups[0].medianTicks, 2000000n)
  assert.equal(ttm.groups[0].listings[1].ranking.status, 'insufficient-quarters')
})

test('valuation paper replay reconciles later fills without revising historical choices', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, issuerLinks, filings, caps, dividends] = await Promise.all([
    'listing-risk-membership', 'listing-risk-prices', 'cross-section-valuation-liquidity',
    'cross-section-valuation-links', 'cross-section-valuation-filings', 'cross-section-valuation-market-caps',
    'cross-section-dividends',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const utc = (minute, seconds = '00') => '2025-06-02T14:0' + minute + ':' + seconds + 'Z'
  const run = (known, through = utc(4), actions) => engine.crossSectionValuationReplay(
    membership, prices, liquidity, utc(1), through, known, {
      paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
      decisionSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
    }, { issuerLinks, filings, caps, metric: 'price-earnings', basis: 'annual' }, actions,
  )
  const early = run(utc(1))
  assert.deepEqual(early.receipts.map(row => row.kind), ['submit'])
  assert.equal(early.valuationSelections[0].capId, 'A-CAP1')
  assert.equal(early.valuationSelections[0].multipleTicks, 10_000_000n)
  const filled = run(utc(3, '01'))
  assert.deepEqual(filled.receipts.filter(row => row.kind === 'fill').map(row => row.sourceId), ['Q-2', 'Q-4', 'Q-6'])
  assert.deepEqual([filled.cash, filled.fees, filled.turnover, filled.equity], [669_300_000n, 2_700_000n, 1_208_000_000n, null])
  assert.equal(filled.positions[0].listingId, 'B')

  const late = run(utc(7))
  assert.deepEqual(late.decisions.map(row => row.selected), [['A'], ['B'], ['B'], ['A']])
  assert.deepEqual(late.decisions.map(row => row.missing), [1, 1, 0, 1])
  assert.deepEqual(late.valuationSelections.slice(0, 1), early.valuationSelections)
  assert.deepEqual(late.valuationSelections.at(-1).filings, [{
    id: 'A-FY24-REVISED', publishedAt: Date.parse(utc(1, '30')) / 1000, observedAt: Date.parse(utc(3)) / 1000,
  }])
  assert.equal(late.equity, 993_300_000n)
  assert.deepEqual(run(utc(1)), early)
  const corporate = run(utc(5), utc(5), { accountCurrency: 'USD', dividends, delistings: '' })
  assert.deepEqual(corporate.decisions.slice(0, 4), late.decisions)
  assert.equal(corporate.dividendPostings.length, 0)
  const walk = (known, marketCaps = caps) => engine.crossSectionValuationWalk(
    membership, prices, liquidity, utc(1), utc(4), known, {
      paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
      decisionSeconds: '60', targetShares: '4', limitBuffer: '1000', participation: '10000',
    }, { issuerLinks, filings, caps: marketCaps }, {
      trainingDecisions: '2', testDecisions: '2',
      candidates: 'price-sales:annual:1,price-earnings:trailing:1,price-earnings:annual:1',
    },
  )
  assert.deepEqual(walk(utc(3, '59')), [])
  const [fold] = walk(utc(4))
  assert.equal(fold.trainingScores[0].metric, 'price-earnings')
  assert.equal(fold.trainingScores[0].equity, 999_100_000n)
  assert.equal(fold.trainingScores.at(-1).ranked, 0)
  assert.equal(fold.testScore.metric, 'price-earnings')
  assert.equal(fold.testScore.equity, 995_100_000n)
  assert.deepEqual(walk(utc(7)), [fold])
  const [changed] = walk(utc(7), caps.split('\n').filter(row => !row.includes('B-CAP3')).join('\n'))
  assert.deepEqual(changed.trainingScores, fold.trainingScores)
  assert.equal(changed.testScore.metric, fold.testScore.metric)
  assert.notEqual(changed.testScore.equity, fold.testScore.equity)

})

test('total-return ranking history freezes membership and price knowledge within each session', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, calendarCsv, splitsCsv, dividendsCsv] = await Promise.all([
    'universe', 'universe-total-return-prices', 'universe-total-return-calendar',
    'universe-total-return-splits', 'universe-net-total-return-dividends',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const utc = minute => '2025-06-02T14:' + minute + ':00Z'
  const settings = { calendarCsv, splitsCsv, dividendsCsv, currency: 'USD', topListings: 2, throughAt: utc('25') }
  const run = (known, from = '05', lookbackSessions = 1, net = false) => engine.universeTotalReturnHistory(membership, prices, {
    ...settings, knownAt: utc(known), fromAt: utc(from), lookbackSessions, net,
  })
  const prefix = run('10')
  assert.deepEqual(prefix.map(row => [row.ranked, row.unranked]), [[1, 0], [1, 1]])
  const later = run('30')
  assert.deepEqual(later.slice(0, 2), prefix)
  assert.deepEqual(later.slice(2).map(row => [row.ranked, row.unranked]), [[2, 0], [0, 1]])
  const gross = run('25', '10', 2)[1].selected.find(row => row.listingId === 'BETA-001')
  const net = run('25', '10', 2, true)[1].selected.find(row => row.listingId === 'BETA-001')
  assert.equal(net.window.percentTicks, -1_818_182n)
  assert.ok(gross.window.percentTicks > net.window.percentTicks)
  assert.equal(net.window.splitCount, 1)
  assert.equal(net.window.dividendReportAt, Date.parse(utc('19')) / 1000)
  const onTimePrices = prices.replace('14:10:00Z,2025-06-02T14:12:00Z,28', '14:10:00Z,2025-06-02T14:10:00Z,28')
  const decision = net => engine.universeTotalReturnHistory(membership, onTimePrices, {
    ...settings, fromAt: utc('10'), knownAt: utc('30'), lookbackSessions: 2, net,
  })[0]
  assert.equal(decision(false).ranked, 2)
  assert.equal(decision(true).unranked, 1)
})

test('public offline paper replay accounts for split fractions and observed cash-in-lieu', async () => {
  const url = new URL('../../../crates/core/tests/fixtures/synthetic-paper-split-events.csv', import.meta.url)
  const csv = await readFile(url, 'utf8')
  const engine = await createResearchEngine(wasm)
  const at = minute => '2025-04-03T14:' + minute + ':00Z'
  const config = { startingCash: '1000', positionLimit: '10', exposureLimit: '1200', feePerShare: '0.1', feePerOrder: '2' }
  assert.equal(engine.paperIndex(csv).at(-1), Date.parse(at('13')) / 1000)
  const run = minute => engine.paperReplay(csv, at(minute), config)
  assert.equal(run('03').splitPostings, undefined)
  const forward = run('04')
  assert.equal(forward.positions[0].shares, 10n)
  assert.equal(forward.positions[0].cost, 252_500_000n)
  assert.equal(forward.orders.find(row => row.id === 'OTHER').status, 'open')
  const pending = run('07')
  const reverse = pending.splitPostings.find(row => row.sourceId === 'AAA-2FOR3')
  assert.deepEqual([reverse.fractionNumerator, reverse.oldShares, reverse.fractionCost, reverse.settlement],
    [2, 3, 25_250_000n, null])
  const paid = run('08')
  assert.equal(paid.splitPostings.find(row => row.sourceId === 'AAA-2FOR3').settlement.cash, 29_500_000n)
  assert.deepEqual([paid.cash, paid.realized, paid.committed], [777_000_000n, 4_250_000n, 249_350_000n])
  assert.equal(run('09').receipts.at(-1).status, 'invalid-split-settlement')
  assert.equal(run('13').receipts.at(-1).status, 'split-after-execution')
  assert.deepEqual(run('07'), pending)
})

test('offline SDK schedules known split reports and keeps raw fills and split basis separate', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, splits] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-liquidity', 'cross-section-split-reports',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = (known, reports = splits) =>
    engine.crossSectionSplitReplay(membership, prices, liquidity, reports, at('01:00'), at('04:00'), at(known), config)
  const early = run('01:30')
  assert.equal(early.splitPostings, undefined)
  const forward = run('02:00')
  assert.deepEqual(forward.decisions[1].selected, ['A'])
  assert.deepEqual(forward.splitPostings.map(row => [row.listingId, row.newShares, row.oldShares, row.sharesAfter]), [['A', 2, 1, 6n]])
  assert.equal(forward.splitPostings[0].reportObservedAt, Date.parse(at('01:30')) / 1000)
  const later = run('04:00')
  assert.deepEqual(later.splitPostings.map(row => row.sourceId), ['A-SPLIT', 'A-REVERSE'])
  assert.equal(later.splitPostings[1].fractionNumerator, 1)
  assert.equal(later.equity, null)
  assert.equal(later.cash, 762_500_000n)
  assert.deepEqual(later.receipts.filter(row => row.kind === 'fill').map(row => [row.price, row.shares]), [[120_000_000n, 3n], [62_000_000n, 2n]])
  assert.deepEqual(run('01:30'), early)
  const late = splits + 'A,DEMO:ALFA,A-SPLIT,2025-06-02T14:00:00Z,2025-06-02T14:02:00Z,2025-06-02T14:04:20Z,cancel,,\n'
  assert.deepEqual(run('04:00', late), later)
  const cancelled = run('04:20', late)
  assert.equal(cancelled.positions.length, 0)
  assert.equal(cancelled.splitPostings[0].sourceId, 'A-REVERSE')
  assert.equal(cancelled.splitPostings[0].sharesBefore, 1n)
})

test('total-return paper replay keeps calendar signals, raw quotes, and observed distributions distinct', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, splitsCsv, calendarCsv, dividendsCsv] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-liquidity',
    'cross-section-return-splits', 'cross-section-return-calendar', 'cross-section-return-dividends',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = (known, net, splits = splitsCsv) =>
    engine.crossSectionTotalReturnReplay(membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
      { currency: 'USD', calendarCsv, splitsCsv: splits, dividendsCsv, net, lookbackSessions: 1 })
  const pending = run('03:00', true)
  assert.equal(pending.unresolvedDividends, 1)
  assert.equal(pending.cash, 762_500_000n)
  assert.equal(pending.dividendPostings.length, 0)
  const paid = run('03:15', true)
  assert.equal(paid.unresolvedDividends, undefined)
  assert.deepEqual(paid.dividendPostings.map(row => [row.shares, row.cashDelta, row.grossDelta, row.withholdingDelta]),
    [[4n, 1_000_000n, 8_000_000n, 7_000_000n]])
  const net = run('04:00', true)
  const gross = run('04:00', false)
  assert.deepEqual(net.decisions.map(row => row.selected), [['A'], ['A'], ['A']])
  assert.deepEqual(gross.decisions.map(row => row.selected), [['A'], ['A'], ['B']])
  assert.equal(net.returnSelections.at(-1).baselineAt, Date.parse(at('02:00')) / 1000)
  assert.equal(net.cash, gross.cash)
  assert.equal(net.equity, null)
  assert.deepEqual(net.receipts.filter(row => row.kind === 'fill').map(row => row.price), [120_000_000n, 62_000_000n])
  assert.deepEqual(run('03:00', true), pending)
  const ambiguous = splitsCsv.replaceAll('14:01:59Z,', '14:02:00Z,')
  assert.throws(() => run('04:00', false, ambiguous), /falls exactly at a scheduled decision close/)
})

test('strategy cash-in-lieu reconciles revised reports in both split-aware replay modes', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, splits, splitsCsv, calendarCsv, dividendsCsv, settlementsCsv, corrections] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-liquidity', 'cross-section-split-reports',
    'cross-section-return-splits', 'cross-section-return-calendar', 'cross-section-return-dividends', 'cross-section-split-settlements',
    'cross-section-return-split-corrections',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = (known, reports = splitsCsv) => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
    { currency: 'USD', calendarCsv, splitsCsv: reports, dividendsCsv, settlementsCsv, net: true, lookbackSessions: 1 },
  )
  const pending = run('04:04')
  assert.equal(pending.fractionMovements, undefined)
  assert.equal(pending.equity, null)
  const paid = run('04:05')
  assert.equal(paid.equity, 963_833_333n)
  assert.equal(paid.fractionMovements[0].payAt, Date.parse(at('04:00')) / 1000)
  assert.equal(paid.fractionMovements[0].reportObservedAt, Date.parse(at('04:05')) / 1000)
  const reopened = run('04:31')
  assert.equal(reopened.cash, pending.cash)
  assert.equal(reopened.equity, null)
  assert.equal(reopened.fractionMovements.at(-1).reportCurrency, 'EUR')
  assert.equal(reopened.fractionMovements.at(-1).cashAfter, null)
  const zero = run('04:40')
  assert.deepEqual(zero.fractionMovements.map(row => [row.reportId, row.cashDelta, row.cashAfter]), [
    ['CIL-PAY', 10_333_333n, 10_333_333n], ['CIL-REVISE', 4_666_667n, 15_000_000n],
    ['CIL-FOREIGN', -15_000_000n, null], ['CIL-ZERO', 0n, 0n],
  ])
  assert.deepEqual(run('04:05'), paid)
  const price = engine.crossSectionSplitReplay(membership, prices, liquidity, splits,
    at('01:00'), at('04:00'), at('04:05'), config, { currency: 'USD', csv: settlementsCsv })
  assert.equal(price.cash, 772_833_333n)
  assert.equal(price.fractionMovements[0].denominator, 3)
  const corrected = run('04:08', corrections)
  const posting = corrected.splitPostings.find(row => row.sourceId === 'A-REVERSE')
  assert.equal(posting.sharesAfter, 2n)
  assert.equal(posting.fractionNumerator, 2)
  assert.deepEqual(corrected.fractionMovements.map(row => [row.numerator, row.denominator, row.cashDelta]), [
    [1, 3, 10_333_333n], [1, 3, -10_333_333n], [2, 3, 20_666_667n],
  ])
  assert.equal(corrected.receipts.find(row => row.kind === 'correct-split').cashDelta, -10_333_333n)
  assert.equal(run('04:12', corrections).cash, pending.cash)
  assert.deepEqual(run('04:05', corrections), paid)
})

test('withdrawn split postings reverse cash and honor an independent rescheduled effective time', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, closes, liquidity, calendar, dividendsCsv, splitsCsv, settlementsCsv] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-liquidity',
    'cross-section-return-calendar', 'cross-section-return-dividends',
    'cross-section-return-split-withdrawals', 'cross-section-split-rescheduled-settlements',
  ].map(fixture))
  const prices = closes + 'RISK,A,2025-06-02T14:05:00Z,2025-06-02T14:05:00Z,190\nRISK,B,2025-06-02T14:05:00Z,2025-06-02T14:05:00Z,102\n'
  const calendarCsv = calendar + '2025-06-02,2025-06-02T14:04:30Z,2025-06-02T14:05:00Z,-240,regular\n'
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = (known, effective = '05:00') => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, at('01:00'), at(effective), at(known), config,
    { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, settlementsCsv, net: true, lookbackSessions: 1 },
  )
  const before = run('04:07')
  const withdrawn = run('04:08')
  assert.equal(withdrawn.reservedCash, 0n)
  assert.equal(withdrawn.positions[0].shares, 4n)
  assert.equal(withdrawn.positions[0].cost, 240_533_334n)
  assert.equal(withdrawn.receipts.at(-1).kind, 'withdraw-split')
  assert.equal(withdrawn.receipts.at(-1).cashDelta, -10_333_333n)
  assert.deepEqual(withdrawn.receipts.slice(0, -1), before.receipts)
  assert.equal(run('04:24').splitPostings.length, 1)
  const resumed = run('04:25')
  assert.equal(resumed.positions[0].shares, 1n)
  assert.equal(resumed.splitPostings[1].settlement, null)
  assert.equal(resumed.cash, 763_500_000n)
  assert.equal(run('04:30').cash, 778_500_000n)
  assert.equal(run('04:35').cash, 763_500_000n)
  const reinstated = run('04:40')
  assert.deepEqual(reinstated.fractionMovements.map(row => row.cashDelta), [
    10_333_333n, -10_333_333n, 15_000_000n, -15_000_000n, 15_000_000n,
  ])
  assert.equal(run('04:40', '04:00').equity, 1_523_500_000n)
  assert.deepEqual(run('04:07'), before)
})

test('split amendments revalue basis and booked dividends while retaining original fills', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, calendarCsv, dividendsCsv, splitsCsv] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-liquidity',
    'cross-section-return-calendar', 'cross-section-return-dividends', 'cross-section-return-split-fill-reconciliation',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = (known, splits = splitsCsv) => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
    { currency: 'USD', calendarCsv, splitsCsv: splits, dividendsCsv, net: true, lookbackSessions: 1 },
  )
  const before = run('03:29')
  const corrected = run('03:30')
  assert.equal(corrected.positions[0].shares, 7n)
  assert.equal(corrected.positions[0].cost, 280_622_223n)
  assert.equal(corrected.cash, 764_250_000n)
  assert.deepEqual(corrected.receipts.slice(0, before.receipts.length), before.receipts)
  assert.equal(corrected.receipts.find(row => row.kind === 'correct-split').realizedDelta, 40_088_889n)
  assert.equal(corrected.dividendPostings.at(-1).cashDelta, 750_000n)
  assert.equal(run('03:35').positions[0].cost, 300_666_667n)
  const withdrawn = run('03:40')
  assert.equal(withdrawn.positions[0].shares, 1n)
  assert.equal(withdrawn.positions[0].cost, 120_266_667n)
  assert.equal(withdrawn.cash, 762_750_000n)
  assert.equal(withdrawn.dividendPostings.at(-1).cashDelta, -2_250_000n)
  assert.deepEqual(run('03:29'), before)
  assert.throws(() => run('03:30', splitsCsv.replace('14:03:30Z,split,3,1', '14:03:30Z,split,1,2')),
    /recorded sale that exceeds the revised whole-share holdings/)
})

test('a split amendment rebuilds later active splits and restates their paid fractions', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, calendarCsv, dividendsCsv, splitsCsv, settlementsCsv] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-liquidity',
    'cross-section-return-calendar', 'cross-section-return-dividends',
    'cross-section-return-split-chain-reconciliation', 'cross-section-split-rescheduled-settlements',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = known => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
    { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, settlementsCsv, net: true, lookbackSessions: 1 },
  )
  const before = run('04:07')
  const corrected = run('04:08')
  const [earlier, later] = corrected.splitPostings
  assert.equal(earlier.sourceId, 'A-SPLIT')
  assert.equal(later.sourceId, 'A-REVERSE')
  assert.equal(later.receiptId, earlier.receiptId)
  assert.equal(later.reportObservedAt, before.splitPostings[1].reportObservedAt)
  assert.equal(later.observedAt, Date.parse(at('04:08')) / 1000)
  assert.equal(later.sharesBefore, 7n)
  assert.equal(later.fractionCost, 40_088_889n)
  assert.equal(corrected.positions[0].cost, 240_533_334n)
  assert.equal(corrected.cash, 774_583_333n)
  assert.deepEqual(corrected.receipts.slice(0, before.receipts.length), before.receipts)
  assert.deepEqual(corrected.fractionMovements.map(row => row.cashDelta), [
    10_333_333n, -10_333_333n, 10_333_333n,
  ])
  const removed = run('04:12')
  assert.equal(removed.positions.length, 0)
  assert.equal(removed.splitPostings[0].fractionCost, 120_266_667n)
  assert.equal(removed.cash, 773_083_333n)
  assert.equal(removed.equity, removed.cash)
  assert.deepEqual(run('04:07'), before)
})

test('a backdated split move preserves accepted fills and recalculates from the revised effective time', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, calendarCsv, dividendsCsv, splitsCsv] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-liquidity',
    'cross-section-return-calendar', 'cross-section-return-dividends', 'cross-section-return-backdated-split',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = known => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
    { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, net: true, lookbackSessions: 1 },
  )
  const before = run('03:29')
  const moved = run('03:30')
  const change = moved.receipts[before.receipts.length]
  assert.deepEqual(moved.receipts.slice(0, before.receipts.length), before.receipts)
  assert.equal(change.kind, 'move-split')
  assert.equal(change.priceAt, Date.parse(at('02:15')) / 1000)
  assert.equal(change.realizedDelta, -120_266_667n)
  assert.equal(moved.receipts.filter(row => row.kind === 'withdraw-split').length, 0)
  assert.equal(moved.splitPostings[0].sharesBefore, 1n)
  assert.equal(moved.positions[0].shares, 3n)
  assert.equal(moved.positions[0].cost, 120_266_667n)
  assert.equal(moved.cash, 763_250_000n)
  assert.equal(moved.dividendPostings.at(-1).cashDelta, -250_000n)
  assert.equal(run('04:00').equity, 953_250_000n)
  assert.deepEqual(run('03:29'), before)
})

test('a first-time late split preserves the accepted buy and sale and recalculates paid claims', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, calendarCsv, dividendsCsv, splitsCsv, settlementsCsv] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-liquidity',
    'cross-section-return-calendar', 'cross-section-return-dividends',
    'cross-section-return-late-split', 'cross-section-split-rescheduled-settlements',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = known => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
    { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, settlementsCsv, net: true, lookbackSessions: 1 },
  )
  const before = run('04:07')
  assert.deepEqual(before.receipts.filter(row => row.kind === 'fill').map(row => [row.shares, row.price]), [
    [3n, 120_000_000n], [1n, 62_000_000n], [2n, 62_000_000n],
  ])
  assert.equal(before.positions.length, 0)
  assert.equal(before.cash, 721_566_667n)
  const late = run('04:08')
  assert.deepEqual(late.receipts.slice(0, before.receipts.length), before.receipts)
  assert.deepEqual(late.decisions, before.decisions)
  const posting = late.receipts[before.receipts.length]
  assert.equal(posting.kind, 'late-split')
  assert.equal(posting.priceAt, Date.parse(at('01:59')) / 1000)
  assert.equal(posting.observedAt, Date.parse(at('04:08')) / 1000)
  assert.equal(late.splitPostings[0].reportObservedAt, posting.observedAt)
  assert.equal(late.splitPostings[1].fractionCost, 84_580_000n)
  assert.equal(late.positions[0].cost, 253_740_000n)
  assert.equal(late.dividendPostings.at(-1).cashDelta, 1_500_000n)
  assert.deepEqual(late.fractionMovements.map(row => row.cashDelta), [
    20_666_667n, -20_666_667n, 20_666_667n,
  ])
  assert.equal(late.equity, 1_103_066_667n)
  assert.equal(run('04:12').cash, before.cash)
  assert.deepEqual(run('04:07'), before)
})

test('a delayed fill keeps its execution time and receipt across a newly reported split', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, calendarCsv, dividendsCsv, splitsCsv, settlementsCsv] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-delayed-liquidity',
    'cross-section-return-calendar', 'cross-section-return-dividends',
    'cross-section-return-late-split', 'cross-section-split-rescheduled-settlements',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = known => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
    { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, settlementsCsv, net: true, lookbackSessions: 1 },
  )
  const before = run('04:07')
  const delayed = before.receipts.find(row => row.kind === 'fill' && row.observedAt === Date.parse(at('02:00')) / 1000)
  assert.equal(delayed.priceAt, Date.parse(at('01:50')) / 1000)
  assert.equal(delayed.shares, 1n)
  assert.equal(delayed.price, 62_000_000n)
  assert.equal(before.cash, 721_566_667n)

  const late = run('04:08')
  assert.deepEqual(late.receipts.slice(0, before.receipts.length), before.receipts)
  assert.deepEqual(late.decisions, before.decisions)
  assert.equal(late.splitPostings[0].sharesBefore, 4n)
  assert.equal(late.splitPostings[1].sharesBefore, 10n)
  assert.equal(late.splitPostings[1].fractionCost, 35_241_666n)
  assert.equal(late.positions[0].shares, 3n)
  assert.equal(late.positions[0].cost, 317_175_001n)
  assert.equal(late.dividendPostings.at(-1).cashDelta, 2_000_000n)
  assert.deepEqual(late.fractionMovements.map(row => row.cashDelta), [
    20_666_667n, -20_666_667n, 10_333_333n,
  ])
  assert.equal(late.cash, 713_233_333n)
  assert.equal(late.equity, 1_283_233_333n)
  assert.equal(run('04:12').cash, before.cash)
  assert.deepEqual(run('04:07'), before)
})

test('total-return replay revalues a paid delisting when an earlier split is reported', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, calendarCsv, dividendsCsv, splitsCsv, delistingsCsv] = await Promise.all([
    'cross-section-membership', 'cross-section-split-prices', 'cross-section-split-delayed-liquidity',
    'cross-section-return-calendar', 'cross-section-return-dividends',
    'cross-section-return-delisting-splits', 'cross-section-return-delisting-terms',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = known => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
    { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, delistingsCsv, net: true, lookbackSessions: 1 },
  )
  const paid = run('06:29')
  assert.equal(paid.delistingClaims[0].shares, 2n)
  assert.equal(paid.delistingPostings[0].cashDelta, 250_000_000n)
  const late = run('06:30')
  assert.deepEqual(late.receipts.slice(0, paid.receipts.length), paid.receipts)
  assert.deepEqual(late.decisions, paid.decisions)
  assert.equal(late.delistingClaims[0].shares, 10n)
  assert.equal(late.delistingPostings[1].postedAt, Date.parse(at('06:30')) / 1000)
  assert.equal(late.delistingPostings[1].cashDelta, 1_000_000_000n)
  assert.equal(late.cash, paid.cash + 1_002_000_000n)
  assert.deepEqual(late.positions, [])
  assert.equal(run('07:00').delistingPostings[2].cashDelta, 50_000_000n)
  const restored = run('08:00')
  assert.equal(restored.delistingPostings[3].cashDelta, -1_300_000_000n)
  assert.deepEqual(restored.delistingClaims, [])
  assert.equal(restored.positions[0].shares, 10n)
  assert.equal(restored.positions[0].cost, 352_416_667n)
  assert.equal(run('09:00').positions[0].shares, 2n)
  assert.deepEqual(run('06:29'), paid)
})

test('successor deliveries retain their original prefix through split and terms restatement', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, calendarCsv, dividendsCsv, splitsCsv, delistingsCsv, successorSharesCsv] = await Promise.all([
    'cross-section-membership', 'cross-section-split-prices', 'cross-section-split-delayed-liquidity',
    'cross-section-return-calendar', 'cross-section-return-dividends',
    'cross-section-return-delisting-splits', 'cross-section-return-delisting-terms', 'cross-section-return-successors',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = known => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
    { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, delistingsCsv, successorSharesCsv, net: true, lookbackSessions: 1 },
  )
  const before = run('06:29')
  assert.deepEqual(run('05:29').successorDeliveries, [])
  assert.deepEqual(before.successorDeliveries[0].balance, { numerator: 2n, denominator: 3 })
  assert.equal(before.successorClaims[0].value, 68_000_000n)

  const late = run('06:30')
  assert.deepEqual(late.successorDeliveries[0], before.successorDeliveries[0])
  const change = late.successorDeliveries[1]
  assert.equal(change.positionEffectiveAt, Date.parse(at('02:01')) / 1000)
  assert.equal(change.positionObservedAt, Date.parse(at('06:30')) / 1000)
  assert.deepEqual(change.delta, { numerator: 8n, denominator: 3 })
  assert.deepEqual(change.balance, { numerator: 10n, denominator: 3 })
  assert.equal(late.receipts.find(row => row.id === change.positionReceiptId).kind, 'late-split')
  assert.equal(late.successorClaims[0].value, 340_000_000n)

  const revised = run('07:00')
  assert.deepEqual(revised.successorDeliveries[2].delta, { numerator: 5n, denominator: 3 })
  assert.equal(revised.successorClaims[0].value, 510_000_000n)
  const canceled = run('08:00')
  assert.deepEqual(canceled.successorDeliveries[3].delta, { numerator: -5n, denominator: 1 })
  assert.deepEqual(canceled.successorClaims, [])
  assert.deepEqual(run('06:29'), before)
})

test('split-aware capital returns preserve paid receipts and record currency changes at observation', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, liquidity, calendarCsv, splitsCsv, capitalReturnsCsv] = await Promise.all([
    'listing-risk-membership', 'cross-section-split-prices', 'cross-section-split-delayed-liquidity',
    'cross-section-return-calendar', 'cross-section-return-delisting-splits', 'cross-section-return-capital-returns',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    decisionSeconds: '60', lookbackSeconds: '60', topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const modes = [
    known => engine.crossSectionTotalReturnReplay(
      membership, prices, liquidity, at('01:00'), at('04:00'), at(known), config,
      { currency: 'USD', calendarCsv, splitsCsv, capitalReturnsCsv, net: true, lookbackSessions: 1 },
    ),
    known => engine.crossSectionSplitReplay(
      membership, prices, liquidity, splitsCsv, at('01:00'), at('04:00'), at(known), config,
      undefined, { currency: 'USD', csv: capitalReturnsCsv },
    ),
  ]
  for (const run of modes) {
    const paid = run('06:29')
    assert.equal(paid.capitalReturnClaims[0].shares, 3n)
    assert.equal(paid.capitalReturnPostings[0].cashDelta, 7_500_000n)
    const changed = run('06:30')
    assert.deepEqual(changed.receipts.slice(0, paid.receipts.length), paid.receipts)
    assert.deepEqual(changed.capitalReturnPostings[0], paid.capitalReturnPostings[0])
    const claim = changed.capitalReturnClaims[0]
    assert.equal(claim.shares, 12n)
    assert.equal(claim.amount, 30_000_000n)
    assert.equal(changed.receipts.find(row => row.id === claim.positionReceiptId).kind, 'late-split')
    assert.equal(changed.capitalReturnPostings[1].cashDelta, 22_500_000n)
    assert.equal(changed.cash, paid.cash + 22_500_000n)

    const foreign = run('07:00')
    assert.equal(foreign.capitalReturnPostings[2].cashDelta, -30_000_000n)
    assert.deepEqual(
      foreign.capitalReturnPostings.slice(3).map(row => [row.currency, row.cashDelta, row.receiptId]),
      [['EUR', 36_000_012n, null]],
    )
    const zero = run('07:30')
    assert.equal(zero.capitalReturnClaims[0].amount, 0n)
    assert.equal(zero.capitalReturnPostings[4].cashDelta, -36_000_012n)
    assert.equal(zero.cash, foreign.cash)
    assert.deepEqual(run('06:29'), paid)
  }
})

test('gross capital-return ranking freezes earlier decisions and reports separate cash evidence', async () => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-gross-capital-ranks-' + name + '.csv', import.meta.url), 'utf8')
  const [membership, prices, calendarCsv, splitsCsv, dividendsCsv, capitalReturnsCsv, liquidity] = await Promise.all([
    'membership', 'prices', 'calendar', 'splits', 'dividends', 'capital-returns', 'liquidity',
  ].map(fixture))
  const engine = await createResearchEngine(wasm)
  const at = time => '2025-06-02T14:' + time + 'Z'
  const query = {
    currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, fromAt: at('02:00'), throughAt: at('04:00'),
    knownAt: at('04:00'), lookbackSessions: 2, topListings: 5, net: false,
  }
  const snapshot = (effectiveAt, knownAt) => engine.universeTotalReturnScreen(membership, prices, {
    currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, capitalReturnsCsv, baselineAt: at('01:00'),
    effectiveAt: at(effectiveAt), knownAt: at(knownAt),
  })
  const originalScreen = snapshot('02:00', '02:29')
  assert.deepEqual(originalScreen.map(row => row.listingId), ['B', 'A'])
  const [adjusted] = snapshot('02:00', '02:30')
  assert.equal(adjusted.listingId, 'A')
  assert.equal(adjusted.window.percentTicks, 4_000_000n)
  assert.equal(adjusted.window.capitalReturnReportAt, Date.parse(at('02:30')) / 1000)
  assert.deepEqual(snapshot('04:00', '04:00').map(row => [row.listingId, row.status]),
    [['C', 'complete'], ['A', 'currency-mismatch']])
  assert.deepEqual(snapshot('02:00', '02:29'), originalScreen)
  const early = engine.universeTotalReturnHistory(membership, prices, { ...query, knownAt: at('02:29'), capitalReturnsCsv })
  const baseline = engine.universeTotalReturnHistory(membership, prices, query)
  const ranked = engine.universeTotalReturnHistory(membership, prices, { ...query, capitalReturnsCsv })
  assert.deepEqual(early, ranked.slice(0, 1))
  assert.equal(early[0].unranked, 1)
  assert.equal(baseline[1].selected[0].listingId, 'B')
  assert.deepEqual(ranked[1].selected.map(row => row.listingId), ['A', 'B', 'C'])
  const [a] = ranked[1].selected
  assert.equal(a.window.percentTicks, 4_000_000n)
  assert.equal(a.window.dividendCount, 1)
  assert.equal(a.window.capitalReturnCount, 1)
  assert.equal(a.window.capitalReturnReportAt, Date.parse(at('02:30')) / 1000)
  assert.deepEqual(ranked[2].selected.map(row => row.listingId), ['C'])
  assert.equal(ranked[2].unranked, 1)
  assert.throws(() => engine.universeTotalReturnHistory(membership, prices, {
    ...query, capitalReturnsCsv, net: true,
  }), /Use gross return rankings/)
  const config = {
    paper: { startingCash: '1000', positionLimit: '10', exposureLimit: '1000', feePerShare: '0.1', feePerOrder: '0.5' },
    topListings: '1', targetShares: '4', limitBuffer: '1000', participation: '10000',
  }
  const run = rankCapitalReturns => engine.crossSectionTotalReturnReplay(
    membership, prices, liquidity, query.fromAt, query.throughAt, query.knownAt, config,
    { currency: 'USD', calendarCsv, splitsCsv, dividendsCsv, capitalReturnsCsv, rankCapitalReturns, net: false, lookbackSessions: 2 },
  )
  assert.deepEqual(run(false).positions, [])
  assert.deepEqual(run(true).decisions[1].selected, ['A'])
  assert.equal(run(true).returnSelections[1].row.window.capitalReturnCount, 1)
  assert.equal(run(true).positions[0].shares, 4n)
  assert.deepEqual(run(true).capitalReturnPostings, [])
})
