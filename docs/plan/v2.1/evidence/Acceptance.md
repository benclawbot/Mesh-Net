# Evidence required for release

**Status on 22 December 2026. All live tests below are unrun.** The included scripts check arithmetic, an abstract state model, a fixture and trial scoring. No green release status can be inferred from them. T01–T20 preserve the original intent with the declared P1 scope. V01–V20 cover the refinements. A test owner signs a dated disposition with a build, platform, command, seed or hardware procedure, observed result, evidence location and unresolved risks.

Use PASS only for the stated scope. Use FAIL for a reproduced violation, BLOCKED for missing prerequisites, UNRUN for an unexecuted case, and EXCLUDED only for a documented feature that is actually disabled. A required test cannot be waived by changing the label. Re-run affected cases on every provider, schema, security, lease or dependency change.

| ID | Stage · owner | Stimulus | Required result and evidence |
|---|---|---|---|
| T01 | P1a · security | Wrong role, unsupported version, expired rights or changed digest | Zero launches. Keep denial codes and isolated negative test log. |
| T02 | P1a/b · runtime | Race two groups for one held GPU. Reduce limits during work. | One counted slot, no new admissions while over limit. Trace real release and cap history. |
| T03 | P1a/b · runtime | Drop claim reply. Crash before and after launch. Replay on a new boot. | At most one process start per attempt. Ambiguous IDs closed. Supervisor log and process census agree. |
| T04 | P1b · authority | Deliver duplicate stages, success replies and outbox events out of order | One root, one transition per dependency, one settlement key. Compare journal and reader. |
| T05 | P1b · authority | Stage just before, exactly at and after expiry. Delay audit. | Only timely durable stage survives compute expiry. Require live audit deadline. Record serialized order. |
| T06 | P1b · operations | Race cancel and publish with a cut link | One terminal outcome. No new post-cancel rights. Show residual work separately until release. |
| T07 | P1c · validation | Shuffle IDs, duplicate ranges, corrupt a component and send finite but incorrect output | Structural failure always blocked. Full reference catches injected mismatch. Report misses under sampling. |
| T08 | P1a · security | Run deny-list fixtures for prohibited host access and exceeding CPU, memory, scratch, logs and output | Enforced platform controls, owner-responsive stop and no leaked credentials. Include OS measurements. |
| T09 | P1b · data | Interrupt and resume transfer, corrupt a chunk, attempt a cross-tenant read | Only validated chunks reused, no plaintext or key disclosure. Capture digest and denial evidence. |
| T10 | P2 · authority | Lose one then two of three voters during write, membership change and restore | Majority can progress, minority cannot grant, renew or publish. Compare committed histories after healing. |
| T11 | P1b/P2 · operations | Kill writer, lose journal disk, lose a key or store, restore stale backup | Intact state recovers. Old writers fenced. Ambiguous jobs frozen. Record achieved recovery point, time and read result. |
| T12 | P1c · runtime | Local pause while offline, thermal event and device reclaim | Admission stops immediately. Certified CPU releases within 2 s. Test GPU envelope per provider. Mobile roles require real devices. |
| T13 | P1c · product | Run local and remote fixtures from approval through a separate read | Same ID coverage, independent reference and visible result health. Keep anonymized client trace. |
| T14 | P1 / P2 · planner | Overload a single tenant in P1. Add two-tenant contention in P2 | No hard policy violation. Record oldest wait, rejections, control delay and queue memory. Check dominant shares only in P2. |
| T15 | P1b · metering | Replay receipts. Lose usage report after execution. | No duplicate debit, unresolved maximum remains protected and owner totals reconcile. |
| T16 | P1 · release | Rebuild release and trace each binary, model and dependency | Signed inventory, source commit, permissions, reviewed licenses, audit and secret scan. |
| T17 | P1d · measurement | Tiny, cold, upload-bound and compute-heavy batches | Record preflight decision and observed regret versus best admissible comparison. No unauthorized fallback. |
| T18 | P1b · authority | Replay journal and event cursor. Corrupt or truncate snapshot. | Same roots and dependency counts on valid restore. Reject invalid restore and preserve last known state. |
| T19 | Per client · product | Deny capability, close page, suspend OS, use metered link | Unsupported client submits only or refuses. Record actual phone/browser, permission and role. |
| T20 | P1c · validation | Demand full assurance with no reference, then compare two disagreeing providers | Reject unsupported policy. Disputed output cannot publish. Preserve evidence with no automatic penalty. |
| V01 | P1b · privacy | Plan locally, decline consent, expire intent mid-upload | No unapproved job bytes, orphaned upload expires, spent bytes remain. Capture endpoint counts. |
| V02 | P1b · data | Ask for adjacent range with authorized shard rights | Neighbor unreadable. Verify key and artifact scope independently of index metadata. |
| V03 | P1b · authority | Replay original submit key with changed policy after log compaction | Conflict or retired namespace. No new workload. Replay old outcome by stable ID when retained. |
| V04 | P1b · data | Drop pin after validation or run GC during publication | Block missing pin, protect pending reader, return real post-commit health. Race and recovery trace required. |
| V05 | P1c · validation | Interrupt the auditor and switch a candidate after sample draw | Exactly one challenge per frozen root. Resume same sample. Reject a different root and any unauthorized reroll. |
| V06 | P1d · measurement | Compare single, static and candidate within sessions. Keep failures and any optional local runs. | Raw pilot blocks, quality decision, bootstrap interval, failure counts, costs and owner sign-off. |
| V07 | P1d · measurement | Cut one worker during compute or upload under sufficient spare capacity | Record interruption, replacement start and delivery separately. Apply the exact 90 s recovery rule. |
| V08 | P1b · operations | Wake from suspend with delayed renewal and wall-clock rollback | No stale deadline extension. Reconcile before resuming. Publish grant revisions and stop trace. |
| V09 | P2 · storage | Cut a domain during 6+3 repair and remove recovery metadata | Require 9/9 for healthy, 6–8 degraded, fewer than six unavailable per stripe. Verify authorized restore, including key loss. |
| V10 | P2 · federation | First submission reply lost, alternate group reachable | Original group remains home. No automatic second admission. Show pending status until resolved. |
| V11 | P1b · membership | Race two joins with one invite. Replay the consumed code from another identity and boot. | Exactly one durably enrolled principal. All repeats denied or same authenticated decision. No added role. |
| V12 | P1b · security | Revoke a running member before and after key redemption while cutting its link. | Deny fresh grants, renewal, permits, stage, validation and replay. Record uncertain exposure, residual lease and confirmed local stop. |
| V13 | P1a/b · operations | Exhaust coordinator, worker journal and store disks independently before grant, claim, stage, publication and checkpoint. | No launch on ambiguous claim. No false success, lost pin or silent release of budget. Freeze admission on uncertain writes and reconcile after recovery. |
| V14 | P1b · key custodian | Replay permit for another object, purpose, key version, boot, scope or expiry. Lose custodian. | Deny release on any mismatch or offline uncertainty. No raw keys in events. Preserve the same authorized envelope on a valid retry. |
| V15 | P1b · data | Worker encrypts result. Replace its envelope or delete recovery material. Rotate owner key. | Missing or swapped envelopes block release. Authorized restore works from correctly bound backup. Verify refusal and recovery. |
| V16 | P1b · model | Force cold cache. Interrupt a licensed bundle fetch. Serve an altered file or stale cache. | Resume verified chunks only. Record actual graph and all resources. No unauthenticated external downloads or unapproved reroute. |
| V17 | P1b · client | Trace co-located store, then move store to another hop. Exhaust quota during retry. | Only one debit per hop and separate endpoint accounting. Stop before exceeding authorized cumulative use. Record refusal. |
| V18 | P1c · validation | Inject numerical mismatch, change boot, request new job. Rerun independent clean panel and bad controls. | Automatic provider quarantine persists. No claims on that tuple. Readmission requires independent sign-off, new epoch and passing clean and negative panels. |
| V19 | Before personal data · privacy | Try unapproved input class, operator, country or expired processing record. | Deny before disclosing data or associated identifiers. Verify approval, purpose, scope, expiry, deletion and incident process. |
| V20 | P1d · product | Run full replay, 214 rows, 100/10,000 rows, late single, failed baseline and clustered repeats. | Trusted direct only when permitted. Preserve mandatory replay. Enforce margin, correct denominator, frozen deadline and session-level scoring. |

## Log format and time screens

See [Trial protocol](../Trial-Protocol.md) and [Pilot controls](../Pilot-Controls.md). Use the header of [Trial-Template.csv](Trial-Template.csv) unchanged. The 2.0 log is missing required fields. Never make up session IDs to convert an earlier run.

- Use trial = primary, comparison, recovery or clean. Assign a unique cell per profile, workload size, fixed target time and experimental condition. Use only one preregistered primary cell per file. Set session to the actual independent experimental unit and block to the matched run identifier within it. Keep planned and executed runs together. Separate missing rows from recorded failures.
- Fill profile, environment_hash, build_hash, input_hash and quality_hash consistently. For a clean panel the input hash identifies the frozen suite manifest with a separate seed and case index for each session. Store actual evidence in a protected location. Record expected_rows and deadline_s on every row. Changing either inside a cell is an error.
- Primary and comparison blocks require single, static and candidate. The local arm is optional. Recovery and clean use candidate only with a distinct session for each observation. Use ok, failed, rejected, timeout or disputed. Only adjudicated clean tests may use false_dispute. Set hard_breaches to an explicit nonnegative count on every row. Record missing evidence as a blocker.
- For each successful non-recovery run enter elapsed_s and verified_rows equal to the target under the stated policy. For a successful recovery enter interruption_to_start_s. Keep failed run costs in the raw log. Record total transfer_bytes, summed worker_s, check_s, energy_wh with energy_source, cost_chf and a short redacted note. Unknown optional metrics stay blank with an explanation.
- The statistical screen reads elapsed seconds, acceptance, declared safety breaches and timing. Confirm input and build provenance, days, thermal independence, unreported exclusions and source manifests manually. An incomplete required arm set cannot support promotion. A delivery-only result is never a speed claim.
- Run `python3 evidence/score-trial.py my-trial.csv` from the package directory. Treat untrusted text as data when importing CSV into other programs. No live observations are supplied.

## Limits of the finite model

[check-transitions.py](check-transitions.py) explores one job with at most two authorized generations on distinct workers, separate connection and reboot bits, abstract expiry, pin state and a single root. A committed fence permits a replacement while the prior worker still runs offline. The old worker has no remaining authority. Every reachable running worker is checked for termination on its own expiry, including after cancellation, publication or uncertain restore.

There is no autonomous passage of time in this model. Local deadline events must occur, and real supervisors must actually stop a process. The model assumes durable guards and authentic evidence. It proves no real-time, physical safety, isolation, key secrecy or consensus property. It does not replace the live test matrix.
