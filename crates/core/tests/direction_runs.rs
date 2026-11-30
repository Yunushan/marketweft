use marketweft_core::{rolling_close_direction_runs, MAX_BARS};

const CLOSES: [i64; 14] = [-4, -3, -2, -1, -1, -2, -1, 0, -1, -2, -1, 0, 0, 0];

#[test]
fn distinguishes_warmup_flat_moves_zero_and_signed_run_counts() {
    assert_eq!(
        rolling_close_direction_runs(6, &CLOSES).unwrap(),
        [
            None,
            None,
            None,
            None,
            None,
            Some(-1_000_000),
            Some(1_000_000),
            Some(1_000_000),
            Some(0),
            Some(-436_436),
            Some(-436_436),
            Some(-436_436),
            Some(-1_224_745),
            Some(-707_107),
        ],
    );
    assert_eq!(
        rolling_close_direction_runs(7, &CLOSES).unwrap()[13],
        Some(-1_224_745)
    );
    assert_eq!(
        rolling_close_direction_runs(5, &[1, 2, 2, 1, 1]).unwrap(),
        [None; 5]
    );
    assert_eq!(rolling_close_direction_runs(4, &[1; 4]).unwrap(), [None; 4]);
    assert_eq!(
        rolling_close_direction_runs(4, &[1, 2, 3, 4]).unwrap(),
        [None; 4]
    );
    assert!(rolling_close_direction_runs(3, &CLOSES).is_err());
    assert!(rolling_close_direction_runs(4, &[i64::MIN]).is_err());
}

#[test]
fn rolling_window_matches_an_independently_restarted_window_at_every_close() {
    let values: Vec<_> = (0..140)
        .map(|index| ((index * index + 13 * index) % 29) as i64)
        .collect();
    for width in 4..37 {
        let rolling = rolling_close_direction_runs(width, &values).unwrap();
        for (window, actual) in values.windows(width).zip(rolling.iter().skip(width - 1)) {
            let restarted = rolling_close_direction_runs(width, window).unwrap();
            assert_eq!(*actual, restarted[width - 1]);
        }
    }
    let cutoff = 9;
    assert_eq!(
        rolling_close_direction_runs(6, &CLOSES[..cutoff]).unwrap(),
        rolling_close_direction_runs(6, &CLOSES).unwrap()[..cutoff],
    );
}

#[test]
fn supports_the_maximum_alternating_window() {
    let values: Vec<_> = (0..MAX_BARS).map(|index| (index % 2) as i64).collect();
    let rows = rolling_close_direction_runs(MAX_BARS, &values).unwrap();
    assert_eq!(rows[..MAX_BARS - 1], vec![None; MAX_BARS - 1]);
    assert_eq!(rows[MAX_BARS - 1], Some(316_221_441));
}
