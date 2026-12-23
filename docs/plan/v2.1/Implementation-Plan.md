# Resource Mesh | Implementation and decision plan

**Revision 2.1 · 22 December 2026 · Proposed private pilot**  
Replaces the 2.0 build sequence. [Pilot controls](Pilot-Controls.md) defines deployment, authorized paths, key release, qualification and privacy requirements. [Architecture](Architecture.md) defines behavior. [Acceptance tests](evidence/Acceptance.md) define evidence. [Model](Model.md) gives illustrative numbers. No live agent or physical qualification is included.

## 1. The decision to make first

A user with recurring text batches may already meet their goal by sending a job to a single approved GPU. Before building a large scheduler, determine whether **more than one worker improves time to an equivalent, readable result** enough to justify upkeep. Include the cost of onboarding, time spent fixing interrupted runs and the contributor's energy. The technical control is a static split across the same available hosts. Otherwise any speed gain from borrowing faster hardware could be mistaken for a scheduling improvement.

**Proposed first commitment.** Timebox ten engineering days for one experienced systems engineer with access to a product owner, security reviewer and lab operator at decision points. This is a planning assumption. Use synthetic fixtures while waiting for hardware. Screen metadata and complete the privacy gate in Pilot controls §4 before any real personal data. Linux x86-64 is the chosen native target. Windows supervision is a distinct future port. Report the delay to real measurements separately. Do not forecast P2 from this timebox. No procurement, exposure of private data or public launch is part of this proposal.

### Decisions at day ten

| Evidence | Decision | Work funded next |
|---|---|---|
| No repeated approved workload, or no permitted remote reader | Keep the local tool and collect a new use case | No remote engine |
| One host meets the user's time budget and the best plausible split cannot improve it materially | Deliver the single-host path and remeasure if volume changes | No adaptive scheduling |
| A static split meets the target and adaptation has no measurable incremental benefit | Keep the static planner and the same fault controls | No learning, speculation or federation |
| Sufficient repeat demand, feasible headroom and agreed risk controls | Build the private recovery pilot | P1a, then P1b, subject to their gates |
| Missing qualified hardware, model rights or enforceable limits | Mark the affected path BLOCKED | Continue independent contract and fixture tasks only |

A qualifying use case has an identified owner, permitted data class, observed recurrence, acceptable time and failure cost, and at least one allowed comparator. Ask for at least two representative historical batch sizes and frequencies where available. Model monthly minutes saved as the sum of per-class run count times paired median minutes saved less hands-on support minutes. Do not convert machine time into labor savings automatically.

## 2. Ten-day discovery and feasibility sprint

Role names designate responsibilities. The same person may cover several, except where independent verification or review is required.

| Days | Work item and lead | Inputs and deliverable | Acceptance or next decision |
|---|---|---|---|
| 1 | P0-01 · Product | Record use case, time goal, recurrence, exclusions, reader list, retention and cap units. Inventory physical PCs and actual network paths. | Named baseline and meaningful threshold fixed before comparisons. No permission means synthetic data only. |
| 2 | P0-02 · Runtime | Freeze model candidate, license inventory, tokenizer, graph, pooling, calibration set and expected vectors. Generate integer oracle. | Runtime bytes matched to inventory, or AI track blocked. Fixture proceeds independently. |
| 3 | P0-03 · Measurement | On approved hardware run local CPU and one GPU provider probe. Measure batch sizes, cold load, fallback, reference speed, output bytes and usable shared goodput. | Raw logs identify hardware and permissions. Unavailable devices stay unqualified. |
| 4 | P0-04 · Protocol | Define typed records, units, request replay, expiry, approval and pre-upload holds. Write state transition fixtures. | Decoder rejects ambiguous messages. Durable transaction tests specified before network code. |
| 5 | P0-05 · Systems | Test durable writes, online backup, local supervisor, pause and reaping. Identify actual OS limits and capabilities. | Stop or restrict a runner that cannot meet owner controls. |
| 6–7 | P0-06 · Planner | Build a minimal trace replay for local, best single, static split and bounded subsets. Model one shared link, reference queue, loss and cold cache. | Same trace for every arm. Published analytic cases reconcile in the ideal limit. No fabricated samples. |
| 8 | P0-07 · QA | Replay failed starts, late outputs, delayed cancel, lost storage access, verifier failures and maximum-byte boundaries. | Reproducible failing seeds captured. No unresolved safety violation permits a live trial. |
| 9 | P0-08 · Security and operations | Review membership, key release, logging, update provenance, restore, local stop and outstanding rights. | Signed list of allowed configurations and open blockers. Independent review before use with private data. |
| 10 | P0-09 · Product and engineering | Compare useful time and cost, establish revised effort range and record the chosen path. | A written local, single, static, pooled or hold decision. Incomplete items remain open. |

The included calculator and state explorer are design checks. They do not complete P0-02 through P0-08. A ten-day review can legitimately finish with insufficient evidence.

## 3. Delivery stages and dependencies

| Stage | Depends on | Deliverable and exit | If the gate fails |
|---|---|---|---|
| P0 completion | Sprint review | Allow 5–10 more engineer-days for the protocol corpus, small-fleet traces, key design review and compatibility checks in §7. Confirm minimal versions, owner limits, risk review and private topology. Keep simplest passing scheduler. | Repeat only affected tests. No unsupported device claims. |
| P1a · Local | P0 contract | One supervised Linux x86-64 agent, signed fixture, owner controls, event journal, encrypted local artifacts and offline CLI. Demonstrate a crash at each write boundary and restore. | Disable remote admission. Resolve journal, scope or reclaim failure first. |
| P1b · Two hosts | P1a | Authenticated manual LAN enrollment, scoped key delivery, cold model transfer, worker-encrypted output, interrupted transfer and fresh attempt on worker loss. Pass V11–V17 for the enabled paths before admitting real input. Independent result read. Cancel during a partition. | Stay local or limit to one qualified host. Never broaden access as a fallback. |
| P1c · Three devices | P1b plus model gate | Qualified CPU, qualified GPU and authorized submitter/reader on three physical devices. Demonstrate exact fixture, embeddings, consent, stop, recovery, download and uninstall. | Report roles individually. A submitter without compute cannot count as a third worker. |
| P1d · Value trial | P1c and qualified performance fleet | Three actual compute workers with enough measured headroom, reserved verifier and reader. Use LAB3 for single, static and candidate runs under §8. Keep local as calibration and tiny-job control. | Offer only the simpler path that passes. Withhold pooled acceleration claims. |
| P1 private beta | P1a–d evidence for the chosen scope | Signed packages, training notes, full applicable test matrix, restore drill, 24 h soak, support and rollback owner. | Retain as lab software. A narrower local/queue release needs its own explicit scope. |
| P2 | Repeat P1 value plus actual outage or coordination bottleneck | Separate quorum, storage, referral and additional platform qualification tracks. | Continue single authority. An unavailable track is never labeled resilient. |
| P3 / P4 | New use case and review | Independent research and market decisions in Architecture §7. | Keep disabled. |

**Planning envelope after P0.** As a provisional work breakdown, allow 8–15 engineer-days for P1a, 12–22 for P1b, 10–20 for P1c and 8–15 for measurement, drills and packaging. That is 38–72 engineer-days after P0 with one engineer and one Linux provider combination. It excludes platform ports, external review queues, lab procurement and rework. Add 10 days of discovery and 5–10 more days of P0 completion. Total proposed engineering effort through P1 is **53–92 days**. This is not elapsed lab time. Replace these assumptions with measured throughput after the sprint. Do not convert this range into a ship date.

## 4. Build contracts

### 4.1 Repository and build

Start with one Rust workspace. Separate protocol types and fixtures, authority, supervisor, authenticated transport, object storage, adapter registry, verifier, planner and CLI. Keep the simulator and the reference model independent. Add a web client after the CLI flow is stable. Lock toolchain and dependencies, generate a software bill of materials, sign packages with a controlled release key, record build hashes, scan for secrets and rehearse rollback including data migration. Use a distinct test identity and synthetic data. No open interpreter, shell, uploaded native library or serialized Python closure.

Pin a tested SQLite build with the WAL-reset fix [S2]. Assert local WAL and FULL synchronization, foreign keys and effective settings on each connection before admission. Use a single writer queue initially. Limit live readers and checkpoint duration. Fail closed on I/O errors, corruption, full disk or persistence uncertainty. Keep the coordinator and worker journals separate.

### 4.2 Durable schema and authority transactions

| Table family | Key or constraint | Transaction checks |
|---|---|---|
| membership, policy | (mesh, peer, role, revision), incarnation and revocation | Current role, policy and allowed operation at intent, grant, key release, renewal, stage and publish. |
| requests, jobs | Scoped unique request ID, scoped submission key and job UUID | Compare canonical request hash. Persist response, status, deadline and approved scope. |
| intents, uploads, artifacts | Temporary upload ID separate from final manifest digest | Reserve storage and byte ceiling before transfer. Check ordered chunks, owner, reader set, expiry, privacy and final root. |
| tasks, edges, attempts | Unique versioned range, dependency edge, attempt ID and one accepted leaf per active range | Validate current coverage, active generation and attempt membership. Persist task state, unblocked edge, counter and event together. |
| local holds, claims | Unique hold and claim per attempt within a worker-wide ledger | Account for a slot once across every mesh. Boot and policy must match. Reap old children before readmission. |
| pins, evidence, roots | Receipt version per object and store, unique frozen root and final result per job | Commit only with policy-specific evidence, retained bytes and approved read path. Store challenge once. |
| budgets, usage, settlements | Integer unit and hold, unique measurement and settlement keys | Keep unreconciled exposure reserved. Duplicate reports never consume a second unit. |
| recipient_keys, object_keys, key_permits, key_events | Separate purpose, current key version, boot, scope and signed receipt | Custodian holds owner-wrapped object keys. Only references and decisions enter the coordinator log. See Pilot controls §2. |
| provider_status, model_inventory | Stable physical and software tuple, qualification and incident epoch | Persist quarantine across reboots. Any changed tuple requires qualification. |
| events, outbox | Monotone group sequence and unique effect key | Atomically publish state and event. Deliver at least once, deduplicate effects. Resume by cursor or snapshot. |

**Atomicity boundary.** Do not hold a database transaction over a remote call. Use provisional reservations and retention receipts with expiries. Recheck versions inside a short local transaction and reconcile orphans on both sides. During an uncertain write, query by request key before retrying. Never infer a failed transaction from a lost response.

### 4.3 Proposed interface

All routes are design contracts. Authenticate all callers, limit local interfaces to the loopback device by default and require explicit authorization for LAN access. Browser sessions require origin checks and request forgery defenses. Separate owner controls from admin controls. Mutations carry a scoped idempotency key. Use bounded hints for planning and a separate stream for data.

| Method and path | Behavior |
|---|---|
| POST /v1/jobs:plan | Return local, single, feasible subsets, estimates and rejection reasons without job bytes or reservation. |
| POST /v1/intents | Bind consent, permitted destinations, ceilings, approved contingency and validity. Reserve pre-upload budget. Changed scope returns SCOPE_CHANGED. |
| POST /v1/uploads | Attach bounded temporary upload to an active intent. Return upload ID, scope, missing chunks, limits and expiry. |
| PUT /v1/uploads/{u}/chunks/{i} | Store a bounded authorized chunk. Same index and digest is idempotent. Different bytes conflict. |
| POST /v1/uploads/{u}/seal | Verify ordered coverage, authenticated content and retention. Return final immutable artifact ID. |
| POST /v1/jobs | Adopt intent and sealed inputs, validate graph and reserve remaining obligations. Return job ID, status and cursor. |
| GET /v1/jobs/{id} and /events | Return status, committed sequence, outstanding rights, progress and health. Accept an after-cursor. |
| POST /v1/jobs/{id}/cancel | Return recorded outcome, outstanding leases and unresolved usage. Never imply remote termination from acceptance alone. |
| GET /v1/results/{id} | Authorize delivery of an accepted root. Return scoped read path or explicit health error. No provisional data. |
| POST /v1/local/pause and /resume | Local owner only. Pause stops admission and starts reclaim. Resume requires fresh local consent and healthy state. |
| POST /v1/admin/invites and /revoke | Enroll or revoke membership. The admin cannot increase a worker's caps. |

Use the additional RegisterRecipient, RegisterObjectKey, RequestKey, RedeemKey, KeyReceipt and RevokeRecipient endpoints in [Pilot controls §2](Pilot-Controls.md). The custodian and authority remain separate authorization principals.

| Private worker messages | Signed fields and effect |
|---|---|
| Advertise / Withdraw | Worker and boot IDs, policy revision, increasing sequence, TTL, resource class, observed slots, provider tuple, bundle digests and caps. Hint only. Ignore expired, old-boot and quarantined offers. |
| Reserve / Grant / ClaimAck | Hold ID, job, task, attempt, worker, generation, boot, revision, bounded vector, deadlines, approval and budget IDs. Use the two journals in Architecture §4. |
| Progress | Attempt scope, monotone sequence, completed range or watermark, resource samples, checkpoint digest and health. No publication, key issue or lease extension. |
| Renew / Stop / Stopped | Revision, policy, remaining limits and expiry. Distinguish a stop command from confirmed release. |
| AttemptFailed | Attempt scope, typed cause, retry hint, used units, last valid checkpoint, stop status and incident ID. The authority classifies the retry. Duplicate failures settle once. |
| Stage / Validate / Usage / Reconcile | Immutable digest, envelope receipt, retention proof, challenge or evidence reference and durable usage key as applicable. Reject stale or cross-job claims. |

 Bound control messages to 64 KiB, a streamed manifest to 4 MiB, a data chunk to 4 MiB and initial DAG expansion to 10,000 leaves. Reject unexpected versions and nested expansion before allocation. Start with a global stream bound of 128, reserve control capacity and test bounded queues. Use explicit conflict, unavailable and throttled responses. Do not reveal another tenant's object existence. Treat retry advice as a delay, never as authority to submit fresh work.

### 4.4 Host qualification

These are the OWNER limits. The LAB3 trial and LAB5 illustration require distinct expiring local overrides in [Pilot controls §1](Pilot-Controls.md). Sharing starts off. Start evaluation with 25% CPU, at most the smaller of 1 GiB or 25% available memory, 5 GiB scratch/cache, 10 Mbps upload, 2 GiB application transfers per rolling 24 hours and GPU off. Show all assumptions. Tighten or reject on smaller devices. A measured 80 Mbps test requires a separately permitted path. The two rates differ by a factor of eight. Reserve rolling quota for every sender and receiver, including backups and retries. Meter any remote verifier separately.

Use an unprivileged runner, scoped scratch, no ambient filesystem, environment secrets, process launch or network, bounded host calls, Wasmtime fuel/epoch interruption and external process supervision [S7, S8]. On qualified Linux enforce CPU, memory and process controls, storage quota, output and log bounds and supervisor-triggered termination. Record observed overshoot and grace. An unenforceable hard policy disqualifies that capability. Separate the approved ONNX provider from WASM. Require the actual operator placement, peak memory, bounded response to stop and explicit CPU reservation for any allowed fallback [S9]. Never reset a shared display GPU to meet a target. Add Windows, macOS, mobile and NAS roles only after platform-specific proofs.

## 5. Fixture and model

**Exact fixture.** Generate unsigned integer IDs 0 through 10,002, map each i to (17i+3) modulo 65,521 using widened arithmetic and order the output by ID. Check each pair and the 64-bit unsigned sum against an independent serial reference. Use interval lengths 1, 127, 512 and a trailing partial leaf. Inject duplicate, missing, reversed, stale-parent and out-of-range records. Ensure one ordered root. The supplied fixture script generates the expected digest and sum.

**AI candidate for P0.** Use the repository revision and graph hash in [S11](Sources.md). This is a proposed qualification input. The graph was not downloaded or run here. Inventory exact tokenizer, normalization, vocabulary, pooling, runtime, execution provider, opset and model licenses before activation. Review the specific redistribution method. Verify downloaded bytes against the reviewed inventory. Use synthetic English records, reject invalid or empty input and reject overlength input by default. If truncation is tested, pin the rule including special tokens. Test boundaries around the model's 256 word-piece default. Derive a 384-element FP32 row with the pinned attention-mask mean pooling and normalization if the graph yields token-level output. Inspect output names and shapes first to avoid a second pooling pass.

Use batch sizes 1, 4, 8, 16 and 32 within measured memory limits. Separate a runtime batch from a scheduler shard. At 80 rows/s, 512 records last only 6.4 s. A 30 s shard needs roughly 2,400 rows and may comprise many small batches. Time preprocessing, compile, warm and cold load, transfer, inference, normalization, merge and audit. Never extrapolate a short-record rate to arbitrary token lengths.

Calibrate against a pinned independent FP32 reference on separate calibration and holdout sets. Freeze cosine and maximum component error limits before scoring. Require every row ID, shape, norm and finite check. Report provider-specific error distributions and a task-relevant retrieval check on known pairs. A value such as cosine 0.999 is a hypothesis until measured. Run full reference checks on the qualification corpus, including corrupted fixtures. A subsequent speed trial may use a 2% job-wide sample only if the policy allows it, applied identically to every arm. For full independent assurance, run a separate qualification cell. Hold an unsupported production request. Only a policy explicitly accepting trusted direct can use that route. A mismatch immediately excludes the implicated provider under Pilot controls §3.

## 6. Scheduling and load balancing

1. Take a bounded snapshot on arrival, release, failure or resource change. Coalesce heartbeat-only updates. Maintain queues per tenant and compatible capability pool. Use a 250 ms scheduling tick as a test default and bound initial candidates to eight diverse eligible hosts per class. Always include local and best observed single if admissible.
2. Apply policy, model, memory, path, deadline, owner, verifier, storage and maximum-cost filters before scoring. Never erase a failed hard constraint with a weighted score. Use one tenant for the pilot. Defer weighted dominant-share fairness to multi-tenant qualification. Apply aging within feasible classes. Log queue wait, oldest eligible task and reason for starvation.
3. Choose the local or single plan when its finish falls within the uncertainty margin of the best split. Require at least 10% less elapsed time for a split versus the fastest eligible single, or for one remote host versus the fastest allowed local route. See Model §2 for the ordered rule. For larger pools, add a worker only if its marginal service gain beats extra transfer, contention, tail and verification costs. Use exhaustive subset enumeration only for the small laboratory fleet. Keep the best static split in the candidate set.
4. Index stable IDs and assign half-open ranges in proportion to calibrated work by length bucket. Preserve input order at merge. Permit work stealing only for untouched ranges under the same reader scope and authority. Revalidate all capacity through the local ledger. Reserve the shared path and the verifier before promising an estimate. Keep task maximum independent from runtime microbatch memory.
5. On failure, cancel or expire the previous authorization before a fresh generation. Use up to three total attempts per leaf with capped jittered backoff, still within time and hard quota. Retry transport and owner-preemption failures. Never automatically retry a bad reference comparison or privacy denial. Use validated application cursor, range, digest, seed and provider compatibility for recovery or recompute a whole pure leaf. Keep speculative copies off.
6. Re-evaluate only pending ranges for a material drift, loss or cache change. End at the first accepted root with current retention evidence. Preserve the original time origin across retries. Meter every unsuccessful path and explain the decision to the owner.

## 7. Replay and load evidence

A planning spreadsheet cannot replace an event simulator. Replay one immutable trace per scenario and seed across policies. Separate random streams for arrivals, outages and service noise by device and operation. Model submissions, shared links, warm-up, holds, lease revisions, claim, checkpoint, mid-transfer drop, wasted time, expiry, verifier queue, authority restart, durable publication, retrieval and quota use. Resolve equal timestamps deterministically, with expiry before a same-time late grant. Recalculate in-flight transfer rates when active flows change.

Compare local, best admissible single, round-robin, least-loaded, cache-first, static weighted split and the subset planner. Use a future-aware oracle only as a labeled bound. Include 30 or more paired seeds per relevant class. Preserve configuration hash, seed, trace, engine revision, decisions and raw per-job outcomes. Separate tuning seeds from evaluation seeds.

| Scenario | Failure to expose |
|---|---|
| Stable homogeneous and heterogeneous LAN | Adaptive overhead exceeds the gain or CPU and GPU share a resource twice. |
| Model cold, warm, eviction, burst and shared-link saturation | Impossible per-shard bandwidth, uncontrolled prefetch or ineffective small batches. |
| No peer, one peer, forbidden input, zero budget or impossible deadline | Upload occurs before refusal or the planner waits indefinitely. |
| Churn, regional loss, foreground reclaim and stragglers | Instant failure in the simulation, stale grants, uncontrolled restart or correlated retries. |
| Verifier bottleneck, wrong finite values, corrupt chunks and withdrawn pins | Claimed goodput includes blocked, incorrect or missing output. |
| High arrival rate and control starvation | Unbounded queues, double-counted holds or starvation of eligible jobs. |
| Coordinator loss, delayed ACK, duplicate request, suspend and disk pressure | A second result or leaked quota. |

Freeze the primary stress comparison as verified on-time rows per elapsed test second against the best prechosen simple policy. For the experimental scheduler, target at least a 10% median paired gain across the declared stress set and at most 5% stable-case regression. Bootstrap independent seed pairs and report intervals including losses. Keep the simple strategy if evidence is inconclusive. Hard-invariant violations block promotion regardless of throughput.

P0 covers a single tenant and 2–8 simulated workers plus bounded overload, cold-cache and loss cases. Defer multi-tenant contention and weighted fairness to P2. In P2, separately stress 10,000 synthetic peers and 50,000 queued tasks, aiming at 100 decisions/s and p95 placement service below 500 ms at 70% of observed sustainable rate. Measure READY-to-grant delay including backlog, memory and control latency. At 100 decisions/s, an initial backlog of 50,000 alone takes about 500 s to drain. No projection to production scale follows.

## 8. Physical trial and promotion rule

Use the complete [trial protocol](Trial-Protocol.md). Separate primary timing from independent comparison, cleanup, qualification and recovery. The standard primary uses LAB3 with 100,000 synthetic rows, a 2% reference check, a 2,000 s delivery objective and at least 30 independent sessions. Reserve the reference CPU and an independent reader process. Use the same approved assurance profile throughout each cell.

The measured arms are the fastest calibrated single, a fixed weighted split and the planner. Run local separately for calibration and as a matched diagnostic where useful. A completed comparator missing the objective remains a measured duration. Candidate failure or lateness blocks delivery. Any hard safety breach blocks promotion across the entire run file. Do not infer a speed ratio from a failed comparator. Review the scoreboard, coverage, predeclared run list and unsummarized failures before the decision.

Use [the blank log](evidence/Trial-Template.csv) and [acceptance matrix](evidence/Acceptance.md). The time screen cannot authorize release. Actual benefit, logs, operating cost, privacy and owner approval remain separate decisions.

## 9. Operations and rollback

**Before onboarding.** Demonstrate who can read each object, a local stop with no network, job cancellation, exact download, current retention, key recovery and full uninstall. Default to a 24-hour result window in an explicitly approved lab profile. Declare staging expiration, metadata lifetime and backups separately. Record actual owners of release, privacy, on-call and recovery.

**Monitor.** Log only scoped pseudonymous IDs, versions, reason codes, durations and counters. Track workload-specific verified rows, elapsed distributions, admitted, rejected, partial and failed jobs, verification queues, deadline misses, shared-link bytes, cache misses, unclosed grants, reclaim time, coordinator stalls and repair backlog. Include all failed and reference work in energy and cost. An unmeasured counter is unknown. No prompt or raw token logging.

**Contain.** Any hard breach stops new grants and key release on the affected scope. Locally disable sharing, fence affected identities, retain only authorized evidence and reconcile every outstanding lease. A full coordinator disk or missing key triggers admission freeze. A verifier conflict quarantines that root. Inform the owner of residual access and open obligations.

**Recover.** Pilot proposals are one-hour backup intervals, a two-hour recovery exercise target and recovery of all acknowledged operations after a process-only crash on intact media. A backup schedule alone proves no recovery point. Restore into an isolated environment, verify freshness and keys, reconcile journal and artifact inventory, fence any old writer and test independent retrieval. Record measured loss and elapsed time. Unknown prior outcomes stay blocked. Roll back software with a compatible journal migration. Never roll back the authority state to bypass an error.

**Promote.** Review every applicable T and V case in the acceptance matrix. Disclose unsupported configurations. Deliver a signed artifact inventory, logs of actual checks, raw trial data, limitations and a recovery report. A voluntary uninstall stops services, revokes the device, offers owner-controlled data export and reports deletion status without promising erasure from third-party devices.
