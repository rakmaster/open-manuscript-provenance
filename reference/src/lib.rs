//! Experimental offline OMP 0.1 checks against caller-provided key pins.
mod history;
pub use history::longitudinal;
pub mod publisher;
pub mod trust;
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use ed25519_dalek::{Signature, VerifyingKey};
pub use history::HistorySummary;
pub use history::activity::{ActivityRow, ActivitySummary};
pub use jiff::Timestamp;
use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, io::Read};

const MAX: u64 = (1 << 53) - 1;
// Serde also accepts positional arrays for structs. Require the object form.
// Decode into typed fields first so duplicate fields are rejected before comparison.
fn parse_object<T: serde::de::DeserializeOwned + Serialize>(bytes: &[u8]) -> Result<T> {
    let value: T = serde_json::from_slice(bytes)?;
    ensure!(
        serde_json::to_value(&value)? == serde_json::from_slice::<serde_json::Value>(bytes)?,
        "unexpected JSON shape"
    );
    Ok(value)
}

fn binary<const N: usize>(s: &str) -> Result<[u8; N]> {
    ensure!(s.len() == (N * 8).div_ceil(6), "wrong binary length");
    let mut bytes = [0; N];
    B64.decode_slice(s, &mut bytes)
        .context("invalid base64url")?;
    Ok(bytes)
}
// All schema keys are fixed ASCII. Only safe unsigned integers are allowed.
// Sorting JSON objects therefore suffices for this restricted JCS domain.
fn canonical(v: &impl Serialize) -> Result<Vec<u8>> {
    let mut value = serde_json::to_value(v)?;
    value.sort_all_objects();
    Ok(serde_json::to_vec(&value)?)
}
fn tagged(tag: &str, v: &impl Serialize) -> Result<Vec<u8>> {
    let mut bytes = format!("omp/0.1/{tag}\0").into_bytes();
    bytes.extend(canonical(v)?);
    Ok(bytes)
}
fn hash(b: impl AsRef<[u8]>) -> String {
    B64.encode(Sha256::digest(b))
}
// Explicit null is meaningful. Never silently fill an absent signed field.
fn nullable<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Option<T>, D::Error> {
    Option::deserialize(d)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pins {
    issuer: String,
    keys: Vec<Pin>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pin {
    kid: String,
    key: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Package {
    version: String,
    receipts: Vec<Receipt>,
    openings: Vec<Opening>,
    timestamps: Vec<trust::Stamp>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    body: Body,
    sig: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Body {
    version: String,
    issuer: String,
    kid: String,
    project: String,
    seq: u64,
    #[serde(deserialize_with = "nullable")]
    previous: Option<String>,
    commitment: String,
    received: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Opening {
    project: String,
    seq: u64,
    nonce: String,
    kind: String,
    file_hash: String,
    #[serde(deserialize_with = "nullable")]
    stats: Option<Stats>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stats {
    typed: u64,
    pasted: u64,
    imported: u64,
    deleted: u64,
}

#[derive(Debug, Serialize)]
pub struct Summary {
    pub issuer: String,
    pub project: String,
    pub export_hash: String,
    pub receipts: usize,
    pub disclosed: usize,
    pub clock_regressions: Vec<u64>,
    pub history: Option<HistorySummary>,
    pub activity: Option<ActivitySummary>,
    pub trust: Option<trust::Report>,
    pub scope: &'static str,
}

/// Verify an export stream and optionally its canonical H1 file.
/// Pins are an external input. This does not implement T1 or assign P1 levels.
pub fn verify(
    package: &[u8],
    export: impl Read,
    pins: &[u8],
    history: Option<&[u8]>,
) -> Result<Summary> {
    verify_with_activity(package, export, pins, history, None)
}

/// Check S1 only when explicitly supplied. A disclosed activity file requires H1.
pub fn verify_with_activity(
    package: &[u8],
    export: impl Read,
    pins: &[u8],
    history: Option<&[u8]>,
    activity: Option<&[u8]>,
) -> Result<Summary> {
    run(
        package,
        export,
        parse_object(pins).context("key pins")?,
        history,
        activity,
        None,
    )
}

/// Evaluate every receipt at an independently selected UTC instant.
pub fn verify_with_policy(
    package: &[u8],
    export: impl Read,
    policy: &trust::Policy,
    now: Timestamp,
    history: Option<&[u8]>,
    activity: Option<&[u8]>,
) -> Result<Summary> {
    run(
        package,
        export,
        policy.pins(),
        history,
        activity,
        Some((policy, now)),
    )
}
fn run(
    package: &[u8],
    export: impl Read,
    pins: Pins,
    history: Option<&[u8]>,
    activity: Option<&[u8]>,
    policy: Option<(&trust::Policy, Timestamp)>,
) -> Result<Summary> {
    ensure!(
        activity.is_none() || history.is_some(),
        "S1 requires H1 history"
    );

    let p: Package = parse_object(package).context("package")?;
    ensure!(p.version == "0.1", "unsupported OMP version");
    ensure!(
        policy.is_some() || p.timestamps.is_empty(),
        "unsupported timestamp evidence in pins mode, supply --policy"
    );

    let ChainChecks {
        signatures: checks,
        regressions: clock_regressions,
    } = check_chain(&p, pins, policy.is_none())?;
    let project = &p.receipts[0].body.project;
    let openings = check_openings(&p)?;
    let last = openings[&(p.receipts.len() as u64)];
    let export_hash = file_digest(export)?;
    ensure!(export_hash == last.file_hash, "export digest mismatch");
    let (history, activity) = if let Some(bytes) = history {
        let (summary, graph) = check_history(&p, &openings, bytes)?;
        let checked = if let Some(raw) = activity {
            Some(check_activity(&p, &openings, &graph, raw)?)
        } else {
            None
        };
        (Some(summary), checked)
    } else {
        (None, None)
    };
    let trust = policy
        .map(|(policy, now)| trust::evaluate(&p, policy, now, &checks))
        .transpose()?;
    // Untrusted metadata must not be published as verified writing activity.
    let disclose = trust.as_ref().is_none_or(|report| report.trusted_chain);
    Ok(Summary {
        issuer: p.receipts[0].body.issuer.clone(),
        project: project.clone(),
        export_hash,
        receipts: p.receipts.len(),
        disclosed: p.openings.len(),
        clock_regressions,
        history: history.filter(|_| disclose),
        activity: activity.filter(|_| disclose),
        trust,
        scope: if policy.is_some() {
            "See trust decisions before relying on results. Activity is client-reported. No certification or authorship determination."
        } else {
            "Pinned signatures only. No T1, certification or authorship determination."
        },
    })
}

struct ChainChecks {
    signatures: Vec<(&'static str, bool)>,
    regressions: Vec<u64>,
}
fn check_chain(p: &Package, pins: Pins, strict: bool) -> Result<ChainChecks> {
    let mut checks = vec![];
    let origin = url::Url::parse(&pins.issuer)?;
    ensure!(
        origin.scheme() == "https" && origin.origin().ascii_serialization() == pins.issuer,
        "expected canonical HTTPS issuer origin"
    );
    let mut keys = HashMap::new();
    for pin in pins.keys {
        let key = VerifyingKey::from_bytes(&binary(&pin.key)?)
            .map_err(|_| anyhow::anyhow!("bad Ed25519 key"))?;
        ensure!(
            !key.is_weak() && !pin.kid.is_empty() && keys.insert(pin.kid, key).is_none(),
            "weak key, empty or duplicate kid"
        );
    }
    let project = &p.receipts.first().context("no receipts")?.body.project;
    binary::<16>(project)?;
    let mut previous = None;
    let mut clock_regressions = vec![];
    for (i, r) in p.receipts.iter().enumerate() {
        let b = &r.body;
        let seq = i as u64 + 1;
        ensure!(
            b.seq == seq && seq <= MAX && b.version == p.version && b.project == *project,
            "receipt {seq}: sequence, project or version mismatch"
        );
        ensure!(
            b.issuer == p.receipts[0].body.issuer && !b.kid.is_empty(),
            "mixed issuer or empty kid"
        );
        let linked = b.previous == previous;
        if strict {
            ensure!(linked, "receipt {seq}: broken link");
        }
        binary::<32>(&b.commitment)?;
        ensure!(b.received.len() == 20, "noncanonical received time");
        trust::instant(&b.received).context("invalid received time")?;
        let sig = Signature::from_bytes(&binary(&r.sig)?);
        let signature = match keys.get(&b.kid).filter(|_| b.issuer == pins.issuer) {
            None => "unresolved",
            Some(k) if k.verify_strict(&tagged("body", b)?, &sig).is_ok() => "valid",
            Some(_) => "invalid",
        };
        if strict {
            ensure!(b.issuer == pins.issuer, "receipt {seq}: unpinned issuer");
            ensure!(
                signature != "unresolved",
                "receipt {seq}: unknown witness key"
            );
            ensure!(signature == "valid", "receipt {seq}: invalid signature");
        }
        checks.push((signature, linked));
        if i > 0 && b.received < p.receipts[i - 1].body.received {
            clock_regressions.push(seq)
        }
        previous = Some(hash(tagged("receipt", r)?));
    }

    Ok(ChainChecks {
        signatures: checks,
        regressions: clock_regressions,
    })
}
type Openings<'a> = HashMap<u64, &'a Opening>;
// Keep independently verified openings available for diagnostic checks.
// A duplicate sequence is ambiguous even if one opening validates.
fn inspect_openings(p: &Package) -> (Openings<'_>, Vec<String>) {
    let mut openings = HashMap::new();
    let mut errors = vec![];
    let mut seen = std::collections::HashSet::new();
    for o in &p.openings {
        if !seen.insert(o.seq) {
            openings.remove(&o.seq);
            errors.push(format!("duplicate opening {}", o.seq));
            continue;
        }
        match check_opening(p, o) {
            Ok(()) => {
                openings.insert(o.seq, o);
            }
            Err(err) => errors.push(format!("opening {}: {err}", o.seq)),
        }
    }
    (openings, errors)
}
fn check_opening(p: &Package, o: &Opening) -> Result<()> {
    let project = &p.receipts.first().context("no receipts")?.body.project;
    ensure!(
        (1..=p.receipts.len() as u64).contains(&o.seq),
        "out-of-range opening"
    );
    ensure!(
        o.project == *project && matches!(o.kind.as_str(), "draft" | "export"),
        "bad opening project or kind"
    );
    binary::<32>(&o.nonce)?;
    binary::<32>(&o.file_hash)?;
    if let Some(s) = &o.stats {
        ensure!(
            [s.typed, s.pasted, s.imported, s.deleted]
                .into_iter()
                .all(|v| v <= MAX),
            "unsafe stat"
        )
    }
    ensure!(
        hash(tagged("checkpoint", o)?) == p.receipts[o.seq as usize - 1].body.commitment,
        "commitment mismatch"
    );

    Ok(())
}
fn check_openings(p: &Package) -> Result<Openings<'_>> {
    let n = p.receipts.len() as u64;
    let (openings, errors) = inspect_openings(p);
    if let Some(err) = errors.first() {
        anyhow::bail!("{err}")
    }
    let last = openings.get(&n).context("missing final opening")?;
    ensure!(last.kind == "export", "final opening must be export");

    Ok(openings)
}
fn file_digest(mut export: impl Read) -> Result<String> {
    let mut digest = Sha256::new();
    let mut buf = [0; 65536];
    loop {
        let count = export.read(&mut buf)?;
        if count == 0 {
            break;
        }
        digest.update(&buf[..count]);
    }
    let export_hash = B64.encode(digest.finalize());

    Ok(export_hash)
}
fn check_history(
    p: &Package,
    openings: &Openings,
    bytes: &[u8],
) -> Result<(HistorySummary, history::History)> {
    let n = p.receipts.len() as u64;
    let last = openings[&n];
    let draft = openings.get(&(n - 1)).context("missing history opening")?;
    ensure!(
        draft.kind == "draft" && draft.stats.is_none() && last.stats.is_none(),
        "invalid H1 pair"
    );
    ensure!(hash(bytes) == draft.file_hash, "history digest mismatch");

    history::validate(bytes, &last.project, &last.file_hash)
}
fn check_activity(
    p: &Package,
    openings: &Openings,
    graph: &history::History,
    raw: &[u8],
) -> Result<ActivitySummary> {
    let n = p.receipts.len() as u64;
    let draft = openings[&(n - 1)];
    ensure!(n >= 3, "S1 requires three receipts");
    let opening = openings.get(&(n - 2)).context("missing activity opening")?;
    ensure!(
        opening.kind == "draft" && opening.stats.is_none(),
        "invalid S1 opening"
    );
    ensure!(hash(raw) == opening.file_hash, "activity digest mismatch");
    let receipt = &p.receipts[n as usize - 3].body;
    history::activity::validate(raw, graph, &draft.file_hash, &receipt.received[..10])
}
