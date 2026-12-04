import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { catalogContents } from './catalog-fixtures.mjs'

const utc = minute => '2025-06-02T14:0' + minute + ':00Z'

test('paper ranking replay delays fills and exports the exact receipt history offline', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  const original = await catalogContents(page)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Historical replay' }).click()
  await page.getByRole('button', { name: 'Open universe replay' }).click()
  await page.getByRole('button', { name: 'Start listing risk demo' }).click()
  const screen = page.getByRole('region', { name: 'Universe screen' })
  await screen.getByText('Cross-sectional paper replay', { exact: true }).click()
  const view = screen.getByRole('region', { name: 'Cross-sectional paper replay', exact: true })
  const cutoffs = async (effective, known) => {
    await page.getByLabel('Effective time (UTC)').fill(utc(effective))
    await page.getByLabel('Known time (UTC)').fill(utc(known))
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  const rows = view.getByRole('table', { name: 'Cross-sectional paper receipts' }).locator('tbody tr')
  const download = async () => {
    const pending = page.waitForEvent('download')
    await view.getByRole('button', { name: 'Download paper replay' }).click()
    const saved = await pending
    expect(saved.suggestedFilename()).toBe('cross-sectional-paper-replay.csv')
    return (await readFile(await saved.path(), 'utf8')).trimEnd().split('\r\n')
  }
  await view.getByRole('button', { name: 'Use sample liquidity' }).click()
  await cutoffs(6, 1)
  await view.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(view.getByRole('status')).toHaveText('1 decisions · 1 paper receipts')
  await expect(rows).toHaveCount(1)
  await expect(rows.first()).toContainText('submit')
  const early = await download()
  expect(early[1].endsWith(',1000,484.9,0,0,1000')).toBe(true)
  await cutoffs(6, 6)
  await expect(view.getByRole('status')).toHaveText('6 decisions · 5 paper receipts')
  await expect(rows.filter({ hasText: 'Q-9007199254740995' })).toHaveCount(1)
  await expect(rows.filter({ hasText: 'Q-9007199254740996' })).toHaveCount(1)
  await expect(rows.filter({ hasText: 'Q-9007199254740994' })).toHaveCount(0)
  const late = await download()
  expect(late[1].endsWith(',536.6,0,1.4,462,1069')).toBe(true)
  const [header, ...body] = late.map(line => line.split(','))
  expect(body.every(row => row.length === header.length)).toBe(true)
  const position = body.find(row => row[header.indexOf('row')] === 'position')
  expect(position[header.indexOf('shares')]).toBe('4')
  expect(position[header.indexOf('price')]).toBe('133.1')
  expect(position[header.indexOf('position_cost')]).toBe('463.4')
  await cutoffs(6, 7)
  await expect(rows).toHaveCount(5)
  await cutoffs(6, 1)
  expect(await download()).toEqual(early)
  await view.getByLabel('Execution liquidity CSV').setInputFiles({
    name: 'bad.csv', mimeType: 'text/csv', buffer: Buffer.from('not a liquidity report'),
  })
  await view.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(view.getByRole('alert')).toContainText('Expected liquidity CSV header')
  expect(await download()).toEqual(early)
  await expect.poll(() => catalogContents(page)).toEqual(original)
})

test('valuation ranking keeps historical picks when delayed data arrives', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Historical replay' }).click()
  await page.getByRole('button', { name: 'Open universe replay' }).click()
  await page.getByRole('button', { name: 'Start listing risk demo' }).click()
  const screen = page.getByRole('region', { name: 'Universe screen' })
  await screen.getByText('Cross-sectional paper replay', { exact: true }).click()
  const replay = screen.getByRole('region', { name: 'Cross-sectional paper replay', exact: true })
  await replay.getByRole('button', { name: 'Use sample valuation reports' }).click()
  await expect(replay.getByLabel('Paper ranking signal')).toHaveValue('price-earnings')
  await page.getByLabel('Effective time (UTC)').fill(utc(4))
  const setKnown = async value => {
    await page.getByLabel('Known time (UTC)').fill(value)
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  const download = async () => {
    const pending = page.waitForEvent('download')
    await replay.getByRole('button', { name: 'Download paper replay' }).click()
    const saved = await pending
    expect(saved.suggestedFilename()).toBe('cross-sectional-valuation-replay.csv')
    return await readFile(await saved.path(), 'utf8')
  }

  await setKnown(utc(1))
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(replay.getByRole('status')).toHaveText('1 decisions · 1 paper receipts')
  const early = await download()
  expect(early).toContain('"A-CAP1"')
  expect(early).not.toContain('B-CAP1-LATE')

  await setKnown('2025-06-02T14:03:01Z')
  const decisions = replay.getByRole('table', { name: 'Ranking decisions' }).locator('tbody tr')
  await expect(decisions).toHaveCount(3)
  await expect(decisions.nth(1).getByRole('cell').last()).toHaveText('B')
  const receipts = replay.getByRole('table', { name: 'Cross-sectional paper receipts' }).locator('tbody tr')
  await expect(receipts.filter({ hasText: 'Q-6' })).toHaveCount(1)
  await expect(receipts.filter({ hasText: /Q-[135]/ })).toHaveCount(0)
  await expect(replay.getByRole('table', { name: 'Ending paper positions' }).locator('tbody tr')).toContainText('B')

  await setKnown(utc(7))
  await expect(decisions).toHaveCount(4)
  await expect(decisions.nth(3).getByRole('cell').last()).toHaveText('A')
  await replay.getByText('Selected valuation evidence', { exact: true }).click()
  const evidence = replay.getByRole('table', { name: 'Selected valuations' }).locator('tbody tr')
  await expect(evidence.first()).toContainText('A-CAP1')
  await expect(evidence.last()).toContainText('A-FY24-REVISED')
  const [header, ...body] = (await download()).trimEnd().split('\r\n').map(line => line.split(','))
  expect(body.every(row => row.length === header.length)).toBe(true)
  const second = body.find(row => row[header.indexOf('row')] === 'valuation' && row[header.indexOf('cap_id')] === '"B-CAP2"')
  expect(second[header.indexOf('multiple')]).toBe('8')

  await setKnown(utc(1))
  expect(await download()).toBe(early)
  await setKnown('2025-06-02T14:03:59Z')
  await replay.getByText('Cross-sectional walk-forward', { exact: true }).click()
  const walk = replay.getByRole('region', { name: 'Cross-sectional walk-forward' })
  await walk.getByRole('button', { name: 'Run cross-sectional walk-forward' }).click()
  await expect(walk.getByRole('status')).toHaveText('0 completed folds')
  await setKnown(utc(4))
  await expect(walk.getByRole('status')).toHaveText('1 completed fold')
  const scores = walk.getByRole('table', { name: 'Cross-sectional walk-forward scores' }).locator('tbody tr')
  await expect(scores.first()).toContainText('price-earnings:annual')
  await expect(scores.last()).toContainText('995.1')
  await expect(scores.nth(2)).toContainText('price-earnings:trailing')
  const saveFold = async () => {
    const pending = page.waitForEvent('download')
    await walk.getByRole('button', { name: 'Download cross-sectional walk-forward' }).click()
    const saved = await pending
    expect(saved.suggestedFilename()).toBe('valuation-walk-forward.csv')
    return (await readFile(await saved.path(), 'utf8')).trimEnd().split('\r\n')
  }
  const [foldHeader, ...foldBody] = (await saveFold()).map(line => line.split(','))
  expect(foldBody.every(row => row.length === foldHeader.length)).toBe(true)
  expect(foldBody.at(-1)[foldHeader.indexOf('equity')]).toBe('995.1')
  await setKnown(utc(7))
  await expect(walk.getByRole('status')).toHaveText('1 completed fold')
  expect((await saveFold()).slice(1).map(line => line.split(',').slice(foldHeader.indexOf('phase'))))
    .toEqual(foldBody.map(row => row.slice(foldHeader.indexOf('phase'))))
  await setKnown(utc(4))
  expect(await saveFold()).toEqual([foldHeader, ...foldBody].map(row => row.join(',')))

})

test('offline split strategy ranks adjusted prices and fills at raw prices', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Historical replay' }).click()
  await page.getByRole('button', { name: 'Open universe replay' }).click()
  await page.getByRole('button', { name: 'Start split strategy demo' }).click()
  const screen = page.getByRole('region', { name: 'Universe screen' })
  await screen.getByText('Cross-sectional paper replay', { exact: true }).click()
  const replay = screen.getByRole('region', { name: 'Cross-sectional paper replay', exact: true })
  await replay.getByRole('button', { name: 'Use sample split reports and liquidity' }).click()
  await page.getByLabel('Effective time (UTC)').fill(utc(4))
  const at = async time => {
    await page.getByLabel('Known time (UTC)').fill(time)
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  const csv = async name => {
    const [file] = await Promise.all([page.waitForEvent('download'),
      replay.getByRole('button', { name, exact: true }).click()])
    return [file.suggestedFilename(), await readFile(await file.path(), 'utf8')]
  }
  await at('2025-06-02T14:01:30Z')
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(replay.getByRole('table', { name: 'Split postings' })).toHaveCount(0)
  const early = await csv('Download paper replay')
  expect(early[0]).toBe('cross-sectional-split-replay.csv')

  await at(utc(2))
  const ranks = replay.getByRole('table', { name: 'Ranking decisions' }).locator('tbody tr')
  await expect(ranks.nth(1).getByRole('cell').last()).toHaveText('A')
  const split = replay.getByRole('table', { name: 'Split postings' })
  await expect(split.getByRole('row', { name: /A-SPLIT/ })).toContainText('2:1')
  await expect(split.getByRole('row', { name: /A-SPLIT/ })).toContainText('2025-06-02T14:01:30Z')
  await expect(replay.getByRole('table', { name: 'Ending paper positions' })).toContainText('6')
  await at('2025-06-02T14:03:01Z')
  await expect(split.locator('tbody tr')).toHaveCount(1)
  const receipts = replay.getByRole('table', { name: 'Cross-sectional paper receipts' })
  await expect(receipts.getByRole('row', { name: /Q-3/ })).toContainText('62')
  await expect(receipts.getByRole('row', { name: /Q-2/ })).toHaveCount(0)
  await at(utc(4))
  await expect(replay.getByText('Unsettled split fraction', { exact: true })).toBeVisible()
  await expect(split.getByRole('row', { name: /A-REVERSE/ })).toContainText('1/3')
  const [, postings] = await csv('Download paper split postings')
  expect(postings).toContain('split_report_observed_utc')
  expect(postings).toContain('2025-06-02T14:01:30Z')
  await at('2025-06-02T14:01:30Z')
  expect(await csv('Download paper replay')).toEqual(early)
})

test('offline total-return strategies separate gross and net selections from paid cash', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Historical replay' }).click()
  await page.getByRole('button', { name: 'Open universe replay' }).click()
  await page.getByRole('button', { name: 'Start split strategy demo' }).click()
  const screen = page.getByRole('region', { name: 'Universe screen' })
  await screen.getByText('Cross-sectional paper replay', { exact: true }).click()
  const replay = screen.getByRole('region', { name: 'Cross-sectional paper replay', exact: true })
  const signal = replay.getByLabel('Paper ranking signal')
  await signal.selectOption('net-total-return')
  await replay.getByRole('button', { name: 'Use sample total-return reports and liquidity' }).click()
  await page.getByLabel('Effective time (UTC)').fill(utc(4))
  const at = async known => {
    await page.getByLabel('Known time (UTC)').fill(known)
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  const run = () => replay.getByRole('button', { name: 'Run ranking replay' }).click()
  const cash = replay.getByText('Cash', { exact: true }).locator('xpath=following-sibling::dd')
  const csv = async () => {
    const [file] = await Promise.all([page.waitForEvent('download'),
      replay.getByRole('button', { name: 'Download paper replay', exact: true }).click()])
    expect(file.suggestedFilename()).toBe('cross-sectional-total-return-replay.csv')
    return readFile(await file.path(), 'utf8')
  }
  await at(utc(3))
  await run()
  await expect(replay.getByText('Awaiting dividend withholding', { exact: true })).toBeVisible()
  await expect(cash).toHaveText('762.5')
  const before = await csv()
  await at('2025-06-02T14:03:15Z')
  await expect(cash).toHaveText('763.5')
  await expect(replay.getByRole('table', { name: 'Paper corporate cash' })).toContainText('A-CASH')
  await at(utc(4))
  const rankings = replay.getByRole('table', { name: 'Ranking decisions' }).locator('tbody tr')
  await expect(rankings).toHaveCount(3)
  await expect(rankings.last().getByRole('cell').last()).toHaveText('A')
  const net = await csv()
  const [header, ...rows] = net.trimEnd().split('\r\n').map(line => line.split(','))
  expect(rows.every(row => row.length === header.length)).toBe(true)
  expect(rows.at(-1)[header.indexOf('baseline_utc')]).toBe(utc(2))
  await signal.selectOption('gross-total-return')
  await run()
  await expect(rankings.last().getByRole('cell').last()).toHaveText('B')
  await expect(cash).toHaveText('763.5')
  await signal.selectOption('net-total-return')
  await run()
  await at(utc(3))
  expect(await csv()).toBe(before)

  const reconciliation = await readFile(new URL(
    '../../../crates/core/tests/fixtures/synthetic-cross-section-return-split-fill-reconciliation.csv',
    import.meta.url))
  await replay.getByLabel('Paper split reports CSV').setInputFiles({
    name: 'split-fill-reconciliation.csv', mimeType: 'text/csv', buffer: reconciliation
  })
  await at('2025-06-02T14:03:29Z')
  await run()
  await expect(cash).toHaveText('763.5')
  const beforeReconciliation = await csv()
  await at('2025-06-02T14:03:30Z')
  await expect(cash).toHaveText('764.25')
  const positions = replay.getByRole('table', { name: 'Ending paper positions' })
  await expect(positions.getByRole('row', { name: /A 7/ })).toContainText('280.622223')
  const result = (await csv()).trimEnd().split('\r\n').map(line => line.split(','))
  const columns = result.shift()
  const amendment = result.find(row => row[columns.indexOf('action')] === 'correct-split')
  expect(amendment[columns.indexOf('realized_change')]).toBe('40.088889')
  await at('2025-06-02T14:03:40Z')
  await expect(cash).toHaveText('762.75')
  await expect(positions.getByRole('row', { name: /A 1/ })).toContainText('120.266667')
  await at('2025-06-02T14:03:29Z')
  expect(await csv()).toBe(beforeReconciliation)

  const moves = await readFile(new URL(
    '../../../crates/core/tests/fixtures/synthetic-cross-section-return-backdated-split.csv',
    import.meta.url))
  await replay.getByLabel('Paper split reports CSV').setInputFiles({
    name: 'backdated-split.csv', mimeType: 'text/csv', buffer: moves
  })
  await run()
  const beforeMove = await csv()
  await expect(cash).toHaveText('763.5')
  await at('2025-06-02T14:03:30Z')
  await expect(cash).toHaveText('763.25')
  await expect(positions.getByRole('row', { name: /A 3/ })).toContainText('120.266667')
  const receipts = replay.getByRole('table', { name: 'Cross-sectional paper receipts' })
  await expect(receipts.getByRole('row', { name: /move-split.*A-SPLIT/ })).toContainText('14:02:15')
  await expect(receipts.getByRole('row', { name: /withdraw-split/ })).toHaveCount(0)
  await at(utc(4))
  await expect(replay.getByText('Marked equity', { exact: true }).locator('xpath=following-sibling::dd')).toHaveText('953.25')
  await at('2025-06-02T14:03:29Z')
  expect(await csv()).toBe(beforeMove)
})

test('offline strategy cash-in-lieu posts observed payment revisions and rewinds the movement export', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Historical replay' }).click()
  await page.getByRole('button', { name: 'Open universe replay' }).click()
  await page.getByRole('button', { name: 'Start split strategy demo' }).click()
  const screen = page.getByRole('region', { name: 'Universe screen' })
  await screen.getByText('Cross-sectional paper replay', { exact: true }).click()
  const replay = screen.getByRole('region', { name: 'Cross-sectional paper replay', exact: true })
  await replay.getByLabel('Paper ranking signal').selectOption('net-total-return')
  await replay.getByRole('button', { name: 'Use sample total-return reports and liquidity' }).click()
  await replay.getByRole('button', { name: 'Use sample cash-in-lieu reports' }).click()
  await page.getByLabel('Effective time (UTC)').fill(utc(4))
  const at = async seconds => {
    await page.getByLabel('Known time (UTC)').fill('2025-06-02T14:04:' + seconds + 'Z')
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  const cash = replay.getByText('Cash', { exact: true }).locator('xpath=following-sibling::dd')
  const marked = replay.getByText('Marked equity', { exact: true }).locator('xpath=following-sibling::dd')
  const movements = replay.getByRole('table', { name: 'Cash-in-lieu movements' })
  const csv = async () => {
    const [file] = await Promise.all([page.waitForEvent('download'),
      replay.getByRole('button', { name: 'Download cash-in-lieu movements' }).click()])
    expect(file.suggestedFilename()).toBe('paper-cash-in-lieu.csv')
    return readFile(await file.path(), 'utf8')
  }

  await at('04')
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(marked).toHaveText('Unsettled split fraction')
  await expect(cash).toHaveText('763.5')
  await expect(movements).toHaveCount(0)
  await at('05')
  await expect(marked).toHaveText('963.833333')
  await expect(cash).toHaveText('773.833333')
  await expect(movements.getByRole('row', { name: /CIL-PAY/ })).toContainText('10.333333 USD')
  const early = await csv()
  await at('10')
  await expect(movements.getByRole('row', { name: /CIL-REVISE/ })).toContainText('4.666667 USD')
  await expect(cash).toHaveText('778.5')
  await at('31')
  await expect(marked).toHaveText('Unsettled split fraction')
  await expect(movements.getByRole('row', { name: /CIL-FOREIGN/ })).toContainText('-15 USD')
  await expect(movements.getByRole('row', { name: /CIL-WITHDRAW/ })).toHaveCount(0)
  await at('40')
  await expect(marked).toHaveText('953.5')
  await expect(movements.getByRole('row', { name: /CIL-ZERO/ }).getByRole('cell').last()).toHaveText('0')
  const [header, ...rows] = (await csv()).trimEnd().split('\r\n').map(line => line.split(','))
  expect(rows.every(row => row.length === header.length)).toBe(true)
  expect(rows[2][header.indexOf('report_currency')]).toBe('EUR')
  await at('05')
  expect(await csv()).toBe(early)

  const corrections = await readFile(new URL(
    '../../../crates/core/tests/fixtures/synthetic-cross-section-return-split-corrections.csv',
    import.meta.url))
  await replay.getByLabel('Paper split reports CSV').setInputFiles({
    name: 'split-corrections.csv', mimeType: 'text/csv', buffer: corrections
  })
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(cash).toHaveText('773.833333')
  const beforeCorrection = await csv()
  await at('08')
  await expect(cash).toHaveText('784.166667')
  await expect(marked).toHaveText('1164.166667')
  await expect(movements.getByRole('row', { name: /CIL-PAY/ })).toHaveCount(3)
  await expect(movements.getByRole('row', { name: /CIL-PAY.*-10\.333333/ })).toHaveCount(1)
  await at('12')
  await expect(cash).toHaveText('763.5')
  await expect(marked).toHaveText('1143.5')
  await at('05')
  expect(await csv()).toBe(beforeCorrection)

  const withdrawals = await readFile(new URL(
    '../../../crates/core/tests/fixtures/synthetic-cross-section-return-split-withdrawals.csv',
    import.meta.url))
  await replay.getByLabel('Paper split reports CSV').setInputFiles({
    name: 'split-withdrawals.csv', mimeType: 'text/csv', buffer: withdrawals
  })
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(marked).toHaveText('963.833333')
  const beforeWithdrawal = await csv()
  await at('08')
  await expect(cash).toHaveText('763.5')
  await expect(marked).toHaveText('1523.5')
  const positions = replay.getByRole('table', { name: 'Ending paper positions' })
  await expect(positions.getByRole('row', { name: /A 4/ })).toContainText('240.533334')
  const receipts = replay.getByRole('table', { name: 'Cross-sectional paper receipts' })
  await expect(receipts.getByRole('row', { name: /withdraw-split.*A-REVERSE/ })).toContainText('-10.333333')
  await at('40')
  await expect(marked).toHaveText('1523.5')
  await expect(movements.locator('tbody tr')).toHaveCount(2)
  await at('05')
  expect(await csv()).toBe(beforeWithdrawal)

  const [chained, rescheduledSettlement] = await Promise.all([
    'return-split-chain-reconciliation', 'split-rescheduled-settlements',
  ].map(name => readFile(new URL(
    '../../../crates/core/tests/fixtures/synthetic-cross-section-' + name + '.csv',
    import.meta.url))))
  await replay.getByLabel('Paper split reports CSV').setInputFiles({
    name: 'split-chain.csv', mimeType: 'text/csv', buffer: chained
  })
  await replay.getByLabel('Cash-in-lieu reports CSV').setInputFiles({
    name: 'split-chain-payments.csv', mimeType: 'text/csv', buffer: rescheduledSettlement
  })
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(marked).toHaveText('963.833333')
  const beforeChain = await csv()
  await at('08')
  await expect(cash).toHaveText('774.583333')
  await expect(marked).toHaveText('1154.583333')
  const postings = replay.getByRole('table', { name: 'Split postings' })
  await expect(postings.getByRole('row', { name: /A-SPLIT/ })).toContainText('3:1')
  await expect(postings.getByRole('row', { name: /A-REVERSE/ })).toContainText('40.088889')
  await expect(movements.getByRole('row', { name: /CIL-PAY.*-10\.333333/ })).toHaveCount(1)
  await at('12')
  await expect(cash).toHaveText('773.083333')
  await expect(positions).toHaveCount(0)
  await expect(postings.getByRole('row', { name: /A-REVERSE/ })).toContainText('120.266667')
  await at('05')
  expect(await csv()).toBe(beforeChain)

  const lateSplit = await readFile(new URL(
    '../../../crates/core/tests/fixtures/synthetic-cross-section-return-late-split.csv',
    import.meta.url))
  await replay.getByLabel('Paper split reports CSV').setInputFiles({
    name: 'late-first-split.csv', mimeType: 'text/csv', buffer: lateSplit
  })
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(cash).toHaveText('721.566667')
  await expect(positions).toHaveCount(0)
  const beforeFirstReport = await csv()
  await at('08')
  await expect(cash).toHaveText('723.066667')
  await expect(marked).toHaveText('1103.066667')
  await expect(receipts.getByRole('row', { name: /late-split.*A-SPLIT/ })).toContainText('14:01:59')
  await expect(postings.getByRole('row', { name: /A-REVERSE/ })).toContainText('84.58')
  await expect(movements.getByRole('row', { name: /CIL-PAY.*-20\.666667/ })).toHaveCount(1)
  await at('12')
  await expect(cash).toHaveText('721.566667')
  await expect(positions).toHaveCount(0)
  await at('05')
  expect(await csv()).toBe(beforeFirstReport)

  const delayedLiquidity = await readFile(new URL(
    '../../../crates/core/tests/fixtures/synthetic-cross-section-split-delayed-liquidity.csv',
    import.meta.url))
  await replay.getByLabel('Execution liquidity CSV').setInputFiles({
    name: 'delayed-liquidity.csv', mimeType: 'text/csv', buffer: delayedLiquidity
  })
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(cash).toHaveText('721.566667')
  await expect(positions).toHaveCount(0)
  const beforeDelayedRebase = await csv()
  await at('08')
  await expect(cash).toHaveText('713.233333')
  await expect(marked).toHaveText('1283.233333')
  await expect(positions.getByRole('row', { name: /A 3/ })).toContainText('317.175001')
  await expect(postings.getByRole('row', { name: /A-REVERSE/ })).toContainText('35.241666')
  await expect(movements.getByRole('row', { name: /CIL-PAY.*-20\.666667/ })).toHaveCount(1)
  await at('12')
  await expect(cash).toHaveText('721.566667')
  await expect(positions).toHaveCount(0)
  await at('05')
  expect(await csv()).toBe(beforeDelayedRebase)
})

test('offline split-aware replay restates delisting cash, successor shares and capital returns', async ({ page, context }) => {
  const upload = async (label, name) => {
    const buffer = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-cross-section-' + name + '.csv', import.meta.url))
    await page.getByLabel(label, { exact: true }).setInputFiles({ name: name + '.csv', mimeType: 'text/csv', buffer })
  }
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Historical replay' }).click()
  await page.getByRole('button', { name: 'Open universe replay' }).click()
  await upload('Universe membership CSV', 'membership')
  await page.getByRole('button', { name: 'Load universe' }).click()
  await upload('Universe prices CSV', 'split-prices')
  await page.getByRole('button', { name: 'Load prices' }).click()
  const screen = page.getByRole('region', { name: 'Universe screen' })
  await screen.getByText('Cross-sectional paper replay', { exact: true }).click()
  const replay = screen.getByRole('region', { name: 'Cross-sectional paper replay', exact: true })
  await replay.getByLabel('Paper ranking signal').selectOption('net-total-return')
  await upload('Execution liquidity CSV', 'split-delayed-liquidity')
  await upload('Strategy session calendar CSV', 'return-calendar')
  await upload('Paper split reports CSV', 'return-delisting-splits')
  await upload('Strategy dividends CSV', 'return-dividends')
  await upload('Strategy delisting terms CSV', 'return-delisting-terms')
  await upload('Strategy successor share terms CSV', 'return-successors')
  await upload('Strategy capital returns CSV', 'return-capital-returns')
  await replay.getByLabel('First decision (UTC)').fill(utc(1))
  await page.getByLabel('Effective time (UTC)').fill(utc(4))
  const at = async time => {
    await page.getByLabel('Known time (UTC)').fill('2025-06-02T14:' + time + 'Z')
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  const table = replay.getByRole('table', { name: 'Paper corporate cash' })
  const claim = table.getByRole('row', { name: /^Delisting claim/ })
  const movement = amount => table.getByRole('row', { name: /^Delisting movement/ }).filter({
    has: page.getByRole('cell', { name: amount, exact: true }),
  })
  const positions = replay.getByRole('table', { name: 'Ending paper positions' })
  const cash = replay.getByText('Cash', { exact: true }).locator('xpath=following-sibling::dd')
  const download = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      replay.getByRole('button', { name: 'Download corporate cash' }).click(),
    ])
    expect(file.suggestedFilename()).toBe('paper-corporate-cash.csv')
    return readFile(await file.path(), 'utf8')
  }

  const capital = replay.getByRole('table', { name: 'Paper capital returns' })
  const capitalRow = amount => capital.getByRole('row').filter({
    has: page.getByRole('cell', { name: amount, exact: true }),
  })
  const capitalCsv = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      replay.getByRole('button', { name: 'Download paper capital returns' }).click(),
    ])
    expect(file.suggestedFilename()).toBe('paper-capital-returns.csv')
    return readFile(await file.path(), 'utf8')
  }
  const journalTitle = 'Strategy successor delivery journal'
  const journal = replay.getByRole('table', { name: journalTitle })
  const journalRows = journal.locator('tbody tr')
  const successorClaims = replay.getByRole('table', { name: 'Paper successor shares' })
  const journalCsv = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      replay.getByRole('button', { name: 'Download strategy successor delivery journal' }).click(),
    ])
    expect(file.suggestedFilename()).toBe('strategy-successor-delivery-journal.csv')
    return readFile(await file.path(), 'utf8')
  }

  await at('06:29')
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(claim.getByRole('cell', { name: '2', exact: true })).toBeVisible()
  await expect(cash).toHaveText('958.4')
  await expect(capitalRow('7.5')).toHaveCount(2)
  const originalCapital = await capitalCsv()
  const before = await download()
  await replay.getByText(journalTitle, { exact: true }).click()
  await expect(journalRows).toHaveCount(1)
  await expect(journalRows.first()).toContainText('2/3')
  await expect(successorClaims.getByRole('cell', { name: '68', exact: true })).toBeVisible()
  const originalDeliveries = await journalCsv()
  await at('06:30')
  await expect(claim.getByRole('cell', { name: '10', exact: true })).toBeVisible()
  await expect(movement('1000')).toHaveCount(1)
  await expect(cash).toHaveText('1982.9')
  await expect(capitalRow('22.5')).toHaveCount(1)
  await expect(capital.getByRole('row', { name: /^Claim/ }).getByRole('cell', { name: '12', exact: true })).toBeVisible()
  await expect(positions).toHaveCount(0)
  await expect(journalRows).toHaveCount(2)
  await expect(journalRows.nth(1)).toContainText('8/3')
  await expect(journalRows.nth(1)).toContainText('10/3')
  await expect(successorClaims.getByRole('cell', { name: '340', exact: true })).toBeVisible()
  await at('07:00')
  await expect(movement('50')).toHaveCount(1)
  await expect(journalRows.nth(2)).toContainText('5/3')
  await expect(capitalRow('-30')).toHaveCount(1)
  await expect(capitalRow('36.000012')).toHaveCount(2)
  await at('07:30')
  await expect(capitalRow('-36.000012')).toHaveCount(1)
  await at('08:00')
  await expect(claim).toHaveCount(0)
  await expect(movement('-1300')).toHaveCount(1)
  await expect(journalRows.nth(3).getByRole('cell', { name: '-5', exact: true })).toBeVisible()
  await expect(successorClaims).toHaveCount(0)
  await expect(positions.getByRole('row', { name: /A 10/ })).toContainText('352.416667')
  await at('09:00')
  await expect(positions.getByRole('row', { name: /A 2/ })).toContainText('211.45')
  await at('06:29')
  expect(await download()).toBe(before)
  expect(await journalCsv()).toBe(originalDeliveries)
  expect(await capitalCsv()).toBe(originalCapital)

  await at('06:30')
  await replay.getByLabel('Paper ranking signal').selectOption('split-price-return')
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(capitalRow('22.5')).toHaveCount(1)
  await expect(capital.getByRole('row', { name: /^Claim/ }).getByRole('cell', { name: '30', exact: true })).toBeVisible()
  await expect(journal).toHaveCount(0)
})

test('offline gross rankings incorporate observed capital returns and rewind their evidence', async ({ page, context }) => {
  const upload = async (label, name) => {
    const buffer = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-gross-capital-ranks-' + name + '.csv', import.meta.url))
    await page.getByLabel(label, { exact: true }).setInputFiles({ name: name + '.csv', mimeType: 'text/csv', buffer })
  }
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Historical replay' }).click()
  await page.getByRole('button', { name: 'Open universe replay' }).click()
  await upload('Universe membership CSV', 'membership')
  await page.getByRole('button', { name: 'Load universe' }).click()
  await upload('Universe prices CSV', 'prices')
  await page.getByRole('button', { name: 'Load prices' }).click()
  const screen = page.getByRole('region', { name: 'Universe screen' })
  const cut = async known => {
    await page.getByLabel('Known time (UTC)').fill('2025-06-02T14:' + known + 'Z')
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  await page.getByLabel('Effective time (UTC)').fill(utc(4))
  await cut('02:29')
  await screen.getByText('Gross total-return ranking', { exact: true }).click()
  await page.getByLabel('Total-return baseline (UTC)').fill(utc(1))
  await upload('Total-return calendar CSV', 'calendar')
  await upload('Universe split reports CSV', 'splits')
  await upload('Universe dividend reports CSV', 'dividends')
  await upload('Gross ranking capital returns CSV', 'capital-returns')
  await page.getByLabel(/The closes are raw/).check()
  await page.getByLabel(/I may redistribute the evidence/).check()
  await page.getByRole('button', { name: 'Apply total-return sources' }).click()

  const grossRows = screen.getByRole('table', { name: 'Universe total-return rankings', exact: true }).locator('tbody tr')
  const screenCsv = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      screen.getByRole('button', { name: 'Download total-return rankings CSV', exact: true }).click(),
    ])
    return readFile(await file.path(), 'utf8')
  }
  await page.getByLabel('Effective time (UTC)').fill(utc(2))
  await cut('02:00')
  await expect(grossRows.filter({ hasText: 'DEMO:BETA' })).toContainText('Missing target close')
  await cut('02:29')
  await expect(grossRows.first().getByRole('rowheader')).toHaveText('B')
  const oldScreen = await screenCsv()
  await cut('02:30')
  await expect(grossRows.first().getByRole('rowheader')).toHaveText('A')
  await expect(grossRows.first()).toContainText('4%')
  await expect(grossRows.first()).toContainText('14:02:30')
  expect(await screenCsv()).toContain(',1,2025-06-02T14:02:30Z,"capital-returns.csv"')
  await page.getByLabel('Effective time (UTC)').fill(utc(4))
  await cut('04:00')
  await expect(grossRows.first().getByRole('rowheader')).toHaveText('C')
  await expect(grossRows).toHaveCount(2)
  await page.getByLabel('Effective time (UTC)').fill(utc(2))
  await cut('02:29')
  expect(await screenCsv()).toBe(oldScreen)
  await page.getByLabel('Effective time (UTC)').fill(utc(4))
  await cut('02:29')

  await screen.getByText('Total-return ranking history', { exact: true }).click()
  const history = screen.getByRole('region', { name: 'Total-return ranking history' })
  await history.getByLabel('First ranking decision (UTC)').fill(utc(2))
  await history.getByLabel('Return lookback (sessions)').fill('2')
  await history.getByRole('button', { name: 'Run ranking history' }).click()
  const rows = history.getByRole('table', { name: 'Historical total-return selections' }).locator('tbody tr')
  const csv = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      history.getByRole('button', { name: 'Download ranking history CSV' }).click(),
    ])
    return readFile(await file.path(), 'utf8')
  }
  await expect(history.getByText(/1 ranked \u00b7 1 unranked/)).toBeVisible()
  await expect(rows.first()).toContainText('-1%')
  const before = await csv()
  await cut('04:00')
  await expect(history.getByRole('status')).toHaveText('3 ranking decisions')
  await expect(history.getByText(/1 ranked \u00b7 1 unranked/)).toBeVisible()
  await expect(rows.first().getByRole('rowheader')).toHaveText('C')
  await history.getByRole('combobox', { name: /^Ranking decision/ }).selectOption(String(Date.parse(utc(3)) / 1000))
  await expect(rows.first().getByRole('rowheader')).toHaveText('A')
  await expect(rows.first()).toContainText('4%')
  await expect(rows.first()).toContainText('14:02:30')
  await expect(rows).toHaveCount(3)
  expect(await csv()).toContain('capital_return_source,capital_return_count,capital_return_report_utc')
  await cut('02:29')
  await expect(history.getByRole('status')).toHaveText('1 ranking decision')
  expect(await csv()).toBe(before)

  await screen.getByText('Cross-sectional paper replay', { exact: true }).click()
  const replay = screen.getByRole('region', { name: 'Cross-sectional paper replay', exact: true })
  await replay.getByLabel('Paper ranking signal').selectOption('gross-total-return')
  await replay.getByLabel('First decision (UTC)').fill(utc(2))
  await replay.getByLabel('Strategy lookback (sessions)').fill('2')
  await upload('Execution liquidity CSV', 'liquidity')
  await upload('Strategy session calendar CSV', 'calendar')
  await upload('Paper split reports CSV', 'splits')
  await upload('Strategy dividends CSV', 'dividends')
  await upload('Strategy capital returns CSV', 'capital-returns')
  await replay.getByLabel('Include capital returns in gross rankings').check()
  await cut('04:00')
  await replay.getByRole('button', { name: 'Run ranking replay' }).click()
  await expect(replay.getByRole('table', { name: 'Ending paper positions' }).getByRole('row', { name: /A 4/ })).toBeVisible()
  await replay.getByText('Selected total-return evidence', { exact: true }).click()
  const selections = replay.getByRole('table', { name: 'Total-return selections' })
  await expect(selections.getByRole('row', { name: /14:03:00.*A.*4%/ })).toBeVisible()
})
