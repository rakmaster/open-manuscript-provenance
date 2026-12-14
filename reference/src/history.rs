pub(crate) mod activity;
pub mod longitudinal;
use super::{MAX, binary, canonical};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct History {
    version: String,
    history: String,
    project: String,
    export_hash: String,
    head: String,
    revisions: Vec<Revision>,
}
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Revision {
    id: String,
    parents: Vec<String>,
    length: u64,
    events: Vec<Event>,
}
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Event {
    kind: String,
    added: Option<u64>,
    removed: Option<u64>,
}

#[derive(Debug, Default, Serialize)]
pub struct Counts {
    pub added: u128,
    pub removed: u128,
}
#[derive(Debug, Serialize)]
pub struct HistorySummary {
    pub revisions: usize,
    pub gaps: usize,
    pub baseline: u64,
    pub final_length: u64,
    pub client_reported: BTreeMap<String, Counts>,
}

pub(super) fn validate(
    bytes: &[u8],
    project: &str,
    export: &str,
) -> Result<(HistorySummary, History)> {
    let (summary, h) = validate_graph(bytes, project)?;
    ensure!(h.export_hash == export, "wrong history export");
    Ok((summary, h))
}

// Structural validity alone never establishes a receipt binding.
fn validate_graph(bytes: &[u8], project: &str) -> Result<(HistorySummary, History)> {
    let h: History = serde_json::from_slice(bytes)?;
    binary::<32>(&h.export_hash)?;
    ensure!(canonical(&h)? == bytes, "noncanonical H1");
    ensure!(
        h.version == "omp-history/1" && h.project == project,
        "wrong history version or project"
    );
    binary::<16>(&h.history)?;
    let mut nodes: HashMap<&str, u64> = HashMap::new();
    let mut tips = HashSet::new();
    let mut totals = BTreeMap::<String, Counts>::new();
    let mut gaps = 0;
    for (i, r) in h.revisions.iter().enumerate() {
        binary::<16>(&r.id)?;
        ensure!(
            r.length <= MAX && (i == 0) == r.parents.is_empty() && (i == 0) == r.events.is_empty(),
            "invalid root or revision length"
        );
        ensure!(
            r.parents.len() <= 2 && (r.parents.len() != 2 || r.parents[0] != r.parents[1]),
            "invalid parents"
        );
        let mut len = r.length;
        for (j, parent) in r.parents.iter().enumerate() {
            let start = *nodes
                .get(parent.as_str())
                .context("unknown or later parent")?;
            if j == 0 {
                len = start
            }
            tips.remove(parent.as_str());
        }
        for e in &r.events {
            let kind = e.kind.as_str();
            ensure!((kind == "merge") == (r.parents.len() == 2), "merge arity");
            if matches!(kind, "merge" | "gap") {
                ensure!(r.events.len() == 1, "merge or gap must stand alone")
            }
            if kind == "gap" {
                ensure!(
                    e.added.is_none() && e.removed.is_none(),
                    "gap requires null counts"
                );
                gaps += 1;
                len = r.length;
                continue;
            }
            let a = e.added.context("missing added")?;
            let d = e.removed.context("missing removed")?;
            let valid = match kind {
                "typed" | "pasted" | "imported" | "dictated" | "correction" | "generated"
                | "copied" | "unknown" => a > 0,
                "deleted" => a == 0 && d > 0,
                "moved" => a > 0 && a == d,
                "restored" => a > 0 || d > 0,
                "structure" => a == 0 && d == 0,
                "merge" => true,
                _ => false,
            };
            ensure!(valid && d <= len && a <= MAX, "invalid event or underflow");
            len = len - d + a;
            ensure!(len <= MAX, "length overflow");
            let counts = totals.entry(e.kind.clone()).or_default();
            counts.added += a as u128;
            counts.removed += d as u128;
        }
        ensure!(len == r.length, "length mismatch");
        ensure!(nodes.insert(&r.id, len).is_none(), "duplicate revision");
        tips.insert(r.id.as_str());
    }
    // Parent-before-child order rules out cycles. Every node must lead to the sole tip.
    ensure!(
        tips.len() == 1 && tips.contains(h.head.as_str()),
        "unrelated branch or missing head"
    );
    Ok((
        HistorySummary {
            revisions: nodes.len(),
            gaps,
            baseline: h.revisions[0].length,
            final_length: nodes[h.head.as_str()],
            client_reported: totals,
        },
        h,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mutate(change: impl FnOnce(&mut serde_json::Value)) -> Result<HistorySummary> {
        let mut h: serde_json::Value =
            serde_json::from_str(include_str!("../../examples/history/history.json"))?;
        change(&mut h["revisions"]);
        validate(
            &canonical(&h)?,
            h["project"].as_str().unwrap(),
            h["export_hash"].as_str().unwrap(),
        )
        .map(|(summary, _)| summary)
    }
    #[test]
    fn graph_errors() {
        assert!(mutate(|r| r[1]["length"] = 12.into()).is_err());
        assert!(mutate(|r| r[1]["parents"][0] = r[2]["id"].clone()).is_err());
        assert!(mutate(|r| r[3]["parents"][1] = r[3]["parents"][0].clone()).is_err());
        assert!(mutate(|r| r[2]["events"][0]["removed"] = 11.into()).is_err());
        assert!(mutate(|r| r[3]["events"][0]["kind"] = "deleted".into()).is_err());
    }
    #[test]
    fn gaps() {
        let result = mutate(|r| {
            r[1]["events"][0] = serde_json::json!({"kind":"gap","added":null,"removed":null})
        })
        .unwrap();
        assert_eq!(result.gaps, 1);
        assert!(!result.client_reported.contains_key("typed"));
    }
}
