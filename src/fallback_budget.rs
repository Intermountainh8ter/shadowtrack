//! Fallback budget: route the top-scored fraction of items back to the old model and report the
//! share of negative flips repaired, as a function of the routing signal's AUROC. Model-free;
//! seeded in-process generator. Scores are binormal: flipped items ~ N(d, 1), others ~ N(0, 1),
//! with d chosen so that AUROC = Phi(d / sqrt(2)).

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct BudgetReport {
    pub auroc: f64,
    pub budget: f64,
    pub flip: f64,
    pub items: usize,
    pub replicates: usize,
    pub repaired_share: f64,
    pub repaired_share_lo: f64,
    pub repaired_share_hi: f64,
}

fn erf(x: f64) -> f64 {
    // Abramowitz-Stegun 7.1.26, max abs error 1.5e-7.
    let s = x.signum();
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0
        - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t
            + 0.254829592)
            * t
            * (-x * x).exp();
    s * y
}

fn phi(x: f64) -> f64 {
    0.5 * (1.0 + erf(x / std::f64::consts::SQRT_2))
}

/// Mean separation d with AUROC = Phi(d / sqrt(2)); bisection on d.
pub fn separation_for_auroc(auroc: f64) -> f64 {
    let (mut lo, mut hi) = (0.0f64, 10.0f64);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if phi(mid / std::f64::consts::SQRT_2) < auroc {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Fraction of flips inside the routed top-`budget` set, mean over replicates, with the
/// 2.5/97.5 percentiles across replicates. `auroc == 0.5` means no signal (random routing).
pub fn run(auroc: f64, budget: f64, flip: f64, items: usize, replicates: usize, seed: u64) -> BudgetReport {
    let d = separation_for_auroc(auroc);
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let k = (budget * items as f64).round() as usize;
    let mut shares = Vec::with_capacity(replicates);
    for _ in 0..replicates {
        let mut scored: Vec<(f64, bool)> = (0..items)
            .map(|_| {
                let f = rng.gen::<f64>() < flip;
                (normal(&mut rng) + if f { d } else { 0.0 }, f)
            })
            .collect();
        let total = scored.iter().filter(|s| s.1).count();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let hit = scored[..k.min(items)].iter().filter(|s| s.1).count();
        shares.push(if total == 0 { 0.0 } else { hit as f64 / total as f64 });
    }
    let mean = shares.iter().sum::<f64>() / replicates as f64;
    shares.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let lo = shares[((replicates as f64 * 0.025).floor() as usize).min(replicates - 1)];
    let hi = shares[((replicates as f64 * 0.975).ceil() as usize).min(replicates - 1)];
    BudgetReport {
        auroc,
        budget,
        flip,
        items,
        replicates,
        repaired_share: mean,
        repaired_share_lo: lo,
        repaired_share_hi: hi,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_seed() {
        let a = run(0.9, 0.1, 0.05, 500, 5, 3);
        let b = run(0.9, 0.1, 0.05, 500, 5, 3);
        assert_eq!(a.repaired_share, b.repaired_share);
    }

    #[test]
    fn separation_inverts_auroc() {
        assert!(separation_for_auroc(0.5).abs() < 1e-3);
        let d = separation_for_auroc(0.9);
        assert!((phi(d / std::f64::consts::SQRT_2) - 0.9).abs() < 1e-6);
    }

    #[test]
    fn no_signal_repairs_about_the_budget() {
        let r = run(0.5, 0.1, 0.05, 5000, 40, 1);
        assert!((r.repaired_share - 0.1).abs() < 0.02);
    }

    #[test]
    fn share_rises_with_auroc() {
        let lo = run(0.6, 0.1, 0.05, 5000, 20, 2).repaired_share;
        let hi = run(0.95, 0.1, 0.05, 5000, 20, 2).repaired_share;
        assert!(hi > lo);
    }
}
