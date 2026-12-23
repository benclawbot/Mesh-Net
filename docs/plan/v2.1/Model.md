# Resource Mesh | Scenario model and audit notes

**2.1 · 22 December 2026. All times, prices, probabilities and energy estimates are conditional examples.** [Open the offline calculator](Resource-Mesh-Calculator-v2.1.html) · [Model code](model/mesh-model.js) · [Raw outputs](model/scenarios.json) · [Sources](Sources.md)

**Decision.** The calculator opens on LAB3, the three-worker trial. The comparable five-worker illustration is LAB5, also the base configuration for the scenario library. Neither changes owner permissions. See [profiles and store location](Pilot-Controls.md) and [trial conditions](Trial-Protocol.md). The starting user profile offers no workers until local consent.

## 1. Reconcile the supplied figures

| Original statement | Independent calculation | Interpretation |
|---|---|---|
| Local CPU 83 m 20 s | 100,000 / 20 = 5,000 s | Correct conditional runtime. |
| Five peers 5 m 24 s and 15.4× | 100,000 / (20 + 4 × 80) + 200 / 10 + 10 = 324.118 s. 5,000 / 324.118 = 15.43. | Correct for a warm comparison against one CPU. The fixed 10 s pools setup and verification. |
| Active use 76 and 47 Wh | 55 × 5,000 / 3,600 = 76.389. (555 × 294.118 + 15 × 324.118) / 3,600 = 46.694. | Correct within the depicted boundary. It omits explicit reference execution, idle and infrastructure power. |
| Possible future fee around CHF 0.09 | (0.03 + 4 × 0.20) × 294.118 / 3,600 + 0.20 × 0.10 = 0.08781. | Assumed compute-only billing time plus decimal GB. No actual tariff. |
| Cold transfer adds 160 s | 4 × 400 MB / 10 MB/s = 160 s. At 10 Mbps this becomes 1,280 s before the data itself. | Conditional on serialized copies across a single path. Cold CPU copies are excluded in both cases. |
| A 100-row job takes about 30 s remotely | That holds only if setup plus transfer stays fixed at 30 s. | With 2,000 bytes per row and a 2% check the revised comparison is 5.10 s on a checked local CPU and 10.414 s on the pool. Direct trusted execution takes 5.00 s if allowed. |
| One 32-GPU job in about 69 s | 100,000 / (32 × 80) + 30 = 69.063 s. | A conditional floor with 32 GPUs already available. Add 100 s for the revised audit. A device count alone cannot guarantee that mix. |
| 10,000 users yield about 461 jobs/h | 10,000 × .05 × (0.8 × 20 + 0.2 × 80) × .8 × 3,600 / 100,000 = 460.8. | A compute ceiling assuming demand and adequate aggregate paths. One verifier and one link impose tighter ceilings. |

The small examples in A §5 (47.525 s cold and 7.525 s warm) and I §5.6 (18.5 s versus about 51 s) also reconcile under their stated sequential assumptions. The local result still wins when its policy excludes all remote recipients.

## 2. Inputs and equations

The revised default retains W and K rates to isolate changes. It treats the full 10 s as remote setup and structural work, then adds a **separate** reference pass. This is a different assurance scenario. To reproduce the original illustration choose Original example, with no separate replay and 10 s of aggregate overhead. An actual pilot must time both phases separately and avoid double counting. Set the peer counts to eligible, consented devices and use measured rates under their actual caps. The model tests the remaining shared byte allowance and time margin. Enforce every other admission rule outside the calculator.

| Variable | Base assumption | Boundary |
|---|---|---|
| Rows N | 100,000 | Independent, equal work, ideal split in proportion to rate. No straggler, skew or integer rounding penalty. |
| CPU, GPU, reference rates | 20, 80, 20 rows/s | One always-warm local CPU or remote CPU peers plus whole-model GPU replicas. The trusted reference on the submitter can run once if authorized, or check a different execution. Freeze the acceptance policy across arms. |
| Client path | 80 Mbps = 10 MB/s | One effective serialized bottleneck. Shaped stress uses 10 Mbps = 1.25 MB/s, conditional on all modeled traffic crossing that path. The owner cap is per upload. It need not constrain every deployment. |
| Bytes per row | 2,000 total · decimal | 384 FP32 components use 1,536 bytes. Remaining 464 bytes allow for input, ID and framing in this scenario. Replace with traces. Extra store copies, reader hops and retransmits must be added where applicable. |
| Extra path and quota | 0 extra bytes per row, 32,768 MiB remaining | Store, verifier and reader share the submitter. Count input and return once each. Add actual new traffic on this bottleneck. One MiB is 1,048,576 bytes. |
| Cold copy | 400 MB or 90.4 MB | Each selected cold GPU needs one copy. Warm GPUs used first. The smaller case changes only path volume and leaves performance fixed for sensitivity. |
| Audit | 2% of N, rounded up, no replacement | Job-wide check after the root is frozen. Structure is checked across all rows. No extra audit transport assumed. |
| Work and energy | CPU 55 W, GPU 125 W, client 15 W and verifier 55 W | Incremental active use. Remote client runs for the whole elapsed time. Reference power is additional. Local client has no separate client charge. |
| Cost | CHF 0.25/kWh | Illustration inherited from W. No fixed tariff is assumed to apply to a real owner. |
| Future fee | CHF 0.03/CPU-h, 0.20/GPU-h, 0.10/GB | Hypothetical gross user fee. P1/P2 private usage fee is zero. Neither is total cost of ownership. |

For c selected CPU peers, g selected GPU peers, m cold GPU copies, M decimal MB per copy, B total bytes per row, E extra bytes per row on the shared bottleneck, L effective megabits/s, w fraction wasted of remote compute time, q queue seconds, a audit fraction and v reference rows/s, the model uses

~~~text
rate                  = c × cpu_rate + g × gpu_rate
work_s                = N / (rate × (1 − w))
path_MB               = N × (B + E) / 1,000,000 + m × M
wire_s                = 8 × path_MB / L
audit_s               = ceil(a × N) / v
remote_s              = q + setup_s + wire_s + work_s + audit_s
checked_local_s       = N / cpu_rate + audit_s
trusted_direct_s      = N / v                 (only if expressly allowed)
trusted_direct_Wh     = verifier_W × trusted_direct_s / 3,600
remote_Wh             = ((c × CPU_W + g × GPU_W) × work_s
                        + client_W × remote_s + verifier_W × audit_s) / 3,600
checked_local_Wh      = (CPU_W × N / cpu_rate + verifier_W × audit_s) / 3,600
active_electricity_CHF = Wh × CHF_per_kWh / 1,000
possible_fee_CHF      = work_s × (c × cpu_fee + g × gpu_fee) / 3,600
                        + path_MB × fee_per_GB / 1,000
~~~

### Route selection

1. Enumerate each nonempty CPU/GPU subset by counts. Include a checked local CPU, and a direct run on the trusted host only where policy accepts its output alone. The direct run incurs one computation and zero independent comparisons. The checked route represents a different candidate and reference. Never treat recomputing a result on its own implementation as independent assurance.
2. Filter out remote plans with path_MB × 1,000,000 above remainingMiB × 1,048,576. Real approvals and both endpoint quotas remain separate. A comparison against all available peers can show a cost even if that plan exceeds its quota. An infeasible plan cannot be selected.
3. With 100% replay the remote and checked local figures are qualification diagnostics. Use trusted direct for production only if explicitly permitted. Otherwise return HOLD. Requiring independent full replay and allowing substitution are mutually exclusive.
4. For lighter policies, order by elapsed time, active energy, traffic and worker count. Compare the fastest pool with the fastest eligible single, including permitted on-host plans. Switch to the pool only if strictly faster and at least 10% lower in time. Otherwise a single remote must clear the same saving against the quickest on-host alternative. Else remain on the submitter. The calculator allows a different margin for sensitivity. A 10% time reduction means a ratio of at least 1 / 0.9, distinct from the 1.50× trial criterion.
5. JSON outputs distinguish the unconstrained illustration using all available peers (pool), the raw eligible minimum (fastest), the best eligible single (single) and the recommendation after policy (best, possibly null). No mixed local-plus-remote compute is modeled. Simulate queue, wasted compute and extra byte costs separately. No payment occurs.

## 3. What changes the decision

| Case for 100,000 rows | Best single | All available peers | Recommended route | Ratio vs single |
|---|---:|---:|---|---:|
| Original warm · no explicit replay | 1,280 s | 324.1 s | 1 CPU + 4 GPU | 3.95× |
| Warm LAB5 · 2% check | 1,380 s | 424.1 s | 1 CPU + 4 GPU | 3.25× |
| Warm · 2 CPU + 1 GPU available | 1,380 s | 963.3 s | 2 CPU + 1 GPU | 1.43× |
| Warm LAB3 · 1 CPU + 2 GPU | 1,380 s | 685.6 s | 1 CPU + 2 GPU | 2.01× |
| Four cold 400 MB copies · 80 Mbps | 1,420 s | 584.1 s | 1 CPU + 4 GPU | 2.43× |
| Four cold 400 MB copies · 10 Mbps | 1,840 s | 1,844.1 s | 1 CPU + 2 GPU in 1,465.6 s | 1.26× |
| Four cold 90.4 MB graphs · 10 Mbps | 1,592.3 s | 853.4 s | 1 CPU + 4 GPU | 1.87× |
| Warm · full replay diagnostic, trusted allowed | 5,000 s | 5,324.1 s | Trusted direct in 5,000 s | 1.00× |
| Warm · mandatory independent full replay | 6,280 s checked | 5,324.1 s | Hold production | Qualification only |

**Why the earlier ratio was misleading.** The 1.18× calculation divided a checked GPU time of 6,280 s by a checked pool time of 5,324.1 s. It left out the eligible 5,000 s reference execution. The 10,000 s checked local CPU did not enter that ratio. Even at 24 GPUs plus one CPU and 100 Gbps the pool takes 5,061.56 s with full replay. No amount of parallel candidate work eliminates the serial reference run in this model.

**Marginal test.** With a warm CPU, moving from two GPUs to three saves 170.94 s of compute. A third 400 MB transfer at 10 Mbps costs 320 s. The third GPU becomes attractive above roughly 18.72 Mbps under the serial model. From three to four the threshold rises to 35.36 Mbps. At 90.4 MB the last threshold is about 7.99 Mbps. Parallel fan-out or a different source changes the decision.

**Warm local break-even.** Identical audits cancel in the comparison. A positive threshold exists only if the remote per-row saving exceeds the transfer time per row. At 80 Mbps the five-peer plan wins when N exceeds 10 / (1/20 − 1/340 − 0.0002), about 213.4 rows. At 214 rows with trusted direct excluded, the checked CPU takes 10.950 s and the five peers take 10.922 s. That saves 0.028 s or 0.25%. The default margin keeps the job local. With the trusted path permitted, that host finishes in 10.700 s. Fixed launch overhead per shard, tiny batches, CPU cache misses or a slower network raise it.

**Energy.** Trusted direct uses 76.39 Wh. With a 2% pass the checked local estimate is 77.92 Wh, one remote GPU 50.68 Wh and the five-peer plan 48.64 Wh. The pool saves about CHF 0.00051 in active electricity against the single GPU at this tariff. At 40% wasted worker time the pool reaches 79.68 Wh. No claim covers hardware wear, idle energy, networking infrastructure, model loading, repair, depreciation, tax, support or reimbursed host electricity. Meter each component once. For full cost, sum actual resource expense across all attempts and common services and divide by delivered, accepted units. Show payer separately.

## 4. Readiness, capacity and evidence quality

One contributor per enrolled user, one mutually exclusive worker type. Conditional on no shared outage, ready probability p = 5%, GPU fraction h = 20% independent of readiness. Each contributor is a ready GPU with probability g = ph, a ready CPU with c = p(1−h), or unavailable. T(n,p,k) denotes the probability of at least k successes in n independent Bernoulli trials.

~~~text
E[ready]                = n × p
P(any five)             = T(n,p,5)
P(≥4 GPU and ≥1 CPU)    = T(n,g,4) − (1−c)^n × T(n,g/(1−c),4)
P(mix with outage)      = (1−outage_probability) × P(mix)
~~~

The subtracted term covers four or more GPUs and zero CPUs. Handle impossible cases separately. At n = 100 the probabilities are 56.40% and 1.80%. At 500 the latter is 73.64%. At 1,000 it is 98.99%, or 89.09% with an independent 10% common outage. These are instantaneous supply examples. A different resource mix, an alternative worker role or a different readiness probability by type changes them. Measure simultaneous readiness, admission and survival through delivery separately.

The separate fleet sensitivity always shows LAB5 mix readiness, even when the placement preset selects three peers. At saturation with warm models, no retries and enough pipeline overlap between jobs, the capacity ceiling equals the minimum of useful worker rows per hour divided by N, aggregate effective path bytes per hour divided by job bytes, and reference rows per hour divided by checked rows. Apply 80% efficiency to compute only. At 10,000 enrolments that gives 460.8, 180 and 36 jobs/h. At 10 Mbps the path limits output to 22.5 jobs/h. Control, storage, admission, queues, correlations and actual demand can lower achieved output. The shared link and single reference server are explicit scenarios. Multiple independent groups need separate ceilings.

For b incorrect rows fixed before sampling, s uniformly selected distinct rows and perfect reference detection, the chance of finding at least one incorrect row is 1 − C(N−b,s) / C(N,s). For s = 2,000 and N = 100,000, one bad row has a 2% chance of detection, ten give 18.29%, 100 give 86.75% and 150 give 95.18%. Do not interpret 2% as a general confidence level. The result changes for per-shard rounding, biased sampling, ambiguous tolerances or candidates adapted after the draw. A full pass still depends on the reference itself.

