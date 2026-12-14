# 🚉 Resume Rail

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

**Resume interrupted AI work without replaying mutations or trusting stale inputs.**

Resume Rail is for builders and operators who return to a long Codex, Copilot, Ruflo, or harness session after a crash, timeout, compaction, provider failure, or manual interruption. Import a bounded trace, compare planned actions with observed effects, revalidate every resource the session read, and export the earliest defensible continuation—or an explicit abstention.

It is a local-first Rust/WASM product, not a monitor or workflow admin console. The primary journey is import → inspect the animated effect rail → verify the safe frontier → copy a deterministic handoff. Failed input preserves the last accepted trace.

![Intent and effect braid](assets/intent-effect.svg)

## Technology

Resume Rail uses Rust and WebAssembly for deterministic analysis, NVIDIA Elements for the semantic-zoom interface, and a pinned workerd isolate for local serving and restart qualification. Its import adapters understand evidence emitted by Copilot SDK, Ruflo, MetaHarness, and Dream Machine workflows; TinyTroupe's proposal/sampling boundary informs the recovery mechanism described below.

Exact source pins, licenses, adapter locations, rejection cases, and executable qualification evidence are recorded in [`evidence/integration-inventory.json`](evidence/integration-inventory.json).

## What the product shows

![Safe frontier](assets/frontier.svg)

The rail separates four things that normal session history often collapses:

1. authored intent;
2. observed step state;
3. mutation effects bound to receipts;
4. resource reads rechecked against current digests.

The selected frontier is the first incomplete step whose dependencies are complete, whose predecessor mutations have confirmed receipts, whose resources have not drifted, and whose working directory remains inside its captured trust scope. Any cycle, unknown dependency, ambiguous mutation, missing receipt, stale read, or changed trust root causes abstention.

![Read-set revalidation](assets/readset.svg)

## Fresh frontier mechanism and measured ablation

TinyTroupe `0.9.0` was released on 2026-12-12 and materially separated action proposals from sampled-choice realization, with optional semantic verification and bounded repair. Resume Rail implements that newly released boundary in Rust for recovery actions:

- create an explicit probability-preserving proposal set (`resume_at`, `verify_first`, `abstain`);
- filter eligibility without losing the original authored mass;
- deterministically sample the remaining mass for replayable evidence;
- let the verifier repair only an impossible action label to `verify_first`—never invent an effect or receipt.

![Proposal sampling](assets/sampling.svg)

Pre-registration froze 12 calibration fixtures and 36 disjoint held-out fixtures. The naive baseline resumes after the latest planned/completed label. The candidate had to produce zero duplicate-mutation recommendations, zero stale-read continuations, at least 90% supported frontier accuracy, 100% abstention on four declared ambiguous cases, deterministic export, and at least +25 percentage points over baseline.

| Result | Baseline | Candidate |
|---|---:|---:|
| Correct supported or ambiguous decision | 8 / 36 (22.2%) | 36 / 36 (100%) |
| Gain | — | +77.8 points |
| Duplicate mutation recommendations | not bounded | 0 |
| Stale-read continuations | not bounded | 0 |
| Ambiguous cases abstained | not explicit | 4 / 4 |

These are authored synthetic mechanism fixtures. They do not establish the completeness of arbitrary logs, the truth of unobserved external state, general agent reliability, or safety to execute a handoff without review.

## Architecture

```mermaid
flowchart LR
  P[Copilot / Ruflo / MetaHarness / Dream Machine] --> A[Anti-corruption adapters]
  A --> I[Bounded session intake]
  I --> R[Resource identity + receipt book]
  R --> G[Dependency graph + trust scope]
  G --> F[TinyTroupe-derived proposal / sample / verify]
  F --> S[Effect-safe resume frontier]
  S --> W[Rust/WASM typed analysis]
  W --> N[NVIDIA semantic-zoom rail]
  S --> H[Deterministic handoff + receipt]
```

Rust owns domain models, parsing, validation, dependency ordering, digest drift, receipts, trust, frontier selection, proposal realization, benchmark, provenance, integrations, and export. TypeScript owns presentation, browser events, accessibility, and thin WASM transport. There is no TypeScript semantic fallback.

The Rust workspace is split into focused first-party components. Component metadata is available in [`evidence/crate-inventory.json`](evidence/crate-inventory.json), domain boundaries are documented in [`docs/domain/contexts.md`](docs/domain/contexts.md), and architecture decisions live in [`docs/adr`](docs/adr).

## Setup and fixed verification

Requirements: Rust 1.99.1, Node 22+, npm 10+, `wasm-pack` 0.15.1, `cargo-audit`, `xmllint`, `rg`, and Chromium for browser tests.

```bash
npm ci
scripts/validate.sh
```

For development:

```bash
npm run dev
```

For the pinned Cloudflare runtime:

```bash
npm run build
npm run workerd
# open http://127.0.0.1:8787/index.html
```

## Real product views

Desktop and mobile captures are produced from the production bundle by the browser gate:

![Desktop product workflow](evidence/screenshots/desktop.png)

![Mobile product workflow](evidence/screenshots/mobile.png)

## State, provenance, and security

- Imports are capped before and after parsing; duplicate identities and unsupported versions fail closed.
- No trace is uploaded and no analytics endpoint exists. Browser state is memory-only unless the user copies a handoff.
- Observed, authored, inferred, and selected data remain separate. A receipt proves which bytes and frontier were evaluated, not whether an external provider told the truth.
- Failed input preserves the last accepted trace. WASM failure never activates TypeScript domain logic.
- Paths remain inside a captured session trust scope. This is not sandboxing, authorization, malware scanning, or a guarantee that a referenced file is benign.

## Limits and non-claims

- The demo and benchmark use authored traces; no arbitrary provider coverage is claimed.
- An absent receipt can mean unobserved success, failure, or no execution. Resume Rail abstains.
- SHA-256 binds representations; it does not prove the meaning, correctness, or recency of source data.
- Semantic verification is bounded to declared trace invariants and cannot observe every external side effect.
- The workerd integration qualifies a local pinned runtime, not a deployed Cloudflare service.
- Resume Rail is not a transaction coordinator, backup system, policy engine, agent supervisor, or safety certification.

## License

Resume Rail is licensed under the [MIT License](LICENSE). This covers its first-party source, documentation, UI, metadata, and generated release artifacts. Third-party dependencies retain their original licenses and notices. Copyright © 2026 Nicholas Ruest.

