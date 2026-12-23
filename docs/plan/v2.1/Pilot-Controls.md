# Pilot controls | 2.1

This specification defines the proposed P1b data path and qualification process. [Architecture](Architecture.md) defines the job and [Implementation plan](Implementation-Plan.md) sets the order of work. No key service, live provider qualification, privacy authorization or extra sharing has been activated.

## 1. Deployment and consent

Choose **native Linux x86-64 for the first supervisor**. This is a scope choice. No claim is made about the operating systems of the owner's computers. At inventory, record the actual kernel, cgroup delegation, processor, driver, supported provider, memory, stop signal and network. An unqualified Windows PC may submit through an approved client. With a Windows-only fleet, mark native P1b blocked pending a Windows supervisor work item. Require process containment, delegated privileges, file and network policy, GPU reclaim and real restart tests for that port. Do not assume WSL or a virtual PC qualifies as a physical worker. No OS installation or purchase is implied.

| Profile | Compute and trust | Path and cumulative cap | Purpose |
|---|---|---|---|
| OWNER | Sharing off. On opt-in start at 25% CPU, GPU disabled. Memory at most 1 GiB or 25% available, whichever is smaller. Scratch and cache share 5 GiB. | 10 Mbps upload and 2 GiB of application traffic per device in a rolling 24 h. | User-facing default. The calculator's sharing-off control advertises zero peers. Calibrate any later offer under its cap. |
| LAB3 | One CPU-only worker plus two separately approved GPU workers. Dedicated submitter has store, trusted reference CPU and independent reader process. At least four physical hosts for this layout. | Target 80 Mbps effective shared path. Proposed per-host upload ceiling 100 Mbps and 32 GiB in rolling 24 h. | Primary trial. Synthetic data. Compare one GPU, fixed weighted split and planner. Whole-machine rates must be measured. |
| LAB5 | One CPU-only worker plus four separately approved GPU workers and the same dedicated submitter. | Same explicit LAB3 permissions and headroom. | Reproduce the 3.25× warm illustration. This is an optional configuration. |
| COLD | LAB5 roster with cold GPU replicas and an already warm CPU. | Explicitly shape the single effective path to 10 Mbps, then 80 Mbps. Retain the per-host daily cap. | Compare separate 400 MB stress payload and 90.4 MB graph-only sensitivity. Use measured complete bundles for pilots. |

A lab operator must get **per-device, time-limited local approval** for CPU share, memory, scratch, accelerator index, VRAM, sender ceiling, cumulative allowance, schedule and data class. Proposed lab ceiling is one dedicated CPU worker allocation up to 100% of the reserved compute cores, one GPU per GPU worker with exclusive approved slot and bounded CPU allowance, 4 GiB RAM and 8 GiB scratch per worker, subject to owner headroom. Freeze actual limits and device IDs before the trial. Measure 20 CPU, 80 GPU and 20 reference rows/s as hypotheses only. A 20 rows/s contribution does not establish a particular CPU percentage.

Limit a lab approval to its named test window, at most 24 hours before explicit renewal. On expiry close admission, drain bounded work and restore the previous policy. Revoke on demand. Do not silently reset rolling counters. A missing approval, unsupported governor, unqualified provider, insufficient remaining quota or unexpected data class excludes that resource. No planner, administrator or calculator can elevate consent.

### Location and byte ledger

The submitter hosts the P1 artifact store, reader, reference service and custodian under separate principals. The coordinator may share this machine, but has no permission to unwrap data. Root or administrator compromise on a shared host is a common failure. Require a different trusted machine and recalculate paths when host-level independence is mandatory.

| Hop | Sender → recipient | Application bytes and debit |
|---|---|---|
| Local staging | Submitter → local encrypted store | Local I/O only. Count disk and time. |
| Input | Store → selected workers | Exactly the assigned input partitions. Reserve outbound and inbound quotas. |
| Cold model | Approved local model cache → each missing GPU | One complete authorized bundle per miss. Count tokenizer and supporting files, retries and partial downloads. |
| Output | Workers → submitter's store | Return each output once. Include authentication overhead in measured size. |
| Proof and consumption | Local store → verifier → independent reader | No extra WAN path in these scenarios. Time reads, validation and delivery. |
| Alternate topology | External store, verifier, relay, backups or additional reader | Count each extra hop once on its own link and once at each affected device. Re-price the plan before disclosure. |

Keep two metrics. Sum payload bytes once per traversed link for network cost. Debit each endpoint separately for its own sent plus received application bytes. A single 200 MB job can consume 200 MB of the submitter’s quota and 200 MB distributed across workers. Avoid adding the two endpoint totals as wire traffic. The calculator's extra-bytes field approximates more traffic on the same bottleneck. Parallel links require a path model or measurements. The estimate cannot enforce quotas. Reserve pessimistic amounts before release and enforce streaming byte limits, including retries. Keep failed work in the ledger.

## 2. Key ownership and delivery

### Roles and storage

The data owner delegates an online custodian service on the submitter. Its private wrapping key is held in a protected keystore, with an independently protected recovery copy under the owner's control. Private keys are never sent through RPCs. The coordinator stores policy, opaque key IDs and decision receipts. The artifact service stores ciphertext and signed manifests. A worker has separate enrolled signing and recipient keys bound to its boot session. The worker's supervised transfer agent handles decryption and encryption. The isolated workload receives only bounded plaintext buffers.

Use a reviewed implementation of authenticated encryption for data and a standardized recipient encryption interface such as RFC 9180 HPKE for key envelopes [S12–S13]. Freeze a supported library and suite at P0. No home-built algorithm. Bind the authenticated sender and the recipient to a signed, purpose-specific envelope. Public-key encryption alone does not authenticate a sender. Test binding and replay across all supported endpoints. No plaintext data keys, private keys, record contents or reusable capabilities in job logs.

| Record | Key and persistent fields | Constraint |
|---|---|---|
| recipient_keys | mesh, principal, purpose, key ID, public key, boot, proof, validity, revocation revision | Fresh proof and enrollment. Different purposes for signing and recipient keys. Reboot invalidates worker binding. |
| object_keys | tenant, object UUID and version, key ID, suite, owner-wrapped data key, recovery reference, manifest digest, state | Generated per object version. Custodian-only database. No raw content key in the journal. |
| key_permits | permit ID, request digest, job, attempt, generation, boot, principal, recipient key, object, range, purpose, expiry, epoch | Current grant plus current policy. Single redemption through the authority. Exact retries do not extend expiry. |
| key_events | event ID, permit, policy revision, result, reason, issue and revocation time | Nonsecret audit trail. Keep exposure and denial history through the approved period. |
| model_inventory | bundle digest, graph and file digests, license scope, cache locations, provider, bytes | Cache hits require exact bytes, version and renewed permission. |
| provider_status | worker, physical device, provider build, driver, runtime, graph, preprocessing, precision, shape class, state, incident | Eligibility lives outside a single job. A reboot does not clear quarantine. |

### Protocol 

All mutations use the authenticated, versioned request and idempotency contract. The custodian is the sole online service that can unwrap a stored data key. Use the existing signed envelope on native streams or equivalent authenticated HTTPS routes. Policy decisions are independently serialized against cancellation and revocation.

| Message and route | Sender → recipient | Required result |
|---|---|---|
| RegisterRecipient · POST /v1/recipients | Device → membership service | Verify proof of possession, role, boot and permitted purpose. Bind the approved public key. |
| RegisterObjectKey · POST /v1/object-keys | Approved uploader → custodian | Supply owner-wrapped fresh object key, signed object identity, version, manifest digest and scope. Hold as pending until sealed. |
| RequestKey · POST /v1/key-permits | Recipient → authority | Require current membership, recipient key, exact purpose, object, approved range or model, attempt and lease or audit/read authority. Return short-lived single-use permit. |
| RedeemKey · POST /v1/key-permits/{id}/redeem | Recipient → custodian and online authority | Reconfirm scope, current epoch, time, revocation and job. Commit redemption and record exposure. Return the key encrypted only to the registered recipient. No grant by bearer token alone. |
| KeyReceipt · POST /v1/key-receipts | Recipient → custodian | Confirm envelope ID and associated object, never plaintext. Missing acknowledgement is an uncertain exposure, not permission to issue to another recipient. |
| RevokeRecipient · POST /v1/admin/revoke | Administrator → authority and custodian | Order revocation, deny future release, invalidate unspent permits, fence attempts, alert owner and queue cleanup. |

A permit expires after 10 seconds or with the authorized operation, whichever comes first. Redemption is serialized with cancellation and revocation. Use a final online authority check before releasing a previously prepared envelope. A replay after revocation or expiration returns status only. An in-flight envelope that crossed the committed release boundary may still arrive. Treat it as exposed. No offline issue during coordinator, custodian or time uncertainty. A lost reply within an unchanged authorized epoch may return the same bound envelope. Never reset its deadline.

### One complete job

1. **Publish inputs locally.** The submitter creates one new data key per authorized range object and model bundle version. Encrypt before storage. Authenticate tenant, stable object UUID, version, chunk index, length and semantic range. Use supported library nonce management. Sign the ordered ciphertext manifest. Bind the wrapped key to the final digest at seal. Avoid a circular dependency between key metadata and ciphertext identity.
2. **Authorize a worker.** After durable grant and worker claim, the transfer agent requests input and model permits. The custodian sees the exact registered worker boot and digest. It returns only the permitted keys. A worker that knows an adjacent object digest cannot obtain its key. A revoked or expired attempt cannot receive new rights.
3. **Warm a cold GPU.** The approved model steward checks the graph, tokenizer, configuration, preprocessing and license inventory on the submitter. On an authenticated miss, reserve bytes, use the local store as source, stream signed encrypted chunks to the eligible transfer agent, resume only verified boundaries, unwrap under a model permit, verify the entire bundle and record actual provider placement before inference. Never let an executor download arbitrary files. A cache is encrypted, scoped and subject to expiry. Failure to qualify the bundle stops the attempt.
4. **Return an output.** The worker transfer agent creates a fresh output key for this attempt, encrypts output and checkpoint objects separately, wraps each key to the owner's currently pinned public key, signs its candidate manifest and registers both. Store verifies ciphertext and receipts. Custodian verifies owner recovery access. The authority accepts a stage only when the digest, authorization, key binding and required pin match. Reject mismatched or missing envelopes. Stale uploads never choose the winning root.
5. **Check and release.** A separate verifier permit tied to the frozen root and audit window grants only required input and output reads. After acceptance, the merge agent encrypts any newly materialized final object under a separate key. For a pointer-only root, retain all referenced object keys and pins. The pre-publication reader probe uses a narrowly scoped internal validation permit. External reader permits require the published ID and active retention policy.
6. **Retire keys.** On cancellation, revocation or retention expiry deny new access and purge temporary worker keys and caches as policy permits. Rotate the custodian wrapping key by rewrapping and verifying recovery before retiring the old version. If a content key may have leaked, create new encrypted versions for future access and record exposure. Rewrapping cannot undo a disclosure. Respect holds, historic backups and deletion obligations. Restore key material in isolation and prove a real authorized read before readmission.

**P1b gate.** Demonstrate the encrypted round trip, key-denial cases, recovery and cold-bundle path on two hosts before enabling remote input. A failed gate keeps the affected role off. See V11–V17 in [Acceptance](evidence/Acceptance.md).

## 3. Provider qualification and containment

A numerical disagreement establishes a result conflict. Investigate its cause independently. Apply a conservative stop to the implicated execution path while retaining an evidence-based route back.

1. Atomically mark the job DISPUTED, preserve the frozen root and challenge, set implicated provider tuples to QUARANTINED and fence new offers, grants, renewals, key releases and output acceptance on those tuples. Check at admission and again at claim, stage and publication. Invalidate cached eligibility. Drain active attempts safely and reconcile usage. If attribution is ambiguous, quarantine every implicated tuple and investigate the reference as well.
2. Record actual provider placement, graph and input versions, device ID, score deltas, numerical tolerances, driver, batch, exposure and time. Quarantine persists across boots and applies to all affected groups via local deny state. A changed driver or package is UNQUALIFIED until tested. Scope uncertain faults up to the whole device. Review previously affected outputs in the incident window.
3. An independent reviewer compares the same input, policy and frozen output with a known-good reference. Distinguish a provider fault, reference fault, data error, tolerance defect and unresolved case. Uncertain evidence keeps the path disabled. Never attribute malice from one mismatch. Never redraw a sample to clear a job.
4. **Proposed false-dispute objective.** Per frozen provider configuration and preregistered clean test distribution, require zero incorrect disputes in at least 300 independent known-good jobs. With zero in 300 the one-sided exact 95% upper bound is 1 − 0.05^(1/300) = 0.994%. This is a strict pilot condition. One unresolved case or false dispute holds qualification. The unit is one clean job. Correlated repeats, simulated scoring rows and other providers cannot inflate the independent count. Report inconclusive findings when independence or ground truth is unavailable.
5. Include separately labeled corrupted, unsupported and near-tolerance cases. Require rejection of every deliberately wrong case under full verification. Report sampled detection separately. Keep developer calibration data outside the clean panel. A proposed panel uses 100-row synthetic cases with independently seeded lengths, orders and boundary inputs and full reference checks. Cover long and maximum-shape cases separately. Do not generalize the panel bound to arbitrary production data.
6. **Readmission.** Resolve cause, pin corrected components, rerun full conformance, a fresh clean panel, negative tests and owner-stop checks. Require independent approval and a recorded new qualification epoch. Start with a bounded canary and no private data. No timed auto-clear. A prior disputed job remains closed. A new job requires a separate decision.

## 4. Privacy gate before any real personal data

The pilot defaults to synthetic workloads. Evaluate identifiers, device logs and operator information even during synthetic testing. The following is an operational review for a responsible controller and privacy adviser. It cannot determine applicability for an unknown organization or authorize processing. See [S14–S17](Sources.md).

| Decision | Evidence required before enabling the data class |
|---|---|
| Scope and parties | Map the actual controller, processors, independent recipients and subprocessors. Document Swiss FADP scope, any applicable cantonal or sector rules and GDPR territorial scope separately. A Swiss address alone does not settle GDPR applicability. |
| Purpose and authority | Record permitted purpose, minimization, retention, transparency, rights handling, confidentiality and authority for processing. Where GDPR applies identify the Article 6 basis and assess Article 9 conditions for special categories. Device-owner opt-in is a separate decision. |
| Data movement | Map plaintext, embeddings, cache contents, keys, metadata, remote support, backups and logs by country. Treat derived data as potentially identifying. Restrict to approved controlled hosts by default. Check Swiss disclosure abroad rules and any applicable GDPR Chapter V mechanism before permitting foreign access. |
| Agreements and controls | Review instructions, confidentiality, organizational and technical controls, subcontracting, deletion, audit and incident duties. Obtain required agreements and authorizations before outsourcing. |
| Risk | Screen for likely high risk under Swiss FADP Article 22 and, if applicable, GDPR Article 35. Complete the required assessment before processing. Address residual risks and applicable prior consultation duties. |
| Operations | Verify withdrawal, subject requests, erasure and exceptions, record retention, incident triage and notification procedures under the regimes that apply. Rehearse a revoked reader and a lost device. |
| Sign-off | Record owner, privacy reviewer, decision date, expiry, lawful scope, configuration digest, authorized sites and recipients. Enforce allowlist and deny changes until re-reviewed. Unknown status means synthetic input only. |

The gate applies before the first affected data or metadata leaves its permitted boundary. Repeat it on new countries, operators, model uses, retention or risk changes. A standard key envelope cannot make an unapproved plaintext recipient acceptable.

