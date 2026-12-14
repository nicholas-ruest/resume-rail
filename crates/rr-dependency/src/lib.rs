#![forbid(unsafe_code)]
use rr_types::Trace;
use std::collections::HashSet;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionGraph {
    pub order: Vec<String>,
    pub event: GraphEvent,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphEvent {
    DependencyLinked { edges: usize },
    CycleDetected,
}
pub fn build(t: &Trace) -> Result<ExecutionGraph, String> {
    let ids: HashSet<_> = t.steps.iter().map(|s| s.id.as_str()).collect();
    if t.steps
        .iter()
        .any(|s| s.dependencies.iter().any(|d| !ids.contains(d.as_str())))
    {
        return Err("unknown dependency".into());
    }
    let mut done = HashSet::new();
    let mut order = Vec::new();
    while order.len() < t.steps.len() {
        let before = order.len();
        for s in &t.steps {
            if !done.contains(s.id.as_str())
                && s.dependencies.iter().all(|d| done.contains(d.as_str()))
            {
                done.insert(s.id.as_str());
                order.push(s.id.clone())
            }
        }
        if before == order.len() {
            return Err("dependency cycle".into());
        }
    }
    let edges = t.steps.iter().map(|s| s.dependencies.len()).sum();
    Ok(ExecutionGraph {
        order,
        event: GraphEvent::DependencyLinked { edges },
    })
}
pub fn topological(t: &Trace) -> Result<Vec<String>, String> {
    Ok(build(t)?.order)
}
#[cfg(test)]
mod tests {
    #[test]
    fn cycles_fail_closed() {
        let s = |id: &str, d: &str| rr_types::Step {
            id: id.into(),
            label: id.into(),
            kind: rr_types::StepKind::Read,
            status: rr_types::StepStatus::Planned,
            dependencies: vec![d.into()],
            resources: vec![],
            receipt_id: None,
        };
        let t = rr_types::Trace {
            version: 1,
            source: "x".into(),
            session_id: "s".into(),
            captured_root: "/w".into(),
            current_root: "/w".into(),
            steps: vec![s("a", "b"), s("b", "a")],
            resources: vec![],
            receipts: vec![],
        };
        assert!(super::build(&t).is_err())
    }
}
