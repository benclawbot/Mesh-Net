# Trial protocol | Resource Mesh 2.1

The goal is to decide separately whether the service delivers on time, pooling is worth its cost, the adaptive planner adds value, a worker can recover and a provider is safe to use. All targets below are **proposed pilot criteria**. No pilot observations were made.

## 1. Freeze the decision before collecting results

- Choose the eligible fleet with [Pilot controls §1](Pilot-Controls.md). LAB3 is the proposed primary. Confirm actual Linux worker machines, owner opt-in, candidate bundle, driver, digest, processor allocation, link, reference CPU, submitter location and thermal headroom. Use synthetic data. Keep the review of device and operator metadata current.
- Set one identifiable primary cell per experiment. Fix host inventory, version, provider rules, data generator and ordered inputs, cache resets, consent, confidence level and timing objective in a signed preregistration. Keep an immutable list of all expected sessions, blocks and arm order. A missing entire block may escape a CSV-only check.
- Primary uses 100,000 short rows, warm models, an 80 Mbps effective shared link, a separate 2% numerical comparison, and a 2,000 s objective. The same checked policy applies across timing arms. A trusted-direct arm is admissible only if the contract accepts it. Benchmark the lowest-time eligible single, including direct where allowed. If fresh measurements reveal a better single, report the miss and rerun the comparison.
- This 2,000 s value is a **delivery target** for measurement. Use a distinct authorized hard timeout, trial resource ceiling and lease limit. The target permits observing late baselines to completion. A true hard deadline cannot be overrun to harvest a ratio. Record timeout and right-censor the timing evidence instead.
- For each cell set `expected_rows`, `deadline_s` and immutable version identifiers in advance. Freeze the expected row count per cell. Deliberately different job sizes or deadlines need separate comparison cells. Do not combine their ratios. Allow a benchmark mode for an approved forced baseline even if the production planner would have chosen a different plan. All hard limits still apply.

## 2. Arms and duration

Use `single` for the fastest independently calibrated eligible one-machine route, `static` for the pre-tuned fixed split and `candidate` for the planner, including the 10% switching margin. Control local speed using a short calibration, one optional full-size local reference and small-job comparisons. The `local` arm is optional in primary blocks. Retain all outcomes if included. It is never a free pass for a hard safety violation. The full reference replay is for qualification only.

| Scenario | Local · s | Single · s | Static · s | Candidate · s | 30 blocks with local | 30 blocks without local |
|---|---:|---:|---:|---:|---:|---:|
| LAB3 · 1 CPU and 2 GPUs | 5,100 | 1,380 | 685.56 | 685.56 | 65.43 h | **22.93 h** |
| LAB5 · 1 CPU and 4 GPUs | 5,100 | 1,380 | 424.12 | 424.12 | 61.07 h | **18.57 h** |

These are serialized model times assuming a static split as fast as the adaptive candidate. The 61-hour observation fits LAB5. Every full matched local arm adds 42.50 h over 30 blocks. One full local calibration adds 1.42 h, separately. The illustration predicts **no adaptive improvement over a competent static split** in a stable warm cell. Require actual stress evidence for the extra planner.

The 90 remote passes each move 200 MB. That gives 18,000 MB or 16.76 GiB through the submitter. If the same device accounts for all bytes and has only 2 GiB per rolling 24 h, at least nine full allowance windows are needed. Other background traffic can extend the schedule. The LAB ceiling of 32 GiB leaves 15.24 GiB for other use per rolling window under those assumptions. Enforce limits at the submitter and each peer separately. The optional primer, overhead, cold model copies, retransmissions, qualification, recovery and additional test cells require their own reservations. A transfer cap cannot be bypassed by resetting the experiment.

**Budget the clean panel separately.** With a warm single remote GPU, the 100-row full-check illustration takes 10 + 0.02 + 100 / 80 + 100 / 20 = 16.27 s. A 300-job panel at this size adds 1.36 serialized hours and 60 MB per GPU configuration before negative controls, restarts or a full-size replay. Independent data, actual lengths and thermal spacing can change that cost. Do not substitute these small panels for full-size stress testing.

**Scheduling advice.** Run five small smoke blocks to validate instrumentation. The time table excludes those, failure drills, approval, warm-up, thermal reset, independent session spacing, operator time and the separate 24 h soak. Do not convert serialized machine hours into an elapsed duration or staff commitment.

## 3. Measurement and scoring

1. Use at least 30 independent matched sessions for the primary. Randomize arm order within each block, carry out equivalent warm-up and cache controls, and store the seed. An independent session is the experimental sampling unit. Several correlated blocks on the same unresolved thermal or environmental state share one session. Multiple blocks in one session do not increase the independent sample count.
2. Measure from user start before upload until an independent authorized reader can open a complete, accepted root. Report full fetch and cleanup separately. Keep every attempted job, including rejections, timeouts and disputes. Log transfer, work, audit, actual provider, energy scope, hard breaches and retry reasons. An accepted row count records coverage, not the number replayed.
3. For each comparison use the median of paired block ratios within each session, then the median across independent sessions. Resample these session summaries with replacement 10,000 times using seed 20261222. Report the 250th and 9,750th ordered estimates as a two-sided 95% percentile interval. A session has one vote regardless of repetitions.
4. **Delivery.** Candidate status must be ok, with complete coverage and finish by the fixed objective in every required primary block. An outcome at the target is on time. Failure, unresolved dispute, rejection or timeout by the candidate holds delivery. A safety breach in any arm blocks the entire submission. Validate all expected rows and the run manifest separately.
5. **Comparison.** A late completed baseline contributes its actual elapsed time. Never replace a failed baseline with its timeout, zero or a guessed value. Report completed pair diagnostics, missing pairs and failure rates. Without complete required comparator timings, label the ratio claim inconclusive. Candidate delivery can pass independently. An absent required arm is an incomplete log. Inspect unconditional on-time rows per elapsed trial second and reason codes alongside the timed pairs.
6. **Pool value.** The lower 95% endpoint for single time divided by pooled candidate time must reach 1.50. Also report single time divided by static time. This is the static speedup over single. If static passes its own 1.50 threshold and delivery criteria, retain it as an option even when the adaptive candidate loses. Confirm via logs that pooling was actually selected for a pooling claim. Never claim the calculator proved the threshold.
7. **Adaptive value.** Require the physical lower endpoint for static time divided by candidate time to reach 0.95. Require a separate 10% median paired gain in accepted on-time throughput on prespecified stress traces and at most 5% stable regression. A physical time screen alone cannot authorize the adaptive scheduler.
8. **Other sizes.** Use comparison cells for 100 and 10,000 rows, the 214-row boundary, long input, cold models, slower paths and full audit. Compare placements, observed regret and coverage. The scorer reports ratios for matched arms at each target size and does not promote the primary from comparison data. For the 214-row case disable trusted substitution to isolate the switching margin.
9. **Recovery.** Use 100 or more independent interruptions with an eligible spare and sufficient reserve. Time actual interruption until confirmed restart of the affected range. Report delivery time separately. Count a non-recovery as an infinite delay for this statistic. Require nearest-rank p95 below 90 s and the exact one-sided 95% lower bound for probability of restart under 90 s at least 95%. At n = 100 one miss passes and two miss the confidence criterion.
10. **Provider qualification.** Use separate clean cells per execution tuple. Record independent known-good jobs and the independent adjudication workflow in [Pilot controls §3](Pilot-Controls.md). A clean qualification time estimate is separate from the 30 matched primary blocks. No release on unresolved disputes.

## 4. Running the scorer

Copy [Trial-Template.csv](evidence/Trial-Template.csv) for new observations. See [Acceptance](evidence/Acceptance.md) for column definitions. Run `python3 evidence/score-trial.py observations.csv`. Empty or malformed input stops with HOLD. The resulting JSON shows all cells. Read the delivery flag separately from comparator availability and the pooled time screen.

The scorer assumes correctly reported status and arm identity. It cannot prove physical independence, verify a manifest, authenticate participants, reconstruct an omitted session or establish legal approval. Inspect the original records and trace coverage before making a release decision.

