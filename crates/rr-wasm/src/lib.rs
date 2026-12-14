#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;
#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once()
}
#[wasm_bindgen]
pub fn demo_analysis() -> String {
    rr_app_core::demo_json()
}
#[wasm_bindgen]
pub fn analyze_trace(i: &str) -> Result<String, JsValue> {
    rr_app_core::analyze_json(i).map_err(|e| JsValue::from_str(&e))
}
#[wasm_bindgen]
pub fn held_out_benchmark() -> String {
    rr_app_core::benchmark_json()
}

#[cfg(test)]
mod tests {
    #[test]
    fn native_demo_exposes_frontier() {
        assert!(super::demo_analysis().contains("run-tests"))
    }
}
