![Mesh-Net — a private lab for shared compute: compare, replay, verify](assets/mesh-net-hero.webp)

# Mesh-Net

Mesh-Net is a Rust feasibility build for **private, consent-based resource sharing**. Its first question is deliberately small: *for this batch, does borrowing another machine beat the best eligible single host?* It can compare choices, replay a synthetic fleet, and run an exact integer fixture on **one Linux x86-64 machine**. It cannot send work to other computers yet.

**Planning the next build?** [Start with the roadmap](ROADMAP.md) for the next three tasks, the current status of every slice and the acceptance evidence each one needs. The [complete reviewed v2.1 plan](docs/plan/v2.1/README.md), [offline calculator](docs/plan/v2.1/Resource-Mesh-Calculator-v2.1.html) and [live-gate ledger](docs/roadmap/gate-ledger.csv) are included here. No separate download is required to run the reference checks after cloning.

| Working entry point | What it does today |
|---|---|
| `plan` | Ranks trusted direct, checked local, single peer, and bounded peer subsets under the reviewed v2.1 assumptions. No data upload. |
| `replay` | Runs four scheduling policies against the same synthetic arrivals, capacity, link and outages. Emits decisions, failed-attempt use, time-to-result and on-time goodput as JSON. |
| `fixture` / `get` | Runs only the built-in 10,003-row integer job, encrypts its output, verifies the ordered bytes against the fixed oracle, publishes at most one result, then lets a separate CLI process read it. |

**Not a production agent.** No background service, listener, automatic device enrolment, GPU inference, public marketplace or arbitrary remote code. Planning a LAB3 scenario does not turn on hardware. Neither illustrative timing nor same-machine tests qualify a physical pilot.

## Try it

Use a supported Rust installation with the toolchain in `rust-toolchain.toml`; Cargo fetches the pinned build dependencies on the first build. The local worker requires unprivileged Linux x86-64, procfs and seccomp. Run from the project root.

```sh
cargo build --locked
./target/debug/mesh-net plan owner
./target/debug/mesh-net plan lab3
./target/debug/mesh-net replay examples/loss-burst.json
```

For a real, synthetic-only fixture, choose a **new** state directory on a local filesystem. `init` refuses to overwrite an old directory. The explicit flag approves only one fixed foreground computation. Nothing is shared.

```sh
state="$(mktemp -d)/state"
./target/debug/mesh-net init "$state"
./target/debug/mesh-net fixture "$state" first --allow-synthetic-fixture
./target/debug/mesh-net status "$state" first
./target/debug/mesh-net get "$state" first | sha256sum
```

The reader should print `281d8274ca8edd959eb8070cf03159bc03d16b9349af8d485975d277d7f2178d`. The output contains 80,024 bytes (10,003 ordered pairs of little-endian u32 values); the value sum is **297,261,257**. Repeating the same ID inspects or reconciles the existing decision, rather than executing the same attempt again.

Use `pause STATE` to fence future admissions and cancel nonterminal jobs, `resume STATE` to allow future one-shot requests, and `cancel STATE JOB` to cancel a particular nonterminal job. A terminal publication cannot be undone by cancel. `reader_health` and `worker_release_recorded` are reported separately from the durable decision.

## Read the choices

- **LAB3**: one CPU and two GPUs, 80 Mbps, warm caches and a 2% reference check. The model estimates **685.56 s** for the split and **1,380 s** for one GPU. The fixed split ties the subset planner in this simple case. These are not measurements.
- **Full replay**: `plan full` selects the 5,000 s trusted direct run when approved. `plan mandatory` holds production rather than silently dropping independent assurance.
- **Marginal gains**: `plan boundary` keeps 214 rows local with a 10% switching margin. `plan cold` includes each missing 400 MB copy over the same 10 Mbps path and selects one CPU plus two GPUs instead of four.
- **Custom scenarios**: `plan --file SCENARIO.json` accepts a bounded JSON object with the field names in [the scenario contract](docs/architecture.md). Allowance is MiB, link is decimal Mbps, and transfer size is bytes. All peer counts in a scenario are assumed externally authorized.

## Test and reproduce

```sh
cargo fmt --all --check
cargo test --workspace --locked
cargo test --workspace --locked --features fault-injection
python3 tools/replay_cohort.py --binary target/debug/mesh-net --seed-start 100 --count 30 --output cohort.jsonl
```

The test-only build can deliberately stop at five durable boundaries. Do not enable that feature in ordinary builds. From a clean clone, verify the plan links and digests, run the original v2.1 model/controls/fixture/trial-scorer checks (Python 3.10+, Node.js 18+), then compare the Rust planner with the included scenario data:

```sh
python3 tools/check_plan.py
python3 docs/plan/v2.1/run-checks.py
cargo build --locked
python3 tools/compare_reference.py
```

The comparison still accepts an optional path to the original v2.1 ZIP. The [provenance record](docs/plan/v2.1/Provenance.md) identifies both editions and their checksums.

[Implementation and contracts](docs/architecture.md) · [Tests and release gates](docs/evidence.md) · [Security boundaries](SECURITY.md)

The next release decision requires tests on approved Linux hosts: signed fixture packaging, enforced device-wide caps and backup/recovery first; authenticated two-host key delivery and an independent read second. A GPU model and its operators must be qualified separately. No physical device, private dataset, or network spending is authorized by this repository.
