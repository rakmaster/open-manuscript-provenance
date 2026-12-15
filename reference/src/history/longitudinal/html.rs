//! Private, standalone L1 presentation of the already evaluated report.
use super::{Outcome, Point, Report};
use crate::publisher::html::{esc, finish, start};
use anyhow::Result;
use std::fmt::Write;

fn value(s: Option<&str>) -> String {
    esc(s.unwrap_or("Unavailable"))
}

// Preserve nanoseconds even for spans beyond the exact range of a float.
fn seconds(ns: i128) -> String {
    let magnitude = ns.unsigned_abs();
    let sign = if ns < 0 { "-" } else { "" };
    let decimal = format!(
        "{sign}{}.{:09}",
        magnitude / 1_000_000_000,
        magnitude % 1_000_000_000
    );
    format!("{} s", decimal.trim_end_matches('0').trim_end_matches('.'))
}

impl Report<'_> {
    /// Render both gates and the full escaped verification record without external resources.
    pub fn html(&self) -> Result<String> {
        let mut page = start("OMP longitudinal provenance · Private");
        let outcome = match self.outcome {
            Outcome::Demonstrated => "Demonstrated",
            Outcome::NotDemonstrated => "Not demonstrated",
            Outcome::Inconsistent => "Inconsistent",
            Outcome::Undetermined => "Undetermined",
            Outcome::NotEvaluated => "Not evaluated",
        };
        let eligibility = if self.intake_eligible {
            "Eligible"
        } else {
            "Not eligible"
        };
        let span = self
            .minimum_issuance_separation_ns
            .map(seconds)
            .unwrap_or_else(|| "Unavailable".into());
        writeln!(
            page,
            "<header><span>OMP / L1 · PRIVATE</span><strong>{}</strong></header>
 <h1>Longitudinal provenance</h1>
 <aside>Combined intake · <b>{eligibility}</b><br>L1 evidence · <b>{outcome}</b><br>
 Minimum separation of token issuances · <b>{span}</b><br>
 <small>Evaluated {}</small></aside><p>{}</p>",
            esc(self.p1.designation),
            esc(&self.p1.evaluated),
            esc(self.scope)
        )?;
        if !self.gate_blockers.is_empty() || !self.reasons.is_empty() || !self.warnings.is_empty() {
            page.push_str("<h2>Findings</h2><ul>");
            for b in &self.gate_blockers {
                writeln!(page, "<li><b>Intake blocked</b> · {}</li>", esc(b))?;
            }
            for r in &self.reasons {
                writeln!(page, "<li>{}</li>", esc(r))?;
            }
            for w in &self.warnings {
                writeln!(page, "<li><b>Warning</b> · {}</li>", esc(w))?;
            }
            page.push_str("</ul>");
        }
        if self
            .p1
            .criteria
            .and_then(crate::publisher::Criteria::longitudinal)
            .is_some()
        {
            page.push_str("<p><b>L1 required by saved publisher criteria</b></p>");
        }
        let req = &self.requirements;
        writeln!(
            page,
            "<h2>Publisher requirements</h2><p>At least {} checkpoints · Minimum separation {} s · Earlier files {}<br>Delay warning threshold {} · Text comparison {}</p>",
            req.minimum_points.max(2),
            req.minimum_seconds,
            if req.require_files {
                "required"
            } else {
                "optional"
            },
            req.delay_tolerance_seconds
                .map_or_else(|| "unset".into(), |v| format!("{v} s")),
            if req.plain_text {
                "utf8-lines/1"
            } else {
                "disabled"
            }
        )?;
        let subject = &self.p1.subject;
        writeln!(
            page,
            "<h2>Disclosure</h2><p>Project · <code>{}</code><br>Index SHA-256 · <code>{}</code></p>
 <p>{} checkpoints reported · {} files matched at verified checkpoints</p>",
            value(subject.project.as_deref()),
            value(self.index_digest.as_deref()),
            self.points.len(),
            self.points
                .iter()
                .filter(|p| p.file == "bytes matched")
                .count()
        )?;
        for [a, b] in &self.unselected_ranges {
            writeln!(page, "<p>Unselected receipts · {a}–{b}</p>")?;
        }
        page.push_str("<p>Each interval dates token issuance. Only the upper edge bounds receipt existence. Newly disclosed revisions may include earlier work on another branch.</p>");
        for p in &self.points {
            p.write_html(&mut page, subject.final_sequence == Some(p.seq))?;
        }
        page.push_str("<hr><p><b>P1 assessment</b> · Combined intake also requires L1 and the publisher’s disclosure rules.</p>");
        self.p1.write_html(&mut page, true)?;
        finish(
            page,
            self,
            &format!(
                "{} Include the canonical L1 index, selected histories, disclosed files and the same L1 requirements. Recheck the source evidence before relying on this editable report.",
                self.p1.reproduction
            ),
        )
    }
}
impl Point {
    fn write_html(&self, page: &mut String, submitted: bool) -> Result<()> {
        writeln!(
            page,
            "<article><h3>Export {} · {}</h3><p>Checkpoint binding · <b>{:?}</b><br>File · <b>{}</b><br>Witness claim · {}<br>Direct timestamp · {} · Authority · {}</p>",
            self.seq,
            if submitted {
                "Submitted file"
            } else {
                "Earlier checkpoint"
            },
            self.binding,
            esc(self.file),
            esc(&self.received),
            esc(self.direct_status),
            value(self.tsa.as_deref())
        )?;
        if self.binding != super::Binding::Verified && self.local_digest_match == Some(true) {
            page.push_str("<p>Local digest match only. Checkpoint not authenticated.</p>");
        }
        if let Some([lo, hi]) = self.interval {
            writeln!(page, "<p>Issuance window · {} to {}</p>", lo, hi)?;
        }
        if let Some(ns) = self.generation_minus_received_ns {
            writeln!(
                page,
                "<p>Token time minus witness claim · {}</p>",
                seconds(ns)
            )?;
        }
        if let Some(g) = &self.graph {
            writeln!(
                page,
                "<p>{} revisions · {} gaps · {} baseline characters · {} head characters</p>",
                g.revisions, g.gaps, g.baseline, g.final_length
            )?;
        } else {
            page.push_str("<p>Verified history unavailable</p>");
        }
        if let Some(n) = self.newly_disclosed_revisions {
            writeln!(page, "<p>Newly disclosed revisions · {n}</p>")?;
        }
        if let Some(c) = &self.comparison {
            writeln!(
                page,
                "<p>{} · Common lines · {} · Earlier lines · {} · Submitted lines · {}</p>",
                esc(c.method),
                c.common,
                c.earlier,
                c.submitted
            )?;
        } else if !submitted {
            page.push_str("<p>Text not compared</p>");
        }
        writeln!(
            page,
            "<small>History · <code>{}</code><br>Head · <code>{}</code><br>Export SHA-256 · <code>{}</code></small></article>",
            value(self.history.as_deref()),
            value(self.head.as_deref()),
            value(self.export_hash.as_deref())
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::seconds;
    #[test]
    fn decimal_seconds_are_exact() {
        assert_eq!(seconds(-1), "-0.000000001 s");
        assert_eq!(seconds(12_300_000_000), "12.3 s");
        assert_eq!(seconds(10_000_000_000_000_001), "10000000.000000001 s");
    }
}
