# Reproducible evidence and open gates

This page records prototype evidence only. The [live acceptance ledger](roadmap/gate-ledger.csv) and [slice roadmap](../ROADMAP.md) track what must happen before a physical pilot or release.

**December 2026 • first local milestone.** Tests run on one managed Linux x86-64 machine with Rust 1.100.1 and bundled SQLite 3.55.0. No physical LAN, separate owners, GPU execution, market price or public service was tested.

| Check | Evidence |
|---|---|
| Source agreement | The separately supplied calculator matched the v2.1 archive HTML byte-for-byte. Both PDF variants produced identical page text. All archive manifest entries verified. This checks transport integrity, not authorship. |
| Analytic placement | `tools/compare_reference.py` checks all 20 supplied scenario selections and candidate sets, quotas and byte counts, and 2,320 numerical fields. |
| Matched replay | Same canonical input hash across all policies. Stable LAB3 reconciles with the independent analytic model; a concurrent-flow case slows on the shared link; interrupted work adds bytes and worker-seconds. |
| Actual fixture | One supervised child emits 10,003 ordered records. Reader process separately decrypts 80,024 bytes and compares each pair, sum and exact pinned digest. Repeated ID has one publication event. |
| Safety observations | Owner pause, missing consent, missing owner key, object substitution, missing retained object, bounded and ambiguous control input, and cancel after stage are tested. A lost published object's status remains published but unreadable. |
| Simulated process crash | Opt-in `fault-injection` test build exits after grant, claim, object sync, durable stage, and publish. Recovering before a durable stage yields UNKNOWN; timely intact stage resumes verification only. No second result is accepted. These are process cuts, not power-loss/media tests. |

## What the first paired replay actually found

All 14 ordinary tests passed; the test-only fault build passed the same suite plus three failure/recovery cases (17 total). The comparison with the reviewed saved scenarios passed. The following are *modeled on-time rows/second*, not measured hardware speed or a confidence interval. Each cell is the median of 30 sessions with 4 arrivals, on shared trace inputs. Each policy sees the same trace within a session; no future outage or arrival is used by the adaptive decision.

| Synthetic cohort | Local | Best available single | Fixed split | Adaptive |
|---|---:|---:|---:|---:|
| Seeds 100–129, warm/stable | 1.735 | 77.547 | 156.538 | 157.679 |
| Seeds 100–129, one cold GPU + withdrawal | 1.735 | 25.753 | **121.308** | 99.918 |
| Held-out seeds 1000–1029, warm/stable | 0.018 | 74.965 | **152.542** | **152.542** |
| Held-out seeds 1000–1029, one cold GPU + withdrawal | 0.018 | 0.040 | **125.334** | 121.770 |

The first implementation immediately fell back to the local CPU while every peer was busy, which could block the reference verifier. A bounded, queue-aware wait now compares finishing immediately against waiting for occupied peers; a two-job regression pins that behavior. The fixed split still does better under these modeled withdrawals. Fixed split stays a real baseline, not an opponent guaranteed to lose. Rerun `tools/replay_cohort.py` using the two seed ranges above to retain every raw fail/late outcome and the associated executable digest.

## Gate status

- **P0 partially implemented:** four matched policies, replayable traces and corrected planning criteria exist. Physical inventory, signed permission profiles, baseline GPU/operator measurements, model license and bundle review, paired stress calibration and product-owner choice remain open. Do not equate green arithmetic with a completed ten-day sprint.
- **P1a started, not qualified:** real local fixed worker, limits, two journals, encrypted object, owner stop and independent read. Outstanding: signed build/fixture, device-wide enforced caps, real suspend and process census under contention, isolated backup and recovery, hardware/power interruptions, uninstall evidence and independent review. Never present this as an arbitrary-code sandbox.
- **P1b blocked:** no authenticated two-host transport, boot-bound key releases, role-separated custody, cold encrypted transfer, rolling quota ledger or physical recovery drill.
- **P1c/P1d blocked:** no CPU/GPU ONNX provider qualification or real LAB3 value trial. The actual trial requires a dedicated submitter, three approved compute workers, ≥30 independent sessions, preserved failed/late outcomes and a separate recovery experiment. Local fallback, single host or fixed split are legitimate results. A physical speedup cannot be inferred from synthetic replay.
- **P2+ not started:** no replicated job group, erasure-coded storage, cross-group referral, model pipeline or paid marketplace.

No full P1 acceptance case is signed off. Continue with synthetic data until the people responsible for privacy, eligible hardware, recipient keys and recurring workload authorize a narrower physical trial.
