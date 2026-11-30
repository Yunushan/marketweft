use crate::{close_distribution::quartile, monthly_returns, Bar, MonthWindow};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SeasonalReturnBox {
    pub minimum: i128,
    pub lower_quartile: i128,
    pub median: i128,
    pub upper_quartile: i128,
    pub maximum: i128,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MonthlySeasonality {
    pub month: u32,
    pub observed: u32,
    pub unavailable: u32,
    pub pending: u32,
    pub first_year: Option<u16>,
    pub last_year: Option<u16>,
    /// Completed monthly returns in millionths of a percentage point.
    pub distribution: Option<SeasonalReturnBox>,
}

pub(crate) fn seasonal_return_box(values: &mut [i128]) -> Option<SeasonalReturnBox> {
    if values.is_empty() {
        return None;
    }
    values.sort_unstable();
    Some(SeasonalReturnBox {
        minimum: values[0],
        lower_quartile: quartile(values, 1),
        median: quartile(values, 2),
        upper_quartile: quartile(values, 3),
        maximum: values[values.len() - 1],
    })
}

/// Compare the completed UTC returns for each calendar month across the requested years.
pub fn monthly_seasonality(
    first_year: u16,
    last_year: u16,
    known_through: i64,
    bars: &[Bar],
) -> Result<[MonthlySeasonality; 12], String> {
    let months = monthly_returns(first_year, last_year, known_through, bars)?;
    let mut samples: [Vec<i128>; 12] = std::array::from_fn(|_| Vec::new());
    let mut result = std::array::from_fn(|index| MonthlySeasonality {
        month: index as u32 + 1,
        ..MonthlySeasonality::default()
    });
    for month in months {
        let index = usize::from(month.month - 1);
        let row = &mut result[index];
        match (month.window, month.percent) {
            (MonthWindow::Complete, Some(percent)) => {
                samples[index].push(percent);
                row.observed += 1;
                row.first_year.get_or_insert(month.year);
                row.last_year = Some(month.year);
            }
            (MonthWindow::Complete, None) => row.unavailable += 1,
            _ => row.pending += 1,
        }
    }
    for (row, mut values) in result.iter_mut().zip(samples) {
        row.distribution = seasonal_return_box(&mut values);
    }
    Ok(result)
}
