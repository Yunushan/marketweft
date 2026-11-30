use marketweft_core::research::{
    recorded_trade_markouts_request, MAX_TRADE_MARKOUTS_REQUEST_BYTES,
};
use std::{
    io::Write,
    process::{Command, Stdio},
};

const TRADES: &str = include_str!("fixtures/synthetic-trade-markouts.csv");
const DEPTH: &str = include_str!("fixtures/synthetic-trade-markout-depth.csv");

fn request(known: &str) -> String {
    format!(
        "marketweft-recorded-trade-markouts\t1\t{}\t2\t4\nNASDAQ:NVDA\n2025-06-02T13:59:57Z\n2025-06-02T14:00:15Z\n{known}\n{TRADES}{DEPTH}",
        TRADES.len()
    )
}

#[test]
fn native_markout_protocol_repeats_cutoffs_and_original_quote_stamps() {
    let run = |known| recorded_trade_markouts_request(request(known).as_bytes()).unwrap();
    let early = run("2025-06-02T14:00:02Z");
    assert!(early.contains("M\t1748872803\tpending\t\n"));
    let before = run("2025-06-02T14:00:04Z");
    assert!(before
        .contains("M\t1748872804\tavailable\t1\nH\t101\t1748872803\t1748872803\tsynchronized\n"));
    let after = run("2025-06-02T14:00:06Z");
    assert!(after.starts_with("marketweft-recorded-trade-markouts\t1\t6\nC\tNASDAQ:NVDA\t1748872797\t1748872815\t1748872806\t2\t4\n"));
    assert!(after
        .contains("M\t1748872806\tavailable\t0\nH\t102\t1748872804\t1748872806\tsynchronized\n"));
    assert!(after.contains(
        "M\t1748872803\tavailable\t-3000001\nH\t101\t1748872803\t1748872803\tsynchronized\n"
    ));
    assert_eq!(before, run("2025-06-02T14:00:04Z"));
    let empty = run("2025-06-02T13:59:56Z");
    assert_eq!(empty.lines().count(), 2);
    assert!(empty.starts_with("marketweft-recorded-trade-markouts\t1\t0\n"));
}

#[test]
fn executable_uses_the_same_wire_output_and_rejects_invalid_boundaries() {
    let request = request("2025-06-02T14:00:06Z");
    let mut child = Command::new(env!("CARGO_BIN_EXE_marketweft-research"))
        .arg("trade-markouts")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(request.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        recorded_trade_markouts_request(request.as_bytes())
            .unwrap()
            .as_bytes()
    );

    for input in [
        request.replacen("\t1\t", "\t2\t", 1),
        request.replacen("\t2\t4\n", "\t0\t4\n", 1),
        request.replacen("NASDAQ:NVDA", "nasdaq:nvda", 1),
        request.replacen("2025-06-02T14:00:06Z\n", "2025-02-29T14:00:06Z\n", 1),
    ] {
        assert!(recorded_trade_markouts_request(input.as_bytes()).is_err());
    }
    let split_non_ascii = "marketweft-recorded-trade-markouts\t1\t1\t2\t4\nNASDAQ:NVDA\n2025-06-02T13:59:57Z\n2025-06-02T14:00:15Z\n2025-06-02T14:00:06Z\né";
    assert!(recorded_trade_markouts_request(split_non_ascii.as_bytes())
        .unwrap_err()
        .contains("UTF-8 character"));
    assert!(
        recorded_trade_markouts_request(&vec![0; MAX_TRADE_MARKOUTS_REQUEST_BYTES + 1]).is_err()
    );
}
