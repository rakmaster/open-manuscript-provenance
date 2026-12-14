# Writing sessions and activity reports · OMP S1

Discussion draft for [OMP 0.1](SPEC.md) with [H1 history](HISTORY.md). S1 is optional. MUST and MUST NOT are requirements. A client can produce H1 without recording or disclosing any session data.

## 1. What counts as activity?

An **editing minute** is a UTC calendar minute containing at least one observed body edit. Two edits at 12:00:59 and 12:01:00 occupy two minutes. Fifty edits in one minute occupy one. This measures the distribution of recorded editing, never elapsed labor. Reading, planning, idle time and unrecorded work cannot be inferred.

Use the following rules before coalescing H1 events. They are capture requirements. A recipient cannot reconstruct them from the summary.

1. Track each local editing stream for one history separately. Count all H1 event kinds except structure, merge and gap. A paste or import occupies its observed minute regardless of length. Never count sync replay, remote changes, autosaves or focus alone.
2. Start on the first qualifying edit. Start a new session when at least 900 seconds have elapsed since the previous qualifying edit, at UTC midnight, on a new branch, or after closing the project, pausing capture, freezing an S1 export, a gap or a merge. End at the last qualifying edit. No idle time is added. Use monotonic elapsed time for inactivity. Do not join across restarts or infer activity from file timestamps.
3. Flush pending edits into a revision at session boundaries. Never split one revision between sessions. Count a minute once per session, even across multiple revisions. A structural revision alone occupies no minute. A structure event alongside text edits is allowed.
4. If the clock becomes unreliable, close the session. Leave affected revisions unassigned until reliable capture resumes. Preserve offline activity under its original client date. Witness submission never changes that date. Record an H1 gap only if the edits themselves were unobserved.
5. Discard precise timing after aggregation. No timing telemetry is required. A local implementation can retain only the current minute, previous monotonic edit time and running counts while capturing.

## 2. Activity file

Use canonical JSON bytes and the encoding and rejection rules of H1 §2. The object contains exactly these fields.

| Field | Value |
|---|---|
| version | Literal string `omp-activity/1` |
| history_hash | SHA-256 of the exact canonical H1 file, unpadded base64url |
| sessions | Array of zero or more session objects |

Each session contains exactly these fields.

| Field | Value |
|---|---|
| day | Valid Gregorian UTC date YYYY-MM-DD, years 0001–9999 |
| minutes | Integer from 1 to 1440, counting occupied minutes in this session |
| revisions | Nonempty array of H1 revision IDs in ancestry order |

A revision is eligible if it contains at least one qualifying event. Every listed ID MUST identify an eligible revision in the bound history. Each ID may occur at most once in the entire file. Session identity within this export is its first revision ID. Sort sessions by day then by that ID in ascending ASCII order. This ordering makes no claim about time within a day.

Within one session each successive revision MUST descend from the previous one on a single-parent path. Only structure-only revisions may intervene. Reject paths across gaps, merges or skipped edits. A single session may end on either branch of a fork. Never infer chronological order between branches from the order of H1 records.

Unassigned eligible revisions are allowed. They represent unavailable or withheld session evidence. An empty sessions array with eligible revisions means none are covered. No eligible revisions means coverage is inapplicable. No activity file means activity unavailable. These cases do not establish zero work.

## 3. Witnessing and disclosure

Freeze the export, H1 and S1 together. Submit three ordinary checkpoints with fresh nonces, null stats and the same project in this exact consecutive order.

| Sequence | Kind | file_hash input |
|---|---|---|
| N − 2 | draft | Canonical S1 bytes |
| N − 1 | draft | Canonical H1 bytes |
| N | export | Exact exported file |

The last two remain an ordinary H1 pair. If interrupted, retry with a fresh triple. A previously witnessed H1 pair cannot acquire an earlier activity receipt retroactively. A local summary can still be displayed as unbound.

Verify the base package ending at N and H1 first. Require all three authenticated openings for a witnessed S1 result. Check the additional draft's sequence, project, kind, stats and digest, then history_hash and all S1 rules. Absent evidence means unavailable. A disclosed mismatch fails S1. Report any base or H1 failure independently and never claim witnessed activity if either failed. Do not infer a purpose for an unrelated preceding draft without an S1 disclosure.

Obtain separate consent to capture and to share. Encrypt retained records with the manuscript. Preview exact disclosed dates and counts. Dates and branch associations can reveal routines. Never include device IDs, time zones, text or precise times. Omit sessions before commitment for partial disclosure. After commitment share the exact file or withhold it entirely. Sharing H1 alone remains possible by withholding S1 and its opening.

## 4. Publisher report

Recompute the report from validated files. Rendered documents and author-supplied totals are not verification inputs. Keep these sections distinct.

**Evidence.** Identify the export digest, witness, receipt range, base, H1 and S1 results, and any independent timestamps by receipt. Label client dates separately from receipt dates. A timestamp on the export alone cannot date individual sessions. Flag client days after the activity receipt's UTC day as clock inconsistencies. Never silently adjust dates or derive a witnessed writing period.

**Coverage.** Show assigned and eligible revision counts, unassigned count, H1 gap count, unknown-source additions and baseline length. A gap remains visible even when all eligible revisions are assigned. Never extrapolate withheld activity. Report coverage by revision count, never by fraction of prose.

**Client-reported activity.** For each disclosed UTC day report session count, sum of session editing minutes, assigned revision count and H1 added and removed totals by kind for assigned revisions only. Retain separate move and restoration counts. Exclude structure, merge and gap. Use exact integer sums. Group months by the first seven date characters and sum daily rows. Count distinct disclosed dates, report first and last dates if present, and omit missing days. Show overall H1 totals separately. Never add overlapping export histories together.

Two devices or two sessions can occupy the same minute. Sums may exceed 1440 per day. Label them **session editing minutes**, never unique minutes, hours worked or productivity. Do not cap totals or deduplicate by date. Display absent timing as unavailable. Do not rank authors or infer AI use, human authorship, identity or continuous observation.

## 5. Example

The [worked report](examples/activity/) covers both eligible revisions of the H1 example. One branch adds three typed scalars and the other deletes two. Their merge removes two relative to the first branch. The report counts two deletions, not four. The baseline contributes no session. The two client dates can precede a single batch upload by months.
