import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

const title = 'Quadratic Regression Channel'
const at = time => '2025-06-03T' + time + 'Z'

test('quadratic channel preserves curved geometry and exact cutoff, rollup and backup evidence offline', async ({ page, context }) => {
  const source = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-quadratic-regression.csv', import.meta.url), 'utf8')
  await page.addInitScript(() => {
    const proto = CanvasRenderingContext2D.prototype
    const { scale, beginPath, moveTo, lineTo, stroke } = proto
    const paths = new WeakMap()
    const primary = ctx => ctx.canvas.getAttribute('aria-label')?.startsWith('QUADFIT interactive') &&
      ctx.canvas.closest('[aria-label="Primary chart pane"]')
    proto.scale = function (...args) {
      if (primary(this)) window.quadraticPaths = []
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
      if (primary(this) && ['#d0a6e5', '#a681b8'].includes(this.strokeStyle))
        window.quadraticPaths.push(paths.get(this))
      return stroke.apply(this, args)
    }
  })
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'QUADFIT', source)
  await submitImport(page, 'QUADFIT')
  const pane = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const before = await downloadWorkspace(page)
  const form = pane.getByRole('form', { name: title, exact: true })
  const anchor = label => form.getByRole('group', { name: label, exact: true }).getByLabel('Time (UTC)', { exact: true })
  const save = form.getByRole('button', { name: 'Save quadratic regression channel', exact: true })
  await pane.getByRole('button', { name: 'New quadratic regression channel', exact: true }).click()
  await anchor('Start').fill(at('14:00:00'))
  await anchor('End').fill(at('14:04:01'))
  await save.click()
  await expect(form.getByRole('alert')).toHaveText('Choose two exact UTC times from observed source bars.')
  await anchor('End').fill(at('14:01:00'))
  await save.click()
  await expect(form.getByRole('alert')).toHaveText('Quadratic Regression Channel needs at least three observed closes.')
  await anchor('End').fill(at('14:07:00'))
  await save.click()
  await expect(form).toBeHidden()
  const legend = pane.getByRole('group', { name: title + ' values', exact: true })
  await expect(legend.locator(':scope > span')).toHaveText([
    'Fitted start -1', 'Fitted end -1', 'Minimum fitted price -5', 'Maximum residual 0', 'Observations 5',
  ])
  await expect.poll(() => page.evaluate(() => window.quadraticPaths?.map(path => path.length))).toEqual([5])
  const [earlyCurve] = await page.evaluate(() => window.quadraticPaths)
  const ys = earlyCurve.map(([, y]) => y)
  expect(ys[0]).toBe(ys[4])
  expect(ys[1]).toBe(ys[3])
  expect(ys[2]).toBeGreaterThan(ys[1])

  await pane.getByRole('button', { name: /Edit Quadratic Regression Channel/ }).click()
  await anchor('End').fill(at('14:11:00'))
  await save.click()
  await expect(form).toBeHidden()
  const late = ['Fitted start 0.071429', 'Fitted end 17.857143', 'Minimum fitted price -6.285714',
    'Maximum residual 3.214286', 'Observations 7']
  await expect(legend.locator(':scope > span')).toHaveText(late)
  await expect.poll(() => page.evaluate(() => window.quadraticPaths?.map(path => path.length))).toEqual([7, 7, 7])
  const [curve, lower, upper] = await page.evaluate(() => window.quadraticPaths)
  for (let i = 0; i < curve.length; i++) {
    expect(lower[i][1]).toBeGreaterThan(curve[i][1])
    expect(upper[i][1]).toBeLessThan(curve[i][1])
    expect((lower[i][1] + upper[i][1]) / 2).toBeCloseTo(curve[i][1])
  }

  await page.getByLabel('Primary chart type').selectOption('confirmed-swings')
  async function cutoff(time) {
    await pane.getByLabel('Known through (UTC)').fill(at(time))
    await pane.getByRole('button', { name: 'Apply cutoff', exact: true }).click()
  }
  await cutoff('14:10:59')
  await expect(legend).toHaveText('Waiting for both source anchors')
  await cutoff('14:11:00')
  await expect(legend.locator(':scope > span')).toHaveText(late)
  await page.getByLabel('Primary chart type').selectOption('candles')
  await pane.getByText('Timeframe', { exact: true }).click()
  await pane.getByLabel('Source interval (seconds)').fill('60')
  await pane.getByLabel('Target interval (seconds)').fill('180')
  await pane.getByRole('button', { name: 'Apply timeframe', exact: true }).click()
  await expect(pane.getByTestId('viewport')).toHaveText('1–5 of 5')
  await expect.poll(() => page.evaluate(() => window.quadraticPaths?.map(path => path.length))).toEqual([4, 4, 4])
  await expect(legend.locator(':scope > span')).toHaveText(late)

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(120)
  expect(saved.manifest.series).toEqual(before.manifest.series)
  expect(saved.manifest.preferences.annotations['LOCAL:QUADFIT'][0]).toMatchObject({
    kind: 'quadratic-regression-channel', lower: Date.parse(at('14:00:00')) / 1000,
    upper: Date.parse(at('14:11:00')) / 1000,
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
})
