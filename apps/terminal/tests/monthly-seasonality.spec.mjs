import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const fixture = new URL('../../../crates/core/tests/fixtures/synthetic-monthly-seasonality.csv', import.meta.url)

test('monthly seasonality admits the next box sample at the exact UTC month close', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'SEASONALRETURN', await readFile(fixture, 'utf8'))
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'SEASONALRETURN')

  const baseline = await downloadWorkspace(page)
  const mode = page.getByRole('combobox', { name: 'Primary chart type', exact: true })
  await mode.selectOption('monthly-seasonality')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const chart = primary.getByRole('region', { name: 'Monthly seasonality chart', exact: true })
  const table = chart.getByRole('table', { name: 'Monthly seasonality evidence', exact: true })
  const row = month => table.getByRole('row').filter({ has: page.getByRole('button', { name: month, exact: true }) })
  const cutoff = primary.getByRole('form', { name: 'Monthly seasonality history cutoff', exact: true })
  const years = chart.getByRole('form', { name: 'Seasonality year range', exact: true })
  const exportButton = chart.getByRole('button', { name: 'Download monthly seasonality CSV', exact: true })
  const cells = month => row(month).getByRole('cell')
  async function known(value) {
    await cutoff.getByLabel('Known through (UTC)').fill(value)
    await cutoff.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  }
  async function applyYears(first, last) {
    await years.getByLabel('First UTC year').fill(first)
    await years.getByLabel('Last UTC year').fill(last)
    await years.getByRole('button', { name: 'Apply years', exact: true }).click()
  }
  async function download() {
    const [result] = await Promise.all([page.waitForEvent('download'), exportButton.click()])
    return readFile(await result.path(), 'utf8')
  }

  await applyYears('2023', '2026')
  await known('2025-02-01T00:00:00Z')
  await expect(chart.getByRole('status')).toHaveText('Observed returns 4 · Missing completed months 21 · Pending months 23')
  await expect(cells('January')).toHaveText(['-10%', '0%', '10%', '15%', '20%', '3', '0', '1', '2023–2025'])
  const early = await download()
  expect(early).toContain('2025-02-01T00:00:00Z,2023,2026,1,3,0,1,2023,2025,-10,0,10,15,20')

  await known('2026-01-31T23:59:58Z')
  await expect(cells('January')).toHaveText(['-10%', '0%', '10%', '15%', '20%', '3', '0', '1', '2023–2025'])
  await known('2026-01-31T23:59:59Z')
  await expect(cells('January')).toHaveText(['-10%', '-2.5%', '5%', '12.5%', '20%', '4', '0', '0', '2023–2026'])
  const january = row('January').getByRole('button', { name: 'January', exact: true })
  await january.click()
  await expect(january).toHaveAttribute('aria-pressed', 'true')
  const plot = chart.getByRole('img', { name: 'Completed monthly return boxes by calendar month', exact: true })
  await expect.poll(() => plot.evaluate(canvas => [...canvas.getContext('2d').getImageData(35, 130, 1, 1).data]))
    .toEqual([255, 218, 135, 255])
  expect(await download()).toContain('2026-01-31T23:59:59Z,2023,2026,1,4,0,0,2023,2026,-10,-2.5,5,12.5,20')
  await known('2026-03-01T00:00:00Z')
  await expect(cells('February')).toHaveText(['0%', '2.5%', '5%', '7.5%', '10%', '3', '1', '0', '2023–2026'])
  await expect(cells('March')).toHaveText(['—', '—', '—', '—', '—', '0', '3', '1', '—'])
  await known('2025-02-01T00:00:00Z')
  expect(await download()).toBe(early)

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(114)
  expect(saved.manifest.preferences.chartTypes.primary).toBe('monthly-seasonality')
  for (const backup of [baseline, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(mode).toHaveValue(backup === baseline ? 'candles' : 'monthly-seasonality')
  }
  await page.reload()
  await expect(mode).toHaveValue('monthly-seasonality')
  await applyYears('2023', '2026')
  await expect(cells('January').nth(2)).toHaveText('5%')
})

test('monthly seasonality keeps the complete sample visible with restricted export', async ({ page }) => {
  await page.goto('/')
  await openImport(page, 'RESTRICTEDSEASONAL', await readFile(fixture, 'utf8'))
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('restricted')
  await submitImport(page, 'RESTRICTEDSEASONAL')
  await page.getByRole('combobox', { name: 'Primary chart type', exact: true }).selectOption('monthly-seasonality')
  const chart = page.getByRole('region', { name: 'Monthly seasonality chart', exact: true })
  await expect(chart.getByRole('table').getByRole('row', { name: /January/ })).toContainText('5%')
  await page.setViewportSize({ width: 390, height: 844 })
  const bounds = await chart.getByRole('img').boundingBox()
  expect(bounds.x + bounds.width).toBeLessThanOrEqual(390)
  await chart.getByRole('button', { name: 'Download monthly seasonality CSV', exact: true }).click()
  await expect(chart.getByRole('alert')).toHaveText('Monthly seasonality CSV export requires a granted redistribution permission.')
})
