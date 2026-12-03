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
})
