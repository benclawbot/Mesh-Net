# Mesh-Net

**Private feasibility lab, revision 2.1.** Compare a single machine with a fixed split and a small pool, under identical workload, assurance, and consent assumptions. Nothing here contacts peers or enables resource sharing. All inputs are synthetic.

```sh
cargo run --locked -- plan lab3
cargo run --locked -- replay examples/loss-burst.json
cargo test --workspace --locked
```

Start with `plan owner` to see the local-only default. The LAB3 scenario assumes separate permission for a CPU, two GPUs, a warm model and an 80 Mbps application path. `plan full` selects an allowed trusted direct run instead of claiming an independent full replay is faster. `plan mandatory` returns a hold, not a weaker result.

The implementation and its release evidence are in development. Placement times, prices, electricity and simulated results are not hardware benchmarks. No public worker registration, cryptocurrency, hidden background work or arbitrary remote execution.
