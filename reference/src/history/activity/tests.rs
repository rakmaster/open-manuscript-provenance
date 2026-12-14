use super::*;
use crate::hash;
use base64::Engine;
use serde_json::{Value, json};
const H: &[u8] = include_bytes!("../../../../examples/history/history.json");
const A: &[u8] = include_bytes!("../../../../examples/activity/activity.json");

fn check(edit: impl FnOnce(&mut Value)) -> Result<ActivitySummary> {
    let h = serde_json::from_slice(H)?;
    let mut a: Value = serde_json::from_slice(A)?;
    edit(&mut a);
    validate(&canonical(&a)?, &h, &hash(H), "2026-06-01")
}

#[test]
fn partial_and_empty() {
    let a = check(|a| {
        a["sessions"].as_array_mut().unwrap().pop();
    })
    .unwrap();
    assert_eq!((a.assigned, a.unassigned), (1, 1));
    assert!(!a.total.unwrap().kinds.contains_key("deleted"));
    let empty = check(|a| a["sessions"] = json!([])).unwrap();
    assert_eq!(empty.unassigned, 2);
    assert!(empty.total.is_none() && empty.first.is_none() && empty.last.is_none());
}

#[test]
fn overlapping_sessions() {
    let a = check(|a| {
        for s in a["sessions"].as_array_mut().unwrap() {
            s["day"] = json!("2026-07-01");
            s["minutes"] = json!(1440);
        }
    })
    .unwrap();
    assert_eq!(a.dates, 1);
    assert_eq!(a.clock_warnings, ["2026-07-01"]);
    assert_eq!(a.days["2026-07-01"].minutes, 2880);
    assert_eq!(a.months["2026-07"].sessions, 2);
    assert_eq!(a.total.unwrap().minutes, 2880);
}

#[test]
fn bad_shapes_and_ranges() {
    for day in ["0000-01-01", "2026-02-29", "2026-03-00", "2026-3-1"] {
        assert!(check(|a| a["sessions"][0]["day"] = json!(day)).is_err());
    }
    for minutes in [0, 1441] {
        assert!(check(|a| a["sessions"][1]["minutes"] = json!(minutes)).is_err());
    }
    assert!(check(|a| a["sessions"][0]["extra"] = true.into()).is_err());
    assert!(check(|a| a["history_hash"] = json!("other")).is_err());
    assert!(check(|a| a["version"] = json!("omp-activity/2")).is_err());
    assert!(check(|a| a["sessions"][0]["revisions"] = json!([])).is_err());
    let h = serde_json::from_slice(H).unwrap();
    assert!(validate(&[A, b"\n"].concat(), &h, &hash(H), "2026-06-01").is_err());
}

#[test]
fn ordering_and_membership() {
    assert!(check(|a| a["sessions"].as_array_mut().unwrap().reverse()).is_err());
    assert!(
        check(|a| a["sessions"][1]["revisions"] = a["sessions"][0]["revisions"].clone()).is_err()
    );
    assert!(
        check(|a| a["sessions"][0]["revisions"] = json!([
            a["sessions"][0]["revisions"][0],
            a["sessions"][1]["revisions"][0]
        ]))
        .is_err()
    );
    let h: Value = serde_json::from_slice(H).unwrap();
    for id in [
        h["head"].clone(),
        h["revisions"][0]["id"].clone(),
        json!("missing"),
    ] {
        assert!(check(|a| a["sessions"][0]["revisions"][0] = id).is_err());
    }
}

#[test]
fn only_structure_can_bridge_edits() {
    // Build a validated linear H1 history from the existing fork fixture.
    let mut h: Value = serde_json::from_slice(H).unwrap();
    let r = &mut h["revisions"];
    r[2]["parents"] = json!([r[1]["id"]]);
    r[2]["length"] = json!(13);
    r[3]["parents"] = json!([r[2]["id"]]);
    r[3]["events"][0]["kind"] = json!("deleted");
    let ids = json!([r[1]["id"], r[3]["id"]]);
    for (kind, added, removed) in [
        ("structure", json!(0), json!(0)),
        ("gap", Value::Null, Value::Null),
        ("typed", json!(1), json!(1)),
    ] {
        h["revisions"][2]["events"] = json!([{"kind":kind,"added":added,"removed":removed}]);
        let raw = canonical(&h).unwrap();
        let (_, graph) = crate::history::validate(
            &raw,
            h["project"].as_str().unwrap(),
            h["export_hash"].as_str().unwrap(),
        )
        .unwrap();
        let a = json!({"version":"omp-activity/1","history_hash":hash(&raw),"sessions":[{"day":"2024-02-29","minutes":12,"revisions":ids}]});
        assert_eq!(
            validate(&canonical(&a).unwrap(), &graph, &hash(&raw), "2026-06-01").is_ok(),
            kind == "structure"
        );
    }
}

#[test]
fn session_cannot_span_a_merge() {
    let mut h: Value = serde_json::from_slice(H).unwrap();
    let id = crate::B64.encode([42u8; 16]);
    let next = json!({"id":id,"length":12,"parents":[h["head"]],
        "events":[{"kind":"typed","added":1,"removed":0}]});
    h["revisions"].as_array_mut().unwrap().push(next);
    h["head"] = json!(id);
    let raw = canonical(&h).unwrap();
    let (_, graph) = crate::history::validate(
        &raw,
        h["project"].as_str().unwrap(),
        h["export_hash"].as_str().unwrap(),
    )
    .unwrap();
    let a = json!({"version":"omp-activity/1","history_hash":hash(&raw),"sessions":[
        {"day":"2026-03-01","minutes":1,"revisions":[h["revisions"][1]["id"],id]}]});
    let error = validate(&canonical(&a).unwrap(), &graph, &hash(&raw), "2026-06-01").unwrap_err();
    assert!(error.to_string().contains("discontinuous"));
}
