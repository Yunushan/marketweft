import type { UniverseTotalReturnRow } from './market-core'

export const universeReturnStatuses: Record<UniverseTotalReturnRow['status'], string> = {
  complete: 'Complete',
  'missing-baseline': 'Missing baseline close',
  'missing-target': 'Missing target close',
  'missing-interior': 'Missing intermediate close',
  'currency-mismatch': 'Dividend currency differs',
}
