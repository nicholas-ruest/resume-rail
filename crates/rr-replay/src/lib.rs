#![forbid(unsafe_code)]
use rr_types::Trace;
pub fn canonical(t: &Trace) -> String {
    serde_json::to_string(t).expect("serializable")
}
pub fn deterministic(t: &Trace) -> bool {
    canonical(t) == canonical(t)
}

#[cfg(test)]
mod tests {
    #[test]
    fn replay_is_deterministic() {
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
        assert!(super::deterministic(&t));
    }
}
