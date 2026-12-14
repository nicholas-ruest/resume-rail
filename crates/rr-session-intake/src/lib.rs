#![forbid(unsafe_code)]
use rr_types::{MAX_RESOURCES, MAX_STEPS, TRACE_VERSION, Trace};
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct AcceptedTrace {
    pub trace: Trace,
    pub provider_evidence: Vec<rr_types::ProviderEvidence>,
    pub event: IntakeEvent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntakeEvent {
    TraceAccepted { session_id: String },
}

pub fn parse_envelope(input: &str) -> Result<AcceptedTrace, String> {
    if input.len() > 512_000 {
        return Err("trace exceeds 512000 bytes".into());
    }
    let value: serde_json::Value =
        serde_json::from_str(input).map_err(|e| format!("invalid trace json: {e}"))?;
    let (trace, provider_evidence) = if let Some(trace_value) = value.get("trace") {
        let trace: Trace = serde_json::from_value(trace_value.clone())
            .map_err(|e| format!("invalid trace envelope: {e}"))?;
        let evidence: Vec<rr_types::ProviderEvidence> = serde_json::from_value(
            value
                .get("provider_evidence")
                .cloned()
                .unwrap_or_else(|| serde_json::json!([])),
        )
        .map_err(|e| format!("invalid provider evidence: {e}"))?;
        (trace, evidence)
    } else {
        (
            serde_json::from_value(value).map_err(|e| format!("invalid trace json: {e}"))?,
            Vec::new(),
        )
    };
    validate(&trace)?;
    Ok(AcceptedTrace {
        event: IntakeEvent::TraceAccepted {
            session_id: trace.session_id.clone(),
        },
        trace,
        provider_evidence,
    })
}
pub fn parse(input: &str) -> Result<Trace, String> {
    if input.len() > 512_000 {
        return Err("trace exceeds 512000 bytes".into());
    }
    let t: Trace = serde_json::from_str(input).map_err(|e| format!("invalid trace json: {e}"))?;
    validate(&t)?;
    Ok(t)
}
pub fn validate(t: &Trace) -> Result<(), String> {
    if t.version != TRACE_VERSION {
        return Err("unsupported trace version".into());
    }
    if t.session_id.trim().is_empty() {
        return Err("session id is required".into());
    }
    if t.steps.is_empty() || t.steps.len() > MAX_STEPS {
        return Err("step count is out of bounds".into());
    }
    if t.resources.len() > MAX_RESOURCES {
        return Err("resource count is out of bounds".into());
    }
    let mut ids = HashSet::new();
    for s in &t.steps {
        if s.id.is_empty() || !ids.insert(&s.id) {
            return Err("step ids must be unique and non-empty".into());
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test]
    fn rejects_garbage() {
        assert!(super::parse("{").is_err())
    }
}
