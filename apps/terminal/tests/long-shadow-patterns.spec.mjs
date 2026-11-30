import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { openImport, submitImport } from './catalog-fixtures.mjs'

test('long-shadow patterns disclose on shortened session close and export exact trend evidence offline', async ({ page, context }) => {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-long-shadow-' + name + '.csv', import.meta.url), 'utf8')
  const [csv, calendar] = await Promise.all([fixture('patterns'), fixture('sessions')])
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'LONGSHADOW', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  for (const right of ['Display', 'Automated use', 'Storage', 'Redistribution']) {
    await dialog.getByRole('combobox', { name: right, exact: true }).selectOption('granted')
  }
  await submitImport(page, 'LONGSHADOW')
  await page.getByRole('button', { name: 'Historical replay', exact: true }).click()
  await page.getByLabel('Session calendar CSV', { exact: true }).setInputFiles({
    name: 'long-shadow-sessions.csv', mimeType: 'text/csv', buffer: Buffer.from(calendar),
  })
  await page.getByLabel('Bar interval in seconds', { exact: true }).fill('60')
  await page.getByRole('button', { name: 'Start replay', exact: true }).click()
  await page.getByText('Candlestick patterns', { exact: true }).click()
  const patternSet = page.getByRole('combobox', { name: 'Pattern set', exact: true })
  await expect(patternSet).toHaveValue('classic')
  await patternSet.selectOption('long-shadow')
  const scan = page.getByRole('button', { name: 'Scan observed candles', exact: true })
  const next = page.getByRole('button', { name: 'Next event', exact: true })
  const previous = page.getByRole('button', { name: 'Previous event', exact: true })
  const table = page.getByRole('table', { name: 'Observed candlestick patterns', exact: true })
  const statuses = table.locator('tbody tr td:first-child')
  const advance = async count => {
    for (let index = 0; index < count; index++) await next.click()
    await scan.click()
  }

  await advance(4)
  await expect(page.getByText('0 patterns through 2025-06-09T14:03:00Z.', { exact: true })).toBeVisible()
  await advance(1)
  await expect(table.locator('tbody td')).toHaveText(['Hammer', '2025-06-09T14:03:00Z', '2025-06-09T14:04:00Z'])
  await advance(17)
  await expect(statuses).toHaveText(['Inverted Hammer', 'Hanging Man', 'Hammer'])
  await advance(1)
  await expect(statuses).toHaveText(['Shooting Star', 'Inverted Hammer', 'Hanging Man', 'Hammer'])
  await expect(table.locator('tbody tr').first().getByRole('cell')).toHaveText([
    'Shooting Star', '2025-06-12T14:03:00Z', '2025-06-12T14:03:40Z',
  ])
  const rule = page.getByRole('combobox', { name: 'Pattern alert rule', exact: true })
  await expect(rule.locator('option')).toHaveText(['Hammer', 'Hanging Man', 'Inverted Hammer', 'Shooting Star'])
  await rule.selectOption('shooting-star')
  const save = page.getByRole('button', { name: 'Save pattern alerts', exact: true })
  await save.click()
  await expect(page.getByText('1 new pattern alert saved.', { exact: true })).toBeVisible()
  await previous.click()
  await scan.click()
  await expect(statuses).toHaveCount(3)
  await expect(save).toBeDisabled()
  while (await next.isEnabled()) await next.click()
  await scan.click()
  await expect(statuses).toHaveCount(4)

  await page.reload()
  await page.getByRole('button', { name: 'Historical replay', exact: true }).click()
  await page.getByRole('button', { name: 'Open replay alerts', exact: true }).click()
  const saved = page.getByRole('table', { name: 'Saved alerts', exact: true }).getByRole('row', { name: /Shooting Star/ })
  await saved.getByText('Show evidence', { exact: true }).click()
  for (const label of ['Trend bar 1 OHLCV', 'Trend bar 2 OHLCV', 'Trend bar 3 OHLCV', 'Current OHLCV'])
    await expect(saved.getByText(label, { exact: true })).toBeVisible()
  const [download] = await Promise.all([
    page.waitForEvent('download'), saved.getByRole('button', { name: 'Download webhook event', exact: true }).click(),
  ])
  const event = JSON.parse(await readFile(await download.path(), 'utf8'))
  expect(event.data.rule.pattern).toBe('shooting-star')
  expect(event.observed_at).toBe('2025-06-12T14:03:40Z')
  expect(event.data.current.ticks).toEqual({
    open: -4000000, high: -2000000, low: -5250000, close: -5000000, volume: 2000000,
  })
  expect(event.data.trend.map(bar => bar.ticks.close)).toEqual([-6000000, -5000000, -4000000])
  expect(event.data.trend.map(bar => bar.observedAt)).toEqual([
    event.data.trend[1].measuredAt, event.data.trend[2].measuredAt, event.data.current.measuredAt,
  ])
})
