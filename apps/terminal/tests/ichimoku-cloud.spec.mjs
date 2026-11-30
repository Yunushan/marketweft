import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('Ichimoku Cloud projects observed values without creating future bars', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-ichimoku-midpoints.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'CLOUD', source)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'CLOUD')
  const preceding = await downloadWorkspace(page)
  expect(preceding.version).toBeLessThan(103)

  const name = 'Ichimoku Cloud'
  await page.getByRole('button', { name: /Indicators/ }).click()
  const form = page.getByRole('form', { name: 'Primary chart ' + name, exact: true })
  const conversion = form.getByLabel('Ichimoku conversion period (bars)', { exact: true })
  const base = form.getByLabel('Ichimoku base period (bars)', { exact: true })
  const long = form.getByLabel('Ichimoku long range period (bars)', { exact: true })
  const apply = form.getByRole('button', { name: 'Apply ' + name, exact: true })
  await expect(long).toHaveValue('52')
  await form.getByRole('checkbox', { name: 'Show ' + name, exact: true }).check()
  await conversion.fill('2')
  await base.fill('3')
  await long.fill('3')
  await apply.click()
  await expect(form.getByRole('alert')).toHaveText('The Ichimoku base period must be shorter than the long range.')
  await long.fill('4')
  await apply.click()
  await expect(apply).toBeEnabled()
  await page.keyboard.press('Escape')

  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const legend = primary.getByRole('group', { name, exact: true })
  const exact = [name + ' 2/3/4', 'Leading A -1', 'Leading B 0', 'Calculated here, plotted 26 bars forward']
  await expect(legend.locator(':scope > span')).toHaveText(exact)
  const canvas = primary.getByLabel(/CLOUD interactive candlestick/)
  await expect.poll(() => canvas.evaluate(element => {
    const colors = [[120, 204, 179], [236, 154, 147]]
    const pixels = element.getContext('2d').getImageData(0, 0, element.width, element.height).data
    return colors.map(([red, green, blue]) => {
      let count = 0
      for (let y = 0; y < element.height; y++) {
        for (let x = Math.ceil(element.width * 0.55); x < element.width; x++) {
          const pixel = (y * element.width + x) * 4
          if (pixels[pixel] === red && pixels[pixel + 1] === green && pixels[pixel + 2] === blue) count++
        }
      }
      return count > 0
    })
  })).toEqual([true, true])

  const plot = primary.getByRole('region', { name: 'Price and volume chart', exact: true })
  const box = await canvas.boundingBox()
  await page.mouse.move(box.x + 24, box.y + 45)
  await expect(plot).toHaveAttribute('data-crosshair-time', /.+/)
  await page.mouse.move(box.x + box.width * 0.7, box.y + 45)
  await expect(plot).not.toHaveAttribute('data-crosshair-time')
  await expect(legend.locator(':scope > span')).toHaveText(exact)

  await primary.getByText('Export CSV', { exact: true }).click()
  await primary.getByLabel('Contents').selectOption('analysis')
  const [download] = await Promise.all([
    page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
  ])
  const [header, ...rows] = (await readFile(await download.path(), 'utf8')).trimEnd().split(/\r?\n/).map(line => line.split(','))
  const columns = ['span_a', 'span_b'].map(line => header.indexOf('ichimoku_cloud_' + line + '_2_3_4'))
  expect(columns.every(column => column > 0)).toBe(true)
  expect(rows.map(row => columns.map(column => row[column]))).toEqual([
    ['', ''], ['', ''], ['-2.25', ''], ['0', '-1'], ['1.000001', '-0.5'], ['0.000001', '0.000001'], ['-1', '0'],
  ])

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(103)
  expect(saved.manifest.preferences.studies.primary.ichimoku_cloud).toEqual({
    enabled: true, period: 2, ichimokuBasePeriod: 3, ichimokuLongPeriod: 4,
  })
  for (const backup of [preceding, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === preceding) await expect(legend).toHaveCount(0)
    else await expect(legend.locator(':scope > span')).toHaveText(exact)
  }
  await page.reload()
  await expect(legend.locator(':scope > span')).toHaveText(exact)
})
