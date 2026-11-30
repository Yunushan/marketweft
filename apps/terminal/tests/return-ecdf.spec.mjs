import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const fixture = new URL('../../../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url)

test('cumulative return distribution preserves exact jumps and rewind offline', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'RETURNSTEPS', await readFile(fixture, 'utf8'))
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'RETURNSTEPS')

  const baseline = await downloadWorkspace(page)
  const mode = page.getByRole('combobox', { name: 'Primary chart type', exact: true })
  await mode.selectOption('return-ecdf')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const chart = primary.getByRole('region', { name: 'Cumulative return distribution chart', exact: true })
  const results = chart.getByRole('table', { name: 'Cumulative return evidence', exact: true })
  const cutoff = primary.getByRole('form', { name: 'Cumulative return distribution history cutoff', exact: true })
  const exportButton = chart.getByRole('button', { name: 'Download cumulative return CSV', exact: true })
  async function known(minute) {
    await cutoff.getByLabel('Known through (UTC)').fill('2025-06-05T14:' + minute + ':00Z')
    await cutoff.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  }
  async function download() {
    const [result] = await Promise.all([page.waitForEvent('download'), exportButton.click()])
    return readFile(await result.path(), 'utf8')
  }

  await known('04')
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 4 · Unavailable pairs 0 · Unchanged 1')
  await expect(results.getByRole('row').nth(1)).toContainText('1 / 4 · 25%')
  const early = await download()
  expect(early).toContain('2025-06-05T14:04:00Z,,4,0,1,-1,-1000000,100000000,1,1,2025-06-05T14:01:00Z,2025-06-05T14:01:00Z')
  await known('12')
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 8 · Unavailable pairs 2 · Unchanged 1')
  const first = results.getByRole('row').nth(1)
  await expect(first).toContainText('-3.921569%')
  await expect(first).toContainText('1 / 8 · 12.5%')
  await expect(results.getByRole('row').last()).toContainText('8 / 8 · 100%')
  const close = first.getByRole('button', { name: '2025-06-05T14:09:00Z', exact: true })
  await close.click()
  await expect(close).toHaveAttribute('aria-pressed', 'true')
  const plot = chart.getByRole('img', { name: 'Cumulative share at or below each observed return', exact: true })
  await expect.poll(() => plot.evaluate(canvas => [...canvas.getContext('2d').getImageData(24, 183, 1, 1).data]))
    .toEqual([255, 218, 135, 255])
  expect(await download()).toContain('2025-06-05T14:12:00Z,,8,2,1,-3.921569,-4000000,102000000,1,1,2025-06-05T14:09:00Z,2025-06-05T14:09:00Z')
  await known('04')
  expect(await download()).toBe(early)

  await primary.getByText('Timeframe', { exact: true }).click()
  const timeframe = primary.getByRole('form', { name: 'Fixed-duration timeframe', exact: true })
  await timeframe.getByLabel('Source interval (seconds)').fill('60')
  await timeframe.getByLabel('Target interval (seconds)').fill('120')
  await timeframe.getByRole('button', { name: 'Apply timeframe', exact: true }).click()
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 1 · Unavailable pairs 0 · Unchanged 0')
  await expect(results.getByRole('row').nth(1)).toContainText('1 / 1 · 100%')
  await known('03')
  await expect(exportButton).toBeDisabled()
  await known('10')
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 1 · Unavailable pairs 3 · Unchanged 0')

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(110)
  expect(saved.manifest.preferences.chartTypes.primary).toBe('return-ecdf')
  for (const backup of [baseline, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(mode).toHaveValue(backup === baseline ? 'candles' : 'return-ecdf')
  }
  await page.reload()
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 8 · Unavailable pairs 2 · Unchanged 1')
})

test('equal exact returns share one jump and restricted records cannot be exported', async ({ page }) => {
  const prices = [100, 110, 121, 0, 50, 55, 0, 200, 220, 220]
  const csv = ['time,open,high,low,close,volume', ...prices.map((price, index) => [
    '2025-06-05T14:' + String(index).padStart(2, '0') + ':00Z', price, price, price, price, 1,
  ].join(','))].join('\n') + '\n'
  await page.goto('/')
  await openImport(page, 'TIEDRETURNS', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('restricted')
  await submitImport(page, 'TIEDRETURNS')
  await page.getByRole('combobox', { name: 'Primary chart type', exact: true }).selectOption('return-ecdf')
  const chart = page.getByRole('region', { name: 'Cumulative return distribution chart', exact: true })
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 5 · Unavailable pairs 4 · Unchanged 1')
  const body = chart.getByRole('table').locator('tbody')
  await expect(body.getByRole('row')).toHaveCount(2)
  await expect(body.getByRole('row').last()).toContainText('5 / 5 · 100%')
  await expect(body.getByRole('row').last().getByRole('cell').first()).toHaveText('4')
  await expect(body.getByRole('row').last()).toContainText('2025-06-05T14:01:00Z')
  await expect(body.getByRole('row').last()).toContainText('2025-06-05T14:08:00Z')
  await chart.getByRole('button', { name: 'Download cumulative return CSV', exact: true }).click()
  await expect(chart.getByRole('alert')).toHaveText('Cumulative return CSV export requires a granted redistribution permission.')
})
