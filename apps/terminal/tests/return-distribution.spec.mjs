import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('return distribution bins exact signed pairs, rolls up and rewinds offline', async ({ page, context }) => {
  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'RETURNHIST', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'RETURNHIST')
  const earlier = await downloadWorkspace(page)
  expect(earlier.version).toBeLessThan(108)

  const chartType = page.getByRole('combobox', { name: 'Primary chart type', exact: true })
  await chartType.selectOption('return-distribution')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const chart = primary.getByRole('region', { name: 'Return distribution chart', exact: true })
  const bins = chart.getByRole('table', { name: 'Occupied return bins', exact: true })
  const cutoff = primary.getByRole('form', { name: 'Return distribution history cutoff', exact: true })
  async function known(minute) {
    await cutoff.getByLabel('Known through (UTC)').fill('2025-06-05T14:' + minute + ':00Z')
    await cutoff.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  }
  const count = label => bins.getByRole('row', { name: label }).getByRole('cell')
  async function download() {
    const [file] = await Promise.all([
      page.waitForEvent('download'), chart.getByRole('button', { name: 'Download return distribution', exact: true }).click(),
    ])
    return readFile(await file.path(), 'utf8')
  }
  await known('04')
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 4 · Unavailable pairs 0 · Unchanged 1')
  await expect(count(/\[-1%, 0%\)/)).toHaveText('1')
  await expect(count(/\[0%, 1%\)/)).toHaveText('1')
  await expect(count(/\[1%, 2%\)/)).toHaveText('2')
  const initial = await download()
  expect(initial).toContain('2025-06-05T14:04:00Z,,100,4,0,1,1,2,2,2025-06-05T14:03:00Z,2025-06-05T14:04:00Z')
  await known('12')
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 8 · Unavailable pairs 2 · Unchanged 1')
  await expect(count(/\[-4%, -3%\)/)).toHaveText('1')
  await expect(count(/\[-1%, 0%\)/)).toHaveText('2')
  await chart.getByRole('combobox', { name: 'Return bin width', exact: true }).selectOption('25')
  await expect(count(/\[-0.25%, 0%\)/)).toHaveText('1')
  await known('04')
  await expect(chart.getByRole('combobox', { name: 'Return bin width', exact: true })).toHaveValue('25')
  await chart.getByRole('combobox', { name: 'Return bin width', exact: true }).selectOption('100')
  expect(await download()).toBe(initial)

  await primary.getByText('Timeframe', { exact: true }).click()
  const timeframe = primary.getByRole('form', { name: 'Fixed-duration timeframe', exact: true })
  await timeframe.getByLabel('Source interval (seconds)').fill('60')
  await timeframe.getByLabel('Target interval (seconds)').fill('120')
  await timeframe.getByRole('button', { name: 'Apply timeframe', exact: true }).click()
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 1 · Unavailable pairs 0 · Unchanged 0')
  await expect(count(/\[1%, 2%\)/)).toHaveText('1')
  expect(await download()).toContain('2025-06-05T14:04:00Z,120,100,1,0,0,1,2,1,2025-06-05T14:04:00Z,2025-06-05T14:04:00Z')
  await known('03')
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 0 · Unavailable pairs 0 · Unchanged 0')
  await expect(chart.getByRole('button', { name: 'Download return distribution', exact: true })).toBeDisabled()
  await known('10')
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 1 · Unavailable pairs 3 · Unchanged 0')

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(108)
  expect(saved.manifest.preferences.chartTypes.primary).toBe('return-distribution')
  for (const backup of [earlier, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(chartType).toHaveValue(backup === earlier ? 'candles' : 'return-distribution')
  }
  await page.reload()
  await expect(chart.getByRole('status')).toHaveText('Eligible returns 8 · Unavailable pairs 2 · Unchanged 1')
})

test('return bins page with a fixed count scale and honor source redistribution rights', async ({ page, context }) => {
  const prices = [100]
  for (let move = 1; move <= 14; move += 1) prices.push(100 + move, 100)
  const csv = [
    'time,open,high,low,close,volume',
    ...prices.map((price, index) => [
      '2025-06-05T14:' + String(index).padStart(2, '0') + ':00Z', price, price, price, price, 1,
    ].join(',')),
  ].join('\n') + '\n'
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'RESTRICTEDRETURNS', csv)
  const details = page.getByRole('dialog')
  await details.getByText('Series details', { exact: true }).click()
  await details.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('restricted')
  await submitImport(page, 'RESTRICTEDRETURNS')
  await page.getByRole('combobox', { name: 'Primary chart type', exact: true }).selectOption('return-distribution')
  const distribution = page.getByRole('region', { name: 'Return distribution chart', exact: true })
  await expect(distribution.getByRole('status')).toHaveText('Eligible returns 28 · Unavailable pairs 0 · Unchanged 0')
  const bins = distribution.getByRole('table', { name: 'Occupied return bins', exact: true })
  const negative = bins.getByRole('row', { name: /\[-13%, -12%\)/ })
  await expect(negative).toBeVisible()
  const bar = negative.locator('td div span')
  await expect(bar).toHaveAttribute('style', 'width: 50%;')
  const previous = distribution.getByRole('button', { name: 'Previous bins', exact: true })
  const next = distribution.getByRole('button', { name: 'Next bins', exact: true })
  await expect(previous).toBeDisabled()
  await next.click()
  await expect(negative).toHaveCount(0)
  await next.click()
  const positive = bins.getByRole('row', { name: /\[14%, 15%\)/ })
  await expect(positive).toBeVisible()
  await expect(positive.locator('td div span')).toHaveAttribute('style', 'width: 50%;')
  await expect(next).toBeDisabled()
  await distribution.getByRole('button', { name: 'Download return distribution', exact: true }).click()
  await expect(distribution.getByRole('alert')).toHaveText('Return distribution CSV export requires a granted redistribution permission.')
})
