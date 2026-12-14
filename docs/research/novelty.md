# Novelty search and claim boundary

Search date: 2026-12-13 America/Toronto.

## Exact searches

- GitHub repository index: `agent session recovery receipts` → zero exact repository results.
- GitHub repository index: `safe resume frontier AI agent` → zero exact repository results.
- GitHub repository index: `read set revalidation workflow resume` → zero exact repository results.
- npm registry: `agent session recovery` → AgentDock, AgentRun, Anthropic Agent SDK, DeepSeek session persistence/checkpoint packages, and adjacent ACP packages.
- The same-day Enterprise Open-Source Radar checked 308 search-discovered repositories and 42 releases; its relevant primary boundaries were Copilot SDK, Amplifier, PilotSwarm, SimpleChat, TinyTroupe, workerd, and NVIDIA Elements.
- Official release comparisons inspected Copilot SDK `v2.0.13-preview.3`, TinyTroupe `v0.9.0`, NVIDIA Elements Code `2.4.7`, and workerd `v1.20261211.1` plus the npm-published `1.20261210.1` runtime.

## Closest prior art

- Copilot SDK, Amplifier, PilotSwarm, AgentDock, AgentRun, LangGraph-style checkpointing, Temporal-style durable workflow replay, and DeepSeek session checkpoint/persistence packages recover conversations or durable execution state.
- TinyTroupe `0.9.0` contributes the newly separated proposal → sampled realization → optional semantic verification mechanism, not a recovery frontier.
- Dream Machine identifies the read-set gap: Git protects merge writes but not inputs read during evaluation.

The evidence review did not find an existing product or open-source implementation that combines proposal/realization separation, per-mutation effect receipts, read-set digest revalidation, session-scoped root trust, and the earliest topologically valid continuation boundary in one browser recovery workflow. This is a bounded search result, not a universal negative or patent opinion.

## Defensible claim

Resume Rail is a new implementation of an **effect-aware safe-resume frontier** for bounded AI-agent traces. It does not claim to have invented session recovery, durable execution, checkpointing, receipts, dependency graphs, or semantic verification. It cannot establish that every external effect was observed and therefore abstains when evidence is absent or ambiguous.

## Fresh method provenance

TinyTroupe `0.9.0` was published 2026-12-12T23:59:40Z under MIT at commit `8449140d1fef6be67660baff49eb4f68dead0782`. The technical delta separates action proposals from sampled-choice realization, preserves population probability mass and cohort eligibility, and adds optional semantic verification with bounded repairs. Independent implementations were not found in the bounded same-day GitHub/npm searches. Resume Rail implements the mechanism from that release boundary in `rr-proposals` and `rr-frontier-mechanism`, changes the user-visible frontier selection, and benchmarks it against a naive last-label baseline on disjoint fixtures.

