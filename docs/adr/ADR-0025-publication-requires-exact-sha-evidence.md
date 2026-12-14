# ADR-0025: Publication requires exact-SHA evidence

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Repository creation before validation and branch-only delivery were rejected.

## Decision

Publish only after clean local gates, default-branch exact-SHA CI, Pages deployment, and anonymous browser verification.

## Tradeoffs and consequences

A complete local application may remain unpublished if any gate fails.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

CI, evidence bundle, SHA comparisons, and live-browser checks form the release receipt.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

