#![forbid(unsafe_code)]
use rr_types::{StepKind, StepStatus, Trace};
use std::collections::HashSet;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RealizationRecord {
    pub step_id: String,
    pub mutation: bool,
    pub event: RealizationEvent,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RealizationEvent {
    StepObserved,
    MutationAlreadyRealized,
}
pub fn records(t: &Trace) -> Vec<RealizationRecord> {
    t.steps
        .iter()
        .filter(|s| s.status == StepStatus::Succeeded)
        .map(|s| RealizationRecord {
            step_id: s.id.clone(),
            mutation: s.kind == StepKind::Mutation,
            event: if s.kind == StepKind::Mutation {
                RealizationEvent::MutationAlreadyRealized
            } else {
                RealizationEvent::StepObserved
            },
        })
        .collect()
}
pub fn realized_step_ids(t: &Trace) -> HashSet<String> {
    records(t).into_iter().map(|r| r.step_id).collect()
}
pub fn duplicate_mutation_risk(t: &Trace, id: &str) -> bool {
    records(t).iter().any(|r| r.step_id == id && r.mutation)
}
#[cfg(test)]
mod tests {
    #[test]
    fn mutation_event_is_explicit() {
        let t = rr_types::Trace {
            version: 1,
            source: "x".into(),
            session_id: "s".into(),
            captured_root: "/w".into(),
            current_root: "/w".into(),
            steps: vec![rr_types::Step {
                id: "m".into(),
                label: "m".into(),
                kind: rr_types::StepKind::Mutation,
                status: rr_types::StepStatus::Succeeded,
                dependencies: vec![],
                resources: vec![],
                receipt_id: None,
            }],
            resources: vec![],
            receipts: vec![],
        };
        assert_eq!(
            super::records(&t)[0].event,
            super::RealizationEvent::MutationAlreadyRealized
        )
    }
}
