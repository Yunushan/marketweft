use marketweft_core::{
    research::recorded_price_profile_request, Instrument, ProfileArea, TradeTape,
};
use std::{
    io::Write,
    process::{Command, Stdio},
};

const TRADES: &str = include_str!("fixtures/synthetic-footprint.csv");

#[test]
fn volume_and_time_opportunity_profiles_reconcile_the_observed_buckets() {
    let id = Instrument::new("NASDAQ", "NVDA").unwrap();
    let tape = TradeTape::parse_aggressors(TRADES, &id).unwrap();
    let query = |known| {
        tape.price_profile(60, 500_000, -1, 60, known, 7_000)
            .unwrap()
    };
    let empty = query(-1);
    assert!(empty.levels.is_empty());
    assert_eq!(empty.volume, None);
    assert_eq!(empty.time_opportunities, None);
    assert_eq!(empty.observed_brackets, 0);

    let early = query(60);
    assert_eq!(early.observed_brackets, 3);
    assert_eq!(
        early
            .levels
            .iter()
            .map(|level| (level.price_from, level.volume.total(), level.opportunities))
            .collect::<Vec<_>>(),
        [
            (-500_000, 1_500_000, 2),
            (100_500_000, 3_000_000, 1),
            (101_000_000, 2_000_000, 1),
        ]
    );
    assert_eq!(
        early.volume,
        Some(ProfileArea {
            point_of_control_from: 100_500_000,
            point_of_control_to: 101_000_000,
            value_from: 100_500_000,
            value_to: 101_500_000,
            covered: 5_000_000,
            total: 6_500_000,
        })
    );
    assert_eq!(
        early.time_opportunities,
        Some(ProfileArea {
            point_of_control_from: -500_000,
            point_of_control_to: 0,
            value_from: -500_000,
            value_to: 101_000_000,
            covered: 3,
            total: 4,
        })
    );

    let later = query(61);
    assert_eq!(later.levels[0].volume.trades, 3);
    assert_eq!(later.levels[0].opportunities, 2);
    assert_eq!(later.levels[1].volume.unknown, 3_000_000);
    assert_eq!(later.volume.unwrap().covered, 13_000_001);
    assert_eq!(later.volume.unwrap().total, 16_600_001);
    assert_eq!(later.volume.unwrap().value_to, 101_000_000);
    assert_eq!(later.time_opportunities, early.time_opportunities);
    assert_eq!(query(65), later);
    assert_eq!(query(60), early);
}

#[test]
fn area_expansion_resolves_ties_towards_lower_prices_and_obeys_exact_thresholds() {
    let id = Instrument::new("NASDAQ", "NVDA").unwrap();
    let csv = concat!(
        "instrument,executed_at,observed_at,sequence,price,size,aggressor\n",
        "NASDAQ:NVDA,0,0,1,0,1,buy\n",
        "NASDAQ:NVDA,0,0,2,1,2,buy\n",
        "NASDAQ:NVDA,0,0,3,2,1,buy\n"
    );
    let tape = TradeTape::parse_aggressors(csv, &id).unwrap();
    let query = |target| tape.price_profile(60, 1_000_000, 0, 0, 0, target);
    let area = query(7_500).unwrap().volume.unwrap();
    assert_eq!(
        (area.value_from, area.value_to, area.covered),
        (0, 2_000_000, 3_000_000)
    );
    assert_eq!(query(7_501).unwrap().volume.unwrap().covered, 4_000_000);
    let tpo = query(10_000).unwrap().time_opportunities.unwrap();
    assert_eq!(tpo.point_of_control_from, 0);
    assert_eq!(tpo.covered, 3);
    assert!(query(0).is_err());
    assert!(query(10_001).is_err());
}

#[test]
fn a_late_trade_adds_opportunity_only_when_it_occupies_a_new_bracket_and_bin() {
    let id = Instrument::new("NASDAQ", "NVDA").unwrap();
    let csv = concat!(
        "instrument,executed_at,observed_at,sequence,price,size,aggressor\n",
        "NASDAQ:NVDA,0,0,1,10,1,buy\n",
        "NASDAQ:NVDA,0,0,2,11,1,sell\n",
        "NASDAQ:NVDA,60,60,3,10,1,buy\n",
        "NASDAQ:NVDA,0,61,4,11,1,unknown\n",
        "NASDAQ:NVDA,0,61,5,12,1,buy\n",
        "NASDAQ:NVDA,60,62,6,11,1,unknown\n"
    );
    let tape = TradeTape::parse_aggressors(csv, &id).unwrap();
    let query = |known| {
        tape.price_profile(60, 1_000_000, 0, 60, known, 7_000)
            .unwrap()
    };
    let counts = |known| {
        query(known)
            .levels
            .into_iter()
            .map(|level| level.opportunities)
            .collect::<Vec<_>>()
    };
    assert_eq!(counts(60), [2, 1]);
    assert_eq!(counts(61), [2, 1, 1]);
    assert_eq!(counts(62), [2, 2, 1]);
    assert_eq!(
        query(62).time_opportunities.unwrap().point_of_control_from,
        10_000_000
    );
}

#[test]
fn native_profile_echoes_the_cutoffs_and_shared_signed_profile_rows() {
    let request = |known| {
        format!(
        "marketweft-recorded-price-profile\t1\tNASDAQ:NVDA\t1969-12-31T23:59:59Z\t1970-01-01T00:01:00Z\t{known}\t60\t0.5\t7000\n{TRADES}"
    )
    };
    let early = request("1970-01-01T00:01:00Z");
    let output = recorded_price_profile_request(early.as_bytes()).unwrap();
    assert_eq!(
        output,
        concat!(
            "marketweft-recorded-price-profile\t1\t3\n",
            "Q\tNASDAQ:NVDA\t-1\t60\t60\t60\t500000\n",
            "H\t3\t7000\n",
            "V\t100500000\t101000000\t100500000\t101500000\t5000000\t6500000\n",
            "T\t-500000\t0\t-500000\t101000000\t3\t4\n",
            "L\t-500000\t0\t1250000\t250000\t0\t2\t2\n",
            "L\t100500000\t101000000\t0\t0\t3000000\t1\t1\n",
            "L\t101000000\t101500000\t0\t2000000\t0\t1\t1\n",
        )
    );
    let late = request("1970-01-01T00:01:01Z");
    assert!(recorded_price_profile_request(late.as_bytes())
        .unwrap()
        .contains("\t13000001\t16600001\n"));
    let empty = request("1969-12-31T23:59:59Z");
    assert!(recorded_price_profile_request(empty.as_bytes())
        .unwrap()
        .ends_with("H\t0\t7000\n"));
    assert!(
        recorded_price_profile_request(early.replacen("\t1\t", "\t2\t", 1).as_bytes()).is_err()
    );
    assert!(
        recorded_price_profile_request(early.replacen("\t7000\n", "\t10001\n", 1).as_bytes())
            .is_err()
    );
    assert_eq!(
        recorded_price_profile_request(early.as_bytes()).unwrap(),
        output
    );

    let mut child = Command::new(env!("CARGO_BIN_EXE_marketweft-research"))
        .arg("price-profile")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(early.as_bytes())
        .unwrap();
    let cli = child.wait_with_output().unwrap();
    assert!(cli.status.success());
    assert_eq!(cli.stdout, output.as_bytes());
}
