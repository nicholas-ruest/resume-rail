#![forbid(unsafe_code)]
use rr_types::IntegrationStatus;
pub const REVISION: &str = "7b1fc2631bc317910e1b256a1f6ea3a6b17dfe67";
pub fn status(n: usize) -> IntegrationStatus {
    IntegrationStatus {
        name: "NVIDIA Elements viewport 1.3.0".into(),
        revision: REVISION.into(),
        role: "runtime semantic zoom and keyboard-visible trace detail ownership".into(),
        accepted: n >= 3,
        detail: format!("{n} semantic detail sets registered"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn requires_three_detail_sets() {
        assert!(!super::status(2).accepted);
        assert!(super::status(3).accepted)
    }
}
