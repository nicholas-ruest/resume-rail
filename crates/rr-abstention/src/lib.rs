#![forbid(unsafe_code)]
use rr_types::{StepKind, StepStatus, Trace};
pub fn reasons(t: &Trace, f: Option<&str>) -> Vec<String> {
    let mut o = Vec::new();
    if f.is_none() {
        o.push("no effect-safe resume frontier is supported".into())
    }
    for s in &t.steps {
        if s.kind == StepKind::Mutation
            && s.status == StepStatus::Succeeded
            && s.receipt_id.is_none()
        {
            o.push(format!("mutation {} lacks an effect receipt", s.id))
        }
    }
    if t.captured_root != t.current_root {
        o.push("working-directory trust must be re-established".into())
    }
    o
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_frontier_explains_abstention() {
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
        assert!(!super::reasons(&t, None).is_empty());
    }
}
