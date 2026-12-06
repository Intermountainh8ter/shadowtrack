//! Share of old-vs-new disagreement explained by the old version's own repeat-run disagreement.
//! Each item has a mode output per version; a run returns the mode with probability 1 - flip,
//! otherwise an output unique to that run (so two flipped runs never agree). The new version's
//! mode differs from the old one on a fraction `diff` of items. Model-free; seeded generator.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Debug, Serialize, Clone, Copy)]
pub struct Share {
    pub diff: f64,
    pub share: f64,
    pub ci_lo: f64,
    pub ci_hi: f64,
    pub self_disagreement: f64,
    pub pair_disagreement: f64,
}

/// One replicate: (self-disagreement of old run 1 vs old run 2, pair disagreement old run 1 vs new run).
fn replicate(items: usize, flip: f64, diff: f64, rng: &mut Pcg64Mcg) -> (f64, f64) {
    let (mut s, mut p) = (0usize, 0usize);
    for _ in 0..items {
        let old1 = rng.gen::<f64>() >= flip;
        let old2 = rng.gen::<f64>() >= flip;
        let new = rng.gen::<f64>() >= flip;
        let mode_differs = rng.gen::<f64>() < diff;
        s += !(old1 && old2) as usize;
        p += (mode_differs || !(old1 && new)) as usize;
    }
    (s as f64 / items as f64, p as f64 / items as f64)
}

/// Mean of per-replicate noise share at one true difference, with a percentile bootstrap
/// interval over replicates.
pub fn run_diff(items: usize, replicates: usize, flip: f64, diff: f64, boot: usize, rng: &mut Pcg64Mcg) -> Share {
    let reps: Vec<(f64, f64)> = (0..replicates).map(|_| replicate(items, flip, diff, rng)).collect();
    let shares: Vec<f64> = reps.iter().map(|&(s, p)| if p > 0.0 { s / p } else { 0.0 }).collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let mut means: Vec<f64> = (0..boot)
        .map(|_| {
            let sum: f64 = (0..shares.len()).map(|_| shares[rng.gen_range(0..shares.len())]).sum();
            sum / shares.len() as f64
        })
        .collect();
    means.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let lo = means[(boot as f64 * 0.025).floor() as usize];
    let hi = means[((boot as f64 * 0.975).ceil() as usize).min(boot - 1)];
    Share {
        diff,
        share: mean(&shares),
        ci_lo: lo,
        ci_hi: hi,
        self_disagreement: mean(&reps.iter().map(|r| r.0).collect::<Vec<_>>()),
        pair_disagreement: mean(&reps.iter().map(|r| r.1).collect::<Vec<_>>()),
    }
}

/// Main point at `diff` plus a sweep over true differences, one seeded stream.
pub fn run(items: usize, replicates: usize, flip: f64, diff: f64, sweep: &[f64], boot: usize, seed: u64) -> (Share, Vec<Share>) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let main = run_diff(items, replicates, flip, diff, boot, &mut rng);
    let sw = sweep.iter().map(|&d| run_diff(items, replicates, flip, d, boot, &mut rng)).collect();
    (main, sw)
}
