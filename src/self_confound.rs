//! Self-confound: audit an identical candidate whose endpoints are each non-deterministic, and
//! count how often the pre-reg section 5 confound flag fires on the audits that return unsafe.
//! Model-free; seeded.

use crate::{audit, Pair};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ConfoundReport {
    pub self_agreement: f64,
    pub audits: usize,
    pub unsafe_audits: usize,
    pub unsafe_share: f64,
    pub flagged_unsafe: usize,
    pub unflagged_unsafe: usize,
    pub flag_rate_given_unsafe: f64,
}

fn draws(rng: &mut Pcg64Mcg, p: f64, n: usize, tag: &str) -> Vec<Pair> {
    (0..n)
        .map(|i| Pair {
            prompt_id: format!("{tag}{i}"),
            agree: rng.gen::<f64>() < p,
        })
        .collect()
}

pub fn run(
    self_agreement: f64,
    audits: usize,
    n: usize,
    baseline_n: usize,
    boot: usize,
    floor: f64,
    seed: u64,
) -> ConfoundReport {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut uns, mut flagged) = (0usize, 0usize);
    for a in 0..audits {
        let pairs = draws(&mut rng, self_agreement, n, "p");
        let a_self = draws(&mut rng, self_agreement, baseline_n, "a");
        let b_self = draws(&mut rng, self_agreement, baseline_n, "b");
        let s = seed.wrapping_add(1 + 10 * a as u64);
        let r = audit(&pairs, &a_self, &b_self, floor, boot, s);
        if !r.safe_to_upgrade {
            uns += 1;
            if r.self_agreement_confound {
                flagged += 1;
            }
        }
    }
    ConfoundReport {
        self_agreement,
        audits,
        unsafe_audits: uns,
        unsafe_share: if audits == 0 { 0.0 } else { uns as f64 / audits as f64 },
        flagged_unsafe: flagged,
        unflagged_unsafe: uns - flagged,
        flag_rate_given_unsafe: if uns == 0 { 0.0 } else { flagged as f64 / uns as f64 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_seed() {
        let a = serde_json::to_string(&run(0.85, 20, 100, 100, 50, 0.9, 3)).unwrap();
        let b = serde_json::to_string(&run(0.85, 20, 100, 100, 50, 0.9, 3)).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn perfect_agreement_is_safe_and_unflagged() {
        let r = run(1.0, 10, 100, 100, 50, 0.9, 1);
        assert_eq!(r.unsafe_audits, 0);
        assert_eq!(r.flagged_unsafe, 0);
    }

    #[test]
    fn very_low_agreement_is_always_unsafe_and_flagged() {
        let r = run(0.5, 10, 200, 200, 50, 0.9, 1);
        assert_eq!(r.unsafe_audits, 10);
        assert_eq!(r.flagged_unsafe, 10);
        assert_eq!(r.flag_rate_given_unsafe, 1.0);
    }
}
