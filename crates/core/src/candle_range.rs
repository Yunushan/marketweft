use crate::{
    history::{validate_bar_time, validate_ohlcv},
    Bar, MAX_BARS,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CandleRange {
    pub lower_wick: i64,
    pub body: i64,
    pub upper_wick: i64,
    pub total: i64,
}

/// Decompose each observed candle into its wicks, signed close minus open, and full range.
pub fn candle_ranges(bars: &[Bar]) -> Result<Vec<CandleRange>, String> {
    if bars.len() > MAX_BARS {
        return Err("Candle ranges support up to 100,000 observed bars.".into());
    }
    let mut previous_time = None;
    bars.iter()
        .enumerate()
        .map(|(index, bar)| {
            validate_ohlcv(bar, index)?;
            validate_bar_time(bar.time, previous_time, index)?;
            previous_time = Some(bar.time);
            Ok(CandleRange {
                lower_wick: bar.open.min(bar.close) - bar.low,
                body: bar.close - bar.open,
                upper_wick: bar.high - bar.open.max(bar.close),
                total: bar.high - bar.low,
            })
        })
        .collect()
}
