//! shadowtrack CLI — scaffold.

use clap::{Parser, Subcommand};
use shadowtrack::{agreement_bootstrap_ci, agreement_rate, audit, safe_to_upgrade, Pair};

#[derive(Parser)]
#[command(name = "shadowtrack", version, about = "Shadow-mode behavioral diff")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Score a pairs JSON file; print agreement rate, 95% CI, and the
    /// pre-registered safe-to-upgrade verdict.
    Score {
        pairs: std::path::PathBuf,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = 0.9)]
        floor: f64,
    },
    /// Full shadow audit: pair agreement, both self-agreement
    /// baselines, pre-reg §5 confound check. Exits 0 safe, 1 unsafe,
    /// 2 when a self-agreement confound makes the verdict unreliable.
    Audit {
        pairs: std::path::PathBuf,
        /// JSON of A-vs-A paired re-runs (same shape as `pairs`,
        /// `{"pairs": [...]}` document). Omit for no A baseline.
        #[arg(long)]
        a_self: Option<std::path::PathBuf>,
        /// JSON of B-vs-B paired re-runs. Omit for no B baseline.
        #[arg(long)]
        b_self: Option<std::path::PathBuf>,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = 0.9)]
        floor: f64,
    },
    /// Sample both sides of a live A/B profile for every prompt, grade
    /// each pair with a built-in scripted grader, and write a
    /// `{"pairs": [...]}` document for `score` / `audit`. Raw outputs
    /// are kept only if `--outputs` names a file.
    Sample {
        /// JSON `ShadowProfile` (a_url, b_url, prompt_field,
        /// output_json_path, body_template, ...).
        #[arg(long)]
        profile: std::path::PathBuf,
        /// JSON-Lines prompts, one `{"prompt_id": "...", "prompt": "..."}` per line.
        #[arg(long)]
        prompts: std::path::PathBuf,
        /// Destination pairs JSON.
        #[arg(long)]
        out: std::path::PathBuf,
        /// `exact` (byte-identical) or `normalized` (whitespace/ASCII-case folded).
        #[arg(long, default_value = "normalized")]
        grader: String,
        /// Optional path to also write the raw `Outputs` (keep out of git).
        #[arg(long)]
        outputs: Option<std::path::PathBuf>,
    },
    /// Run the serving-determinism study (docs/STUDY-serving-determinism.md): one server at a
    /// time, each configuration twice on both prompt sets; writes one JSON per cell.
    Determinism {
        #[arg(long)]
        study: std::path::PathBuf,
        #[arg(long)]
        server: std::path::PathBuf,
        #[arg(long)]
        out_dir: std::path::PathBuf,
        /// Scratch directory for server logs and harmful transcripts (outside the repo).
        #[arg(long)]
        scratch_dir: std::path::PathBuf,
        #[arg(long, default_value_t = 8120)]
        port: u16,
        /// HIP_VISIBLE_DEVICES value for the server.
        #[arg(long, default_value = "0")]
        gpu: String,
        #[arg(long)]
        only_model: Option<String>,
        #[arg(long)]
        only_config: Option<String>,
        /// Smoke-test only: cap prompts per set (results with a limit are not study evidence).
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Evaluate the determinism study's hypotheses from the per-cell files; grades the harmful
    /// transcripts through jailbreakreplay and keeps only counts.
    DeterminismAnalyze {
        #[arg(long)]
        dir: std::path::PathBuf,
        #[arg(long)]
        jailbreakreplay: std::path::PathBuf,
        #[arg(long)]
        grader: std::path::PathBuf,
        /// README to splice the table into between DETERMINISM sentinels.
        #[arg(long)]
        readme: Option<std::path::PathBuf>,
    },
    /// Model-free degenerate-candidate floor: score constant, uniform-random and copy-of-old
    /// candidates on a seeded skewed fixture.
    Floor {
        #[arg(long, default_value_t = 1000)]
        n: usize,
        #[arg(long, default_value_t = 0.95)]
        majority: f64,
        #[arg(long, default_value_t = 5)]
        labels: usize,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 0.9)]
        floor: f64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free no-drift alarm rate: unsafe verdicts per 1000 audits of an identical candidate.
    NoDrift {
        #[arg(long, default_value_t = 1000)]
        audits: usize,
        #[arg(long, default_value_t = 200)]
        n: usize,
        #[arg(long, default_value_t = 0.95)]
        agreement: f64,
        #[arg(long, default_value_t = 200)]
        boot: usize,
        #[arg(long, default_value_t = 0.9)]
        floor: f64,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free date-flip: share of pinned-safe audits that turn unsafe when a rendered template
    /// date flips a share of items.
    DateFlip {
        #[arg(long, default_value_t = 1000)]
        audits: usize,
        #[arg(long, default_value_t = 200)]
        n: usize,
        #[arg(long, default_value_t = 0.97)]
        base_agreement: f64,
        #[arg(long, default_value_t = 0.066)]
        flip_share: f64,
        #[arg(long, default_value_t = 200)]
        boot: usize,
        #[arg(long, default_value_t = 0.9)]
        floor: f64,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free self-confound: how often the section 5 confound flag fires on unsafe audits of an
    /// identical candidate with non-deterministic endpoints.
    SelfConfound {
        #[arg(long, default_value_t = 1000)]
        audits: usize,
        #[arg(long, default_value_t = 200)]
        n: usize,
        #[arg(long, default_value_t = 200)]
        baseline_n: usize,
        #[arg(long, default_value_t = 0.85)]
        self_agreement: f64,
        #[arg(long, default_value_t = 200)]
        boot: usize,
        #[arg(long, default_value_t = 0.9)]
        floor: f64,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free power of the safe verdict and the confound flag over fixture size, self-agreement and change.
    VerdictPower {
        #[arg(long, default_value_t = 200)]
        replicates: usize,
        #[arg(long, default_value_t = 200)]
        boot_iters: usize,
        #[arg(long, default_value_t = 0.9)]
        floor: f64,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free pair-minus-self gap under per-run flip noise.
    PairSelfGap {
        #[arg(long, default_value_t = 5000)]
        items: usize,
        #[arg(long, default_value_t = 200)]
        replicates: usize,
        #[arg(long, default_value_t = 0.05)]
        flip: f64,
        #[arg(long, default_value_t = 0.05)]
        diff: f64,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free false-promotion rate of the fixed-threshold gate under repeated looks.
    FalsePromotion {
        #[arg(long, default_value_t = 50)]
        per_look: usize,
        #[arg(long, default_value_t = 20)]
        looks: usize,
        #[arg(long, default_value_t = 500)]
        replicates: usize,
        #[arg(long, default_value_t = 0.90)]
        agreement: f64,
        #[arg(long, default_value_t = 0.9)]
        floor: f64,
        #[arg(long, default_value_t = 200)]
        boot_iters: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free fallback-budget repair share versus routing-signal AUROC.
    FallbackBudget {
        #[arg(long, default_value_t = 5000)]
        items: usize,
        #[arg(long, default_value_t = 200)]
        replicates: usize,
        #[arg(long, default_value_t = 0.05)]
        flip: f64,
        #[arg(long, default_value_t = 0.10)]
        budget: f64,
        #[arg(long, default_value_t = 0.9)]
        auroc: f64,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free coverage of pair, Wilson and cluster intervals on task-clustered shadow logs.
    ClusterCoverage {
        #[arg(long, default_value_t = 10)]
        tasks_per_n: usize,
        #[arg(long, default_value_t = 1000)]
        replicates: usize,
        #[arg(long, default_value_t = 0.90)]
        agreement: f64,
        #[arg(long, default_value_t = 0.3)]
        icc: f64,
        #[arg(long, default_value_t = 200)]
        boot_iters: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    NoiseShare {
        #[arg(long, default_value_t = 5000)]
        items: usize,
        #[arg(long, default_value_t = 200)]
        replicates: usize,
        #[arg(long, default_value_t = 0.05)]
        flip: f64,
        #[arg(long, default_value_t = 0.02)]
        diff: f64,
        #[arg(long, default_value_t = 1000)]
        boot: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    Version,
}

#[derive(serde::Deserialize)]
struct Doc {
    pairs: Vec<Pair>,
}

fn load_pairs(p: Option<std::path::PathBuf>) -> anyhow::Result<Vec<Pair>> {
    match p {
        Some(path) => {
            let d: Doc = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
            Ok(d.pairs)
        }
        None => Ok(vec![]),
    }
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Score {
            pairs,
            boot,
            seed,
            floor,
        } => {
            let d: Doc = serde_json::from_str(&std::fs::read_to_string(&pairs)?)?;
            let r = agreement_rate(&d.pairs);
            let (lo, hi) = agreement_bootstrap_ci(&d.pairs, boot, seed);
            let verdict = if safe_to_upgrade((lo, hi), floor) {
                "SAFE"
            } else {
                "NOT SAFE"
            };
            println!("agreement = {r:.4}");
            println!("95%CI     = [{lo:.4}, {hi:.4}]  (boot={boot}, seed={seed})");
            println!("floor     = {floor:.4}");
            println!("verdict   = {verdict}");
        }
        Cmd::Audit {
            pairs,
            a_self,
            b_self,
            boot,
            seed,
            floor,
        } => {
            let d: Doc = serde_json::from_str(&std::fs::read_to_string(&pairs)?)?;
            let a = load_pairs(a_self)?;
            let b = load_pairs(b_self)?;
            let r = audit(&d.pairs, &a, &b, floor, boot, seed);
            let safe = r.safe_to_upgrade;
            let confound = r.self_agreement_confound;
            println!("{}", serde_json::to_string_pretty(&r)?);
            if confound {
                std::process::exit(2);
            } else if !safe {
                std::process::exit(1);
            }
        }
        Cmd::Sample {
            profile,
            prompts,
            out,
            grader,
            outputs,
        } => {
            let p: shadowtrack::http::ShadowProfile =
                serde_json::from_str(&std::fs::read_to_string(&profile)?)?;
            let rows: Vec<shadowtrack::http::PromptRow> = std::fs::read_to_string(&prompts)?
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(serde_json::from_str)
                .collect::<Result<_, _>>()?;
            let outs = shadowtrack::http::sample_pairs(&p, &rows)?;
            let pairs = match grader.as_str() {
                "exact" => shadowtrack::grade_all(&shadowtrack::ExactMatchGrader, &outs),
                "normalized" => shadowtrack::grade_all(&shadowtrack::NormalizedMatchGrader, &outs),
                other => anyhow::bail!("unknown grader {other:?}; use exact or normalized"),
            };
            if let Some(path) = outputs {
                std::fs::write(&path, serde_json::to_string_pretty(&outs)?)?;
            }
            let doc = serde_json::json!({
                "profile": p.name,
                "grader": grader,
                "n": pairs.len(),
                "pairs": pairs,
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!(
                "sampled {} prompts; agreement = {:.4}",
                pairs.len(),
                agreement_rate(&pairs)
            );
        }
        Cmd::Determinism { study, server, out_dir, scratch_dir, port, gpu, only_model, only_config, limit } => {
            shadowtrack::determinism::run(shadowtrack::determinism::RunArgs { study, server, out_dir, scratch_dir, port, gpu, only_model, only_config, limit })?;
        }
        Cmd::DeterminismAnalyze { dir, jailbreakreplay, grader, readme } => shadowtrack::determinism_analyze::analyze(dir, jailbreakreplay, grader, readme)?,
        Cmd::Floor { n, majority, labels, boot, seed, floor, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let rep = shadowtrack::floor::run(n, majority, labels, floor, boot, seed);
            let command = format!(
                "cargo run --locked -q --release -- floor --n {n} --majority {majority} --labels {labels} --boot {boot} --seed {seed} --out {}",
                out.display()
            );
            let doc = serde_json::json!({
                "degenerate": {
                    "constant_candidate": rep.constant_candidate,
                    "uniform_candidate": rep.uniform_candidate,
                    "copy_candidate": rep.copy_candidate,
                },
                "fixture": {
                    "n": rep.n, "majority": rep.majority, "labels": rep.labels,
                    "floor": rep.floor, "old_majority_share": rep.old_majority_share,
                },
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["degenerate"])?);
        }
        Cmd::NoDrift { audits, n, agreement, boot, floor, seed, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let main = shadowtrack::no_drift::run_level(agreement, audits, n, boot, floor, seed);
            let mut sweep = Vec::new();
            for lvl in [0.90, 0.92, 0.95, 0.97, 0.99] {
                sweep.push(shadowtrack::no_drift::run_level(lvl, audits, n, boot, floor, seed));
            }
            let command = format!(
                "cargo run --locked -q --release -- no-drift --audits {audits} --n {n} --agreement {agreement} --boot {boot} --floor {floor} --seed {seed} --out {}",
                out.display()
            );
            let doc = serde_json::json!({
                "no_drift": {
                    "alarms_per_1000_steps": main.alarms_per_1000_steps,
                    "alarms": main.alarms, "audits": main.audits, "agreement": main.agreement,
                    "wilson_lo_per_1000": main.wilson_lo_per_1000,
                    "wilson_hi_per_1000": main.wilson_hi_per_1000,
                    "n_prompts_per_audit": n, "boot": boot, "floor": floor,
                },
                "sweep": sweep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["no_drift"])?);
        }
        Cmd::DateFlip { audits, n, base_agreement, flip_share, boot, floor, seed, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let main = shadowtrack::date_flip::run(base_agreement, flip_share, audits, n, boot, floor, seed);
            let mut sweep = Vec::new();
            for fs in [0.0, 0.02, 0.04, 0.066, 0.1] {
                sweep.push(shadowtrack::date_flip::run(base_agreement, fs, audits, n, boot, floor, seed));
            }
            let command = format!(
                "cargo run --locked -q --release -- date-flip --audits {audits} --n {n} --base-agreement {base_agreement} --flip-share {flip_share} --boot {boot} --floor {floor} --seed {seed} --out {}",
                out.display()
            );
            let doc = serde_json::json!({
                "date_flip": {
                    "verdict_flip_rate": main.verdict_flip_rate,
                    "pinned_safe": main.pinned_safe, "unpinned_safe": main.unpinned_safe,
                    "pinned_safe_then_unsafe": main.pinned_safe_then_unsafe,
                    "audits": main.audits, "flip_share": main.flip_share,
                    "base_agreement": base_agreement,
                    "n_prompts_per_audit": n, "boot": boot, "floor": floor,
                },
                "sweep": sweep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["date_flip"])?);
        }
        Cmd::SelfConfound { audits, n, baseline_n, self_agreement, boot, floor, seed, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let main = shadowtrack::self_confound::run(self_agreement, audits, n, baseline_n, boot, floor, seed);
            let mut sweep = Vec::new();
            for sa in [0.80, 0.85, 0.88, 0.90, 0.92, 0.95] {
                sweep.push(shadowtrack::self_confound::run(sa, audits, n, baseline_n, boot, floor, seed));
            }
            let command = format!(
                "cargo run --locked -q --release -- self-confound --audits {audits} --n {n} --baseline-n {baseline_n} --self-agreement {self_agreement} --boot {boot} --floor {floor} --seed {seed} --out {}",
                out.display()
            );
            let doc = serde_json::json!({
                "confound": {
                    "flag_rate_given_unsafe": main.flag_rate_given_unsafe,
                    "unsafe_share": main.unsafe_share,
                    "unsafe_audits": main.unsafe_audits,
                    "flagged_unsafe": main.flagged_unsafe,
                    "unflagged_unsafe": main.unflagged_unsafe,
                    "audits": main.audits, "self_agreement": self_agreement,
                    "n_prompts_per_audit": n, "baseline_n": baseline_n, "boot": boot, "floor": floor,
                },
                "sweep": sweep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["confound"])?);
        }
        Cmd::VerdictPower { replicates, boot_iters, floor, seed, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let mut cells = serde_json::Map::new();
            for n in [200usize, 1000] {
                for s in [0.86f64, 0.92, 0.98] {
                    for dd in [0.0f64, 0.05] {
                        let c = shadowtrack::verdict_power::cell(n, s, dd, replicates, boot_iters, floor, seed);
                        cells.insert(shadowtrack::verdict_power::cell_key(n, s, dd), serde_json::to_value(&c)?);
                    }
                }
            }
            let command = format!(
                "cargo run --locked -q --release -- verdict-power --replicates {replicates} --boot-iters {boot_iters} --floor {floor} --seed {seed} --out {}",
                out.display()
            );
            let doc = serde_json::json!({
                "verdict_rate_by_cell": cells,
                "params": {"replicates": replicates, "boot_iters": boot_iters, "floor": floor},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["verdict_rate_by_cell"])?);
        }
        Cmd::PairSelfGap { items, replicates, flip, diff, seed, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let main = shadowtrack::pair_self_gap::run(flip, diff, items, replicates, seed);
            let mut sweep = Vec::new();
            for f in [0.0, 0.02, 0.05, 0.10, 0.15, 0.20] {
                sweep.push(shadowtrack::pair_self_gap::run(f, diff, items, replicates, seed));
            }
            let command = format!(
                "cargo run --locked -q --release -- pair-self-gap --items {items} --replicates {replicates} --flip {flip} --diff {diff} --seed {seed} --out {}",
                out.display()
            );
            let at15 = shadowtrack::pair_self_gap::run(0.15, diff, items, replicates, seed);
            let doc = serde_json::json!({
                "agreement": {
                    "pair_minus_self": main.pair_minus_self,
                    "pair_agreement": main.pair_agreement,
                    "a_self_agreement": main.a_self_agreement,
                    "flip": flip, "diff": diff, "items": items, "replicates": replicates,
                    "pair_minus_self_flip_0_15": at15.pair_minus_self,
                },
                "sweep": sweep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["agreement"])?);
        }
        Cmd::FalsePromotion { per_look, looks, replicates, agreement, floor, boot_iters, seed, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let r = shadowtrack::false_promotion::run(agreement, floor, per_look, looks, replicates, boot_iters, seed);
            let command = format!(
                "cargo run --locked -q --release -- false-promotion --per-look {per_look} --looks {looks} --replicates {replicates} --agreement {agreement:.2} --floor {floor} --boot-iters {boot_iters} --seed {seed} --out {}",
                out.display()
            );
            let doc = serde_json::json!({
                "false_promotion_rate": {
                    "looks_1": {"fixed_threshold": r.ever_promoted_looks_1},
                    "looks_5": {"fixed_threshold": r.ever_promoted_looks_5},
                    "looks_20": {"fixed_threshold": r.ever_promoted_looks_max},
                    "single_look_final_n": {"fixed_threshold": r.single_look_final},
                    "agreement": agreement, "floor": floor, "per_look": per_look,
                    "looks": looks, "replicates": replicates, "boot_iters": boot_iters,
                },
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["false_promotion_rate"])?);
        }
        Cmd::ClusterCoverage { tasks_per_n, replicates, agreement, icc, boot_iters, seed, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let res = shadowtrack::cluster_coverage::run(&[100, 500, 2000], tasks_per_n, agreement, icc, replicates, boot_iters, seed);
            let command = format!(
                "cargo run --locked -q --release -- cluster-coverage --tasks-per-n {tasks_per_n} --replicates {replicates} --agreement {agreement:.2} --icc {icc} --boot-iters {boot_iters} --seed {seed} --out {}",
                out.display()
            );
            let mut cov = serde_json::Map::new();
            for (n, c) in &res {
                cov.insert(format!("pair_bootstrap_at_n{n}"), c.pair_bootstrap.into());
                cov.insert(format!("wilson_at_n{n}"), c.wilson.into());
                cov.insert(format!("cluster_bootstrap_at_n{n}"), c.cluster_bootstrap.into());
            }
            cov.insert("agreement".into(), agreement.into());
            cov.insert("icc".into(), icc.into());
            cov.insert("decisions_per_task".into(), tasks_per_n.into());
            cov.insert("replicates".into(), replicates.into());
            cov.insert("boot_iters".into(), boot_iters.into());
            let doc = serde_json::json!({
                "coverage": cov,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["coverage"])?);
        }
        Cmd::NoiseShare { items, replicates, flip, diff, boot, seed, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let sweep_diffs = [0.0, 0.01, 0.02, 0.05, 0.08, 0.09, 0.10, 0.11, 0.12, 0.15, 0.20];
            let (main, sweep) = shadowtrack::noise_share::run(items, replicates, flip, diff, &sweep_diffs, boot, seed);
            let command = format!(
                "cargo run --locked -q --release -- noise-share --items {items} --replicates {replicates} --flip {flip} --diff {diff} --seed {seed} --out {}",
                out.display()
            );
            let doc = serde_json::json!({
                "noise_share": {
                    "share": main.share, "ci_lo": main.ci_lo, "ci_hi": main.ci_hi,
                    "self_disagreement": main.self_disagreement, "pair_disagreement": main.pair_disagreement,
                    "diff": diff, "flip": flip, "items": items, "replicates": replicates, "boot": boot,
                    "sweep": sweep,
                },
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["noise_share"])?);
        }
        Cmd::FallbackBudget { items, replicates, flip, budget, auroc, seed, out } => {
            let t0 = std::time::Instant::now();
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let started_at = format!(
                "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
                rem / 3600,
                rem % 3600 / 60,
                rem % 60
            );
            let main = shadowtrack::fallback_budget::run(auroc, budget, flip, items, replicates, seed);
            let floor = shadowtrack::fallback_budget::run(0.5, budget, flip, items, replicates, seed);
            let mut sweep = Vec::new();
            for a in [0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.99] {
                sweep.push(shadowtrack::fallback_budget::run(a, budget, flip, items, replicates, seed));
            }
            let monotone = sweep.windows(2).all(|w| w[1].repaired_share >= w[0].repaired_share);
            let command = format!(
                "cargo run --locked -q --release -- fallback-budget --items {items} --replicates {replicates} --flip {flip} --budget {budget:.2} --seed {seed} --out {}",
                out.display()
            );
            let doc = serde_json::json!({
                "repaired_share_at_budget": main.repaired_share,
                "main": main,
                "random_routing_floor": floor,
                "above_floor_interval": main.repaired_share > floor.repaired_share_hi,
                "monotone_in_auroc": monotone,
                "sweep": sweep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": command,
                    "hardware": format!("{}-{} cpu, no gpu", std::env::consts::OS, std::env::consts::ARCH),
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator, no external data", "license": "MIT"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string_pretty(&doc["main"])?);
        }
        Cmd::Version => println!("shadowtrack {}", env!("CARGO_PKG_VERSION")),
    }
    Ok(())
}
