# ADR-0020: Dream Machine read and write sets are separate

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

A single changed-files list was rejected.

## Decision

Normalize readSet and writeSet independently so clean merges cannot hide stale inputs.

## Tradeoffs and consequences

Importers must carry both sets.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

The adapter rejects missing read evidence and the UI explains read revalidation.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

