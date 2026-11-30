use std::collections::BTreeMap;

use marketweft_core::{rolling_mann_kendall_trend, MAX_BARS};

const CLOSES: [i64; 8] = [-3, -3, -3, -1, -5, -1, 2, 5];

#[test]
fn preserves_signed_ordering_tied_prices_and_the_earlier_prefix() {
    let result = rolling_mann_kendall_trend(3, &CLOSES).unwrap();
    assert_eq!(
        result,
        [
            None,
            None,
            None,
            Some(1_224_745),
            Some(-522_233),
            Some(0),
            Some(1_566_699),
            Some(1_566_699)
        ]
    );
    assert_eq!(
        rolling_mann_kendall_trend(3, &CLOSES[..6]).unwrap(),
        result[..6]
    );
    assert_eq!(
        rolling_mann_kendall_trend(4, &CLOSES).unwrap()[7],
        Some(2_038_099)
    );
    assert_eq!(rolling_mann_kendall_trend(5, &[10; 5]).unwrap(), [None; 5]);
    assert!(rolling_mann_kendall_trend(2, &CLOSES).is_err());
    assert!(rolling_mann_kendall_trend(3, &[i64::MIN]).is_err());
}

#[test]
fn matches_direct_pair_and_tie_counts_for_every_complete_window() {
    let prices: Vec<_> = (0..127)
        .map(|i| i64::from((31 * i + i * i) % 29 - 14))
        .collect();
    for width in 3..34 {
        let actual = rolling_mann_kendall_trend(width, &prices).unwrap();
        for (window, observed) in prices.windows(width).zip(actual.iter().skip(width - 1)) {
            let mut score = 0;
            let mut counts = BTreeMap::new();
            for (index, &a) in window.iter().enumerate() {
                *counts.entry(a).or_insert(0_i64) += 1;
                for &b in &window[index + 1..] {
                    score += (b - a).signum();
                }
            }
            let n = width as i64;
            let correction: i64 = counts.values().map(|&t| t * (t - 1) * (2 * t + 5)).sum();
            let variance = n * (n - 1) * (2 * n + 5) - correction;
            let calculated = (variance != 0).then(|| {
                (score as f64 / (variance as f64 / 18.0).sqrt() * 1_000_000.0).round() as i64
            });
            assert_eq!(*observed, calculated);
        }
    }
}

#[test]
fn handles_every_pair_in_the_maximum_window_without_enumerating_them() {
    let prices: Vec<_> = (0..MAX_BARS as i64).collect();
    let results = rolling_mann_kendall_trend(MAX_BARS, &prices).unwrap();
    assert!(results[..MAX_BARS - 1].iter().all(Option::is_none));
    assert_eq!(results[MAX_BARS - 1], Some(474_333_348));
}
