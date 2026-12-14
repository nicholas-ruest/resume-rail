# ADR-0014: Three-company enterprise composition

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Counting two Microsoft projects as two organizations was rejected.

## Decision

Microsoft, NVIDIA, and Cloudflare each own a materially exercised boundary.

## Tradeoffs and consequences

The product carries three pins and their failure probes.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

Integration cards and inventory bind revision, role, success, rejection, and lost capability.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

