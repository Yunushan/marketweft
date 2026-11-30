import { expect, test } from './fixtures.mjs'
import { downloadWorkspace, header, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('Fibonacci arcs preserve exact intersections, orientation and editable anchors offline', async ({ page, context }) => {
  await page.addInitScript(() => {
    const proto = CanvasRenderingContext2D.prototype
    const { arc, scale } = proto
    proto.scale = function (...values) {
      if (this.canvas.getAttribute('aria-label')?.startsWith('FIBARCS interactive ')) this.canvas.fibonacciArcs = []
      return scale.apply(this, values)
    }
    proto.arc = function (x, y, radius, start, end, ...other) {
      if (this.canvas.fibonacciArcs && this.strokeStyle === '#86b4e9') {
        this.canvas.fibonacciArcs.push({ x, y, radius, start, end })
      }
      return arc.call(this, x, y, radius, start, end, ...other)
    }
  })
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)

  const epoch = Date.parse('2025-06-03T14:00:00Z') / 1000
  const time = offset => new Date((epoch + offset) * 1000).toISOString().replace('.000Z', 'Z')
  const csv = [header, ...[0, 60, 240, 360, 540, 660, 780, 960].map((offset, index) =>
    [epoch + offset, 0, 20, -20, 1, index + 1].join(','))].join('\n')
  await openImport(page, 'FIBARCS', csv)
  await submitImport(page, 'FIBARCS')
  const prior = await downloadWorkspace(page)
  expect(prior.version).toBeLessThan(105)
  const primary = page.getByRole('region', { name: 'Primary chart pane', exact: true })
  const drawings = primary.getByRole('region', { name: 'Chart drawings', exact: true })
  await drawings.getByRole('button', { name: 'New fibonacci arcs', exact: true }).click()
  const form = drawings.getByRole('form', { name: 'Fibonacci arcs', exact: true })
  const save = form.getByRole('button', { name: 'Save fibonacci arcs', exact: true })
  async function anchor(label, offset, price) {
    const group = form.getByRole('group', { name: label, exact: true })
    await group.getByLabel('Time (UTC)').fill(time(offset))
    await group.getByLabel('Price', { exact: true }).fill(String(price))
  }
  await anchor('Starting extreme', 0, -5)
  await anchor('Ending extreme', 0, 5)
  await save.click()
  await expect(form.getByRole('alert')).toHaveText('Fibonacci arcs need a later ending extreme and two different prices.')
  await anchor('Ending extreme', 540, 5)
  await save.click()
  await expect(form).toBeHidden()

  const summary = drawings.getByText('Fibonacci arc levels', { exact: true })
  const table = drawings.getByRole('table', { name: 'Fibonacci arc baseline intersections', exact: true })
  const checkLevels = async prices => {
    if (!await table.isVisible()) await summary.click()
    const rows = table.locator('tbody tr')
    await expect(rows).toHaveCount(4)
    for (const [index, ratio] of ['0.236×', '0.382×', '0.5×', '0.618×'].entries()) {
      await expect(rows.nth(index).locator('th,td')).toHaveText([ratio, ['-127', '-206', '-270', '-334'][index], prices[index]])
    }
  }
  await checkLevels(['2.64', '1.18', '0', '-1.18'])
  const canvas = primary.getByLabel(/FIBARCS interactive candlestick/)
  async function geometry(from, to) {
    await expect.poll(() => canvas.evaluate(element => element.fibonacciArcs?.length)).toBe(4)
    const arcs = await canvas.evaluate(element => element.fibonacciArcs)
    expect(arcs[2].radius).toBeGreaterThan(0)
    expect(arcs.map(arc => Math.round(500 * arc.radius / arcs[2].radius))).toEqual([236, 382, 500, 618])
    for (const arc of arcs) {
      expect(arc.x).toBe(arcs[0].x)
      expect(arc.y).toBe(arcs[0].y)
      expect(arc.start).toBe(from)
      expect(arc.end).toBe(to)
    }
    return arcs[2]
  }
  const rising = await geometry(0, Math.PI)
  await primary.getByRole('button', { name: 'Zoom in', exact: true }).click()
  expect((await geometry(0, Math.PI)).radius).not.toBeCloseTo(rising.radius)

  await drawings.getByRole('button', { name: /Edit Fibonacci arcs/ }).click()
  await anchor('Starting extreme', 0, 5)
  await anchor('Ending extreme', 540, -5)
  await save.click()
  await expect(form).toBeHidden()
  await checkLevels(['-2.64', '-1.18', '0', '1.18'])
  expect((await geometry(Math.PI, 2 * Math.PI)).y).toBeGreaterThan(rising.y)

  const saved = await downloadWorkspace(page)
  expect(saved.version).toBe(105)
  expect(saved.manifest.preferences.annotations['LOCAL:FIBARCS'][0]).toMatchObject({
    kind: 'fibonacci-arcs', start: { time: epoch, ticks: 5000000 }, end: { time: epoch + 540, ticks: -5000000 },
  })
  expect(saved.manifest.series).toEqual(prior.manifest.series)
  for (const backup of [prior, saved]) {
    await page.getByRole('button', { name: 'Workspace backup', exact: true }).click()
    await selectBackup(page, backup)
    await page.getByRole('button', { name: 'Restore workspace', exact: true }).click()
    await expect(page.getByText('Workspace restored.', { exact: true })).toBeVisible()
    await expect(summary).toHaveCount(backup === prior ? 0 : 1)
  }
  await page.reload()
  await checkLevels(['-2.64', '-1.18', '0', '1.18'])
  await geometry(Math.PI, 2 * Math.PI)
})
