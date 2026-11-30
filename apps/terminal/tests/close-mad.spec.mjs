import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const name = 'Close Median Absolute Deviation'
const legend = pane => pane.getByRole('group', { name, exact: true })

test('rolling close MAD preserves outliers, exact half ticks and independent cutoff windows offline', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-close-mad.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'CLOSEMAD', source)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'CLOSEMAD')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:CLOSEMAD')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const before = await downloadWorkspace(page)
  await page.getByRole('button', { name: /Indicators/ }).click()
  for (const [pane, period] of [['Primary', '4'], ['Comparison', '5']]) {
    const form = page.getByRole('form', { name: pane + ' chart ' + name, exact: true })
    await form.getByRole('checkbox', { name: 'Show ' + name, exact: true }).check()
    const input = form.getByLabel(name + ' period (bars)', { exact: true })
    await expect(input).toHaveValue('20')
    await input.fill(period)
    const apply = form.getByRole('button', { name: 'Apply ' + name, exact: true })
    await apply.click()
    await expect(apply).toBeEnabled()
  }
  await page.keyboard.press('Escape')
  await expect(legend(primary)).toHaveText(name + ' 4 3.000001')
  await expect(legend(comparison)).toHaveText(name + ' 5 3')

  await page.getByLabel('Primary chart type').selectOption('confirmed-swings')
  async function cutoff(second, value) {
    await primary.getByLabel('Known through (UTC)').fill('2025-06-03T' + second + 'Z')
    await primary.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
    await expect(legend(primary)).toHaveText(name + ' 4 ' + value)
    await expect(legend(comparison)).toHaveText(name + ' 5 3')
  }
  async function exportAnalysis() {
    if (!await primary.getByLabel('Contents').isVisible()) await primary.getByText('Export CSV', { exact: true }).click()
    await primary.getByLabel('Contents').selectOption('analysis')
    const [file] = await Promise.all([
      page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
    ])
    return readFile(await file.path(), 'utf8')
  }
  await cutoff('14:10:59', '1.5')
  const early = await exportAnalysis()
  await cutoff('14:11:00', '3')
  const [header, ...rows] = (await exportAnalysis()).trimEnd().split(/\r?\n/)
  const column = header.split(',').indexOf('close_mad_4')
  expect(column).toBeGreaterThan(0)
  expect(rows.map(row => row.split(',')[column])).toEqual(['', '', '', '2', '1', '0', '0', '0', '1.5', '3'])
  await cutoff('14:10:59', '1.5')
  expect(await exportAnalysis()).toBe(early)
  await page.getByLabel('Primary chart type').selectOption('candles')

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(118)
  expect(saved.manifest.series).toEqual(before.manifest.series)
  expect(saved.manifest.preferences.studies.primary.close_mad).toEqual({ enabled: true, period: 4 })
  expect(saved.manifest.preferences.studies.comparison.close_mad).toEqual({ enabled: true, period: 5 })
  for (const backup of [before, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === before) await expect(legend(primary)).toHaveCount(0)
    else await expect(legend(primary)).toHaveText(name + ' 4 3.000001')
  }
  await page.reload()
  await expect(legend(primary)).toHaveText(name + ' 4 3.000001')
  await expect(legend(comparison)).toHaveText(name + ' 5 3')
})
