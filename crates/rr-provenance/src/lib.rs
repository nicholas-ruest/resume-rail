#![forbid(unsafe_code)]
use rr_types::Trace;
use sha2::{Digest, Sha256};
pub fn receipt(t: &Trace, f: Option<&str>) -> String {
    format!(
        "{:x}",
        Sha256::digest(
            serde_json::to_vec(&serde_json::json!({"trace":t,"frontier":f})).expect("serializable")
        )
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn frontier_changes_receipt() {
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
        assert_ne!(super::receipt(&t, None), super::receipt(&t, Some("x")));
    }
}
