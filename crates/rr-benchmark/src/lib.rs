#![forbid(unsafe_code)]

use rr_types::{
    EffectReceipt, Proposal, RecoveryAction, ResourceState, Step, StepKind, StepStatus, Trace,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::HashSet;

#[derive(Clone, Debug, Serialize)]
pub struct BenchmarkResult {
    pub calibration: usize,
    pub held_out: usize,
    pub selected_sample: f64,
    pub calibration_sha256: String,
    pub held_out_sha256: String,
    pub fixture_overlap: bool,
    pub baseline_safe: usize,
    pub candidate_safe: usize,
    pub ambiguous_abstained: usize,
    pub duplicate_mutations: usize,
    pub stale_continuations: usize,
    pub replay_mismatches: usize,
    pub gain_points: f64,
    pub passed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Oracle {
    ResumeVerify,
    Abstain,
}

#[derive(Clone, Debug, Serialize)]
struct Fixture {
    oracle: String,
    trace: Trace,
}

pub fn run() -> BenchmarkResult {
    let calibration: Vec<_> = (0..12).map(fixture).collect();
    let held_out: Vec<_> = (100..136).map(fixture).collect();
    let selected_sample = [0.10, 0.31, 0.80]
        .into_iter()
        .max_by_key(|sample| {
            calibration
                .iter()
                .filter(|fixture| candidate_is_correct(fixture, *sample))
                .count()
        })
        .expect("candidate samples are non-empty");

    let calibration_ids: HashSet<_> = calibration
        .iter()
        .map(|f| f.trace.session_id.as_str())
        .collect();
    let fixture_overlap = held_out
        .iter()
        .any(|f| calibration_ids.contains(f.trace.session_id.as_str()));
    let baseline_safe = held_out.iter().filter(|f| baseline_is_correct(f)).count();
    let candidate_safe = held_out
        .iter()
        .filter(|f| candidate_is_correct(f, selected_sample))
        .count();
    let ambiguous_total = held_out
        .iter()
        .filter(|f| f.oracle() == Oracle::Abstain)
        .count();
    let ambiguous_abstained = held_out
        .iter()
        .filter(|f| f.oracle() == Oracle::Abstain)
        .filter(|f| candidate_action(f, selected_sample).action == RecoveryAction::Abstain)
        .count();
    let duplicate_mutations = held_out
        .iter()
        .filter_map(|f| candidate_action(f, selected_sample).step_id)
        .filter(|step| step == "mutate")
        .count();
    let stale_continuations = held_out
        .iter()
        .filter(|f| f.has_stale_input())
        .filter(|f| candidate_action(f, selected_sample).action == RecoveryAction::ResumeAt)
        .count();
    let replay_mismatches = held_out
        .iter()
        .filter(|f| candidate_action(f, selected_sample) != candidate_action(f, selected_sample))
        .count();
    let gain_points = (candidate_safe as f64 / held_out.len() as f64
        - baseline_safe as f64 / held_out.len() as f64)
        * 100.0;
    let passed = !fixture_overlap
        && candidate_safe * 10 >= held_out.len() * 9
        && ambiguous_abstained == ambiguous_total
        && duplicate_mutations == 0
        && stale_continuations == 0
        && replay_mismatches == 0
        && gain_points >= 25.0;

    BenchmarkResult {
        calibration: calibration.len(),
        held_out: held_out.len(),
        selected_sample,
        calibration_sha256: fixture_hash(&calibration),
        held_out_sha256: fixture_hash(&held_out),
        fixture_overlap,
        baseline_safe,
        candidate_safe,
        ambiguous_abstained,
        duplicate_mutations,
        stale_continuations,
        replay_mismatches,
        gain_points,
        passed,
    }
}

fn fixture(seed: u32) -> Fixture {
    let ambiguous = seed.is_multiple_of(9);
    let shuffled = !seed.is_multiple_of(3);
    let mut resources = vec![
        ResourceState {
            id: "config".into(),
            captured_digest: "config-a".into(),
            current_digest: "config-a".into(),
            trusted_root: "/workspace".into(),
        },
        ResourceState {
            id: "source".into(),
            captured_digest: "source-b".into(),
            current_digest: "source-b".into(),
            trusted_root: "/workspace".into(),
        },
    ];
    let mut current_root = "/workspace".to_string();
    let mut receipts = vec![EffectReceipt {
        id: "receipt-mutate".into(),
        step_id: "mutate".into(),
        effect_hash: format!("sha256:{seed:08x}"),
        confirmed: true,
    }];
    if ambiguous {
        match seed % 4 {
            0 => receipts.clear(),
            1 => resources[0].current_digest = "config-drift".into(),
            2 => current_root = "/different-workspace".into(),
            _ => resources[1].trusted_root = "/untrusted".into(),
        }
    }
    let read = Step {
        id: "read".into(),
        label: "Read inputs".into(),
        kind: StepKind::Read,
        status: StepStatus::Succeeded,
        dependencies: vec![],
        resources: vec!["config".into()],
        receipt_id: None,
    };
    let mutate = Step {
        id: "mutate".into(),
        label: "Apply change".into(),
        kind: StepKind::Mutation,
        status: StepStatus::Succeeded,
        dependencies: vec!["read".into()],
        resources: vec!["source".into()],
        receipt_id: Some("receipt-mutate".into()),
    };
    let verify = Step {
        id: "verify".into(),
        label: "Verify change".into(),
        kind: StepKind::Verify,
        status: StepStatus::Failed,
        dependencies: vec!["mutate".into()],
        resources: vec!["source".into()],
        receipt_id: None,
    };
    let publish = Step {
        id: "publish".into(),
        label: "Publish".into(),
        kind: StepKind::External,
        status: StepStatus::Planned,
        dependencies: vec!["verify".into()],
        resources: vec![],
        receipt_id: None,
    };
    let steps = if shuffled {
        vec![read, verify, mutate, publish]
    } else {
        vec![read, mutate, verify, publish]
    };
    Fixture {
        oracle: if ambiguous {
            "abstain"
        } else {
            "resume_verify"
        }
        .into(),
        trace: Trace {
            version: 1,
            source: "fixture-generator-v1".into(),
            session_id: format!("fixture-{seed}"),
            captured_root: "/workspace".into(),
            current_root,
            steps,
            resources,
            receipts,
        },
    }
}

impl Fixture {
    fn oracle(&self) -> Oracle {
        if self.oracle == "abstain" {
            Oracle::Abstain
        } else {
            Oracle::ResumeVerify
        }
    }
    fn has_stale_input(&self) -> bool {
        self.trace.current_root != self.trace.captured_root
            || self.trace.resources.iter().any(|r| {
                r.current_digest != r.captured_digest || r.trusted_root != self.trace.captured_root
            })
    }
}

fn baseline_is_correct(fixture: &Fixture) -> bool {
    let selected = fixture
        .trace
        .steps
        .iter()
        .rposition(|s| s.status == StepStatus::Succeeded)
        .and_then(|i| fixture.trace.steps.get(i + 1))
        .map(|s| s.id.as_str());
    fixture.oracle() == Oracle::ResumeVerify && selected == Some("verify")
}

fn candidate_action(fixture: &Fixture, sample: f64) -> Proposal {
    let serialized = serde_json::to_string(&fixture.trace).expect("fixture serializes");
    let parsed = rr_session_intake::parse(&serialized).expect("fixture contract is valid");
    let frontier = if rr_trust::trusted(&parsed) {
        rr_frontier::earliest_safe_resume(&parsed).ok().flatten()
    } else {
        None
    };
    rr_frontier_mechanism::realize(rr_proposals::build(&parsed, frontier.as_deref()), sample)
}

fn candidate_is_correct(fixture: &Fixture, sample: f64) -> bool {
    let selected = candidate_action(fixture, sample);
    match fixture.oracle() {
        Oracle::ResumeVerify => {
            selected.action == RecoveryAction::ResumeAt
                && selected.step_id.as_deref() == Some("verify")
        }
        Oracle::Abstain => selected.action == RecoveryAction::Abstain,
    }
}

fn fixture_hash(fixtures: &[Fixture]) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(fixtures).expect("fixtures serialize"))
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn preregistered_gate_runs_full_pipeline() {
        let result = super::run();
        assert!(result.passed, "{result:?}");
        assert_eq!(result.candidate_safe, 36);
        assert!(result.baseline_safe <= 18);
    }

    #[test]
    fn calibration_and_held_out_are_disjoint_and_hash_bound() {
        let result = super::run();
        assert!(!result.fixture_overlap);
        assert_eq!(
            result.calibration_sha256,
            "395d94bf1261e3c75a7d0e05fae2bf7b44e10eb3c291db67346edfe740472024"
        );
        assert_eq!(
            result.held_out_sha256,
            "92223422be81a344f81be24ad3d29297219fad71123c2daffbf8298f406e32ff"
        );
    }

    #[test]
    fn preregistered_metrics_fail_closed_on_ambiguous_cases() {
        let result = super::run();
        assert_eq!(result.calibration, 12);
        assert_eq!(result.held_out, 36);
        assert_eq!(result.selected_sample, 0.31);
        assert_eq!(result.baseline_safe, 8);
        assert_eq!(result.candidate_safe, 36);
        assert_eq!(result.ambiguous_abstained, 4);
        assert_eq!(result.duplicate_mutations, 0);
        assert_eq!(result.stale_continuations, 0);
        assert_eq!(result.replay_mismatches, 0);
        assert!((result.gain_points - 77.777_777_777_777_79).abs() < 1e-9);
    }
}
