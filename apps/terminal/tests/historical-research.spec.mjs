import { expect, test } from './fixtures.mjs'
import { catalogContents, openImport, submitImport } from './catalog-fixtures.mjs'

async function open(page, name) {
  await page.getByRole('button', { name: 'Historical replay', exact: true }).click()
  await page.getByRole('button', { name }).click()
}

function value(scope, label) {
  return scope.getByText(label, { exact: true }).locator('xpath=following-sibling::dd')
}

test('multi-symbol replay uses one observation clock for different intervals and gaps', async ({ page }) => {
  await page.goto('/')
  await open(page, 'Open multi-symbol replay')
  await page.getByRole('button', { name: 'Start comparison demo' }).click()
  const a = page.getByRole('region', { name: 'DEMO:ALFA' })
  const b = page.getByRole('region', { name: 'DEMO:BETA' })
  const next = page.getByRole('button', { name: 'Next observation' })
  await expect(value(a, 'Observed bars')).toHaveText('0')
  await next.click() // B opens at 14:00.
  await next.click() // A opens at 14:30. The hour bar is still hidden.
  await expect(value(b, 'Latest close')).toHaveText('—')
  await next.click() // Both bars disclose at 15:00.
  await expect(value(a, 'Latest close')).toHaveText('10.00')
  await expect(value(b, 'Latest close')).toHaveText('20.00')
  await next.click() // A has a missing slot at 15:30.
  await expect(value(a, 'Last session event')).toContainText('missing')
  await expect(value(a, 'Observed bars')).toHaveText('1')
  await next.click()
  await expect(value(a, 'Return from first observed close')).toHaveText('20%')
  await expect(value(b, 'Return from first observed close')).toHaveText('-10%')
  await next.click() // Session after the UTC offset change opens at 13:30.
  await expect(value(a, 'Latest close')).toHaveText('12.00')
  await next.click()
  await expect(value(a, 'Return from first observed close')).toHaveText('50%')
  await expect(value(b, 'Observed bars')).toHaveText('2')
  await page.getByRole('button', { name: 'Previous observation' }).click()
  await expect(value(a, 'Latest close')).toHaveText('12.00')
  await expect(value(a, 'Observed bars')).toHaveText('2')
})

test('replays two user-imported histories against their individual session files', async ({ page }) => {
  await page.goto('/')
  const ohlcv = 'time,open,high,low,close,volume\n'
  await openImport(page, 'LEFT', ohlcv + '2025-04-03T14:00:00Z,14,14,14,14,2')
  await submitImport(page, 'LEFT')
  await openImport(page, 'RIGHT', ohlcv + '2025-04-03T14:00:00Z,20,20,20,20,3')
  await submitImport(page, 'RIGHT')
  await open(page, 'Open multi-symbol replay')
  const header = 'date,open_utc,close_utc,utc_offset_minutes,kind\n'
  for (const [label, end, interval] of [['First', '14:30:00', '1800'], ['Second', '15:00:00', '3600']]) {
    await page.getByLabel(label + ' bar interval (seconds)').fill(interval)
    await page.getByLabel(label + ' session calendar').setInputFiles({
      name: label + '.csv', mimeType: 'text/csv',
      buffer: Buffer.from(header + `2025-04-03,2025-04-03T14:00:00Z,2025-04-03T${end}Z,0,early`),
    })
  }
  await page.getByRole('button', { name: 'Start imported comparison' }).click()
  const next = page.getByRole('button', { name: 'Next observation' })
  await next.click()
  await next.click()
  await expect(value(page.getByRole('region', { name: 'LOCAL:LEFT' }), 'Latest close')).toHaveText('14.00')
  await expect(value(page.getByRole('region', { name: 'LOCAL:RIGHT' }), 'Latest close')).toHaveText('—')
  await next.click()
  await expect(value(page.getByRole('region', { name: 'LOCAL:RIGHT' }), 'Latest close')).toHaveText('20.00')
})

test('saves a combined price, return, volume and sector screen and reruns it after reload', async ({ page }) => {
  await page.goto('/')
  async function setup() {
    await open(page, 'Open universe replay')
    await page.getByRole('button', { name: 'Start universe demo' }).click()
    await page.getByRole('button', { name: 'Load demo prices' }).click()
    await page.getByRole('button', { name: 'Load demo sectors' }).click()
    await page.getByLabel('Effective time (UTC)').fill('2025-06-02T14:10:00Z')
    await page.getByLabel('Known time (UTC)').fill('2025-06-02T14:12:00Z')
    await page.getByRole('button', { name: 'Run as-of query' }).click()
  }
  await setup()
  await page.getByLabel('Minimum close').fill('55')
  await page.getByLabel('Maximum close').fill('60')
  await page.getByLabel('Minimum return (%)').fill('10')
  await page.getByLabel('Minimum volume').fill('500')
  await page.getByLabel('Screen sector').selectOption('Financials')
  await page.getByRole('button', { name: 'Save screen filters' }).click()
  const results = page.getByRole('table', { name: 'Universe price rankings' }).locator('tbody tr')
  await expect(results).toHaveCount(1)
  await expect(results.first()).toContainText('BETA-001')
  await expect.poll(async () => (await catalogContents(page)).meta.preferences.screen?.minVolume).toBe('500')
  await page.reload()
  await setup()
  await page.getByRole('button', { name: 'Run saved screen' }).click()
  await expect(results).toHaveCount(1)
  await expect(results.first()).toContainText('BETA-001')
  await page.getByLabel('Known time (UTC)').fill('2025-06-02T14:16:00Z')
  await page.getByRole('button', { name: 'Run as-of query' }).click()
  await expect(results).toHaveCount(0)
  await expect(page.getByText('No listings match the screen filters.')).toBeVisible()
})

test('quarterly and trailing statements use the known filing vintage and retain source lineage', async ({ page }) => {
  await page.goto('/')
  await open(page, 'Open financial statements')
  await page.getByRole('button', { name: 'Start financial demo' }).click()
  const result = page.getByRole('region', { name: 'Valuation results' })
  await page.getByLabel('Statement period').selectOption('Quarterly')
  await page.getByRole('button', { name: 'Original filing' }).click()
  await expect(value(result, 'Source filing')).toHaveText('ALFA-Q4')
  await expect(value(result, 'Revenue')).toHaveText('USD 1,600,000,000')
  await page.getByLabel('Statement period').selectOption('Trailing twelve months')
  await page.getByRole('button', { name: 'Run valuation query' }).click()
  await expect(value(result, 'Revenue')).toHaveText('USD 5,200,000,000')
  await result.getByText('Quarterly filing sources').click()
  await expect(result.getByText(/ALFA-Q2 ·/)).toBeVisible()
  await page.getByRole('button', { name: 'Restatement observed' }).click()
  await expect(value(result, 'Revenue')).toHaveText('USD 5,500,000,000')
  await expect(value(result, 'Common equity')).toHaveText('USD 3,000,000,000')
  await expect(result.getByText(/ALFA-Q2-A1 ·/)).toBeVisible()
})

test('economic calendar filters events and reveals actuals and revisions at their observation times', async ({ page }) => {
  await page.goto('/')
  await open(page, 'Open economic calendar')
  await page.getByRole('button', { name: 'Load demo calendar' }).click()
  const table = page.getByRole('table', { name: 'Economic releases' })
  const cpi = table.getByRole('row').filter({ has: page.getByRole('rowheader', { name: 'Consumer prices' }) })
  const known = page.getByLabel('Calendar known time (UTC)')
  const apply = page.getByRole('button', { name: 'Apply calendar dates' })
  await page.getByLabel('Calendar country').selectOption('US')
  await expect(table.getByText('Policy rate')).toHaveCount(0)
  await expect(cpi.getByRole('cell').nth(2)).toHaveText('2.6%')
  await expect(cpi.getByRole('cell').nth(3)).toHaveText('—')
  for (const [t, actual, prior] of [['14:00:59', '—', '2.4%'], ['14:01:00', '2.8%', '2.4%'], ['14:20:00', '2.7%', '2.5%']]) {
    await known.fill('2025-04-03T' + t + 'Z')
    await apply.click()
    await expect(cpi.getByRole('cell').nth(3)).toHaveText(actual)
    await expect(cpi.getByRole('cell').nth(4)).toHaveText(prior)
  }
  await cpi.getByText('Consumer prices').click()
  await expect(cpi.getByText(/CPI-REVISED/)).toBeVisible()
  await known.fill('2025-04-03T14:01:00Z')
  await apply.click()
  await expect(cpi.getByText(/CPI-REVISED/)).toHaveCount(0)
  async function importCalendar(observed) {
    await page.getByLabel('Economic releases CSV').setInputFiles({
      name: 'authorized-releases.csv', mimeType: 'text/csv',
      buffer: Buffer.from('event_id,revision_id,country,event,unit,release_at,observed_at,forecast,actual,previous\n' +
        'DEMO-TEST,TEST-R1,TR,Test release,%,2025-04-03T14:00:00Z,' + observed + ',1,2,'),
    })
    await page.getByRole('button', { name: 'Load economic releases' }).click()
  }
  await importCalendar('2025-04-03T13:59:00Z')
  await expect(page.getByRole('alert')).toContainText('Actuals cannot be observed before release')
  await expect(cpi.getByRole('cell').nth(3)).toHaveText('2.8%')
  await importCalendar('2025-04-03T14:00:00Z')
  const imported = table.getByRole('row').filter({ has: page.getByRole('rowheader', { name: 'Test release' }) })
  await expect(imported.getByRole('cell').nth(3)).toHaveText('2%')
  await expect(imported.getByRole('cell').nth(4)).toHaveText('—')
})
