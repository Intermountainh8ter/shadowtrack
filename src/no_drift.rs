//! No-drift alarm rate: replay the committed bootstrap verdict on many audits of a candidate that
//! is statistically identical to the old model, and count unsafe verdicts. Model-free; seeded.

use crate::{agreement_bootstrap_ci, safe_to_upgrade, Pair};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct LevelReport {
    pub agreement: f64,
    pub audits: usize,
    pub alarms: usize,
    pub alarms_per_1000_steps: f64,
    pub wilson_lo_per_1000: f64,
    pub wilson_hi_per_1000: f64,
}

/// Wilson 95% interval for k successes in n trials.
pub fn wilson(k: usize, n: usize) -> (f64, f64) {
    let z = 1.96_f64;
    let (k, n) = (k as f64, n as f64);
    let p = k / n;
    let d = 1.0 + z * z / n;
    let c = (p + z * z / (2.0 * n)) / d;
    let h = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / d;
    ((c - h).max(0.0), (c + h).min(1.0))
}

/// Run `audits` independent no-drift audits of `n` prompts at true per-prompt `agreement`.
pub fn run_level(
    agreement: f64,
    audits: usize,
    n: usize,
    boot: usize,
    floor: f64,
    seed: u64,
) -> LevelReport {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut alarms = 0;
    for a in 0..audits {
        let pairs: Vec<Pair> = (0..n)
            .map(|i| Pair { prompt_id: format!("p{i}"), agree: rng.gen::<f64>() < agreement })
            .collect();
        let ci = agreement_bootstrap_ci(&pairs, boot, seed.wrapping_add(1 + a as u64));
        if !safe_to_upgrade(ci, floor) {
            alarms += 1;
        }
    }
    let (lo, hi) = wilson(alarms, audits);
    let per = 1000.0 / audits as f64;
    LevelReport {
        agreement,
        audits,
        alarms,
        alarms_per_1000_steps: alarms as f64 * per,
        wilson_lo_per_1000: lo * 1000.0,
        wilson_hi_per_1000: hi * 1000.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_seed() {
        let a = serde_json::to_string(&run_level(0.95, 30, 100, 50, 0.9, 3)).unwrap();
        let b = serde_json::to_string(&run_level(0.95, 30, 100, 50, 0.9, 3)).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn perfect_agreement_never_alarms_and_low_agreement_always_does() {
        assert_eq!(run_level(1.0, 20, 100, 50, 0.9, 1).alarms, 0);
        assert_eq!(run_level(0.5, 20, 100, 50, 0.9, 1).alarms, 20);
    }

    #[test]
    fn wilson_brackets_point_estimate() {
        let (lo, hi) = wilson(100, 1000);
        assert!(lo < 0.1 && 0.1 < hi);
    }
}
