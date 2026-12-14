#![forbid(unsafe_code)]
use rr_types::{IntegrationStatus, Trace};
pub const REVISION: &str = "7c74ceaef6dfd3fcd8936f03d24540c6aeef7cfe";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopilotResumeEvidence {
    pub directory_granted: String,
    pub logical_request_id: String,
    pub attempt: u64,
    pub deadline_ms: u64,
    pub compaction_frontier: u64,
}
pub fn normalize(v: &serde_json::Value) -> Result<CopilotResumeEvidence, String> {
    let e = CopilotResumeEvidence {
        directory_granted: v
            .get("directoryGranted")
            .and_then(|x| x.as_str())
            .ok_or("directoryGranted required")?
            .into(),
        logical_request_id: v
            .get("logicalRequestId")
            .and_then(|x| x.as_str())
            .ok_or("logicalRequestId required")?
            .into(),
        attempt: v
            .get("websocketAttemptIndex")
            .and_then(|x| x.as_u64())
            .ok_or("websocketAttemptIndex required")?,
        deadline_ms: v
            .get("mcpDeadlineMs")
            .and_then(|x| x.as_u64())
            .ok_or("mcpDeadlineMs required")?,
        compaction_frontier: v
            .get("compactionFrontier")
            .and_then(|x| x.as_u64())
            .ok_or("compactionFrontier required")?,
    };
    if e.deadline_ms == 0 || e.deadline_ms > 1_800_000 {
        return Err("MCP deadline outside official bound".into());
    }
    Ok(e)
}
pub fn validate_for_trace(v: &serde_json::Value, t: &Trace) -> IntegrationStatus {
    let result = normalize(v).and_then(|e| {
        if e.directory_granted == t.current_root {
            Ok(e)
        } else {
            Err("directory grant does not match current root".into())
        }
    });
    IntegrationStatus {
        name: "Microsoft Copilot SDK 2.0.13-preview.3".into(),
        revision: REVISION.into(),
        role: "imports resume trust, logical request, attempt, deadline and compaction evidence"
            .into(),
        accepted: result.is_ok(),
        detail: result
            .map(|e| {
                format!(
                    "request {} attempt {} frontier {}",
                    e.logical_request_id, e.attempt, e.compaction_frontier
                )
            })
            .unwrap_or_else(|e| e),
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn rejects_missing_trust() {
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
        assert!(
            !super::validate_for_trace(&serde_json::json!({"logicalRequestId":"r"}), &t).accepted
        )
    }
}
