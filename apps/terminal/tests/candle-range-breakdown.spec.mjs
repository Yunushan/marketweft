import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('candle range breakdown stacks exact component lengths and rewinds independently offline', async ({ page, context }) => {
  await page.addInitScript(() => {
    const proto = CanvasRenderingContext2D.prototype
    const { scale, fillRect } = proto
    const primary = ctx => ctx.canvas.closest('[aria-label="Primary chart pane"]') &&
      ctx.canvas.getAttribute('aria-label')?.includes('interactive Candle range breakdown')
    proto.scale = function (...args) {
      if (primary(this)) window.candleSegments = []
      return scale.apply(this, args)
    }
    proto.fillRect = function (x, y, width, height) {
      if (primary(this) && (['#829bd6', '#c2a3db'].includes(this.fillStyle) || this.fillStyle === '#a2b4af' && height === 1)) {
        window.candleSegments.push({ x, y, height, color: this.fillStyle })
      }
      return fillRect.call(this, x, y, width, height)
    }
  })
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-candle-range-breakdown.csv', import.meta.url), 'utf8')
  await openImport(page, 'CANDLERANGE', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'CANDLERANGE')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:CANDLERANGE')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const evidence = pane => pane.getByRole('group', { name: 'Candle range evidence', exact: true })
  const base = Date.parse('2025-06-02T14:00:00Z') / 1000
  const utc = seconds => new Date((base + seconds) * 1000).toISOString().replace('.000Z', 'Z')
  const cutoff = async (pane, seconds) => {
    const form = pane.getByRole('form', { name: 'Candle range history cutoff', exact: true })
    await form.getByLabel('Known through (UTC)').fill(utc(seconds))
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
    const columns = ['candle_range_known_through', 'candle_lower_wick', 'candle_signed_body', 'candle_upper_wick', 'candle_range']
      .map(name => header.indexOf(name))
    expect(columns.every(index => index > 0)).toBe(true)
    return rows.map(row => columns.map(index => row[index]))
  }
  const previous = await downloadWorkspace(page)
  const primaryType = page.getByLabel('Primary chart type')
  const compareType = page.getByLabel('Comparison chart type')
  await primaryType.selectOption('candle-range-breakdown')
  await cutoff(primary, -1)
  await expect(primary.getByText('No observations are known at this cutoff.')).toBeVisible()
  await cutoff(primary, 0)
  await expect(evidence(primary).locator('span')).toHaveText(['Range 7', 'Lower wick 2', 'Signed body 4', 'Upper wick 1'])
  await cutoff(primary, 300)
  await expect(evidence(primary).locator('span')).toHaveText(['Range 3', 'Lower wick 1', 'Signed body -1', 'Upper wick 1'])
  await expect.poll(() => page.evaluate(() => window.candleSegments?.length)).toBe(9)
  const segments = await page.evaluate(() => window.candleSegments)
  expect(segments[0].color).toBe('#829bd6')
  expect(segments[0].height).toBeCloseTo(segments[1].height * 2)
  expect(segments[0].y - segments[1].y).toBeCloseTo(segments[1].height * 5)
  expect(segments[6].height).toBe(1)
  const original = await analysis(primary)
  expect(rowsOf(original)).toEqual([
    [String(base + 300), '2', '4', '1', '7'],
    [String(base + 300), '2', '-3', '1', '6'],
    [String(base + 300), '1', '0', '1', '2'],
    [String(base + 300), '0', '0', '0', '0'],
    [String(base + 300), '1', '-1', '1', '3'],
  ])
  await cutoff(primary, 360)
  await expect(evidence(primary).locator('span')).toHaveText(['Range 9', 'Lower wick 1', 'Signed body 7', 'Upper wick 1'])
  await cutoff(primary, 300)
  expect(await analysis(primary)).toBe(original)

  await compareType.selectOption('candle-range-breakdown')
  await comparison.getByText('Timeframe', { exact: true }).click()
  await comparison.getByLabel('Source interval (seconds)').fill('60')
  await comparison.getByLabel('Target interval (seconds)').fill('120')
  await comparison.getByRole('button', { name: 'Apply timeframe', exact: true }).click()
  await cutoff(comparison, 240)
  await expect(evidence(comparison)).toContainText('Candle range unavailable')
  expect(rowsOf(await analysis(comparison))).toEqual([
    [String(base + 240), '2', '1', '4', '7'],
    [String(base + 240), '', '', '', ''],
  ])
  await cutoff(comparison, 360)
  await expect(evidence(comparison)).toContainText('Signed body -1')
  expect(await analysis(primary)).toBe(original)

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(99)
  expect(saved.manifest.preferences.chartTypes).toEqual({
    primary: 'candle-range-breakdown', comparison: 'candle-range-breakdown',
  })
  expect(saved.manifest.series).toEqual(previous.manifest.series)
  for (const backup of [previous, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(primaryType).toHaveValue(backup === previous ? 'candles' : 'candle-range-breakdown')
  }
  await page.reload()
  await expect(compareType).toHaveValue('candle-range-breakdown')
  await expect(evidence(primary).locator('span')).toHaveText(['Range 9', 'Lower wick 1', 'Signed body 7', 'Upper wick 1'])
})
