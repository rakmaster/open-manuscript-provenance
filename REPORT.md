# Publisher verification reports and evidence certification · OMP P1

Discussion draft for [OMP 0.1](SPEC.md), [H1](HISTORY.md), [S1](ACTIVITY.md) and [T1](TRUST.md). MUST and MUST NOT are requirements. This is a reporting profile. It introduces no new package fields, credential issuer or certification mark.

**Publisher question:** Does the file I received match a witnessed export, and which independent time bounds can I rely on? P1 assigns an evidence level to that file under a named policy at a stated evaluation time. It cannot establish human authorship, absence of AI, ownership, the truth of client events or whether a newer export exists.

## 1. Inputs and scope

The verifier MUST obtain the submitted file bytes, evidence package and any disclosed H1 or S1 files. Select the witness trust policy and editorial requirements independently of the submitter. Compute the actual digest locally when possible. A filename, URL, screenshot, PDF, displayed hash or prior report alone cannot establish a match. Missing file bytes mean no level.

Identify the subject by actual SHA-256 digest, issuer, project and final sequence N. Identify the evaluated package by SHA-256 of its canonical JSON bytes, including all disclosures and tokens. Use SPEC §9 encoding. Show unavailable fields as unavailable if parsing fails. Changing disclosures can change this package digest without changing the export. Scope all statements to this presentation. Distinguish author-supplied titles and names from verified identifiers.

Run SPEC §5 and T1 for every receipt, then H1 and S1 where supplied. Preserve simultaneous failures. No level may bypass a failed prerequisite. If resource limits, unsupported algorithms or unavailable policy data prevent a required check, mark it unresolved. Never substitute a successful comparison against an untrusted opening for a trusted export.

## 2. Certification levels

Assign exactly the highest satisfied row. The conditions are cumulative. Use the label with its code, scope and policy. A bare badge is insufficient.

| Code | Required label | Additional conditions |
|---|---|---|
| E1 | Witnessed export | Exact file match, valid base package including all disclosed openings, valid signatures and links throughout, and every witness decision accepted under T1 |
| E2 | Independently timed export | E1 and a usable **direct** independent upper bound U on receipt N |
| E3 | Independently timed export and history | E2 and valid H1 with its own usable **direct** independent bound on receipt N − 1 |

If E1 fails, show **No level** and reasons. A retired key accepted on the witness clock qualifies under the configured T1 policy only with that reliance disclosed. Test anchors MUST produce conspicuously simulated results only. An explicitly distrusted witness cannot be overridden by a timestamp.

E3 attests to the committed history file as a whole. It gives no independent dates to individual revisions. The two receipts may have been submitted seconds apart. E3 requires neither different TSAs nor a minimum writing period. H1 gaps and preexisting text MUST remain visible. An independently timed history without a timed export stays E1 with its own bound displayed. S1 never increases the level. Withholding session data incurs no level penalty.

An invalid optional artifact cannot support its corresponding claim. If the underlying base checks still pass, keep the independently supported lower level and display the failure beside it. For example, a changed H1 file may leave E2 intact, while a changed opening that breaks the base commitment eliminates every level. A stripped token and a token never obtained may look identical. Never infer intent.

## 3. Publisher requirements

Freeze the criteria before evaluation. Record a policy identifier and revision, minimum level, required disclosures, sequences requiring direct bounds and any inclusive UTC deadlines. Do not allow submitter-provided criteria to weaken them. Report every requirement separately, then aggregate.

| Result | Meaning |
|---|---|
| Met | Every required condition is established |
| Not demonstrated | A required check failed, evidence is missing, or a usable upper bound is later than the deadline |
| Undetermined | A required check could not be completed, for example because trust data expired |

A definitive unmet condition takes precedence over an undetermined one. Otherwise any unresolved prerequisite yields Undetermined. Evaluate the underlying checks for the required level before comparing levels. Missing optional data has no effect. If no editorial policy was selected show **Not evaluated**. No policy outcome constitutes a publishing decision.

For an inclusive deadline D require a usable direct U ≤ D for the exact requested receipt. Compare without rounding. A later bound does not prove late creation. If S1 coverage is required, specify whether the requirement is a valid S1 file, nonempty session evidence, or assignment of every eligible revision. The last requires at least one eligible revision and zero unassigned. Report recording gaps independently. Avoid criteria based on author behavior or writing speed.

## 4. Required presentation

Use this order for a full report. A summary MUST expose the level, policy result, material exceptions and limitations together, with access to the detailed checks. Do not rely on color alone.

1. **Decision.** Show the code and label or No level, policy outcome, exceptions and the human-authorship limitation. Identify verifier and version, UTC evaluation time, profile versions, trust policy revision, freshness and editorial criteria.
2. **File and package.** Show the actual and expected export digests, comparison, package digest, subject identifiers, receipt range and disclosed opening sequences. Do not imply chain completeness beyond N.
3. **Trust and time.** Include the T1 §6 record per receipt, including reasons and all warnings. Separate witness-reported receipt times, independent upper bounds and client-reported dates. Count only directly bounded receipts. Mark a missing bound explicitly. Give each deadline its own outcome.
4. **History.** State H1 status and binding. For valid H1 show baseline and final lengths, revision count, gaps, unknown-source additions and separate per-kind totals under H1 §3. Do not count merge adjustments as user edits.
5. **Activity.** State S1 status and binding. For valid S1 include ACTIVITY §4 coverage, dates, daily and monthly results and clock warnings. Withheld evidence is unavailable, never zero. Suppress invalid aggregates. No percentage of human writing or AI suspicion score is permitted.
6. **Reproduction.** Identify which files and trust snapshot were used and how to repeat the checks. Give a remedy for missing or unresolved evidence, such as obtaining the exact export or refreshing trust information. Re-evaluate on policy or incident changes.

Use distinct check states for passed, failed, unavailable, unresolved and not applicable. Preserve finer T1 statuses and specify dependencies when a check is blocked. A failure in supplied evidence MUST remain visible even when editorial criteria are met.

## 5. Distribution and certification boundaries

Treat a rendered report as a view. To rely on a shared result, recompute from the submission under publisher policy. A QR code is a locator only. A report signature can authenticate its issuer but cannot replace file comparison or policy evaluation. P1 defines no signed report envelope.

Get consent before sharing history or activity. Keep private reports access-controlled. Do not put digests, project identifiers, session dates or manuscript titles into public verification URLs. A public summary must indicate redactions and cannot stand in for a full report.

Only claim a level for the checked evidence. Do not certify a person, book's originality, software product or service as “OMP Certified”. The [implementation policy](IMPLEMENTATION-POLICY.md) remains in effect. Independent product conformance testing would require separate governance.

See the [example publisher decision and tests](examples/publisher/).
