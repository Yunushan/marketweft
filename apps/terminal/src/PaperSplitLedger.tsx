import type { PaperConfig, PaperSplitPosting } from './market-core'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import { utc } from './workspace'

type Props = { rows: (PaperSplitPosting & { listingId?: string; reportObservedAt?: number })[]; source: string; cutoff: string; config: PaperConfig }
const money = (value: bigint) => fixed(value, 6)

function exportSplits({ rows, source, cutoff, config }: Props) {
  const hasListing = rows.some(row => row.listingId !== undefined)
  const header = (hasListing ? "listing_id,split_report_observed_utc," : "") + 'event_source,known_utc,starting_cash,position_limit,committed_cost_limit,fee_per_share,fee_per_order,instrument,split_id,split_event_id,effective_utc,observed_utc,new_shares,old_shares,shares_before,whole_shares_after,whole_cost_after,fraction_numerator,fraction_cost,settlement_source_id,settlement_event_id,settlement_effective_utc,settlement_observed_utc,cash_in_lieu'
  const settings = [quoteText(source), cutoff, config.startingCash, config.positionLimit, config.exposureLimit,
    config.feePerShare, config.feePerOrder]
  const lines = [...rows].sort((a, b) => a.observedAt - b.observedAt).map(row => {
    const payment = row.settlement
    return [...(hasListing ? [quoteText(row.listingId ?? ""), row.reportObservedAt === undefined ? "" : utc(row.reportObservedAt)] : []), ...settings, quoteText(row.instrument), quoteText(row.sourceId), quoteText(row.receiptId), utc(row.effectiveAt),
      utc(row.observedAt), row.newShares, row.oldShares, row.sharesBefore, row.sharesAfter, money(row.costAfter),
      row.fractionNumerator, money(row.fractionCost),
      ...(payment ? [quoteText(payment.sourceId), quoteText(payment.receiptId), utc(payment.effectiveAt),
        utc(payment.observedAt), money(payment.cash)] : ['', '', '', '', ''])].join(',')
  })
  downloadFile('paper-split-postings.csv', new Blob([[header, ...lines].join('\r\n') + '\r\n'],
    { type: 'text/csv;charset=utf-8' }))
}

export function PaperSplitLedger(props: Props) {
  const { rows } = props
  return <section aria-label="Paper split postings">
    {rows.length > 100 && <p>Showing the latest 100 split postings</p>}
    <div className="replay-table-scroll">
      <table className="universe-table" aria-label="Split postings">
        <thead><tr><th scope="col">Split source</th><th scope="col">{rows[0]?.listingId ? "Listing" : "Instrument"}</th><th scope="col">Effective UTC</th>
          <th scope="col">Posted UTC</th>{rows[0]?.listingId && <th scope="col">Report observed UTC</th>}<th scope="col">Ratio</th><th scope="col">Shares before</th>
          <th scope="col">Whole shares after</th><th scope="col">Whole share cost</th><th scope="col">Fraction</th>
          <th scope="col">Fractional cost</th><th scope="col">Cash-in-lieu</th></tr></thead>
        <tbody>{[...rows].sort((a, b) => a.observedAt - b.observedAt).slice(-100).map(row => <tr key={`${row.instrument}:${row.sourceId}:${row.receiptId}`}>
          <th scope="row">{row.sourceId}</th><td>{row.listingId ?? row.instrument}</td><td>{utc(row.effectiveAt)}</td>
          <td>{utc(row.observedAt)}</td>{row.reportObservedAt !== undefined && <td>{utc(row.reportObservedAt)}</td>}<td>{row.newShares}:{row.oldShares}</td><td>{row.sharesBefore.toString()}</td>
          <td>{row.sharesAfter.toString()}</td><td>{money(row.costAfter)}</td>
          <td>{row.fractionNumerator ? row.fractionNumerator + '/' + row.oldShares : '—'}</td>
          <td>{money(row.fractionCost)}</td>
          <td>{row.settlement ? money(row.settlement.cash) : row.fractionNumerator ? 'Pending' : '—'}</td>
        </tr>)}</tbody>
      </table>
    </div>
    <button type="button" className="outline" onClick={() => exportSplits(props)}>Download paper split postings</button>
  </section>
}
