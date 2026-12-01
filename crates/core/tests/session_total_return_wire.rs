use marketweft_core::{parse_exact_utc, research::session_total_returns_request};

const CALENDAR: &str = include_str!("fixtures/synthetic-total-return-sessions.csv");
const HISTORY: &str = include_str!("fixtures/synthetic-total-return-bars.csv");
const SPLITS: &str = include_str!("fixtures/synthetic-total-return-splits.csv");
const DIVIDENDS: &str = include_str!("fixtures/synthetic-total-return-dividends.csv");

fn request(cutoff: &str, splits: &str, dividends: &str) -> String {
    format!(
        "marketweft-session-total-returns\t1\t{}\t{}\t{}\t60\tDEMO:TOTAL\tUSD\t{cutoff}\n{CALENDAR}{splits}{dividends}{HISTORY}",
        CALENDAR.len(),
        splits.len(),
        dividends.len(),
    )
}

#[test]
fn preserves_signed_exact_cutoff_evidence_and_the_linked_index() {
    let run =
        |time| session_total_returns_request(request(time, SPLITS, DIVIDENDS).as_bytes()).unwrap();
    let known = "2025-06-03T14:01:30Z";
    let original = run(known);
    let rows: Vec<_> = original.lines().collect();
    assert_eq!(rows[0], "marketweft-session-total-returns\t1\t2");
    assert_eq!(
        rows[1],
        format!(
            "S\tDEMO:TOTAL\tUSD\t60\t{}",
            parse_exact_utc(known).unwrap()
        )
    );
    let evidence: Vec<_> = rows[3].split('\t').skip(7).collect();
    assert_eq!(&evidence[..4], &["2", "1", "1", "1"]);
    assert_eq!(
        &evidence[6..],
        &["3000000", "1000000", "101000000", "complete"]
    );
    let revision = run("2025-06-04T14:00:15Z");
    assert!(revision
        .lines()
        .nth(3)
        .unwrap()
        .ends_with("\t3500000\t1500000\t101500000\tcomplete"));
    let final_rows = run("2025-06-09T14:02:00Z");
    assert!(final_rows
        .lines()
        .last()
        .unwrap()
        .ends_with("\t5000000\t\tcomplete"));
    assert_eq!(run(known), original);
}

#[test]
fn rejects_bad_framing_and_supports_omitting_both_corporate_sources() {
    let known = "2025-06-03T14:01:30Z";
    let clean = request(known, "", "");
    let report = session_total_returns_request(clean.as_bytes()).unwrap();
    assert!(report
        .lines()
        .last()
        .unwrap()
        .ends_with("\t0\t-51000000\t49000000\tcomplete"));
    for invalid in [
        clean.replacen("\t1\t", "\t2\t", 1),
        clean.replacen("\tUSD\t", "\tusd\t", 1),
        clean.replacen("\tDEMO:TOTAL\t", "\tdemo:TOTAL\t", 1),
        clean.replacen("\t60\t", "\t0\t", 1),
        request("2025-02-29T14:01:30Z", "", ""),
        format!("marketweft-session-total-returns\t1\t{}\t1\t0\t60\tDEMO:TOTAL\tUSD\t{known}\n{CALENDAR}é", CALENDAR.len()),
    ] {
        assert!(session_total_returns_request(invalid.as_bytes()).is_err());
    }
    assert!(session_total_returns_request(b"\xff").is_err());
}
