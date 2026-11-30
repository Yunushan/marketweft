use marketweft_core::{observed_drawdown_episodes, parse_csv, DrawdownStatus, MAX_BARS, MAX_TICKS};

#[test]
fn early_open_episode_recovers_with_latest_peak_and_earliest_tied_trough() {
    let bars = parse_csv(include_str!("fixtures/synthetic-drawdown-episodes.csv")).unwrap();
    let closes: Vec<_> = bars.iter().map(|bar| (bar.time, Some(bar.close))).collect();
    let early = observed_drawdown_episodes(&closes[..5]).unwrap();
    let open = early.episodes[0];
    assert_eq!(early.episodes.len(), 1);
    assert_eq!(
        (open.status, open.depth, open.duration_seconds),
        (DrawdownStatus::Open, -8_000_000, 240)
    );
    assert_eq!(
        (open.peak.at, open.trough.at, open.end.at),
        (bars[1].time, bars[3].time, bars[4].time)
    );

    let later = observed_drawdown_episodes(&closes[..13]).unwrap();
    assert_eq!((later.episodes.len(), later.unavailable), (4, 1));
    let recovered = later.episodes[0];
    assert_eq!(
        (
            recovered.status,
            recovered.depth,
            recovered.duration_seconds
        ),
        (DrawdownStatus::Recovered, -8_000_000, 300)
    );
    assert_eq!((recovered.peak, recovered.trough), (open.peak, open.trough));
    assert_eq!(recovered.end.at, bars[5].time);
    let interrupted = later.episodes[1];
    assert_eq!(
        (
            interrupted.status,
            interrupted.depth,
            interrupted.duration_seconds
        ),
        (DrawdownStatus::Interrupted, -100_000_000, 120)
    );
    assert_eq!(interrupted.end.at, bars[7].time);
    assert_eq!(interrupted.trough.ticks, 0);
    assert_eq!(later.episodes[2].status, DrawdownStatus::Recovered);
    assert_eq!(later.episodes[2].peak.at, bars[9].time);
    let active = later.episodes[3];
    assert_eq!(
        (active.status, active.depth, active.duration_seconds),
        (DrawdownStatus::Open, -7_619_048, 120)
    );
    let complete = observed_drawdown_episodes(&closes).unwrap();
    assert_eq!(
        (complete.episodes[3].status, complete.episodes[3].end.ticks),
        (DrawdownStatus::Recovered, 106_000_000)
    );
    assert_eq!(observed_drawdown_episodes(&closes[..5]).unwrap(), early);
}

#[test]
fn missing_and_negative_evidence_resets_the_episode_without_zero_price_inference() {
    let closes = [
        (1, Some(0)),
        (2, Some(1)),
        (3, Some(0)),
        (4, None),
        (5, Some(0)),
        (6, Some(2)),
        (7, Some(-1)),
        (8, Some(1)),
    ];
    let result = observed_drawdown_episodes(&closes).unwrap();
    assert_eq!((result.unavailable, result.episodes.len()), (2, 1));
    assert_eq!(result.episodes[0].status, DrawdownStatus::Interrupted);
    assert_eq!(
        (result.episodes[0].peak.at, result.episodes[0].end.at),
        (2, 3)
    );
    assert!(observed_drawdown_episodes(&[]).unwrap().episodes.is_empty());
    assert!(observed_drawdown_episodes(&[(1, Some(1)), (1, None)]).is_err());
    assert!(observed_drawdown_episodes(&[(1, Some(MAX_TICKS + 1))]).is_err());
    let max: Vec<_> = (0..=MAX_BARS)
        .map(|index| (index as i64, Some(1)))
        .collect();
    assert!(observed_drawdown_episodes(&max).is_err());
}
