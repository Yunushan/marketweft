use marketweft_core::{parse_exact_utc, research::session_weekday_returns_request};

const CALENDAR: &str = include_str!("fixtures/synthetic-weekday-sessions.csv");
const HISTORY: &str = include_str!("fixtures/synthetic-weekday-bars.csv");

fn request(cutoff: &str) -> String {
    format!(
        "marketweft-session-weekday-returns\t1\t{}\t60\t{cutoff}\n{CALENDAR}{HISTORY}",
        CALENDAR.len()
    )
}

#[test]
fn reports_each_trading_weekday_and_only_completed_close_evidence() {
    let before = request("2025-03-10T13:31:29Z");
    let report = session_weekday_returns_request(before.as_bytes()).unwrap();
    let rows: Vec<_> = report.lines().collect();
    assert_eq!(rows.len(), 10);
    assert_eq!(rows[0], "marketweft-session-weekday-returns\t1\t1");
    assert_eq!(rows[2], "W\t1\t0\t0\t3\t0\t0\t0\t\t\t\t\t");
    assert!(!report.contains("130000000"));

    let full = request("2025-03-23T23:56:30Z");
    let result = session_weekday_returns_request(full.as_bytes()).unwrap();
    let close = parse_exact_utc("2025-03-23T23:56:30Z").unwrap();
    let local_date = parse_exact_utc("2025-03-24T00:00:00Z").unwrap();
    let rows: Vec<_> = result.lines().collect();
    assert_eq!(rows.len(), 16);
    assert_eq!(rows[0], "marketweft-session-weekday-returns\t1\t7");
    assert_eq!(rows[1], format!("S\t60\t{close}"));
    assert_eq!(
        rows[2],
        "W\t1\t3\t0\t0\t2\t0\t1\t0\t12500000\t25000000\t27500000\t30000000"
    );
    assert!(rows[12].contains("\t\t\t"));
    assert!(rows[12].ends_with("\t120000000\t"));
    assert!(rows[15].starts_with(&format!("R\t{local_date}\t{close}\t1\t1\t")));
    assert!(rows[15].ends_with(&format!("\t{close}\t135000000\t25000000")));
    assert_eq!(
        session_weekday_returns_request(before.as_bytes()).unwrap(),
        report
    );
}

#[test]
fn rejects_invalid_framing_and_cutoffs() {
    for invalid in [
        request("2025-02-29T00:00:00Z"),
        request("2025-03-10T13:31:30Z").replacen("\t1\t", "\t2\t", 1),
        request("2025-03-10T13:31:30Z").replacen("\t60\t", "\t0\t", 1),
        "marketweft-session-weekday-returns\t1\t1\t60\t2025-03-10T13:31:30Z\né".into(),
        "marketweft-session-weekday-returns\t1\t50\t60\t2025-03-10T13:31:30Z\nshort".into(),
    ] {
        assert!(session_weekday_returns_request(invalid.as_bytes()).is_err());
    }
    assert!(session_weekday_returns_request(b"\xff").is_err());
}
