# First executable slice • reviewed design v2.1

This file describes the implemented local prototype. For the **target** architecture and delivery sequence, see the [reviewed design](plan/v2.1/Architecture.md) and [build roadmap](../ROADMAP.md).

## Decision boundaries

The public source contains a clean Rust implementation and synthetic examples, not the user's raw design archive. Phase 0 builds measurements and attempts to reject unnecessary distribution. Phase 1a isolates a tiny, local fixture. No HTTP endpoint or LAN enrollment exists in this revision.

| Crate | Responsibility |
|---|---|
| mesh-core | Validate the bounded scenario; enumerate allowed CPU/GPU counts; select a route; independently check ordered fixture bytes. |
| mesh-sim | Replay the identical trace through local, best available single, static and subset policies. No host or network I/O. |
| mesh-local | Owner-only artifacts, separate SQLite journals, process stop, verification and publication on one machine. |
| mesh-cli | Bounded JSON input and explicit offline commands. No deserialized functions, user commands or listening sockets. |

## Placement calculation

The production default preflight exposes no peers; the calculator is not permission. A custom `Scenario` accepts:

* `rows, cpus, gpus, cold, trusted`: rows, authorized worker counts, number of cold GPUs, and whether trusted direct alone meets the contract.
* `cpu_rate, gpu_rate, reference_rate, sample_pct, margin_pct, waste_pct`: rates in rows/s and percentages (percentage points). Reference rows are rounded up; a trusted direct run does not also charge itself for verification.
* `mbps, model_mb, bytes_per_row, extra_bytes_per_row, remaining_mib, setup_s, queue_s`: effective shared link, cold MB per GPU, application traffic per row (including other paths), remaining quota, and modeled non-work delays.
* `cpu_w, gpu_w, client_w, reference_w, electricity_chf_kwh, cpu_chf_h, gpu_chf_h, egress_chf_gb`: stated power and hypothetical fee parameters. A private group has no usage fee.

The sum of worker rates applies **only** to divisible independent rows. The model charges bytes for each selected cold GPU, shared-link transfer time and trusted verification. Compare best eligible local, best eligible single, and best split. A split must save at least 10% against the single route by default; a remote single must clear the local margin. Changing the margin is explicit. Mandatory full replay is for qualification, not a weaker production substitution.

## Trace replay

Each trace contains `schema:1`, a scenario, bounded `jobs` with arrival time, row count and delivery objective, and `outages` with worker index, offline and online times. IDs enumerate CPUs then GPUs. One tenant, ≤8 workers and ≤128 jobs. A completion after its objective remains a recorded late completion. Unknown fields or out-of-range inputs reject the whole trace.

The event engine reserves actual simultaneous slots. Input and output transfers share one work-conserving fluid link; equal shares are recalculated whenever flows start or finish. Half the application bytes travel in each direction. Model downloads are additional input traffic. Warm cache survives a modeled connection loss. Worker loss interrupts its whole attempt; elapsed work and transferred bytes remain charged. At most three attempts start per job. One reference resource queues checks; local compute competes with that resource. Ties resolve by stored input order and a withdrawal beats a simultaneous completion. States are modeled, not actual security proofs. Global trace byte reservation is conservative; per-host rolling windows are a future requirement.

The adaptive strategy compares currently free slots with a bounded wait for currently busy online workers, using observed remaining service and the current link share. It cannot inspect future arrivals, withdrawals or service noise. This avoids blocking the verifier with a long local fallback while a faster pool is about to become available; it is not an optimum. Static uses the predeclared entire fleet. This first engine does not simulate every proposed protocol message, service outages, hardware tail distribution or peer-to-peer topology. It does not prove the value of learning, speculation or a marketplace.

## Local run

`init` creates a new 0700 state directory, key and two journals. `fixture` acquires one local file lock and grants a five-second suspend-aware lease bound to the Linux boot. The worker ledger durably records the claim **before** spawn. The fixed worker produces ordered little-endian records. An exclusive encrypted object is synced and reopened before staging.

```text
GRANTED -> STAGED -> PUBLISHED    (or no published result)
     |         |
     +---------+-> CANCELLED / FAILED
     |
     +-----------> UNKNOWN on ambiguous process restart
```

Staging must commit before compute expiry. A timely stage has its own 120-second verification deadline; it cannot restart computation. Verify the stored object and all rows plus sum and the pinned digest before one publication decision. Cancel/pause and publish serialize on the authority journal. A subsequent reader reopens and checks the actual bytes. Missing storage changes health, not the previously published decision. Replaying an ambiguous GRANTED job never creates a new attempt; a missing release receipt blocks admission. No multi-host retry or migration is silently substituted.
