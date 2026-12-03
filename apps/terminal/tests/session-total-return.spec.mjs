import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { openImport, submitImport } from './catalog-fixtures.mjs'

async function startOffline(page, context) {
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
}

async function openTotalReturns(page) {
  const summary = page.locator('summary').filter({ hasText: /^Session total returns$/ })
  await summary.click()
  return page.locator('details').filter({ has: summary })
}

test('total-return replay links the known split and ex-date cash and rewinds exact evidence offline', async ({ page, context }) => {
  await startOffline(page, context)
  await page.getByRole('button', { name: 'Historical replay', exact: true }).click()
  await page.getByRole('button', { name: 'Start total-return demo', exact: true }).click()
  const panel = await openTotalReturns(page)
  const table = panel.getByRole('table', { name: 'Total return across completed sessions', exact: true })
  const row = date => table.getByRole('row', { name: new RegExp('^' + date) }).getByRole('cell')
  const next = page.getByRole('button', { name: 'Next event', exact: true })
  const previous = page.getByRole('button', { name: 'Previous event', exact: true })
  const last = page.locator('.replay-state time').last()
  const kind = page.locator('.replay-state strong')
  const through = async (at, label = 'Bar observed') => {
    for (let index = 0; index < 48; index++) {
      if (await last.count() && await last.getAttribute('datetime') === at && await kind.textContent() === label) return
      await next.click()
    }
    throw new Error('Could not reach ' + at)
  }
  const download = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      panel.getByRole('button', { name: 'Download session total returns CSV', exact: true }).click(),
    ])
    expect(file.suggestedFilename()).toBe('session-total-returns.csv')
    return readFile(await file.path(), 'utf8')
  }

  await through('2025-06-03T14:01:00Z')
  await expect(row('2025-06-03')).toHaveCount(0)
  await expect(row('2025-06-02').nth(6)).toHaveText('100')
  await through('2025-06-03T14:01:30Z')
  await expect(row('2025-06-03')).toHaveText([
    '100', '49', '2/1', '3', '2025-06-02T14:00:30Z', '1%', '101', 'Observed',
  ])
  const original = await download()
  await through('2025-06-04T14:00:15Z', 'Dividend report observed')
  await expect(row('2025-06-03')).toHaveText([
    '100', '49', '2/1', '3.5', '2025-06-04T14:00:15Z', '1.5%', '101.5', 'Observed',
  ])
  await through('2025-06-04T14:02:00Z')
  await expect(row('2025-06-04').nth(6)).toHaveText('113.928571')
  await through('2025-06-09T14:02:00Z')
  await expect(row('2025-06-05').last()).toHaveText('Missing final bar')
  await expect(row('2025-06-06').last()).toHaveText('Missing prior final bar')
  await expect(row('2025-06-09').nth(5)).toHaveText('5%')
  await expect(row('2025-06-09').nth(6)).toHaveText('Unavailable')

  const csv = (await download()).trimEnd().split('\r\n').map(line => line.split(','))
  expect(csv).toHaveLength(7)
  expect(csv.every(line => line.length === csv[0].length)).toBe(true)
  expect(csv[2].slice(-8)).toEqual([
    '1', '2025-06-02T14:01:00Z', '1', '2025-06-04T14:00:15Z', '3.5', '1.5', '101.5', 'complete',
  ])
  for (let index = 0; index < 40; index++) {
    if (await last.getAttribute('datetime') === '2025-06-03T14:01:30Z' &&
        await kind.textContent() === 'Bar observed') break
    await previous.click()
  }
  expect(await download()).toBe(original)
})

test('net session total-return replay updates withholding evidence and rewinds its offline CSV', async ({ page, context }) => {
  await startOffline(page, context)
  await page.getByRole('button', { name: 'Historical replay', exact: true }).click()
  await page.getByRole('button', { name: 'Start net total-return demo', exact: true }).click()
  const panel = await openTotalReturns(page)
  const table = panel.getByRole('table', { name: 'Net total return across completed sessions', exact: true })
  const row = date => table.getByRole('row', { name: new RegExp('^' + date) }).getByRole('cell')
  const currentEvent = page.locator('.replay-state time').last()
  const eventKind = page.locator('.replay-state strong')
  const move = async (at, buttonName = 'Next event', label) => {
    const button = page.getByRole('button', { name: buttonName, exact: true })
    for (let index = 0; index < 48; index++) {
      if (await currentEvent.count() && await currentEvent.getAttribute('datetime') === at &&
          (!label || await eventKind.textContent() === label)) return
      if (!(await button.isEnabled())) break
      await button.click()
    }
    throw new Error('Could not reach ' + at)
  }
  const download = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      panel.getByRole('button', { name: 'Download net session total returns CSV', exact: true }).click(),
    ])
    expect(file.suggestedFilename()).toBe('session-net-total-returns.csv')
    return readFile(await file.path(), 'utf8')
  }
  const cutoff = '2025-06-03T14:01:30Z'
  await move(cutoff, 'Next event', 'Bar observed')
  await expect(row('2025-06-03')).toHaveText([
    '100', '49', '2/1', 'Unavailable', '2025-06-02T14:00:30Z', 'Unavailable', 'Unavailable', 'Missing reported withholding',
  ])
  const original = await download()
  expect(original).toContain('net_cash_per_prior_share')
  expect(original).toContain('missing-withholding')
  await move('2025-06-04T14:00:15Z')
  await expect(row('2025-06-03').nth(5)).toHaveText('1%')
  await move('2025-06-04T14:00:30Z')
  await expect(row('2025-06-03').nth(5)).toHaveText('1.5%')
  await move('2025-06-05T14:00:15Z')
  await expect(row('2025-06-03').nth(3)).toHaveText('0')
  await expect(row('2025-06-03').nth(5)).toHaveText('-2%')
  await move('2025-06-09T14:02:00Z', 'Next event', 'Bar observed')
  await expect(row('2025-06-04').nth(6)).toHaveText('112.806122')
  await expect(row('2025-06-05').last()).toHaveText('Missing final bar')
  await expect(row('2025-06-09').nth(6)).toHaveText('Unavailable')
  await move(cutoff, 'Previous event', 'Bar observed')
  expect(await download()).toBe(original)
})

test('total-return evidence requires redistribution permission to export', async ({ page, context }) => {
  const fixture = kind => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-total-return-' + kind + '.csv', import.meta.url))
  const [bars, calendar] = await Promise.all([fixture('bars'), fixture('sessions')])
  await startOffline(page, context)
  await openImport(page, 'TOTALRIGHTS', bars.toString())
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Automated use', exact: true }).selectOption('granted')
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('restricted')
  await submitImport(page, 'TOTALRIGHTS')
  await page.getByRole('button', { name: 'Historical replay', exact: true }).click()
  await page.getByLabel('Session calendar CSV', { exact: true }).setInputFiles({
    name: 'total-return-sessions.csv', mimeType: 'text/csv', buffer: calendar,
  })
  await page.getByLabel('Bar interval in seconds', { exact: true }).fill('60')
  await page.getByRole('button', { name: 'Start replay', exact: true }).click()
  const panel = await openTotalReturns(page)
  await panel.getByLabel('Quote currency', { exact: true }).fill('USD')
  await panel.getByRole('button', { name: 'Apply quote currency', exact: true }).click()
  const next = page.getByRole('button', { name: 'Next event', exact: true })
  for (let index = 0; index < 3; index++) await next.click()
  await expect(panel.getByRole('table', { name: 'Total return across completed sessions', exact: true })).toBeVisible()
  await expect(panel.getByRole('button', { name: 'Download session total returns CSV', exact: true })).toBeDisabled()
})

async function openBenchmarkDemo(page, net = false) {
  await page.getByRole('button', { name: 'Historical replay', exact: true }).click()
  await page.getByRole('button', { name: net ? 'Start net total-return demo' : 'Start total-return demo', exact: true }).click()
  await openTotalReturns(page)
  const summary = page.locator('summary').filter({ hasText: /^Compare with a benchmark$/ })
  await summary.click()
  return page.locator('details').filter({ has: summary }).last()
}

test('benchmark comparison uses both known vintages and preserves missing evidence on offline rewind', async ({ page, context }) => {
  await startOffline(page, context)
  const panel = await openBenchmarkDemo(page)
  await panel.getByRole('button', { name: 'Load benchmark demo', exact: true }).click()
  const table = panel.getByRole('table', { name: 'Session total returns against benchmark', exact: true })
  const row = date => table.getByRole('row', { name: new RegExp('^' + date) }).getByRole('cell')
  const through = async (timestamp, label = 'Bar observed', direction = 'Next') => {
    const clock = page.locator('.replay-state time').last()
    const kind = page.locator('.replay-state strong')
    const step = page.getByRole('button', { name: direction + ' event', exact: true })
    for (let i = 0; i < 48; i++) {
      if (await clock.count() && await clock.getAttribute('datetime') === timestamp && await kind.textContent() === label) return
      await step.click()
    }
    throw new Error('Could not reach ' + timestamp)
  }
  const download = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      panel.getByRole('button', { name: 'Download benchmark comparison CSV', exact: true }).click(),
    ])
    expect(file.suggestedFilename()).toBe('session-total-return-comparison.csv')
    return readFile(await file.path(), 'utf8')
  }
  await through('2025-06-03T14:01:00Z')
  await expect(row('2025-06-03')).toHaveCount(0)
  await through('2025-06-03T14:01:30Z')
  await expect(row('2025-06-03')).toHaveText(['1%', '0.75%', '0.25 pp', '101', '100.75', 'Observed', 'Observed'])
  const original = await download()
  await through('2025-06-04T14:00:15Z', 'Dividend report observed')
  await expect(row('2025-06-03').nth(2)).toHaveText('0.75 pp')
  await through('2025-06-04T14:01:00Z')
  await expect(row('2025-06-03')).toHaveText(['1.5%', '1.75%', '-0.25 pp', '101.5', '101.75', 'Observed', 'Observed'])
  await through('2025-06-09T14:02:00Z')
  await expect(row('2025-06-05').nth(5)).toHaveText('Missing final bar')
  await expect(row('2025-06-05').nth(6)).toHaveText('Observed')
  await expect(row('2025-06-09')).toHaveText([
    '5%', 'Unavailable', 'Unavailable', 'Unavailable', 'Unavailable', 'Observed', 'Missing prior final bar',
  ])
  const [header, ...rows] = (await download()).trimEnd().split('\r\n').map(line => line.split(','))
  const field = (row, name) => rows[row][header.indexOf(name)]
  expect(field(1, 'active_return_percentage_points')).toBe('-0.25')
  expect(field(1, 'benchmark_dividend_report_at_utc')).toBe('2025-06-04T14:01:00Z')
  expect(field(5, 'active_return_percentage_points')).toBe('')
  await through('2025-06-03T14:01:30Z', 'Bar observed', 'Previous')
  expect(await download()).toBe(original)
})

test('net benchmark comparison rewinds independently reported withholding and preserves exact zero', async ({ page, context }) => {
  await startOffline(page, context)
  const panel = await openBenchmarkDemo(page, true)
  await panel.getByRole('button', { name: 'Load benchmark demo', exact: true }).click()
  const table = panel.getByRole('table', { name: 'Net session total returns against benchmark', exact: true })
  const row = table.getByRole('row', { name: /^2025-06-03/ }).getByRole('cell')
  const stepTo = async (timestamp, label = 'Bar observed', direction = 'Next') => {
    const clock = page.locator('.replay-state time').last()
    const kind = page.locator('.replay-state strong')
    const step = page.getByRole('button', { name: direction + ' event', exact: true })
    for (let count = 0; count < 48; count++) {
      if (await clock.count() && await clock.getAttribute('datetime') === timestamp &&
          await kind.textContent() === label) return
      if (!(await step.isEnabled())) break
      await step.click()
    }
    throw new Error('Could not reach ' + timestamp)
  }
  const download = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      panel.getByRole('button', { name: 'Download net benchmark comparison CSV', exact: true }).click(),
    ])
    expect(file.suggestedFilename()).toBe('session-net-total-return-comparison.csv')
    return readFile(await file.path(), 'utf8')
  }
  const first = '2025-06-03T14:01:30Z'
  await stepTo(first)
  await expect(row).toHaveText(['Unavailable', '0.6%', 'Unavailable', 'Unavailable', '100.6',
    'Missing reported withholding', 'Observed'])
  const original = await download()
  await stepTo('2025-06-04T14:00:15Z', 'Dividend report observed')
  await expect(row.nth(2)).toHaveText('0.4 pp')
  await stepTo('2025-06-04T14:01:00Z')
  await expect(row).toHaveText(['1.5%', 'Unavailable', 'Unavailable', '101.5', 'Unavailable',
    'Observed', 'Missing reported withholding'])
  await stepTo('2025-06-04T14:02:00Z')
  await expect(row.nth(2)).toHaveText('0 pp')
  const [header, , evidence] = (await download()).trimEnd().split('\r\n').map(line => line.split(','))
  expect(evidence[header.indexOf('active_return_percentage_points')]).toBe('0')
  expect(evidence[header.indexOf('benchmark_net_cash_per_prior_share')]).toBe('2')
  await stepTo(first, 'Bar observed', 'Previous')
  expect(await download()).toBe(original)
})

test('an imported benchmark requires its own calculation and redistribution rights', async ({ page, context }) => {
  const bars = await readFile(new URL('../../../crates/core/tests/fixtures/synthetic-total-return-benchmark-bars.csv', import.meta.url), 'utf8')
  await startOffline(page, context)
  for (const [id, grant] of [['BLOCKEDBENCH', 'restricted'], ['LOCALBENCH', 'granted']]) {
    await openImport(page, id, bars)
    const dialog = page.getByRole('dialog')
    await dialog.getByText('Series details', { exact: true }).click()
    await dialog.getByRole('combobox', { name: 'Automated use', exact: true }).selectOption(grant)
    await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption('restricted')
    await submitImport(page, id)
  }
  const panel = await openBenchmarkDemo(page)
  const source = panel.getByRole('combobox', { name: 'Benchmark history', exact: true })
  const apply = panel.getByRole('button', { name: 'Apply benchmark', exact: true })
  await source.selectOption('LOCAL:BLOCKEDBENCH')
  await panel.getByRole('checkbox', { name: /The benchmark uses raw prices/ }).check()
  await apply.click()
  await expect(panel.getByRole('alert')).toHaveText('The benchmark needs a current automated-use grant.')
  await source.selectOption('LOCAL:LOCALBENCH')
  await apply.click()
  const step = page.getByRole('button', { name: 'Next event', exact: true })
  for (let i = 0; i < 9; i++) await step.click()
  await expect(panel.getByRole('table', { name: 'Session total returns against benchmark', exact: true })).toBeVisible()
  await expect(panel.getByRole('button', { name: 'Download benchmark comparison CSV', exact: true })).toBeDisabled()
})

async function openPriceObservations(page, net = false) {
  await page.getByRole('button', { name: 'Historical replay', exact: true }).click()
  await page.getByRole('button', { name: net ? 'Start net total-return demo' : 'Start total-return demo', exact: true }).click()
  await openTotalReturns(page)
  const summary = page.locator('summary').filter({ hasText: /^Price observation history$/ })
  await summary.click()
  return page.locator('details').filter({ has: summary }).last()
}

test('offline total returns use provider price arrivals, corrections, withdrawals and replacements', async ({ page, context }) => {
  await startOffline(page, context)
  const panel = await openPriceObservations(page)
  await panel.getByRole('button', { name: 'Load price observation demo', exact: true }).click()
  const table = panel.getByRole('table', { name: 'Total returns from price observations', exact: true })
  const cells = table.getByRole('row', { name: /^2025-06-03/ }).getByRole('cell')
  const rewind = async time => {
    await panel.getByRole('textbox', { name: 'Price observation cutoff (UTC)', exact: true }).fill('2025-06-03T' + time + 'Z')
    await panel.getByRole('button', { name: 'Apply observation cutoff', exact: true }).click()
  }
  const download = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      panel.getByRole('button', { name: 'Download price observation return CSV', exact: true }).click(),
    ])
    expect(file.suggestedFilename()).toBe('session-total-return-price-observations.csv')
    return readFile(await file.path(), 'utf8')
  }
  await expect(cells).toHaveText(['Unavailable', 'No report', '0.75%', 'Reported 2025-06-03T14:01:20Z', 'Unavailable'])
  await rewind('14:01:29')
  await expect(cells).toHaveCount(0)
  await rewind('14:01:40')
  await expect(cells.nth(4)).toHaveText('0.25 pp')
  const original = await download()
  await rewind('14:01:50')
  await expect(cells.nth(4)).toHaveText('1.25 pp')
  await expect(cells.nth(1)).toHaveText('Reported 2025-06-03T14:01:50Z')
  await rewind('14:02:00')
  await expect(cells.nth(4)).toHaveText('Unavailable')
  await expect(cells.nth(3)).toHaveText('Withdrawn 2025-06-03T14:02:00Z')
  const [header, , withdrawn] = (await download()).trimEnd().split('\r\n').map(line => line.split(','))
  const read = name => withdrawn[header.indexOf(name)]
  expect(read('benchmark_current_price_bar_at_utc')).toBe('2025-06-03T14:01:00Z')
  expect(read('benchmark_current_price_action')).toBe('withdraw')
  expect(read('benchmark_current_close_at_utc')).toBe('')
  await rewind('14:02:10')
  await expect(cells.nth(4)).toHaveText('0.75 pp')
  await rewind('14:01:40')
  expect(await download()).toBe(original)
})

test('offline net price replay preserves close and withholding evidence through revisions and rewind', async ({ page, context }) => {
  await startOffline(page, context)
  const panel = await openPriceObservations(page, true)
  await panel.getByRole('button', { name: 'Load price observation demo', exact: true }).click()
  const table = panel.getByRole('table', { name: 'Net total returns from price observations', exact: true })
  const cells = table.getByRole('row', { name: /^2025-06-03/ }).getByRole('cell')
  const seek = async cutoff => {
    await panel.getByRole('textbox', { name: 'Price observation cutoff (UTC)', exact: true }).fill('2025-06-' + cutoff + 'Z')
    await panel.getByRole('button', { name: 'Apply observation cutoff', exact: true }).click()
  }
  const download = async () => {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      panel.getByRole('button', { name: 'Download net price observation return CSV', exact: true }).click(),
    ])
    expect(file.suggestedFilename()).toBe('session-net-total-return-price-observations.csv')
    return readFile(await file.path(), 'utf8')
  }
  await expect(cells.nth(2)).toHaveText('Missing final bar')
  await seek('03T14:01:40')
  await expect(cells.nth(2)).toHaveText('Missing reported withholding')
  const original = await download()
  await seek('03T14:01:50')
  await expect(cells.nth(1)).toHaveText('Reported 2025-06-03T14:01:50Z')
  await seek('03T14:02:00')
  await expect(cells.nth(4)).toHaveText('Withdrawn 2025-06-03T14:02:00Z')
  await expect(cells.nth(5)).toHaveText('Missing final bar')
  await seek('03T14:02:10')
  await expect(cells.nth(3)).toHaveText('1.1%')
  await seek('04T14:00:15')
  await expect(cells.nth(6)).toHaveText('0.9 pp')
  await seek('04T14:01:00')
  await expect(cells.nth(5)).toHaveText('Missing reported withholding')
  await expect(cells.nth(6)).toHaveText('Unavailable')
  await seek('04T14:02:00')
  await expect(cells.nth(6)).toHaveText('0.5 pp')
  const [header, , row] = (await download()).trimEnd().split('\r\n').map(line => line.split(','))
  expect(row[header.indexOf('series_current_price_report_at_utc')]).toBe('2025-06-03T14:01:50Z')
  expect(row[header.indexOf('benchmark_net_cash_per_prior_share')]).toBe('2')
  await seek('03T14:01:40')
  expect(await download()).toBe(original)
})

test('uploaded provider tapes validate identity and require a redistribution grant for each leg', async ({ page, context }) => {
  const fixture = name => new URL('../../../crates/core/tests/fixtures/synthetic-total-return-' + name + '.csv', import.meta.url)
  const file = async name => ({ name: name + '.csv', mimeType: 'text/csv', buffer: await readFile(fixture(name)) })
  await startOffline(page, context)
  const panel = await openPriceObservations(page)
  const series = panel.getByLabel('Series price observations CSV', { exact: true })
  const benchmark = panel.getByLabel('Benchmark price observations CSV', { exact: true })
  const submit = panel.getByRole('button', { name: 'Apply price observation files', exact: true })
  await series.setInputFiles(await file('provider-benchmark'))
  await panel.getByRole('checkbox', { name: /I have permission/ }).check()
  await panel.getByRole('textbox', { name: 'Price observation cutoff (UTC)', exact: true }).fill('2025-06-03T14:02:10Z')
  await submit.click()
  await expect(panel.getByRole('alert')).toHaveText('The series provider history must match the primary instrument.')
  await series.setInputFiles(await file('provider-series'))
  await benchmark.setInputFiles(await file('provider-benchmark'))
  await panel.getByLabel('Benchmark observation dividends CSV', { exact: true }).setInputFiles(await file('benchmark-dividends'))
  await panel.getByRole('checkbox', { name: 'I may redistribute the series price reports.', exact: true }).check()
  await submit.click()
  const row = panel.getByRole('table', { name: 'Total returns from price observations' }).getByRole('row', { name: /^2025-06-03/ })
  await expect(row.getByRole('cell').nth(4)).toHaveText('0.75 pp')
  const exportButton = panel.getByRole('button', { name: 'Download price observation return CSV', exact: true })
  await expect(exportButton).toBeDisabled()
  await panel.getByRole('checkbox', { name: 'I may redistribute the benchmark price reports.', exact: true }).check()
  await submit.click()
  await expect(exportButton).toBeEnabled()
})
