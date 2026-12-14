# ADR-0019: MetaHarness evaluator identity normalization

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Reusing stateful evaluator labels was rejected.

## Decision

Bind genome identity to an evaluation digest before using harness evidence.

## Tradeoffs and consequences

A run without a digest cannot advance the frontier.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

The adapter rejects an unbound genome and isolates evaluator evidence.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

