//! S1 session checks over a previously validated H1 graph.
use super::{Counts, History, Revision};
use crate::canonical;
use anyhow::{Context, Result, ensure};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Activity {
    version: String,
    history_hash: String,
    sessions: Vec<Session>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Session {
    day: String,
    minutes: u16,
    revisions: Vec<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct ActivityRow {
    pub sessions: usize,
    /// Sum of client-reported session editing minutes, including overlap.
    pub minutes: u64,
    pub revisions: usize,
    pub kinds: BTreeMap<String, Counts>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivitySummary {
    pub eligible: usize,
    pub assigned: usize,
    pub unassigned: usize,
    pub dates: usize,
    pub first: Option<String>,
    pub last: Option<String>,
    pub clock_warnings: Vec<String>,
    pub days: BTreeMap<String, ActivityRow>,
    pub months: BTreeMap<String, ActivityRow>,
    pub total: Option<ActivityRow>,
}

impl ActivityRow {
    fn accumulate(&mut self, row: &Self) {
        self.sessions += row.sessions;
        self.minutes += row.minutes;
        self.revisions += row.revisions;
        for (kind, count) in &row.kinds {
            let target = self.kinds.entry(kind.clone()).or_default();
            target.added += count.added;
            target.removed += count.removed;
        }
    }
}

// Precompute the preceding eligible revision through structure-only nodes.
// A merge or gap cuts the path. Forks can share the same predecessor.
fn eligible_revisions(h: &History) -> HashMap<&str, (&Revision, Option<&str>)> {
    let mut last = HashMap::new();
    let mut eligible = HashMap::new();
    for r in &h.revisions {
        let prior = r
            .parents
            .first()
            .and_then(|p| last.get(p.as_str()))
            .copied();
        let id = r.id.as_str();
        match r
            .events
            .iter()
            .find(|e| e.kind != "structure")
            .map(|e| e.kind.as_str())
        {
            Some("merge" | "gap") => (),
            None => {
                if let Some(prev) = prior {
                    last.insert(id, prev);
                }
            }
            Some(_) => {
                eligible.insert(id, (r, prior));
                last.insert(id, id);
            }
        }
    }
    eligible
}

pub(crate) fn validate(
    raw: &[u8],
    h: &History,
    digest: &str,
    receipt_day: &str,
) -> Result<ActivitySummary> {
    let a: Activity = serde_json::from_slice(raw).context("S1 activity")?;
    ensure!(canonical(&a)? == raw, "noncanonical S1");
    ensure!(a.version == "omp-activity/1", "unsupported S1 version");
    ensure!(a.history_hash == digest, "S1 history digest mismatch");
    let eligible = eligible_revisions(h);
    let mut assigned = HashSet::new();
    let mut days = BTreeMap::<String, ActivityRow>::new();
    let mut prior_session = None;
    for s in &a.sessions {
        let date = NaiveDate::parse_from_str(&s.day, "%Y-%m-%d").context("invalid session date")?;
        ensure!(
            s.day.len() == 10 && !s.day.starts_with("0000") && date.to_string() == s.day,
            "invalid S1 date"
        );
        ensure!(
            (1..=1440).contains(&s.minutes),
            "invalid session editing minutes"
        );
        let first = s.revisions.first().context("empty session")?;
        let order = (&s.day, first);
        ensure!(
            prior_session.is_none_or(|prev| prev < order),
            "invalid session order"
        );
        prior_session = Some(order);
        let row = days.entry(s.day.clone()).or_default();
        row.sessions += 1;
        row.minutes += u64::from(s.minutes);
        row.revisions += s.revisions.len();
        let mut previous = None;
        for id in &s.revisions {
            let (r, parent) = eligible
                .get(id.as_str())
                .context("unknown or ineligible S1 revision")?;
            ensure!(assigned.insert(id), "duplicate S1 assignment");
            ensure!(
                previous.is_none() || previous == *parent,
                "discontinuous session ancestry"
            );
            previous = Some(id.as_str());
            for e in &r.events {
                if e.kind == "structure" {
                    continue;
                }
                let count = row.kinds.entry(e.kind.clone()).or_default();
                count.added += u128::from(e.added.context("missing H1 addition")?);
                count.removed += u128::from(e.removed.context("missing H1 removal")?);
            }
        }
    }
    let mut months = BTreeMap::<String, ActivityRow>::new();
    let mut total = ActivityRow::default();
    let mut clock_warnings = vec![];
    for (day, row) in &days {
        if day.as_str() > receipt_day {
            clock_warnings.push(day.clone())
        }
        months.entry(day[..7].into()).or_default().accumulate(row);
        total.accumulate(row);
    }
    Ok(ActivitySummary {
        eligible: eligible.len(),
        assigned: assigned.len(),
        unassigned: eligible.len() - assigned.len(),
        dates: days.len(),
        first: days.keys().next().cloned(),
        last: days.keys().next_back().cloned(),
        clock_warnings,
        months,
        total: (!days.is_empty()).then_some(total),
        days,
    })
}

#[cfg(test)]
mod tests;
