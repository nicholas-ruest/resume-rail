#![forbid(unsafe_code)]
use rr_types::{RecoveryAction, Trace};
use sha2::{Digest, Sha256};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryHandoff {
    pub json: String,
    pub sha256: String,
    pub event: HandoffEvent,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandoffEvent {
    HandoffExported,
    RecoveryAbstained,
}
pub fn aggregate(t: &Trace, f: Option<&str>, a: &RecoveryAction) -> RecoveryHandoff {
    let payload = serde_json::json!({"contract":"resume-rail/handoff/v1","session_id":t.session_id,"frontier":f,"action":a,"captured_root":t.captured_root,"resource_digests":t.resources.iter().map(|r|(&r.id,&r.current_digest)).collect::<Vec<_>>()});
    let body = serde_json::to_string(&payload).expect("serializable");
    let sha256 = format!("{:x}", Sha256::digest(body.as_bytes()));
    let event = if *a == RecoveryAction::Abstain {
        HandoffEvent::RecoveryAbstained
    } else {
        HandoffEvent::HandoffExported
    };
    RecoveryHandoff {
        json: serde_json::json!({"payload":payload,"sha256":sha256}).to_string(),
        sha256,
        event,
    }
}
pub fn export(t: &Trace, f: Option<&str>, a: &RecoveryAction) -> String {
    aggregate(t, f, a).json
}
#[cfg(test)]
mod tests {
    #[test]
    fn abstention_event_is_bound() {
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
        assert_eq!(
            super::aggregate(&t, None, &rr_types::RecoveryAction::Abstain).event,
            super::HandoffEvent::RecoveryAbstained
        )
    }
}
