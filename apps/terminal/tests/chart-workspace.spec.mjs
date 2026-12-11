import { expect, test } from './fixtures.mjs'
import { catalogContents, downloadWorkspace, openImport, selectBackup, submitImport } from './catalog-fixtures.mjs'

test('links independent panes and restores chart types, drawings and studies from a backup', async ({ page, browser }) => {
  await page.goto('/')
  const primary = page.getByRole('region', { name: 'Primary chart' })
  const secondary = page.getByRole('region', { name: 'Comparison chart' })
  await page.getByLabel('Compare instrument').selectOption('NASDAQ:AAPL')
  await expect(secondary.getByText('NASDAQ:AAPL', { exact: true })).toBeVisible()
  const canvas = primary.locator('canvas')
  await canvas.hover({ position: { x: 50, y: 70 } })
  await expect(secondary.locator('.linked-cursor')).toHaveText(await primary.locator('.ohlc time').textContent())
  await primary.getByLabel('Chart type').selectOption('Line')
  await expect(primary.locator('canvas')).toHaveAttribute('aria-label', /interactive Line/)
  const linePixels = await canvas.evaluate(el => el.toDataURL())
  await primary.getByLabel('Chart type').selectOption('Area')
  await expect.poll(() => canvas.evaluate(el => el.toDataURL())).not.toBe(linePixels)
  await secondary.getByLabel('Chart type').selectOption('Heikin Ashi')
  await expect(secondary.locator('canvas')).toHaveAttribute('aria-label', /Heikin Ashi/)
  const persisted = async () => (await catalogContents(page)).meta.preferences.charts
  await expect.poll(async () => (await persisted()).comparison.kind).toBe('Heikin Ashi')

  async function draw(kind, x, y, endX = x, endY = y) {
    await primary.getByLabel('Drawing tool').selectOption(kind)
    await canvas.scrollIntoViewIfNeeded()
    const box = await canvas.boundingBox()
    await page.mouse.move(box.x + x, box.y + y)
    await page.mouse.down()
    await page.mouse.move(box.x + endX, box.y + endY, { steps: 5 })
    await page.mouse.up()
  }
  await draw('Horizontal level', 105, 67)
  await expect.poll(async () => (await persisted()).drawings.length).toBe(1)
  const original = (await persisted()).drawings[0]
  await draw('', 105, 67, 130, 95)
  await expect.poll(async () => (await persisted()).drawings[0].start.priceTicks).not.toBe(original.start.priceTicks)
  await draw('Trend line', 53, 92, 160, 56)
  await expect.poll(async () => (await persisted()).drawings.length).toBe(2)
  const trend = (await persisted()).drawings.find(drawing => drawing.kind === 'Trend line')
  await draw('', 160, 56, 190, 65)
  await expect.poll(async () => (await persisted()).drawings.find(drawing => drawing.id === trend.id).end.time)
    .not.toBe(trend.end.time)
  await draw('Measurement', 73, 120, 185, 100)
  await expect.poll(async () => (await persisted()).drawings.length).toBe(3)
  const measurement = (await persisted()).drawings.find(drawing => drawing.kind === 'Measurement')
  await draw('', 185, 100, 215, 105)
  await expect.poll(async () => (await persisted()).drawings.find(drawing => drawing.id === measurement.id).end.time)
    .not.toBe(measurement.end.time)
  await primary.getByRole('button', { name: 'Zoom in' }).click()
  const drawings = (await persisted()).drawings

  await page.getByRole('button', { name: /Indicators/ }).click()
  for (const name of ['RSI', 'MACD', 'ATR', 'Bollinger Bands', 'Session VWAP']) {
    await page.getByRole('checkbox', { name, exact: true }).check()
  }
  await page.getByLabel('RSI period').fill('5')
  await page.getByRole('button', { name: 'Save studies' }).click()
  await expect.poll(async () => (await persisted()).studies.rsi).toEqual([5, 1, 1])
  await page.keyboard.press('Escape')
  await expect(primary.getByLabel('Latest study values').locator('dt')).toHaveText([
    'RSI', 'MACD', 'ATR', 'Bollinger Bands', 'Session VWAP',
  ])

  await page.reload()
  await expect(secondary.getByLabel('Chart type')).toHaveValue('Heikin Ashi')
  await expect(primary.getByLabel('Chart type')).toHaveValue('Area')
  await primary.getByText('Drawings (3)').click()
  await expect(primary.getByRole('button', { name: /Remove (horizontal level|trend line|measurement)/ })).toHaveCount(3)
  expect((await persisted()).drawings).toEqual(drawings)

  await secondary.getByLabel('Interval unit').selectOption('weeks')
  await secondary.getByRole('button', { name: 'Apply interval' }).click()
  await expect.poll(async () => (await persisted()).comparison.interval?.unit).toBe('weeks')
  const bundle = await downloadWorkspace(page)
  const context = await browser.newContext()
  try {
    const clean = await context.newPage()
    await clean.goto(page.url())
    await clean.getByRole('button', { name: 'Workspace backup' }).click()
    await selectBackup(clean, bundle)
    await clean.getByRole('button', { name: /Restore workspace/ }).click()
    await expect(clean.getByText('Workspace restored.')).toBeVisible()
    expect((await catalogContents(clean)).meta.preferences.charts).toEqual((await persisted()))
  } finally {
    await context.close()
  }
})

test('uses a saved dated session calendar for custom intervals and preserves source bars', async ({ page }) => {
  await page.goto('/')
  const csv = [
    'time,open,high,low,close,volume',
    '2025-03-07T14:30:00Z,10,13,9,12,2',
    '2025-03-07T15:00:00Z,12,16,11,14,3',
    '2025-03-07T16:30:00Z,14,15,11,12,4',
    '2025-03-10T13:30:00Z,20,25,19,21,5',
    '2025-03-10T14:00:00Z,21,23,18,22,6',
    '2025-03-11T16:45:00Z,22,25,20,24,7',
  ].join('\n')
  await openImport(page, 'SESSION', csv)
  await submitImport(page, 'SESSION')
  const pane = page.getByRole('region', { name: 'Primary chart' })
  await pane.getByText('Session calendar', { exact: true }).click()
  await pane.getByLabel('Session calendar CSV').setInputFiles({
    name: 'sessions.csv', mimeType: 'text/csv',
    buffer: Buffer.from([
      'date,open_utc,close_utc,utc_offset_minutes,kind',
      '2025-03-07,2025-03-07T14:30:00Z,2025-03-07T21:00:00Z,-300,regular',
      '2025-03-10,2025-03-10T13:30:00Z,2025-03-10T20:00:00Z,-240,regular',
      '2025-03-11,2025-03-11T13:30:00Z,2025-03-11T17:00:00Z,-240,early',
    ].join('\n')),
  })
  await expect(pane.getByText('Session calendar loaded')).toBeVisible()
  for (const [unit, count, bars] of [['minutes', '45', 4], ['hours', '1', 4], ['days', '1', 3], ['weeks', '1', 2]]) {
    await pane.getByLabel('Interval unit').selectOption(unit)
    await pane.getByLabel('Interval size').fill(count)
    await pane.getByRole('button', { name: 'Apply interval' }).click()
    await expect(pane.getByTestId('viewport')).toHaveText(`1–${bars} of ${bars}`)
    await expect.poll(async () => (await catalogContents(page)).meta.preferences.charts.primary.interval.unit).toBe(unit)
  }
  await expect(pane.locator('.ohlc')).toContainText('Vol 18')
  await page.reload()
  await expect(pane.getByLabel('Interval unit')).toHaveValue('weeks')
  await expect(pane.getByTestId('viewport')).toHaveText('1–2 of 2')
  expect((await catalogContents(page)).series[0].csv).toBe(csv)

  const canvas = pane.locator('canvas')
  await canvas.evaluate(el => {
    const ctx = el.getContext('2d')
    const paths = { price: [], area: [] }
    let points = []
    const methods = {
      beginPath: ctx.beginPath.bind(ctx), moveTo: ctx.moveTo.bind(ctx),
      lineTo: ctx.lineTo.bind(ctx), stroke: ctx.stroke.bind(ctx), fill: ctx.fill.bind(ctx),
    }
    ctx.beginPath = () => { points = []; methods.beginPath() }
    ctx.moveTo = (x, y) => { points.push([x, y]); methods.moveTo(x, y) }
    ctx.lineTo = (x, y) => { points.push([x, y]); methods.lineTo(x, y) }
    ctx.stroke = () => {
      if (Math.abs(ctx.lineWidth - 1.6) < 0.001) paths.price = points.slice()
      methods.stroke()
    }
    ctx.fill = () => {
      if (points.length >= 5) paths.area = points.slice()
      methods.fill()
    }
    el.chartPaths = paths
  })
  const height = (await canvas.boundingBox()).height
  const priceBottom = 19 + (height - 28 - 19) * 0.8 - 13
  function ordinate(close) {
    return 19 + (26.12 - close) / (26.12 - 7.88) * (priceBottom - 19)
  }
  await pane.getByLabel('Chart type').selectOption('Line')
  await expect.poll(() => canvas.evaluate(el => el.chartPaths.price.length)).toBeGreaterThan(1)
  const line = await canvas.evaluate(el => el.chartPaths.price)
  expect(line[0][1]).toBeCloseTo(ordinate(12), 1)
  expect(line.at(-1)[1]).toBeCloseTo(ordinate(24), 1)
  await pane.getByLabel('Chart type').selectOption('Area')
  await expect.poll(() => canvas.evaluate(el => el.chartPaths.area.length)).toBeGreaterThan(4)
  const area = await canvas.evaluate(el => el.chartPaths.area)
  expect(area.slice(0, -2)).toEqual(line)
  expect(area.at(-1)[1]).toBeCloseTo(priceBottom, 1)
})
