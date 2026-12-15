use omp_verify::{
    publisher::{Check, Criteria, Level, Outcome, Report, report},
    trust::Policy,
};
use serde_json::{Value, json};
const PACKAGE: &[u8] = include_bytes!("../../examples/activity/evidence.json");
const EXPORT: &[u8] = include_bytes!("../../examples/history/export.txt");
const HISTORY: &[u8] = include_bytes!("../../examples/history/history.json");
const ACTIVITY: &[u8] = include_bytes!("../../examples/activity/activity.json");
const POLICY: &[u8] = include_bytes!("../example-policy.json");
const CRITERIA: &[u8] = include_bytes!("../example-criteria.json");
fn evaluate<'a>(
    p: &'a Policy,
    c: Option<&'a Criteria>,
    pkg: &[u8],
    mut export: &[u8],
    h: Option<&[u8]>,
    s: Option<&[u8]>,
) -> Report<'a> {
    report(
        pkg,
        Some(&mut export),
        p,
        "2026-12-14T00:00:00Z".parse().unwrap(),
        c,
        h,
        s,
    )
    .unwrap()
}
fn rules(s: Option<&str>) -> Criteria {
    Criteria::parse(&serde_json::to_vec(&json!({"id":"Publisher","revision":1,"minimum":"E1","history":false,"sessions":s,"bounds":[]})).unwrap()).unwrap()
}
#[test]
fn matches_js_fixture() {
    let p = Policy::parse(POLICY).unwrap();
    let c = Criteria::parse(CRITERIA).unwrap();
    let r = evaluate(&p, Some(&c), PACKAGE, EXPORT, Some(HISTORY), Some(ACTIVITY));
    assert_eq!(r.level, Some(Level::E1));
    assert_eq!(r.outcome, Outcome::NotDemonstrated);
    assert_eq!(r.requirements["history"], Outcome::Met);
    assert_eq!(
        r.subject.package_digest.as_deref(),
        Some("tEHuZv8XktOsuMIn8LSqRPPw-84KjQssedgcj_1EnC4")
    );
    assert!(r.designation.contains("SIMULATION ONLY"));
    assert!(!r.success());
}
#[test]
fn disclose_only_when_trusted() {
    let p = Policy::parse(POLICY).unwrap();
    let r = evaluate(
        &p,
        None,
        PACKAGE,
        &EXPORT[1..],
        Some(HISTORY),
        Some(ACTIVITY),
    );
    assert_eq!(r.level, None);
    assert_eq!(r.subject.comparison, Check::Failed);
    assert_eq!(r.outcome, Outcome::NotEvaluated);
    assert!(r.history.is_none() && r.activity.is_none());
    let missing = report(
        PACKAGE,
        None,
        &p,
        "2026-12-14T00:00:00Z".parse().unwrap(),
        None,
        None,
        None,
    )
    .unwrap();
    assert_eq!(missing.level, None);
    assert_eq!(missing.subject.comparison, Check::Unavailable);
}
#[test]
fn optional_failures_visible() {
    let p = Policy::parse(POLICY).unwrap();
    let c = rules(None);
    let r = evaluate(
        &p,
        Some(&c),
        PACKAGE,
        EXPORT,
        Some(HISTORY),
        Some(&ACTIVITY[1..]),
    );
    assert_eq!(r.level, Some(Level::E1));
    assert_eq!(r.outcome, Outcome::Met);
    assert_eq!(r.activity_status, Check::Failed);
    assert!(r.activity.is_none() && r.history.is_some() && !r.success());
    let r = evaluate(&p, Some(&c), PACKAGE, EXPORT, Some(&HISTORY[1..]), None);
    assert_eq!(r.history_status, Check::Failed);
    assert_eq!(r.level, Some(Level::E1));
}
#[test]
fn disclosure_modes() {
    let p = Policy::parse(POLICY).unwrap();
    for mode in ["file", "nonempty", "all"] {
        let c = rules(Some(mode));
        let full = evaluate(&p, Some(&c), PACKAGE, EXPORT, Some(HISTORY), Some(ACTIVITY));
        assert_eq!(full.outcome, Outcome::Met);
        assert!(!full.success());
        assert_eq!(full.blockers, ["simulation"]);
        let private = evaluate(&p, Some(&c), PACKAGE, EXPORT, Some(HISTORY), None);
        assert_eq!(private.level, full.level);
        assert_eq!(private.outcome, Outcome::NotDemonstrated);
    }
}
#[test]
fn unresolved_and_definitive_failure() {
    let mut snapshot: Value = serde_json::from_slice(POLICY).unwrap();
    snapshot["max_age_seconds"] = 1.into();
    let p = Policy::parse(&serde_json::to_vec(&snapshot).unwrap()).unwrap();
    let c = rules(None);
    let r = evaluate(&p, Some(&c), PACKAGE, EXPORT, None, None);
    assert_eq!(r.level, None);
    assert_eq!(r.outcome, Outcome::Undetermined);
    let r = evaluate(&p, Some(&c), PACKAGE, &EXPORT[1..], None, None);
    assert_eq!(r.outcome, Outcome::NotDemonstrated);
    assert!(r.exceptions.iter().any(|e| e.contains("unresolved")));
    assert!(r.exceptions.iter().any(|e| e.contains("mismatch")));
}
#[test]
fn bad_opening_and_malformed_json() {
    let p = Policy::parse(POLICY).unwrap();
    let mut pkg: Value = serde_json::from_slice(PACKAGE).unwrap();
    pkg["openings"][0]["file_hash"] = pkg["openings"][1]["file_hash"].clone();
    let r = evaluate(
        &p,
        None,
        &serde_json::to_vec(&pkg).unwrap(),
        EXPORT,
        None,
        None,
    );
    assert_eq!(r.subject.openings, Check::Failed);
    assert!(r.level.is_none() && r.trust.is_some());
    let invalid = evaluate(&p, None, b"{", EXPORT, None, None);
    assert!(invalid.level.is_none() && invalid.subject.package_digest.is_none());
}
#[test]
fn html_escapes_policy_fields() {
    let mut snapshot: Value = serde_json::from_slice(POLICY).unwrap();
    snapshot["id"] = "</pre><script>alert(1)</script>".into();
    let p = Policy::parse(&serde_json::to_vec(&snapshot).unwrap()).unwrap();
    let html = evaluate(&p, None, PACKAGE, EXPORT, None, None)
        .html()
        .unwrap();
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;") && html.contains("SIMULATION ONLY"));
}
#[test]
fn rejects_policy_ambiguity() {
    let mut c: Value = serde_json::from_slice(CRITERIA).unwrap();
    c["bounds"] = json!([c["bounds"][0], c["bounds"][0]]);
    assert!(Criteria::parse(&serde_json::to_vec(&c).unwrap()).is_err());
    c["bounds"] = json!([]);
    c["minimum"] = "E4".into();
    assert!(Criteria::parse(&serde_json::to_vec(&c).unwrap()).is_err());
}

#[test]
fn reviewed_intake_cases() {
    let p = Policy::parse(POLICY).unwrap();
    let no_rules = evaluate(&p, None, PACKAGE, EXPORT, None, None);
    assert_eq!(no_rules.blockers, ["simulation", "editorial_not_evaluated"]);
    assert!(!no_rules.success());
    let mut snapshot: Value = serde_json::from_slice(POLICY).unwrap();
    snapshot["simulation"] = false.into();
    snapshot["required"] = json!([{"seq":3,"deadline":null}]);
    let p = Policy::parse(&serde_json::to_vec(&snapshot).unwrap()).unwrap();
    let c = rules(None);
    let r = evaluate(&p, Some(&c), PACKAGE, EXPORT, Some(HISTORY), None);
    assert_eq!(r.outcome, Outcome::Met);
    assert_eq!(r.level, Some(Level::E1));
    assert_eq!(r.blockers, ["simulation", "trust_bound_unmet"]);
    assert!(!r.success());
    let html = r.html().unwrap();
    assert!(html.contains("Not eligible") && html.contains("Editorial criteria · <b>Met"));
}

#[test]
fn roles_follow_the_bound_files() {
    let p = Policy::parse(POLICY).unwrap();
    let mut v: Value = serde_json::from_slice(CRITERIA).unwrap();
    v["bounds"] = json!([{"role":"export","deadline":null},{"role":"history","deadline":null},{"role":"activity","deadline":null},{"seq":1,"deadline":null}]);
    let c = Criteria::parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    let r = evaluate(&p, Some(&c), PACKAGE, EXPORT, Some(HISTORY), Some(ACTIVITY));
    assert_eq!(
        r.bounds.iter().map(|b| b.seq).collect::<Vec<_>>(),
        [Some(3), Some(2), Some(1), Some(1)]
    );
    let short = evaluate(
        &p,
        Some(&c),
        include_bytes!("../../examples/evidence.json"),
        include_bytes!("../../examples/export.txt"),
        None,
        None,
    );
    assert_eq!(short.bounds[0].seq, Some(2));
    assert_eq!(short.bounds[1].seq, None);
    assert_eq!(short.bounds[2].seq, None);
    assert_eq!(short.bounds[3].seq, Some(1));
    for invalid in [
        json!({"seq":1,"role":"export","deadline":null}),
        json!({"role":"other","deadline":null}),
        json!({"deadline":null}),
    ] {
        v["bounds"] = json!([invalid]);
        assert!(Criteria::parse(&serde_json::to_vec(&v).unwrap()).is_err());
    }
}

#[test]
fn mandatory_profile_blocks_standalone_p1_even_when_criteria_met() {
    let p = Policy::parse(POLICY).unwrap();
    let mut v: Value =
        serde_json::from_slice(include_bytes!("../example-l1-criteria.json")).unwrap();
    v["minimum"] = "E1".into();
    let c = Criteria::parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    let r = evaluate(&p, Some(&c), PACKAGE, EXPORT, Some(HISTORY), None);
    assert_eq!(r.outcome, Outcome::Met);
    assert!(r.blockers.contains(&"required_L1_not_evaluated"));
    assert!(!r.success());
    let hash = r.criteria_digest.as_ref().unwrap();
    assert!(r.html().unwrap().contains(hash));
    v["longitudinal"]["minimum_seconds"] = 0.into();
    let other = Criteria::parse(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert_ne!(
        evaluate(&p, Some(&other), PACKAGE, EXPORT, Some(HISTORY), None).criteria_digest,
        r.criteria_digest
    );
}

#[test]
fn saved_l1_requires_explicit_valid_rules() {
    let mut v: Value =
        serde_json::from_slice(include_bytes!("../example-l1-criteria.json")).unwrap();
    let rule = v["longitudinal"].clone();
    for invalid in [Value::Null, json!({}), json!(false)] {
        v["longitudinal"] = invalid;
        assert!(Criteria::parse(&serde_json::to_vec(&v).unwrap()).is_err());
    }
    for (field, bad) in [
        ("minimum_points", json!(1)),
        ("minimum_seconds", json!(9007199254740992u64)),
        ("unknown", json!(true)),
        ("plain_text", Value::Null),
    ] {
        v["longitudinal"] = rule.clone();
        v["longitudinal"][field] = bad;
        assert!(Criteria::parse(&serde_json::to_vec(&v).unwrap()).is_err());
    }
}
