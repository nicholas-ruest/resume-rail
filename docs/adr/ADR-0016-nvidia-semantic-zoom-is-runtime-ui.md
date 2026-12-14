# ADR-0016: NVIDIA semantic zoom is runtime UI

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

A home-grown zoom imitation and decorative dependency were rejected.

## Decision

Render overview, rail, and receipt detail through real nv-viewport detail sets.

## Tradeoffs and consequences

The app inherits a web-component runtime and its browser support surface.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

The production bundle imports viewport, detailset, and zoom-range definitions.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

