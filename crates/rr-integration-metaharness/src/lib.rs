#![forbid(unsafe_code)]
use rr_types::{IntegrationStatus, StepKind, Trace};
pub const REVISION: &str = "5706d0c757431a85214670d20873d70eb3c2cbab";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluationEvidence {
    pub genome_id: String,
    pub digest: String,
    pub step_id: String,
    pub evaluator: String,
}
pub fn parse(v: &serde_json::Value) -> Result<EvaluationEvidence, String> {
    let e = EvaluationEvidence {
        genome_id: v
            .get("genome")
            .and_then(|g| g.get("id"))
            .and_then(|x| x.as_str())
            .ok_or("genome.id required")?
            .into(),
        digest: v
            .get("evaluationDigest")
            .and_then(|x| x.as_str())
            .ok_or("evaluationDigest required")?
            .into(),
        step_id: v
            .get("stepId")
            .and_then(|x| x.as_str())
            .ok_or("stepId required")?
            .into(),
        evaluator: v
            .get("evaluator")
            .and_then(|x| x.as_str())
            .ok_or("evaluator required")?
            .into(),
    };
    if !e.digest.starts_with("sha256:") || e.digest.len() < 15 {
        return Err("evaluation digest must be SHA-256 identified".into());
    }
    Ok(e)
}
pub fn normalize_for_trace(v: &serde_json::Value, t: &Trace) -> IntegrationStatus {
    let result = parse(v).and_then(|e| {
        if t.steps
            .iter()
            .any(|s| s.id == e.step_id && s.kind == StepKind::Verify)
        {
            Ok(e)
        } else {
            Err("evaluation step is not a trace verification".into())
        }
    });
    IntegrationStatus {
        name: "ruvnet/metaharness".into(),
        revision: REVISION.into(),
        role: "normalizes genome, evaluator and run receipt identity".into(),
        accepted: result.is_ok(),
        detail: result
            .map(|e| format!("genome {} evaluated by {}", e.genome_id, e.evaluator))
            .unwrap_or_else(|e| e),
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn rejects_unbound_genome() {
        let t = rr_types::Trace {
            version: 1,
            source: "x".into(),
            session_id: "s".into(),
            captured_root: "/w".into(),
            current_root: "/w".into(),
            steps: vec![],
            resources: vec![],
            receipts: vec![],
        };
        assert!(!super::normalize_for_trace(&serde_json::json!({"genome":{}}), &t).accepted)
    }
}
