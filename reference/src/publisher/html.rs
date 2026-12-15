//! Standalone, script-free HTML. Treat all input strings as untrusted text.
use super::*;
use std::fmt::Write;

pub(crate) fn esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
pub(crate) fn start(title: &str) -> String {
    let mut page = String::from(
        r#"<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<title>"#,
    );
    page.push_str(&esc(title));
    page.push_str(r#"</title>
<style>
html{background:#eff3f1}body{max-width:54rem;margin:2rem auto;padding:3rem 5%;color:#172a35;font:16px/1.5 system-ui;overflow-wrap:anywhere;background:white;border-top:6px solid #065e60}
header{display:flex;justify-content:space-between;gap:1rem;flex-wrap:wrap;font-size:.8rem;letter-spacing:.07em}
code{font-size:14px}small{color:#425762}h2{font-size:1.1rem}li{margin-bottom:.45rem}
aside{padding:1rem;background:#edf7f5;border-left:3px solid #065e60}td,th{font-variant-numeric:tabular-nums}
@media(max-width:600px){body{margin:0;padding:1rem}table{font-size:12px;table-layout:fixed}}
article{border-left:3px solid #9db2b2;padding-left:1rem;margin:1.5rem 0}article p{margin:.35rem 0}h3{margin-bottom:.45rem}h1{font:2.2rem Georgia,serif}h2,summary{border-top:1px solid #9db2b2;padding-top:1rem;margin-top:2rem}
strong,summary{color:#065e60}summary{cursor:pointer}table{border-collapse:collapse;width:100%;text-align:left}
td,th{padding:.45rem;border-bottom:1px solid #ccd9d8}pre{font-size:12px;white-space:pre-wrap}
@media print{html{background:white}body{margin:0;padding:0;font-size:10pt}article,tr,h2{break-inside:avoid}h2,h3,header{break-after:avoid}aside{break-inside:avoid}pre{font-size:8pt}}
</style><body>"#,
    );

    page
}
pub(crate) fn finish(
    mut page: String,
    record: &impl Serialize,
    reproduction: &str,
) -> Result<String> {
    writeln!(
        page,
        "<h2>Reproduce these checks</h2><p>{}</p><details><summary>Full verification record · JSON</summary><pre>{}</pre></details></body></html>",
        esc(reproduction),
        esc(&serde_json::to_string_pretty(record)?)
    )?;
    Ok(page)
}

impl Report<'_> {
    pub fn html(&self) -> Result<String> {
        let mut page = start("OMP publisher report");
        self.write_html(&mut page, false)?;
        finish(page, self, self.reproduction)
    }
    pub(crate) fn write_html(&self, page: &mut String, combined: bool) -> Result<()> {
        writeln!(
            page,
            "<header><span>OMP / PUBLISHER REPORT</span><strong>{}</strong></header><h1>{} {}</h1><aside>{} · <b>{}</b><br>Editorial criteria · <b>{}</b><br><small>Trust policy {} · revision {} · {}</small></aside><p>{}</p><ul>",
            esc(self.designation),
            self.level.map_or("", |l| match l {
                Level::E1 => "E1",
                Level::E2 => "E2",
                Level::E3 => "E3",
            }),
            esc(self.label),
            if combined {
                "P1 eligibility alone"
            } else {
                "Production intake"
            },
            if self.production_eligible {
                "Eligible"
            } else {
                "Not eligible"
            },
            self.outcome.label(),
            esc(self.policy_id),
            self.policy_revision,
            esc(&self.evaluated),
            esc(self.limitation)
        )?;
        for code in &self.blockers {
            writeln!(
                page,
                "<li>Intake blocked · {}</li>",
                esc(&code.replace('_', " "))
            )?;
        }
        for e in &self.exceptions {
            writeln!(page, "<li>{}</li>", esc(e))?
        }
        page.push_str("</ul>");
        if let Some(c) = self.criteria {
            writeln!(
                page,
                "<h2>Editorial criteria · {} · revision {}</h2>",
                esc(&c.id),
                c.revision
            )?;
        }
        if let Some(digest) = &self.criteria_digest {
            writeln!(
                page,
                "<p>Criteria SHA-256 · <code>{}</code></p>",
                esc(digest)
            )?;
        }
        for b in &self.bounds {
            writeln!(
                page,
                "<p><b>{} · {}</b><br>Sequence {} · deadline {}<br>Independent upper bound {}</p>",
                esc(&b.target),
                b.outcome.label(),
                b.seq.map_or_else(|| "unresolved".into(), |i| i.to_string()),
                esc(b.deadline.as_deref().unwrap_or("none")),
                esc(b.upper.as_deref().unwrap_or("unavailable"))
            )?;
        }
        for (name, result) in &self.requirements {
            if !name.starts_with("direct bound ") {
                writeln!(page, "<p>{} · {}</p>", esc(name), result.label())?
            }
        }
        writeln!(
            page,
            "<h2>Submitted file</h2><p>Local digest comparison · {:?}</p><p>File SHA-256 · <code>{}</code></p><p>Expected · <code>{}</code></p><p>Package · <code>{}</code></p><h2>Witness and independent time</h2>",
            self.subject.comparison,
            esc(self.subject.actual.as_deref().unwrap_or("Unavailable")),
            esc(self.subject.expected.as_deref().unwrap_or("Unavailable")),
            esc(self
                .subject
                .package_digest
                .as_deref()
                .unwrap_or("Unavailable"))
        )?;
        if let Some(t) = &self.trust {
            writeln!(
                page,
                "<p>{} · {} · status as of {}</p>",
                esc(self.subject.issuer.as_deref().unwrap_or("Unavailable")),
                esc(&t.witness_operator),
                esc(&t.status_as_of)
            )?;
            writeln!(
                page,
                "<p>Policy current · {}. Required trust bounds met · {}. Expires {}.</p>",
                t.current,
                t.required_bounds_met,
                esc(&t.expires)
            )?;
            page.push_str("<table><thead><tr><th>Receipt</th><th>Witness time</th><th>Witness</th><th>Independent upper bound</th></tr></thead><tbody>");
            for d in &t.receipts {
                writeln!(
                    page,
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    d.seq,
                    esc(&d.received),
                    esc(d.witness),
                    esc(d.timestamp.upper.as_deref().unwrap_or(d.timestamp.status))
                )?
            }
            page.push_str("</tbody></table>");
        }
        writeln!(page, "<h2>History · {:?}</h2>", self.history_status)?;
        if let Some(h) = &self.history {
            writeln!(
                page,
                "<p>{} revisions · {} gaps · {} baseline characters · {} final characters</p>",
                h.revisions, h.gaps, h.baseline, h.final_length
            )?;
            page.push_str("<table><tr><th>Client event</th><th>Added</th><th>Removed</th></tr>");
            for (kind, count) in &h.client_reported {
                writeln!(
                    page,
                    "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc(kind),
                    count.added,
                    count.removed
                )?
            }
            page.push_str(
                "</table><small>Merge adjustments are separate from ordinary edits.</small>",
            )
        }
        writeln!(
            page,
            "<h2>Client-reported activity · {:?}</h2>",
            self.activity_status
        )?;
        if let Some(a) = &self.activity {
            writeln!(
                page,
                "<p>{} of {} eligible revisions assigned. Editing minutes can overlap and do not measure hours worked.</p>",
                a.assigned, a.eligible
            )?;
            if let Some(total) = &a.total {
                writeln!(
                    page,
                    "<p>{} disclosed dates · {} sessions · {} session editing minutes</p>",
                    a.dates, total.sessions, total.minutes
                )?;
                page.push_str("<table><tr><th>Month</th><th>Sessions</th><th>Editing minutes</th><th>Revisions</th></tr>");
                for (month, row) in &a.months {
                    writeln!(
                        page,
                        "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                        esc(month),
                        row.sessions,
                        row.minutes,
                        row.revisions
                    )?
                }
                page.push_str("</table>");
            } else {
                page.push_str("<p>Session timing unavailable.</p>")
            }
        }
        Ok(())
    }
}
