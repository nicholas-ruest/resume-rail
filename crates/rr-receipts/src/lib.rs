#![forbid(unsafe_code)]
use rr_types::{StepKind, Trace};
use std::collections::HashSet;
#[derive(Clone, Debug)]
pub struct ReceiptBook {
    pub confirmed: HashSet<String>,
    pub event: ReceiptEvent,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiptEvent {
    ReceiptConfirmed { count: usize },
    ReceiptRejected,
}
impl ReceiptBook {
    pub fn from_trace(t: &Trace) -> Self {
        let confirmed = t
            .receipts
            .iter()
            .filter(|r| r.confirmed)
            .map(|r| r.id.clone())
            .collect::<HashSet<_>>();
        Self {
            event: ReceiptEvent::ReceiptConfirmed {
                count: confirmed.len(),
            },
            confirmed,
        }
    }
}
pub fn confirmed_mutations(t: &Trace) -> usize {
    let b = ReceiptBook::from_trace(t);
    t.steps
        .iter()
        .filter(|s| {
            s.kind == StepKind::Mutation
                && s.receipt_id
                    .as_ref()
                    .is_some_and(|id| b.confirmed.contains(id))
        })
        .count()
}
pub fn mutation_has_receipt(t: &Trace, id: &str) -> bool {
    let b = ReceiptBook::from_trace(t);
    t.steps
        .iter()
        .find(|s| s.id == id)
        .and_then(|s| s.receipt_id.as_ref())
        .is_some_and(|rid| {
            b.confirmed.contains(rid) && t.receipts.iter().any(|r| &r.id == rid && r.step_id == id)
        })
}
#[cfg(test)]
mod tests {
    #[test]
    fn unconfirmed_is_absent() {
        let t = rr_types::Trace {
            version: 1,
            source: "x".into(),
            session_id: "s".into(),
            captured_root: "/w".into(),
            current_root: "/w".into(),
            steps: vec![],
            resources: vec![],
            receipts: vec![rr_types::EffectReceipt {
                id: "r".into(),
                step_id: "m".into(),
                effect_hash: "h".into(),
                confirmed: false,
            }],
        };
        assert!(super::ReceiptBook::from_trace(&t).confirmed.is_empty())
    }
}
