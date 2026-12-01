//! Date-flip: replay the committed bootstrap verdict on identical-model audits where a share of
//! items flips with a rendered template date. Same draws feed the pinned and unpinned arms.
//! Model-free; seeded.

use crate::{agreement_bootstrap_ci, safe_to_upgrade, Pair};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct FlipReport {
    pub flip_share: f64,
    pub audits: usize,
    pub pinned_safe: usize,
    pub unpinned_safe: usize,
    pub pinned_safe_then_unsafe: usize,
    pub verdict_flip_rate: f64,
}

pub fn run(
    base: f64,
    flip_share: f64,
    audits: usize,
    n: usize,
    boot: usize,
    floor: f64,
    seed: u64,
) -> FlipReport {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut ps, mut us, mut flips) = (0, 0, 0);
    for a in 0..audits {
        let mut pinned = Vec::with_capacity(n);
        let mut unpinned = Vec::with_capacity(n);
        for i in 0..n {
            let agree = rng.gen::<f64>() < base;
            let sensitive = rng.gen::<f64>() < flip_share;
            let id = format!("p{i}");
            pinned.push(Pair {
                prompt_id: id.clone(),
                agree,
            });
            unpinned.push(Pair {
                prompt_id: id,
                agree: agree && !sensitive,
            });
        }
        let s = seed.wrapping_add(1 + a as u64);
        let p_safe = safe_to_upgrade(agreement_bootstrap_ci(&pinned, boot, s), floor);
        let u_safe = safe_to_upgrade(agreement_bootstrap_ci(&unpinned, boot, s), floor);
        if p_safe {
            ps += 1;
            if !u_safe {
                flips += 1;
            }
        }
        if u_safe {
            us += 1;
        }
    }
    FlipReport {
        flip_share,
        audits,
        pinned_safe: ps,
        unpinned_safe: us,
        pinned_safe_then_unsafe: flips,
        verdict_flip_rate: if ps == 0 {
            0.0
        } else {
            flips as f64 / ps as f64
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_seed() {
        let a = serde_json::to_string(&run(0.97, 0.066, 20, 100, 50, 0.9, 3)).unwrap();
        let b = serde_json::to_string(&run(0.97, 0.066, 20, 100, 50, 0.9, 3)).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn zero_flip_share_never_flips() {
        assert_eq!(
            run(0.99, 0.0, 20, 200, 50, 0.9, 1).pinned_safe_then_unsafe,
            0
        );
    }

    #[test]
    fn full_flip_share_always_flips_safe_audits() {
        let r = run(0.99, 1.0, 20, 200, 50, 0.9, 1);
        assert_eq!(r.unpinned_safe, 0);
        assert_eq!(r.pinned_safe_then_unsafe, r.pinned_safe);
    }
}
