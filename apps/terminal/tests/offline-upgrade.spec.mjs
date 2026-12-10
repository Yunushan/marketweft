import { createHash } from 'node:crypto'
import { cp, readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { expect, test } from '@playwright/test'
import { startTerminal } from '../../../scripts/serve-terminal.mjs'
import { microCSV, openImport, submitImport } from './catalog-fixtures.mjs'

const dist = fileURLToPath(new URL('../dist/', import.meta.url))

function stop(server) {
  return new Promise((resolve, reject) => {
    server.close(error => error ? reject(error) : resolve())
    server.closeAllConnections()
  })
}

test('an offline update keeps both old tabs usable until they close', async ({ page, context }, testInfo) => {
  const replacement = testInfo.outputPath('replacement')
  await cp(dist, replacement, { recursive: true })
  const indexPath = join(replacement, 'index.html')
  const workerPath = join(replacement, 'sw.js')
  const previousWorker = await readFile(workerPath, 'utf8')
  const nextTitle = 'MarketWeft · Updated fixture'
  const nextIndex = (await readFile(indexPath, 'utf8')).replace(/<title>.*?<\/title>/, `<title>${nextTitle}</title>`)
  const integrity = createHash('sha256').update(nextIndex).digest('base64')
  const nextWorker = previousWorker
    .replace(/const current = prefix \+ '[a-f\d]+'/, "const current = prefix + 'upgrade-fixture'")
    .replace(/"\.\/index\.html","sha256-[^"]+"/, `"./index.html","sha256-${integrity}"`)
  expect(nextWorker).not.toBe(previousWorker)
  await writeFile(workerPath, nextWorker)

  let server = await startTerminal(dist, 0)
  const port = server.address().port
  const origin = `http://127.0.0.1:${port}/`
  const secondTab = await context.newPage()
  try {
    await page.goto(origin)
    await expect(page.getByText('Offline ready', { exact: true })).toBeVisible()
    await page.waitForFunction(() => navigator.serviceWorker.controller !== null)
    const oldTitle = await page.title()
    expect(oldTitle).not.toBe(nextTitle)
    const oldCache = await page.evaluate(() => caches.keys())
    expect(oldCache).toHaveLength(1)
    await openImport(page, 'PERSIST', microCSV)
    await submitImport(page, 'PERSIST')
    await secondTab.goto(origin)
    await expect(secondTab.locator('.quote strong')).toHaveText('1.000001')

    await stop(server)
    server = await startTerminal(replacement, port)
    // The worker arrives before the matching HTML during an incomplete deployment.
    const rejected = await page.evaluate(async () => {
      const registration = await navigator.serviceWorker.getRegistration()
      const result = new Promise((resolve) => {
        registration.addEventListener('updatefound', () => {
          const installing = registration.installing
          installing.addEventListener('statechange', () => {
            if (installing.state !== 'installing') resolve(installing.state)
          })
        }, { once: true })
      })
      await registration.update()
      return result
    })
    const update = 'Update ready. Close all MarketWeft tabs and reopen this address.'
    expect(rejected).toBe('redundant')
    await expect(page.getByText(update, { exact: true })).toHaveCount(0)
    await expect(page.locator('.quote strong')).toHaveText('1.000001')

    await stop(server)
    await writeFile(indexPath, nextIndex)
    server = await startTerminal(replacement, port)
    await page.evaluate(async () => {
      const registration = await navigator.serviceWorker.getRegistration()
      await registration.update()
    })
    await expect(page.getByText(update, { exact: true })).toBeVisible()
    await expect(secondTab.getByText(update, { exact: true })).toBeVisible()
    await page.close()

    await context.setOffline(true)
    await secondTab.reload()
    await expect(secondTab).toHaveTitle(oldTitle)
    await expect(secondTab.locator('.quote strong')).toHaveText('1.000001')
    await secondTab.close()

    await context.setOffline(false)
    const reopened = await context.newPage()
    await reopened.goto(origin)
    await expect.poll(() => reopened.evaluate(() => caches.keys())).toEqual([
      oldCache[0].replace(/[^/]+$/, 'upgrade-fixture'),
    ])
    await reopened.waitForFunction(() => navigator.serviceWorker.controller?.state === 'activated')
    await context.setOffline(true)
    await reopened.reload()
    await expect(reopened).toHaveTitle(nextTitle)
    await expect(reopened.locator('.quote strong')).toHaveText('1.000001')
    await expect(reopened.getByText(update, { exact: true })).toHaveCount(0)
  } finally {
    if (server.listening) await stop(server)
  }
})
