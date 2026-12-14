# ADR-0012: Verifier repairs labels not effects

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Free-form repair and silent mutation replay were rejected.

## Decision

The bounded verifier may change an impossible resume proposal to verify-first but cannot invent a receipt.

## Tradeoffs and consequences

Some traces abstain instead of being automatically repaired.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

The fresh-mechanism unit test covers the only permitted repair.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

