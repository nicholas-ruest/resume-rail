#![forbid(unsafe_code)]
use rr_types::IntegrationStatus;
pub const REVISION: &str = "4a278a0cbb75e516dc59ab0c08f83409156e9d3b";
pub fn status(r: bool, f: bool) -> IntegrationStatus {
    IntegrationStatus {
        name: "Cloudflare workerd 1.20261210.1".into(),
        revision: REVISION.into(),
        role: "pinned production preview isolate with restart and explicit failure probes".into(),
        accepted: r && f,
        detail: format!("restart={r}; explicit_failure={f}"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn requires_failure_and_restart_probes() {
        assert!(!super::status(true, false).accepted);
        assert!(super::status(true, true).accepted)
    }
}
