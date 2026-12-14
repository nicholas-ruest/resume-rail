#![forbid(unsafe_code)]
use rr_types::{StepKind, StepStatus, Trace};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryDecision {
    pub frontier: Option<String>,
    pub event: FrontierEvent,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrontierEvent {
    FrontierFound { step_id: String },
    FrontierUnsupported { reason: String },
}
pub fn decide(t: &Trace) -> Result<RecoveryDecision, String> {
    for id in rr_dependency::topological(t)? {
        let s = t.steps.iter().find(|s| s.id == id).ok_or("missing step")?;
        if s.resources.iter().any(|id| {
            t.resources.iter().any(|r| {
                &r.id == id
                    && (r.captured_digest != r.current_digest || r.trusted_root != t.captured_root)
            })
        }) {
            return Ok(RecoveryDecision {
                frontier: None,
                event: FrontierEvent::FrontierUnsupported {
                    reason: "resource drift or trust mismatch".into(),
                },
            });
        }
        if s.status == StepStatus::Succeeded {
            if s.kind == StepKind::Mutation && !rr_receipts::mutation_has_receipt(t, &s.id) {
                return Ok(RecoveryDecision {
                    frontier: None,
                    event: FrontierEvent::FrontierUnsupported {
                        reason: "mutation receipt missing".into(),
                    },
                });
            }
            continue;
        }
        if s.dependencies.iter().all(|d| {
            t.steps
                .iter()
                .any(|p| &p.id == d && p.status == StepStatus::Succeeded)
        }) {
            return Ok(RecoveryDecision {
                frontier: Some(s.id.clone()),
                event: FrontierEvent::FrontierFound {
                    step_id: s.id.clone(),
                },
            });
        }
        return Ok(RecoveryDecision {
            frontier: None,
            event: FrontierEvent::FrontierUnsupported {
                reason: "predecessor incomplete".into(),
            },
        });
    }
    Ok(RecoveryDecision {
        frontier: None,
        event: FrontierEvent::FrontierUnsupported {
            reason: "trace complete".into(),
        },
    })
}
pub fn earliest_safe_resume(t: &Trace) -> Result<Option<String>, String> {
    Ok(decide(t)?.frontier)
}
#[cfg(test)]
mod tests {
    fn base() -> rr_types::Trace {
        rr_types::Trace {
            version: 1,
            source: "x".into(),
            session_id: "s".into(),
            captured_root: "/w".into(),
            current_root: "/w".into(),
            steps: vec![
                rr_types::Step {
                    id: "r".into(),
                    label: "r".into(),
                    kind: rr_types::StepKind::Read,
                    status: rr_types::StepStatus::Succeeded,
                    dependencies: vec![],
                    resources: vec!["config".into()],
                    receipt_id: None,
                },
                rr_types::Step {
                    id: "v".into(),
                    label: "v".into(),
                    kind: rr_types::StepKind::Verify,
                    status: rr_types::StepStatus::Failed,
                    dependencies: vec!["r".into()],
                    resources: vec![],
                    receipt_id: None,
                },
            ],
            resources: vec![rr_types::ResourceState {
                id: "config".into(),
                captured_digest: "a".into(),
                current_digest: "a".into(),
                trusted_root: "/w".into(),
            }],
            receipts: vec![],
        }
    }
    #[test]
    fn finds_frontier() {
        assert_eq!(
            super::decide(&base()).unwrap().frontier.as_deref(),
            Some("v")
        )
    }
    #[test]
    fn stale_predecessor_abstains() {
        let mut t = base();
        t.resources[0].current_digest = "b".into();
        assert!(super::decide(&t).unwrap().frontier.is_none())
    }

    #[test]
    fn succeeded_predecessor_trust_root_drift_abstains() {
        let mut t = base();
        t.resources[0].trusted_root = "/other-workspace".into();
        let decision = super::decide(&t).unwrap();
        assert!(decision.frontier.is_none());
        assert_eq!(
            decision.event,
            super::FrontierEvent::FrontierUnsupported {
                reason: "resource drift or trust mismatch".into()
            }
        );
    }
}
