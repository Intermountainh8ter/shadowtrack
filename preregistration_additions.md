## 2026-11-27T06:32:18Z agreement-floor proposal:2884d8b409d32c7642b307fffdce6e6069a43620b9da4aff94cf4821bccaff8f

Hypothesis: on a seeded 1000-prompt fixture whose old model emits one majority label with probability 0.95 (4 other labels share the rest), a constant candidate that always emits the majority label reaches an agreement rate of at least 0.93 and its bootstrap lower bound exceeds the 0.9 floor, so the safe-to-upgrade verdict passes a degenerate candidate; a uniform-random candidate stays below 0.4.

Metric: `/degenerate/constant_candidate/agreement_rate` in `results/637-agreement-floor.json`.

Expected: at least 0.93 (range 0.93 to 0.97), constant-candidate safe verdict true.

Falsifier: constant-candidate agreement rate below 0.93, or its bootstrap lower bound at or below 0.9, on the seeded fixture (seed 7).

## 2026-11-30T18:35:21Z no-drift-alarms proposal:0f4eb27295aa91f866e5482615946b0137384ed30afe704f922502a82b756438

Hypothesis: when the candidate is statistically identical to the old model, with true per-prompt agreement 0.95 between independent runs, 200 prompts per audit and 1000 seeded replays, the committed safe-to-upgrade rule (bootstrap lower bound above 0.9) raises a false unsafe alarm in 50 to 160 of 1000 audits.

Metric: `/no_drift/alarms_per_1000_steps` in `results/1224-no-drift-alarms.json` (a step is one audit).

Expected: between 50 and 160 at true agreement 0.95, n=200, seed 7. A sweep over other agreement levels is reported alongside.

Falsifier: fewer than 50 or more than 160 unsafe verdicts per 1000 no-drift audits at true agreement 0.95, n=200, seed 7.

## 2026-12-01T23:13:37Z date-flip proposal:26509a78066ff1b3b4d03cc9acb0496082e739a6b81551bb278b65215dc26f64

Hypothesis: with 200 prompts per audit, 1000 seeded audits, base per-item agreement 0.97 and a date-sensitive item share of 0.066 whose items always disagree between date renderings, the committed rule (bootstrap lower bound above 0.9) returns unsafe on at least 80% of audits that returned safe under a pinned date (flip share 0), so the verdict flips to unsafe for a reason unrelated to model change.

Metric: `/date_flip/verdict_flip_rate` in `results/1427-date-flip.json` (share of pinned-safe audits that turn unsafe when the date is unpinned; the same per-item draws are reused for both arms).

Expected: at least 0.80 (range 0.80 to 1.0) at flip share 0.066, n=200, seed 7.

Falsifier: verdict_flip_rate below 0.80 at flip share 0.066, n=200, 1000 audits, seed 7.

## 2026-12-02T00:07:30Z self-confound proposal:b54e6f0944206dcc6eaeda95adf8bd7b7c06cc247edd1c5f67fcdd4d826ceec3

Hypothesis: with an identical candidate, true per-prompt self-agreement 0.85 for both endpoints (so pair agreement equals self-agreement), 200 prompts per audit, 200 paired re-runs per baseline and 1000 seeded audits, the committed rule returns unsafe on at least 0.95 of audits, and the self-agreement confound flag (self CI upper bound below the 0.9 floor) fires on at least 0.5 of those unsafe audits, so the remainder are unsafe verdicts blamed on the upgrade with no flag.

Metric: `/confound/flag_rate_given_unsafe` in `results/1440-self-confound.json`.

Expected: between 0.5 and 0.95 at self-agreement 0.85, n=200, seed 7. A sweep over other self-agreement levels is reported alongside.

Falsifier: flag_rate_given_unsafe below 0.5 or above 0.95, or unsafe share of audits below 0.95, at self-agreement 0.85, n=200, 1000 audits, seed 7.

## 2026-12-02T00:47:40Z pair-self-gap proposal:801677c61a64890145a142d7f5eb62f740999b68b87d20ed1421733db3cc374d

Hypothesis: with binary per-item outcomes, per-run flip probability 0.05 on both endpoints, 5000 items, and a true mode difference on 0.05 of items, the mean of (pair agreement minus A self-agreement) over 200 seeded replicates is negative and lies in [-0.05, -0.03], and at flip probability 0.15 its magnitude falls under 0.03, so a fixed 0.9 floor reads repeat noise as upgrade difference.

Metric: `/agreement/pair_minus_self` in `results/1449-pair-self-gap.json`.

Expected: negative, between -0.05 and -0.03, at flip 0.05, difference fraction 0.05, 5000 items, 200 replicates, seed 7.

Falsifier: mean pair_minus_self at those settings outside [-0.05, -0.03], or the magnitude at flip 0.15 not below 0.03.

## 2026-12-06T03:33:46Z fallback-budget proposal:966d157d515e88785bbfed3d31043fca27515a2e11570a1521d5dd5bd6bc700e

Hypothesis: with 5000 seeded items, a 5% negative-flip rate and a 10% fallback budget (the top-scored 10% of items are routed back to the old model, which repairs any negative flip among them), a signal with AUROC 0.9 repairs a larger share of negative flips than random routing (which repairs about the budget fraction, 0.10), and the repaired share rises monotonically with AUROC.

Metric: `/repaired_share_at_budget` in `results/2011-fallback-budget.json` (mean over 200 seeded replicates at AUROC 0.9).

Expected: increases to at least 0.40, against a random-routing floor near 0.10. A sweep over AUROC is reported alongside.

Falsifier: repaired share at AUROC 0.9 below 0.25, or not above the random-routing floor's 95% interval, or non-monotone in AUROC across the sweep.

## 2026-12-06T04:39:13Z false-promotion proposal:ad82397b79f645505529f776a08b58b5d26cb4e830e5c856d29781f75e81feee

Hypothesis: with true per-prompt agreement 0.90 (exactly at the floor, so any promotion is noise), 50 new prompts per look, 500 seeded replicates and 200 bootstrap iterations per look, applying the committed rule (bootstrap 95% lower bound above 0.9) and promoting at the first passing look, the share of replicates ever promoted over 20 cumulative looks lies in [0.05, 0.25] and is at least 2x the share promoted by a single look at the final sample size (1000 prompts), so repeated checking inflates false promotion beyond the nominal single-look rate.

Metric: `/false_promotion_rate/looks_20/fixed_threshold` in `results/2027-false-promotion.json`.

Expected: increases to between 0.05 and 0.25 at 20 looks, at least 2x the single-look rate at n=1000, at 50 prompts per look, 500 replicates, 200 bootstrap iterations, seed 7. Shares at 1 and 5 looks are reported alongside.

Falsifier: false_promotion_rate at 20 looks below 0.05 or above 0.25, or less than 2x the single-look rate at n=1000, at true agreement 0.90, 50 prompts per look, 500 replicates, seed 7.

## 2026-12-06T05:56:09Z cluster-coverage proposal:caffa42eadf144f86a8bf2dd01a0f7c720838bc6c4a1a39bdf19f10bc1886dd7

Hypothesis: with 10 decisions per task and a planted intra-task correlation of 0.3 (Beta-binomial, mean agreement 0.90), the 95% pair-level bootstrap interval used by shadowtrack audit covers the planted agreement rate in at most 0.90 of 1000 replicates at 500 shadowed decisions, while the task-level cluster bootstrap covers at least 0.92.

Metric: `/coverage/pair_bootstrap_at_n500` in `results/2042-cluster-coverage.json`.

Expected: pair-level bootstrap coverage at n500 falls to at most 0.90 (nominal 0.95); cluster bootstrap coverage at n500 is at least 0.92. Wilson and coverage at 100 and 2000 decisions are reported alongside.

Falsifier: pair-level bootstrap coverage at 500 shadowed decisions above 0.90 in the planted-correlation run, or cluster bootstrap coverage below 0.92.

## 2026-12-06T07:26:13Z noise-share proposal:e3fe3bef8e752531cd9f306d55722125017b0ef3bff72d92a8dcc867f7cf01b2

Hypothesis: with 5000 items, per-run flip probability 0.05 and a true mode difference of 0.02, the mean noise share (old-vs-old repeat-run disagreement divided by old-vs-new disagreement) is about 0.85, so most of the observed diff is sampling noise; the share falls below 0.5 only once the true difference exceeds roughly 0.09.

Metric: `/noise_share/share` in `results/2061-noise-share.json`.

Expected: noise share at diff 0.02, flip 0.05 between 0.83 and 0.88 (200 replicates, seed 7). A sweep over true difference is reported alongside.

Falsifier: mean noise share outside [0.83, 0.88] at items 5000, flip 0.05, diff 0.02, seed 7, or a sweep crossing 0.5 at a true difference far from 0.09.

## 2026-12-06T15:52:13Z verdict-power proposal:764946998691655f8c11cceb95bb0768379311a1a2add90ab6584645cb951d5d

Hypothesis: with 1000 prompts per audit, per-endpoint self-agreement 0.86, zero true behaviour change (pair agreement equals self-agreement), 200 seeded replicates and 200 bootstrap iterations, the pre-registered confound flag (self-agreement CI upper bound below the 0.9 floor) fires in at least 0.80 of replicates and the safe verdict in at most 0.02, so an unchanged endpoint is blocked by noise alone and the verdict is only interpretable via the baseline.

Metric: `/verdict_rate_by_cell/n1000_s0.86_d0.00/confound` in `results/2155-verdict-power.json`.

Expected: confound-flag rate at least 0.80 at n=1000, self-agreement 0.86, change 0.00; safe rate at most 0.02. Other cells (n 200 and 1000, self-agreement 0.86, 0.92, 0.98, change 0.00 and 0.05) are reported alongside.

Falsifier: confound-flag rate below 0.80 or safe rate above 0.02 in the n=1000, self-agreement 0.86, change 0.00 cell at seed 7.
