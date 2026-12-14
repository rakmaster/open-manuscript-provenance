use super::*;
use ed25519_dalek::{Signer, SigningKey};
use serde_json::json;
const EXAMPLE: &[u8] = include_bytes!("../../example-policy.json");
const PACKAGE: &[u8] = include_bytes!("../../../examples/evidence.json");
const EXPORT: &[u8] = include_bytes!("../../../examples/export.txt");

fn policy() -> Policy {
    Policy::parse(EXAMPLE).unwrap()
}
fn now() -> Instant {
    instant("2026-12-14T00:00:00Z").unwrap()
}
fn report(p: &Policy, bytes: &[u8]) -> Report {
    verify_with_policy(bytes, EXPORT, p, now(), None, None)
        .unwrap()
        .trust
        .unwrap()
}
#[test]
fn absent_bounds_and_unknown_key() {
    let mut p = policy();
    p.required.push(Requirement {
        seq: 2,
        deadline: None,
    });
    let r = report(&p, PACKAGE);
    assert!(r.trusted_chain && !r.required_bounds_met);
    assert_eq!(r.receipts[1].timestamp.status, "missing");
    p.keys.clear();
    let r = report(&p, PACKAGE);
    assert!(!r.trusted_chain);
    assert_eq!(r.receipts[0].signature, "unresolved");
}
#[test]
fn stale_and_future_policy() {
    let mut p = policy();
    p.max_age_seconds = 1;
    let r = report(&p, PACKAGE);
    assert!(!r.current && !r.trusted_chain);
    assert_eq!(r.receipts[0].signature, "valid");
    assert_eq!(r.receipts[0].witness, "unresolved");
    assert!(
        !policy()
            .current(instant("2026-11-01T00:00:00Z").unwrap())
            .unwrap()
    );
    assert!(
        !policy()
            .current(instant("2027-01-01T00:00:00Z").unwrap())
            .unwrap()
    );
}
#[test]
fn rotation_and_invalid_signature() {
    let mut p = policy();
    let mut body: Package = parse_object(PACKAGE).unwrap();
    let next = SigningKey::from_bytes(&[42; 32]);
    let r = &mut body.receipts[1];
    p.keys[0].status = State::Retired;
    p.keys[0].end = Some(r.body.received.clone());
    p.keys[1].start = r.body.received.clone();
    p.keys[1].key = B64.encode(next.verifying_key().as_bytes());
    r.body.kid = p.keys[1].kid.clone();
    r.sig = B64.encode(next.sign(&tagged("body", &r.body).unwrap()).to_bytes());
    let raw = canonical(&body).unwrap();
    assert!(!report(&p, &raw).trusted_chain);
    p.strict_retirement = false;
    assert!(report(&p, &raw).trusted_chain);
    body.receipts[1].sig = B64.encode([0; 64]);
    let invalid = report(&p, &canonical(&body).unwrap());
    assert!(!invalid.trusted_chain);
    assert_eq!(invalid.receipts[1].signature, "invalid");
}
#[test]
fn cutoff_is_exclusive() {
    let mut k = policy().keys.remove(0);
    let recv = instant("2026-12-01T00:00:00Z").unwrap();
    let c = instant("2026-12-02T00:00:00Z").unwrap();
    k.status = State::Compromised;
    assert_eq!(
        lifecycle(&k, recv, None, now(), true, false).unwrap().0,
        "rejected"
    );
    k.cutoff = Some("2026-12-02T00:00:00Z".into());
    for (upper, outcome) in [
        (None, "unresolved"),
        (Some(c), "unresolved"),
        (Some(c - jiff::SignedDuration::from_nanos(1)), "accepted"),
        (Some(recv - jiff::SignedDuration::from_secs(1)), "rejected"),
    ] {
        assert_eq!(
            lifecycle(&k, recv, upper, now(), true, false).unwrap().0,
            outcome
        )
    }
}
#[test]
fn duplicate_alias_and_bad_references() {
    let mut p: serde_json::Value = serde_json::from_slice(EXAMPLE).unwrap();
    p["keys"][1]["key"] = p["keys"][0]["key"].clone();
    assert!(Policy::parse(&canonical(&p).unwrap()).is_err());
    let mut package: serde_json::Value = serde_json::from_slice(PACKAGE).unwrap();
    for seq in [0, 1, 3] {
        package["timestamps"] = json!([{"seq":1,"token":"AA"},{"seq":seq,"token":"AA"}]);
        assert!(
            verify_with_policy(
                &canonical(&package).unwrap(),
                EXPORT,
                &policy(),
                now(),
                None,
                None
            )
            .is_err()
        );
    }
}
#[test]
fn fresh_request_binds_signed_object() {
    use der::Decode;
    let req = || {
        x509_tsp::TimeStampReq::from_der(&request(PACKAGE, 2, "1.3.6.1.4.1.32473.1").unwrap())
            .unwrap()
    };
    let a = req();
    assert_ne!(a.nonce, req().nonce);
    let p: Package = parse_object(PACKAGE).unwrap();
    assert_eq!(
        B64.encode(a.message_imprint.hashed_message.as_bytes()),
        hash(canonical(&p.receipts[1]).unwrap())
    );
}

#[test]
fn broken_link_and_signature_are_both_reported() {
    let mut p: Package = parse_object(PACKAGE).unwrap();
    p.receipts[1].body.previous = None;
    let r = report(&policy(), &canonical(&p).unwrap());
    assert!(!r.trusted_chain);
    assert_eq!(r.receipts[1].link, "invalid");
    assert_eq!(r.receipts[1].signature, "invalid");
}

#[test]
fn publisher_requires_explicit_mode_and_complete_live_checks() {
    // In-memory control for the live branch only. No credentials or reports leave this test.
    let mut p = policy();
    p.issuer = "https://publisher.invalid".into();
    p.keys.truncate(1);
    let sk = SigningKey::from_bytes(&[35; 32]);
    p.keys[0].key = B64.encode(sk.verifying_key().as_bytes());
    let mut package: Package = parse_object(PACKAGE).unwrap();
    let mut previous = None;
    for r in &mut package.receipts {
        r.body.issuer = p.issuer.clone();
        r.body.previous = previous;
        r.sig = B64.encode(sk.sign(&tagged("body", &r.body).unwrap()).to_bytes());
        previous = Some(hash(tagged("receipt", r).unwrap()));
    }
    let raw = canonical(&package).unwrap();
    let rules=publisher::Criteria::parse(br#"{"id":"control","revision":1,"minimum":"E1","history":false,"sessions":null,"bounds":[]}"#).unwrap();
    for mode in [Some(false), Some(true), None] {
        p.simulation = mode;
        let r = publisher::report(
            &raw,
            Some(&mut &EXPORT[..]),
            &p,
            now(),
            Some(&rules),
            None,
            None,
        )
        .unwrap();
        assert_eq!(r.outcome, publisher::Outcome::Met);
        assert_eq!(r.production_eligible, mode == Some(false));
        assert_eq!(r.success(), r.production_eligible);
        let unassessed =
            publisher::report(&raw, Some(&mut &EXPORT[..]), &p, now(), None, None, None).unwrap();
        assert!(!unassessed.success());
    }
}

#[test]
fn utc_precision_and_calendar_boundaries() {
    let next = instant("2024-03-01T00:00:00Z").unwrap();
    let previous = instant("2024-02-29T23:59:59.999999999Z").unwrap();
    assert_eq!((previous - next).as_nanos(), -1);
    assert_eq!(instant(&previous.to_string()).unwrap(), previous);
    for invalid in [
        "2025-02-29T00:00:00Z",
        "2024-02-29T23:59:60Z",
        "2024-03-01T00:00:00.0000000001Z",
        "2024-03-01T00:00:00+00:00",
        "2024-03-01T00:00:00.Z",
        "2024-03-01T00:00:00Z[UTC]",
    ] {
        assert!(instant(invalid).is_err(), "{invalid}");
    }
}
