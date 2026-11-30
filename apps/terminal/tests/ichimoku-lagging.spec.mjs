import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('Ichimoku Lagging Span retains source times, signed closes and earlier display slots', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-ichimoku-lagging.csv', import.meta.url), 'utf8')
  const load = async (symbol, csv) => {
    await openImport(page, symbol, csv)
    const dialog = page.getByRole('dialog')
    await dialog.getByText('Series details', { exact: true }).click()
    await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
    await submitImport(page, symbol)
  }
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await load('LAGPREFIX', source.split(/\r?\n/).slice(0, 27).join('\n') + '\n')

  const name = 'Ichimoku Lagging Span'
  await page.getByRole('button', { name: /Indicators/ }).click()
  const form = page.getByRole('form', { name: 'Primary chart ' + name, exact: true })
  await form.getByRole('checkbox', { name: 'Show ' + name, exact: true }).check()
  const apply = form.getByRole('button', { name: 'Apply ' + name, exact: true })
  await apply.click()
  await expect(apply).toBeEnabled()
  await page.keyboard.press('Escape')

  const pane = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const legend = pane.getByRole('group', { name, exact: true })
  const values = legend.locator(':scope > span')
  await expect(values).toHaveText([name + ' 26', 'Source close —', 'Displayed at UTC —'])
  await load('LAGFULL', source)
  await expect(values).toHaveText([name + ' 26', 'Source close 2', 'Displayed at UTC 2025-06-02T14:05:00Z'])
  await expect(pane.getByTestId('viewport')).toHaveText('1–31 of 31')
  const canvas = pane.getByLabel(/LAGFULL interactive candlestick/)
  await expect.poll(() => canvas.evaluate(element => {
    const pixels = element.getContext('2d').getImageData(0, 0, element.width, element.height).data
    const boundary = Math.ceil(element.width * 0.32)
    let earlier = 0, later = 0
    for (let i = 0; i < pixels.length; i += 4) {
      if (pixels[i] === 164 && pixels[i + 1] === 162 && pixels[i + 2] === 240) {
        if ((i / 4) % element.width < boundary) earlier++
        else later++
      }
    }
    return [earlier > 0, later]
  })).toEqual([true, 0])

  await canvas.scrollIntoViewIfNeeded()
  const box = await canvas.boundingBox()
  await page.mouse.move(box.x + 10 + (box.width - 74) * 27.5 / 31, box.y + 53)
  await expect(values).toHaveText([name + ' 26', 'Source close 0', 'Displayed at UTC 2025-06-02T14:01:00Z'])
  await pane.getByRole('button', { name: 'Reset chart view', exact: true }).click()

  await pane.getByText('Export CSV', { exact: true }).click()
  await pane.getByLabel('Contents').selectOption('analysis')
  const [download] = await Promise.all([
    page.waitForEvent('download'), pane.getByRole('button', { name: 'Download CSV', exact: true }).click(),
  ])
  const [header, ...rows] = (await readFile(await download.path(), 'utf8')).trimEnd().split(/\r?\n/).map(line => line.split(','))
  const columns = ['source_close', 'displayed_utc_seconds'].map(field => header.indexOf('ichimoku_lagging_' + field + '_26'))
  expect(columns.every(column => column > 0)).toBe(true)
  expect(rows.length).toBe(31)
  expect(rows.slice(0, 26).every(row => columns.every(column => row[column] === ''))).toBe(true)
  expect(rows.slice(26).map(row => columns.map(column => row[column]))).toEqual(
    ['-2.000001', '0', '3.000001', '-1.000001', '2'].map((value, i) => [
      value, String(Date.parse('2025-06-02T14:' + ['00', '01', '03', '04', '05'][i] + ':00Z') / 1000),
    ]),
  )

  const backup = await downloadWorkspace(page)
  expect(backup.version).toBe(104)
  expect(backup.manifest.preferences.studies.primary.ichimoku_lagging).toEqual({ enabled: true })
  await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
  await selectBackup(page, backup)
  await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
  await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
  await page.reload()
  await expect(values).toHaveText([name + ' 26', 'Source close 2', 'Displayed at UTC 2025-06-02T14:05:00Z'])
})
