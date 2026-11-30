import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const fixture = new URL('../../../crates/core/tests/fixtures/synthetic-drawdown-episodes.csv', import.meta.url)

test('drawdown episodes replay peak, trough, interruption and exact recovery offline', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'EPISODEREPLAY', await readFile(fixture, 'utf8'))
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'EPISODEREPLAY')

  const baseline = await downloadWorkspace(page)
  const mode = page.getByRole('combobox', { name: 'Primary chart type', exact: true })
  await mode.selectOption('drawdown-episodes')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const chart = primary.getByRole('region', { name: 'Drawdown episodes chart', exact: true })
  const table = chart.getByRole('table', { name: 'Drawdown episode evidence', exact: true })
  const cutoff = primary.getByRole('form', { name: 'Drawdown episode history cutoff', exact: true })
  const exportButton = chart.getByRole('button', { name: 'Download drawdown episodes CSV', exact: true })
  async function known(minute) {
    await cutoff.getByLabel('Known through (UTC)').fill('2025-06-16T14:' + minute + ':00Z')
    await cutoff.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  }
  async function download() {
    const [result] = await Promise.all([page.waitForEvent('download'), exportButton.click()])
    return readFile(await result.path(), 'utf8')
  }

  await known('05')
  await expect(chart.getByRole('status')).toHaveText('Recovered 0 · Open 1 · Interrupted 0 · Unavailable closes 0')
  const initial = await download()
  expect(initial).toContain('2025-06-16T14:05:00Z,,0,open,-8,240,2025-06-16T14:01:00Z,100,2025-06-16T14:04:00Z,92,2025-06-16T14:05:00Z,92')
  await known('06')
  await expect(chart.getByRole('status')).toHaveText('Recovered 1 · Open 0 · Interrupted 0 · Unavailable closes 0')
  expect(await download()).toContain('2025-06-16T14:06:00Z,,0,recovered,-8,300,2025-06-16T14:01:00Z,100,2025-06-16T14:04:00Z,92,2025-06-16T14:06:00Z,100')

  await known('14')
  await expect(chart.getByRole('status')).toHaveText('Recovered 2 · Open 1 · Interrupted 1 · Unavailable closes 1')
  const interrupted = table.getByRole('row', { name: /Interrupted/ })
  await expect(interrupted).toContainText('-100%')
  await expect(interrupted).toContainText('120 s')
  const end = interrupted.getByRole('button', { name: '2025-06-16T14:08:00Z', exact: true })
  await end.click()
  await expect(end).toHaveAttribute('aria-pressed', 'true')
  const plot = chart.getByRole('img', { name: 'Drawdown depth against observed duration', exact: true })
  await expect.poll(() => plot.evaluate(canvas => [...canvas.getContext('2d').getImageData(258, 208, 1, 1).data]))
    .toEqual([218, 146, 127, 255])
  const later = await download()
  expect(later).toContain(',1,interrupted,-100,120,2025-06-16T14:06:00Z,100,2025-06-16T14:08:00Z,0,2025-06-16T14:08:00Z,0')
  expect(later).toContain(',1,open,-7.619048,120,2025-06-16T14:12:00Z,105,2025-06-16T14:14:00Z,97,2025-06-16T14:14:00Z,97')
  await known('05')
  expect(await download()).toBe(initial)

  await primary.getByText('Timeframe', { exact: true }).click()
  const timeframe = primary.getByRole('form', { name: 'Fixed-duration timeframe', exact: true })
  await timeframe.getByLabel('Source interval (seconds)').fill('60')
  await timeframe.getByLabel('Target interval (seconds)').fill('120')
  await timeframe.getByRole('button', { name: 'Apply timeframe', exact: true }).click()
  await known('14')
  await expect(chart.getByRole('status')).toHaveText('Recovered 0 · Open 0 · Interrupted 0 · Unavailable closes 3')
  await expect(exportButton).toBeDisabled()

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(113)
  expect(saved.manifest.preferences.chartTypes.primary).toBe('drawdown-episodes')
  for (const backup of [baseline, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(mode).toHaveValue(backup === baseline ? 'candles' : 'drawdown-episodes')
  }
  await page.reload()
  await expect(chart.getByRole('status')).toHaveText('Recovered 3 · Open 0 · Interrupted 1 · Unavailable closes 1')
})

test('drawdown episode evidence stays visible for restricted source data', async ({ page }) => {
  await page.goto('/')
  await openImport(page, 'RESTRICTEDEPISODES', await readFile(fixture, 'utf8'))
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('restricted')
  await submitImport(page, 'RESTRICTEDEPISODES')
  await page.getByRole('combobox', { name: 'Primary chart type', exact: true }).selectOption('drawdown-episodes')
  const chart = page.getByRole('region', { name: 'Drawdown episodes chart', exact: true })
  await expect(chart.getByRole('table').getByRole('row', { name: /Interrupted/ })).toBeVisible()
  await chart.getByRole('button', { name: 'Download drawdown episodes CSV', exact: true }).click()
  await expect(chart.getByRole('alert')).toHaveText('Drawdown episode CSV export requires a granted redistribution permission.')
})
