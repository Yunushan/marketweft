import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('Bézier drawings preserve precise signed midpoints, UTC interpolation and offline edits', async ({ page, context }) => {
  await page.addInitScript(() => {
    const proto = CanvasRenderingContext2D.prototype
    const { scale, beginPath, moveTo, lineTo, stroke } = proto
    const paths = new WeakMap()
    const primary = ctx => ctx.canvas.getAttribute('aria-label')?.startsWith('CURVES interactive') &&
      ctx.canvas.closest('[aria-label="Primary chart pane"]')
    proto.scale = function (...args) {
      if (primary(this)) window.curvePaths = {}
      return scale.apply(this, args)
    }
    proto.beginPath = function () {
      if (primary(this)) paths.set(this, [])
      return beginPath.call(this)
    }
    for (const [name, original] of [['moveTo', moveTo], ['lineTo', lineTo]]) {
      proto[name] = function (x, y) {
        paths.get(this)?.push([x, y])
        return original.call(this, x, y)
      }
    }
    proto.stroke = function (...args) {
      if (primary(this) && ['#83cdbc', '#aaa7ec'].includes(this.strokeStyle)) {
        window.curvePaths[this.strokeStyle] = paths.get(this)
      }
      return stroke.apply(this, args)
    }
  })
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)

  const origin = Date.parse('2025-06-03T14:00:00Z') / 1000
  const iso = offset => new Date((origin + offset) * 1000).toISOString().replace('.000Z', 'Z')
  const csv = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-bezier-drawings.csv', import.meta.url), 'utf8')
  await openImport(page, 'CURVES', csv)
  await submitImport(page, 'CURVES')
  const drawing = page.getByRole('region', { name: 'Primary chart pane', exact: true })
    .getByRole('region', { name: 'Chart drawings', exact: true })
  const prior = await downloadWorkspace(page)
  const formFor = name => drawing.getByRole('form', { name, exact: true })
  const newCurve = name => drawing.getByRole('button', { name: 'New ' + name.toLowerCase(), exact: true }).click()
  const save = name => formFor(name).getByRole('button', { name: 'Save ' + name.toLowerCase(), exact: true }).click()
  const anchor = (name, label) => formFor(name).getByRole('group', { name: label, exact: true })
  const fill = async (name, label, offset, price) => {
    await anchor(name, label).getByLabel('Time (UTC)').fill(iso(offset))
    await anchor(name, label).getByLabel('Price', { exact: true }).fill(price)
  }
  const quadratic = 'Quadratic Bézier curve'
  await newCurve(quadratic)
  await fill(quadratic, 'Start', 0, '-3')
  await fill(quadratic, 'Control', 241, '-1.000001')
  await fill(quadratic, 'End', 240, '3')
  await save(quadratic)
  await expect(formFor(quadratic).getByRole('alert')).toContainText('control times must run from start to end')
  await fill(quadratic, 'Control', 59, '-1.000001')
  await save(quadratic)

  const cubic = 'Cubic Bézier curve'
  await newCurve(cubic)
  await fill(cubic, 'Start', 0, '-3')
  await fill(cubic, 'First control', 59, '5.000001')
  await fill(cubic, 'Second control', 157, '-5')
  await fill(cubic, 'End', 419, '3')
  await save(cubic)
  const midpoint = () => drawing.locator('dl[aria-label="Curve midpoint"] dd')
  await expect(midpoint()).toHaveText(['-0.5000005', '2025-06-03T14:01:29.500Z', '0.000000375', '2025-06-03T14:02:13.375Z'])

  const paths = () => page.evaluate(() => window.curvePaths)
  await expect.poll(async () => Object.values(await paths()).map(path => path.length)).toEqual([97, 97])
  const { '#83cdbc': q, '#aaa7ec': c } = await paths()
  const columnWidth = (q.at(-1)[0] - q[0][0]) / 4
  expect(q[48][0]).toBeCloseTo(q[0][0] + columnWidth * (1 + 29.5 / 97))
  expect(c[48][0]).toBeCloseTo(q[0][0] + columnWidth * (1 + 73.375 / 97))
  expect(q[48][1]).toBeGreaterThan(c[48][1])
  expect(c[48][1]).toBeGreaterThan(c.at(-1)[1])

  await drawing.getByRole('button', { name: /^Edit Cubic Bézier curve/ }).click()
  await anchor(cubic, 'First control').getByLabel('Price', { exact: true }).fill('4')
  await save(cubic)
  await expect(midpoint()).toHaveText(['-0.5000005', '2025-06-03T14:01:29.500Z', '-0.375', '2025-06-03T14:02:13.375Z'])
  const updated = await downloadWorkspace(page)
  expect(updated.version).toBe(98)
  expect(updated.manifest.preferences.annotations['LOCAL:CURVES']).toMatchObject([
    { kind: 'quadratic-curve', points: [{ time: origin, ticks: -3000000 }, { time: origin + 59, ticks: -1000001 }, { time: origin + 240, ticks: 3000000 }] },
    { kind: 'cubic-curve', points: [{ time: origin, ticks: -3000000 }, { time: origin + 59, ticks: 4000000 }, { time: origin + 157, ticks: -5000000 }, { time: origin + 419, ticks: 3000000 }] },
  ])
  expect(updated.manifest.series).toEqual(prior.manifest.series)
  for (const backup of [prior, updated]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(midpoint()).toHaveCount(backup === updated ? 4 : 0)
  }
  await page.reload()
  await expect(midpoint()).toHaveText(['-0.5000005', '2025-06-03T14:01:29.500Z', '-0.375', '2025-06-03T14:02:13.375Z'])
})
