# ADR-0015: Copilot resume evidence adapter

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Copying release notes without executable parsing was rejected.

## Decision

Normalize directoryGranted, logicalRequestId, attempts, deadlines, and compaction evidence from the preview contract.

## Tradeoffs and consequences

The preview schema can evolve and remains isolated behind an adapter.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

The adapter accepts both required fields and rejects missing trust.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

