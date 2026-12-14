# ADR-0011: Probability mass is preserved

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

First-choice selection and hidden heuristics were rejected.

## Decision

Proposal generation assigns explicit mass and realization renormalizes only eligible choices.

## Tradeoffs and consequences

Probabilities are authored mechanism weights, not calibrated human likelihoods.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

rr-proposals proves mass equals one; frontier-mechanism renormalizes.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

