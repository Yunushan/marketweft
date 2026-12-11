use marketweft_core::{
    aggregate_bars, chart_study, heikin_ashi, parse_csv, parse_sessions, ChartInterval, Study,
    SCALE,
};

const SESSIONS: &str = concat!(
    "date,open_utc,close_utc,utc_offset_minutes,kind\n",
    "2025-03-07,2025-03-07T14:30:00Z,2025-03-07T21:00:00Z,-300,regular\n",
    "2025-03-10,2025-03-10T13:30:00Z,2025-03-10T20:00:00Z,-240,regular\n",
    "2025-03-11,2025-03-11T13:30:00Z,2025-03-11T17:00:00Z,-240,early\n",
);

#[test]
fn aggregates_observed_bars_on_session_open_and_trading_date() {
    let bars = parse_csv(concat!(
        "time,open,high,low,close,volume\n",
        "2025-03-07T14:30:00Z,10,13,9,12,2\n",
        "2025-03-07T15:00:00Z,12,16,11,14,3\n",
        "2025-03-07T16:30:00Z,14,15,11,12,4\n",
        "2025-03-10T13:30:00Z,20,25,19,21,5\n",
        "2025-03-10T14:00:00Z,21,23,18,22,6\n",
        "2025-03-11T16:45:00Z,22,25,20,24,7\n",
    ))
    .unwrap();
    let sessions = parse_sessions(SESSIONS).unwrap();
    let hours = aggregate_bars(&bars, &sessions, ChartInterval::Hours(1)).unwrap();
    assert_eq!(hours.len(), 4);
    assert_eq!(
        [
            hours[0].open,
            hours[0].high,
            hours[0].low,
            hours[0].close,
            hours[0].volume
        ],
        [10, 16, 9, 14, 5].map(|n| n * SCALE)
    );
    assert_eq!(hours[1], bars[2]);
    assert_eq!(hours[2].time, bars[3].time);
    assert_eq!(hours[2].volume, 11 * SCALE);
    assert_eq!(hours[3], bars[5]);
    assert_eq!(
        aggregate_bars(&bars, &sessions, ChartInterval::Minutes(45)).unwrap(),
        hours
    );
    let days = aggregate_bars(&bars, &sessions, ChartInterval::Days(1)).unwrap();
    assert_eq!(
        days.iter().map(|b| b.volume / SCALE).collect::<Vec<_>>(),
        [9, 11, 7]
    );
    let weeks = aggregate_bars(&bars, &sessions, ChartInterval::Weeks(1)).unwrap();
    assert_eq!(
        weeks.iter().map(|b| b.volume / SCALE).collect::<Vec<_>>(),
        [9, 18]
    );
    let mut after = bars;
    after.last_mut().unwrap().time += 15 * 60;
    assert!(aggregate_bars(&after, &sessions, ChartInterval::Hours(1)).is_err());
}

#[test]
fn chart_studies_and_heikin_ashi_match_reference_vectors() {
    let bars = parse_csv(concat!(
        "time,open,high,low,close,volume\n",
        "2025-03-07T14:30:00Z,8,14,8,10,1\n",
        "2025-03-07T15:00:00Z,10,14,9,12,2\n",
        "2025-03-10T13:30:00Z,13,15,11,14,3\n",
        "2025-03-10T14:00:00Z,14,15,11,12,4\n",
    ))
    .unwrap();
    let sessions = parse_sessions(SESSIONS).unwrap();
    let study = |kind, periods| chart_study(kind, periods, &bars, &sessions).unwrap();
    let ha = heikin_ashi(&bars).unwrap();
    assert_eq!(
        [ha[0].open, ha[0].close, ha[1].open, ha[1].close],
        [9_000_000, 10_000_000, 9_500_000, 11_250_000]
    );
    assert_eq!(
        study(Study::Rsi, [2, 1, 1])
            .iter()
            .map(|v| v[0])
            .collect::<Vec<_>>(),
        [None, None, Some(100.0), Some(50.0)]
    );
    assert_eq!(study(Study::Atr, [2, 1, 1])[3][0], Some(4.375));
    assert_eq!(
        study(Study::Bollinger, [2, 1, 1])[1],
        [Some(11.0), Some(13.0), Some(9.0)]
    );
    assert_eq!(
        study(Study::Macd, [1, 2, 1])[2],
        [Some(1.0), Some(1.0), Some(0.0)]
    );
    let vwap = study(Study::Vwap, [1, 1, 1]);
    assert_eq!(vwap[0][0], Some(32.0 / 3.0));
    assert_eq!(vwap[2][0], Some(40.0 / 3.0));
    assert_eq!(vwap[3][0], Some(272.0 / 21.0));
}
