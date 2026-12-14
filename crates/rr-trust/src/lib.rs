#![forbid(unsafe_code)]
use rr_types::Trace;
use std::path::{Component, Path};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryGrant {
    pub captured_root: String,
    pub current_root: String,
    pub event: TrustEvent,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrustEvent {
    TrustCaptured,
    TrustRevoked,
}
pub fn evaluate(t: &Trace) -> DirectoryGrant {
    let captured = Path::new(&t.captured_root);
    let current = Path::new(&t.current_root);
    let ok = current.starts_with(captured)
        && !current
            .components()
            .any(|c| matches!(c, Component::ParentDir));
    DirectoryGrant {
        captured_root: t.captured_root.clone(),
        current_root: t.current_root.clone(),
        event: if ok {
            TrustEvent::TrustCaptured
        } else {
            TrustEvent::TrustRevoked
        },
    }
}
pub fn trusted(t: &Trace) -> bool {
    evaluate(t).event == TrustEvent::TrustCaptured
}
pub fn reason(t: &Trace) -> Option<String> {
    (!trusted(t)).then(|| "current working directory is outside captured trust root".into())
}
#[cfg(test)]
mod tests {
    #[test]
    fn outside_root_revokes() {
        let t = rr_types::Trace {
            version: 1,
            source: "x".into(),
            session_id: "s".into(),
            captured_root: "/safe".into(),
            current_root: "/other".into(),
            steps: vec![],
            resources: vec![],
            receipts: vec![],
        };
        assert_eq!(super::evaluate(&t).event, super::TrustEvent::TrustRevoked)
    }
}
