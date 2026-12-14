# 2026-12-13 relevance and rotation selection

## Winner

Resume Rail serves builders who must recover an interrupted AI-agent session after partial file, Git, browser, or provider effects. The recurring decision is not merely “can the chat resume?” but “which exact action can run next without duplicating a mutation or trusting a stale read?” Existing session history, Git status, provider logs, and receipts do not calculate one effect-aware continuation boundary.

The concrete action is a deterministic resume handoff or explicit abstention. This matters now because:

1. Microsoft Copilot SDK `2.0.13-preview.3` (2026-12-13) added session-scoped directory trust, MCP deadlines, compaction behavior, and attempt indexes.
2. TinyTroupe `0.9.0` (2026-12-12) separated proposal generation from sampled realization and bounded semantic verification.
3. Microsoft Amplifier `0.143.11` (2026-12-13) added post-update conversation recovery and frozen delivery plans.
4. PilotSwarm `0.8.25` (2026-12-12) added live-work probing before declaring turn loss.
5. Current Core Memory evidence records concrete read-set drift and persistent evaluator-state failures.
6. Two consecutive scheduled builds on 2026-12-11 and 2026-12-12 lost the implementation phase entirely, proving continuity is a current operator pain.

## Fixed relevance scores

| Candidate | Current work /30 | Pain /20 | Repeat /15 | Differentiated /15 | Integration /10 | Feasibility /10 | Total |
|---|---:|---:|---:|---:|---:|---:|---:|
| Resume Rail | 28 | 18 | 14 | 14 | 10 | 8 | **92** |
| Kernel Harbor, GPU-kernel campaign evidence explorer | 21 | 18 | 11 | 14 | 10 | 6 | 80 |
| Locality Lens, global-prior/local-residual qualification studio | 22 | 17 | 11 | 15 | 8 | 5 | 78 |

## Composition scores

Weights are customer value 25, originality 20, natural composition 20, feasibility 15, visual experience 10, and demonstrability 10.

| Candidate | Value | Originality | Composition | Feasibility | Visual | Demo | Total |
|---|---:|---:|---:|---:|---:|---:|---:|
| Resume Rail | 24 | 17 | 19 | 13 | 8 | 8 | **89** |
| Kernel Harbor | 20 | 18 | 19 | 8 | 9 | 7 | 81 |
| Locality Lens | 21 | 18 | 15 | 6 | 9 | 6 | 75 |

## Enterprise discovery

The bounded discovery reviewed 15 license-confirmed candidates across IBM, Microsoft, AWS, Cloudflare, NVIDIA, Apple, Mozilla, Netflix, Uber, Google, Meta/React, Apache, Red Hat, and Databricks. Primary GitHub repository/release APIs were checked on 2026-12-13. Cooldown projects could be evaluated but not selected.

| Candidate | Organization | License | Decision |
|---|---|---|---|
| SWE-Kernel-Bench | IBM | Apache-2.0 | Strong same-day benchmark, wrong current user workflow |
| Copilot SDK | Microsoft | MIT | Selected resume evidence boundary |
| TinyTroupe | Microsoft | MIT | Selected fresh mechanism; same company quota as Copilot |
| AWS Emulator | AWS | CC0-1.0 | Useful cloud fidelity, not indispensable |
| workerd | Cloudflare | Apache-2.0 | Selected pinned observable runtime |
| Elements | NVIDIA | Apache-2.0 | Selected semantic zoom runtime |
| swift-nio | Apple | Apache-2.0 | Maintained but no natural browser role |
| PDF.js | Mozilla | Apache-2.0 | On cooldown and no trace-PDF requirement |
| Conductor | Netflix | Apache-2.0 | Repository boundary stale and overlaps orchestration |
| H3 | Uber | Apache-2.0 | On cooldown and spatial indexing is forced |
| FlatBuffers | Google | Apache-2.0 | On cooldown; JSON contract is smaller and inspectable |
| React | Meta/React | MIT | On cooldown; vanilla typed presentation is sufficient |
| Arrow Rust | Apache | Apache-2.0 | On cooldown and columnar data is unnecessary |
| vscode-yaml | Red Hat | MIT | Maintained but not a runtime capability |
| MLflow | Databricks | Apache-2.0 | Current repository identity is not the active upstream boundary |

## Ruvnet discovery

Eight official families were checked: `ruflo`, `metaharness`, `dream-machine`, `rvm`, `RuView`, `ruqu`, `RuLake`, and `LatentMesh`. `rvm` and `ruqu` had no GitHub-detected license at selection time; `RuLake` returned `NOASSERTION`; RuView and LatentMesh were license-compatible but not naturally indispensable. The three selected MIT repositories map directly to workflow events, evaluator receipts, and read/write evidence. Cooldown projects RuVector, ruv-FANN, sublinear-time-solver, RuField, Midstream, WorldGraph, ruv-drone, ruGraph, and AgenticOW were excluded.

## Independent architect challenge

The reviewer narrowed novelty to an effect-aware safe-resume frontier and rejected any generic “first session recovery” claim. It also required Microsoft to count as one organization, NVIDIA to control real runtime semantic zoom, and workerd to prove observable restart and failure semantics. Those corrections are implemented in the inventories and gates.

