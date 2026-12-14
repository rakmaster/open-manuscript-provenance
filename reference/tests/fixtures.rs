use omp_verify::verify;
use serde_json::{Value, json};
const PACKAGE: &[u8] = include_bytes!("../../examples/evidence.json");
const EXPORT: &[u8] = include_bytes!("../../examples/export.txt");
const PINS: &[u8] = include_bytes!("../example-keys.json");
const TRIPLE: &[u8] = include_bytes!("../../examples/activity/evidence.json");
const FILE: &[u8] = include_bytes!("../../examples/history/export.txt");
const HISTORY: &[u8] = include_bytes!("../../examples/history/history.json");

fn reject(change: impl FnOnce(&mut Value), reason: &str) {
    let mut p: Value = serde_json::from_slice(PACKAGE).unwrap();
    change(&mut p);
    let err = verify(&serde_json::to_vec(&p).unwrap(), EXPORT, PINS, None).unwrap_err();
    assert!(format!("{err:#}").contains(reason), "{err:#}");
}

#[test]
fn base() {
    let r = verify(PACKAGE, EXPORT, PINS, None).unwrap();
    assert_eq!((r.receipts, r.disclosed), (2, 1));
    assert!(r.history.is_none());
}
#[test]
fn history() {
    let h = verify(TRIPLE, FILE, PINS, Some(HISTORY))
        .unwrap()
        .history
        .unwrap();
    assert_eq!(
        (h.revisions, h.baseline, h.final_length, h.gaps),
        (4, 10, 11, 0)
    );
    assert_eq!(h.client_reported["deleted"].removed, 2);
    assert_eq!(h.client_reported["merge"].removed, 2);
}
#[test]
fn altered_artifacts() {
    assert!(
        verify(PACKAGE, &EXPORT[1..], PINS, None)
            .unwrap_err()
            .to_string()
            .contains("export digest")
    );
    assert!(
        verify(TRIPLE, FILE, PINS, Some(&HISTORY[1..]))
            .unwrap_err()
            .to_string()
            .contains("history digest")
    );
}
#[test]
fn trust() {
    let pins = String::from_utf8(PINS.to_vec()).unwrap();
    for (from, to) in [
        ("demo", "other"),
        ("witness.example", "other.example"),
        ("s1-test", "demo"),
    ] {
        assert!(verify(PACKAGE, EXPORT, pins.replace(from, to).as_bytes(), None).is_err());
    }
}
#[test]
fn signed_fields() {
    reject(
        |p| p["receipts"][0]["body"]["received"] = json!("2024-01-01T00:00:00Z"),
        "signature",
    );
    reject(
        |p| p["receipts"][1]["body"]["previous"] = json!(null),
        "broken link",
    );
    reject(|p| p["receipts"][0]["body"]["seq"] = json!(2), "sequence");
    reject(
        |p| p["openings"][0]["stats"] = json!({"typed":1,"pasted":0,"imported":0,"deleted":0}),
        "commitment",
    );
}
#[test]
fn disclosure() {
    reject(|p| p["openings"] = json!([]), "missing final");
    reject(
        |p| p["openings"] = json!([p["openings"][0], p["openings"][0]]),
        "duplicate",
    );
    reject(
        |p| p["timestamps"] = json!([{"seq":1,"token":"AA"}]),
        "unsupported timestamp",
    );
}
#[test]
fn encoding() {
    reject(|p| p["extra"] = json!(true), "unknown field");
    reject(
        |p| {
            p["openings"][0].as_object_mut().unwrap().remove("stats");
        },
        "missing field",
    );
    reject(
        |p| {
            p["receipts"][0]["body"]
                .as_object_mut()
                .unwrap()
                .remove("previous");
        },
        "missing field",
    );
    reject(
        |p| p["receipts"][0] = json!([p["receipts"][0]["body"], p["receipts"][0]["sig"]]),
        "shape",
    );
    let dup = std::str::from_utf8(PACKAGE)
        .unwrap()
        .replacen('{', r#"{"version":"0.1","#, 1);
    assert!(verify(dup.as_bytes(), EXPORT, PINS, None).is_err());
}

#[test]
fn cli_rejects_wrong_file() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_omp-verify"))
        .args([
            "../examples/evidence.json",
            "../examples/history/export.txt",
            "--pins",
            "example-keys.json",
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("export digest mismatch"));
}
