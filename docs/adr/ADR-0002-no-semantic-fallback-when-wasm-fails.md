# ADR-0002: No semantic fallback when WASM fails

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

A duplicated TypeScript fallback was rejected because it could disagree with Rust.

## Decision

Show a loading or error state and never calculate a frontier in TypeScript.

## Tradeoffs and consequences

Availability is lower if WASM cannot load, but the product never invents an answer.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

Contract drift checks and browser failure tests prove no fallback path.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

