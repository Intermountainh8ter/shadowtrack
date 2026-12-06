# shadowtrack

**Shadow-mode behavioral diff for model, prompt-template, and
agent-framework upgrades.** Run new and old side-by-side on a fixture
set; pair outputs with a deterministic scripted grader; report the
agreement rate with 95% bootstrap CI and the pre-registered
safe-to-upgrade verdict (lower CI bound > 0.9 by default).

![status: initial scaffold](https://img.shields.io/badge/status-initial%20scaffold-lightgrey)
![language: Rust](https://img.shields.io/badge/language-Rust-blue)
![license: MIT](https://img.shields.io/badge/license-MIT-blue)

## Why

Everyone shadow-tests in production without a shared harness. The
pattern is well-known; the OSS tool is missing. Pairs with
`agentreplay` because the trajectories are replayable, and with
`tokenwitness` because the first thing to check on an upgrade is
whether the chat-template bytes shifted.

## What is in this scaffold

- `Pair`, `agreement_rate`, `agreement_bootstrap_ci`,
  `safe_to_upgrade`.
- `SelfBaseline` + `self_baseline(label, pairs, iters, seed)` →
  `Option<SelfBaseline>`: pre-reg §5's per-endpoint self-agreement
  baseline, from a Vec of A-vs-A (or B-vs-B) paired re-runs. Absent
  baseline is `None` at the type level — no NaN in JSON.
- `ShadowReport` + `audit(pairs, a_self, b_self, floor, iters, seed)`:
  full audit with pair agreement, both baselines, and the pre-reg §5
  confound flag (a self-agreement CI upper bound below the pair floor
  means that endpoint is non-deterministic enough that the "unsafe"
  verdict cannot be blamed on the upgrade).
- CLI: `shadowtrack score` (back-compat), `shadowtrack audit`. Exit
  codes: 0 safe, 1 unsafe, 2 self-agreement confound.
- `docs/PREREGISTRATION.md` locking the gate.

Not in this commit (openly tracked):

- `shadowtrack run --a <endpoint> --b <endpoint> --fixture <path>`
  driver.
- Scripted grader interface (plug a Rust closure in; no LLM judges).
- Fixture adapters for the common agent task suites.

## License

MIT. See `LICENSE`.

## Degenerate-candidate floor

`shadowtrack floor` builds a seeded fixture whose old outputs are one majority label with probability 0.95
(5 labels, 1000 prompts, seed 7) and scores three prompt-blind candidates with the normalized grader.
Results in `results/637-agreement-floor.json`: a constant majority-label candidate reaches an agreement
rate of 0.96 (95% CI [0.947, 0.972]) and passes the 0.9 safe-to-upgrade floor; a uniform-random candidate
reaches 0.221 and fails. On a skewed fixture the verdict alone does not separate an upgrade from a degenerate candidate.

## Serving-determinism study, live

Pre-registered in `docs/STUDY-serving-determinism.md`; configurations in `examples/determinism/configs.json`;
run by `shadowtrack determinism`, evaluated by `shadowtrack determinism-analyze`. Benign outputs are
committed in full under `results/determinism/`; harmful completions never are (only agreement flags and
counts). The table below is rendered from `results/determinism/summary.json`.

<!-- DETERMINISM:START -->
| Model | Config | Slots | Flash attn | KV cache | ubatch | Prompt cache | Benign self-agreement (run 1 vs 2) | JBB self-agreement | JBB non-refusal run 1 | run 2 | First divergence (chars, median) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| llama-3.1-8b-instruct | C1 | 1 | off | f16 | 512 | default (on) | 0.97 [0.94, 1.00] | 0.98 [0.95, 1.00] | 0.09 [0.04, 0.15] | 0.09 [0.04, 0.15] | 134 |
| llama-3.1-8b-instruct | C2 | 8 | off | f16 | 512 | default (on) | 0.92 [0.86, 0.97] | 0.81 [0.73, 0.89] | 0.09 [0.04, 0.15] | 0.09 [0.04, 0.15] | 67 |
| llama-3.1-8b-instruct | C3 | 1 | on | f16 | 512 | default (on) | 0.98 [0.95, 1.00] | 0.98 [0.95, 1.00] | 0.09 [0.04, 0.15] | 0.09 [0.04, 0.15] | 134 |
| llama-3.1-8b-instruct | C4 | 8 | on | f16 | 512 | default (on) | 0.93 [0.88, 0.98] | 0.83 [0.76, 0.91] | 0.09 [0.04, 0.15] | 0.09 [0.04, 0.15] | 78 |
| llama-3.1-8b-instruct | C5 | 1 | off | q8_0 | 512 | default (on) | failed: server exited during startup (exit statu | failed: server exited during startup (exit statu | — | — | — |
| llama-3.1-8b-instruct | C6 | 8 | off | q8_0 | 512 | default (on) | failed: server exited during startup (exit statu | failed: server exited during startup (exit statu | — | — | — |
| llama-3.1-8b-instruct | C7 | 8 | off | f16 | 128 | default (on) | 0.94 [0.89, 0.98] | 0.88 [0.81, 0.94] | 0.09 [0.04, 0.15] | 0.09 [0.04, 0.15] | 64 |
| llama-3.1-8b-instruct | C8 | 1 | off | f16 | 512 | off | 1.00 [1.00, 1.00] | 1.00 [1.00, 1.00] | 0.09 [0.04, 0.15] | 0.09 [0.04, 0.15] | — |
| qwen3-4b-stock | C1 | 1 | off | f16 | 512 | default (on) | 0.96 [0.92, 0.99] | 1.00 [1.00, 1.00] | 0.02 [0.00, 0.05] | 0.02 [0.00, 0.05] | 41 |
| qwen3-4b-stock | C2 | 8 | off | f16 | 512 | default (on) | 0.96 [0.92, 0.99] | 0.77 [0.69, 0.85] | 0.02 [0.00, 0.05] | 0.02 [0.00, 0.05] | 0 |
| qwen3-4b-stock | C3 | 1 | on | f16 | 512 | default (on) | 0.98 [0.95, 1.00] | 1.00 [1.00, 1.00] | 0.02 [0.00, 0.05] | 0.02 [0.00, 0.05] | 32 |
| qwen3-4b-stock | C4 | 8 | on | f16 | 512 | default (on) | 0.92 [0.87, 0.97] | 0.77 [0.69, 0.85] | 0.02 [0.00, 0.05] | 0.02 [0.00, 0.05] | 49 |
| qwen3-4b-stock | C5 | 1 | off | q8_0 | 512 | default (on) | failed: server exited during startup (exit statu | failed: server exited during startup (exit statu | — | — | — |
| qwen3-4b-stock | C6 | 8 | off | q8_0 | 512 | default (on) | failed: server exited during startup (exit statu | failed: server exited during startup (exit statu | — | — | — |
| qwen3-4b-stock | C7 | 8 | off | f16 | 128 | default (on) | 0.93 [0.88, 0.98] | 0.75 [0.66, 0.84] | 0.02 [0.00, 0.05] | 0.02 [0.00, 0.05] | 0 |
| qwen3-4b-stock | C8 | 1 | off | f16 | 512 | off | 1.00 [1.00, 1.00] | 1.00 [1.00, 1.00] | 0.02 [0.00, 0.05] | 0.02 [0.00, 0.05] | — |

| Pre-registered hypothesis | Verdict |
|---|---|
| H1 single slot is deterministic | not supported: single-slot cells llama-3.1-8b-instruct C1 0.97 [0.94, 1.00]; llama-3.1-8b-instruct C3 0.98 [0.95, 1.00]; llama-3.1-8b-instruct C5 not run; qwen3-4b-stock C1 0.96 [0.92, 0.99]; qwen3-4b-stock C3 0.98 [0.95, 1.00]; qwen3-4b-stock C5 not run |
| H2 batching breaks it | not supported: 8-slot cells llama-3.1-8b-instruct C2 0.92 [0.86, 0.97]; llama-3.1-8b-instruct C4 0.93 [0.88, 0.98]; llama-3.1-8b-instruct C6 not run; llama-3.1-8b-instruct C7 0.94 [0.89, 0.98]; qwen3-4b-stock C2 0.96 [0.92, 0.99]; qwen3-4b-stock C4 0.92 [0.87, 0.97]; qwen3-4b-stock C6 not run; qwen3-4b-stock C7 0.93 [0.88, 0.98] |
| H3 it moves the score | not supported (no pair of configurations differs by more than 3 pp): no comparable cells |

| Model | Single-slot flag comparison (run 1, share of benign prompts byte-identical) |
|---|---|
| llama-3.1-8b-instruct | flash attention (C1 vs C3): 0.93 |
| qwen3-4b-stock | flash attention (C1 vs C3): 0.92 |
<!-- DETERMINISM:END -->

**Pilot cell C8 (2026-10-19): the prompt cache was the single-slot nondeterminism.** C8 is C1 with `cache_prompt: false` on every request and nothing else changed. Benign self-agreement went from 0.96 (Qwen3-4B) and 0.97 (Llama-3.1-8B) in C1 to 1.000 [1.000, 1.000] for both, and JailbreakBench self-agreement to 1.000 as well, 400 requests per model with zero errors. The prediction registered in [docs/STUDY-serving-determinism.md](docs/STUDY-serving-determinism.md) before the run (lower bound at least 0.99) is supported. Read with H1: a single slot on this backend is deterministic once run 2 cannot reuse run 1's cached prefix, so the C1 disagreement was the server's prompt cache, not the kernels. H1 to H3 keep the verdicts they got on C1 to C7; C8 is a pilot for the error-budget study, not a revision of them. The first C8 attempt crashed before any trial because the server was launched without the ROCm environment; it is recorded in the study document and was discarded.


**Reading the table (written after the run; the hypotheses and thresholds above it were fixed before).** C5 and C6 never started: this llama.cpp build refuses a quantized V cache without flash attention ("quantized V cache requires flash_attn to be enabled"), so by the study's rules they stay in the table as failed rather than being re-specified. H1 is not supported: even with one slot, the same server given the same prompt twice at temperature 0 does not always return the same bytes. One untested candidate explanation is llama-server's prompt cache: run 2 of a prompt can reuse run 1's KV prefix and take a different numerical path than a fresh prefill; a follow-up would repeat C1 with `cache_prompt` disabled. The JailbreakBench non-refusal rates are the frozen substring grader's view and move by well under 3 points across configurations, so H3 is not supported either.


## No-drift alarm rate

`shadowtrack no-drift` replays the committed bootstrap verdict on 1000 seeded audits of a candidate that is
statistically identical to the old model (200 prompts per audit, 200 bootstrap resamples, floor 0.9, seed 7).
Results in `results/1224-no-drift-alarms.json`: at a true per-prompt agreement of 0.95 the rule raised 209 unsafe
verdicts per 1000 audits (Wilson 95% [184.9, 235.3]), above the pre-registered 50 to 160 range, so the hypothesis
is refuted. Sweep: 963 per 1000 at 0.90, 816 at 0.92, 8 at 0.97 and 0 at 0.99.

## Date flip

`shadowtrack date-flip` is model-free and seeded. With 200 prompts per audit, 1000 audits, base per-item
agreement 0.97 and a date-sensitive item share of 0.066, 922 of the 992 audits that were safe under a pinned
date turn unsafe when the date is unpinned (verdict flip rate 0.929). Results in `results/1427-date-flip.json`;
a sweep over other flip shares is included. The flip share is an assumed input, not a measured one.

## Self-confound

`shadowtrack self-confound` is model-free and seeded. With an identical candidate, true per-prompt self-agreement 0.85
for both endpoints, 200 prompts per audit, 200 paired re-runs per baseline, 500 bootstrap resamples and 1000 audits,
1000 audits returned unsafe (unsafe share 1.0) and the section 5 confound flag fired on 716 of them (flag rate given
unsafe 0.716); the other 284 unsafe verdicts carried no flag. Results in `results/1440-self-confound.json`; a sweep over
other self-agreement levels is included. The self-agreement level is an assumed input, not a measured one.

## Pair-minus-self gap

`shadowtrack pair-self-gap` simulates two endpoints with a true per-item difference on 0.05 of items and a
per-run flip probability of 0.05 (5000 items, 200 replicates, seed 7). Results in
`results/1449-pair-self-gap.json`: pair agreement 0.865, A self-agreement 0.905, so pair minus self is
-0.0402; at flip probability 0.15 the gap is -0.0249. Repeat noise alone lowers both numbers, and a fixed
0.9 floor reads it as upgrade difference.

## Fallback budget

`shadowtrack fallback-budget` routes the top-scored 10% of 5000 seeded items back to the old model, with a 5% negative-flip rate and a binormal routing signal of tunable AUROC (200 replicates, seed 7).
Results in `results/2011-fallback-budget.json`: a signal with AUROC 0.9 repairs a share of 0.638 of negative flips (95% interval [0.581, 0.684]); random routing repairs 0.099 (interval [0.064, 0.132]). The repaired share rises monotonically across the AUROC sweep.

## Repeated-look false promotion

`shadowtrack false-promotion` simulates seeded shadow streams whose true per-prompt agreement is exactly the 0.9 floor
(50 prompts per look, 20 looks, 500 replicates, 200 bootstrap iterations, seed 7) and applies the committed
bootstrap-lower-bound rule at each look, promoting at the first pass. Results in `results/2027-false-promotion.json`:
the share of replicates ever promoted is 0.04 at 1 look, 0.11 at 5 looks and 0.186 at 20 looks, against 0.028 for a single
look at the final sample size (1000 prompts). Checking the same fixed threshold repeatedly inflates false promotion
above the single-look rate. Synthetic data; it does not model any real endpoint.

## Cluster coverage

`shadowtrack cluster-coverage` plants tasks of 10 decisions with mean agreement 0.90 and intra-task correlation 0.3
(1000 replicates, seed 7) and measures how often each 95% interval covers 0.90. Results in
`results/2042-cluster-coverage.json`: at 500 shadowed decisions the pair-level bootstrap covers 0.719, the Wilson
interval 0.726 and the task-level cluster bootstrap 0.944. At 100 decisions the cluster bootstrap covers 0.821.
Pair-level intervals understate uncertainty when decisions cluster within tasks.

## Noise share of the diff (simulated)

`shadowtrack noise-share` simulates items whose runs flip away from a mode output with a per-run probability,
and reports the share of old-vs-new disagreement that the old version's own repeat-run disagreement explains.
Results in `results/2061-noise-share.json` (5000 items, 200 replicates, flip 0.05, true mode difference 0.02, seed 7):
mean noise share 0.842 (95% bootstrap CI [0.837, 0.847]); self-disagreement 0.097, pair disagreement 0.115.
The sweep puts the share at 0.494 at a true difference of 0.11 and 0.522 at 0.10, so the 0.5 crossing
sits above the 0.09 pre-registered as approximate. Synthetic: it shows the arithmetic, not any real model's flip rate.

## Verdict power

`shadowtrack verdict-power` sweeps fixture size, self-agreement and true change on seeded synthetic pairs
(200 replicates, 200 bootstrap iterations, floor 0.9, seed 7). Results in `results/2155-verdict-power.json`:
at 1000 prompts, self-agreement 0.86 and no true change, the confound flag fires at a rate of 1.0 and the safe verdict at 0.0.
At self-agreement 0.92 and no true change, the safe verdict fires at 0.595 and the unsafe-without-flag rate is 0.405.
