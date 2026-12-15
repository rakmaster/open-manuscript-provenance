//! L1 evaluates original artifacts under a local policy. No imported verdicts.
mod html;
use super::History;
use crate::{Package, canonical, hash, history, parse_object, publisher, trust};
use anyhow::{Context, Result, ensure};
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Index {
    version: String,
    package_hash: String,
    exports: Vec<u64>,
}

impl Index {
    fn parse(raw: &[u8], n: u64, digest: &str) -> Result<Self> {
        let i: Self = parse_object(raw)?;
        ensure!(
            canonical(&i)? == raw && i.version == "omp-longitudinal/1",
            "invalid or noncanonical L1 index"
        );
        ensure!(i.package_hash == digest, "wrong package digest");
        ensure!(
            i.exports.len() >= 2
                && i.exports[0] >= 2
                && i.exports.last() == Some(&n)
                && i.exports.windows(2).all(|w| w[1].saturating_sub(w[0]) >= 2),
            "invalid export selection"
        );
        Ok(i)
    }
}

/// Sequence keys are supplied by the caller. Reject duplicate keys before insertion.
#[derive(Default)]
pub struct Submission<'a> {
    pub index: Option<&'a [u8]>,
    pub histories: BTreeMap<u64, &'a [u8]>,
    pub files: BTreeMap<u64, &'a [u8]>,
    pub activity: Option<&'a [u8]>,
}

#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirements {
    pub minimum_points: usize,
    pub minimum_seconds: u64,
    pub require_files: bool,
    #[serde(deserialize_with = "crate::nullable")]
    pub delay_tolerance_seconds: Option<u64>,
    /// Caller identifies all disclosed files as plain manuscript text.
    pub plain_text: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Outcome {
    #[serde(rename = "Not evaluated")]
    NotEvaluated,
    Demonstrated,
    Undetermined,
    #[serde(rename = "Not demonstrated")]
    NotDemonstrated,
    Inconsistent,
}
use Outcome::*;

#[derive(Debug, Serialize)]
pub struct Report<'a> {
    pub scope: &'static str,
    pub p1: publisher::Report<'a>,
    pub index_digest: Option<String>,
    pub outcome: Outcome,
    pub reasons: Vec<String>,
    pub warnings: Vec<String>,
    pub unselected_ranges: Vec<[u64; 2]>,
    pub points: Vec<Point>,
    pub minimum_issuance_separation_ns: Option<i128>,
    pub requirements: Requirements,
    pub gate_blockers: Vec<&'static str>,
    pub intake_eligible: bool,
}
/// Trust in this H1 pair, separate from timing and cross-point progression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Binding {
    Verified,
    Incomplete,
    Inconsistent,
    Untrusted,
}

#[derive(Debug, Serialize)]
pub struct Point {
    pub binding: Binding,
    pub local_digest_match: Option<bool>,
    pub seq: u64,
    pub received: String,
    pub direct_status: &'static str,
    pub tsa: Option<String>,
    pub interval: Option<[Timestamp; 2]>,
    pub generation_minus_received_ns: Option<i128>,
    pub export_hash: Option<String>,
    pub file: &'static str,
    pub history: Option<String>,
    pub head: Option<String>,
    pub graph: Option<history::HistorySummary>,
    pub newly_disclosed_revisions: Option<usize>,
    pub comparison: Option<Comparison>,
}
#[derive(Debug, Serialize, PartialEq)]
pub struct Comparison {
    pub method: &'static str,
    pub earlier: usize,
    pub submitted: usize,
    pub common: usize,
}

fn compare(a: &[u8], b: &[u8]) -> Option<Comparison> {
    let a = std::str::from_utf8(a).ok()?;
    let b = std::str::from_utf8(b).ok()?;
    let mut counts = HashMap::new();
    let mut earlier = 0;
    for line in a.split_inclusive('\n') {
        earlier += 1;
        *counts.entry(line).or_insert(0usize) += 1;
    }
    let mut common = 0;
    let mut submitted = 0;
    for line in b.split_inclusive('\n') {
        submitted += 1;
        if let Some(count) = counts.get_mut(line)
            && *count > 0
        {
            *count -= 1;
            common += 1;
        }
    }
    Some(Comparison {
        method: "utf8-lines/1",
        earlier,
        submitted,
        common,
    })
}

fn nanos(d: SignedDuration) -> i128 {
    d.as_nanos()
}

// Validated H1 graphs contain exactly the head and its transitive ancestors.
// Inclusion therefore works through either merge parent, independent of array order.
fn transition(a: &History, b: &History) -> Result<usize> {
    ensure!(
        a.history == b.history && a.project == b.project,
        "different lineage"
    );
    let records: HashMap<_, _> = b.revisions.iter().map(|r| (&r.id, r)).collect();
    for r in &a.revisions {
        ensure!(
            records.get(&r.id) == Some(&r),
            "missing or changed ancestor {}",
            r.id
        );
    }
    Ok(b.revisions.len() - a.revisions.len())
}

impl Report<'_> {
    fn issue(&mut self, status: Outcome, reason: impl Into<String>) {
        self.outcome = self.outcome.max(status);
        self.reasons.push(reason.into());
    }
    fn gate(&mut self) {
        self.gate_blockers.clear();
        if !self.p1.success() {
            self.gate_blockers.push("P1 ineligible")
        }
        if self.outcome != Demonstrated {
            self.gate_blockers.push("L1 not demonstrated")
        }
        if self.points.len() < self.requirements.minimum_points {
            self.gate_blockers.push("insufficient checkpoints")
        }
        if self.requirements.require_files && self.points.iter().any(|p| p.file != "bytes matched")
        {
            self.gate_blockers.push("incomplete file disclosure")
        }
        if self
            .minimum_issuance_separation_ns
            .is_none_or(|v| v < i128::from(self.requirements.minimum_seconds) * 1_000_000_000)
        {
            self.gate_blockers.push("insufficient issuance separation")
        }
        self.intake_eligible = self.gate_blockers.is_empty();
    }
    fn timing(&mut self) {
        self.minimum_issuance_separation_ns = None;
        let mut separated = self.points.iter().all(|p| p.interval.is_some());
        for i in 1..self.points.len() {
            let (a, b) = (&self.points[i - 1], &self.points[i]);
            if let (Some([l, u]), Some([next, end])) = (a.interval, b.interval)
                && u >= next
            {
                separated = false;
                let why = if end < l {
                    "reversed"
                } else {
                    "touching or overlapping"
                };
                self.issue(
                    NotDemonstrated,
                    format!("{} to {}: {why} issuance windows", a.seq, b.seq),
                );
            }
        }
        if separated && self.points.len() >= 2 {
            let first = self.points[0].interval.unwrap()[1];
            let last = self.points.last().unwrap().interval.unwrap()[0];
            self.minimum_issuance_separation_ns = Some(nanos(last - first));
        }
    }
}

/// Evaluate L1 and P1 together. The last sequence supplies the P1 export and H1.
pub fn report<'a>(
    raw: &[u8],
    s: Submission<'_>,
    policy: &'a trust::Policy,
    now: Timestamp,
    criteria: Option<&'a publisher::Criteria>,
    requirements: Requirements,
) -> Result<Report<'a>> {
    let mut requirements = requirements;
    requirements.minimum_points = requirements.minimum_points.max(2);
    if let Some(saved) = criteria.and_then(publisher::Criteria::longitudinal) {
        requirements.minimum_points = requirements.minimum_points.max(saved.minimum_points);
        requirements.minimum_seconds = requirements.minimum_seconds.max(saved.minimum_seconds);
        requirements.require_files |= saved.require_files;
        requirements.plain_text = saved.plain_text;
        requirements.delay_tolerance_seconds = match (
            saved.delay_tolerance_seconds,
            requirements.delay_tolerance_seconds,
        ) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
    }
    let pkg = parse_object::<Package>(raw);
    let n = pkg.as_ref().map_or(0, |p| p.receipts.len() as u64);
    let mut file = s.files.get(&n).copied();
    let p1 = publisher::component(
        raw,
        file.as_mut().map(|f| f as &mut dyn std::io::Read),
        policy,
        now,
        criteria,
        s.histories.get(&n).copied(),
        s.activity,
    )?;
    let mut out = Report {
        scope: "Private L1. See P1 designation and trust decisions. Issuance separation does not measure writing time or authorship.",
        p1,
        index_digest: s.index.map(hash),
        outcome: Demonstrated,
        reasons: vec![],
        warnings: vec![],
        unselected_ranges: vec![],
        points: vec![],
        minimum_issuance_separation_ns: None,
        requirements,
        gate_blockers: vec![],
        intake_eligible: false,
    };
    if s.index.is_none() {
        out.issue(NotDemonstrated, "requested index missing");
    }
    if out.p1.subject.comparison == publisher::Check::Failed {
        out.issue(Inconsistent, "submitted export mismatch");
    }
    if out.p1.history_status == publisher::Check::Failed {
        out.issue(Inconsistent, "final H1 failed verification");
    }
    let Some(t) = out.p1.trust.take() else {
        out.issue(
            if out.p1.base == publisher::Check::Unresolved {
                Undetermined
            } else {
                Inconsistent
            },
            "package verification stopped, see P1",
        );
        out.gate();
        return Ok(out);
    };
    let pkg = pkg?;
    for r in &t.receipts {
        if r.signature == "invalid" || r.link != "valid" || r.timestamp.status == "invalid" {
            out.issue(Inconsistent, format!("receipt {} failed integrity", r.seq))
        }
        match r.witness {
            "accepted" => (),
            "unresolved" => out.issue(Undetermined, format!("{}: {}", r.seq, r.reason)),
            _ => out.issue(NotDemonstrated, format!("{}: {}", r.seq, r.reason)),
        }
        if r.seq > 1 && r.received == t.receipts[r.seq as usize - 2].received {
            out.warnings
                .push(format!("{}: identical witness time", r.seq))
        }
    }

    let (openings, errors) = crate::inspect_openings(&pkg);
    for error in errors {
        out.issue(Inconsistent, error);
    }
    if let Some(last) = openings.get(&n) {
        if last.kind != "export" {
            out.issue(Inconsistent, "invalid final opening");
        }
    } else {
        out.issue(NotDemonstrated, "final opening unavailable");
    }
    if let Some(index) = s.index {
        let digest = hash(canonical(&pkg)?);
        match Index::parse(index, n, &digest) {
            Err(e) => out.issue(Inconsistent, format!("index: {e}")),
            Ok(i) => out.inspect(&pkg, &s, &i, &t, &openings)?,
        }
    }
    out.p1.trust = Some(t);
    out.gate();
    Ok(out)
}

impl Report<'_> {
    fn inspect(
        &mut self,
        pkg: &Package,
        s: &Submission<'_>,
        index: &Index,
        t: &trust::Report,
        openings: &crate::Openings,
    ) -> Result<()> {
        let n = pkg.receipts.len() as u64;
        for q in s.histories.keys().chain(s.files.keys()) {
            if index.exports.binary_search(q).is_err() {
                self.issue(Inconsistent, format!("unselected artifact {q}"))
            }
        }
        let disclosed: HashSet<_> = pkg.openings.iter().map(|o| o.seq).collect();
        let mut previous = None;
        let mut digests = HashSet::new();
        let mut heads = HashSet::new();
        let mut cursor = 1;

        for &q in &index.exports {
            if cursor < q - 1 {
                self.unselected_ranges.push([cursor, q - 2]);
            }
            cursor = q + 1;
            let r = &t.receipts[q as usize - 1];
            let ts = &r.timestamp;
            let mut point = Point {
                binding: Binding::Incomplete,
                local_digest_match: None,
                seq: q,
                received: r.received.clone(),
                direct_status: ts.status,
                tsa: ts.operator.clone(),
                interval: None,
                generation_minus_received_ns: None,
                export_hash: None,
                file: "unresolved",
                history: None,
                head: None,
                graph: None,
                newly_disclosed_revisions: None,
                comparison: None,
            };
            if ts.status == "bounded" {
                let g =
                    trust::instant(ts.generated.as_deref().context("missing generation time")?)?;
                let upper = trust::instant(ts.upper.as_deref().context("missing upper edge")?)?;
                point.interval = Some([g - (upper - g), upper]);
                let offset = nanos(g - trust::instant(&r.received)?);
                point.generation_minus_received_ns = Some(offset);
                if self
                    .requirements
                    .delay_tolerance_seconds
                    .is_some_and(|v| offset > i128::from(v) * 1_000_000_000)
                {
                    self.warnings
                        .push(format!("{q}: delayed timestamp relative to witness claim"));
                }
            } else {
                self.issue(
                    if ts.status == "unresolved" {
                        Undetermined
                    } else {
                        NotDemonstrated
                    },
                    format!("{q}: {}", ts.reason),
                );
            }
            let draft = openings.get(&(q - 1)).copied();
            let export = openings.get(&q).copied();
            let mut conflict = false;
            for (opening, kind, seq) in [(draft, "draft", q - 1), (export, "export", q)] {
                match opening {
                    None if disclosed.contains(&seq) => {
                        conflict = true;
                    }
                    None => self.issue(NotDemonstrated, format!("{q}: {kind} opening unavailable")),
                    Some(o) if o.kind != kind || o.stats.is_some() => {
                        conflict = true;
                        self.issue(Inconsistent, format!("{q}: invalid {kind} opening"));
                    }
                    _ => (),
                }
            }
            let file = s.files.get(&q);
            if q == n && file.is_none() {
                self.issue(NotDemonstrated, "submitted file missing");
            }
            if let Some(e) = export {
                point.export_hash = Some(e.file_hash.clone());
                if !digests.insert(&e.file_hash) {
                    self.issue(NotDemonstrated, format!("{q}: repeated export digest"))
                }
                if let Some(bytes) = file {
                    let matched = hash(bytes) == e.file_hash;
                    point.local_digest_match = Some(matched);
                    if !matched {
                        point.file = "bytes mismatched";
                        conflict = true;
                        self.issue(Inconsistent, format!("{q}: file mismatch"));
                    }
                }
            }

            // Check the draft commitment even when the export opening is absent.
            // A supplied graph can also contradict an available export independently.
            let graph = if let Some(bytes) = s.histories.get(&q) {
                if draft.is_some_and(|d| hash(bytes) != d.file_hash) {
                    conflict = true;
                    self.issue(Inconsistent, format!("{q}: H1 digest mismatch"));
                }
                match history::validate_graph(bytes, &pkg.receipts[0].body.project) {
                    Err(err) => {
                        conflict = true;
                        self.issue(Inconsistent, format!("{q}: {err}"));
                        None
                    }
                    Ok((summary, h)) => {
                        if export.is_some_and(|e| h.export_hash != e.file_hash) {
                            conflict = true;
                            self.issue(Inconsistent, format!("{q}: H1 export mismatch"));
                        }
                        if export.is_none() && file.is_some_and(|b| hash(b) != h.export_hash) {
                            conflict = true;
                            self.issue(
                                Inconsistent,
                                format!("{q}: supplied file differs from H1 export digest"),
                            );
                        }
                        Some((summary, h))
                    }
                }
            } else {
                self.issue(NotDemonstrated, format!("{q}: missing H1"));
                None
            };
            point.binding = if conflict {
                Binding::Inconsistent
            } else if draft.is_none()
                || export.is_none()
                || graph.is_none()
                || (q == n && file.is_none())
            {
                Binding::Incomplete
            } else if !t.trusted_chain {
                Binding::Untrusted
            } else {
                Binding::Verified
            };
            if let Some((summary, h)) = graph {
                if !heads.insert(h.head.clone()) {
                    self.issue(NotDemonstrated, format!("{q}: repeated head"))
                }
                if let Some((prior, a, verified)) = &previous {
                    match transition(a, &h) {
                        Ok(count)
                            if *verified
                                && point.binding == Binding::Verified
                                && self.points.last().is_some_and(|p| p.seq == *prior) =>
                        {
                            point.newly_disclosed_revisions = Some(count)
                        }
                        Ok(_) => (),
                        Err(err) => self.issue(Inconsistent, format!("{prior} to {q}: {err}")),
                    }
                }
                if point.binding == Binding::Verified {
                    point.file = if file.is_some() {
                        "bytes matched"
                    } else {
                        "digest only"
                    };
                    point.history = Some(h.history.clone());
                    point.head = Some(h.head.clone());
                    point.graph = Some(summary);
                }
                previous = Some((q, h, point.binding == Binding::Verified));
            }
            self.points.push(point);
        }
        // Both endpoints must be authenticated before releasing text comparisons.
        if self.requirements.plain_text
            && self
                .points
                .last()
                .is_some_and(|p| p.binding == Binding::Verified)
        {
            let last = s.files[&n];
            let mut work = 0usize;
            for p in &mut self.points {
                if p.seq == n || p.binding != Binding::Verified {
                    continue;
                }
                let Some(bytes) = s.files.get(&p.seq) else {
                    continue;
                };
                work = work.saturating_add(last.len()).saturating_add(bytes.len());
                if work <= 128 * 1024 * 1024 {
                    p.comparison = compare(bytes, last)
                } else {
                    self.warnings
                        .push(format!("{}: optional text comparison work limit", p.seq))
                }
            }
        }
        self.timing();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const IDX: &[u8] = include_bytes!("../../../examples/longitudinal/index.json");
    const PKG: &[u8] = include_bytes!("../../../examples/longitudinal/evidence.json");
    fn fixture() -> Submission<'static> {
        Submission {
            index: Some(IDX),
            histories: BTreeMap::from([
                (
                    2,
                    include_bytes!("../../../examples/longitudinal/2.h1.json").as_slice(),
                ),
                (
                    4,
                    include_bytes!("../../../examples/longitudinal/4.h1.json").as_slice(),
                ),
                (
                    6,
                    include_bytes!("../../../examples/longitudinal/6.h1.json").as_slice(),
                ),
            ]),
            files: BTreeMap::from([
                (2, b"Rain.\n".as_slice()),
                (6, b"Rain.\nWind.\nSun.\n".as_slice()),
            ]),
            activity: None,
        }
    }
    fn run<'a>(policy: &'a trust::Policy, s: Submission<'_>) -> Report<'a> {
        report(
            PKG,
            s,
            policy,
            trust::instant("2026-05-01T00:00:00Z").unwrap(),
            None,
            Requirements::default(),
        )
        .unwrap()
    }
    fn policy() -> trust::Policy {
        trust::Policy::parse(include_bytes!("../../l1-example-policy.json")).unwrap()
    }
    fn changed_package<'a>(policy: &'a trust::Policy, mut pkg: Package, wrong: bool) -> Report<'a> {
        pkg.openings.retain(|o| o.seq != 4);
        let raw = canonical(&pkg).unwrap();
        let mut i: Index = parse_object(IDX).unwrap();
        i.package_hash = hash(&raw);
        let bytes = canonical(&i).unwrap();
        let mut s = fixture();
        if wrong {
            s.histories.insert(4, s.histories[&2]);
        }
        report(
            &raw,
            Submission {
                index: Some(&bytes),
                ..s
            },
            policy,
            trust::instant("2026-05-01T00:00:00Z").unwrap(),
            None,
            Requirements::default(),
        )
        .unwrap()
    }

    #[test]
    fn independent_conflicts_outweigh_missing_openings() {
        let p = policy();
        let missing = changed_package(&p, parse_object(PKG).unwrap(), false);
        assert_eq!(missing.outcome, NotDemonstrated);
        assert_eq!(missing.points[1].binding, Binding::Incomplete);
        let mixed = changed_package(&p, parse_object(PKG).unwrap(), true);
        assert_eq!(mixed.outcome, Inconsistent);
        assert_eq!(mixed.p1.level, Some(publisher::Level::E1));
        assert_eq!(mixed.points[1].binding, Binding::Inconsistent);
        assert!(mixed.points[2].newly_disclosed_revisions.is_none());
        let page = mixed.html().unwrap();
        for reason in ["4: export opening unavailable", "4: H1 digest mismatch"] {
            assert!(mixed.reasons.iter().any(|r| r == reason));
            assert!(page.contains(reason));
        }
        let mut pkg: Package = parse_object(PKG).unwrap();
        pkg.openings.retain(|o| o.seq != 6);
        pkg.openings[0].file_hash = hash(b"changed");
        let r = changed_package(&p, pkg, false);
        assert_eq!(r.outcome, Inconsistent);
        assert!(r.reasons.iter().any(|r| r.contains("commitment mismatch")));
        assert!(
            r.reasons
                .iter()
                .any(|r| r.contains("final opening unavailable"))
        );
        assert_eq!(r.points.len(), 3);
        assert_eq!(r.points[0].binding, Binding::Inconsistent);
        assert_eq!(r.points[2].binding, Binding::Incomplete);
    }

    #[test]
    fn no_index_preserves_base_mismatch() {
        let p = policy();
        let mut s = fixture();
        s.index = None;
        s.files.insert(6, b"changed");
        let r = run(&p, s);
        assert_eq!(r.outcome, Inconsistent);
        assert!(r.reasons.iter().any(|r| r == "requested index missing"));
        assert!(r.reasons.iter().any(|r| r == "submitted export mismatch"));
    }

    #[test]
    fn untrusted_chain_suppresses_derived_evidence() {
        for mode in ["unknown", "denied", "stale", "accepted"] {
            let mut raw = serde_json::to_value(policy()).unwrap();
            match mode {
                "unknown" => raw["keys"] = serde_json::json!([]),
                "denied" => raw["keys"][0]["status"] = "denied".into(),
                "stale" => raw["max_age_seconds"] = 1.into(),
                _ => (),
            }
            let p = trust::Policy::parse(&canonical(&raw).unwrap()).unwrap();
            let r = report(
                PKG,
                fixture(),
                &p,
                trust::instant("2026-05-01T00:00:00Z").unwrap(),
                None,
                Requirements {
                    plain_text: true,
                    ..Default::default()
                },
            )
            .unwrap();
            let page = r.html().unwrap();
            let json = serde_json::to_value(&r).unwrap();
            assert_eq!(json["points"][0]["local_digest_match"], true);
            if mode == "accepted" {
                assert_eq!(json["points"][0]["binding"], "verified");
                assert_eq!(json["points"][0]["comparison"]["common"], 1);
                assert!(page.contains("2 files matched at verified checkpoints"));
            } else {
                assert!(
                    r.points
                        .iter()
                        .all(|point| point.binding == Binding::Untrusted
                            && point.file == "unresolved"
                            && point.comparison.is_none()
                            && point.graph.is_none()
                            && point.head.is_none()
                            && point.newly_disclosed_revisions.is_none())
                );
                assert_eq!(json["points"][0]["binding"], "untrusted");
                assert!(page.contains("Local digest match only"));
                assert!(page.contains("0 files matched at verified checkpoints"));
                assert!(
                    !page.contains("Common lines") && !page.contains("Newly disclosed revisions ·")
                );
            }
        }
    }
    #[test]
    fn text_requires_two_bound_pairs() {
        let p = policy();
        for q in [2, 6] {
            let mut s = fixture();
            s.histories.remove(&q);
            let r = report(
                PKG,
                s,
                &p,
                trust::instant("2026-05-01T00:00:00Z").unwrap(),
                None,
                Requirements {
                    plain_text: true,
                    ..Default::default()
                },
            )
            .unwrap();
            assert!(r.points[0].comparison.is_none());
            assert_eq!(r.outcome, NotDemonstrated);
        }
    }

    #[test]
    fn signed_disclosure() {
        let policy = policy();
        let r = run(&policy, fixture());
        assert_eq!(r.outcome, NotDemonstrated);
        assert_eq!(r.points[1].file, "digest only");
        assert_eq!(r.points[2].newly_disclosed_revisions, Some(1));
        assert!(r.points[0].comparison.is_none());
        assert!(!r.intake_eligible);
        let mut s = fixture();
        s.histories.insert(2, s.histories[&4]);
        assert_eq!(run(&policy, s).outcome, Inconsistent);
        let mut s = fixture();
        s.files.insert(4, b"wrong");
        assert_eq!(run(&policy, s).outcome, Inconsistent);
        let mut s = fixture();
        s.files.insert(3, b"extra");
        assert_eq!(run(&policy, s).outcome, Inconsistent);
    }
    #[test]
    fn private_html_escapes_all_sections() {
        let policy = policy();
        let mut r = run(&policy, fixture());
        let hostile = "</pre><script>alert(1)</script>";
        r.warnings.push(hostile.into());
        r.points[0].tsa = Some(hostile.into());
        r.p1.exceptions.push(hostile.into());
        let html = r.html().unwrap();
        assert!(!html.contains("<script"));
        assert!(html.contains("&lt;/pre&gt;&lt;script&gt;"));
        assert!(html.contains("default-src 'none'"));
        assert_eq!(html.matches("<!doctype html>").count(), 1);
        assert_eq!(html.matches("<pre>").count(), 1);
        assert!(html.contains("Not demonstrated") && html.contains("SIMULATION ONLY"));
        assert!(html.contains("digest only") && html.contains("Text not compared"));
        assert!(!html.contains("Rain."));
        assert!(html.contains("Combined intake · <b>Not eligible"));
        assert!(html.contains("P1 eligibility alone"));
    }

    #[test]
    fn strict_index() {
        let i: Index = parse_object(IDX).unwrap();
        assert!(Index::parse(IDX, 6, "wrong").is_err());
        assert!(Index::parse(&[IDX, b"\n"].concat(), 6, &i.package_hash).is_err());
        for exports in [
            vec![6],
            vec![2, 2, 6],
            vec![2, 5, 6],
            vec![2, 4],
            vec![4, 2, 6],
        ] {
            let bad = Index {
                exports,
                ..parse_object(IDX).unwrap()
            };
            assert!(Index::parse(&canonical(&bad).unwrap(), 6, &i.package_hash).is_err());
        }
    }
    #[test]
    fn gates_are_independent() {
        let policy = policy();
        let mut r = run(&policy, fixture());
        // Isolate the gate from token validation and the simulation policy.
        r.outcome = Demonstrated;
        r.minimum_issuance_separation_ns = Some(1_000_000_000);
        r.gate();
        assert!(!r.intake_eligible);
        r.p1.production_eligible = true;
        r.requirements.minimum_seconds = 1;
        r.gate();
        assert!(r.intake_eligible);
        r.requirements.minimum_seconds = 2;
        r.requirements.require_files = true;
        r.gate();
        assert!(!r.intake_eligible);
        assert_eq!(r.gate_blockers.len(), 2);
        assert_eq!(r.outcome, Demonstrated);
    }

    #[test]
    fn closed_windows() {
        let policy = policy();
        let mut r = run(&policy, fixture());
        let at = |ns| Timestamp::from_nanosecond(ns).unwrap();
        for (p, start) in r.points.iter_mut().zip([1, 5, 9]) {
            p.interval = Some([at(start), at(start + 2)])
        }
        r.timing();
        assert_eq!(r.minimum_issuance_separation_ns, Some(6));
        for start in [3, 2, -3, 8] {
            r.points[1].interval = Some([at(start), at(start + 2)]);
            r.timing();
            assert_eq!(r.minimum_issuance_separation_ns, None);
        }
    }
    #[test]
    fn lines() {
        let c = compare(b"x\nx\n\nz", b"x\n\nz").unwrap();
        assert_eq!((c.earlier, c.submitted, c.common), (4, 3, 3));
        assert_eq!(compare(b"x\r\n", b"x\n").unwrap().common, 0);
        assert_eq!(compare("\u{feff}x".as_bytes(), b"x").unwrap().common, 0);
        assert_eq!(compare(b"\xff", b""), None);
    }
    #[test]
    fn immutable_merge_ancestry() {
        let raw = include_bytes!("../../../examples/history/history.json");
        let load = || parse_object::<History>(raw).unwrap();
        let mut merge = load();
        let branch = |remove| {
            let mut h = load();
            h.revisions.pop();
            h.revisions.remove(remove);
            h.head = h.revisions[1].id.clone();
            h
        };
        let a = branch(2);
        let b = branch(1);
        assert!(transition(&a, &b).is_err());
        merge.revisions.swap(1, 2);
        assert_eq!(transition(&a, &merge).unwrap(), 2);
        assert_eq!(transition(&b, &merge).unwrap(), 2);
        merge.revisions[2].events[0].kind = "pasted".into();
        assert!(transition(&a, &merge).is_err());
    }
}
