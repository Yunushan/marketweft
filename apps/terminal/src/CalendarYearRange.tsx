import { useState } from 'react'
import type { ReactNode } from 'react'
import type { Asset } from './workspace'

export const CALENDAR_MONTHS = [
  'January', 'February', 'March', 'April', 'May', 'June',
  'July', 'August', 'September', 'October', 'November', 'December',
]

export function coveredCalendarYears(bars: Asset['bars']): [number, number] {
  if (!bars.length) return [1, 1]
  const utcYear = (at: number) => new Date(at * 1000).getUTCFullYear()
  const last = utcYear(bars[bars.length - 1].time)
  return [Math.max(last - 29, utcYear(bars[0].time)), last]
}

export function CalendarYearRange({ label, firstYear, lastYear, apply, children }: {
  label: string
  firstYear: number
  lastYear: number
  apply: (first: number, last: number) => void
  children?: ReactNode
}) {
  const [first, setFirst] = useState(String(firstYear))
  const [last, setLast] = useState(String(lastYear))
  return <form className="chart-export price-size-control" aria-label={label} onSubmit={event => {
    event.preventDefault()
    apply(Number(first), Number(last))
  }}>
    <label>First UTC year
      <input required type="number" min="1" max="9999" value={first} onChange={event => setFirst(event.target.value)} />
    </label>
    <label>Last UTC year
      <input required type="number" min="1" max="9999" value={last} onChange={event => setLast(event.target.value)} />
    </label>
    <button className="outline" type="submit">Apply years</button>
    {children}
  </form>
}
