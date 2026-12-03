import type { CrossSectionFractionMovement } from './market-core'
import { quoteText } from './chart-export'
import { downloadFile } from './download'
import { fixed } from './fixed-point'
import { utc } from './workspace'

type Props = { rows: CrossSectionFractionMovement[]; sources: string[]; from: string; through: string; known: string }
const amount = (value: bigint | null) => value === null ? '' : fixed(value, 6)

function exportMovements({ rows, sources, from, through, known }: Props) {
  const header = 'membership_source,price_source,liquidity_source,split_source,settlement_source,from_utc,through_utc,known_utc,listing_id,split_id,report_id,receipt_id,report_observed_utc,posted_utc,pay_utc,report_currency,account_currency,amount_per_share,fraction_numerator,fraction_denominator,cash_change,realized_change,settled_cash'
  const prefix = [...sources.map(quoteText), from, through, known]
  const data = rows.map(row => [...prefix, ...[row.listingId, row.splitId, row.reportId, row.receiptId].map(quoteText),
    utc(row.reportObservedAt), utc(row.postedAt), row.payAt === null ? '' : utc(row.payAt), row.reportCurrency ?? '',
    row.accountCurrency, amount(row.amountPerShare), row.numerator, row.denominator, amount(row.cashDelta),
    amount(row.realizedDelta), amount(row.cashAfter)].join(','))
  downloadFile('paper-cash-in-lieu.csv', new Blob([[header, ...data].join('\r\n') + '\r\n'], { type: 'text/csv;charset=utf-8' }))
}

export function FractionMovements(props: Props) {
  return <section aria-label="Paper cash-in-lieu">
    {props.rows.length > 100 && <p>Showing the latest 100 movements. The CSV includes every movement.</p>}
    <div className="replay-table-scroll" tabIndex={0} role="region" aria-label="Scrollable cash-in-lieu movements">
      <table className="universe-table" aria-label="Cash-in-lieu movements">
        <thead><tr><th scope="col">Report</th><th scope="col">Listing</th><th scope="col">Split</th>
          <th scope="col">Observed UTC</th><th scope="col">Posted UTC</th><th scope="col">Fraction</th>
          <th scope="col">Cash change</th><th scope="col">Realized change</th><th scope="col">Settled cash</th></tr></thead>
        <tbody>{props.rows.slice(-100).map(row => <tr key={`${row.listingId}:${row.splitId}:${row.receiptId}`}>
          <th scope="row">{row.reportId}</th><td>{row.listingId}</td><td>{row.splitId}</td>
          <td>{utc(row.reportObservedAt)}</td><td>{utc(row.postedAt)}</td>
          <td>{row.numerator}/{row.denominator}</td><td>{amount(row.cashDelta)} {row.accountCurrency}</td>
          <td>{amount(row.realizedDelta)}</td><td>{row.cashAfter === null ? 'Pending' : amount(row.cashAfter)}</td>
        </tr>)}</tbody>
      </table>
    </div>
    <button className="outline" type="button" onClick={() => exportMovements(props)}>Download cash-in-lieu movements</button>
  </section>
}
