import type { MarketBreadth } from './market-core'

export function SectorBreadth({ advancing, declining, unchanged, missing }: MarketBreadth) {
  return <span role="group" aria-label="Market breadth">
    {advancing} advancing · {declining} declining · {unchanged} unchanged · {missing} missing
  </span>
}
