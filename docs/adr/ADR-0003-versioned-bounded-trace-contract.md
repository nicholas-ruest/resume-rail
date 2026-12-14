# ADR-0003: Versioned bounded trace contract

- Status: Accepted
- Date: 2026-12-13
- Context: Resume Rail must recover interrupted agent work without replaying effects or trusting stale state. This decision governs an executed product boundary and maps to the crate and test inventory.

## Considered alternatives

Loose event arrays and provider-specific documents were considered.

## Decision

Accept only trace/v1 with explicit sources, roots, steps, resources, and receipts.

## Tradeoffs and consequences

Adapters must normalize first, but every decision receives one stable contract.

## Interfaces and invariants

Inputs remain versioned and bounded. Observed, authored, inferred, and selected states are not collapsed. A rejection preserves the last accepted state, and no adapter may widen authorization.

## Validation evidence

rr-session-intake rejects unknown versions and duplicate step identities.

## Acceptance criteria and non-claims

The fixed validation command must exercise this decision and fail closed on drift. This ADR does not prove that unobserved external effects are safe, that every provider trace is complete, or that a recovery recommendation should run without human review.

