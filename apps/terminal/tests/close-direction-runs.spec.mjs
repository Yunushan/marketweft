import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const name = 'Close Direction Runs Z-score'
const legend = pane => pane.getByRole('group', { name, exact: true })

test('close direction runs preserve warm-up, signed observations and independent pane periods offline', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-close-direction-runs.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'DIRECTIONRUNS', source)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'DIRECTIONRUNS')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:DIRECTIONRUNS')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const original = await downloadWorkspace(page)

  await page.getByRole('button', { name: /Indicators/ }).click()
  for (const [pane, period] of [['Primary', '6'], ['Comparison', '7']]) {
    const form = page.getByRole('form', { name: pane + ' chart ' + name, exact: true })
    await form.getByRole('checkbox', { name: 'Show ' + name, exact: true }).check()
    await form.getByLabel(name + ' period (bars)', { exact: true }).fill(period)
    await form.getByRole('button', { name: 'Apply ' + name, exact: true }).click()
  }
  await page.keyboard.press('Escape')
  await expect(legend(primary)).toHaveText(name + ' 6 -0.707107')
  await expect(legend(comparison)).toHaveText(name + ' 7 -1.224745')

  await page.getByLabel('Primary chart type').selectOption('confirmed-swings')
  async function cutoff(second, value) {
    await primary.getByLabel('Known through (UTC)').fill('2025-06-09T' + second + 'Z')
    await primary.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
    await expect(legend(primary)).toHaveText(name + ' 6 ' + value)
    await expect(legend(comparison)).toHaveText(name + ' 7 -1.224745')
  }
  async function exportAnalysis() {
    if (!await primary.getByLabel('Contents').isVisible()) await primary.getByText('Export CSV', { exact: true }).click()
    await primary.getByLabel('Contents').selectOption('analysis')
    const [file] = await Promise.all([
      page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
    ])
    return readFile(await file.path(), 'utf8')
  }
  await cutoff('14:06:59', '-1')
  const early = await exportAnalysis()
  await cutoff('14:07:00', '1')
  await cutoff('14:09:00', '0')
  const [header, ...rows] = (await exportAnalysis()).trimEnd().split(/\r?\n/)
  const offset = header.split(',').indexOf('close_direction_runs_6')
  expect(offset).toBeGreaterThan(0)
  expect(rows.map(row => row.split(',')[offset])).toEqual(['', '', '', '', '', '-1', '1', '1', '0'])
  await cutoff('14:06:59', '-1')
  expect(await exportAnalysis()).toBe(early)
  await page.getByLabel('Primary chart type').selectOption('candles')

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(122)
  expect(saved.manifest.series).toEqual(original.manifest.series)
  expect(saved.manifest.preferences.studies.primary.close_direction_runs).toEqual({ enabled: true, period: 6 })
  expect(saved.manifest.preferences.studies.comparison.close_direction_runs).toEqual({ enabled: true, period: 7 })
  for (const backup of [original, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === original) await expect(legend(primary)).toHaveCount(0)
    else await expect(legend(primary)).toHaveText(name + ' 6 -0.707107')
  }
  await page.reload()
  await expect(legend(primary)).toHaveText(name + ' 6 -0.707107')
  await expect(legend(comparison)).toHaveText(name + ' 7 -1.224745')
})
