# ADR-0013: Disjoint calibration and held-out fixtures

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Tuning on evaluation cases and narrative examples were rejected.

## Decision

Use 12 calibration fixtures and 36 sealed held-out cases against a fixed baseline.

## Tradeoffs and consequences

Synthetic fixtures establish mechanism behavior only.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

rr-benchmark requires zero duplicate/stale continuation, four ambiguous abstentions, and 25-point gain.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

