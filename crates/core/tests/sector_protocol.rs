use marketweft_core::research::{
    compare_sector_heatmaps_request, sector_heatmap_request, MAX_SECTOR_REQUEST_BYTES,
};

const MEMBERSHIP: &str = include_str!("fixtures/synthetic-universe.csv");
const PRICES: &str = include_str!("fixtures/synthetic-universe-prices.csv");
const SECTORS: &str = include_str!("fixtures/synthetic-universe-sectors.csv");
const BASELINE: &str = "2025-06-02T14:00:00Z";
const ACTIVE: &str = "2025-06-02T14:10:00Z";
const REVISED: &str = "2025-06-02T14:16:00Z";

fn request(protocol: &str, times: &[&str], membership: &str) -> String {
    format!(
        "{protocol}\t1\t{}\t{}\t{}\n{membership}{PRICES}{SECTORS}",
        membership.len(),
        PRICES.len(),
        times.join("\t")
    )
}

#[test]
fn native_sector_protocol_preserves_cutoffs_and_empty_snapshots() {
    let snapshot = |known| {
        sector_heatmap_request(
            request(
                "marketweft-sector-heatmap",
                &[BASELINE, ACTIVE, known],
                MEMBERSHIP,
            )
            .as_bytes(),
        )
        .unwrap()
    };
    let before = snapshot(ACTIVE);
    let after = snapshot(REVISED);
    assert!(before.starts_with(
        "marketweft-sector-heatmap\t1\tDEMO-BASKET\nH\t1000000\t600000\t12000\t1\t0\t0\t1\t1\n"
    ));
    assert!(before.contains("S\tFinancials\t400000\t0\t\t\t0\t0\t0\t1\t\n"));
    assert!(after.contains("S\tTechnology\t1000000\t1000000\t16000\t16000\t2\t0\t0\t0\t2\n"));
    assert_eq!(snapshot(ACTIVE), before);
    let comparison = compare_sector_heatmaps_request(
        request(
            "marketweft-sector-comparison",
            &[BASELINE, ACTIVE, ACTIVE, ACTIVE, REVISED],
            MEMBERSHIP,
        )
        .as_bytes(),
    )
    .unwrap();
    assert_eq!(
        comparison,
        format!(
            "marketweft-sector-comparison\t1\tDEMO-BASKET\n{}\n{}",
            before.split_once('\n').unwrap().1,
            after.split_once('\n').unwrap().1
        )
    );
    let empty = "2025-06-02T14:35:00Z";
    let exhausted = sector_heatmap_request(
        request(
            "marketweft-sector-heatmap",
            &[BASELINE, empty, empty],
            MEMBERSHIP,
        )
        .as_bytes(),
    )
    .unwrap();
    assert!(exhausted.ends_with("H\t0\t0\t\t0\t0\t0\t0\t\n"));
}

#[test]
fn native_sector_protocol_checks_length_version_and_utc_boundaries() {
    let prefix = format!("\u{feff}{MEMBERSHIP}");
    let actual = request(
        "marketweft-sector-heatmap",
        &[BASELINE, ACTIVE, ACTIVE],
        &prefix,
    );
    assert!(sector_heatmap_request(actual.as_bytes()).is_ok());
    let broken_length = actual.replacen(&format!("\t{}\t", prefix.len()), "\t1\t", 1);
    assert!(sector_heatmap_request(broken_length.as_bytes()).is_err());
    assert!(sector_heatmap_request(actual.replacen("\t1\t", "\t2\t", 1).as_bytes()).is_err());
    assert!(compare_sector_heatmaps_request(actual.as_bytes()).is_err());
    assert!(sector_heatmap_request(
        request(
            "marketweft-sector-heatmap",
            &[BASELINE, "2025-06-02T14:10:00+00:00", ACTIVE],
            MEMBERSHIP
        )
        .as_bytes()
    )
    .is_err());
    assert!(
        sector_heatmap_request(&vec![0; MAX_SECTOR_REQUEST_BYTES + 1])
            .unwrap_err()
            .contains("byte limit")
    );
}
