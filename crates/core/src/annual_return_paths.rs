use crate::{monthly_returns, price_momentum::percent_change, Bar, MonthWindow, MonthlyClose};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AnnualReturnPoint {
    pub year: u16,
    pub month: u8,
    pub window: MonthWindow,
    pub baseline: Option<MonthlyClose>,
    pub current: Option<MonthlyClose>,
    /// Return from the previous December close, in millionths of a percentage point.
    pub percent: Option<i128>,
}

/// Align each year's completed UTC month closes against its prior December close.
pub fn annual_return_paths(
    first_year: u16,
    last_year: u16,
    known_through: i64,
    bars: &[Bar],
) -> Result<Vec<AnnualReturnPoint>, String> {
    let mut baseline = None;
    Ok(monthly_returns(first_year, last_year, known_through, bars)?
        .into_iter()
        .map(|month| {
            if month.month == 1 {
                baseline = month.prior;
            }
            let visible_base = (month.window != MonthWindow::Future)
                .then_some(baseline)
                .flatten();
            let percent = if month.window == MonthWindow::Complete {
                visible_base
                    .zip(month.current)
                    .and_then(|(base, current)| percent_change(current.ticks, base.ticks))
            } else {
                None
            };
            AnnualReturnPoint {
                year: month.year,
                month: month.month,
                window: month.window,
                baseline: visible_base,
                current: month.current,
                percent,
            }
        })
        .collect())
}
