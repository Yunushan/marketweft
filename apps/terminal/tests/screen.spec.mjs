import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { catalogContents } from './catalog-fixtures.mjs'

const utc = (time) => '2025-06-02T' + time + 'Z'

async function openDemo(page) {
  await page.getByRole('button', { name: 'Historical replay' }).click()
  await page.getByRole('button', { name: 'Open universe replay' }).click()
  await page.getByRole('button', { name: 'Start universe demo' }).click()
  return page.getByRole('region', { name: 'Universe screen' })
}

test('screen ranks offline across additions, late prices, corrections and removals', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  const screen = await openDemo(page)
  await screen.getByRole('button', { name: 'Load demo prices' }).click()
  const table = screen.getByRole('table', { name: 'Universe price rankings' })
  const results = () => table.locator('tbody tr').evaluateAll((rows) =>
    rows.map(row => [0, 1, 3].map(index => row.cells[index].textContent)),
  )
  const breadth = screen.getByRole('group', { name: 'Market breadth', exact: true })
  const expectBreadth = async (counts, net) => {
    await expect(breadth.getByText(counts, { exact: true })).toBeVisible()
    await expect(breadth.getByText('Net advances ' + net, { exact: true })).toBeVisible()
  }
  await expectBreadth('0 advancing · 0 declining · 1 unchanged · 0 missing', 0)
  const next = page.getByRole('button', { name: 'Next cutoff' })
  await next.click()
  expect(await results()).toEqual([['1', 'ALFA-001', '1%']])
  await next.click()
  expect(await results()).toEqual([['1', 'ALFA-001', '2%'], ['Unranked', 'BETA-001', '—']])
  const beta = table.getByRole('row', { name: /BETA-001/ })
  await expect(beta.getByRole('cell').last()).toHaveText('Missing')
  await expectBreadth('1 advancing · 0 declining · 0 unchanged · 1 missing', 1)
  const query = async (effective, known) => {
    await page.getByLabel('Effective time (UTC)').fill(utc(effective))
    await page.getByLabel('Known time (UTC)').fill(utc(known))
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  await query('14:10:00', '14:12:00')
  expect(await results()).toEqual([['1', 'BETA-001', '12%'], ['2', 'ALFA-001', '2%']])
  await expect(beta).toContainText('Known ' + utc('14:12:00'))
  await expectBreadth('2 advancing · 0 declining · 0 unchanged · 0 missing', 2)
  await query('14:10:00', '14:16:00')
  expect(await results()).toEqual([['1', 'ALFA-001', '2%'], ['2', 'BETA-001', '1%']])
  await query('14:20:00', '14:24:59')
  expect(await results()).toEqual([['1', 'BETA-001', '8%'], ['2', 'ALFA-001', '4%']])
  await query('14:20:00', '14:25:00')
  expect(await results()).toEqual([['1', 'BETA-001', '8%']])
  await query('14:35:00', '14:35:00')
  await expect(screen.getByText('No members at these cutoffs.')).toBeVisible()
  await expectBreadth('0 advancing · 0 declining · 0 unchanged · 0 missing', 'unavailable')
  await query('14:45:00', '14:45:00')
  expect(await results()).toEqual([['Unranked', 'BETA-002', '—']])
  await expect(table.getByRole('row', { name: /BETA-002/ })).toContainText('Missing')
  await expectBreadth('0 advancing · 0 declining · 0 unchanged · 1 missing', 'unavailable')
  await query('14:10:00', '14:11:59')
  expect(await results()).toEqual([['1', 'ALFA-001', '2%'], ['Unranked', 'BETA-001', '—']])
  await expectBreadth('1 advancing · 0 declining · 0 unchanged · 1 missing', 1)
  await page.setViewportSize({ width: 360, height: 800 })
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(360)
})

test('breadth history plots covered intervals and reproduces exact CSV after cutoff rewind offline', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  const screen = await openDemo(page)
  await screen.getByRole('button', { name: 'Load demo prices' }).click()
  await screen.getByText('Market breadth history', { exact: true }).click()
  const run = screen.getByRole('button', { name: 'Run breadth history', exact: true })
  await run.click()
  await expect(screen.getByText('No completed breadth intervals at these cutoffs.', { exact: true })).toBeVisible()
  const query = async known => {
    await page.getByLabel('Effective time (UTC)').fill(utc('14:27:00'))
    await page.getByLabel('Known time (UTC)').fill(utc(known))
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  const table = screen.getByRole('table', { name: 'Market breadth intervals', exact: true })
  const rows = table.locator('tbody tr')
  const download = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'), screen.getByRole('button', { name: 'Download breadth history', exact: true }).click(),
    ])
    return readFile(await file.path(), 'utf8')
  }
  await query('14:11:59')
  await expect(rows).toHaveCount(5)
  await expect(rows.nth(1).getByRole('cell').last()).toHaveText('2')
  await expect(rows.nth(2).getByRole('cell').last()).toHaveText('—')
  const chart = screen.getByRole('img', { name: 'Cumulative net advances by UTC interval' })
  await expect(chart).toBeVisible()
  await expect.poll(() => chart.evaluate(element => {
    const ctx = element.getContext('2d')
    const { width, height } = element
    const pixels = ctx.getImageData(0, 0, width, height).data
    return pixels.some((value, index) => index % 4 === 0 && value === 116 &&
      pixels[index + 1] === 219 && pixels[index + 2] === 173 && pixels[index + 3] > 0)
  })).toBe(true)
  const early = await download()
  await query('14:12:00')
  await expect(rows.nth(1).getByRole('cell').last()).toHaveText('3')
  await query('14:25:00')
  await expect(rows.nth(1).getByRole('cell').last()).toHaveText('1')
  await expect(rows.nth(4).getByRole('cell').last()).toHaveText('0')
  const revised = (await download()).trimEnd().split(/\r?\n/)
  expect(revised[3].split(',').slice(-6)).toEqual(['0', '0', '0', '2', '', ''])
  expect(revised[5].split(',').slice(-6)).toEqual(['0', '1', '0', '0', '-1', '0'])
  await query('14:11:59')
  expect(await download()).toBe(early)
  await screen.getByLabel('Breadth interval (seconds)').fill('1')
  await run.click()
  await expect(screen.getByRole('alert')).toContainText('Use at most 1,000 completed breadth intervals.')
})

test('uploaded prices validate before replacement and a custom baseline does not change the catalog', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('heading', { name: 'Research terminal' }).waitFor()
  const original = await catalogContents(page)
  const screen = await openDemo(page)
  const prices = await readFile(new URL(
    '../../../crates/core/tests/fixtures/synthetic-universe-prices.csv', import.meta.url,
  ), 'utf8')
  const upload = async (content) => {
    await screen.getByLabel('Universe prices CSV').setInputFiles({
      name: 'closes.csv', mimeType: 'text/csv', buffer: Buffer.from(content),
    })
    await screen.getByRole('button', { name: 'Load prices', exact: true }).click()
  }
  await upload(prices)
  await expect(screen.getByText(/closes.csv/)).toBeVisible()
  await page.getByRole('button', { name: 'Next cutoff' }).click()
  await screen.getByLabel('Baseline time (UTC)').fill(utc('14:05:00'))
  await screen.getByRole('button', { name: 'Set baseline' }).click()
  const alfa = screen.getByRole('row', { name: /ALFA-001/ })
  await expect(alfa.getByRole('cell').nth(2)).toHaveText('0%')
  await screen.getByLabel('Baseline time (UTC)').fill(utc('14:10:00'))
  await screen.getByRole('button', { name: 'Set baseline' }).click()
  await expect(screen.getByRole('alert')).toContainText('Baseline time must be at or before')
  await expect(alfa.getByRole('cell').nth(2)).toHaveText('0%')
  await upload(prices.replace('DEMO-BASKET', 'WRONG'))
  await expect(screen.getByRole('alert')).toContainText('universe IDs must match')
  await expect(alfa.getByRole('cell').nth(2)).toHaveText('0%')
  await page.getByRole('button', { name: 'Previous cutoff' }).click()
  await expect(screen.getByRole('alert')).toContainText('Baseline time must be at or before')
  await expect(screen.getByRole('table')).toHaveCount(0)
  await page.getByRole('button', { name: 'Return to historical replay' }).click()
  await page.getByRole('button', { name: 'Return to workspace' }).click()
  expect(await catalogContents(page)).toEqual(original)
})

test('offline total-return ranks preserve gaps, corrections and the CSV on rewind', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  const screen = await openDemo(page)
  await screen.getByText('Gross total-return ranking', { exact: true }).click()
  await screen.getByRole('button', { name: 'Load total-return ranking demo' }).click()
  const table = screen.getByRole('table', { name: 'Universe total-return rankings' })
  const ranks = () => table.locator('tbody tr').evaluateAll(rows =>
    rows.map(row => [0, 1, 3].map(index => row.cells[index].textContent)))
  const query = async (effective, known) => {
    await page.getByLabel('Effective time (UTC)').fill(utc(effective))
    await page.getByLabel('Known time (UTC)').fill(utc(known))
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  const download = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      screen.getByRole('button', { name: 'Download total-return rankings CSV' }).click(),
    ])
    expect(file.suggestedFilename()).toBe('universe-total-return-rankings.csv')
    return readFile(await file.path(), 'utf8')
  }
  await query('14:05:00', '14:05:00')
  expect(await ranks()).toEqual([['1', 'ALFA-001', '1%']])
  await query('14:10:00', '14:11:59')
  expect(await ranks()).toEqual([['1', 'ALFA-001', '2%'], ['Unranked', 'BETA-001', 'Unavailable']])
  await expect(table.getByRole('row', { name: /BETA-001/ })).toContainText('Missing target close')
  await query('14:10:00', '14:12:00')
  expect(await ranks()).toEqual([['1', 'BETA-001', '13%'], ['2', 'ALFA-001', '2%']])
  const original = await download()
  expect(original).toContain('gross_total_return_percent,linked_index')
  expect(original).toContain('13,113,50,2025-06-02T14:00:00Z,28,2025-06-02T14:12:00Z,1,1,')
  await query('14:10:00', '14:16:00')
  expect(await ranks()).toEqual([['1', 'ALFA-001', '2%'], ['1', 'BETA-001', '2%']])
  await query('14:10:00', '14:18:00')
  expect(await ranks()).toEqual([['1', 'BETA-001', '4%'], ['2', 'ALFA-001', '2%']])
  await query('14:20:00', '14:24:59')
  expect(await ranks()).toEqual([['1', 'BETA-001', '11.207921%'], ['2', 'ALFA-001', '4%']])
  await query('14:20:00', '14:25:00')
  expect(await ranks()).toEqual([['1', 'BETA-001', '11.207921%']])
  await query('14:30:00', '14:34:59')
  await expect(table.getByRole('row', { name: /BETA-001/ })).toContainText('Missing intermediate close · ' + utc('14:25:00'))
  await query('14:30:00', '14:35:00')
  await expect(table).toHaveCount(0)
  await query('14:45:00', '14:45:00')
  await expect(table.getByRole('row', { name: /BETA-002/ })).toContainText('Missing baseline close')
  await query('14:10:00', '14:12:00')
  expect(await download()).toBe(original)
})

test('uploaded gross return evidence requires permission before its CSV is enabled', async ({ page }) => {
  await page.goto('/')
  const screen = await openDemo(page)
  await page.getByLabel('Effective time (UTC)').fill(utc('14:10:00'))
  await page.getByLabel('Known time (UTC)').fill(utc('14:12:00'))
  await page.getByRole('button', { name: 'Run as-of query' }).click()
  await screen.getByText('Gross total-return ranking', { exact: true }).click()
  const upload = async (kind, label) => {
    const name = 'synthetic-universe-total-return-' + kind + '.csv'
    const buffer = await readFile(new URL('../../../crates/core/tests/fixtures/' + name, import.meta.url))
    await screen.getByLabel(label).setInputFiles({ name, mimeType: 'text/csv', buffer })
  }
  await upload('prices', 'Total-return raw closes CSV')
  await upload('calendar', 'Total-return calendar CSV')
  await upload('splits', 'Universe split reports CSV')
  await upload('dividends', 'Universe dividend reports CSV')
  await screen.getByLabel('The closes are raw', { exact: false }).check()
  const apply = screen.getByRole('button', { name: 'Apply total-return sources' })
  await apply.click()
  const table = screen.getByRole('table', { name: 'Universe total-return rankings' })
  await expect(table.getByRole('row', { name: /BETA-001/ })).toContainText('13%')
  const exportCsv = screen.getByRole('button', { name: 'Download total-return rankings CSV' })
  await expect(exportCsv).toBeDisabled()
  await screen.getByLabel('I may redistribute the evidence from every selected source.').check()
  await apply.click()
  await expect(exportCsv).toBeEnabled()
  await screen.getByLabel('Total-return baseline (UTC)').fill(utc('14:00:01'))
  await apply.click()
  await expect(screen.getByRole('alert')).toContainText(/exact session close/i)
  await expect(table.getByRole('row', { name: /BETA-001/ })).toContainText('13%')
})
