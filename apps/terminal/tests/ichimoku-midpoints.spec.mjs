import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('Ichimoku lines preserve exact signed ranges and separate pane settings offline', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-ichimoku-midpoints.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'ICHIMOKU', source)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'ICHIMOKU')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:ICHIMOKU')
  const preceding = await downloadWorkspace(page)
  expect(preceding.version).toBeLessThan(102)

  const name = 'Ichimoku Conversion and Base'
  await page.getByRole('button', { name: /Indicators/ }).click()
  for (const [pane, lengths] of [['Primary', ['2', '3']], ['Comparison', ['3', '4']]]) {
    const form = page.getByRole('form', { name: pane + ' chart ' + name, exact: true })
    const conversion = form.getByLabel('Ichimoku conversion period (bars)', { exact: true })
    const base = form.getByLabel('Ichimoku base period (bars)', { exact: true })
    const apply = form.getByRole('button', { name: 'Apply ' + name, exact: true })
    await expect(conversion).toHaveValue('9')
    await expect(base).toHaveValue('26')
    await form.getByRole('checkbox', { name: 'Show ' + name, exact: true }).check()
    if (pane === 'Primary') {
      await conversion.fill('3')
      await base.fill('2')
      await apply.click()
      await expect(form.getByRole('alert')).toHaveText('The Ichimoku conversion period must be shorter than the base period.')
    }
    await conversion.fill(lengths[0])
    await base.fill(lengths[1])
    await apply.click()
    await expect(apply).toBeEnabled()
  }
  await page.keyboard.press('Escape')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const legend = pane => pane.getByRole('group', { name, exact: true })
  const verifyLegends = async () => {
    await expect(legend(primary).locator(':scope > span')).toHaveText([
      name + ' 2/3', 'Conversion -2.000001', 'Base 0',
    ])
    await expect(legend(comparison).locator(':scope > span')).toHaveText([
      name + ' 3/4', 'Conversion 0', 'Base 0',
    ])
  }
  await verifyLegends()
  await primary.getByText('Export CSV', { exact: true }).click()
  await primary.getByLabel('Contents').selectOption('analysis')
  const [download] = await Promise.all([
    page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
  ])
  const [header, ...rows] = (await readFile(await download.path(), 'utf8')).trimEnd().split(/\r?\n/).map(line => line.split(','))
  const columns = ['conversion', 'base'].map(line => header.indexOf('ichimoku_midpoints_' + line + '_2_3'))
  expect(columns.every(column => column > 0)).toBe(true)
  expect(rows.map(row => columns.map(column => row[column]))).toEqual([
    ['', ''], ['-4', ''], ['-2', '-2.5'], ['0.5', '-0.500001'], ['1.500001', '0.500001'],
    ['0.000001', '0.000001'], ['-2.000001', '0'],
  ])
  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(102)
  expect(saved.manifest.preferences.studies.primary.ichimoku_midpoints).toEqual({ enabled: true, period: 2, ichimokuBasePeriod: 3 })
  expect(saved.manifest.preferences.studies.comparison.ichimoku_midpoints).toEqual({ enabled: true, period: 3, ichimokuBasePeriod: 4 })
  for (const backup of [preceding, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === preceding) await expect(legend(primary)).toHaveCount(0)
    else await verifyLegends()
  }
  await page.reload()
  await verifyLegends()
})
