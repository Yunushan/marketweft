import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('gap and body contributions preserve opposing moves, zero, and incomplete rollups offline', async ({ page, context }) => {
  await page.addInitScript(() => {
    const proto = CanvasRenderingContext2D.prototype
    const { scale, fillRect } = proto
    const primary = ctx => ctx.canvas.closest('[aria-label="Primary chart pane"]') &&
      ctx.canvas.getAttribute('aria-label')?.includes('interactive Gap and body contributions')
    proto.scale = function (...args) {
      if (primary(this)) window.gapBodySegments = []
      return scale.apply(this, args)
    }
    proto.fillRect = function (x, y, width, height) {
      if (primary(this) && ['#8bb8eb', '#f3b17a'].includes(this.fillStyle)) {
        window.gapBodySegments.push({ x, y, width, height })
      }
      return fillRect.call(this, x, y, width, height)
    }
  })
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)

  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-gap-and-body.csv', import.meta.url), 'utf8')
  await openImport(page, 'GAPBODY', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'GAPBODY')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:GAPBODY')

  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const evidence = pane => pane.getByRole('group', { name: 'Gap and body evidence', exact: true })
  const origin = Date.parse('2025-06-02T14:00:00Z') / 1000
  const cutoff = async (pane, seconds) => {
    const form = pane.getByRole('form', { name: 'Gap and body history cutoff', exact: true })
    const iso = new Date((origin + seconds) * 1000).toISOString().replace('.000Z', 'Z')
    await form.getByLabel('Known through (UTC)').fill(iso)
    await form.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  }
  const analysis = async pane => {
    const contents = pane.getByLabel('Contents')
    if (!await contents.isVisible()) await pane.getByText('Export CSV', { exact: true }).click()
    await contents.selectOption('analysis')
    const pending = page.waitForEvent('download')
    await pane.getByRole('button', { name: 'Download CSV', exact: true }).click()
    return readFile(await (await pending).path(), 'utf8')
  }
  const rowsOf = csv => {
    const [header, ...rows] = csv.trimEnd().split(/\r?\n/).map(line => line.split(','))
    const columns = ['known_through', 'prior_time', 'prior_close', 'opening_gap', 'signed_body', 'close_change']
      .map(name => header.indexOf('gap_body_' + name))
    expect(columns.every(index => index > 0)).toBe(true)
    return rows.map(row => columns.map(index => row[index]))
  }

  const previous = await downloadWorkspace(page)
  const primaryType = page.getByLabel('Primary chart type')
  const comparisonType = page.getByLabel('Comparison chart type')
  await primaryType.selectOption('gap-and-body')
  await cutoff(primary, 0)
  await expect(evidence(primary)).toContainText('Gap and body unavailable')
  await cutoff(primary, 240)
  await expect(evidence(primary)).toContainText('Close change 0')
  await expect(evidence(primary)).toContainText('Prior UTC 2025-06-02T14:02:00Z')
  await cutoff(primary, 420)
  await expect(evidence(primary)).toContainText('Opening gap 1')
  await expect(evidence(primary)).toContainText('Signed body -4')
  await expect(evidence(primary)).toContainText('Close change -3')
  await expect.poll(() => page.evaluate(() => window.gapBodySegments?.length)).toBe(12)
  const segments = await page.evaluate(() => window.gapBodySegments)
  expect(segments[0].x + segments[0].width).toBeCloseTo(segments[1].x)
  expect(segments[0].y).toBeCloseTo(segments[1].y)
  expect(segments[1].height).toBeCloseTo(segments[0].height * 4)
  expect(segments[4].height).toBe(1)
  expect(segments[5].height).toBe(1)

  const original = await analysis(primary)
  const cutoffText = String(origin + 420)
  expect(rowsOf(original)).toEqual([
    [cutoffText, '', '', '', '', ''],
    [cutoffText, String(origin), '1', '1', '-4', '-3'],
    [cutoffText, String(origin + 60), '-2', '0', '2', '2'],
    [cutoffText, String(origin + 120), '0', '0', '0', '0'],
    [cutoffText, String(origin + 240), '0', '-1', '0', '-1'],
    [cutoffText, String(origin + 300), '-1', '-2', '5', '3'],
    [cutoffText, String(origin + 360), '2', '1', '-4', '-3'],
  ])
  await cutoff(primary, 540)
  await expect(evidence(primary)).toContainText('Close change 7')
  await cutoff(primary, 420)
  expect(await analysis(primary)).toBe(original)

  await comparisonType.selectOption('gap-and-body')
  await comparison.getByText('Timeframe', { exact: true }).click()
  await comparison.getByLabel('Source interval (seconds)').fill('60')
  await comparison.getByLabel('Target interval (seconds)').fill('120')
  await comparison.getByRole('button', { name: 'Apply timeframe', exact: true }).click()
  await cutoff(comparison, 360)
  await expect(evidence(comparison)).toContainText('Gap and body unavailable')
  await cutoff(comparison, 480)
  await expect(evidence(comparison)).toContainText('Opening gap -2')
  await expect(evidence(comparison)).toContainText('Signed body 2')
  expect(rowsOf(await analysis(comparison)).at(-1)).toEqual([
    String(origin + 480), String(origin + 240), '-1', '-2', '2', '0',
  ])
  expect(await analysis(primary)).toBe(original)

  const updated = await downloadWorkspace(page)
  expect(updated.version).toBe(101)
  expect(updated.manifest.preferences.chartTypes).toEqual({ primary: 'gap-and-body', comparison: 'gap-and-body' })
  expect(updated.manifest.series).toEqual(previous.manifest.series)
  for (const backup of [previous, updated]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(primaryType).toHaveValue(backup === previous ? 'candles' : 'gap-and-body')
  }
  await page.reload()
  await expect(comparisonType).toHaveValue('gap-and-body')
  await expect(evidence(primary)).toContainText('Close change 7')
})
