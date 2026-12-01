import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const at = time => '2025-06-05T' + time + 'Z'

async function verifyErrorBand({ page, context }, { title, kind, colors, minimum, maximum, version }) {
  const label = title.toLowerCase()
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-regression-diagnostics.csv', import.meta.url), 'utf8')
  await page.addInitScript(colors => {
    const proto = CanvasRenderingContext2D.prototype
    const { scale, beginPath, moveTo, lineTo, stroke } = proto
    const paths = new WeakMap()
    const primary = ctx => ctx.canvas.getAttribute('aria-label')?.startsWith('MEANERROR interactive') &&
      ctx.canvas.closest('[aria-label="Primary chart pane"]')
    proto.scale = function (...args) {
      if (primary(this)) window.meanErrorPaths = []
      return scale.apply(this, args)
    }
    proto.beginPath = function () {
      if (primary(this)) paths.set(this, [])
      return beginPath.call(this)
    }
    for (const [method, original] of [['moveTo', moveTo], ['lineTo', lineTo]]) {
      proto[method] = function (x, y) {
        paths.get(this)?.push([x, y])
        return original.call(this, x, y)
      }
    }
    proto.stroke = function (...args) {
      if (primary(this) && colors.includes(this.strokeStyle))
        window.meanErrorPaths.push(paths.get(this))
      return stroke.apply(this, args)
    }
  }, colors)
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'MEANERROR', source)
  await submitImport(page, 'MEANERROR')
  const pane = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const before = await downloadWorkspace(page)
  const form = pane.getByRole('form', { name: title, exact: true })
  const anchor = label => form.getByRole('group', { name: label, exact: true }).getByLabel('Time (UTC)', { exact: true })
  const save = form.getByRole('button', { name: 'Save ' + label, exact: true })
  await pane.getByRole('button', { name: 'New ' + label, exact: true }).click()
  await anchor('Start').fill(at('14:00:00'))
  await anchor('End').fill(at('14:03:00'))
  await save.click()
  await expect(form.getByRole('alert')).toHaveText('Choose two exact UTC times from observed source bars.')
  await anchor('End').fill(at('14:01:00'))
  await save.click()
  await expect(form.getByRole('alert')).toHaveText(title + ' needs at least three observed closes.')
  await anchor('End').fill(at('14:02:00'))
  await save.click()
  await expect(form).toBeHidden()
  const legend = pane.getByRole('group', { name: title + ' values', exact: true })
  await expect(legend.locator(':scope > span')).toHaveText([
    'Fitted start -3', 'Fitted end -3', 'Minimum standard error 0', 'Maximum standard error 0', 'Observations 3',
  ])
  await expect.poll(() => page.evaluate(() => window.meanErrorPaths?.map(path => path.length))).toEqual([3])

  await pane.getByRole('button', { name: 'Edit ' + title }).click()
  await anchor('End').fill(at('14:08:00'))
  await save.click()
  const late = ['Fitted start -4.583333', 'Fitted end 2.333333', 'Minimum standard error ' + minimum,
    'Maximum standard error ' + maximum, 'Observations 8']
  await expect(legend.locator(':scope > span')).toHaveText(late)
  await expect.poll(() => page.evaluate(() => window.meanErrorPaths?.map(path => path.length))).toEqual([8, 8, 8])
  const [center, lower, upper] = await page.evaluate(() => window.meanErrorPaths)
  const widths = center.map(([, y], index) => {
    expect(lower[index][1]).toBeGreaterThan(y)
    expect(upper[index][1]).toBeLessThan(y)
    expect((lower[index][1] + upper[index][1]) / 2).toBeCloseTo(y)
    return lower[index][1] - y
  })
  expect(widths[0]).toBeCloseTo(widths[7])
  expect(widths[3]).toBeCloseTo(widths[4])
  for (let index = 0; index < 3; index++) expect(widths[index]).toBeGreaterThan(widths[index + 1])

  await page.getByLabel('Primary chart type').selectOption('confirmed-swings')
  for (const [time, expected] of [['14:07:59', null], ['14:08:00', late], ['14:07:59', null], ['14:08:00', late]]) {
    await pane.getByLabel('Known through (UTC)').fill(at(time))
    await pane.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
    if (expected) await expect(legend.locator(':scope > span')).toHaveText(expected)
    else await expect(legend).toHaveText('Waiting for both source anchors')
  }
  await page.getByLabel('Primary chart type').selectOption('candles')
  await pane.getByText('Timeframe', { exact: true }).click()
  await pane.getByLabel('Source interval (seconds)').fill('60')
  await pane.getByLabel('Target interval (seconds)').fill('180')
  await pane.getByRole('button', { name: 'Apply timeframe', exact: true }).click()
  await expect(pane.getByTestId('viewport')).toHaveText('1–3 of 3')
  await expect.poll(() => page.evaluate(() => window.meanErrorPaths?.map(path => path.length))).toEqual([3, 3, 3])
  await expect(legend.locator(':scope > span')).toHaveText(late)

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(version)
  expect(saved.manifest.series).toEqual(before.manifest.series)
  expect(saved.manifest.preferences.annotations['LOCAL:MEANERROR'][0]).toMatchObject({
    kind, lower: Date.parse(at('14:00:00')) / 1000, upper: Date.parse(at('14:08:00')) / 1000,
  })
  for (const backup of [before, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    if (backup === before) await expect(legend).toHaveCount(0)
    else await expect(legend.locator(':scope > span')).toHaveText(late)
  }
  await page.reload()
  await expect(legend.locator(':scope > span')).toHaveText(late)
}

test('mean error band uses exact anchors and narrows at the center through offline cutoff and rollup', async ({ page, context }) => {
  await verifyErrorBand({ page, context }, {
    title: 'Regression Mean Error Band', kind: 'regression-mean-error-band', colors: ['#e4bca0', '#af856e'],
    minimum: '0.833999', maximum: '1.487659', version: 123,
  })
})

test('prediction error band reproduces exact widths through offline cutoff, rollup and restore', async ({ page, context }) => {
  await verifyErrorBand({ page, context }, {
    title: 'Regression Prediction Error Band', kind: 'regression-prediction-error-band', colors: ['#b2c873', '#879953'],
    minimum: '2.450931', maximum: '2.743107', version: 126,
  })
})
