import type { TimeframeView } from './chart-export'
import type { ReturnDistributionObservation } from './market-core'
import type { Asset } from './workspace'

export function returnCloseObservations(bars: Asset['bars'], timeframe?: TimeframeView):
  readonly ReturnDistributionObservation[] {
  return timeframe ? timeframe.buckets.map(bucket => ({
    time: 'closeTime' in bucket ? bucket.closeTime : bucket.bar.time + timeframe.targetSeconds,
    close: bucket.observedBars === bucket.expectedBars ? bucket.bar.close : null,
  })) : bars
}
