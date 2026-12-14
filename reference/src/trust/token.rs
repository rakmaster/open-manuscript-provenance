use super::*;
use anyhow::bail;
use cms::cert::x509::ext::pkix::{ExtendedKeyUsage, KeyUsage};
use cms::{
    cert::{
        CertificateChoices,
        x509::{
            Certificate,
            crl::CertificateList,
            ext::{Extensions, pkix::name::GeneralName},
            spki::AlgorithmIdentifier,
        },
    },
    signed_data::{SignedData, SignerIdentifier},
};
use der::{
    Any, Decode, Encode, Sequence, Tag, Tagged,
    asn1::{Int, OctetString},
    oid::ObjectIdentifier,
};
use std::{fs, path::Path, process::Command};
use x509_tsp::{Accuracy, MessageImprint, TimeStampReq, TimeStampResp, TimeStampToken, TspVersion};

#[derive(Debug)]
pub(super) struct Unsupported(&'static str);
impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Unsupported {}

const SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.1");
const LIMIT: usize = 1024 * 1024;

// The generic DER GeneralizedTime implementation only supports whole seconds.
// Preserve RFC 3161 fractional seconds and reject precision we cannot represent.
#[derive(Sequence)]
struct Info {
    version: TspVersion,
    policy: ObjectIdentifier,
    imprint: MessageImprint,
    serial: Int,
    time: Any,
    #[asn1(optional = "true")]
    accuracy: Option<Accuracy>,
    #[asn1(default = "Default::default")]
    ordering: bool,
    #[asn1(optional = "true")]
    nonce: Option<Int>,
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT", optional = "true")]
    tsa: Option<GeneralName>,
    #[asn1(context_specific = "1", tag_mode = "IMPLICIT", optional = "true")]
    extensions: Option<Extensions>,
}
fn generated(time: &Any) -> Result<Instant> {
    ensure!(
        time.tag() == Tag::GeneralizedTime,
        "expected GeneralizedTime"
    );
    let text = std::str::from_utf8(time.value())?
        .strip_suffix('Z')
        .context("non-UTC genTime")?;
    let (base, frac) = text.split_once('.').unwrap_or((text, ""));
    ensure!(
        frac.len() <= 9,
        Unsupported("unsupported genTime precision")
    );
    ensure!(
        base.len() == 14
            && base.bytes().all(|x| x.is_ascii_digit())
            && frac.bytes().all(|x| x.is_ascii_digit())
            && !text.ends_with('.')
            && !frac.ends_with('0'),
        "invalid genTime or unsupported precision"
    );
    let t = NaiveDateTime::parse_from_str(text, "%Y%m%d%H%M%S%.f")?.and_utc();
    ensure!(
        t.timestamp_subsec_nanos() < 1_000_000_000,
        Unsupported("unsupported leap second")
    );
    Ok(t)
}
fn accuracy(a: &Accuracy) -> Result<u64> {
    let mut us = a
        .seconds
        .unwrap_or(0)
        .checked_mul(1_000_000)
        .context("accuracy overflow")?;
    for (part, factor) in [(a.millis, 1000), (a.micros, 1)] {
        if let Some(v) = part {
            ensure!((1..=999).contains(&v), "out of range accuracy");
            us = us
                .checked_add(v as u64 * factor)
                .context("accuracy overflow")?;
        }
    }
    Ok(us)
}

fn imprint(r: &Receipt) -> Result<MessageImprint> {
    Ok(MessageImprint {
        hash_algorithm: AlgorithmIdentifier {
            oid: SHA256,
            parameters: Some(Any::null()),
        },
        hashed_message: OctetString::new(Sha256::digest(canonical(r)?).to_vec())?,
    })
}
fn select(p: &Package, seq: u64) -> Result<&Receipt> {
    ensure!(
        p.version == "0.1" && seq > 0 && seq <= p.receipts.len() as u64,
        "invalid sequence or version"
    );
    let r = &p.receipts[seq as usize - 1];
    ensure!(
        r.body.seq == seq && !p.timestamps.iter().any(|s| s.seq == seq),
        "wrong sequence or already timestamped"
    );
    Ok(r)
}
/// Generate a DER request. Transport is deliberately left to the caller.
pub fn request(package: &[u8], seq: u64, oid: &str) -> Result<Vec<u8>> {
    let p: Package = parse_object(package)?;
    let mut random = [0u8; 25];
    random[0] = 1;
    getrandom::fill(&mut random[1..])?;
    let bytes = TimeStampReq {
        version: TspVersion::V1,
        message_imprint: imprint(select(&p, seq)?)?,
        req_policy: Some(
            oid.parse()
                .map_err(|_| anyhow::anyhow!("invalid policy OID"))?,
        ),
        nonce: Some(Int::new(&random)?),
        cert_req: true,
        extensions: None,
    }
    .to_der()?;
    TimeStampReq::from_der(&bytes).context("unsupported request encoding or policy OID")?;
    Ok(bytes)
}
/// Return a new package only for an approved reply matching the original request.
pub fn attach(
    package: &[u8],
    seq: u64,
    query: &[u8],
    response: &[u8],
    policy: &Policy,
    now: Instant,
) -> Result<Vec<u8>> {
    ensure!(
        response.len() <= LIMIT && query.len() <= 4096,
        "response or request too large"
    );
    let mut p: Package = parse_object(package)?;
    let r = select(&p, seq)?;
    let q = TimeStampReq::from_der(query)?;
    ensure!(
        q.to_der()? == query
            && q.message_imprint == imprint(r)?
            && q.cert_req
            && q.extensions.is_none()
            && q.nonce
                .as_ref()
                .is_some_and(|n| n.as_bytes().len() == 25 && n.as_bytes()[0] == 1),
        "wrong request"
    );
    let resp = TimeStampResp::from_der(response)?;
    ensure!(
        resp.to_der()? == response && resp.status.status as u8 <= 1,
        "TSA did not grant request"
    );
    let token = resp.time_stamp_token.context("no token")?.to_der()?;
    let (_, info) = decode(&token)?;
    ensure!(
        q.nonce == info.nonce
            && q.req_policy == Some(info.policy)
            && q.message_imprint == info.imprint,
        "reply nonce, policy or imprint mismatch"
    );
    let encoded = B64.encode(token);
    let result = check(&encoded, r, policy, now, policy.current(now)?)?;
    ensure!(
        result.status == "bounded",
        "timestamp not approved: {}",
        result.reason
    );
    p.timestamps.push(Stamp {
        seq,
        token: encoded,
    });
    Ok(serde_json::to_vec_pretty(&p)?)
}

fn decode(bytes: &[u8]) -> Result<(Certificate, Info)> {
    let ci = TimeStampToken::from_der(bytes)?;
    ensure!(
        ci.to_der()? == bytes && ci.content_type.to_string() == "1.2.840.113549.1.7.2",
        "expected DER SignedData"
    );
    let raw = ci.content.to_der()?;
    let sd = SignedData::from_der(&raw)?;
    ensure!(
        sd.to_der()? == raw && sd.signer_infos.0.len() == 1 && sd.crls.is_none(),
        "noncanonical CMS or unexpected signers/CRLs"
    );
    let si = sd.signer_infos.0.get(0).context("missing signer")?;
    ensure!(
        si.digest_alg.oid == SHA256
            && matches!(
                si.signature_algorithm.oid.to_string().as_str(),
                "1.2.840.113549.1.1.1" | "1.2.840.113549.1.1.11" | "1.2.840.10045.4.3.2"
            ),
        Unsupported("unsupported CMS algorithm")
    );
    let attrs = si
        .signed_attrs
        .as_ref()
        .context("missing signed attributes")?;
    let mut seen = HashSet::new();
    for a in attrs.iter() {
        ensure!(
            seen.insert(a.oid.to_string()) && a.values.len() == 1,
            "duplicate or ambiguous signed attribute"
        )
    }
    ensure!(
        seen.contains("1.2.840.113549.1.9.3")
            && seen.contains("1.2.840.113549.1.9.4")
            && (seen.contains("1.2.840.113549.1.9.16.2.12")
                || seen.contains("1.2.840.113549.1.9.16.2.47")),
        "missing CMS or ESS binding"
    );
    let SignerIdentifier::IssuerAndSerialNumber(id) = &si.sid else {
        bail!(Unsupported("unsupported signer id"))
    };
    ensure!(
        sd.digest_algorithms.len() == 1
            && sd.digest_algorithms.get(0).is_some_and(|a| a.oid == SHA256),
        "wrong digest set"
    );
    let mut signer = None;
    for choice in sd
        .certificates
        .context("missing signer certificate")?
        .0
        .iter()
    {
        let CertificateChoices::Certificate(c) = choice else {
            bail!(Unsupported("unsupported certificate type"))
        };
        let t = &c.tbs_certificate;
        if t.serial_number == id.serial_number && t.issuer == id.issuer {
            ensure!(signer.is_none(), "ambiguous signer");
            signer = Some(c.clone());
        }
    }
    let ec = sd.encap_content_info;
    ensure!(
        ec.econtent_type.to_string() == "1.2.840.113549.1.9.16.1.4",
        "wrong content type"
    );
    let data = ec
        .econtent
        .context("missing TSTInfo")?
        .decode_as::<OctetString>()?;
    for attr in attrs.iter() {
        let value = attr.values.get(0).context("empty attribute")?;
        match attr.oid.to_string().as_str() {
            "1.2.840.113549.1.9.3" => ensure!(
                value.decode_as::<ObjectIdentifier>()? == ec.econtent_type,
                "signed content type mismatch"
            ),
            "1.2.840.113549.1.9.4" => ensure!(
                value.decode_as::<OctetString>()?.as_bytes()
                    == Sha256::digest(data.as_bytes()).as_slice(),
                "signed digest mismatch"
            ),
            _ => (),
        }
    }
    let info = Info::from_der(data.as_bytes())?;
    ensure!(
        info.to_der()? == data.as_bytes() && info.extensions.iter().flatten().all(|e| !e.critical),
        "noncanonical TSTInfo or critical extension"
    );
    Ok((signer.context("no matching signer")?, info))
}

fn openssl(dir: &Path, args: &[&str]) -> Result<bool> {
    let output = Command::new("openssl")
        .current_dir(dir)
        .args(args)
        .output()
        .context("OpenSSL CLI unavailable")?;
    Ok(output.status.success())
}
fn pem(label: &str, raw: &[u8]) -> String {
    let data = base64::engine::general_purpose::STANDARD.encode(raw);
    let mut out = format!("-----BEGIN {label}-----\n");
    for chunk in data.as_bytes().chunks(64) {
        out.push_str(std::str::from_utf8(chunk).expect("base64 ASCII"));
        out.push('\n');
    }
    format!("{out}-----END {label}-----\n")
}

// Only publisher-provided direct issuing CAs and complete CRLs are supported.
// Check archival status at both edges and require a fresh signed CRL today.
fn revocation(
    dir: &Path,
    a: &Authority,
    root: &Certificate,
    leaf: &Certificate,
    [lo, hi, now]: [Instant; 3],
    max_age: u64,
) -> Result<&'static str> {
    let ca = &root.tbs_certificate;
    fs::write(
        dir.join("pub.pem"),
        pem("PUBLIC KEY", &ca.subject_public_key_info.to_der()?),
    )?;
    let mut covered = [false; 3];
    for encoded in &a.crls {
        let raw = B64.decode(encoded)?;
        let crl = CertificateList::from_der(&raw)?;
        let t = &crl.tbs_cert_list;
        ensure!(
            crl.to_der()? == raw
                && t.issuer == ca.subject
                && t.signature == crl.signature_algorithm
                && matches!(
                    t.signature.oid.to_string().as_str(),
                    "1.2.840.113549.1.1.11" | "1.2.840.10045.4.3.2"
                ),
            "unsupported CRL issuer or algorithm"
        );
        ensure!(
            t.crl_extensions.iter().flatten().all(|e| !e.critical
                && !matches!(e.extn_id.to_string().as_str(), "2.5.29.27" | "2.5.29.28")),
            "unsupported CRL scope"
        );
        fs::write(dir.join("tbs"), t.to_der()?)?;
        fs::write(
            dir.join("signature"),
            crl.signature.as_bytes().context("invalid CRL signature")?,
        )?;
        ensure!(
            openssl(
                dir,
                &[
                    "dgst",
                    "-sha256",
                    "-verify",
                    "pub.pem",
                    "-signature",
                    "signature",
                    "tbs"
                ]
            )?,
            "unauthenticated CRL"
        );
        if t.revoked_certificates
            .iter()
            .flatten()
            .any(|e| e.serial_number == leaf.tbs_certificate.serial_number)
        {
            return Ok("revoked");
        }
        let start = t.this_update.to_unix_duration().as_secs() as i64;
        let end = t
            .next_update
            .context("CRL missing expiry")?
            .to_unix_duration()
            .as_secs() as i64;
        for (i, point) in [lo, hi, now].iter().enumerate() {
            let at = point.timestamp();
            if start <= at
                && at < end
                && start <= now.timestamp()
                && (i != 2 || ((at - start) as u64) < max_age)
            {
                covered[i] = true;
            }
        }
    }
    Ok(if covered.into_iter().all(|b| b) {
        "good"
    } else {
        "unresolved"
    })
}

pub(super) fn check(
    encoded: &str,
    r: &Receipt,
    policy: &Policy,
    now: Instant,
    current: bool,
) -> Result<TimeResult> {
    ensure!(encoded.len() <= LIMIT * 2, Unsupported("oversized token"));
    let bytes = B64.decode(encoded)?;
    ensure!(bytes.len() <= LIMIT, Unsupported("oversized token"));
    let (leaf, info) = decode(&bytes)?;
    let expected = imprint(r)?;
    ensure!(
        info.imprint.hash_algorithm.oid == SHA256
            && info
                .imprint
                .hash_algorithm
                .parameters
                .as_ref()
                .is_none_or(|p| p == &Any::null())
            && info.imprint.hashed_message == expected.hashed_message,
        "receipt imprint mismatch"
    );
    let generated = generated(&info.time)?;
    let oid = info.policy.to_string();
    let mut result = TimeResult {
        policy_oid: Some(oid.clone()),
        generated: Some(generated.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)),
        ..Default::default()
    };
    macro_rules! finish {
        ($state:expr,$why:expr) => {{
            result.status = $state;
            result.reason = $why.to_string();
            return Ok(result);
        }};
    }
    let signer = hash(leaf.to_der()?);
    let Some(a) = policy
        .authorities
        .iter()
        .find(|a| a.signer_sha256 == signer)
    else {
        finish!("unresolved", "unknown TSA signer")
    };
    result.operator = Some(a.operator.clone());
    if a.policy_oid != oid || matches!(a.status, State::Compromised | State::Denied) {
        finish!("rejected", "TSA policy or key denied")
    }
    let root_raw = B64.decode(&a.root_der)?;
    let root = Certificate::from_der(&root_raw)?;
    ensure!(
        leaf.tbs_certificate.issuer == root.tbs_certificate.subject
            && leaf.tbs_certificate.subject != root.tbs_certificate.subject,
        "expected direct TSA issuer"
    );
    let (critical, eku) = leaf
        .tbs_certificate
        .get::<ExtendedKeyUsage>()?
        .context("TSA EKU missing")?;
    ensure!(
        critical && eku.0.len() == 1 && eku.0[0].to_string() == "1.3.6.1.5.5.7.3.8",
        "TSA needs exclusive critical timestamping EKU"
    );
    if let Some((_, usage)) = root.tbs_certificate.get::<KeyUsage>()? {
        ensure!(
            usage.crl_sign() && usage.key_cert_sign(),
            "CA not authorized for CRLs and certificates"
        );
    }
    let dir = tempfile::tempdir()?;
    let path = dir.path();
    fs::write(path.join("root.pem"), pem("CERTIFICATE", &root_raw))?;
    fs::write(path.join("leaf.pem"), pem("CERTIFICATE", &leaf.to_der()?))?;
    fs::write(path.join("token"), &bytes)?;
    fs::write(path.join("receipt"), canonical(r)?)?;
    // Only the exact configured root may anchor the chain.
    let at = generated.timestamp().to_string();
    if !openssl(
        path,
        &[
            "verify",
            "-trusted",
            "root.pem",
            "-purpose",
            "timestampsign",
            "-verify_depth",
            "0",
            "-auth_level",
            "2",
            "-attime",
            &at,
            "leaf.pem",
        ],
    )? {
        finish!(
            "rejected",
            "signer is not directly authorized by configured CA"
        )
    }
    if !openssl(
        path,
        &[
            "ts",
            "-verify",
            "-token_in",
            "-in",
            "token",
            "-data",
            "receipt",
            "-CAfile",
            "root.pem",
            "-auth_level",
            "2",
            "-attime",
            &at,
        ],
    )? {
        finish!(
            "invalid",
            "OpenSSL signature, ESS or certificate validation failed"
        )
    }
    if !current || a.status == State::Unknown {
        finish!("unresolved", "stale policy or unknown TSA status")
    }
    let (us, source) = match (&info.accuracy, a.fallback_us) {
        (Some(acc), _) if acc.seconds.is_some() || acc.millis.is_some() || acc.micros.is_some() => {
            (accuracy(acc)?, "signed")
        }
        (None, Some(v)) => (v, "policy"),
        _ => finish!("unresolved", "accuracy unavailable"),
    };
    result.accuracy_us = Some(us);
    result.accuracy_source = Some(source);
    if us > a.max_accuracy_us {
        finish!("rejected", "accuracy outside policy")
    }
    let delta = chrono::TimeDelta::microseconds(us.try_into()?);
    let lo = generated
        .checked_sub_signed(delta)
        .context("time underflow")?;
    let hi = generated
        .checked_add_signed(delta)
        .context("time overflow")?;
    if lo > now {
        finish!("rejected", "future timestamp")
    }
    for cert in [&root, &leaf] {
        let validity = &cert.tbs_certificate.validity;
        if lo.timestamp() < (validity.not_before.to_unix_duration().as_secs() as i64)
            || hi.timestamp() >= validity.not_after.to_unix_duration().as_secs() as i64
        {
            finish!("unresolved", "uncertainty crosses certificate boundary")
        }
    }
    match revocation(path, a, &root, &leaf, [lo, hi, now], policy.max_age_seconds) {
        Err(e) => finish!("unresolved", format!("CRL evidence: {e:#}")),
        Ok("good") => (),
        Ok("revoked") => finish!("rejected", "revoked TSA certificate"),
        _ => finish!(
            "unresolved",
            "missing, stale or unauthenticated CRL evidence"
        ),
    }
    if a.independent == Some(false) || a.operator == policy.operator {
        finish!("non-independent", "shared operator or control")
    }
    if a.independent.is_none() {
        finish!("unresolved", "unknown TSA independence")
    }
    result.upper = Some(hi.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true));
    finish!(
        "bounded",
        "direct independent upper bound under local policy"
    )
}
