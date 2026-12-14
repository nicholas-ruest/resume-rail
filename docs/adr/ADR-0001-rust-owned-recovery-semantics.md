# ADR-0001: Rust-owned recovery semantics

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

A TypeScript domain core, a mixed core, and Rust/WASM were considered.

## Decision

Keep every trace rule, effect decision, benchmark, and export in Rust; TypeScript renders typed output.

## Tradeoffs and consequences

Rust/WASM prevents browser and native behavior from drifting; it increases build complexity.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

All recovery fixtures run through rr-app-core and rr-wasm; TypeScript contains no frontier rule.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

