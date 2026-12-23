# Slice evidence / decision record

Use this form for each approved experiment, then update the matching row in [gate-ledger.csv](gate-ledger.csv). The [acceptance matrix](../plan/v2.1/evidence/Acceptance.md) is the source of exact requirements. Raw evidence can be private: commit only a public-safe summary and nonsecret reference. **Never put keys, reusable capabilities, IP addresses, unique device IDs, customer data, unredacted logs or signed consent forms in a public issue, commit or attachment.**

| Field | Record before testing unless noted |
|---|---|
| Contract and scope | Plan version, slice, gate ID(s), applicable requirement, exact data class and allowed roles. Explicitly separate synthetic checks, process tests, and physical trials. |
| Owners and authorization | Responsible role, independent reviewer role, approved scope/expiry and restricted record reference (not identities or secrets). |
| Reproducibility | Commit, immutable build/bundle/config digests, environment class, role layout, policy version, fixture/reference digest, command, seed, declared workload and reserved limits. |
| Preregistered comparison | Expected outcome and threshold, comparator and objective vs hard timeout, run list, independence/thermal controls, arm order, stopping rules and missing-data policy. |
| Observed result | Actual unit, scope and measurement; independent reader/stop, terminal state and health where relevant. Separate failed/late/rejected work and unresolved exposure. Record surprises and exclusions *after* the run. |
| Artifacts | Restricted log/evidence reference, digest and retention; redacted summary and limitations suitable for publication. |
| Decision and expiry | PASS / FAIL / BLOCKED / UNRUN / EXCLUDED per original definition; accountable reviewer, date, follow-up, next allowed action and requalification triggers. |

For the [actual trial protocol](../plan/v2.1/Trial-Protocol.md) use the [unmodified CSV header](../plan/v2.1/evidence/Trial-Template.csv). Keep unknown optional data blank with a reason. Never fabricate run or session IDs. When a new status is evidence-backed update its public row, current evidence and the roadmap together. A dated PASS belongs to that specific scope; it is not blanket permission to enroll devices.
