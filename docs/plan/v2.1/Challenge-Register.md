# Challenge register | What changed and why

**Revision 2.1.** Keys A, I, D, W and K refer to the five inputs identified in [Sources](Sources.md). Each row distinguishes a conflict or assumption from its operational consequence. A revised rule resolves ambiguity on paper. Its evidence gate remains open until exercised. See [acceptance procedures](evidence/Acceptance.md).

See [the follow-up review](Revision-2.1.md) for 19 additional findings and refinements. The register below preserves the original review. The 2.1 specifications control current scope.

## Keep

Keep owner opt-in and local admission, scoped immutable artifacts, pure workload adapters, independent replay where required, one home group per job, no live authority migration, whole-model replication before layer splitting, private metering and the prohibition on open network exits. The original examples largely reconcile. The major risks are inconsistent scope, an unqualified comparator, hidden bottlenecks and ambiguous behavior during failure.

## Block live testing or release until resolved

| ID · origin | Challenge and concrete failure | Revised decision | Evidence |
|---|---|---|---|
| R01 · A §4, I §2.2/4, D | The disconnected worker can stage bytes but cannot durably enter verification by itself. A lost receipt can be mistaken for timely acceptance. | Distinguish provisional upload from durable STAGED. No late authority backdating. Allow post-lease verification only for a timely durable stage. | T03, T05 |
| R02 · I T06 and §4.3 | “No post-cancel new work” cannot mean immediate physical cessation after a grant was delivered into a partition. | Fence new rights at the authority. Show cancellation recorded, residual lease and actual worker stop separately. | T06, T12, V08 |
| R03 · I §3.2/4.3 | The advertisement example has no boot ID. An old high sequence can hide a fresh session or revive stale capacity. | Bind fresh handshake, boot UUID, sequence, policy version and TTL. All groups share one physical ledger. | T02, T03 |
| R04 · I §11/12 | The SDK uploads before job admission. A rejected job can already exhaust a transfer allowance. The upload ID also precedes the final content digest. | Add consent-bound intent, pre-transfer maximum and temporary upload ID. Charge actual failed transfers. Adopt exactly once. | V01, T15 |
| R05 · A §4, I §3.4/8 | A receipt can race garbage collection, expiry or key failure after the verifier reads. | Pin through downstream use and the reader window. Recheck version and authorization at publication. Report current health separately. | V04, T09, T11 |
| R06 · I §4/9/10 | A 120 s timer may fit a leaf check but a full 100,000-row reference at 20 rows/s needs 5,000 s. | Structural seal per leaf, frozen ordered root, separate reserved job-wide challenge and time allowance. No re-draw on dispute. | V05, T07, T20 |
| R07 · A §3, I T11 | Restoring an old coordinator snapshot can remove knowledge of a published result. Expiring leases alone cannot recover that fact. | Isolate old writer, change incarnation, reconcile external evidence and freeze ambiguous jobs. Qualify SQLite build and restore media. | T11, T18, V03 |
| R08 · I §3.3/6.1 | A retry may overlap a new child range. A shared key can disclose rows outside a legitimate split. | Atomic retire-and-replace for untouched ranges. Sealed coverage over canonical IDs. Isolated encrypted inputs. | T04, T07, V02 |
| R09 · A §2, I §14 | P2 “ownership transfer” conflicts with the earlier ban on moving live jobs. A lost admission reply can lead to two groups accepting. | Persist home group before submission. Refer new jobs only. No cross-group failover on an ambiguous outcome. | T10, V10 |
| R10 · A §6, I §8.2 | Selecting weaker protection when domains are missing can exceed the owner's permitted risk. | Require pre-approved class. Admit a lower class only by explicit policy. Check live pieces on each stripe and rehearse key recovery. | T11, V09 |
| R11 · A §7, I §7/9 | Provider label may mask CPU execution. A guest memory limit misses host allocations. | Record actual operators, enforce whole-process controls, isolate providers and refuse unsupported stop windows. | T08, T12, T19 |
| R12 · I §4.3 | One ping offset cannot establish bounded clocks across suspend, restart or leader changes. | Use conservative stop bounds, non-extending grant revisions, explicit authority time fences and denial of unsupported hard timing. | T05, V08 |

## Resolve before claiming value or scale

| ID · origin | Challenge | Revised decision | Evidence |
|---|---|---|---|
| R13 · W, I §13.3 | 15.4× blends faster hardware and parallelism. First single GPU already does most of the work. | Preserve the arithmetic. Add equal-quality single and static controls and isolate scheduler value. | V06 |
| R14 · I §1.2/13.3 | Three physical devices may mean only two workers. At 20/20/80 rows/s raw gain cannot exceed 1.5× over 80 with perfect scaling. | Separate recovery demonstration from a qualified performance fleet. Record real headroom and blocked configurations. | T13, V06 |
| R15 · W, K §1–2 | A five-slot availability curve can be misread as probability of the illustrated mix. | Plot the exact joint event beside generic availability and common outages. Require measured survival separately. | T14, V06, V07 |
| R16 · K §3–4 | Flooring expected slots to manufacture an actual roster creates step artifacts. A compute-only fleet line hides link and reference limits. | Condition timing on a stated roster and compare marginal workers. Use stage-specific ceilings. | T14, T17 |
| R17 · I §7.1, W | 10 Mbps per host and 10 MB/s in the example serve different roles. A capped shared transmitter can invert the decision. | Compare 10 and 80 Mbps explicitly, include cold copies and vary bundle size. Measure each real path. | T09, T17 |
| R18 · I §3.3/6.2 | At 80 rows/s a 512-row shard lasts 6.4 s, well below the illustrative 30 s target. | Distinguish GPU microbatch from scheduler shard. Calibrate by token bucket, memory, owner and overhead. | T14, T17 |
| R19 · W, K §5–6 | Tiny jobs reuse fixed transfer time. A private fee of zero can be confused with zero owner cost. | Scale bytes by rows, identify the payer and report absolute Wh, electricity and a separate optional tariff. | T15, V06 |
| R20 · I §13–15 | Five runs cannot substantiate a tail claim. A selection among favorable metrics can hide regression. | Separate smoke runs, prespecified matched trials and independent loss events. Hold underpowered or incomplete claims. | V06, V07 |
| R21 · I §14/16 | The original timeline combines platform ports, model qualification and network reliability before bottlenecks are known. | Timebox feasibility, qualify one native platform first and keep later role gates independent. | T16, T19, P0-09 |

## Remaining decisions

The product owner must approve the intended use case, acceptable exposure, value threshold and retention in an actual deployment. The runtime lead must pin ancillary model files, a tested provider and real cap enforcement. The lab operator must establish the hardware roster, shared paths and power measurement boundary. The reviewer must confirm independence and release evidence. Those are prerequisites for a future deployment, not assumptions that the package has satisfied.
