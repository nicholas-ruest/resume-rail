# ADR-0007: Read dependencies are revalidated

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Git write-set cleanliness alone and timestamps were rejected.

## Decision

Captured and current resource digests must match before a dependent step can resume.

## Tradeoffs and consequences

Digest collection is extra work; stale assumptions become visible.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

rr-resources and rr-frontier stop on any changed resource.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

