# ADR-0004: Pre-parse and post-parse input bounds

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Streaming unbounded imports and UI-only limits were rejected.

## Decision

Limit imports to 512000 bytes, 200 steps, and 100 resources.

## Tradeoffs and consequences

Very large sessions require deliberate segmentation; memory use stays predictable.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

Session-intake tests and validation inventory enforce all bounds.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

