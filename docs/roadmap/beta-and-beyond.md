# Release and expansion work cards

## P1 private beta

**Dependency:** P1a–d evidence for the product actually being offered. A narrow local/queue product may be a good outcome, but needs its own signed release scope. Failing the pooling criteria does not qualify a distributed beta.

- **Release owner:** assemble signed artifact and dependency inventories, repeatable build and migration/rollback runbook; train the ops owner. Publish supported roles/platforms and explicit exclusions, not "works on any device." Track T16 and repeat the relevant cases after changes.
- **Operations:** rehearse pause, owner-local reclaim, scoped revocation, unresolved grants/usage, safe admission freeze, authorized read, uninstall and deletion reporting. No promise of erasure from unavailable peers. A full journal, missing key, unbounded policy or disputed evidence stops the affected path.
- **Recovery:** test a real isolated restore with an old writer fenced. Reconcile both journals, committed events, objects, pins, policy and keys. Show approved reader recovery or preserve UNKNOWN; never rewind authority to bypass an error. Proposed one-hour backup interval and two-hour recovery exercise are targets, not measured guarantees.
- **Measurement/review:** complete the applicable [40-case matrix](../plan/v2.1/evidence/Acceptance.md), independent review, physical trial decision and a separate 24 h soak. Name accountable product, release, on-call, privacy and recovery people in a protected record. Verify actual owner controls and operating cost.
- **Privacy before personal data:** V19 applies even to identifying metadata while payloads are synthetic. Bind purpose, parties, permitted data, destinations, retention, risk review, withdrawal and sign-off to the deployment; unapproved scope receives no transfer. The [privacy checklist](../plan/v2.1/Pilot-Controls.md) is not legal clearance.

## P2: advance one track at a time

**Entry:** repeated P1 value **and** an observed availability, storage, coordination, capacity or client bottleneck that the proposed track addresses. Keep working P1 if this need is absent. The [architecture §7](../plan/v2.1/Architecture.md) is the controlling contract.

| Independent track | What to build | Gate that prevents a misleading claim |
|---|---|---|
| Authority | Existing, vetted Raft library; one group per job; three or five stable voters in separate failure domains, requiring two or three respectively. Durable current-majority decisions, safe membership change, committed-state read barrier and authenticated acknowledgements. | T10: cut one then two of three voters during writes, membership change and restore. Minority cannot grant/renew/charge/publish; reconcile committed histories after healing. No claim of Byzantine safety. |
| Retained storage | First qualify retained copies. For a requested 6+3 class, encrypt first and place nine valid distinct pieces per stripe in approved independent domains; preserve manifests and recovery keys and bound repair traffic. | T11/V09: cut a domain during repair, including metadata/key loss. 9/9 healthy, 6–8 degraded, <6 unavailable **per stripe**. Reader must actually restore authorized plaintext. No silent durability downgrade. |
| Referrals and clients | Persist a client-selected home group before first submit. Referrals are for *new* jobs, never live migration. Qualify browser submission, gateways, mobile foreground compute, relays and storage-only devices individually. | V10: lost first reply does not create a second job at a new group. T19: test denial, suspend, close page, metering and the real target OS/device per role. No public traffic exit; unqualified devices submit only or decline. |
| Fairness and scale | Compare eligible tenants on held + running dominant resource share normalized by weight inside compatible pools. Bound memory/queues, preserve control traffic and include wait/deadline. Check physical CPU/GPU alternatives do not double-count. | T14 and preregistered 10,000 **simulated** peers/50,000 queued tasks; target 100 decisions/s, p95 service <500 ms at 70% observed sustainable rate. Report READY-to-grant including backlog, tail, memory and control delay: a 50,000 backlog at 100/s alone takes ~500 s. Not a production throughput guarantee. |

## P3 and P4: separate decisions

**P3 · AI pipelines.** Only for a demonstrated model-fit or performance problem. Compare whole-model replicas, quantization/offload and a single eligible host first. For a pipeline, qualify interconnect, all-or-none placement, bounded activation/KV state, prefix recovery, privacy of prompt/intermediate data and actual throughput. Measure time to first token, inter-token tails, end-to-end cost and quality. Distributed training needs a separate convergence study. Failure keeps the batch/replica product; this is not automatic work for P2.

**P4 · paid market.** Separate approval after repeat use and independent economics. Show credible metering, settlement and dispute process, operations/security, jurisdiction-specific review and costs against equivalent hosted compute. Report contributor energy, bandwidth and support, not just fees. No marketplace, charging, token economic assumptions or automatic spending in P1–P3.

[Back to roadmap](../../ROADMAP.md) · [Full implementation/rollback contract](../plan/v2.1/Implementation-Plan.md) · [Review corrections](../plan/v2.1/Revision-2.1.md).
