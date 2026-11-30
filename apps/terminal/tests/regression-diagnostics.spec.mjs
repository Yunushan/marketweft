import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const fit = 'Regression R²'
const residual = 'Regression Residual Standard Deviation'
const legend = (pane, name) => pane.getByRole('group', { name, exact: true })

test('regression diagnostics preserve signed closes, flat variance, exact cutoffs and independent pane periods offline', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'FITDIAGNOSTICS', source)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'FITDIAGNOSTICS')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:FITDIAGNOSTICS')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const original = await downloadWorkspace(page)

  await page.getByRole('button', { name: /Indicators/ }).click()
  for (const [pane, name, period] of [['Primary', fit, '3'], ['Primary', residual, '3'], ['Comparison', residual, '4']]) {
    const form = page.getByRole('form', { name: pane + ' chart ' + name, exact: true })
    await form.getByRole('checkbox', { name: 'Show ' + name, exact: true }).check()
    await form.getByLabel(name + ' period (bars)', { exact: true }).fill(period)
    await form.getByRole('button', { name: 'Apply ' + name, exact: true }).click()
  }
  await page.keyboard.press('Escape')
  await expect(legend(primary, fit)).toHaveText(fit + ' 3 100%')
  await expect(legend(primary, residual)).toHaveText(residual + ' 3 0')
  await expect(legend(comparison, residual)).toHaveText(residual + ' 4 0.387298')

  await page.getByLabel('Primary chart type').selectOption('confirmed-swings')
  async function cutoff(second, rSquared, stddev) {
    await primary.getByLabel('Known through (UTC)').fill('2025-06-05T' + second + 'Z')
    await primary.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
    await expect(legend(primary, fit)).toHaveText(fit + ' 3 ' + rSquared)
    await expect(legend(primary, residual)).toHaveText(residual + ' 3 ' + stddev)
    await expect(legend(comparison, residual)).toHaveText(residual + ' 4 0.387298')
  }
  async function exportAnalysis() {
    if (!await primary.getByLabel('Contents').isVisible()) await primary.getByText('Export CSV', { exact: true }).click()
    await primary.getByLabel('Contents').selectOption('analysis')
    const [file] = await Promise.all([
      page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
    ])
    return readFile(await file.path(), 'utf8')
  }
  await cutoff('14:06:59', '0%', '3.265986')
  const early = await exportAnalysis()
  await cutoff('14:07:00', '99.324324%', '0.408248')
  const [header, ...rows] = (await exportAnalysis()).trimEnd().split(/\r?\n/)
  const columns = ['regression_r_squared_3', 'regression_residual_stddev_3'].map(key => header.split(',').indexOf(key))
  expect(columns.every(index => index > 0)).toBe(true)
  expect(rows.map(row => columns.map(index => row.split(',')[index]))).toEqual([
    ['', ''], ['', ''], ['', '0'], ['75', '0.816497'], ['25', '2.44949'], ['0', '3.265986'], ['99.324324', '0.408248'],
  ])
  await cutoff('14:06:59', '0%', '3.265986')
  expect(await exportAnalysis()).toBe(early)
  await page.getByLabel('Primary chart type').selectOption('candles')

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(121)
  expect(saved.manifest.series).toEqual(original.manifest.series)
  expect(saved.manifest.preferences.studies.primary.regression_r_squared).toEqual({ enabled: true, period: 3 })
  expect(saved.manifest.preferences.studies.primary.regression_residual_stddev).toEqual({ enabled: true, period: 3 })
  expect(saved.manifest.preferences.studies.comparison.regression_residual_stddev).toEqual({ enabled: true, period: 4 })
  for (const backup of [original, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === original) await expect(legend(primary, fit)).toHaveCount(0)
    else await expect(legend(primary, fit)).toHaveText(fit + ' 3 100%')
  }
  await page.reload()
  await expect(legend(primary, fit)).toHaveText(fit + ' 3 100%')
  await expect(legend(primary, residual)).toHaveText(residual + ' 3 0')
  await expect(legend(comparison, residual)).toHaveText(residual + ' 4 0.387298')
})
