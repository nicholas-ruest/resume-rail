# ADR-0005: Preserve last accepted trace on rejection

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Clearing the workspace and best-effort parsing were rejected.

## Decision

A malformed or unsupported import changes neither the displayed trace nor its handoff.

## Tradeoffs and consequences

Users may need to correct a file manually, but no trusted state is lost.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

The browser import handler assigns only after Rust returns a valid analysis.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

