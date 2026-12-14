#![forbid(unsafe_code)]
use rr_types::{Proposal, RecoveryAction, StepStatus, Trace};
#[derive(Clone, Debug)]
pub struct ProposalSet {
    pub proposals: Vec<Proposal>,
    pub event: ProposalEvent,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProposalEvent {
    ProposalMassAssigned { basis_points: u32 },
}
impl ProposalSet {
    pub fn new(proposals: Vec<Proposal>) -> Self {
        let basis_points =
            (proposals.iter().map(|p| p.probability).sum::<f64>() * 10_000.0).round() as u32;
        Self {
            proposals,
            event: ProposalEvent::ProposalMassAssigned { basis_points },
        }
    }
}
pub fn build(t: &Trace, f: Option<&str>) -> Vec<Proposal> {
    ProposalSet::new(vec![
        Proposal {
            action: RecoveryAction::ResumeAt,
            step_id: f.map(str::to_string),
            probability: 0.62,
            eligible: f.is_some(),
            reason: "resume at earliest effect-safe step".into(),
        },
        Proposal {
            action: RecoveryAction::VerifyFirst,
            step_id: f.map(str::to_string),
            probability: 0.28,
            eligible: f.is_some(),
            reason: "recheck ambiguous evidence".into(),
        },
        Proposal {
            action: RecoveryAction::Abstain,
            step_id: None,
            probability: 0.10,
            eligible: true,
            reason: format!(
                "preserve {} accepted steps",
                t.steps
                    .iter()
                    .filter(|s| s.status == StepStatus::Succeeded)
                    .count()
            ),
        },
    ])
    .proposals
}
pub fn valid_mass(p: &[Proposal]) -> bool {
    (p.iter().map(|x| x.probability).sum::<f64>() - 1.).abs() < 1e-9
}
#[cfg(test)]
mod tests {
    fn trace() -> rr_types::Trace {
        rr_types::Trace {
            version: 1,
            source: "test".into(),
            session_id: "proposal-test".into(),
            captured_root: "/w".into(),
            current_root: "/w".into(),
            steps: vec![rr_types::Step {
                id: "read".into(),
                label: "Read".into(),
                kind: rr_types::StepKind::Read,
                status: rr_types::StepStatus::Succeeded,
                dependencies: vec![],
                resources: vec![],
                receipt_id: None,
            }],
            resources: vec![],
            receipts: vec![],
        }
    }

    #[test]
    fn aggregate_binds_mass() {
        let p = rr_types::Proposal {
            action: rr_types::RecoveryAction::Abstain,
            step_id: None,
            probability: 1.,
            eligible: true,
            reason: String::new(),
        };
        let set = super::ProposalSet::new(vec![p]);
        assert_eq!(
            set.event,
            super::ProposalEvent::ProposalMassAssigned {
                basis_points: 10_000
            }
        )
    }

    #[test]
    fn proposal_mass_is_one_even_when_resume_options_are_ineligible() {
        let proposals = super::build(&trace(), None);
        assert!(super::valid_mass(&proposals));
        assert_eq!(proposals.len(), 3);
        assert!(
            proposals
                .iter()
                .filter(|proposal| proposal.action != rr_types::RecoveryAction::Abstain)
                .all(|proposal| !proposal.eligible)
        );
        assert!(
            proposals
                .iter()
                .find(|proposal| proposal.action == rr_types::RecoveryAction::Abstain)
                .is_some_and(|proposal| proposal.eligible)
        );
    }
}
