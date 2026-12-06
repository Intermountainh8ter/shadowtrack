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
