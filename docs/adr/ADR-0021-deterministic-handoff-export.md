# ADR-0021: Deterministic handoff export

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Free-form prose handoffs and timestamps were rejected.

## Decision

Export the selected action, frontier, roots, and current digests with a SHA-256 body hash.

## Tradeoffs and consequences

Identical inputs yield identical exports; recency is external evidence.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

rr-handoff and rr-replay prove stable serialization.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

