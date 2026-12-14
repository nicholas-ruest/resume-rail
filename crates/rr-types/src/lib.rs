#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
pub const TRACE_VERSION: u32 = 1;
pub const MAX_STEPS: usize = 200;
pub const MAX_RESOURCES: usize = 100;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    Read,
    Mutation,
    Verify,
    External,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Planned,
    Running,
    Succeeded,
    Failed,
    Unknown,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Step {
    pub id: String,
    pub label: String,
    pub kind: StepKind,
    pub status: StepStatus,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub resources: Vec<String>,
    pub receipt_id: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResourceState {
    pub id: String,
    pub captured_digest: String,
    pub current_digest: String,
    pub trusted_root: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EffectReceipt {
    pub id: String,
    pub step_id: String,
    pub effect_hash: String,
    pub confirmed: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Trace {
    pub version: u32,
    pub source: String,
    pub session_id: String,
    pub captured_root: String,
    pub current_root: String,
    pub steps: Vec<Step>,
    pub resources: Vec<ResourceState>,
    pub receipts: Vec<EffectReceipt>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryAction {
    ResumeAt,
    VerifyFirst,
    Abstain,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Proposal {
    pub action: RecoveryAction,
    pub step_id: Option<String>,
    pub probability: f64,
    pub eligible: bool,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct IntegrationStatus {
    pub name: String,
    pub revision: String,
    pub role: String,
    pub accepted: bool,
    pub detail: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ProviderEvidence {
    pub provider: String,
    pub payload: serde_json::Value,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Metrics {
    pub total_steps: usize,
    pub confirmed_mutations: usize,
    pub stale_reads: usize,
    pub baseline_safe: bool,
    pub candidate_safe: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Analysis {
    pub accepted: bool,
    pub session_id: String,
    pub safe_frontier: Option<String>,
    pub action: RecoveryAction,
    pub reasons: Vec<String>,
    pub proposals: Vec<Proposal>,
    pub integrations: Vec<IntegrationStatus>,
    pub metrics: Metrics,
    pub receipt: String,
    pub handoff: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trace_contract_round_trips() {
        let trace = Trace {
            version: 1,
            source: "test".into(),
            session_id: "s".into(),
            captured_root: "/w".into(),
            current_root: "/w".into(),
            steps: vec![],
            resources: vec![],
            receipts: vec![],
        };
        assert_eq!(
            serde_json::from_str::<Trace>(&serde_json::to_string(&trace).unwrap()).unwrap(),
            trace
        );
    }
}
