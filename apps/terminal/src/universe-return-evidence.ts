import type { UniverseNetTotalReturnRow } from './market-core'

export const universeReturnStatuses: Record<UniverseNetTotalReturnRow['status'], string> = {
  complete: 'Complete',
  'missing-baseline': 'Missing baseline close',
  'missing-target': 'Missing target close',
  'missing-interior': 'Missing intermediate close',
  'currency-mismatch': 'Dividend currency differs',
  'missing-withholding': 'Missing reported withholding',
}
