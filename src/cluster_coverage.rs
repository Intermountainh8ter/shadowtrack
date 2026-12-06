//! Empirical coverage of agreement intervals when shadowed decisions cluster within tasks.
//! Tasks draw Beta-binomial agreement (Polya urn) with a planted mean and intra-task correlation.
//! Model-free; seeded in-process generator.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Debug, Serialize, Clone, Copy)]
pub struct Coverage {
    pub pair_bootstrap: f64,
    pub wilson: f64,
    pub cluster_bootstrap: f64,
}

/// One task of `m` exchangeable decisions with Beta(a, b) latent agreement, as a Polya urn.
fn draw_task(a: f64, b: f64, m: usize, rng: &mut Pcg64Mcg) -> usize {
    let (mut k, mut hits) = (0.0, 0usize);
    for i in 0..m {
        if rng.gen::<f64>() < (a + k) / (a + b + i as f64) {
            k += 1.0;
            hits += 1;
        }
    }
    hits
}

fn pct_ci(mut rates: Vec<f64>) -> (f64, f64) {
    let iters = rates.len();
    rates.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let lo = rates[(iters as f64 * 0.025).floor() as usize];
    let hi = rates[((iters as f64 * 0.975).ceil() as usize).min(iters - 1)];
    (lo, hi)
}

pub fn wilson(hits: usize, n: usize) -> (f64, f64) {
    let (n, p, z) = (n as f64, hits as f64 / n as f64, 1.96f64);
    let d = 1.0 + z * z / n;
    let c = (p + z * z / (2.0 * n)) / d;
    let h = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / d;
    (c - h, c + h)
}

/// Coverage of the three intervals for a stream of `n` decisions (`n / m` tasks of `m`).
pub fn run_n(
    n: usize,
    m: usize,
    agreement: f64,
    icc: f64,
    replicates: usize,
    boot_iters: usize,
    rng: &mut Pcg64Mcg,
) -> Coverage {
    let s = 1.0 / icc - 1.0;
    let (a, b) = (agreement * s, (1.0 - agreement) * s);
    let tasks = n / m;
    let n = tasks * m;
    let (mut cp, mut cw, mut cc) = (0usize, 0usize, 0usize);
    for _ in 0..replicates {
        let per_task: Vec<usize> = (0..tasks).map(|_| draw_task(a, b, m, rng)).collect();
        let total: usize = per_task.iter().sum();
        // Pair-level bootstrap: resample decisions, ignoring task structure.
        let rates: Vec<f64> = (0..boot_iters)
            .map(|_| {
                let hits = (0..n).filter(|_| (rng.gen::<u32>() as usize) % n < total).count();
                hits as f64 / n as f64
            })
            .collect();
        let (lo, hi) = pct_ci(rates);
        cp += (lo <= agreement && agreement <= hi) as usize;
        let (lo, hi) = wilson(total, n);
        cw += (lo <= agreement && agreement <= hi) as usize;
        // Cluster bootstrap: resample whole tasks.
        let rates: Vec<f64> = (0..boot_iters)
            .map(|_| {
                let hits: usize = (0..tasks).map(|_| per_task[(rng.gen::<u32>() as usize) % tasks]).sum();
                hits as f64 / n as f64
            })
            .collect();
        let (lo, hi) = pct_ci(rates);
        cc += (lo <= agreement && agreement <= hi) as usize;
    }
    let r = replicates as f64;
    Coverage { pair_bootstrap: cp as f64 / r, wilson: cw as f64 / r, cluster_bootstrap: cc as f64 / r }
}

pub fn run(
    sizes: &[usize],
    m: usize,
    agreement: f64,
    icc: f64,
    replicates: usize,
    boot_iters: usize,
    seed: u64,
) -> Vec<(usize, Coverage)> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    sizes.iter().map(|&n| (n, run_n(n, m, agreement, icc, replicates, boot_iters, &mut rng))).collect()
}
