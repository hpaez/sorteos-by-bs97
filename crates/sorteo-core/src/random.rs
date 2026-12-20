//! Randomness for the draw.
//!
//! The engine depends only on the [`RandomSource`] port. The default adapter uses the
//! operating system's cryptographic generator and rejects values that would add bias
//! (rejection sampling), so every ticket has exactly the same odds. Tests plug in a
//! fixed source so results repeat.

/// Port: yields uniform integers in `[0, n)`.
pub trait RandomSource {
    /// `n` must be greater than 0.
    fn below(&mut self, n: u32) -> u32;
}

/// The operating system's cryptographic generator (on Windows, `ProcessPrng`).
#[derive(Debug, Default, Clone, Copy)]
pub struct OsRandom;

impl RandomSource for OsRandom {
    fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0, "below(0) has no result");
        let range = 1u64 << 32;
        // Values from `limit` up are dropped, so every remainder mod n is equally likely.
        let limit = range - range % u64::from(n);
        loop {
            let mut buf = [0u8; 4];
            getrandom::fill(&mut buf).expect("the OS returned no random bytes");
            let v = u64::from(u32::from_le_bytes(buf));
            if v < limit {
                return u32::try_from(v % u64::from(n)).expect("remainder fits in u32");
            }
        }
    }
}

/// Picks an index with odds proportional to its weight (its tickets).
/// Returns `None` when there are no tickets.
///
/// # Panics
///
/// If the tickets add up to more than `u32::MAX`, which no real giveaway reaches.
pub fn pick_weighted(rng: &mut dyn RandomSource, weights: &[u32]) -> Option<usize> {
    let total: u64 = weights.iter().map(|&w| u64::from(w)).sum();
    let total = u32::try_from(total).expect("too many tickets for one draw");
    if total == 0 {
        return None;
    }
    let mut r = rng.below(total);
    for (i, &w) in weights.iter().enumerate() {
        if r < w {
            return Some(i);
        }
        r -= w;
    }
    unreachable!("r always falls inside some weight")
}

/// Shuffles a slice in place (Fisher–Yates).
///
/// # Panics
///
/// If the slice is longer than `u32::MAX` items.
pub fn shuffle<T>(rng: &mut dyn RandomSource, items: &mut [T]) {
    for i in (1..items.len()).rev() {
        let bound = u32::try_from(i + 1).expect("list too long to shuffle");
        items.swap(i, rng.below(bound) as usize);
    }
}

/// Test adapter: returns the given values in order, cycling (mod n).
#[cfg(test)]
#[derive(Debug, Clone)]
pub struct FixedRandom {
    values: Vec<u32>,
    next: usize,
}

#[cfg(test)]
impl FixedRandom {
    #[must_use]
    pub fn new(values: &[u32]) -> Self {
        Self {
            values: values.to_vec(),
            next: 0,
        }
    }
}

#[cfg(test)]
impl RandomSource for FixedRandom {
    fn below(&mut self, n: u32) -> u32 {
        let v = self.values[self.next % self.values.len()];
        self.next += 1;
        v % n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn below_stays_in_range() {
        let mut rng = OsRandom;
        for n in [1, 2, 3, 7, 1000, u32::MAX] {
            for _ in 0..200 {
                assert!(rng.below(n) < n);
            }
        }
    }

    #[test]
    fn pick_weighted_follows_the_weights() {
        // Weights 3,1,1: values 0..3 land on the first, 3 on the second, 4 on the third.
        let mut rng = FixedRandom::new(&[0, 2, 3, 4]);
        let w = [3, 1, 1];
        let got: Vec<_> = (0..4)
            .map(|_| pick_weighted(&mut rng, &w).unwrap())
            .collect();
        assert_eq!(got, vec![0, 0, 1, 2]);
        assert_eq!(pick_weighted(&mut rng, &[]), None);
        assert_eq!(pick_weighted(&mut rng, &[0, 0]), None);
    }

    #[test]
    fn pick_weighted_never_picks_zero_weight() {
        let mut rng = OsRandom;
        for _ in 0..2000 {
            assert_eq!(pick_weighted(&mut rng, &[0, 5, 0]), Some(1));
        }
    }

    #[test]
    fn draw_is_fair_over_200k_draws() {
        // A sub with 3x luck and two regular viewers: ~60 % and ~20 % each.
        let mut rng = OsRandom;
        let mut wins = [0u32; 3];
        let n = 200_000;
        for _ in 0..n {
            wins[pick_weighted(&mut rng, &[3, 1, 1]).unwrap()] += 1;
        }
        let p = |i: usize| f64::from(wins[i]) / f64::from(n);
        assert!((p(0) - 0.6).abs() < 0.006, "sub {:.4}", p(0));
        assert!((p(1) - 0.2).abs() < 0.006, "regular {:.4}", p(1));
        assert!((p(2) - 0.2).abs() < 0.006, "regular {:.4}", p(2));
    }

    #[test]
    fn shuffle_produces_every_order_equally() {
        // 3 items have 6 orders; each should show up ~1/6 of the time.
        let mut rng = OsRandom;
        let mut counts = std::collections::HashMap::new();
        let n = 60_000;
        for _ in 0..n {
            let mut v = [1, 2, 3];
            shuffle(&mut rng, &mut v);
            *counts.entry(v).or_insert(0u32) += 1;
        }
        assert_eq!(counts.len(), 6);
        for (order, c) in counts {
            let p = f64::from(c) / f64::from(n);
            assert!((p - 1.0 / 6.0).abs() < 0.01, "{order:?} {p:.4}");
        }
    }
}
