# Mesh-Net roadmap

**Build next: close the P0 contract, then qualify the one-machine worker (P1a). Do not start a peer listener yet.** The app can plan a job, replay a simulated fleet, and execute a fixed, verifiable job on one Linux machine. It cannot enrol another computer, run an embedding model or claim a speedup on real hardware.

| What you need | Start here |
|---|---|
| The complete design as reviewed on 22 December 2026 | [v2.1 build packet](docs/plan/v2.1/README.md): [architecture](docs/plan/v2.1/Architecture.md), [implementation plan](docs/plan/v2.1/Implementation-Plan.md), [owner/key/privacy controls](docs/plan/v2.1/Pilot-Controls.md) |
| What works in this repo, not what is planned | [Working CLI](README.md#try-it), [implementation boundaries](docs/architecture.md), [reproducible evidence](docs/evidence.md) |
| Whether a slice may advance | [Live-gate ledger](docs/roadmap/gate-ledger.csv), [40 original test procedures](docs/plan/v2.1/evidence/Acceptance.md), [fillable evidence record](docs/roadmap/evidence-record.md) |
| Why these trade-offs; how to check the numbers | [19 revisions](docs/plan/v2.1/Revision-2.1.md), [21 earlier findings](docs/plan/v2.1/Challenge-Register.md), [model](docs/plan/v2.1/Model.md), [offline calculator](docs/plan/v2.1/Resource-Mesh-Calculator-v2.1.html), [trial protocol](docs/plan/v2.1/Trial-Protocol.md) |

## Next three work items

1. **P0-01 / P0-02:** Name the recurring workload, permitted readers and meaningful delivery target. Record two representative batch sizes/frequencies if available, the eligible Linux inventory, and a reference-model bill of materials. “No eligible GPU” is a valid outcome. Keep private device or identity details outside this repo.
2. **P0-04 / P0-05:** Freeze the bounded record and replay corpus. Rehearse restoring the authority, worker, encrypted objects and keys independently. Use the local CLI as a fixture, not proof of host-wide limits. See the [P0 work card](docs/roadmap/p0-discovery.md) and [P1a proof list](docs/roadmap/p1a-local.md).
3. **P0-09:** Compare local, single-host, fixed split and adaptive options against the agreed workload and risk. Record a decision and the missing evidence. Stop at the simplest useful design. Only a scoped go decision opens P1a qualification; only its sign-off opens a two-host lab.

## Roadmap by deliverable

| Slice / status | Dependency | Deliverable that earns the next decision |
|---|---|---|
| [P0: discovery and completion](docs/roadmap/p0-discovery.md) · **partial** | Approved use case; permission before measurements | Frozen contract and inventory, observed baselines when authorized, held-out stress comparisons, and a local/single/static/pool/hold decision. |
| [P1a: one worker](docs/roadmap/p1a-local.md) · **prototype, not qualified** | P0 contract | Signed synthetic fixture, enforced limits, actual stop, durable journals, isolated restore and independent reader on approved Linux x86-64. |
| [P1b: two authenticated hosts](docs/roadmap/p1b-two-host.md) · **blocked on P1a** | Qualified P1a and owner-approved private LAN | Manual membership, revocation, capped resumable transfer, scoped keys, durable result under partition and independent read. |
| [P1c: three-device qualification](docs/roadmap/p1c-three-device.md) · **blocked on P1b and model** | Licensed complete model and provider candidates | A physical submitter/reader, CPU worker and GPU worker. Verify actual placement, exact/embedding results, reclaim and recovery; list excluded roles. |
| [P1d: value/recovery trials](docs/roadmap/p1d-value-trial.md) · **not started** | Qualified performance fleet and preregistration | Match single, static and candidate under identical assurance; retain failed/late runs. LAB3 needs **three compute workers plus a dedicated submitter**. |
| [P1 private beta](docs/roadmap/beta-and-beyond.md#p1-private-beta) · **not started** | Applicable P1a–d gates | Signed packages, training, recovery, rollback, 24-hour soak and support owner. A narrower release needs its own explicit scope. |
| [P2: resilience, storage, scale and clients](docs/roadmap/beta-and-beyond.md#p2-advance-one-track-at-a-time) · **deferred** | Repeated P1 value and an observed bottleneck | Independent gates for replicated authority, storage resilience, fairness/scale, referral and device roles. |
| [P3 / P4: model pipelines and markets](docs/roadmap/beta-and-beyond.md#p3-and-p4-separate-decisions) · **research only** | New use case and explicit review | Benchmark AI partitioning against whole-model alternatives; evaluate a market only with separate approval. |

These are gates, not dates. The reviewed estimate is **10 discovery days + 5–10 P0 completion days + 38–72 P1 engineer-days = 53–92 engineer-days** under its one-engineer/one-provider assumptions. Hardware, procurement, external review queues and rework are excluded. The 22.93 modeled machine-hours for the primary LAB3 timed arms is not a staffing estimate.

## How to change status

1. Use the [v2.1 requirements](docs/plan/v2.1/Implementation-Plan.md) for behavior; the cards specify build order. Version a disputed requirement rather than lowering it silently.
2. For each applicable [acceptance case](docs/plan/v2.1/evidence/Acceptance.md), record the exact build, profile, stimulus, observed result, limitations and reviewer. Keep private identities, addresses, keys and raw logs out of GitHub.
3. Update the [ledger](docs/roadmap/gate-ledger.csv) only for the tested scope. A synthetic pass is not a live PASS. A genuinely disabled capability can be EXCLUDED; a missing prerequisite is BLOCKED. A hard breach stops admission and key release on its affected scope.
4. Link redacted evidence in [current implementation status](docs/evidence.md). Reopen affected cases after changes to providers, schema, security, leases or dependencies. A failed gate can mean keeping a simpler route.
