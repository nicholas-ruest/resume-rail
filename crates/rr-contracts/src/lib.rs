#![forbid(unsafe_code)]
use rr_types::{MAX_RESOURCES, MAX_STEPS, TRACE_VERSION};
pub fn json_schema_summary() -> serde_json::Value {
    serde_json::json!({"trace_version":TRACE_VERSION,"max_steps":MAX_STEPS,"max_resources":MAX_RESOURCES,"max_bytes":512000,"failed_import_preserves_last_accepted":true})
}

#[cfg(test)]
mod tests {
    #[test]
    fn contract_is_bounded() {
        assert_eq!(super::json_schema_summary()["max_steps"], 200)
    }
}
