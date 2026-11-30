import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, header, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const title = 'Theil–Sen Regression'
const at = time => '2025-06-03T' + time + 'Z'

async function editDrawing(pane, start, end) {
  await pane.getByRole('button', { name: 'New theil–sen regression', exact: true }).click()
  const form = pane.getByRole('form', { name: title, exact: true })
  for (const [name, value] of [['Start', start], ['End', end]]) {
    await form.getByRole('group', { name, exact: true }).getByLabel('Time (UTC)', { exact: true }).fill(value)
  }
  await form.getByRole('button', { name: 'Save theil–sen regression', exact: true }).click()
  return form
}

test('Theil–Sen Regression preserves a robust signed fit through UTC rewind, rollup and offline restore', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-theil-sen-regression.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'ROBUST', source)
  await submitImport(page, 'ROBUST')
  const pane = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const before = await downloadWorkspace(page)
  const form = await editDrawing(pane, at('14:00:00'), at('14:11:01'))
  await expect(form.getByRole('alert')).toHaveText('Choose two exact UTC times from observed source bars.')
  await form.getByRole('group', { name: 'End', exact: true }).getByLabel('Time (UTC)', { exact: true }).fill(at('14:11:00'))
  await form.getByRole('button', { name: 'Save theil–sen regression', exact: true }).click()
  await expect(form).toBeHidden()
  const readout = pane.getByRole('group', { name: title + ' values', exact: true })
  const fit = ['Fitted start -5', 'Fitted end 9.4', 'Median absolute residual 0.6', 'Observations 7']
  await expect(readout.locator(':scope > span')).toHaveText(fit)

  await page.getByLabel('Primary chart type').selectOption('confirmed-swings')
  for (const [second, expected] of [['14:10:59', 'Waiting for both source anchors'], ['14:11:00', fit]]) {
    await pane.getByLabel('Known through (UTC)').fill(at(second))
    await pane.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
    if (typeof expected === 'string') await expect(readout).toHaveText(expected)
    else await expect(readout.locator(':scope > span')).toHaveText(expected)
  }
  await page.getByLabel('Primary chart type').selectOption('candles')
  await pane.getByText('Timeframe', { exact: true }).click()
  await pane.getByLabel('Source interval (seconds)').fill('60')
  await pane.getByLabel('Target interval (seconds)').fill('180')
  await pane.getByRole('button', { name: 'Apply timeframe', exact: true }).click()
  await expect(pane.getByTestId('viewport')).toHaveText('1–5 of 5')
  await expect(readout.locator(':scope > span')).toHaveText(fit)

  const backup = await downloadWorkspace(page)
  expect(backup.version).toBe(116)
  expect(backup.manifest.series).toEqual(before.manifest.series)
  expect(backup.manifest.preferences.annotations['LOCAL:ROBUST'][0]).toMatchObject({
    kind: 'theil-sen-regression', lower: Date.parse(at('14:00:00')) / 1000,
    upper: Date.parse(at('14:11:00')) / 1000,
  })
  for (const bundle of [before, backup]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, bundle)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (bundle === before) await expect(readout).toHaveCount(0)
    else await expect(readout.locator(':scope > span')).toHaveText(fit)
  }
  await page.reload()
  await expect(readout.locator(':scope > span')).toHaveText(fit)
})

test('Theil–Sen Regression reports the 512-observation limit without saving an invalid drawing', async ({ page }) => {
  await page.goto('/')
  const start = Date.parse(at('14:00:00')) / 1000
  const rows = Array.from({ length: 513 }, (_, index) => [start + 60 * index, -2, -2, -2, -2, 0].join(','))
  await openImport(page, 'BOUND', [header, ...rows].join('\n'))
  await submitImport(page, 'BOUND')
  const pane = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const end = index => new Date((start + index * 60) * 1000).toISOString().replace('.000Z', 'Z')
  const form = await editDrawing(pane, end(0), end(512))
  await expect(form.getByRole('alert')).toHaveText('Theil–Sen regression accepts up to 512 observed closes between the anchors.')
  await expect(pane.getByRole('group', { name: title + ' values', exact: true })).toHaveCount(0)
  await form.getByRole('group', { name: 'End', exact: true }).getByLabel('Time (UTC)', { exact: true }).fill(end(511))
  await form.getByRole('button', { name: 'Save theil–sen regression', exact: true }).click()
  await expect(form).toBeHidden()
  await expect(pane.getByRole('group', { name: title + ' values', exact: true }).locator(':scope > span')).toHaveText([
    'Fitted start -2', 'Fitted end -2', 'Median absolute residual 0', 'Observations 512',
  ])
})
