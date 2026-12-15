//! P1 reporting from the original evidence, without accepting imported verdicts.
pub(crate) mod html;
use super::*;

use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Serialize, Deserialize, Copy, Clone, PartialEq, Eq)]
pub enum Level {
    E1,
    E2,
    E3,
}
impl Level {
    fn label(self) -> &'static str {
        match self {
            Self::E1 => "Witnessed export",
            Self::E2 => "Independently timed export",
            Self::E3 => "Independently timed export and history snapshot",
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Copy, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Sessions {
    File,
    Nonempty,
    All,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bound {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seq: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    role: Option<Role>,
    #[serde(deserialize_with = "nullable")]
    deadline: Option<String>,
}
#[derive(Debug, Serialize, Deserialize, Copy, Clone, Hash, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Role {
    Export,
    History,
    Activity,
}
impl Role {
    fn name(self) -> &'static str {
        match self {
            Self::Export => "export",
            Self::History => "history",
            Self::Activity => "activity",
        }
    }
}
#[derive(Debug, Serialize)]
pub struct BoundResult {
    pub target: String,
    pub seq: Option<u64>,
    pub deadline: Option<String>,
    pub upper: Option<String>,
    pub outcome: Outcome,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criteria {
    id: String,
    revision: u64,
    minimum: Level,
    history: bool,
    #[serde(deserialize_with = "nullable")]
    sessions: Option<Sessions>,
    bounds: Vec<Bound>,
    #[serde(
        default,
        deserialize_with = "required_profile",
        skip_serializing_if = "Option::is_none"
    )]
    longitudinal: Option<longitudinal::Requirements>,
}
// An omitted rule is optional. Explicit null must never disable a profile.
fn required_profile<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<longitudinal::Requirements>, D::Error> {
    longitudinal::Requirements::deserialize(d).map(Some)
}

impl Criteria {
    /// Presence of a saved L1 rule always requires combined evaluation.
    pub fn longitudinal(&self) -> Option<&longitudinal::Requirements> {
        self.longitudinal.as_ref()
    }

    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let c: Self = parse_object(bytes)?;
        ensure!(
            !c.id.trim().is_empty() && (1..=MAX).contains(&c.revision),
            "invalid criteria id or revision"
        );
        if let Some(l) = c.longitudinal() {
            ensure!(
                l.minimum_points >= 2
                    && l.minimum_points as u64 <= MAX
                    && l.minimum_seconds <= MAX
                    && l.delay_tolerance_seconds.is_none_or(|s| s <= MAX),
                "invalid L1 criteria"
            );
        }
        let mut seen = HashSet::new();
        for b in &c.bounds {
            ensure!(
                b.seq.is_some() != b.role.is_some()
                    && b.seq.is_none_or(|n| (1..=MAX).contains(&n))
                    && seen.insert((b.seq, b.role)),
                "each bound needs one distinct role or positive sequence"
            );
            if let Some(d) = &b.deadline {
                trust::instant(d)?;
            }
        }
        Ok(c)
    }
}

#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    Passed,
    Failed,
    Unavailable,
    Unresolved,
    NotApplicable,
}
use Check::*;
#[derive(Debug, Serialize, Copy, Clone, PartialEq, Eq)]
pub enum Outcome {
    Met,
    #[serde(rename = "Not demonstrated")]
    NotDemonstrated,
    Undetermined,
    #[serde(rename = "Not evaluated")]
    NotEvaluated,
}
impl Outcome {
    fn label(self) -> &'static str {
        match self {
            Self::Met => "Met",
            Self::NotDemonstrated => "Not demonstrated",
            Self::Undetermined => "Undetermined",
            Self::NotEvaluated => "Not evaluated",
        }
    }
}
fn combine(states: &[Check]) -> Check {
    if states.iter().any(|s| matches!(s, Failed | Unavailable)) {
        Failed
    } else if states.contains(&Unresolved) {
        Unresolved
    } else {
        Passed
    }
}
fn outcome(state: Check) -> Outcome {
    match state {
        Passed => Outcome::Met,
        Unresolved => Outcome::Undetermined,
        NotApplicable => Outcome::NotEvaluated,
        _ => Outcome::NotDemonstrated,
    }
}

#[derive(Debug, Serialize)]
pub struct Subject {
    pub actual: Option<String>,
    pub expected: Option<String>,
    pub comparison: Check,
    pub package_digest: Option<String>,
    pub issuer: Option<String>,
    pub project: Option<String>,
    pub final_sequence: Option<u64>,
    pub disclosed: Vec<u64>,
    pub openings: Check,
}
#[derive(Debug, Serialize)]
pub struct Report<'a> {
    pub simulation: Option<bool>,
    pub production_eligible: bool,
    pub blockers: Vec<&'static str>,
    pub bounds: Vec<BoundResult>,
    pub designation: &'static str,
    pub level: Option<Level>,
    pub label: &'static str,
    pub outcome: Outcome,
    pub exceptions: Vec<String>,
    pub limitation: &'static str,
    pub verifier: &'static str,
    pub profiles: &'static str,
    pub evaluated: String,
    pub policy_id: &'a str,
    pub policy_revision: u64,
    pub policy_digest: String,
    pub criteria_digest: Option<String>,
    pub criteria: Option<&'a Criteria>,
    pub requirements: BTreeMap<String, Outcome>,
    pub subject: Subject,
    pub base: Check,
    pub directly_bounded: usize,
    pub trust: Option<trust::Report>,
    pub history_status: Check,
    pub history_digest: Option<String>,
    pub unknown_source_additions: Option<u128>,
    pub history: Option<HistorySummary>,
    pub activity_status: Check,
    pub activity_digest: Option<String>,
    pub activity: Option<ActivitySummary>,
    pub reproduction: &'static str,
}

fn timed(r: Option<&trust::Decision>, deadline: Option<&str>) -> Result<Check> {
    let Some(r) = r else { return Ok(Unavailable) };
    Ok(match r.timestamp.status {
        "missing" => Unavailable,
        "unresolved" => Unresolved,
        "bounded" => {
            let u = trust::instant(r.timestamp.upper.as_deref().context("missing bound")?)?;
            if deadline
                .map(trust::instant)
                .transpose()?
                .is_some_and(|d| u > d)
            {
                Failed
            } else {
                Passed
            }
        }
        _ => Failed,
    })
}

impl Report<'_> {
    /// P1 intake eligibility only. Never a publication or authorship decision.
    pub fn success(&self) -> bool {
        self.production_eligible
    }

    fn eligibility(&mut self) {
        let reasons = &mut self.blockers;
        match self.simulation {
            Some(true) => reasons.push("simulation"),
            None => reasons.push("trust_mode_unspecified"),
            Some(false) => (),
        }
        if self.level.is_none() {
            reasons.push("no_evidence_level")
        }
        match self.outcome {
            Outcome::Met => (),
            Outcome::NotDemonstrated => reasons.push("editorial_not_demonstrated"),
            Outcome::Undetermined => reasons.push("editorial_undetermined"),
            Outcome::NotEvaluated => reasons.push("editorial_not_evaluated"),
        }
        if let Some(t) = &self.trust {
            if !t.current {
                reasons.push("trust_not_current")
            }
            if !t.trusted_chain {
                reasons.push("chain_not_trusted")
            }
            if !t.required_bounds_met {
                reasons.push("trust_bound_unmet")
            }
            if t.receipts
                .iter()
                .any(|r| !matches!(r.timestamp.status, "bounded" | "missing"))
            {
                reasons.push("timestamp_not_validated")
            }
        } else {
            reasons.push("trust_unavailable")
        }
        if self.history_digest.is_some() && self.history_status != Passed {
            reasons.push("history_not_validated")
        }
        if self.activity_digest.is_some() && self.activity_status != Passed {
            reasons.push("activity_not_validated")
        }
        self.production_eligible = reasons.is_empty();
    }
    fn decide(&mut self) -> Result<()> {
        let time = |seq: u64, deadline: Option<&str>| -> Result<Check> {
            if seq == 0 {
                return Ok(Unavailable);
            }
            if let Some(t) = &self.trust {
                timed(
                    usize::try_from(seq - 1)
                        .ok()
                        .and_then(|i| t.receipts.get(i)),
                    deadline,
                )
            } else {
                Ok(self.base)
            }
        };
        let n = self.subject.final_sequence.unwrap_or(0);
        let e1 = self.base;
        let e2 = combine(&[e1, if n == 0 { e1 } else { time(n, None)? }]);
        let e3 = combine(&[
            e2,
            self.history_status,
            if n == 0 { e1 } else { time(n - 1, None)? },
        ]);
        self.level = if e3 == Passed {
            Some(Level::E3)
        } else if e2 == Passed {
            Some(Level::E2)
        } else if e1 == Passed {
            Some(Level::E1)
        } else {
            None
        };
        self.label = self.level.map_or("No level", Level::label);
        let Some(c) = self.criteria else {
            return Ok(());
        };
        let mut states = vec![];
        let mut record = |name: String, check| {
            self.requirements.insert(name, outcome(check));
            states.push(check);
        };
        record(
            format!("minimum {:?}", c.minimum),
            match c.minimum {
                Level::E1 => e1,
                Level::E2 => e2,
                Level::E3 => e3,
            },
        );
        let h = combine(&[e1, self.history_status]);
        if c.history {
            record("history".into(), h)
        }
        if let Some(mode) = c.sessions {
            let mut sessions = combine(&[h, self.activity_status]);
            if sessions == Passed && mode != Sessions::File {
                let a = self.activity.as_ref().context("missing checked activity")?;
                if a.assigned == 0 || (mode == Sessions::All && a.unassigned != 0) {
                    sessions = Failed
                }
            }
            record(format!("sessions {mode:?}"), sessions);
        }
        for b in &c.bounds {
            // An undisclosed or unbound artifact cannot inherit a neighboring timestamp.
            let (target, seq, binding) = match b.role {
                Some(role) => {
                    let (offset, check) = match role {
                        Role::Export => (0, e1),
                        Role::History => (1, h),
                        Role::Activity => (2, combine(&[h, self.activity_status])),
                    };
                    (
                        role.name().to_owned(),
                        n.checked_sub(offset).filter(|v| *v > 0 && check == Passed),
                        check,
                    )
                }
                None => (
                    format!("receipt {}", b.seq.context("missing sequence")?),
                    b.seq,
                    Passed,
                ),
            };
            let check = if let Some(i) = seq {
                time(i, b.deadline.as_deref())?
            } else {
                binding
            };
            let upper = seq
                .and_then(|i| usize::try_from(i - 1).ok())
                .and_then(|index| {
                    self.trust
                        .as_ref()?
                        .receipts
                        .get(index)?
                        .timestamp
                        .upper
                        .clone()
                });
            record(format!("direct bound {target}"), check);
            self.bounds.push(BoundResult {
                target,
                seq,
                deadline: b.deadline.clone(),
                upper,
                outcome: outcome(check),
            });
        }
        self.outcome = outcome(combine(&states));
        Ok(())
    }
}

/// Evaluate an actual submission. Missing bytes are distinct from a zero-length export.
pub fn report<'a>(
    package: &[u8],
    export: Option<&mut dyn Read>,
    policy: &'a trust::Policy,
    now: Timestamp,
    criteria: Option<&'a Criteria>,
    history: Option<&[u8]>,
    activity: Option<&[u8]>,
) -> Result<Report<'a>> {
    let mut result = component(package, export, policy, now, criteria, history, activity)?;
    if criteria.and_then(Criteria::longitudinal).is_some() {
        result.blockers.push("required_L1_not_evaluated");
        result.production_eligible = false;
    }
    Ok(result)
}

// Only the combined verifier can consume P1 in isolation under mandatory L1 rules.
pub(crate) fn component<'a>(
    package: &[u8],
    export: Option<&mut dyn Read>,
    policy: &'a trust::Policy,
    now: Timestamp,
    criteria: Option<&'a Criteria>,
    history: Option<&[u8]>,
    activity: Option<&[u8]>,
) -> Result<Report<'a>> {
    let actual = export.map(file_digest).transpose()?;
    let mut out = Report {
        simulation: policy.simulation(),
        production_eligible: false,
        blockers: vec![],
        bounds: vec![],
        designation: match policy.simulation() {
            Some(true) => "SIMULATION ONLY — test anchors",
            Some(false) => "P1 evidence report",
            None => "REVIEW ONLY — trust mode unspecified",
        },
        level: None,
        label: "No level",
        outcome: Outcome::NotEvaluated,
        exceptions: vec![],
        limitation: "This submission only. No finding of human authorship, absence of AI, ownership or completeness. Client dates and activity are assertions. E3 dates a snapshot. Individual edits and writing duration remain unverified. Eligibility is for intake only.",
        verifier: concat!("omp-verify ", env!("CARGO_PKG_VERSION")),
        profiles: "OMP 0.1 / H1 / S1 / T1 / P1",
        evaluated: now.to_string(),
        policy_id: &policy.id,
        policy_revision: policy.revision,
        policy_digest: hash(canonical(policy)?),
        criteria_digest: criteria.map(canonical).transpose()?.map(hash),
        criteria,
        requirements: BTreeMap::new(),
        subject: Subject {
            actual,
            expected: None,
            comparison: Unavailable,
            package_digest: None,
            issuer: None,
            project: None,
            final_sequence: None,
            disclosed: vec![],
            openings: Unavailable,
        },
        base: Failed,
        directly_bounded: 0,
        trust: None,
        history_status: if history.is_some() {
            Unresolved
        } else {
            Unavailable
        },
        history_digest: history.map(hash),
        unknown_source_additions: None,
        history: None,
        activity_status: if activity.is_some() {
            Unresolved
        } else {
            Unavailable
        },
        activity_digest: activity.map(hash),
        activity: None,
        reproduction: "Rerun omp-verify with --report json, the exact submitted bytes, package, disclosed files and matching publisher policy and criteria. Obtain missing originals or refresh stale trust data. Re-evaluate after incidents. A rendered report is not a credential.",
    };
    if let Err(err) = out.inspect(package, policy, now, history, activity) {
        out.exceptions
            .push(format!("Verification stopped: {err:#}"));
    }
    if out.base != Passed {
        out.history = None;
        out.activity = None;
        if out.history_status == Passed {
            out.history_status = out.base
        }
        if out.activity_status == Passed {
            out.activity_status = out.base
        }
    }
    out.unknown_source_additions = out
        .history
        .as_ref()
        .map(|h| h.client_reported.get("unknown").map_or(0, |c| c.added));
    out.decide()?;
    out.eligibility();
    Ok(out)
}

impl Report<'_> {
    fn inspect(
        &mut self,
        raw: &[u8],
        policy: &trust::Policy,
        now: Timestamp,
        h: Option<&[u8]>,
        s: Option<&[u8]>,
    ) -> Result<()> {
        let p: Package = parse_object(raw).context("invalid package")?;
        if p.version != "0.1" {
            self.base = Unresolved;
            anyhow::bail!("unsupported package version")
        }
        let n = p.receipts.len() as u64;
        let first = &p.receipts.first().context("empty receipt chain")?.body;
        self.subject.issuer = Some(first.issuer.clone());
        self.subject.project = Some(first.project.clone());
        self.subject.final_sequence = Some(n);
        self.subject.disclosed = p.openings.iter().map(|o| o.seq).collect();
        self.subject.expected = p
            .openings
            .iter()
            .find(|o| o.seq == n && o.kind == "export")
            .map(|o| o.file_hash.clone());
        self.subject.comparison = match (&self.subject.actual, &self.subject.expected) {
            (Some(a), Some(b)) if a == b => Passed,
            (Some(_), Some(_)) => {
                self.exceptions.push("Export digest mismatch".into());
                Failed
            }
            _ => {
                self.exceptions
                    .push("Export bytes or final export opening unavailable".into());
                Unavailable
            }
        };
        let chain = check_chain(&p, policy.pins(), false)?;
        for seq in chain.regressions {
            self.exceptions
                .push(format!("Witness clock regression at receipt {seq}"))
        }
        let openings = check_openings(&p);
        self.subject.openings = match &openings {
            Ok(_) => Passed,
            Err(e) => {
                self.exceptions
                    .push(format!("Opening verification failed: {e:#}"));
                Failed
            }
        };
        if p.openings.iter().all(|o| {
            o.seq <= MAX
                && o.stats.as_ref().is_none_or(|s| {
                    [s.typed, s.pasted, s.imported, s.deleted]
                        .into_iter()
                        .all(|v| v <= MAX)
                })
        }) && p.timestamps.iter().all(|s| s.seq <= MAX)
        {
            self.subject.package_digest = Some(hash(canonical(&p)?));
        }
        if p.timestamps.len() > 128 {
            self.base = combine(&[self.subject.comparison, self.subject.openings, Unresolved]);
            anyhow::bail!("Timestamp work limit exceeded")
        }
        let t = trust::evaluate(&p, policy, now, &chain.signatures)?;
        let mut base = vec![self.subject.comparison, self.subject.openings];
        for r in &t.receipts {
            if r.link != "valid" {
                self.exceptions
                    .push(format!("Broken link at receipt {}", r.seq));
                base.push(Failed)
            }
            if r.witness != "accepted" || r.reason.contains("witness clock") {
                self.exceptions.push(format!(
                    "Receipt {} witness {}: {}",
                    r.seq, r.witness, r.reason
                ))
            }
            base.push(match r.witness {
                "accepted" => Passed,
                "unresolved" => Unresolved,
                _ => Failed,
            });
            match r.timestamp.status {
                "bounded" => self.directly_bounded += 1,
                "missing" => (),
                other => self.exceptions.push(format!(
                    "Receipt {} time {other}: {}",
                    r.seq, r.timestamp.reason
                )),
            }
            if r.requirement_met == Some(false) {
                self.exceptions
                    .push(format!("T1 time requirement unmet for receipt {}", r.seq))
            }
        }
        if self.directly_bounded < n as usize {
            self.exceptions.push(format!(
                "{} of {n} receipts have direct independent bounds",
                self.directly_bounded
            ))
        }
        if !t.missing_sequences.is_empty() {
            self.exceptions.push(format!(
                "T1 required receipts absent: {:?}",
                t.missing_sequences
            ))
        }
        self.base = combine(&base);
        self.trust = Some(t);
        let Ok(openings) = openings else {
            self.exceptions
                .push("History and activity blocked by invalid openings".into());
            return Ok(());
        };
        // Inspect both files even when a witness is unresolved, but only publish
        // aggregate values once the submission itself passes.
        let Some(bytes) = h else {
            self.exceptions
                .push("H1 unavailable. S1 requires H1.".into());
            return Ok(());
        };
        if !openings.contains_key(&(n - 1)) {
            self.history_status = Unavailable;
            self.exceptions
                .push("History opening unavailable. S1 blocked.".into());
            return Ok(());
        }
        let (summary, graph) = match check_history(&p, &openings, bytes) {
            Ok(v) => v,
            Err(e) => {
                self.history_status = Failed;
                self.exceptions
                    .push(format!("H1 failed: {e:#}. S1 blocked."));
                return Ok(());
            }
        };
        self.history_status = Passed;
        if summary.gaps > 0 {
            self.exceptions
                .push(format!("H1 contains {} gaps", summary.gaps))
        }
        self.history = Some(summary);
        let Some(raw) = s else {
            self.exceptions.push("S1 unavailable".into());
            return Ok(());
        };
        if n < 3 || !openings.contains_key(&(n - 2)) {
            self.activity_status = Unavailable;
            self.exceptions.push("Activity opening unavailable".into());
            return Ok(());
        }
        match check_activity(&p, &openings, &graph, raw) {
            Ok(a) => {
                if a.unassigned > 0 {
                    self.exceptions.push(format!(
                        "{} eligible revisions lack session evidence",
                        a.unassigned
                    ))
                }
                if !a.clock_warnings.is_empty() {
                    self.exceptions
                        .push("Client dates after activity receipt".into())
                }
                self.activity_status = Passed;
                self.activity = Some(a)
            }
            Err(e) => {
                self.activity_status = Failed;
                self.exceptions.push(format!("S1 failed: {e:#}"))
            }
        }
        Ok(())
    }
}
