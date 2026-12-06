//! False-promotion rate of the fixed-threshold gate (bootstrap lower bound above the floor)
//! checked repeatedly on a growing shadow stream whose true agreement sits exactly at the floor.
//! Model-free; seeded in-process generator.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct FalsePromotionReport {
    pub agreement: f64,
    pub floor: f64,
    pub per_look: usize,
    pub looks: usize,
    pub replicates: usize,
    pub boot_iters: usize,
    /// Share of replicates promoted at any of the first k looks, for k in 1, 5 and `looks`.
    pub ever_promoted_looks_1: f64,
    pub ever_promoted_looks_5: f64,
    pub ever_promoted_looks_max: f64,
    /// Share of replicates whose lower bound passes at the final look alone (n = per_look * looks).
    pub single_look_final: f64,
}

/// Same quantile rule as `agreement_bootstrap_ci`, on a bare outcome slice.
fn lower_bound(outcomes: &[bool], iters: usize, rng: &mut Pcg64Mcg) -> f64 {
    let n = outcomes.len();
    let mut rates = Vec::with_capacity(iters);
    for _ in 0..iters {
        let mut hits = 0usize;
        for _ in 0..n {
            let k = (rng.gen::<u32>() as usize) % n;
            hits += outcomes[k] as usize;
        }
        rates.push(hits as f64 / n as f64);
    }
    rates.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    rates[(iters as f64 * 0.025).floor() as usize]
}

pub fn run(
    agreement: f64,
    floor: f64,
    per_look: usize,
    looks: usize,
    replicates: usize,
    boot_iters: usize,
    seed: u64,
) -> FalsePromotionReport {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut e1, mut e5, mut emax, mut single) = (0usize, 0usize, 0usize, 0usize);
    for _ in 0..replicates {
        let mut outcomes: Vec<bool> = Vec::with_capacity(per_look * looks);
        let mut first_pass: Option<usize> = None;
        let mut final_pass = false;
        for look in 1..=looks {
            for _ in 0..per_look {
                outcomes.push(rng.gen::<f64>() < agreement);
            }
            let pass = lower_bound(&outcomes, boot_iters, &mut rng) > floor;
            if pass && first_pass.is_none() {
                first_pass = Some(look);
            }
            if look == looks {
                final_pass = pass;
            }
        }
        if let Some(l) = first_pass {
            e1 += (l <= 1) as usize;
            e5 += (l <= 5) as usize;
            emax += (l <= looks) as usize;
        }
        single += final_pass as usize;
    }
    let r = replicates as f64;
    FalsePromotionReport {
        agreement,
        floor,
        per_look,
        looks,
        replicates,
        boot_iters,
        ever_promoted_looks_1: e1 as f64 / r,
        ever_promoted_looks_5: e5 as f64 / r,
        ever_promoted_looks_max: emax as f64 / r,
        single_look_final: single as f64 / r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_seed() {
        let a = run(0.9, 0.9, 20, 4, 20, 50, 3);
        let b = run(0.9, 0.9, 20, 4, 20, 50, 3);
        assert_eq!(a.ever_promoted_looks_max, b.ever_promoted_looks_max);
    }

    #[test]
    fn ever_promoted_is_monotone_in_looks() {
        let r = run(0.9, 0.9, 30, 10, 60, 50, 1);
        assert!(r.ever_promoted_looks_1 <= r.ever_promoted_looks_5);
        assert!(r.ever_promoted_looks_5 <= r.ever_promoted_looks_max);
    }

    #[test]
    fn perfect_agreement_always_promotes() {
        let r = run(1.0, 0.9, 50, 3, 10, 50, 1);
        assert_eq!(r.ever_promoted_looks_1, 1.0);
    }

    #[test]
    fn zero_agreement_never_promotes() {
        let r = run(0.0, 0.9, 50, 3, 10, 50, 1);
        assert_eq!(r.ever_promoted_looks_max, 0.0);
    }
}
