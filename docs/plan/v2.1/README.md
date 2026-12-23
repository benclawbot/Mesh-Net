# Resource Mesh | Design review and pilot package 2.1

**22 December 2026 · Proposed private pilot.** This is the reviewed design, distinct from the current Rust implementation. For build order and gated progress start with the [repo roadmap](../../../ROADMAP.md); for source integrity and editorial differences see [Provenance](Provenance.md).

Start with a synthetic batch on machines whose owners have agreed to contribute. Measure a single approved GPU, then the same job on a fixed split and an adaptive split. In the warm illustration, a static split already ties the adaptive planner. A second evaluation under changing load must justify extra scheduling complexity.

## Start here

| Decision | File |
|---|---|
| Review the decision, architecture, corrected economics and trial budget | [13-page illustrated report](Resource-Mesh-Review-v2.1.pdf) |
| Trace the follow-up review and the original claims | [19 responses](Revision-2.1.md) · [21 original findings](Challenge-Register.md) · [Historical input digests and technical references](Sources.md) |
| Compare deployments and change assumptions | [Offline calculator](Resource-Mesh-Calculator-v2.1.html) · [Equations and limits](Model.md) · [Scenario outputs](model/scenarios.json) |
| Build the supervisor and data path | [Architecture](Architecture.md) · [Implementation plan](Implementation-Plan.md) · [Owner permissions, key handling, provider qualification and privacy](Pilot-Controls.md) |
| Prepare the experiment | [Trial protocol](Trial-Protocol.md) · [40 acceptance cases](evidence/Acceptance.md) · [Blank CSV log](evidence/Trial-Template.csv) |
| Check the release and understand its limits | [Automated transcript](evidence/Checks.txt) · [Test runner](run-checks.py) · [File digests](SHA256SUMS) |

## Decisions to make before a trial

1. **Inventory.** P1 targets native Linux x86-64 workers. Confirm actual machines, RAM, driver versions, network and reclaim controls. A Windows-only fleet requires a separate supervisor decision.
2. **Consent.** Sharing starts off. The LAB3 example requires one CPU worker, two GPU workers and a dedicated submitter. Its effective 80 Mbps path and 32 GiB allowance require time-limited owner approval per host. Nothing here changes a device setting.
3. **Data.** Keep workloads synthetic. Resolve the scope of legal and operational approvals for metadata and real data. Qualify the complete bundle and the key path before disclosing private input.
4. **Measurement.** Preregister the timing objective, selected hardware, assurance contract and independent sessions. The 22.93 h LAB3 estimate covers three timed arms across 30 sessions. Calibration, instrumentation, failures, recovery, qualification, session spacing and soak add time.

## Use the calculator

Open the HTML file locally with JavaScript enabled. If a preview blocks scripts, download the file and open it in a browser. It is self-contained. Peer counts represent machines that have already passed external checks.

- **Trial · 3 peers** opens on the proposed LAB3 example. **Illustration · 5 peers** uses LAB5. The modeled ratios over one GPU are 2.01× and 3.25× with 2% checks.
- **Full check** allows a qualifying trusted host to finish in 5,000 seconds. **Replay required** excludes that substitution and holds production. Inspect the qualification timings separately.
- **214 rows** excludes trusted direct to isolate the margin. Change the switch saving from 10% to 0% to see why the old model used five peers for 0.028 seconds of savings.
- **Cold · 10 Mbps** and **90.4 MB graph** change model traffic. **Sharing off** offers no peers. Reduce the remaining quota or raise extra bytes per row to test an alternate bottleneck.
- **Original example** reproduces the original aggregate overhead. Inspect each candidate before exporting the scenario as JSON. The audit percentage is a modeling input. A direct trusted run does not have an independent audit.

## Reproduce the checks

Use Python 3.10 or later with Node.js 18 or later on PATH. Run the following from this directory. The test runner uses standard libraries, writes temporary synthetic CSVs and requires no network or accounts.

```sh
python3 run-checks.py
sha256sum --check SHA256SUMS
```

The second command uses GNU coreutils. This public manifest covers every other file in this versioned packet. The [original archive manifest](Original-SHA256SUMS.txt) is preserved separately. The runner compares the saved scenarios with freshly computed results, exercises calculator controls, explores two-worker transitions, checks the exact fixture and tests the scorer. Its transcript names the tested runtime versions. The local controls test is separate from a browser layout and download test.

To collect observations, copy the blank CSV to a separate location. Keep the original evidence and the preregistered run list. Use `python3 evidence/score-trial.py my-trial.csv` to evaluate a populated copy. The old 2.0 log lacks required metadata. Do not invent session labels. A successful time screen alone cannot authorize release.

## Standalone figures

[Private architecture](figures/Architecture.png) · [Workflow and gains](figures/Workflow-and-Gains.png) · [Scaling](figures/Scaling-KPIs.png) · [Worker count](figures/Worker-Count.png) · [Verification](figures/Verification.png) · [Result publication](figures/Result-Publication.png) · [Discovery schedule](figures/Pilot-Schedule.png) · [Promotion tests](figures/Decision-Gates.png) · [Trial budget](figures/Trial-Budget.png) · [Key access and quality](figures/Key-Access.png)

## Scope

The review updates the specification, model and test tools. The archive contains no deployable mesh agent, production key service or measured hardware results. The 40 acceptance cases remain open. The original archive included three superseded graphics and two superseded drafts; their [identities and digests](Provenance.md#historical-inputs) are recorded in this public edition. Current instructions are in the 2.1 documents at the top of this archive.
