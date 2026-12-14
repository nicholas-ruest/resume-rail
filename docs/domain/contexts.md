# Domain context map

Resume Rail is one product with ten executed bounded contexts. Arrows denote explicit ports; anti-corruption layers translate provider state before it enters the domain.

```text
Copilot/Ruflo/MetaHarness/Dream Machine -> Integration Translation -> Session Intake
Session Intake -> Resource Identity -> Dependency Graph -> Recovery Frontier
Proposal Ledger -> Recovery Frontier <- Realization Evidence <- Effect Receipts
Trust Scope --------^        Recovery Frontier -> Abstention and Handoff
```

## Session Intake (`session-intake`)

- Boundary: owns only session intake decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Session Intake, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `AcceptedTrace`.
- Core invariant: A trace has one version, unique step identities, and bounded resource counts.
- Domain events: TraceSubmitted, TraceAccepted, TraceRejected.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.

## Proposal Ledger (`proposal-ledger`)

- Boundary: owns only proposal ledger decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Proposal Ledger, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `ProposalSet`.
- Core invariant: Proposal mass is explicit; only eligible mass is renormalized.
- Domain events: ProposalMassAssigned, ProposalBecameIneligible.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.

## Realization Evidence (`realization-evidence`)

- Boundary: owns only realization evidence decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Realization Evidence, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `RealizationRecord`.
- Core invariant: A succeeded mutation is never proposed for replay.
- Domain events: StepObserved, MutationAlreadyRealized.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.

## Resource Identity (`resource-identity`)

- Boundary: owns only resource identity decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Resource Identity, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `ResourceSnapshot`.
- Core invariant: Captured and current digests remain separate and identity-stable.
- Domain events: ResourceCaptured, ResourceDrifted.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.

## Effect Receipts (`effect-receipts`)

- Boundary: owns only effect receipts decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Effect Receipts, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `ReceiptBook`.
- Core invariant: A receipt binds one step identity and an effect hash.
- Domain events: ReceiptConfirmed, ReceiptRejected.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.

## Dependency Graph (`dependency-graph`)

- Boundary: owns only dependency graph decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Dependency Graph, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `ExecutionGraph`.
- Core invariant: Every dependency names a known step and the graph is acyclic.
- Domain events: DependencyLinked, CycleDetected.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.

## Trust Scope (`trust-scope`)

- Boundary: owns only trust scope decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Trust Scope, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `DirectoryGrant`.
- Core invariant: Current work stays inside the session-scoped captured root.
- Domain events: TrustCaptured, TrustRevoked.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.

## Recovery Frontier (`recovery-frontier`)

- Boundary: owns only recovery frontier decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Recovery Frontier, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `RecoveryDecision`.
- Core invariant: Every predecessor mutation is receipt-confirmed and every required read is current.
- Domain events: FrontierFound, FrontierUnsupported.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.

## Abstention and Handoff (`abstention-handoff`)

- Boundary: owns only abstention and handoff decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Abstention and Handoff, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `RecoveryHandoff`.
- Core invariant: Unsupported state produces a reasoned abstention; exports replay deterministically.
- Domain events: RecoveryAbstained, HandoffExported.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.

## Integration Translation (`integration-translation`)

- Boundary: owns only integration translation decisions; neighboring contexts communicate through immutable Rust types.
- Ubiquitous language: Integration Translation, accepted state, observed evidence, supported frontier, rejection reason.
- Aggregate root / consistency boundary: `NormalizedEvidenceSet`.
- Core invariant: External schemas cannot bypass the canonical trace or widen authorization.
- Domain events: ProviderEvidenceAccepted, ProviderEvidenceRejected.
- Repository and port contracts: in-memory browser state behind typed Rust functions; export/import crosses only the versioned JSON contract.
- Anti-corruption boundary: provider labels are normalized and bounded before aggregate construction; no source string becomes authority.
- Tests: the named crates carry success/rejection tests and are executed by `scripts/validate.sh`.


