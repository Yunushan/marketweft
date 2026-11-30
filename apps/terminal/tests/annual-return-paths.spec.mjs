import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const fixture = new URL('../../../crates/core/tests/fixtures/synthetic-monthly-seasonality.csv', import.meta.url)

test('annual return paths share a December baseline and retain missing monthly gaps offline', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'ANNUALPATHS', await readFile(fixture, 'utf8'))
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'ANNUALPATHS')

  const baseline = await downloadWorkspace(page)
  const mode = page.getByRole('combobox', { name: 'Primary chart type', exact: true })
  await mode.selectOption('annual-return-paths')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const chart = primary.getByRole('region', { name: 'Annual return paths chart', exact: true })
  const evidence = chart.getByRole('table', { name: 'Annual return path evidence', exact: true })
  const row = month => evidence.getByRole('row').filter({ has: page.getByRole('rowheader', { name: month, exact: true }) })
  const cutoff = primary.getByRole('form', { name: 'Annual return paths history cutoff', exact: true })
  const years = chart.getByRole('form', { name: 'Annual path year range', exact: true })
  const selected = chart.getByRole('combobox', { name: 'Evidence year', exact: true })
  const exportButton = chart.getByRole('button', { name: 'Download annual return paths CSV', exact: true })
  async function known(value) {
    await cutoff.getByLabel('Known through (UTC)').fill(value)
    await cutoff.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  }
  async function download() {
    const [result] = await Promise.all([page.waitForEvent('download'), exportButton.click()])
    return readFile(await result.path(), 'utf8')
  }

  await years.getByLabel('First UTC year').fill('2023')
  await years.getByLabel('Last UTC year').fill('2026')
  await years.getByRole('button', { name: 'Apply years', exact: true }).click()
  await known('2025-02-28T23:59:58Z')
  await expect(chart.getByRole('status')).toHaveText('Plotted closes 6 · Missing completed months 19 · Pending months 23')
  await selected.selectOption('2023')
  await expect(row('February').getByRole('cell').nth(1)).toHaveText('21%')
  await expect(row('February')).toContainText('2022-12-30T16:00:00Z')
  const early = await download()
  expect(early).toContain('2025-02-28T23:59:58Z,2023,2,complete,21,2022-12-30T16:00:00Z,100,2023-02-28T16:00:00Z,121')
  await selected.selectOption('2024')
  await expect(row('February').getByRole('cell').first()).toHaveText('Missing')
  await expect(row('December').getByRole('cell').nth(1)).toHaveText('0%')
  const plot = chart.getByRole('img', { name: 'Year-to-date return paths aligned by UTC calendar month', exact: true })
  const hasFocusedColor = x => plot.evaluate((canvas, column) => {
    const pixels = canvas.getContext('2d').getImageData(column, 0, 1, canvas.height).data
    return pixels.some((value, index) => index % 4 === 0 &&
      value === 105 && pixels[index + 1] === 201 && pixels[index + 2] === 182 && pixels[index + 3] === 255)
  }, x)
  await expect.poll(() => hasFocusedColor(8)).toBe(true)
  expect(await hasFocusedColor(320)).toBe(false)

  await selected.selectOption('2025')
  await expect(row('February').getByRole('cell').first()).toHaveText('Pending')
  await expect(row('February')).toContainText('2025-02-28T16:00:00Z')
  await known('2025-02-28T23:59:59Z')
  await expect(row('February').getByRole('cell').nth(1)).toHaveText('-10%')
  expect(await download()).toContain('2025-02-28T23:59:59Z,2025,2,complete,-10,2024-12-31T16:00:00Z,100,2025-02-28T16:00:00Z,90')
  await known('2026-03-01T00:00:00Z')
  await selected.selectOption('2026')
  await expect(row('January').getByRole('cell').nth(1)).toHaveText('0%')
  await expect(row('February').getByRole('cell').nth(1)).toHaveText('5%')
  await known('2025-02-28T23:59:58Z')
  expect(await download()).toBe(early)

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(115)
  expect(saved.manifest.preferences.chartTypes.primary).toBe('annual-return-paths')
  for (const backup of [baseline, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(mode).toHaveValue(backup === baseline ? 'candles' : 'annual-return-paths')
  }
  await page.reload()
  await expect(mode).toHaveValue('annual-return-paths')
  await expect(row('January').getByRole('cell').nth(1)).toHaveText('0%')
})

test('annual return evidence remains available when redistribution is restricted', async ({ page }) => {
  await page.goto('/')
  await openImport(page, 'LOCALYEARPATHS', await readFile(fixture, 'utf8'))
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('restricted')
  await submitImport(page, 'LOCALYEARPATHS')
  await page.getByRole('combobox', { name: 'Primary chart type', exact: true }).selectOption('annual-return-paths')
  const chart = page.getByRole('region', { name: 'Annual return paths chart', exact: true })
  await chart.getByRole('combobox', { name: 'Evidence year', exact: true }).selectOption('2023')
  await expect(chart.getByRole('table').getByRole('row', { name: /February/ })).toContainText('21%')
  await chart.getByRole('button', { name: 'Download annual return paths CSV', exact: true }).click()
  await expect(chart.getByRole('alert')).toHaveText('Annual return paths CSV export requires a granted redistribution permission.')
})
