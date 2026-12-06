//! Verdict power: sweep fixture size, per-endpoint self-agreement and true behaviour change on
//! seeded synthetic pairs; report how often the safe verdict and the confound flag fire.
//! Model-free; seeded.

use crate::{audit, Pair};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq)]
pub struct CellRates {
    pub n: usize,
    pub self_agreement: f64,
    pub change: f64,
    pub pair_agreement: f64,
    pub replicates: usize,
    pub safe: f64,
    pub confound: f64,
    pub unsafe_unflagged: f64,
}

fn draws(rng: &mut Pcg64Mcg, p: f64, n: usize) -> Vec<Pair> {
    (0..n)
        .map(|i| Pair { prompt_id: i.to_string(), agree: rng.gen::<f64>() < p })
        .collect()
}

/// Pair agreement is the self-agreement minus the true change, floored at 0.
pub fn cell(
    n: usize,
    self_agreement: f64,
    change: f64,
    replicates: usize,
    boot: usize,
    floor: f64,
    seed: u64,
) -> CellRates {
    let pair_p = (self_agreement - change).max(0.0);
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut safe, mut conf, mut uu) = (0usize, 0usize, 0usize);
    for r in 0..replicates {
        let pairs = draws(&mut rng, pair_p, n);
        let a_self = draws(&mut rng, self_agreement, n);
        let b_self = draws(&mut rng, self_agreement, n);
        let rep = audit(&pairs, &a_self, &b_self, floor, boot, seed.wrapping_add(1 + 10 * r as u64));
        if rep.safe_to_upgrade {
            safe += 1;
        } else if !rep.self_agreement_confound {
            uu += 1;
        }
        if rep.self_agreement_confound {
            conf += 1;
        }
    }
    let f = |k: usize| if replicates == 0 { 0.0 } else { k as f64 / replicates as f64 };
    CellRates {
        n,
        self_agreement,
        change,
        pair_agreement: pair_p,
        replicates,
        safe: f(safe),
        confound: f(conf),
        unsafe_unflagged: f(uu),
    }
}

pub fn cell_key(n: usize, s: f64, d: f64) -> String {
    format!("n{n}_s{s:.2}_d{d:.2}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_seed() {
        assert_eq!(cell(100, 0.9, 0.0, 10, 30, 0.9, 3), cell(100, 0.9, 0.0, 10, 30, 0.9, 3));
    }

    #[test]
    fn perfect_agreement_is_safe_and_unflagged() {
        let c = cell(200, 1.0, 0.0, 10, 30, 0.9, 1);
        assert_eq!(c.safe, 1.0);
        assert_eq!(c.confound, 0.0);
    }

    #[test]
    fn low_self_agreement_is_never_safe_and_always_flagged() {
        let c = cell(300, 0.6, 0.0, 10, 30, 0.9, 1);
        assert_eq!(c.safe, 0.0);
        assert_eq!(c.confound, 1.0);
    }

    #[test]
    fn key_format() {
        assert_eq!(cell_key(1000, 0.86, 0.0), "n1000_s0.86_d0.00");
    }
}
