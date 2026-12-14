//! Offline T1 evaluation. Only publisher-controlled policy supplies trust inputs.
mod token;
use super::*;

use std::collections::HashSet;
pub use token::{attach, request};

type Instant = Timestamp;
pub(crate) fn instant(s: &str) -> Result<Instant> {
    // Restrict Jiff's broader timestamp grammar and reject leap-second normalization.
    let raw = s.strip_suffix('Z').context("UTC time required")?;
    let (base, fraction) = raw.split_once('.').unwrap_or((raw, ""));
    ensure!(
        base.len() == 19
            && base
                .bytes()
                .zip(b"0000-00-00T00:00:00")
                .all(|(c, &expected)| {
                    if expected == b'0' {
                        c.is_ascii_digit()
                    } else {
                        c == expected
                    }
                })
            && &base[17..] != "60"
            && !raw.ends_with('.')
            && fraction.len() <= 9
            && fraction.bytes().all(|c| c.is_ascii_digit()),
        "invalid UTC time or precision"
    );
    Ok(s.parse()?)
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Stamp {
    pub seq: u64,
    pub token: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    simulation: Option<bool>,
    pub(crate) id: String,
    pub(crate) revision: u64,
    source: String,
    issued: String,
    expires: String,
    status_as_of: String,
    max_age_seconds: u64,
    issuer: String,
    operator: String,
    keys: Vec<Key>,
    authorities: Vec<Authority>,
    strict_retirement: bool,
    required: Vec<Requirement>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Requirement {
    seq: u64,
    #[serde(deserialize_with = "nullable")]
    deadline: Option<String>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Key {
    kid: String,
    key: String,
    status: State,
    start: String,
    #[serde(deserialize_with = "nullable")]
    end: Option<String>,
    #[serde(deserialize_with = "nullable")]
    cutoff: Option<String>,
}
#[derive(Deserialize, Serialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum State {
    Active,
    Retired,
    Compromised,
    Denied,
    Unknown,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Authority {
    operator: String,
    signer_sha256: String,
    policy_oid: String,
    root_der: String,
    crls: Vec<String>,
    max_accuracy_us: u64,
    status: State,
    #[serde(deserialize_with = "nullable")]
    independent: Option<bool>,
    #[serde(deserialize_with = "nullable")]
    fallback_us: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub policy: String,
    pub revision: u64,
    pub source: String,
    pub evaluated: String,
    pub status_as_of: String,
    pub expires: String,
    pub current: bool,
    pub witness_operator: String,
    pub receipts: Vec<Decision>,
    pub trusted_chain: bool,
    pub required_bounds_met: bool,
    pub missing_sequences: Vec<u64>,
}
#[derive(Debug, Serialize)]
pub struct Decision {
    pub seq: u64,
    pub issuer: String,
    pub kid: String,
    pub fingerprint: Option<String>,
    pub received: String,
    pub signature: &'static str,
    pub link: &'static str,
    pub witness: &'static str,
    pub reason: &'static str,
    pub timestamp: TimeResult,
    pub required: bool,
    pub deadline: Option<String>,
    pub requirement_met: Option<bool>,
}
#[derive(Debug, Default, Serialize)]
pub struct TimeResult {
    pub status: &'static str,
    pub reason: String,
    pub operator: Option<String>,
    pub policy_oid: Option<String>,
    pub generated: Option<String>,
    pub accuracy_us: Option<u64>,
    pub accuracy_source: Option<&'static str>,
    pub upper: Option<String>,
}
impl TimeResult {
    fn status(status: &'static str, reason: impl Into<String>) -> Self {
        Self {
            status,
            reason: reason.into(),
            ..Self::default()
        }
    }
}
impl Policy {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let p: Self = parse_object(bytes)?;
        ensure!(
            !p.id.trim().is_empty()
                && !p.source.trim().is_empty()
                && !p.operator.trim().is_empty()
                && p.revision > 0
                && p.max_age_seconds > 0,
            "incomplete policy"
        );
        ensure!(
            instant(&p.issued)? < instant(&p.expires)?,
            "invalid policy interval"
        );
        instant(&p.status_as_of)?;
        let mut keys = HashSet::new();
        let mut ids = HashSet::new();
        for k in &p.keys {
            ensure!(
                keys.insert(&k.key) && ids.insert(&k.kid),
                "duplicate witness key or alias"
            );
            let start = instant(&k.start)?;
            if let Some(s) = &k.end {
                ensure!(instant(s)? > start, "invalid key interval")
            }
            ensure!(
                k.status != State::Retired || k.end.is_some(),
                "retired key needs end"
            );
            if let Some(s) = &k.cutoff {
                instant(s)?;
                ensure!(
                    k.status == State::Compromised,
                    "unexpected compromise cutoff"
                )
            }
        }
        let mut authorities = HashSet::new();
        for a in &p.authorities {
            binary::<32>(&a.signer_sha256)?;
            ensure!(
                !a.operator.trim().is_empty() && authorities.insert(&a.signer_sha256),
                "empty operator or duplicate TSA signer"
            );
        }
        let mut required = HashSet::new();
        for r in &p.required {
            ensure!(
                r.seq > 0 && required.insert(r.seq),
                "invalid direct bound requirement"
            );
            if let Some(d) = &r.deadline {
                instant(d)?;
            }
        }
        Ok(p)
    }
    pub(super) fn simulation(&self) -> Option<bool> {
        if self.issuer == "https://witness.example"
            || self
                .keys
                .iter()
                .any(|k| include_str!("../example-keys.json").contains(&k.key))
        {
            Some(true)
        } else {
            self.simulation
        }
    }
    pub(super) fn pins(&self) -> Pins {
        Pins {
            issuer: self.issuer.clone(),
            keys: self
                .keys
                .iter()
                .map(|k| Pin {
                    kid: k.kid.clone(),
                    key: k.key.clone(),
                })
                .collect(),
        }
    }
    fn current(&self, now: Instant) -> Result<bool> {
        let status = instant(&self.status_as_of)?;
        Ok(instant(&self.issued)? <= now
            && now < instant(&self.expires)?
            && status <= now
            && u64::try_from((now - status).as_secs())? < self.max_age_seconds)
    }
}

fn lifecycle(
    k: &Key,
    received: Instant,
    upper: Option<Instant>,
    now: Instant,
    current: bool,
    strict: bool,
) -> Result<(&'static str, &'static str)> {
    let end = k.end.as_deref().map(instant).transpose()?;
    let cutoff = k.cutoff.as_deref().map(instant).transpose()?;
    if k.status == State::Denied || (k.status == State::Compromised && cutoff.is_none()) {
        return Ok(("rejected", "denied key or unknown compromise onset"));
    }
    if !current || k.status == State::Unknown {
        return Ok(("unresolved", "policy or status unavailable or stale"));
    }
    if received < instant(&k.start)?
        || received > now
        || end.is_some_and(|e| received >= e)
        || cutoff.is_some_and(|c| received >= c)
        || upper.is_some_and(|u| received > u)
    {
        return Ok((
            "rejected",
            "receipt time contradicts authorization or independent bound",
        ));
    }
    if k.status == State::Compromised || (strict && k.status == State::Retired) {
        if !upper.is_some_and(|u| end.is_none_or(|e| u < e) && cutoff.is_none_or(|c| u < c)) {
            return Ok(("unresolved", "no direct bound strictly before cutoff"));
        }
    } else if k.status == State::Retired {
        return Ok(("accepted", "retired key, relying on witness clock"));
    }
    Ok(("accepted", "authorized by local policy"))
}

pub(super) fn evaluate(
    p: &Package,
    policy: &Policy,
    now: Instant,
    checks: &[(&'static str, bool)],
) -> Result<Report> {
    let current = policy.current(now)?;
    let mut stamps = HashMap::new();
    ensure!(p.timestamps.len() <= 128, "timestamp work limit exceeded");
    for s in &p.timestamps {
        ensure!(
            s.seq > 0
                && s.seq <= p.receipts.len() as u64
                && stamps.insert(s.seq, &s.token).is_none(),
            "duplicate or out-of-range token"
        )
    }
    let mut out = Report {
        policy: policy.id.clone(),
        revision: policy.revision,
        source: policy.source.clone(),
        evaluated: now.to_string(),
        status_as_of: policy.status_as_of.clone(),
        expires: policy.expires.clone(),
        current,
        witness_operator: policy.operator.clone(),
        receipts: vec![],
        trusted_chain: true,
        required_bounds_met: true,
        missing_sequences: vec![],
    };
    let positions: HashMap<_, _> = policy.keys.iter().map(|k| (&k.kid, k)).collect();
    let mut requirements: HashMap<_, _> = policy.required.iter().map(|r| (r.seq, r)).collect();
    for (r, &(signature, linked)) in p.receipts.iter().zip(checks) {
        let b = &r.body;
        let key = positions.get(&b.kid).filter(|_| b.issuer == policy.issuer);
        let timestamp = match stamps.get(&b.seq) {
            None => TimeResult::status("missing", "no token"),
            Some(encoded) => token::check(encoded, r, policy, now, current).unwrap_or_else(|err| {
                let status = if err.is::<token::Unsupported>() || err.is::<std::io::Error>() {
                    "unresolved"
                } else {
                    "invalid"
                };
                TimeResult::status(status, format!("{err:#}"))
            }),
        };
        let upper = timestamp.upper.as_deref().map(instant).transpose()?;
        let (witness, reason) = match key {
            None => ("unresolved", "unknown issuer or key"),
            Some(_) if signature != "valid" => ("rejected", "signature failed"),
            Some(k) => lifecycle(
                k,
                instant(&b.received)?,
                upper,
                now,
                current,
                policy.strict_retirement,
            )?,
        };
        out.trusted_chain &= linked && witness == "accepted";
        let required = requirements.remove(&b.seq);
        let deadline = required.and_then(|r| r.deadline.clone());
        let limit = deadline.as_deref().map(instant).transpose()?;
        let met = required.map(|_| upper.is_some_and(|u| limit.is_none_or(|l| u <= l)));
        out.required_bounds_met &= met != Some(false);
        out.receipts.push(Decision {
            seq: b.seq,
            issuer: b.issuer.clone(),
            kid: b.kid.clone(),
            fingerprint: key.map(|k| binary::<32>(&k.key).map(hash)).transpose()?,
            received: b.received.clone(),
            signature,
            link: if linked { "valid" } else { "invalid" },
            witness,
            reason,
            timestamp,
            required: required.is_some(),
            deadline,
            requirement_met: met,
        });
    }
    out.missing_sequences = requirements.into_keys().collect();
    out.missing_sequences.sort_unstable();
    out.required_bounds_met &= out.missing_sequences.is_empty();
    Ok(out)
}

#[cfg(test)]
mod tests;
