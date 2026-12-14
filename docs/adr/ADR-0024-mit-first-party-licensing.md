# ADR-0024: MIT first-party licensing

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Mixed first-party licenses were rejected.

## Decision

License every first-party package and artifact under MIT while preserving upstream MIT and Apache-2.0 notices.

## Tradeoffs and consequences

Apache dependencies remain attributed and are not relicensed.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

Cargo workspace, npm package, README, UI footer, and LICENSE agree.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

