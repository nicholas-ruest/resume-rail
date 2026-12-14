#![forbid(unsafe_code)]
use rr_types::Trace;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceSnapshot {
    pub id: String,
    pub captured: String,
    pub current: String,
    pub event: ResourceEvent,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResourceEvent {
    ResourceCaptured,
    ResourceDrifted,
}
pub fn snapshots(t: &Trace) -> Vec<ResourceSnapshot> {
    t.resources
        .iter()
        .map(|r| ResourceSnapshot {
            id: r.id.clone(),
            captured: r.captured_digest.clone(),
            current: r.current_digest.clone(),
            event: if r.captured_digest == r.current_digest {
                ResourceEvent::ResourceCaptured
            } else {
                ResourceEvent::ResourceDrifted
            },
        })
        .collect()
}
pub fn stale_resource_ids(t: &Trace) -> Vec<String> {
    snapshots(t)
        .into_iter()
        .filter(|r| r.event == ResourceEvent::ResourceDrifted)
        .map(|r| r.id)
        .collect()
}
pub fn step_has_stale_read(t: &Trace, id: &str) -> bool {
    let stale = stale_resource_ids(t);
    t.steps
        .iter()
        .find(|s| s.id == id)
        .is_some_and(|s| s.resources.iter().any(|id| stale.contains(id)))
}
#[cfg(test)]
mod tests {
    #[test]
    fn drift_event_is_explicit() {
        let t = rr_types::Trace {
            version: 1,
            source: "x".into(),
            session_id: "s".into(),
            captured_root: "/w".into(),
            current_root: "/w".into(),
            steps: vec![],
            resources: vec![rr_types::ResourceState {
                id: "r".into(),
                captured_digest: "a".into(),
                current_digest: "b".into(),
                trusted_root: "/w".into(),
            }],
            receipts: vec![],
        };
        assert_eq!(
            super::snapshots(&t)[0].event,
            super::ResourceEvent::ResourceDrifted
        )
    }
}
