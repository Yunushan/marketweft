import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('rolling log volatility keeps independently available studies and exact offline CSV', async ({ page, context }) => {
  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-rolling-log-volatility.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'LOGVOL', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'LOGVOL')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:LOGVOL')
  const preceding = await downloadWorkspace(page)
  expect(preceding.version).toBeLessThan(96)
  const studies = [
    ['parkinson', 'Parkinson Volatility', '2.612214%'],
    ['yang_zhang', 'Yang–Zhang Volatility', '2.651254%'],
    ['realized_volatility', 'Realized Volatility', '2.60951%'],
    ['bipower_volatility', 'Bipower Volatility', '3.269979%'],
  ]
  await page.getByRole('button', { name: /Indicators/ }).click()
  const enable = async (pane, name, length) => {
    const form = page.getByRole('form', { name: pane + ' chart ' + name, exact: true })
    await form.getByRole('checkbox', { name: 'Show ' + name, exact: true }).check()
    await form.getByLabel(name + ' period (bars)', { exact: true }).fill(length)
    await form.getByRole('button', { name: 'Apply ' + name, exact: true }).click()
  }
  for (const [, name] of studies) await enable('Primary', name, '2')
  await enable('Comparison', 'Bipower Volatility', '3')
  await page.keyboard.press('Escape')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const verifyLegends = async () => {
    for (const [, name, value] of studies) {
      await expect(primary.getByRole('group', { name, exact: true })).toHaveText(name + ' 2 ' + value)
    }
    await expect(comparison.getByRole('group', { name: 'Bipower Volatility', exact: true }))
      .toHaveText('Bipower Volatility 3 2.312224%')
  }
  await verifyLegends()
  await primary.getByText('Export CSV', { exact: true }).click()
  await primary.getByLabel('Contents').selectOption('analysis')
  const [download] = await Promise.all([
    page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
  ])
  const [header, ...rows] = (await readFile(await download.path(), 'utf8')).trimEnd().split(/\r?\n/)
    .map(line => line.split(','))
  const columns = studies.map(([key]) => header.indexOf(key + '_2'))
  expect(columns.every(column => column > 0)).toBe(true)
  expect(rows.map(row => columns.map(column => row[column]).join(','))).toEqual([
    ',,,', '1.869613,,,', '2.627571,2.78661,2.49356,2.988191', '2.032258,2.359933,1.359863,0',
    ',,0.670248,0', ',,0.670248,0', '2.277359,2.292082,2.030111,0', ',,,', ',,,', '3.722466,,,',
    '2.596989,3.401394,1.251549,0', '0,0,0,0', '1.871055,1.771149,1.869114,0',
    '2.612214,2.651254,2.60951,3.269979',
  ])
  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(96)
  for (const [key] of studies) {
    expect(saved.manifest.preferences.studies.primary[key]).toEqual({ enabled: true, period: 2 })
  }
  expect(saved.manifest.preferences.studies.comparison.bipower_volatility).toEqual({ enabled: true, period: 3 })
  for (const backup of [preceding, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === preceding) await expect(primary.getByRole('group', { name: 'Parkinson Volatility', exact: true })).toHaveCount(0)
    else await verifyLegends()
  }
  await page.reload()
  await verifyLegends()
})
