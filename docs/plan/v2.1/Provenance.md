# Provenance and edition notes

## Which source controls

The dated architecture, implementation plan, model, controls, trial protocol, revision and acceptance matrix here are the reviewed **design contract**. The repository [roadmap](../../../ROADMAP.md) maps it to currently buildable slices. The [implementation evidence](../../evidence.md) explains what the Rust code actually did. Attributed papers, standards and vendor materials are links, not bundled software, model weights, proof of licenses, actual provider execution or legal advice.

| Received v2.1 artifact | SHA-256 | What was verified |
|---|---|---|
| Full review archive | `6168ded4de6e98090077665cfab7bed576c4b0545b4973b51e8eb85243081fa9` | Checked all 40 source-file digests. The [original manifest](Original-SHA256SUMS.txt) is retained unchanged. |
| Separately supplied calculator HTML | `8ef57cf9a71fc04a8fb89227aa9d5993f2b2a2347608d6ceec650ba184171ed7` | Byte-identical to [the included copy](Resource-Mesh-Calculator-v2.1.html) from the archive. Works offline. |
| Separately supplied illustrated review PDF | `bb9a350e378f95b956daf470bb976fb39ff1f70a6df34b77e84cf85999969fad` | Different file encoding/bytes from the archive PDF; all 13 pages of extracted layout text matched. No need to ship a duplicate. |
| [Included archive PDF](Resource-Mesh-Review-v2.1.pdf) | `d760d1464df3e2f6b47678165299e32b15107091c2c101cb3523bd8230bd7e6d` | Both PDFs produced 34,723 bytes under `pdftotext -layout` with SHA-256 `18becf1c651e6339f94e027925d6b7a20986b9ba58f5ec67cb7a1adb79fb5f5f`. This establishes text equivalence, not byte or pixel identity. |

The archive's **35 current project materials** are present: all normative documents, review PDF, ten updated diagrams, references, offline calculator, model, scenario data and synthetic evidence/scoring tools. All except the package README and Sources navigation are byte-for-byte original. Those two editorial changes identify the canonical repo and replace historical links; no gate, equation or threshold was changed. `Original-SHA256SUMS.txt` covers the source archive. [SHA256SUMS](SHA256SUMS) covers the public packet including these editorial changes and this provenance file, excluding itself.

## Historical inputs

The five *pre-review* drafts/graphics below are not instructions for this build. Their material corrections are explained in the [21-challenge register](Challenge-Register.md) and [19 review responses](Revision-2.1.md). They are omitted as files to avoid distributing superseded instructions and ambiguous historical graphics. Their names and original digests preserve traceability to the owner-supplied archive. The **current** decision tables and diagrams are available from the [package index](README.md).

| Original archive path (not shipped) | Original SHA-256 |
|---|---|
| `sources/1000026213.png` | `588f30485607ed0fd51c8bda7a738d52ca555a30ea406e3cc8a38e4be17afe5a` |
| `sources/Resource-Mesh-Architecture.md` | `cab30a65a94d0aad10c4ba71266ed36566ebe8588876808aee28a4265bd9490d` |
| `sources/Resource-Mesh-Implementation-Plan.md` | `966bc31b46f57c46c3384bdc2976175df48cf5bd01bb32dfcb95691dcbadc994` |
| `sources/Resource-Mesh-Scaling-KPIs.png` | `edc1d3551f6c1da65844dc03aa5aa22ca3133d25784be93acb364c3903cc15e2` |
| `sources/Resource-Mesh-Workflow-and-Gains.png` | `1e3ddca3785b2ee0d932f746020791b79ffe41001c1dff680d55b41bfe379577` |

No private archives, actual model/driver binaries, signing keys, recipient lists, credentials, enrolment records, counter samples, live trial observations or host telemetry are included. Digests authenticate consistency with the supplied package, not its author or the correctness of a proposed design.
