import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('Raff Regression Channel fits closes and encloses observed highs and lows', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-raff-regression.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'RAFF', source)
  await submitImport(page, 'RAFF')
  const prior = await downloadWorkspace(page)
  expect(prior.version).toBeLessThan(106)

  const pane = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const drawings = pane.getByRole('region', { name: 'Chart drawings', exact: true })
  const at = time => '2025-06-03T' + time + 'Z'
  const form = name => drawings.getByRole('form', { name, exact: true })
  const setAnchor = (editor, label, utc) => editor.getByRole('group', { name: label, exact: true })
    .getByLabel('Time (UTC)', { exact: true }).fill(at(utc))
  const save = name => form(name).getByRole('button', { name: 'Save ' + name.toLowerCase(), exact: true })
  const open = async name => {
    await drawings.getByRole('button', { name: 'New ' + name.toLowerCase(), exact: true }).click()
    await setAnchor(form(name), 'Start', '14:00:00')
  }
  const raff = 'Raff Regression Channel'
  await open(raff)
  await setAnchor(form(raff), 'End', '14:04:01')
  await save(raff).click()
  await expect(form(raff).getByRole('alert')).toHaveText('Choose two exact UTC times from observed source bars.')
  await setAnchor(form(raff), 'End', '14:04:00')
  await save(raff).click()
  await expect(form(raff)).toBeHidden()
  const readout = pane.getByRole('group', { name: 'Raff Regression Channel values', exact: true })
  await expect(readout.locator(':scope > span')).toHaveText([
    'Fitted start 2', 'Fitted end 6', 'Maximum high or low distance 8', 'Observations 3',
  ])
  await drawings.getByRole('button', { name: /Edit Raff Regression Channel/ }).click()
  await setAnchor(form(raff), 'End', '14:07:00')
  await save(raff).click()
  await expect(form(raff)).toBeHidden()
  const fullFit = ['Fitted start 2', 'Fitted end 10', 'Maximum high or low distance 13', 'Observations 5']
  await expect(readout.locator(':scope > span')).toHaveText(fullFit)

  const standard = 'Regression channel'
  await open(standard)
  await setAnchor(form(standard), 'End', '14:07:00')
  await save(standard).click()
  await expect(form(standard)).toBeHidden()
  const closeReadout = pane.getByRole('group', { name: 'Regression channel values', exact: true })
  await expect(closeReadout.locator(':scope > span')).toHaveText([
    'Fitted start 2', 'Fitted end 10', 'Maximum residual 0', 'Observations 5',
  ])

  await page.getByLabel('Primary chart type').selectOption('confirmed-swings')
  await pane.getByLabel('Known through (UTC)').fill(at('14:06:59'))
  await pane.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  await expect(readout).toHaveText('Waiting for both source anchors')
  await pane.getByLabel('Known through (UTC)').fill(at('14:07:00'))
  await pane.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  await expect(readout.locator(':scope > span')).toHaveText(fullFit)
  await page.getByLabel('Primary chart type').selectOption('candles')

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(106)
  expect(saved.manifest.preferences.annotations['LOCAL:RAFF'][0]).toMatchObject({
    kind: 'raff-regression-channel', lower: Date.parse(at('14:00:00')) / 1000,
    upper: Date.parse(at('14:07:00')) / 1000,
  })
  for (const backup of [prior, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === prior) await expect(readout).toHaveCount(0)
    else await expect(readout.locator(':scope > span')).toHaveText(fullFit)
  }
  await page.reload()
  await expect(readout.locator(':scope > span')).toHaveText(fullFit)
})
