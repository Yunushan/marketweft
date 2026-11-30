import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('digital filters render, export and restore exact signed values offline', async ({ page, context }) => {
  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-digital-filters.csv', import.meta.url), 'utf8')
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'FILTER', csv)
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('granted')
  await submitImport(page, 'FILTER')
  await page.getByRole('button', { name: 'Compare charts', exact: true }).click()
  await page.getByLabel('Comparison instrument').selectOption('LOCAL:FILTER')
  const preceding = await downloadWorkspace(page)
  expect(preceding.version).toBeLessThan(97)
  await page.getByRole('button', { name: /Indicators/ }).click()
  const studies = [
    ['frama_4', 'Fractal Adaptive Moving Average', '4', '2.101229'],
    ['super_smoother_4', 'SuperSmoother', '4', '1.313225'],
    ['high_pass_filter_4', 'Two-Pole High-Pass Filter', '4', '2.674707'],
    ['roofing_filter_3_5', 'Roofing Filter', '3/5', '-0.189554'],
  ]
  const formFor = (pane, name) => page.getByRole('form', { name: pane + ' chart ' + name, exact: true })
  const apply = (form, name) => form.getByRole('button', { name: 'Apply ' + name, exact: true }).click()
  const frama = formFor('Primary', studies[0][1])
  await frama.getByLabel('Fractal Adaptive Moving Average period (bars)', { exact: true }).fill('3')
  await apply(frama, studies[0][1])
  await expect(frama.getByRole('alert')).toContainText('even period')
  for (const [, name, period] of studies.slice(0, 3)) {
    const form = formFor('Primary', name)
    await form.getByRole('checkbox', { name: 'Show ' + name, exact: true }).check()
    await form.getByLabel(name + ' period (bars)', { exact: true }).fill(period)
    await apply(form, name)
  }
  for (const [pane, period] of [['Primary', '5'], ['Comparison', '6']]) {
    const form = formFor(pane, 'Roofing Filter')
    await form.getByRole('checkbox', { name: 'Show Roofing Filter', exact: true }).check()
    await form.getByLabel('Roofing smoothing period (bars)', { exact: true }).fill('3')
    if (pane === 'Primary') {
      await form.getByLabel('Roofing high-pass period (bars)', { exact: true }).fill('3')
      await apply(form, 'Roofing Filter')
      await expect(form.getByRole('alert')).toContainText('shorter')
    }
    await form.getByLabel('Roofing high-pass period (bars)', { exact: true }).fill(period)
    await apply(form, 'Roofing Filter')
  }
  await page.keyboard.press('Escape')
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const comparison = page.getByRole('region', { name: 'Comparison chart pane', exact: true })
  const verifyLegends = async () => {
    for (const [, name, period, value] of studies) {
      await expect(primary.getByRole('group', { name, exact: true })).toHaveText(name + ' ' + period + ' ' + value)
    }
    await expect(comparison.getByRole('group', { name: 'Roofing Filter', exact: true }))
      .toHaveText('Roofing Filter 3/6 -0.598389')
  }
  await verifyLegends()
  await primary.getByText('Export CSV', { exact: true }).click()
  await primary.getByLabel('Contents').selectOption('analysis')
  const [download] = await Promise.all([
    page.waitForEvent('download'), primary.getByRole('button', { name: 'Download CSV', exact: true }).click(),
  ])
  const [header, ...rows] = (await readFile(await download.path(), 'utf8')).trimEnd().split(/\r?\n/)
    .map(line => line.split(','))
  const columns = studies.map(([key]) => header.indexOf(key))
  expect(columns.every(column => column > 0)).toBe(true)
  expect(rows.map(row => columns.map(column => row[column]).join(','))).toEqual([
    ',,,',
    ',,,',
    ',,,',
    '3.094329,3.494363,-0.964051,',
    '2.990882,1.112756,-1.995621,-1.889571',
    '2.028231,-2.501564,0.260594,-1.581031',
    '0.971373,-4.116277,0.993101,0.349953',
    '0.099802,-4.196515,0.450844,0.976339',
    '-0.618968,-4.04486,0.156697,0.606808',
    '-1.036406,-2.359797,1.571875,1.206729',
    '-0.41641,1.78857,1.108422,1.979161',
    '2.180006,4.043009,-2.232671,-0.136507',
    '2.157085,1.804399,-1.8681,-2.553057',
    '2.101229,1.313225,2.674707,-0.189554',
  ])
  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(97)
  expect(saved.manifest.preferences.studies.primary.roofing_filter).toEqual({
    enabled: true, period: 3, roofingHighPeriod: 5,
  })
  expect(saved.manifest.preferences.studies.comparison.roofing_filter).toEqual({
    enabled: true, period: 3, roofingHighPeriod: 6,
  })
  for (const backup of [preceding, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === preceding) await expect(primary.getByRole('group', { name: 'Roofing Filter', exact: true })).toHaveCount(0)
    else await verifyLegends()
  }
  await page.reload()
  await verifyLegends()
})
