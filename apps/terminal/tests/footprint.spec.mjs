import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { catalogContents } from './catalog-fixtures.mjs'

const utc = seconds => new Date(seconds * 1000).toISOString().replace('.000Z', 'Z')

test('recorded trade markouts expose causal horizon evidence and exact half ticks offline', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  const original = await catalogContents(page)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Recorded footprint' }).click()
  await page.getByText('Classify trade sides from recorded quotes', { exact: true }).click()
  const view = page.getByRole('region', { name: 'Recorded trade classification' })
  await view.getByRole('button', { name: 'Load markout demo', exact: true }).click()
  const table = view.getByRole('table', { name: 'Classified trades', exact: true })
  const trade = sequence => table.getByRole('rowheader', { name: String(sequence), exact: true }).locator('..')
  await expect(trade(9007199254740994n)).toContainText('1.0000005')
  await expect(trade(9007199254740995n)).toContainText('0.0000005')
  await expect(trade(9007199254740998n)).toContainText('-1.5000005')
  await expect(trade(9007199254740997n)).toContainText('Unsynchronized depth')
  await expect(trade(9007199254741000n)).toContainText('Unknown trade side')
  await expect(trade(9007199254741003n)).toContainText('Stale best quote')

  async function setCutoff(second) {
    await view.getByLabel('Classification known through (UTC)').fill('2025-06-02T14:00:' + second + 'Z')
    await view.getByRole('button', { name: 'Run trade markouts', exact: true }).click()
  }
  async function audit() {
    const pending = page.waitForEvent('download')
    await view.getByRole('button', { name: 'Download markout audit', exact: true }).click()
    const file = await pending
    expect(file.suggestedFilename()).toBe('recorded-trade-markouts.csv')
    return readFile(await file.path(), 'utf8')
  }
  await setCutoff('02')
  await expect(trade(9007199254740994n)).toContainText('Horizon pending')
  await expect(trade(9007199254740998n)).toHaveCount(0)
  await setCutoff('04')
  const earlier = await audit()
  await expect(trade(9007199254740995n)).toContainText('0.0000005')
  await setCutoff('06')
  const later = await audit()
  const [header, ...lines] = later.trimEnd().split('\r\n').map(line => line.split(','))
  const fields = ['trade_sequence', 'markout_status', 'markout_per_unit', 'horizon_book_sequence', 'horizon_book_event_utc', 'horizon_book_observed_utc']
  expect(lines.map(line => fields.map(field => line[header.indexOf(field)]))).toEqual([
    ['9007199254740993', 'no-depth', '', '', '', ''],
    ['9007199254740994', 'available', '1.0000005', '101', '2025-06-02T14:00:03Z', '2025-06-02T14:00:03Z'],
    ['9007199254740995', 'available', '0.0000005', '101', '2025-06-02T14:00:03Z', '2025-06-02T14:00:03Z'],
    ['9007199254740996', 'available', '0', '102', '2025-06-02T14:00:04Z', '2025-06-02T14:00:06Z'],
    ['9007199254740997', 'pending', '', '', '', ''],
    ['9007199254740998', 'available', '-1.5000005', '101', '2025-06-02T14:00:03Z', '2025-06-02T14:00:03Z'],
  ])
  await setCutoff('04')
  expect(await audit()).toBe(earlier)
  expect(await catalogContents(page)).toEqual(original)
})

test('trade-side classification retains quote evidence and plots only the known trade set offline', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  const original = await catalogContents(page)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Recorded footprint' }).click()
  await page.getByText('Classify trade sides from recorded quotes', { exact: true }).click()
  const view = page.getByRole('region', { name: 'Recorded trade classification' })
  await view.getByRole('button', { name: 'Load classification demo' }).click()
  const classified = view.getByRole('table', { name: 'Classified trades' })
  const row = sequence => classified.getByRole('rowheader', { name: sequence, exact: true }).locator('..')
  await expect(classified.locator('tbody tr')).toHaveCount(12)
  await expect(row('9007199254740995')).toContainText('Inferred from midpoint')
  await expect(row('9007199254740995')).toContainText('9007199254740993')
  await expect(row('9007199254740996')).toContainText('At midpoint')
  await expect(row('9007199254740998')).toContainText('Unsynchronized depth')
  await expect(row('9007199254740999')).toContainText('Source reported')
  await expect(row('9007199254741002')).toContainText('Locked quote')
  const download = async () => {
    const pending = page.waitForEvent('download')
    await view.getByRole('button', { name: 'Download classification audit' }).click()
    const saved = await pending
    expect(saved.suggestedFilename()).toBe('recorded-trade-classification.csv')
    return readFile(await saved.path(), 'utf8')
  }
  const originalAudit = await download()
  expect(originalAudit).toContain(',100.25,9007199254740994,2025-06-02T14:00:00Z,2025-06-02T14:00:03Z')
  expect(originalAudit).toContain(',unsynchronized-depth,sequence-gap,9007199254740995,9007199254740996,')
  const run = async known => {
    await view.getByLabel('Classification known through (UTC)').fill('2025-06-02T14:00:' + known + 'Z')
    await view.getByRole('button', { name: 'Classify trades', exact: true }).click()
  }
  await run('07')
  await expect(classified.locator('tbody tr')).toHaveCount(7)
  await expect(row('9007199254741000')).toHaveCount(0)
  const plot = view.getByRole('button', { name: 'Plot classified trades' })
  await plot.click()
  const footprint = page.getByRole('region', { name: 'Footprint and cumulative delta' })
  const value = name => footprint.getByText(name, { exact: true }).locator('..').getByRole('definition')
  await expect(value('Cumulative delta')).toHaveText('-4.500001')
  await run('13')
  expect(await download()).toBe(originalAudit)
  await plot.click()
  await expect(value('Cumulative delta')).toHaveText('0.499999')
  await expect(value('Unknown volume')).toHaveText('7.75')
  await page.setViewportSize({ width: 360, height: 800 })
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(360)
  expect(await catalogContents(page)).toEqual(original)
})

test('recorded footprint reconciles late trades, unknown volume and exact cumulative delta offline', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  const original = await catalogContents(page)
  await context.setOffline(true)
  await page.getByRole('button', { name: 'Recorded footprint' }).click()
  await expect(page.getByRole('heading', { name: 'Recorded footprint' })).toBeFocused()
  await page.getByRole('button', { name: 'Load footprint demo' }).click()
  const report = page.getByRole('region', { name: 'Footprint and cumulative delta' })
  const chart = report.getByRole('img', { name: /Cumulative volume delta by UTC bucket/ })
  const definition = name => report.locator('dt').filter({ hasText: new RegExp('^' + name + '$') })
    .locator('..').getByRole('definition')
  const rows = report.getByRole('table', { name: 'Footprint price bins' })
  const next = report.getByRole('button', { name: 'Next bucket' })
  const run = async known => {
    await page.getByLabel('Footprint known time (UTC)').fill(utc(known))
    await page.getByRole('button', { name: 'Query footprint' }).click()
  }
  const download = async () => {
    const pending = page.waitForEvent('download')
    await report.getByRole('button', { name: 'Download footprint' }).click()
    const saved = await pending
    expect(saved.suggestedFilename()).toBe('recorded-footprint.csv')
    return (await readFile(await saved.path(), 'utf8')).trimEnd().split('\r\n')
  }

  await page.getByLabel('Execution through (UTC)').fill(utc(60))
  await run(-1)
  await expect(report.getByText('No trades match these execution and observation cutoffs.')).toBeVisible()
  await run(60)
  await expect(chart).toBeVisible()
  await expect(rows.getByRole('rowheader', { name: '-0.5', exact: true })).toBeVisible()
  await expect(definition('Cumulative delta')).toHaveText('1.25')
  await next.click()
  await expect(definition('Unknown volume')).toHaveText('3')
  await expect(definition('Cumulative delta')).toHaveText('1')
  await next.click()
  await expect(definition('Cumulative delta')).toHaveText('-1')
  const earlier = await download()

  await run(61)
  await expect(definition('Cumulative delta')).toHaveText('1.15')
  await next.click()
  const positive = rows.locator('tbody tr').filter({
    has: page.getByRole('rowheader', { name: '100.5', exact: true }),
  })
  await expect(positive).toContainText('10.000001')
  await expect(positive).toContainText('13.000001')
  await next.click()
  await expect(definition('Cumulative delta')).toHaveText('8.900001')
  const known = await download()
  expect(known).toHaveLength(5)
  expect(known[1]).toBe(
    '"NASDAQ:NVDA","Synthetic aggressor trades",60,0.5,1969-12-31T23:59:59Z,1970-01-01T00:01:00Z,1970-01-01T00:01:01Z,1969-12-31T23:59:00Z,1970-01-01T00:00:00Z,1970-01-01T00:01:01Z,9007199254740993,9007199254740997,1.15,-0.5,0,1.25,0.1,0,1.35,1.15,2',
  )
  await run(65)
  await next.click()
  await next.click()
  await expect(definition('Cumulative delta')).toHaveText('8.900001')
  await run(60)
  expect(await download()).toEqual(earlier)

  await page.getByLabel('Price increment').fill('0.0000001')
  await page.getByRole('button', { name: 'Query footprint' }).click()
  await expect(page.getByRole('alert')).toContainText('up to six fractional digits')
  expect(await download()).toEqual(earlier)
  await page.setViewportSize({ width: 360, height: 800 })
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(360)
  await page.getByRole('button', { name: 'Return to workspace' }).click()
  await expect(page.getByRole('button', { name: 'Recorded footprint' })).toBeFocused()
  expect(await catalogContents(page)).toEqual(original)
})
