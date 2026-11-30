import { readFile } from 'node:fs/promises'
import { expect, test } from './fixtures.mjs'
import { catalogContents, openImport, submitImport } from './catalog-fixtures.mjs'

async function openWeekdayReplay(page, context, redistribution = 'granted') {
  const fixture = name => readFile(new URL('../../../crates/core/tests/fixtures/synthetic-weekday-' + name + '.csv', import.meta.url))
  const [csv, calendar] = await Promise.all([fixture('bars'), fixture('sessions')])
  await page.goto('/')
  await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
  await context.setOffline(true)
  await openImport(page, 'WEEKDAYRETURNS', csv.toString())
  const dialog = page.getByRole('dialog')
  await dialog.getByText('Series details', { exact: true }).click()
  await dialog.getByRole('combobox', { name: 'Automated use', exact: true }).selectOption('granted')
  await dialog.getByRole('combobox', { name: 'Redistribution', exact: true }).selectOption(redistribution)
  await submitImport(page, 'WEEKDAYRETURNS')
  const saved = await catalogContents(page)
  await page.getByRole('button', { name: 'Historical replay', exact: true }).click()
  await page.getByLabel('Session calendar CSV', { exact: true }).setInputFiles({
    name: 'weekday-sessions.csv', mimeType: 'text/csv', buffer: calendar,
  })
  await page.getByLabel('Bar interval in seconds', { exact: true }).fill('60')
  await page.getByRole('button', { name: 'Start replay', exact: true }).click()
  const summary = page.getByText('Session returns by weekday', { exact: true })
  await summary.click()
  return { panel: page.locator('details').filter({ has: summary }), saved }
}

test('weekday returns admit only completed session prices and preserve venue dates and rewind offline', async ({ page, context }) => {
  const { panel, saved } = await openWeekdayReplay(page, context)
  const weekday = panel.getByRole('table', { name: 'Weekday return summary', exact: true })
  const evidence = panel.getByRole('table', { name: 'Session close evidence', exact: true })
  const day = name => weekday.getByRole('row', { name: new RegExp('^' + name) }).getByRole('cell')
  const session = date => evidence.getByRole('row', { name: new RegExp('^' + date) }).getByRole('cell')
  const next = page.getByRole('button', { name: 'Next event', exact: true })
  const last = page.locator('.replay-state time').last()
  const kind = page.locator('.replay-state strong')
  async function through(at, label = 'Bar observed') {
    for (let index = 0; index < 48; index++) {
      if (await last.count() && await last.getAttribute('datetime') === at && await kind.textContent() === label) return
      await next.click()
    }
    throw new Error('Could not reach ' + at)
  }
  async function download() {
    const [file] = await Promise.all([
      page.waitForEvent('download'),
      panel.getByRole('button', { name: 'Download session weekday returns CSV', exact: true }).click(),
    ])
    expect(file.suggestedFilename()).toBe('session-weekday-returns.csv')
    return readFile(await file.path(), 'utf8')
  }
  await expect(panel.getByRole('status')).toHaveText('Choose a replay cutoff to see completed sessions.')
  await through('2025-03-10T13:31:00Z')
  await expect(day('Monday')).toHaveText(['0', '0', '3', '0', '0', '0', 'Unavailable', 'Unavailable', 'Unavailable'])
  const earlier = await download()
  await through('2025-03-10T13:31:30Z')
  await expect(day('Monday')).toHaveText(['1', '0', '2', '1', '0', '0', '30%', '30%', '30%'])
  await expect(session('2025-03-10')).toHaveText(['2025-03-10T13:31:30Z · Early close', '100', '130', '30%'])
  await page.getByRole('button', { name: 'Previous event', exact: true }).click()
  expect(await download()).toBe(earlier)
  await through('2025-03-23T23:56:30Z')
  await expect(day('Monday')).toHaveText(['3', '0', '0', '2', '0', '1', '12.5%', '25%', '27.5%'])
  await expect(day('Sunday').first()).toHaveText('0')
  await expect(session('2025-03-11').last()).toHaveText('Unavailable')
  await expect(session('2025-03-12')).toHaveText(['2025-03-12T13:32:00Z', 'Unavailable', '120', 'Unavailable'])
  await expect(session('2025-03-17').last()).toHaveText('0%')
  await expect(session('2025-03-24')).toHaveText(['2025-03-23T23:56:30Z · Early close', '108', '135', '25%'])
  const csv = (await download()).trimEnd().split('\r\n').map(row => row.split(','))
  expect(csv).toHaveLength(15)
  expect(csv.every(row => row.length === csv[0].length)).toBe(true)
  expect(csv.at(-1).slice(-8)).toEqual([
    '2025-03-24', '2025-03-23T23:56:30Z', '1', '2025-03-17T13:32:00Z', '108',
    '2025-03-23T23:56:30Z', '135', '25',
  ])
  expect(await catalogContents(page)).toEqual(saved)
})

test('weekday research preserves display while enforcing the redistribution grant', async ({ page, context }) => {
  const { panel } = await openWeekdayReplay(page, context, 'restricted')
  await page.getByRole('button', { name: 'Next event', exact: true }).click()
  await expect(panel.getByRole('table', { name: 'Weekday return summary', exact: true })).toBeVisible()
  await expect(panel.getByRole('button', { name: 'Download session weekday returns CSV', exact: true })).toBeDisabled()
  await expect(panel.getByText('CSV export requires a current redistribution grant.', { exact: true })).toBeVisible()
})
