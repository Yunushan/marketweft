import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('Ulcer Index preserves exact missing and zero values and independent periods offline', async ({ page, context }) => {
  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-ulcer-index.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'ULCER', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'ULCER')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:ULCER')
  const earlier = await downloadWorkspace(page)
  expect(earlier.version).toBeLessThan(107)

  await page.getByRole('button', { name: /Indicators/ }).click()
  for (const [pane, period] of [['Primary', 3], ['Comparison', 2]]) {
    const form = page.getByRole('form', { name: pane + ' chart Ulcer Index', exact: true })
    await form.getByRole('checkbox', { name: 'Show Ulcer Index', exact: true }).check()
    const field = form.getByLabel('Ulcer Index period (bars)', { exact: true })
    await expect(field).toHaveValue('14')
    await field.fill(String(period))
    await form.getByRole('button', { name: 'Apply Ulcer Index', exact: true }).click()
  }
  await page.keyboard.press('Escape')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const indicator = pane => pane.getByRole('group', { name: 'Ulcer Index', exact: true })
  async function verifyLegends() {
    await expect(indicator(primary)).toHaveText('Ulcer Index 3 0%')
    await expect(indicator(comparison)).toHaveText('Ulcer Index 2 0%')
  }
  await verifyLegends()

  await primary.getByText('Export CSV', { exact: true }).click()
  await primary.getByLabel('Contents').selectOption('analysis')
  const [download] = await Promise.all([
    page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
  ])
  const [header, ...rows] = (await readFile(await download.path(), 'utf8')).trimEnd().split(/\r?\n/)
  const index = header.split(',').indexOf('ulcer_index_3')
  expect(index).toBeGreaterThan(0)
  expect(rows.map(row => row.split(',')[index])).toEqual([
    '', '', '', '', '13.2093', '', '', '', '', '', '32.274861', '32.274861', '14.433757', '0', '0',
  ])

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(107)
  expect(saved.manifest.preferences.studies.primary.ulcer_index).toEqual({ enabled: true, period: 3 })
  expect(saved.manifest.preferences.studies.comparison.ulcer_index).toEqual({ enabled: true, period: 2 })
  for (const backup of [earlier, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === earlier) await expect(indicator(primary)).toHaveCount(0)
    else await verifyLegends()
  }
  await page.reload()
  await verifyLegends()
})
