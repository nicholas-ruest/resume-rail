#![forbid(unsafe_code)]
use rr_types::{IntegrationStatus, StepKind, Trace};
pub const REVISION: &str = "71d607bea6608180b8c41980dc5386526d3f1f16";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadWriteEvidence {
    pub read_set: Vec<String>,
    pub write_set: Vec<String>,
    pub evaluation_sha: String,
}
pub fn parse(v: &serde_json::Value) -> Result<ReadWriteEvidence, String> {
    let list = |name: &str| -> Result<Vec<String>, String> {
        v.get(name)
            .and_then(|x| x.as_array())
            .ok_or_else(|| format!("{name} required"))?
            .iter()
            .map(|x| {
                x.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| format!("{name} entries must be strings"))
            })
            .collect()
    };
    let e = ReadWriteEvidence {
        read_set: list("readSet")?,
        write_set: list("writeSet")?,
        evaluation_sha: v
            .get("evaluationSha")
            .and_then(|x| x.as_str())
            .ok_or("evaluationSha required")?
            .into(),
    };
    if e.read_set.is_empty() || e.write_set.is_empty() {
        return Err("readSet and writeSet must be non-empty".into());
    }
    Ok(e)
}
pub fn normalize_for_trace(v: &serde_json::Value, t: &Trace) -> IntegrationStatus {
    let result = parse(v).and_then(|e| {
        let known =
            |ids: &Vec<String>| ids.iter().all(|id| t.resources.iter().any(|r| &r.id == id));
        let reads: Vec<_> = t
            .steps
            .iter()
            .filter(|s| s.kind == StepKind::Read)
            .flat_map(|s| s.resources.iter())
            .collect();
        let writes: Vec<_> = t
            .steps
            .iter()
            .filter(|s| s.kind == StepKind::Mutation)
            .flat_map(|s| s.resources.iter())
            .collect();
        if known(&e.read_set)
            && known(&e.write_set)
            && reads.iter().all(|id| e.read_set.contains(id))
            && writes.iter().all(|id| e.write_set.contains(id))
        {
            Ok(e)
        } else {
            Err("read/write evidence does not cover trace resources".into())
        }
    });
    IntegrationStatus {
        name: "ruvnet/dream-machine".into(),
        revision: REVISION.into(),
        role: "normalizes read-set, write-set and promotion evidence".into(),
        accepted: result.is_ok(),
        detail: result
            .map(|e| {
                format!(
                    "{} reads and {} writes at {}",
                    e.read_set.len(),
                    e.write_set.len(),
                    e.evaluation_sha
                )
            })
            .unwrap_or_else(|e| e),
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn rejects_missing_read_set() {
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
        assert!(!super::normalize_for_trace(&serde_json::json!({"writeSet":[]}), &t).accepted)
    }
}
