use marketweft_core::{observed_return_distribution, parse_csv, MAX_BARS, MAX_TICKS};

const SAMPLE: &str = include_str!("fixtures/synthetic-return-distribution.csv");

#[test]
fn exact_boundaries_signed_bins_missing_pairs_and_prefixes() {
    let bars = parse_csv(SAMPLE).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| (bar.time, Some(bar.close))).collect();
    let early = observed_return_distribution(100, &closes[..5]).unwrap();
    assert_eq!((early.pairs, early.unavailable, early.unchanged), (4, 0, 1));
    assert_eq!(
        early
            .bins
            .iter()
            .map(|bin| (bin.lower, bin.upper, bin.count))
            .collect::<Vec<_>>(),
        [
            (-1_000_000, 0, 1),
            (0, 1_000_000, 1),
            (1_000_000, 2_000_000, 2)
        ]
    );
    assert_eq!(
        (early.bins[2].first_at, early.bins[2].last_at),
        (closes[3].0, closes[4].0)
    );
    let late = observed_return_distribution(100, &closes).unwrap();
    assert_eq!((late.pairs, late.unavailable, late.unchanged), (8, 2, 1));
    assert_eq!(
        late.bins
            .iter()
            .map(|bin| (bin.lower, bin.count))
            .collect::<Vec<_>>(),
        [
            (-4_000_000, 1),
            (-1_000_000, 2),
            (0, 2),
            (1_000_000, 2),
            (2_000_000, 1)
        ]
    );
    assert_eq!(
        observed_return_distribution(100, &closes[..5]).unwrap(),
        early
    );
    assert_eq!(late.bins[0].first_at, closes[7].0);
}

#[test]
fn small_negative_and_wide_ratio_never_round_into_other_bins() {
    let closes = [
        (1, Some(MAX_TICKS)),
        (2, Some(MAX_TICKS - 1)),
        (3, None),
        (4, Some(1)),
        (5, Some(MAX_TICKS)),
    ];
    let wide = observed_return_distribution(1, &closes).unwrap();
    assert_eq!((wide.pairs, wide.unavailable, wide.unchanged), (2, 2, 0));
    assert_eq!((wide.bins[0].lower, wide.bins[0].upper), (-10_000, 0));
    assert_eq!(wide.bins[1].lower, i128::from(MAX_TICKS - 1) * 100_000_000);
    assert!(wide.bins[1].upper > i128::from(i64::MAX));
    assert!(observed_return_distribution(0, &closes).is_err());
    assert!(observed_return_distribution(10_001, &closes).is_err());
    assert!(observed_return_distribution(100, &[(1, Some(MAX_TICKS + 1))]).is_err());
    assert!(observed_return_distribution(100, &[(1, None), (1, None)]).is_err());
    assert_eq!(observed_return_distribution(100, &[]).unwrap().pairs, 0);
    let history: Vec<_> = (0..MAX_BARS).map(|i| (i as i64, Some(1))).collect();
    let flat = observed_return_distribution(100, &history).unwrap();
    assert_eq!(
        (flat.pairs, flat.unchanged, flat.bins[0].count),
        (99_999, 99_999, 99_999)
    );
}

#[test]
fn native_protocol_keeps_exact_cutoff_evidence_and_the_executable_matches() {
    use marketweft_core::research::return_distribution_request;
    use std::io::Write;
    use std::process::{Command, Stdio};

    let request = |at: &str, width: u32| {
        format!("marketweft-return-distribution\t1\t{at}\t{width}\n{SAMPLE}")
    };
    let early = request("2025-06-05T14:04:00Z", 100);
    let expected = concat!(
        "marketweft-return-distribution\t1\t3\nQ\t1749132240\t100\nH\t4\t0\t1\n",
        "B\t-1000000\t0\t1\t1749132060\t1749132060\n",
        "B\t0\t1000000\t1\t1749132120\t1749132120\n",
        "B\t1000000\t2000000\t2\t1749132180\t1749132240\n",
    );
    assert_eq!(
        return_distribution_request(early.as_bytes()).unwrap(),
        expected
    );
    let empty = request("1970-01-01T00:00:00Z", 100);
    assert_eq!(
        return_distribution_request(empty.as_bytes()).unwrap(),
        "marketweft-return-distribution\t1\t0\nQ\t0\t100\nH\t0\t0\t0\n"
    );
    let late = request("2025-06-05T14:12:00Z", 100);
    assert!(return_distribution_request(late.as_bytes())
        .unwrap()
        .contains("\nH\t8\t2\t1\n"));
    assert_eq!(
        return_distribution_request(early.as_bytes()).unwrap(),
        expected
    );
    assert!(return_distribution_request(early.replace("\t1\t", "\t2\t").as_bytes()).is_err());
    assert!(return_distribution_request(request("2025-02-29T14:04:00Z", 100).as_bytes()).is_err());
    assert!(return_distribution_request(request("2025-06-05T14:04:00Z", 0).as_bytes()).is_err());

    let mut process = Command::new(env!("CARGO_BIN_EXE_marketweft-research"))
        .arg("return-distribution")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(early.as_bytes())
        .unwrap();
    let result = process.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, expected.as_bytes());
}
