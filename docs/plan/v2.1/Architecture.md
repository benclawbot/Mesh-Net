# Resource Mesh | Reference architecture

**Decision proposal · 2.1 · 22 December 2026**  
This replaces the 2.0 proposal. [Pilot controls](Pilot-Controls.md) defines mandatory key, provider and data handling for this design. No deployment, performance, security or availability claim follows from it. [Implementation plan](Implementation-Plan.md) · [Challenge register](Challenge-Register.md) · [Model](Model.md) · [References](Sources.md)

## 1. What earns a place in the product

A person with a long, independent batch should be able to choose **local**, **one trusted machine** or **a specific set of peers** before any private input leaves the device. The simplest successful product might be a queue for one fast GPU. A pool earns its additional complexity only if comparable, delivered work justifies onboarding, energy and failure handling. The owner of each device retains the right to refuse and reclaim work.

P1 is a **private LAN with one coordinator**. Owners control their machines independently. The coordinator serializes decisions for a job. Control becomes replicated only in P2. There is no global scheduler, common memory space, universally usable GPU, general network proxy or payment system. Arbitrary code, side effects, partial success and live job transfer are outside P1.

**Build sequence.** First deliver an exact integer fixture. Add one batch embedding adapter on a pinned CPU reference, then one qualified GPU provider. A phone or browser can submit through an approved client. Count it as a worker only after it has independently passed the worker tests. Default sensitive input to owner devices. Unsupported roles remain unavailable.

![Control, data and ownership boundaries](figures/Architecture.png)

## 2. Who can decide what

| Principal | Decides | Refusal or limit |
|---|---|---|
| Submitter and key custodian | Input, approved readers and stores, model, validation, retention, deadline and budgets | Can deny even metadata disclosure. A participant who already saw plaintext can retain it. |
| Device owner and supervisor | Local opt-in, concurrent jobs, shareable resources, running process and stop | A valid remote grant cannot override a local refusal. No automatic restart after a manual pause. |
| Planner | Bounded alternatives and their estimated completion times | Cannot reserve, grant execution, change scope or release keys. |
| Job authority | Immutable contract, active attempts, spending holds, time fences, dependency release and result ID | Sole writer for this job. In P1 an outage stops new grants, admission, accepted staging, renewals and publication. |
| Artifact service | Per-object authorization, encrypted bytes, receipts, pin lifetime, read checks | Cannot certify numerical outputs or designate a winner. |
| Reference verifier | Policy-specific evidence over a fixed candidate | Cannot change the candidate, policy, budget or winner. Has separate scoped access to required data. |
| Client reader | Authorization to fetch and decrypt the result, delivery receipt | Cannot reopen a terminal job. Delivery and current storage health are separate observations. |

### Topology and trust

- An administrator invites named devices into a private group using single-use, expiring, role-scoped invitations and out-of-band confirmation of the coordinator identity. The device generates its own key. Bind the join to a fresh proof of possession. A join alone grants no computation or storage permission.
- Use a fixed group address and authenticated native streams in the pilot. Prefer the planned Rust/Tokio and rust-libp2p QUIC stack if the P0 connectivity spike succeeds. A pinned authenticated TCP path can serve a qualified deployment. Negotiate protocol versions explicitly. Configured addresses work without public discovery. A scoped HTTPS gateway is an additional trusted endpoint for browsers. Disable public discovery, NAT relays and remote administration in the first slice.
- Keep planner, authority and public-facing parsers separate from the isolated executor. One machine may run several roles. Deduct their memory, CPU, disk, network and accelerator capacity from the same ledger. A controller and a store on the same disk share a failure domain.
- Treat each gateway, store, verifier, network path and worker as a separate authorization decision. A model's weight license, the user's permission to disclose input and permission to share compute are three different checks. For P1 the artifact store, online key custodian and reserved reference are on the submitter under distinct principals. Use the object envelopes and routes in [Pilot controls §2](Pilot-Controls.md). Workers encrypt their own outputs. The trusted pilot assumes an honest administrator and crash-fault authority. An actively malicious authority or colluding operators are outside this assurance.
- Key release requires an online, current policy decision. Recheck member, operation, mesh, tenant, job, scope, attempt, boot, artifact, range, purpose and expiry. Existing offline access is bounded only for compliant hosts. Revocation cannot withdraw plaintext or keys already received. Do not display decrypted content, private model IDs or stable data fingerprints in discovery or logs.

## 3. Contract, identity and durable records

Use versioned, bounded Protobuf for transport. Encode signed records as one exact byte string under the RFC 8949 core deterministic CBOR profile [S4, S5]. Do not sign arbitrary serialized Protobuf. Use audited signing, authenticated encryption and key-wrapping libraries. P0 freezes the actual suite, implements byte-for-byte cross-language fixtures and records library versions. No new cryptographic construction is needed.

| Record | Required identity and invariant |
|---|---|
| Envelope | Protocol domain and version, message kind, mesh and authority incarnation, subject, signer, audience, request ID, body digest, issue and expiry, sequence, signed body. Verify the authenticated scope before mutation. |
| Job | Group, tenant, owner, job UUID, submission key, approved consent digest, input root, adapter and policy digests, immutable graph, deadline, budgets and allowed sites. The graph and partition plan have distinct versions. |
| Task | Job, DAG node, half-open range in a canonical input index, partition version and adapter digest. Independent retry generation. Never derive identity from a worker or attempt. |
| Attempt | Task, generation, fresh attempt UUID, worker and boot UUID, resource vector, hold ID, grant revision, durable authorization, time limits and settlement ID. A new boot invalidates old unconverted holds. |
| Staged candidate | Attempt, frozen range, immutable manifest, required store set and read receipts, expiry, quality profile, validation deadline. No fresh work right. |
| Publication | One root per successful job, ordered coverage proof, policy and evidence digests, approved reader, hold-until time, commit sequence and outbox entry. Failed jobs publish zero roots. |
| Usage | Unique operation and reservation, owner, attempted and settled units, source of each observation, confidence and reason. Includes failures, losing work, verification and retention. |

Identifiers use fixed-width bytes, text is valid UTF-8 and identifiers with a text form use a restricted ASCII alphabet. Use unsigned integer byte counts, milliseconds, joules when measured, and fixed-scale integer policy coefficients. Deny overflows, duplicate fields, duplicate map keys, indefinite lengths, tags, floats and unknown signed fields in v1. Use integer CBOR keys sorted by encoded bytes. Sign the domain-separated canonical unsigned record. Transport extensions may never change authenticated meaning.

**Replay contract.** Enforce uniqueness for (tenant, actor, method, request ID) plus canonical body digest, and separately for (tenant, owner, submission key) and job ID. Identical retries return the recorded outcome or a status reference. Changed bytes conflict. Expired grants remain expired even when replay returns the historical receipt. Keep terminal IDs and tombstones through the longest supported retry, retention and restore window. After compaction, reject superseded namespaces. Never reuse an expired key as a new request in an active namespace.

**Identity changes.** Advertisements bind boot UUID, increasing sequence within that boot, signed expiry and policy revision. Accept a new session only after a fresh authenticated handshake. Late advertisements from old sessions cannot reactivate them. Membership revision, authority incarnation, worker boot, generation, grant revision and P2 log term serve different purposes.

## 4. From intent to a readable result

### 4.1 Before disclosure

1. Build the ordered row index locally. Compute limits, approximate path bytes, permitted processors and a local estimate. If even metadata is private, plan entirely locally. A remote planning request sends only permitted size buckets and policy fields.
2. Filter by trust, permissions, license, actual runtime, memory and device caps, data path, verifier, retention, deadline and enforceable budgets. Compare feasible plans. Show recipients, estimates, confidence, the best single host and the fallback policy. No job bytes or reservation at this step.
3. On approval, bind a short-lived intent to the selected scope, maximum bytes and reuse rules. Revalidate membership and plan freshness. **Reserve staging bytes and disk before the first upload.** Use a provisional upload ID with an expiry. Charge failed uploads against the transfer ledger. Authorize each range separately. A scope expansion requires a new approval.
4. Validate complete chunks and retention. Convert the upload into an immutable artifact reference. Submit the signed job, atomically adopting the holds and input references. Expired or rejected intents retain consumed metering and release unused quota. No orphaned upload may run. A local-only run does not issue any remote intent.

### 4.2 Separate state machines

| Object | Normal progression | Exceptions |
|---|---|---|
| Job | ADMITTED → ACTIVE → FROZEN → CHECKING → PUBLISHED | From any open phase, CANCELLED, FAILED or DISPUTED is terminal and publishes nothing. UNKNOWN freezes recovery. An investigation can authorize a separate linked job. |
| Logical task | BLOCKED → READY → ACTIVE → SEALED | SPLIT retires an unstarted parent. Failed attempts permit a new generation only within policy. Terminal job fences all open tasks. |
| Attempt | OFFERED → HELD → GRANTED → CLAIMED → RUNNING → STAGED → VALIDATED | FAILED, EXPIRED, REVOKED, REJECTED or SUPERSEDED closes the attempt. Lost progress events cannot prevent a valid stage with a durable claim receipt. |
| Owner process | IDLE → RESERVED → CLAIMED → EXECUTING → DRAINING → RELEASED | Reboot or manual stop closes the run. Never reconstruct an active right from a prior boot. |
| Storage health | PINNED → HEALTHY → DEGRADED / UNAVAILABLE → RESTORED or LOST | EXPIRED is contractual end of retention. Do not rewrite the original job outcome when a copy becomes unavailable. |

**State after uncertain recovery.** Missing or inconsistent authority evidence moves an affected non-reconciled job to UNKNOWN. Block publication, new attempts, keys, budget release, duplicate admissions and automatic handoff. Keep exposure reserved or charged to the maximum. Only documented isolation of the old writer plus reconciled durable evidence can reveal an already-existing terminal decision. Otherwise keep UNKNOWN and handle separately. Never overwrite a known durable terminal outcome. A new submission requires a new explicit owner decision with duplicate risk visible.

**Attempt failure.** A worker sends AttemptFailed for execution, provider, integrity, storage or local control failure. An accepted report atomically closes the attempt as FAILED, records usage and closes or retains its budget, then enters READY with a fresh generation only for an allowed retry. Permanent input or policy failure fails the job. A numerical disagreement triggers DISPUTED and quarantine. A late message from an old attempt can record authenticated usage but cannot affect the successor.

**Two levels of acceptance.** Each leaf must meet its declared leaf policy before SEALED. Integer leaves require the exact oracle. Embedding leaves require structural integrity, provider identity, shape, range and finite values. A sealed embedding leaf can feed only the private, pure ordered merge. It is provisional for numerical correctness. The authority freezes one complete root, then checks the job-wide numerical policy before publication. No external consumer, export or arbitrary downstream workload sees provisional data. Never draw a fresh challenge until a bad result passes.

### 4.3 Grants, stops and clocks

| Step | Required action and failure rule |
|---|---|
| Offer | The worker's one ledger spans groups. In one transaction count live holds and active runs against all owner caps, allocate a specific device and short provisional hold, or reject. Advertisement is advisory. |
| Grant | Recheck the active range, generation, job and member revisions. Commit the attempt and its maximum budget together. Return the grant only after durability. Discard an expired or mismatched hold. |
| Claim | Worker rechecks current policy, exact boot, hold, generation and grant, atomically converts the existing reservation and writes the unique claim before launch. On ambiguous process failure close that ID. Kill or account for orphaned children before releasing capacity. |
| Renew | Recheck policy, current attempt and budget. Monotone signed revisions carry a deadline. A duplicate cannot restart the timer. Halt safely before the prior bound if renewal fails. |
| Stage | Workers may upload during a partition within valid rights. **Only durable authority acceptance while the compute lease is live** creates STAGED. A late upload confers no right to commit. Fence the attempt against further execution. |
| Validate | Release the worker after completion. Leaf evidence has a separate bounded time allowance. Pin through that interval and the publish or cleanup decision. Verification may finish after compute expiry. |
| Publish | Check the final root and exposure guard below in one transaction. Cancel and publish race in this same serial order. A lost reply calls for status lookup. |

Start with 10 s provisional holds, 45 s active leases, 10 s renewal cadence and 5 s progress hints. These are test settings. Derive a conservative local stop bound from remaining signed validity less worst-case clock uncertainty, drift, scheduler delay and measured termination time. Count elapsed time through suspend. Never extend on retransmission, clock rollback, wake or leadership change. An offset estimate from one ping cannot establish a hard uncertainty bound. If the tested bound disappears, disallow new work, stop or drain safely, and revalidate online. On authority restart with uncertain time, fence admissions and expire uncertain work conservatively. A 2 s local reclaim objective is measured from the local stop action to confirmed resource release. Network cancellation has a different bound.

At the authority, a serialized time fence orders expiry and acceptance. Reject equality at the deadline. Treat a stage whose durable order before the cutoff cannot be established as late. An implementation must account for storage acknowledgment latency. Never use the worker's reported finish time to backdate a write. In P2 replicate the validated decision and timing inputs. Followers do not read their own clocks inside state-machine application. If clock or commit delay cannot be bounded, offer an operational timeout with audited late outcomes only. Reject a requested hard real-time guarantee.

### 4.4 Commit and cancellation

The following is a transaction contract, not executable SQL.

~~~text
publish(job, candidate, evidence, request)
  serialize with cancellation, expiry, revocation and budget changes
  return prior outcome for an exact replay, conflict for changed bytes
  require job CHECKING, same incarnation, no expiry or revocation fence
  require exactly the frozen root and ordered cover of every required range
  require policy-matching evidence bound to this root, reference and check set
  require verified reader access and live pins through promised retention
  require sufficient reserved budget for outstanding uses and cleanup
  insert unique result(job), store evidence, mark PUBLISHED
  reconcile completed holds, preserve unresolved obligations
  append ordered event and deduplicated outbox work
  commit durably, then answer
~~~

Network checks happen outside the transaction. Pin reservations bridge the gap. Validate receipt version, observed health, authorized read evidence and residual lifetime inside the transaction. A store can still fail immediately afterward. Report current retrievability separately. A missing required pin before publication blocks it. Restore exactly the frozen bytes or fail. Fresh candidate bytes require fresh authorization and checks.

Cancellation acknowledged by the authority prevents further grants, publication, renewals and online key releases. It returns the terminal decision, outstanding operations, unreconciled holds and last possible compliant stop. Already delivered grants may still run during a partition. An old worker may continue physically after a durable fence. A replacement can start on a different worker only after the old generation is revoked or expired and its full potential use is protected. If the policy forbids physical overlap, wait for confirmed stop or conservative expiry. Local expiry must always terminate residual work, including after cancel or publication. The UI distinguishes **request pending**, **cancellation recorded** and **all workers stopped**. A cancel after publication returns the existing result. Explicit deletion follows a separate policy. Only the local supervisor promises measured local reclaim.

### 4.5 Budget and cleanup

For every hard unit maintain `settled + open maxima ≤ job limit`. Include ingress staging, model distribution, execution, reference work, fetch, repair and failed attempts. Transfer sub-budgets are disjoint for concurrent senders. Assign a single debit endpoint per physical hop and track both relay hops. If a sender disappears, keep its maximum reserved or settle conservatively until authenticated reconciliation. Never treat silence as zero use. Separate byte caps at application level from physical-link usage. Disable unsupported hard joule, wall-time or GPU constraints. No cash in P1.

A pin is a durable reference with object, owner, class, receipt version and expiration. Before sealing a leaf, extend its pin through downstream use. At publication require the full promised retention window, including all reachable chunks. Reserve extra time or re-pin before the deadline. Stage cleanup respects active readers, checkpoints, pending references and a bounded orphan grace. On restart reconcile store intents against the authority before garbage collection. Deny access after expiry even when physical deletion is delayed. Report inaccessible peers and unconfirmed erasure.

## 5. Data, placement and validation

### Artifact path

A worker receives a capability for its own bounded encrypted input artifact. An offset into a larger file plus its decryption key would expose the rest of the file. Use distinct range objects or an approved range gateway. Keep model rights separate from data access. Encrypted chunks use fresh object keys and authenticated ordinal, length and context. Use vetted library routines with unique nonces. Sign the ordered manifest and address stored ciphertext. Preserve key recovery material separately.

P1 uses 1 MiB chunks by default, a 4 MiB chunk maximum and separate bounded streams. Validate digest and authentication, flush data, atomically install, persist the directory where required and record metadata. Resume from verified chunk boundaries. Recover incomplete file-to-ledger transitions through a durable intent and reconciliation. A store read test uses the authorized reader path and real keys. Never publish public content hints. Limit any shared cache to authorized members with explicit license scope. A network cache or relay can be useful without permission to read plaintext.

### Placement strategy

1. Compare a local run, each admissible single host, the best static split and a bounded set of feasible subsets. Estimate wall time to **authorized, readable output** including queueing, control, critical-path work, input/model/output bytes, contention, checkpoint loss, retries, retained reads, reference work and merge. Account for shared links once per actual traversing byte. Concurrent flows divide available capacity. Use observed overlap only. Record first user fetch separately.
2. Admit only legal splits. Map a canonical ordered index onto half-open ranges. Validate complete, gap-free, disjoint coverage by ID and model digest. Bucket by input length inside a range if original order is restored. One transaction may replace an unstarted parent with ordered children, update dependency edges and retire the old coverage. No live split, hedging or cross-group migration in P1.
3. For a feasible subset, start with work proportional to calibrated rate by length bucket. Fit shard wall time, memory, owner stop and link limits separately from inference batch size. Replan only unsent ranges when cache, latency or eligibility changes materially. Compare the remaining useful benefit with movement cost. Use the 10% time-saving rule in [Model §2](Model.md). Unknown performance is a reason to use an approved probe or keep the simpler path. A local fallback respects the same output and reader contract.
4. P0 and P1 operate a single-tenant queue with bounded memory and reserved control capacity. In a later multi-tenant profile, schedule feasible tenants by weighted dominant share of held plus running resources within compatible pools, then by age and deadline. Reserve control traffic. Bound queue memory, stream counts and tenant concurrency. The local governor can still refuse. This is a scheduling heuristic [S10], with no fairness guarantee across unrelated groups.
5. Output raw seconds, volume, energy confidence, feasible alternatives and rejection reasons. Do not announce a p95 or deadline probability until calibrated on held-out traces. If no feasible plan remains, report the actual constraint. Never silently widen the sharing policy, downgrade quality or incur spending.

### Assurance levels

| Output | Minimum evidence | What can be said |
|---|---|---|
| Integer fixture | Trusted independent expected sequence, complete coverage and exact output | Matches this test oracle. |
| Embedding structure | All IDs in order, exact dimension and dtype, finite rows, norms, model, provider and digests | Structurally valid. Values remain numerically unchecked. |
| Embedding sample | Structure plus an unpredictable uniform sample without replacement over the frozen ordered root, reference backend and calibrated tolerances | Record sample size, sampled IDs under restricted access, error summary and pass or dispute. Untested rows remain uncertain. |
| Trusted direct | Owner accepts the approved reference host as the sole generator. Record full coverage and provenance. | No independent numerical replay. Ineligible when the contract requires a second execution. |
| Full reference | Every row compared against a trusted independent reference under the pinned metrics and tolerances | Matches this reference within the stated tolerances. Does not establish model suitability for the user's task. |

Use the same assurance policy for every benchmark arm. Full replay belongs to qualification. When independent full replay is required in production, return a policy hold in this pilot. Never silently replace it with trusted direct. Allocate the audit phase before dispatch, including its own capacity and deadline. A nominal 120 s leaf timer must never serve as an unconditional whole-job audit promise. On a mismatch freeze the evidence, quarantine the output and implicated provider configurations under [Pilot controls §3](Pilot-Controls.md), and return DISPUTED. No automatic retries with new random samples. A separate diagnostic replay can explain the difference. High assurance without a qualified verifier is infeasible.

## 6. Operations and failure domains

| Situation | Required behavior |
|---|---|
| Local coordinator restarted with intact disk | Check integrity, recover committed records, reconcile holds and pins, replay outbox, then resume. Do not launch an ambiguous claimed attempt again. |
| Disk lost or older backup restored | Freeze writes. Isolate the old authority. Revoke its incarnation, rotate the trust binding on workers and stores, expire leases and reconcile surviving receipts and published IDs. Mark ambiguous jobs UNKNOWN and prohibit autonomous retry. If fencing cannot be demonstrated, remain read-only. |
| Store or key lost | Mark current result unavailable. Recover key and manifest separately, then verify a full read. If recovery fails, disclose loss. Recompute only as a distinct approved job. |
| Worker leaves or owner pauses | Block local admission and terminate within the certified envelope. A failed lease releases no unaccounted budget. Replan eligible work with a fresh attempt ID. |
| Coordinator down during staging | Permit only authorized bounded work. Pending bytes may survive. Without a durable STAGED record by the cutoff, obtain a new authorized path or discard them. |
| Verifier fails | Keep the frozen root and original challenge. Restart within the remaining audit budget or fail with no published root. |
| Client reconnects | Resume ordered events by cursor or fetch a fresh snapshot after compaction. Deduplicate notifications by event ID. Never resubmit to another group on an uncertain outcome. |

Use SQLite WAL on local qualified storage with FULL synchronous mode on every writing connection. Verify effective settings on startup, pin an engine with the WAL-reset correction, bound readers and monitor checkpoints, free disk and backup age [S1–S3]. Run recovery drills on the actual medium. Back up the transactionally consistent database, matching object inventory, key-recovery metadata and separately protected key material. Mirroring a live file is insufficient.

## 7. What later phases can add

**P2 authority.** Use a vetted Raft library per group with three or five stable voters in independent failure domains. Require two or three respectively. No minority grant, renewal, release of new rights, charge or commit. A term alone is insufficient. Use committed state, safe reconfiguration, authenticated post-commit responses and a current read barrier. A trustworthy majority tolerates crashes under its assumptions [S6]. An old group can refer a new request only before admission. A client selects and persists a home group before first submission. Cross-group submission with an unknown original outcome is a separate explicit job with duplicate risk.

**P2 storage.** Separate independently qualified retained copies from erasure-coded durability. For a 6+3 class, encrypt first and place nine valid distinct pieces per stripe in the required nine domains. Any six valid distinct pieces per stripe can reconstruct the ciphertext. Six through eight is degraded, fewer than six is unavailable pending repair or recovery. 100 GB becomes 150 GB before metadata, rounding and repair. A surviving manifest and recovery keys are essential. Reject insufficient placement unless a different approved class was selected before disclosure. Throttle repair with a separate reserve. Test a real domain cut during repair.

**P2 scale.** Gate 10,000-peer load and multi-tenant fairness on evidence that the pilot needs those capabilities. Bound queues and protect controls in P1 regardless.

**P2 federation and clients.** Qualify browser submission, authorized gateways, mobile foreground workers, private relays and storage devices separately. Unqualified devices can submit or decline. No expectation of continuous mobile capacity. No public traffic exit.

**P3 AI.** Try whole-model replicas before pipeline parallelism. Require a fit or performance reason, measured interconnect, all-or-none reservations, bounded activation and KV state, prefix recovery and prompt disclosure review. Compare time to first token, inter-token tails, total cost and quality against single-host quantization/offload. Training experiments need an independent convergence study. Keep them outside the batch product.

**P4 market.** Require demonstrated repeat use, provider accounting, incident response, dispute resolution, equivalent hosted comparisons, security and jurisdiction-specific review, and separate authorization. Never assume that donated capacity, low usage fees or a native token establishes positive economics.
