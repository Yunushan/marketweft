import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const fixture = new URL('../../../crates/core/tests/fixtures/synthetic-return-distribution.csv', import.meta.url)

test('return lag scatter pairs exact adjacent returns without crossing gaps offline', async ({ page, context }) => {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'LAGREPLAY', await readFile(fixture, 'utf8'))
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'LAGREPLAY')

  const baseline = await downloadWorkspace(page)
  const mode = page.getByRole('combobox', { name: 'Primary chart type', exact: true })
  await mode.selectOption('return-lag')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const chart = primary.getByRole('region', { name: 'Return lag scatter chart', exact: true })
  const evidence = chart.getByRole('table', { name: 'Return lag evidence', exact: true })
  const cutoff = primary.getByRole('form', { name: 'Return lag scatter history cutoff', exact: true })
  const exportButton = chart.getByRole('button', { name: 'Download return lag CSV', exact: true })
  const lag = chart.getByRole('combobox', { name: 'Return lag', exact: true })
  async function known(minute) {
    await cutoff.getByLabel('Known through (UTC)').fill('2025-06-05T14:' + minute + ':00Z')
    await cutoff.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  }
  async function download() {
    const [result] = await Promise.all([page.waitForEvent('download'), exportButton.click()])
    return readFile(await result.path(), 'utf8')
  }

  await known('04')
  await expect(chart.getByRole('status')).toHaveText('Paired returns 3 · Unavailable windows 0')
  const early = await download()
  expect(early).toContain('2025-06-05T14:04:00Z,,1,3,0,-1,2025-06-05T14:00:00Z,100,2025-06-05T14:01:00Z,99,0,2025-06-05T14:01:00Z,99,2025-06-05T14:02:00Z,99')
  await known('12')
  await expect(chart.getByRole('status')).toHaveText('Paired returns 6 · Unavailable windows 3')
  const closeName = { name: '2025-06-05T14:10:00Z', exact: true }
  const paired = evidence.getByRole('row').filter({ has: page.getByRole('button', closeName) })
  const laterClose = paired.getByRole('button', closeName)
  await expect(paired).toContainText('-3.921569%')
  await expect(paired).toContainText('2.040816%')
  await laterClose.click()
  await expect(laterClose).toHaveAttribute('aria-pressed', 'true')
  const plot = chart.getByRole('img', { name: 'Earlier returns paired with later returns at the selected lag', exact: true })
  await expect.poll(() => plot.evaluate(canvas => [...canvas.getContext('2d').getImageData(8, 8, 1, 1).data]))
    .toEqual([105, 201, 182, 255])
  expect(await download()).toContain('2025-06-05T14:12:00Z,,1,6,3,-3.921569,2025-06-05T14:06:00Z,102,2025-06-05T14:09:00Z,98,2.040816,2025-06-05T14:09:00Z,98,2025-06-05T14:10:00Z,100')

  await lag.selectOption('2')
  await expect(chart.getByRole('status')).toHaveText('Paired returns 4 · Unavailable windows 4')
  await expect(evidence.getByRole('row').nth(1)).toContainText('1.010101%')
  await lag.selectOption('5')
  await expect(chart.getByRole('status')).toHaveText('Paired returns 0 · Unavailable windows 5')
  await expect(exportButton).toBeDisabled()
  await lag.selectOption('1')
  await known('04')
  expect(await download()).toBe(early)

  await primary.getByText('Timeframe', { exact: true }).click()
  const timeframe = primary.getByRole('form', { name: 'Fixed-duration timeframe', exact: true })
  await timeframe.getByLabel('Source interval (seconds)').fill('60')
  await timeframe.getByLabel('Target interval (seconds)').fill('120')
  await timeframe.getByRole('button', { name: 'Apply timeframe', exact: true }).click()
  await expect(chart.getByRole('status')).toHaveText('Paired returns 0 · Unavailable windows 0')
  await known('10')
  await expect(chart.getByRole('status')).toHaveText('Paired returns 0 · Unavailable windows 3')

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(111)
  expect(saved.manifest.preferences.chartTypes.primary).toBe('return-lag')
  for (const backup of [baseline, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(mode).toHaveValue(backup === baseline ? 'candles' : 'return-lag')
  }
  await page.reload()
  await expect(chart.getByRole('status')).toHaveText('Paired returns 6 · Unavailable windows 3')
})

test('return lag displays genuine zero and respects redistribution permission', async ({ page }) => {
  const csv = ['time,open,high,low,close,volume', ...[0, 1, 2, 3].map(minute =>
    '2025-06-05T14:0' + minute + ':00Z,100,100,100,100,1')].join('\n') + '\n'
  await page.goto('/')
  await openImport(page, 'FLATRETURNS', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('restricted')
  await submitImport(page, 'FLATRETURNS')
  await page.getByRole('combobox', { name: 'Primary chart type', exact: true }).selectOption('return-lag')
  const chart = page.getByRole('region', { name: 'Return lag scatter chart', exact: true })
  await expect(chart.getByRole('status')).toHaveText('Paired returns 2 · Unavailable windows 0')
  const first = chart.getByRole('table').getByRole('row').nth(1)
  await expect(first.getByRole('rowheader')).toHaveText('0%')
  await expect(first.getByRole('cell').nth(1)).toHaveText('0%')
  await page.setViewportSize({ width: 390, height: 844 })
  const bounds = await chart.getByRole('img').boundingBox()
  expect(bounds.x + bounds.width).toBeLessThanOrEqual(390)
  await chart.getByRole('button', { name: 'Download return lag CSV', exact: true }).click()
  await expect(chart.getByRole('alert')).toHaveText('Return lag CSV export requires a granted redistribution permission.')
})
