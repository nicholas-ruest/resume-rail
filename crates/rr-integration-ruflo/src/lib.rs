#![forbid(unsafe_code)]
use rr_types::{IntegrationStatus, Trace};
pub const REVISION: &str = "9b258d14f0db577c7d5c34ab041c0451877111dd";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RufloTaskEvidence {
    pub task_id: String,
    pub event: String,
    pub step_id: String,
    pub sequence: u64,
}
pub fn parse(v: &serde_json::Value) -> Result<RufloTaskEvidence, String> {
    let e = RufloTaskEvidence {
        task_id: v
            .get("taskId")
            .and_then(|x| x.as_str())
            .ok_or("taskId required")?
            .into(),
        event: v
            .get("event")
            .and_then(|x| x.as_str())
            .ok_or("event required")?
            .into(),
        step_id: v
            .get("stepId")
            .and_then(|x| x.as_str())
            .ok_or("stepId required")?
            .into(),
        sequence: v
            .get("sequence")
            .and_then(|x| x.as_u64())
            .ok_or("sequence required")?,
    };
    if !["running", "succeeded", "failed"].contains(&e.event.as_str()) {
        return Err("unsupported Ruflo event".into());
    }
    Ok(e)
}
pub fn normalize_for_trace(v: &serde_json::Value, t: &Trace) -> IntegrationStatus {
    let result = parse(v).and_then(|e| {
        if t.steps.iter().any(|s| s.id == e.step_id) {
            Ok(e)
        } else {
            Err("Ruflo stepId is not in trace".into())
        }
    });
    IntegrationStatus {
        name: "ruvnet/ruflo".into(),
        revision: REVISION.into(),
        role: "normalizes task and workflow event lineage".into(),
        accepted: result.is_ok(),
        detail: result
            .map(|e| format!("task {} sequence {} {}", e.task_id, e.sequence, e.event))
            .unwrap_or_else(|e| e),
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn rejects_missing_event() {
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
        assert!(!super::normalize_for_trace(&serde_json::json!({"taskId":"t"}), &t).accepted)
    }
}
