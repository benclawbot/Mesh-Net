# Basis for the review

**22 December 2026 · Revision 2.1**  
The engineering choices, gates and numerical scenarios in this package are proposals. The following sources establish mechanisms and published artifact metadata. They do not establish that a deployment meets its targets.

## Supplied material

| Key | Input | Review focus |
|---|---|---|
| A | [Resource-Mesh-Architecture.md](Provenance.md#historical-inputs), rev. 1.0 | Authority, fencing, retention, optimization, trust and release scope |
| I | [Resource-Mesh-Implementation-Plan.md](Provenance.md#historical-inputs), rev. 1.1 | All sections 0–16, including protocol, illustrative manifest, planner, platform claims, trials and T01–T20 |
| D | [1000026213.png](Provenance.md#historical-inputs), supplied WebP bytes under the original filename, architecture visual, rev. 1.0 | Job owner, worker, roles, leases, direct data and verification path |
| W | [Resource-Mesh-Workflow-and-Gains.png](Provenance.md#historical-inputs) | Phase plan, 100 and 100,000-row examples, power, cost, cold copies |
| K | [Resource-Mesh-Scaling-KPIs.png](Provenance.md#historical-inputs) | Six scenario charts and assumptions for availability, throughput, latency, energy and optional pricing |

No older demo, runtime, telemetry, production code, hardware or separate file mentioned inside the inputs was used as evidence of implementation. The original archive retained them unchanged; this public edition records their digests in [Provenance](Provenance.md#historical-inputs) rather than redistributing superseded inputs.

## Technical references checked

| Key | Primary reference | What it informs |
|---|---|---|
| S1 | SQLite, [synchronous pragma](https://www.sqlite.org/pragma.html#pragma_synchronous) | WAL with NORMAL can lose acknowledged state under power failure. Use FULL for the proposed journal and test the actual medium. |
| S2 | SQLite, [Write-Ahead Logging, especially §11](https://www.sqlite.org/wal.html) | Local filesystem requirements, checkpoint behavior and WAL-reset correction. Upstream lists 3.51.3 or later and backports 3.50.7 and 3.44.6. Confirm the linked runtime contains the fix, including vendor backports. This is a qualification check, not a recommendation to pin an old branch. |
| S3 | SQLite, [Online Backup API](https://www.sqlite.org/backup.html) | Live database snapshots. Independently protect objects, key material and the rights to recover them. |
| S4 | IETF, [RFC 8949 §4.2](https://www.rfc-editor.org/rfc/rfc8949.html#section-4.2) | Choice of deterministic profile and additional restrictions for signed records. |
| S5 | Protocol Buffers, [Serialization is not canonical](https://protobuf.dev/programming-guides/serialization-not-canonical/) | Distinguish transport encoding from the exact signed bytes. |
| S6 | Ongaro and Ousterhout, [Raft, extended paper](https://raft.github.io/raft.pdf), §§2, 5–8 | Majority availability, non-Byzantine failure assumptions, safe changes and client retries. |
| S7 | Wasmtime, [security](https://docs.wasmtime.dev/security.html) and [ResourceLimiter](https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html) | Guest memory limits do not cover every host allocation. Require OS containment and a tested supervisor. |
| S8 | Linux kernel, [cgroup v2 controls](https://docs.kernel.org/admin-guide/cgroup-v2.html) | CPU, memory and process limits depend on actual delegation, platform and workload behavior. |
| S9 | ONNX Runtime, [execution providers](https://onnxruntime.ai/docs/execution-providers/) and [profiling](https://onnxruntime.ai/docs/performance/tune-performance/profiling-tools.html) | Operators can be assigned by subgraph. Requested accelerator alone cannot establish observed placement. |
| S10 | Ghodsi et al., [Dominant Resource Fairness, NSDI 2011](https://www.usenix.org/conference/nsdi11/dominant-resource-fairness-fair-allocation-multiple-resource-types) | Starting point for weighted allocation. No claim that the proposed heterogeneous policy inherits every property. |
| S11 | Sentence Transformers, [all-MiniLM-L6-v2 model card](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2) and [specific ONNX file at reviewed revision](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/blob/c9745ed1d9f207416be6d2e6f8de32d1f16199bf/onnx/model.onnx) | 384 dimensions, model-card truncation default, pooling recipe, candidate graph size and advertised file digest. Repository card lists Apache-2.0. Review the exact files and applicable licenses before redistribution. |

### Additional primary references for revision 2.1

| Key | Source | Decision supported |
|---|---|---|
| S12 | IETF, [RFC 9180](https://www.rfc-editor.org/rfc/rfc9180.html) | Standard interface for encrypting a content key to a recipient. It does not grant application-layer permission. |
| S13 | Google Tink, [hybrid encryption](https://developers.google.com/tink/hybrid) and [streaming authenticated encryption](https://developers.google.com/tink/encrypt-large-files-or-data-streams) | Established library primitives. Selecting a reviewed, compatible build remains a P0 task. |
| S14 | Swiss FDPIC, [outsourcing of data processing](https://www.edoeb.admin.ch/en/outsourcing-of-data-processing) | Controller responsibility, instructions and processor oversight. |
| S15 | Swiss FDPIC, [data protection impact assessment](https://www.edoeb.admin.ch/en/data-protection-impact-assessment) | High-risk screening and impact assessment. |
| S16 | Swiss FDPIC, [cross-border transfers](https://www.edoeb.admin.ch/en/cross-border-transfer-of-personal-data) | Check destination and applicable safeguards. |
| S17 | EUR-Lex, [General Data Protection Regulation](https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng/) | Assess scope separately under Article 3, processing rules in 5–6 and 9, processor terms in 28, security and incidents in 32–34, impact assessment and consultation in 35–36 and transfers in Chapter V. |

### P0 graph candidate

- Repository `sentence-transformers/all-MiniLM-L6-v2`
- Candidate revision `c9745ed1d9f207416be6d2e6f8de32d1f16199bf`
- Candidate path `onnx/model.onnx`
- Published SHA-256 `6fd5d72fe4589f189f8ebc006442dbb529bb7ce38f8082112682524616046452`
- The file listing gives roughly 90.4 MB for the graph alone. The runtime bundle, tokenizer, preprocessing files and measurements are outstanding. This review checked the listing and did not independently hash the binary. The 400 MB example in the original images remains useful as a separate stress test.
