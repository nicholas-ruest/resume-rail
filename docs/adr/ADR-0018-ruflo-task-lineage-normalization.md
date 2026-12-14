# ADR-0018: Ruflo task lineage normalization

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Treating chat text as task state was rejected.

## Decision

Require taskId and event to connect workflow state to a recovery step.

## Tradeoffs and consequences

Ruflo-free traces lose workflow lineage but core traces remain importable.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

The adapter has success and missing-event rejection paths.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

