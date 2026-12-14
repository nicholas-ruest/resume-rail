# ADR-0017: workerd is an observable preview runtime

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

A CI-only package mention was rejected.

## Decision

Serve the built application through pinned workerd and prove explicit missing-asset failure plus restart recovery.

## Tradeoffs and consequences

The disk service is local preview, not a claim of Cloudflare deployment.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

scripts/workerd-probe.sh performs success, 404, stop, restart, and success.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

