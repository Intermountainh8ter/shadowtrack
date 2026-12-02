//! Pair-minus-self gap: pair agreement between two endpoints minus the same endpoint's own
//! repeat-run agreement, when each item has a fixed mode outcome and each run flips it with
//! probability `flip`. Model-free; seeded in-process generator.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct GapReport {
    pub flip: f64,
    pub diff: f64,
    pub items: usize,
    pub replicates: usize,
    pub pair_agreement: f64,
    pub a_self_agreement: f64,
    pub pair_minus_self: f64,
}

/// Mean over replicates. A's mode is a fair coin per item; B's mode differs on a `diff` share.
/// Each run reports the mode flipped with probability `flip`. Pair = A run 1 vs B run 1,
/// self = A run 1 vs A run 2.
pub fn run(flip: f64, diff: f64, items: usize, replicates: usize, seed: u64) -> GapReport {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut pair_sum, mut self_sum) = (0.0, 0.0);
    for _ in 0..replicates {
        let (mut pair, mut slf) = (0usize, 0usize);
        for _ in 0..items {
            let a_mode: bool = rng.gen();
            let b_mode = a_mode ^ (rng.gen::<f64>() < diff);
            let a1 = a_mode ^ (rng.gen::<f64>() < flip);
            let a2 = a_mode ^ (rng.gen::<f64>() < flip);
            let b1 = b_mode ^ (rng.gen::<f64>() < flip);
            pair += (a1 == b1) as usize;
            slf += (a1 == a2) as usize;
        }
        pair_sum += pair as f64 / items as f64;
        self_sum += slf as f64 / items as f64;
    }
    let r = replicates as f64;
    let (p, s) = (pair_sum / r, self_sum / r);
    GapReport {
        flip,
        diff,
        items,
        replicates,
        pair_agreement: p,
        a_self_agreement: s,
        pair_minus_self: p - s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_seed() {
        let a = run(0.05, 0.05, 500, 5, 3);
        let b = run(0.05, 0.05, 500, 5, 3);
        assert_eq!(a.pair_minus_self, b.pair_minus_self);
    }

    #[test]
    fn no_diff_gives_zero_gap_in_expectation() {
        let r = run(0.1, 0.0, 5000, 40, 1);
        assert!(r.pair_minus_self.abs() < 0.01);
    }

    #[test]
    fn matches_analytic_value() {
        // analytic: diff * (2f(1-f) - ((1-f)^2 + f^2)) = 0.05 * (0.095 - 0.905)
        let r = run(0.05, 0.05, 5000, 40, 7);
        assert!((r.pair_minus_self + 0.0405).abs() < 0.005);
    }
}
