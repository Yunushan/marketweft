import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('forecast error studies keep exact causal warm-ups and signed values offline', async ({ page, context }) => {
  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-forecast-errors.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'FORECASTERR', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'FORECASTERR')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:FORECASTERR')
  const preceding = await downloadWorkspace(page)
  expect(preceding.version).toBeLessThan(100)
  await page.getByRole('button', { name: /Indicators/ }).click()
  const studies = [
    ['regression_residual', 'Regression Residual', '0'],
    ['forecast_error', 'One-Step Forecast Error', '0'],
    ['forecast_mae', 'Mean Absolute Forecast Error', '1.111111'],
  ]
  const enable = async (pane, name, length) => {
    const form = page.getByRole('form', { name: pane + ' chart ' + name, exact: true })
    await form.getByRole('checkbox', { name: 'Show ' + name, exact: true }).check()
    await form.getByLabel(name + ' period (bars)', { exact: true }).fill(length)
    await form.getByRole('button', { name: 'Apply ' + name, exact: true }).click()
  }
  for (const [, name] of studies) await enable('Primary', name, '3')
  await enable('Comparison', 'Mean Absolute Forecast Error', '4')
  await page.keyboard.press('Escape')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const verifyLegends = async () => {
    for (const [, name, value] of studies) {
      await expect(primary.getByRole('group', { name, exact: true })).toHaveText(name + ' 3 ' + value)
    }
    await expect(comparison.getByRole('group', { name: 'Mean Absolute Forecast Error', exact: true }))
      .toHaveText('Mean Absolute Forecast Error 4 1')
  }
  await verifyLegends()
  await primary.getByText('Export CSV', { exact: true }).click()
  await primary.getByLabel('Contents').selectOption('analysis')
  const [download] = await Promise.all([
    page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
  ])
  const [header, ...rows] = (await readFile(await download.path(), 'utf8')).trimEnd().split(/\r?\n/)
    .map(line => line.split(','))
  const columns = studies.map(([key]) => header.indexOf(key + '_3'))
  expect(columns.every(column => column > 0)).toBe(true)
  expect(rows.map(row => columns.map(column => row[column]).join(','))).toEqual([
    ',,',
    ',,',
    '0.166667,,',
    '-1,-5.333335,',
    '0.666667,0,',
    '0,2.666667,2.666667',
    '0.333333,2,1.555556',
    '-0.166667,0.333333,1.666667',
    '-0.5,-3.666667,2',
    '0.166667,-1,1.666667',
    '1,6.666667,3.777778',
    '-1.5,-5.000001,4.222223',
    '0.833334,-0.999999,4.222222',
    '0,3.333334,3.111111',
    '0,-0.000001,1.444444',
    '0,0,1.111111',
  ])
  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(100)
  for (const [key] of studies) {
    expect(saved.manifest.preferences.studies.primary[key]).toEqual({ enabled: true, period: 3 })
  }
  expect(saved.manifest.preferences.studies.comparison.forecast_mae).toEqual({ enabled: true, period: 4 })
  for (const backup of [preceding, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === preceding) await expect(primary.getByRole('group', { name: 'Regression Residual', exact: true })).toHaveCount(0)
    else await verifyLegends()
  }
  await page.reload()
  await verifyLegends()
})
