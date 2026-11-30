use marketweft_core::{
    parse_csv, parse_exact_utc, parse_sessions, session_weekday_returns, SeasonalReturnBox,
};

const CALENDAR: &str = include_str!("fixtures/synthetic-weekday-sessions.csv");
const HISTORY: &str = include_str!("fixtures/synthetic-weekday-bars.csv");

fn at(value: &str) -> i64 {
    parse_exact_utc(value).unwrap()
}

#[test]
fn includes_a_shortened_close_at_its_exact_utc_second_and_rewinds() {
    let sessions = parse_sessions(CALENDAR).unwrap();
    let bars = parse_csv(HISTORY).unwrap();
    let run = |known| session_weekday_returns(&sessions, &bars, 60, at(known)).unwrap();
    let early = run("2025-03-10T13:31:29Z");
    assert_eq!(early.sessions.len(), 1);
    assert_eq!(early.weekdays[0].observed, 0);
    assert_eq!(early.weekdays[0].pending, 3);
    assert_eq!(early.weekdays[4].unavailable, 1);
    assert_eq!(early.sessions[0].current.unwrap().ticks, 100_000_000);
    assert!(early.sessions[0].prior.is_none());
    let complete = run("2025-03-10T13:31:30Z");
    assert_eq!(complete.sessions.len(), 2);
    assert_eq!(complete.weekdays[0].observed, 1);
    assert_eq!(complete.weekdays[0].pending, 2);
    let last = complete.sessions.last().unwrap();
    assert!(last.early_close);
    assert_eq!(last.prior.unwrap().at, at("2025-03-07T14:31:30Z"));
    assert_eq!(last.current.unwrap().at, at("2025-03-10T13:31:30Z"));
    assert_eq!(last.percent, Some(30_000_000));
    assert_eq!(run("2025-03-10T13:31:29Z"), early);
}

#[test]
fn a_missing_final_bar_breaks_the_next_return_and_the_venue_date_groups_late_sessions() {
    let sessions = parse_sessions(CALENDAR).unwrap();
    let bars = parse_csv(HISTORY).unwrap();
    let known = at("2025-03-23T23:56:30Z");
    let report = session_weekday_returns(&sessions, &bars, 60, known).unwrap();
    assert_eq!(report.sessions.len(), 7);
    assert!(report.sessions[2].current.is_none());
    assert!(report.sessions[3].prior.is_none());
    assert_eq!(report.sessions[3].current.unwrap().ticks, 120_000_000);
    assert!(report.sessions[3].percent.is_none());
    assert_eq!(report.sessions[4].percent, Some(-10_000_000));
    assert_eq!(report.sessions[5].percent, Some(0));
    assert_eq!(report.sessions[6].weekday, 1);
    assert_eq!(report.sessions[6].trading_date, at("2025-03-24T00:00:00Z"));
    assert_eq!(report.sessions[6].closed_at, known);
    assert_eq!(report.sessions[6].percent, Some(25_000_000));
    assert_eq!(
        (
            report.weekdays[0].observed,
            report.weekdays[0].positive,
            report.weekdays[0].unchanged
        ),
        (3, 2, 1)
    );
    assert_eq!(
        (
            report.weekdays[4].observed,
            report.weekdays[4].negative,
            report.weekdays[4].unavailable
        ),
        (1, 1, 1)
    );
    assert_eq!(report.weekdays[6].observed, 0);
    assert_eq!(
        report.weekdays[0].distribution,
        Some(SeasonalReturnBox {
            minimum: 0,
            lower_quartile: 12_500_000,
            median: 25_000_000,
            upper_quartile: 27_500_000,
            maximum: 30_000_000,
        })
    );
}

#[test]
fn distinguishes_a_rounded_zero_from_unchanged_and_covers_a_zero_baseline() {
    let sessions = parse_sessions(CALENDAR).unwrap();
    let mut bars = parse_csv(HISTORY).unwrap();
    for (index, ticks) in [(1, 1_000_000_000_000_000), (3, 1_000_000_000_000_001)] {
        bars[index].open = ticks;
        bars[index].high = ticks;
        bars[index].low = ticks;
        bars[index].close = ticks;
    }
    let known = at("2025-03-10T13:31:30Z");
    let rounded = session_weekday_returns(&sessions, &bars, 60, known).unwrap();
    assert_eq!(rounded.sessions[1].percent, Some(0));
    assert_eq!(
        (rounded.weekdays[0].positive, rounded.weekdays[0].unchanged),
        (1, 0)
    );
    bars[1].open = 0;
    bars[1].high = 0;
    bars[1].low = 0;
    bars[1].close = 0;
    let unavailable = session_weekday_returns(&sessions, &bars, 60, known).unwrap();
    assert_eq!(unavailable.sessions[1].prior.unwrap().ticks, 0);
    assert_eq!(unavailable.sessions[1].percent, None);
    assert_eq!(
        (
            unavailable.weekdays[0].unavailable,
            unavailable.weekdays[0].observed
        ),
        (1, 0)
    );
}
