use marketweft_core::{
    parse_exact_utc,
    research::{
        observed_session_total_returns_request, session_total_return_comparison_request,
        session_total_returns_request,
    },
};

const CALENDAR: &str = include_str!("fixtures/synthetic-total-return-sessions.csv");
const HISTORY: &str = include_str!("fixtures/synthetic-total-return-bars.csv");
const SPLITS: &str = include_str!("fixtures/synthetic-total-return-splits.csv");
const DIVIDENDS: &str = include_str!("fixtures/synthetic-total-return-dividends.csv");
const BENCHMARK: &str = include_str!("fixtures/synthetic-total-return-benchmark-bars.csv");
const BENCHMARK_CASH: &str =
    include_str!("fixtures/synthetic-total-return-benchmark-dividends.csv");
const PRICE_SERIES: &str = include_str!("fixtures/synthetic-total-return-provider-series.csv");
const PRICE_BENCHMARK: &str =
    include_str!("fixtures/synthetic-total-return-provider-benchmark.csv");

fn request(cutoff: &str, splits: &str, dividends: &str) -> String {
    format!(
        "marketweft-session-total-returns\t1\t{}\t{}\t{}\t60\tDEMO:TOTAL\tUSD\t{cutoff}\n{CALENDAR}{splits}{dividends}{HISTORY}",
        CALENDAR.len(),
        splits.len(),
        dividends.len(),
    )
}

fn observed_request(cutoff: &str, paired: bool) -> String {
    let mut header = format!(
        "marketweft-observed-session-total-returns\t1\t{}\t60\t{cutoff}\tUSD\tDEMO:TOTAL\tprovider\t{}\t{}\t{}",
        CALENDAR.len(), SPLITS.len(), DIVIDENDS.len(), PRICE_SERIES.len(),
    );
    let mut payload = format!("{CALENDAR}{SPLITS}{DIVIDENDS}{PRICE_SERIES}");
    if paired {
        header.push_str(&format!(
            "\tDEMO:BENCHMARK\tprovider\t0\t{}\t{}",
            BENCHMARK_CASH.len(),
            PRICE_BENCHMARK.len()
        ));
        payload.push_str(BENCHMARK_CASH);
        payload.push_str(PRICE_BENCHMARK);
    }
    format!("{header}\n{payload}")
}

#[test]
fn observed_wire_returns_both_report_times_and_withdrawal_actions() {
    let run = |cutoff, paired| {
        observed_session_total_returns_request(observed_request(cutoff, paired).as_bytes()).unwrap()
    };
    let early = "2025-06-03T14:01:29Z";
    assert!(run(early, false).starts_with("marketweft-observed-session-total-returns\t1\t1\n"));
    let initial = "2025-06-03T14:01:40Z";
    let original = run(initial, true);
    let rows: Vec<_> = original.lines().collect();
    let at = |value| parse_exact_utc(value).unwrap();
    assert_eq!(
        rows[1],
        format!("S\tDEMO:TOTAL\tDEMO:BENCHMARK\tUSD\t60\t{}", at(initial))
    );
    assert_eq!(rows[11], "A\t250000");
    assert!(rows[8].ends_with(&format!(
        "\t{}\t{}\tupsert",
        at("2025-06-03T14:01:00Z"),
        at(initial)
    )));
    let correction = run("2025-06-03T14:01:50Z", true);
    assert!(correction.ends_with("A\t1250000\n"));
    let withdrawn = run("2025-06-03T14:02:00Z", true);
    assert!(withdrawn.ends_with(&format!(
        "\t{}\twithdraw\nA\t\n",
        at("2025-06-03T14:02:00Z")
    )));
    assert!(run("2025-06-03T14:02:10Z", true).ends_with("A\t750000\n"));
    assert_eq!(run(initial, true), original);
    let single = run(initial, false);
    assert!(single.contains("S\tDEMO:TOTAL\t\tUSD"));
    assert!(single.ends_with(&format!("\t{}\tupsert\n", at(initial))));
}

#[test]
fn observed_wire_rejects_invalid_leg_encoding_and_framing() {
    let request = observed_request("2025-06-03T14:01:40Z", true);
    let (header, payload) = request.split_once('\n').unwrap();
    let mut fields: Vec<_> = header.split('\t').collect();
    fields[10] = "8388609";
    for invalid in [
        request.replacen("\tprovider\t", "\tunknown\t", 1),
        request.replacen("\tDEMO:TOTAL\tprovider", "\tDEMO:OTHER\tprovider", 1),
        format!("{request}z"),
        format!("{header}\textra\n{payload}"),
        format!("{}\n{payload}", fields.join("\t")),
        format!("{header}\n{}", &payload[..payload.len() - 3]),
    ] {
        assert!(observed_session_total_returns_request(invalid.as_bytes()).is_err());
    }
    assert!(observed_session_total_returns_request(b"\xff").is_err());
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

fn comparison(cutoff: &str) -> String {
    format!(
        "marketweft-session-total-return-comparison\t1\t{}\t60\t{cutoff}\tUSD\tDEMO:TOTAL\t{}\t{}\t{}\tDEMO:BENCHMARK\t0\t{}\t{}\n{CALENDAR}{SPLITS}{DIVIDENDS}{HISTORY}{BENCHMARK_CASH}{BENCHMARK}",
        CALENDAR.len(), SPLITS.len(), DIVIDENDS.len(), HISTORY.len(), BENCHMARK_CASH.len(), BENCHMARK.len(),
    )
}

#[test]
fn comparison_preserves_both_evidence_rows_and_the_exact_active_difference() {
    let run =
        |cutoff| session_total_return_comparison_request(comparison(cutoff).as_bytes()).unwrap();
    let first = "2025-06-03T14:01:30Z";
    let original = run(first);
    let rows: Vec<_> = original.lines().collect();
    assert_eq!(rows[0], "marketweft-session-total-return-comparison\t1\t2");
    assert_eq!(
        rows[1],
        format!(
            "S\tDEMO:TOTAL\tDEMO:BENCHMARK\tUSD\t60\t{}",
            parse_exact_utc(first).unwrap()
        )
    );
    assert_eq!(rows[4], "A\t");
    assert!(rows[5].ends_with("\t3000000\t1000000\t101000000\tcomplete"));
    assert!(rows[6].ends_with("\t500000\t750000\t100750000\tcomplete"));
    assert_eq!(rows[7], "A\t250000");
    assert!(run("2025-06-04T14:01:00Z").ends_with("A\t-250000\n"));
    assert!(run("2025-06-09T14:02:00Z").ends_with("\tmissing-prior\nA\t\n"));
    assert_eq!(run(first), original);
}

#[test]
fn comparison_rejects_incomplete_oversized_and_ambiguous_framing() {
    let clean = comparison("2025-06-03T14:01:30Z");
    let (header, payload) = clean.split_once('\n').unwrap();
    let mut fields: Vec<_> = header.split('\t').collect();
    let oversized = (8 * 1024 * 1024 + 1).to_string();
    fields[13] = &oversized;
    for invalid in [
        clean.replacen("DEMO:BENCHMARK", "DEMO:TOTAL", 1),
        clean.replacen("DEMO:BENCHMARK", "demo:BENCHMARK", 1),
        format!("{clean}X"),
        format!("{header}\n{}", &payload[..payload.len() - 1]),
        format!("{}\n{payload}", fields.join("\t")),
        "marketweft-session-total-return-comparison\t1\t1\t60\t2025-06-03T14:01:30Z\tUSD\tDEMO:TOTAL\t0\t0\t0\tDEMO:BENCHMARK\t0\t0\t0\né".to_owned(),
    ] {
        assert!(session_total_return_comparison_request(invalid.as_bytes()).is_err());
    }
    assert!(session_total_return_comparison_request(b"\xff").is_err());
}
