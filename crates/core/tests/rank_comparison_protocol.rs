use marketweft_core::research::compare_universe_ranks_request;

#[test]
fn rank_comparison_protocol_retains_two_cutoffs_and_exact_price_fields() {
    let membership = include_str!("fixtures/synthetic-universe.csv");
    let prices = include_str!("fixtures/synthetic-universe-prices.csv");
    let header = format!(
        "marketweft-rank-comparison\t1\t{}\t2025-06-02T14:00:00Z\t2025-06-02T14:10:00Z\t2025-06-02T14:12:00Z\t2025-06-02T14:10:00Z\t2025-06-02T14:16:00Z",
        membership.len()
    );
    let request = format!("{header}\n{membership}{prices}");
    let output = compare_universe_ranks_request(request.as_bytes()).unwrap();
    let mut lines = output.lines();
    assert_eq!(
        lines.next(),
        Some("marketweft-rank-comparison\t1\tDEMO-BASKET")
    );
    assert!(lines.next().unwrap().ends_with("\t1"));
    let beta: Vec<_> = lines.next().unwrap().split('\t').collect();
    assert_eq!(beta.len(), 13);
    assert_eq!(beta[0], "BETA-001");
    assert_eq!(beta[6], "56000000,1748873520");
    assert_eq!(beta[11], "50500000,1748873760");
    assert_eq!(beta[12], "-1");
    assert!(lines.next().is_none());
    assert!(
        compare_universe_ranks_request(request.replacen("\t1\t", "\t2\t", 1).as_bytes()).is_err()
    );
}

#[test]
fn rank_comparison_protocol_appends_withdrawal_fields_only_on_affected_rows() {
    let membership = include_str!("fixtures/synthetic-universe.csv");
    let prices = include_str!("fixtures/synthetic-universe-close-withdrawals.csv");
    let header = format!(
        "marketweft-rank-comparison\t1\t{}\t2025-06-02T14:00:00Z\t2025-06-02T14:10:00Z\t2025-06-02T14:17:00Z\t2025-06-02T14:10:00Z\t2025-06-02T14:19:00Z",
        membership.len()
    );
    let response =
        compare_universe_ranks_request(format!("{header}\n{membership}{prices}").as_bytes())
            .unwrap();
    let mut rows = response.lines().skip(1);
    assert_eq!(rows.next().unwrap().split('\t').count(), 13);
    let beta: Vec<_> = rows.next().unwrap().split('\t').collect();
    assert_eq!(beta.len(), 17);
    assert_eq!(beta[0], "BETA-001");
    assert_eq!(beta[6], "");
    assert_eq!(beta[10], "");
    assert_eq!(beta[11], "57000000,1748873880");
    assert_eq!(beta[12], "");
    assert_eq!(&beta[13..], ["", "1748873820", "1748873940", ""]);
}
