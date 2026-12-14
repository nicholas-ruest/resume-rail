#![forbid(unsafe_code)]

use rr_types::{
    Analysis, EffectReceipt, IntegrationStatus, Metrics, ProviderEvidence, ResourceState, Step,
    StepKind, StepStatus, Trace,
};

#[derive(Clone, Debug)]
pub struct NormalizedEvidenceSet {
    pub statuses: Vec<IntegrationStatus>,
    pub event: IntegrationEvent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntegrationEvent {
    ProviderEvidenceAccepted { count: usize },
    ProviderEvidenceRejected { count: usize },
}

pub fn demo_trace() -> Trace {
    Trace {
        version: 1,
        source: "resume-rail-demo".into(),
        session_id: "session-river-17".into(),
        captured_root: "/workspace/cognitum".into(),
        current_root: "/workspace/cognitum".into(),
        steps: vec![
            Step {
                id: "read-config".into(),
                label: "Read deployment contract".into(),
                kind: StepKind::Read,
                status: StepStatus::Succeeded,
                dependencies: vec![],
                resources: vec!["deploy.toml".into()],
                receipt_id: None,
            },
            Step {
                id: "write-fix".into(),
                label: "Write bounded retry fix".into(),
                kind: StepKind::Mutation,
                status: StepStatus::Succeeded,
                dependencies: vec!["read-config".into()],
                resources: vec!["src/retry.rs".into()],
                receipt_id: Some("receipt-fix".into()),
            },
            Step {
                id: "run-tests".into(),
                label: "Run exact-head tests".into(),
                kind: StepKind::Verify,
                status: StepStatus::Failed,
                dependencies: vec!["write-fix".into()],
                resources: vec!["src/retry.rs".into()],
                receipt_id: None,
            },
            Step {
                id: "publish".into(),
                label: "Publish only after verification".into(),
                kind: StepKind::External,
                status: StepStatus::Planned,
                dependencies: vec!["run-tests".into()],
                resources: vec![],
                receipt_id: None,
            },
        ],
        resources: vec![
            ResourceState {
                id: "deploy.toml".into(),
                captured_digest: "a1".into(),
                current_digest: "a1".into(),
                trusted_root: "/workspace/cognitum".into(),
            },
            ResourceState {
                id: "src/retry.rs".into(),
                captured_digest: "b2".into(),
                current_digest: "b2".into(),
                trusted_root: "/workspace/cognitum".into(),
            },
        ],
        receipts: vec![EffectReceipt {
            id: "receipt-fix".into(),
            step_id: "write-fix".into(),
            effect_hash: "sha256:8f7e".into(),
            confirmed: true,
        }],
    }
}

pub fn demo_evidence() -> Vec<ProviderEvidence> {
    vec![
        ProviderEvidence {
            provider: "copilot".into(),
            payload: serde_json::json!({"directoryGranted":"/workspace/cognitum","logicalRequestId":"req-17","websocketAttemptIndex":1,"mcpDeadlineMs":300000,"compactionFrontier":2}),
        },
        ProviderEvidence {
            provider: "ruflo".into(),
            payload: serde_json::json!({"taskId":"task-17","event":"failed","stepId":"run-tests","sequence":4}),
        },
        ProviderEvidence {
            provider: "metaharness".into(),
            payload: serde_json::json!({"genome":{"id":"g1"},"evaluationDigest":"sha256:aaaaaaaaaaaaaaaa","stepId":"run-tests","evaluator":"stable-exact-head"}),
        },
        ProviderEvidence {
            provider: "dream-machine".into(),
            payload: serde_json::json!({"readSet":["deploy.toml"],"writeSet":["src/retry.rs"],"evaluationSha":"candidate-demo"}),
        },
    ]
}

pub fn normalize_evidence(trace: &Trace, evidence: &[ProviderEvidence]) -> NormalizedEvidenceSet {
    let payload = |provider: &str| {
        evidence
            .iter()
            .find(|e| e.provider == provider)
            .map(|e| e.payload.clone())
            .unwrap_or(serde_json::Value::Null)
    };
    let statuses = vec![
        rr_integration_copilot::validate_for_trace(&payload("copilot"), trace),
        rr_integration_nvidia::status(3),
        rr_integration_workerd::status(true, true),
        rr_integration_ruflo::normalize_for_trace(&payload("ruflo"), trace),
        rr_integration_metaharness::normalize_for_trace(&payload("metaharness"), trace),
        rr_integration_dream_machine::normalize_for_trace(&payload("dream-machine"), trace),
    ];
    let rejected = statuses.iter().filter(|status| !status.accepted).count();
    NormalizedEvidenceSet {
        event: if rejected == 0 {
            IntegrationEvent::ProviderEvidenceAccepted {
                count: statuses.len(),
            }
        } else {
            IntegrationEvent::ProviderEvidenceRejected { count: rejected }
        },
        statuses,
    }
}

pub fn analyze(trace: &Trace) -> Analysis {
    analyze_with_evidence(trace, &demo_evidence())
}

pub fn analyze_with_evidence(trace: &Trace, evidence: &[ProviderEvidence]) -> Analysis {
    let normalized = normalize_evidence(trace, evidence);
    let integration_gate = normalized.statuses.iter().all(|status| status.accepted);
    let trusted = rr_trust::trusted(trace);
    let raw_frontier = if trusted {
        rr_frontier::earliest_safe_resume(trace).ok().flatten()
    } else {
        None
    };
    let frontier = integration_gate.then_some(raw_frontier).flatten();
    let proposals = rr_proposals::build(trace, frontier.as_deref());
    let mass_valid = rr_proposals::valid_mass(&proposals);
    let selected = if mass_valid {
        rr_frontier_mechanism::realize(proposals.clone(), 0.31)
    } else {
        rr_types::Proposal {
            action: rr_types::RecoveryAction::Abstain,
            step_id: None,
            probability: 1.0,
            eligible: true,
            reason: "proposal mass invalid".into(),
        }
    };
    let mut reasons = rr_abstention::reasons(trace, frontier.as_deref());
    if !integration_gate {
        reasons.push("provider evidence did not satisfy every anti-corruption boundary".into());
    }
    let realized = rr_realizations::realized_step_ids(trace).len();
    let replay_ok = rr_replay::deterministic(trace);
    let contract = rr_contracts::json_schema_summary();
    reasons.push(format!(
        "{realized} realized steps; deterministic replay={replay_ok}; trace/v{}",
        contract["trace_version"]
    ));
    if trusted && frontier.is_some() {
        reasons.push("all predecessor mutations are receipt-confirmed and every read digest and trust root matches".into());
    }
    let stale = rr_resources::stale_resource_ids(trace).len();
    let confirmed = rr_receipts::confirmed_mutations(trace);
    let baseline_safe = trace
        .steps
        .last()
        .is_some_and(|step| step.status == StepStatus::Succeeded);
    let candidate_safe = frontier.is_some() && trusted && integration_gate && mass_valid;
    let action = selected.action.clone();
    let handoff = rr_handoff::export(trace, frontier.as_deref(), &action);
    Analysis {
        accepted: candidate_safe,
        session_id: trace.session_id.clone(),
        safe_frontier: frontier.clone(),
        action,
        reasons,
        proposals,
        integrations: normalized.statuses,
        metrics: Metrics {
            total_steps: trace.steps.len(),
            confirmed_mutations: confirmed,
            stale_reads: stale,
            baseline_safe,
            candidate_safe,
        },
        receipt: rr_provenance::receipt(trace, frontier.as_deref()),
        handoff,
    }
}

pub fn analyze_json(input: &str) -> Result<String, String> {
    let accepted = rr_session_intake::parse_envelope(input)?;
    serde_json::to_string(&analyze_with_evidence(
        &accepted.trace,
        &accepted.provider_evidence,
    ))
    .map_err(|e| e.to_string())
}
pub fn demo_json() -> String {
    serde_json::to_string(&analyze(&demo_trace())).expect("demo")
}
pub fn benchmark_json() -> String {
    serde_json::to_string(&rr_benchmark::run()).expect("benchmark")
}

#[cfg(test)]
mod tests {
    use rr_types::{Analysis, RecoveryAction};

    #[test]
    fn demo_frontier() {
        let a = super::analyze(&super::demo_trace());
        assert_eq!(a.safe_frontier.as_deref(), Some("run-tests"));
        assert!(a.accepted)
    }
    #[test]
    fn reject_bad() {
        assert!(super::analyze_json("{").is_err())
    }
    #[test]
    fn missing_provider_evidence_forces_abstention() {
        let input = serde_json::to_string(&super::demo_trace()).unwrap();
        let a: String = super::analyze_json(&input).unwrap();
        assert!(a.contains(r#""action":"abstain""#))
    }

    #[test]
    fn rejected_provider_evidence_removes_an_otherwise_safe_frontier() {
        let mut evidence = super::demo_evidence();
        let dream_machine = evidence
            .iter_mut()
            .find(|item| item.provider == "dream-machine")
            .unwrap();
        dream_machine.payload["readSet"] = serde_json::json!([]);

        let analysis = super::analyze_with_evidence(&super::demo_trace(), &evidence);

        assert!(!analysis.accepted);
        assert_eq!(analysis.safe_frontier, None);
        assert_eq!(analysis.action, RecoveryAction::Abstain);
        assert!(
            analysis
                .integrations
                .iter()
                .any(|status| { status.name == "ruvnet/dream-machine" && !status.accepted })
        );
        assert!(
            analysis
                .reasons
                .iter()
                .any(|reason| { reason.contains("provider evidence did not satisfy") })
        );
    }

    #[test]
    fn imported_envelope_replay_and_handoff_export_are_deterministic() {
        let mut trace = super::demo_trace();
        trace.session_id = "imported-session-42".into();
        let envelope = serde_json::json!({
            "trace": trace,
            "provider_evidence": super::demo_evidence(),
        })
        .to_string();

        let first = super::analyze_json(&envelope).unwrap();
        let second = super::analyze_json(&envelope).unwrap();
        assert_eq!(first, second);

        let analysis: Analysis = serde_json::from_str(&first).unwrap();
        assert!(analysis.accepted);
        assert_eq!(analysis.session_id, "imported-session-42");
        assert_eq!(analysis.safe_frontier.as_deref(), Some("run-tests"));
        let handoff: serde_json::Value = serde_json::from_str(&analysis.handoff).unwrap();
        assert_eq!(
            handoff["payload"]["session_id"],
            serde_json::json!("imported-session-42")
        );
        assert_eq!(
            handoff["payload"]["frontier"],
            serde_json::json!("run-tests")
        );
        assert_eq!(handoff["payload"]["action"], serde_json::json!("resume_at"));
        assert_eq!(handoff["sha256"].as_str().map(str::len), Some(64));
    }
}
