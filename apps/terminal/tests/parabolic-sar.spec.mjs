import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const readout = pane => pane.getByRole('group', { name: 'Parabolic SAR', exact: true }).locator(':scope > span')

test('Parabolic SAR draws signed stops and preserves cutoff, export and pane settings offline', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-parabolic-sar.csv', import.meta.url), 'utf8')
  await page.addInitScript(() => {
    const proto = CanvasRenderingContext2D.prototype
    const { scale, arc } = proto
    const primary = ctx => ctx.canvas.getAttribute('aria-label')?.startsWith('PSAR interactive') &&
      ctx.canvas.closest('[aria-label="Primary chart pane"]')
    proto.scale = function (...args) {
      if (primary(this)) window.sarDots = []
      return scale.apply(this, args)
    }
    proto.arc = function (x, y, radius, ...args) {
      if (primary(this) && ['#7bd4b0', '#f0a18d'].includes(this.fillStyle))
        window.sarDots.push([this.fillStyle, x, y, radius])
      return arc.call(this, x, y, radius, ...args)
    }
  })
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'PSAR', source)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'PSAR')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:PSAR')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const before = await downloadWorkspace(page)
  await page.getByRole('button', { name: /Indicators/ }).click()
  const form = page.getByRole('form', { name: 'Primary chart Parabolic SAR', exact: true })
  await form.getByRole('checkbox', { name: 'Show Parabolic SAR', exact: true }).check()
  await form.getByRole('button', { name: 'Apply Parabolic SAR', exact: true }).click()
  await page.keyboard.press('Escape')
  await expect(readout(primary)).toHaveText(['Parabolic SAR', 'Up -19', 'Down —'])
  await expect(readout(comparison)).toHaveCount(0)
  await expect.poll(() => page.evaluate(() => window.sarDots?.length)).toBe(21)
  const dots = await page.evaluate(() => window.sarDots)
  expect(dots.filter(([color]) => color === '#7bd4b0')).toHaveLength(15)
  expect(dots.filter(([color]) => color === '#f0a18d')).toHaveLength(6)
  expect(dots.every(([, x, y, radius]) => Number.isFinite(x) && Number.isFinite(y) && radius > 0)).toBe(true)
  expect(new Set(dots.map(([, x]) => x)).size).toBe(21)

  await page.getByLabel('Primary chart type').selectOption('confirmed-swings')
  async function cutoff(second, up, down) {
    await primary.getByLabel('Known through (UTC)').fill('2025-06-03T' + second + 'Z')
    await primary.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
    await expect(readout(primary)).toHaveText(['Parabolic SAR', 'Up ' + up, 'Down ' + down])
  }
  async function exportAnalysis() {
    const panel = primary.getByText('Export CSV', { exact: true })
    if (!await primary.getByLabel('Contents').isVisible()) await panel.click()
    await primary.getByLabel('Contents').selectOption('analysis')
    const [file] = await Promise.all([
      page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
    ])
    return readFile(await file.path(), 'utf8')
  }
  await cutoff('14:15:59', '17.707747', '—')
  const early = await exportAnalysis()
  await cutoff('14:16:00', '—', '35')
  const [header, ...rows] = (await exportAnalysis()).trimEnd().split(/\r?\n/)
  const indexes = ['parabolic_sar_up', 'parabolic_sar_down'].map(name => header.split(',').indexOf(name))
  expect(indexes.every(index => index > 0)).toBe(true)
  const fields = row => indexes.map(index => row.split(',')[index])
  expect(fields(rows[0])).toEqual(['', ''])
  expect(fields(rows.at(-2))).toEqual(['17.707747', ''])
  expect(fields(rows.at(-1))).toEqual(['', '35'])
  await cutoff('14:15:59', '17.707747', '—')
  expect(await exportAnalysis()).toBe(early)
  await page.getByLabel('Primary chart type').selectOption('candles')

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(117)
  expect(saved.manifest.series).toEqual(before.manifest.series)
  expect(saved.manifest.preferences.studies.primary.parabolic_sar).toEqual({ enabled: true })
  for (const backup of [before, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === before) await expect(readout(primary)).toHaveCount(0)
    else await expect(readout(primary)).toHaveText(['Parabolic SAR', 'Up -19', 'Down —'])
  }
  await page.reload()
  await expect(readout(primary)).toHaveText(['Parabolic SAR', 'Up -19', 'Down —'])
  await expect(readout(comparison)).toHaveCount(0)
})
