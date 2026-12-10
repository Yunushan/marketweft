import { setTimeout as delay } from 'node:timers/promises'
import { pathToFileURL } from 'node:url'

const endpoint = 'https://apitest.matriksdata.com/dumrul/v1/snapshot-market-all'
const symbols = ['XU100', 'XU030', 'GARAN', 'THYAO']
const freshnessMs = 60_000

export function liveSnapshots(payload, now) {
  if (!Array.isArray(payload)) throw new Error('Matriks did not return a snapshot array.')
  return new Map(symbols.map((symbol) => {
    const rows = payload.filter((row) => row?.symbol === symbol)
    if (rows.length !== 1) throw new Error(`${symbol} did not return exactly one snapshot.`)
    const row = rows[0]
    if (row.isLive !== 'Anlık') throw new Error(`${symbol} is not marked real-time by Matriks.`)
    if (!Number.isFinite(row.last) || row.last <= 0) throw new Error(`${symbol} has no valid last price.`)
    const date = typeof row.updateDate === 'string' ? row.updateDate : ''
    const timestamp = /(?:Z|[+-]\d{2}(?::?\d{2})?)$/.test(date) && date.includes('T')
      ? Date.parse(date.replace(/([+-]\d{2})$/, '$1:00'))
      : NaN
    const age = now - timestamp
    if (!Number.isFinite(age) || age < -5000 || age > freshnessMs) {
      throw new Error(`${symbol} has a missing, stale or future provider timestamp. Run during active trading.`)
    }
    return [symbol, timestamp]
  }))
}

async function check() {
  const token = process.env.MATRIKS_TEST_JWT
  if (!token) throw new Error('Set MATRIKS_TEST_JWT locally to a Matriks trial token with live entitlements.')
  const url = new URL(endpoint)
  url.searchParams.set('symbols', symbols.join(','))
  async function snapshot() {
    const response = await fetch(url, {
      headers: { Authorization: token, 'Cache-Control': 'no-cache' },
      redirect: 'error',
      signal: AbortSignal.timeout(10_000),
    })
    if (!response.ok) throw new Error(`Matriks returned HTTP ${response.status}. Check trial authorization and service availability.`)
    return liveSnapshots(await response.json(), Date.now())
  }

  const baseline = await snapshot()
  const pending = new Set(symbols)
  for (let attempt = 0; attempt < 6 && pending.size > 0; attempt += 1) {
    await delay(10_000)
    for (const [symbol, timestamp] of await snapshot()) {
      if (timestamp > baseline.get(symbol)) pending.delete(symbol)
    }
  }
  if (pending.size > 0) throw new Error(`No advancing provider timestamp for ${[...pending].join(', ')}.`)
  console.log(`Verified fresh real-time Matriks snapshots and advancing timestamps for ${symbols.join(', ')}.`)
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  try {
    await check()
  } catch (error) {
    console.error(error.message)
    process.exitCode = 1
  }
}
