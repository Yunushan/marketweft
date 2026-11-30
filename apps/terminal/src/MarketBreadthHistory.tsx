import { useEffect, useMemo, useRef, useState } from 'react'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import type { MarketBreadthPoint, MarketCore } from './market-core'
import { utc } from './workspace'

const PAGE_SIZE = 40

function BreadthPlot({ rows }: { rows: MarketBreadthPoint[] }) {
  const canvas = useRef<HTMLCanvasElement>(null)
  useEffect(() => {
    const element = canvas.current
    const ctx = element?.getContext('2d')
    if (!element || !ctx) return
    const from = rows[0].baselineAt
    const through = rows[rows.length - 1].effectiveAt
    const values = rows.flatMap(row => row.cumulativeNetAdvances ?? [])
    const min = Math.min(0, ...values)
    const max = Math.max(0, ...values)
    const [low, high] = min === max ? [-1, 1] : [min, max]
    const observer = new ResizeObserver(() => {
      const { width, height } = element.getBoundingClientRect()
      if (width < 75 || height < 26) return
      const density = Math.min(window.devicePixelRatio || 1, 3)
      element.width = Math.round(width * density)
      element.height = Math.round(height * density)
      ctx.scale(density, density)
      const [left, right, top, bottom] = [58, width - 12, 12, height - 12]
      const x = (at: number) => left + (right - left) * (at - from) / (through - from)
      const y = (value: number) => top + (bottom - top) * (high - value) / (high - low)
      ctx.font = '12px monospace'
      ctx.textAlign = 'right'
      ctx.textBaseline = 'middle'
      ctx.fillStyle = '#a2b0a9'
      for (const value of new Set([low, high, 0])) {
        if (value !== 0 && Math.abs(y(value) - y(0)) < 14) continue
        ctx.strokeStyle = value === 0 ? '#667d75' : '#303a3d'
        ctx.beginPath()
        ctx.moveTo(left, y(value))
        ctx.lineTo(right, y(value))
        ctx.stroke()
        ctx.fillText(String(value), left - 8, y(value), left - 12)
      }
      ctx.strokeStyle = '#74dbad'
      ctx.lineWidth = 2
      ctx.beginPath()
      let previous = false
      for (const row of rows) {
        const value = row.cumulativeNetAdvances
        if (value === null) {
          previous = false
          continue
        }
        const at = x(row.effectiveAt)
        if (previous) ctx.lineTo(at, y(value))
        else ctx.moveTo(at, y(value))
        previous = true
      }
      ctx.stroke()
      ctx.fillStyle = '#74dbad'
      for (const row of rows) {
        if (row.cumulativeNetAdvances !== null) {
          ctx.fillRect(x(row.effectiveAt) - 2, y(row.cumulativeNetAdvances) - 2, 4, 4)
        }
      }
    })
    observer.observe(element)
    return () => observer.disconnect()
  }, [rows])

  return <figure className="relative-plot">
    <figcaption>Cumulative net advances</figcaption>
    <canvas ref={canvas} role="img" aria-label="Cumulative net advances by UTC interval" />
  </figure>
}

function BreadthTable({ rows }: { rows: MarketBreadthPoint[] }) {
  const [requestedPage, setPage] = useState(0)
  const pages = Math.ceil(rows.length / PAGE_SIZE)
  const page = Math.min(requestedPage, pages - 1)
  return <>
    <div className="replay-table-scroll">
      <table aria-label="Market breadth intervals" className="universe-table">
        <thead><tr>
          <th scope="col">Start UTC</th><th scope="col">End UTC</th><th scope="col">Advancing</th>
          <th scope="col">Declining</th><th scope="col">Unchanged</th><th scope="col">Missing</th>
          <th scope="col">Net advances</th><th scope="col">Cumulative</th>
        </tr></thead>
        <tbody>{rows.slice(page * PAGE_SIZE, (page + 1) * PAGE_SIZE).map(({ baselineAt, effectiveAt, breadth, cumulativeNetAdvances }) =>
          <tr key={effectiveAt}>
            <td>{utc(baselineAt)}</td><th scope="row">{utc(effectiveAt)}</th>
            <td>{breadth.advancing}</td><td>{breadth.declining}</td><td>{breadth.unchanged}</td><td>{breadth.missing}</td>
            <td>{breadth.netAdvances ?? '—'}</td><td>{cumulativeNetAdvances ?? '—'}</td>
          </tr>)}</tbody>
      </table>
    </div>
    {pages > 1 && <div className="replay-controls">
      <button type="button" className="outline" disabled={page === 0} onClick={() => setPage(page - 1)}>Previous intervals</button>
      <span>Page {page + 1} of {pages}</span>
      <button type="button" className="outline" disabled={page + 1 === pages} onClick={() => setPage(page + 1)}>Next intervals</button>
    </div>}
  </>
}

export function MarketBreadthHistory({ core, membership, membershipSource, prices, priceSource, baseline, effective, known }: {
  core: MarketCore
  membership: string
  membershipSource: string
  prices: string
  priceSource: string
  baseline: string
  effective: string
  known: string
}) {
  const [draft, setDraft] = useState('300')
  const [interval, setInterval] = useState<number | null>(null)
  const result = useMemo(() => {
    if (interval === null) return null
    try {
      return { rows: core.marketBreadthSeries(membership, prices, baseline, effective, known, interval) }
    } catch (cause) {
      return { error: cause instanceof Error ? cause.message : 'Could not calculate market breadth history.' }
    }
  }, [core, membership, prices, baseline, effective, known, interval])
  const rows = result?.rows

  function download(rows: MarketBreadthPoint[]) {
    const header = 'start_utc,end_utc,known_utc,interval_seconds,membership_source,price_source,advancing,declining,unchanged,missing,net_advances,cumulative_net_advances'
    const source = [known, interval, quoteText(membershipSource), quoteText(priceSource)]
    const csv = [header, ...rows.map(({ baselineAt, effectiveAt, breadth, cumulativeNetAdvances }) => [
      utc(baselineAt), utc(effectiveAt), ...source, breadth.advancing, breadth.declining,
      breadth.unchanged, breadth.missing, breadth.netAdvances ?? '', cumulativeNetAdvances ?? '',
    ].join(','))].join('\r\n') + '\r\n'
    downloadFile('market-breadth-history.csv', new Blob([csv], { type: 'text/csv;charset=utf-8' }))
  }

  return <details className="research-details">
    <summary>Market breadth history</summary>
    <form className="universe-query" onSubmit={event => { event.preventDefault(); setInterval(Number(draft)) }}>
      <label>Breadth interval (seconds)
        <input type="number" min="1" max="4294967295" step="1" required value={draft}
          onChange={event => setDraft(event.target.value)} />
      </label>
      <button className="outline">Run breadth history</button>
    </form>
    {result?.error && <p className="warning" role="alert">{result.error}</p>}
    {rows && (rows.length === 0 ? <p>No completed breadth intervals at these cutoffs.</p> : <>
      <p>{rows.length} completed intervals · Known {known}</p>
      {rows.some(row => row.cumulativeNetAdvances !== null) && <BreadthPlot rows={rows} />}
      <BreadthTable key={JSON.stringify([baseline, effective, known, interval, membershipSource, priceSource])} rows={rows} />
      <button type="button" className="outline" onClick={() => download(rows)}>Download breadth history</button>
    </>)}
  </details>
}
