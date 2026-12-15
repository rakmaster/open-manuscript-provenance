# Longitudinal provenance · OMP L1

Discussion draft · 14 December 2026 · Optional profile for [OMP 0.1](SPEC.md), [H1](HISTORY.md) and [T1](TRUST.md). MUST and MUST NOT express requirements. L1 changes no signed 0.1 bytes.

## 1. The publisher's question

**What earlier evidence can I independently check against this submission?** An L1 presentation selects earlier snapshots and the submitted export in one witnessed project. Each snapshot binds a cumulative H1 graph to an exact file digest. A publisher can separately check graph continuity, independent time observations and any earlier files actually disclosed.

A single E3 export dates one snapshot. L1 asks for evidence at multiple points. L1 is neither an E4 level nor an authorship certificate. A client can prepare several drafts in advance, choose which to show, or record inaccurate events. A witness can issue inconsistent chains to different parties. Neither the first appearance of prose nor human composition, originality, AI use, identity or working time follows from this profile.

> Example finding: On January 15 an independent authority timestamped a receipt committing to a draft digest. On March 15 it timestamped a receipt for the submitted export. The earlier revision records are unchanged in the later graph. The earlier file was withheld, so the publisher could not compare its text.

## 2. Capture over time

1. Opt in separately to capture, witnessing and disclosure. Maintain stable H1 history and revision IDs. A client may offer a checkpoint after a changed writing day, a milestone or a manual request. No prescribed cadence, word quota, paid account or activity tracking is part of L1.
2. Freeze a reproducible file and its cumulative H1 at a selected head. A private checkpoint file can be a lossless manuscript snapshot. It need never be published. Use H1's ordinary consecutive **draft** (history) and **export** (file) receipts with null stats, fresh nonces and the same witness project. An optional S1 draft may precede either pair. A single H1 pair remains usable without L1.
3. Obtain a direct independent T1 token on the **export receipt** promptly. A separate direct token on the history receipt remains optional for L1 and required for E3. Keep the original openings, files, canonical histories, tokens and validation evidence. Encrypt private artifacts, including recoverable keys, under the author's control.
4. Offline edits keep their local ancestry. Queue frozen snapshots and obtain receipts at reconnection. Preserve their order on the selected branch. Never present a local date as a witness date. If interrupted follow H1 retry rules. Do not overwrite receipts, silently replace history or count a retry as progress.
5. At submission, use the exact delivered bytes for the final pair. Include every receipt from 1 through the final export N. Earlier openings and files may be withheld. A later L1 presentation cannot add an earlier trustworthy date to an old file.

The witness sees ordinary commitments. The base receipt chain links each export to its preceding history receipt. A direct token on the export therefore covers that link indirectly. It is **not** a direct timestamp on the H1 receipt. Earlier and final T1 results MUST remain separate.

## 3. Disclosure format

Deliver one standard package, the submitted file, the selected canonical H1 files, an optional set of exact earlier files, and one separate canonical UTF-8 JSON index. Apply SPEC §§3 and 9 and H1 §2. No BOM, trailing newline, duplicate keys, unknown fields or unsafe integers. The index contains exactly these fields.

| Field | Rule |
|---|---|
| version | Literal string `omp-longitudinal/1` |
| package_hash | Unpadded base64url SHA-256 of the canonical complete package as presented, as in P1 |
| exports | Array of at least two strictly increasing positive export receipt sequences. Last MUST equal N. First MUST be at least 2. Adjacent selected sequences differ by at least 2. |

For each selected sequence q, supply the H1 bytes keyed by q and optionally the snapshot bytes keyed by q. The submitted file is mandatory at N. Keys are unique positive sequence numbers. Reject unselected or duplicate artifact keys. This is a logical mapping, independent of transport. The [example](examples/longitudinal/) uses decimal sequence numbers as local file labels. Do not follow author-provided paths or URLs.

The index is an **unsigned selection**, never a trust anchor. Compute and report its SHA-256 digest as well as package_hash. A different selection can be created for the same export. Recompute after changing any disclosures or tokens. The index contains no trusted dates, names, counts, levels, signatures or verdicts. Present one lineage per index. When comparing presentations, check all shared records, including across branches.

## 4. Verification

### 4.1 Bind each point

1. Verify the complete package and submitted bytes under SPEC §5 and T1 with publisher-selected trust. Require an accepted chain and the final H1 binding. Recompute package_hash, index digest and all selected sequences. Never trust precomputed results supplied by the submitter.
2. For every q require verified openings at q − 1 and q. Check the H1 draft/export kinds, project, null stats, exact H1 byte digest, graph validity and agreement of H1 export_hash with the export opening. Apply H1 to the corresponding prefix, excluding later receipts from that point. Reuse the verified full chain. Verify any supplied earlier file byte-for-byte. An absent prior file permits **digest only**. Never say its bytes or contents were checked.
3. Require one issuer, project and H1 history ID throughout. Use the authenticated T1 decision for each q. Reject duplicate tokens for a sequence under SPEC §5. The token must be direct, independent and usable for that exact receipt. Witness time, the next receipt, S1 days, file metadata and another point's token cannot substitute.
4. Resource limits, unsupported inputs, missing proofs and mismatches must be visible. Preserve valid base results separately. Do not silently drop an unsuccessful selected point to improve the verdict.

### 4.2 Graph continuity

For every adjacent pair A, B to demonstrate progression, A.head MUST be a **strict ancestor** of B.head through ordered H1 parent references. Traverse either parent of a merge. Every revision in A MUST exist in B under the same ID with byte-identical canonical record contents, including event order and parent order. Compare by ID, never by JSON array position. Reordering independent nodes in a valid topological ordering does not change a record. Reject conflicting records across any disclosed snapshots of the same history.

- A sibling branch is not a successor. Both branches may lead to the same later merge. Report them as separate paths, never as sequential editing. Do not double-count shared ancestry.
- Require distinct selected heads and pairwise distinct export digests for demonstrated progression. An identical head with unchanged records fails distinctness only. Unchanged re-exports, duplicate file content and exact reversions can be legitimate. Report them as insufficient distinct evidence, never as misconduct. A different digest can reflect formatting alone.
- Show baseline length, final length, gap count and **new revision IDs** per transition. Compute new records by set difference. A merge can introduce records that already existed on another branch. Report these as newly disclosed records, never necessarily newly written. Never sum cumulative totals. H1 gaps remain visible even when the lineage links pass. A gap in observed events and a period without a selected checkpoint are different facts.

### 4.3 Time observations

For each export token obtain T1's authenticated generation time g and uncertainty a. Use exact UTC instants. Compute the closed issuance interval [L, U] = [g − a, g + a]. Only U supplies an upper bound on receipt existence. **L is not a lower bound on creation.**

For each transition require U(A) strictly before L(B) for independently separated observations. Touching, overlapping or reversed intervals do not establish that ordering. Keep each valid individual bound and show the exception. Report the minimum separation between the first and last **token issuances** as L(last) − U(first) only when every transition passes. Never label this value a writing span, effort or time between edits. Never use the difference of upper bounds to infer minimum separation.

Tokens can be obtained long after receipts, including for a batch of preexisting drafts. Show receipt times alongside issuance windows. Flag overlapping windows, reversed order, witness clock regressions, identical witness times and any stamping delay beyond a publisher's predeclared tolerance. Report observed offsets from witness time without treating that clock as independently proven. The profile sets no global minimum number of days. A publisher may separately specify a minimum separation and checkpoint count before evaluation. These are requirements on evidence availability only. Report their results separately from P1.

## 5. File and text comparison

Give every selected export one of **digest only**, **bytes matched**, **bytes mismatched** or **unresolved**. An undisclosed file is not a match. A mismatch fails that presentation. File comparison cannot be inferred from graph consistency. Report content comparison separately.

The optional `utf8-lines/1` comparison applies only when the publisher identifies both files as plain manuscript text and both match their digests. Decode strict UTF-8 without stripping a BOM or normalizing Unicode. Split on LF, retaining each LF on its preceding line. Keep any nonempty final fragment. Do not create a phantom empty line. CR is significant. For each distinct line x count its occurrences in A and B. Report the sum of min(countA(x), countB(x)), alongside total lines in each file. Compare each disclosed earlier file to the final export. Do not reveal lines or line hashes in the report.

This unordered count includes repeated and blank lines, and ignores position. It cannot establish who originated matching text or measure the proportion of human writing. Do not apply this method to PDF, DOCX, JSON projects or extracted text without a separately specified extraction profile. Withheld, unsuitable or undecodable inputs yield **not compared**, never zero similarity.

## 6. Required report and outcomes

| L1 result | Rule |
|---|---|
| **Demonstrated** | All selected bindings, immutable ancestry, distinctness and directly timed, strictly separated observations pass. |
| **Inconsistent** | A presented proof fails integrity, an artifact mismatches, a selection is malformed, or the claimed lineage conflicts. Identify the failing point and reason. |
| **Not demonstrated** | Required evidence is absent or insufficient (including a requested but absent presentation), including missing direct bounds, non-independent time, repeated snapshots or non-separated windows. |
| **Undetermined** | Required checks could not be completed, for example due to expired policy, unavailable status evidence or work limits. |
| **Not evaluated** | L1 was neither requested nor supplied. |

Precedence for simultaneous results is Inconsistent, Not demonstrated, Undetermined, then Demonstrated. Preserve all available reasons. A rejected witness or denied timing authority cannot support a proof. Treat policy rejection as Not demonstrated unless there is a separate integrity failure. An untrusted or stale anchor with unresolved status is Undetermined. Report **simulation only** whenever any test anchor participates.

Check independent evidence even when a prerequisite for another check is absent. For example, a missing export opening leaves the draft commitment available for checking the supplied H1 digest. Report both the missing opening and any detected H1 mismatch. A missing index must not erase an independently established integrity failure. Never infer an opening from a neighboring artifact.

Report each pair’s binding separately from its direct timestamp and the overall result. Distinguish verified, incomplete, inconsistent and untrusted pairs. Label local digest comparisons explicitly. Only a trusted chain and valid pair may support verified file matches or graph summaries. Require verified endpoints for text comparison and verified adjacent points with a valid transition for newly disclosed revision counts. Continue to report independently established mismatches and timing evidence.

Report the evaluated export and index digests, issuer, project, sequence range, selected sequences, trust snapshot and evaluation time. Identify unselected receipt ranges without guessing what they contain. For each point show the head, receipt sequence, UTC witness claim, TSA identity, interval, direct status, graph counts, gaps, file check and comparison method. Show actual disclosed coverage. Never claim a complete, latest or unique timeline. Label reports private and expose only the information approved for disclosure. Re-run verification from source material.

L1 is an additional finding. It never upgrades E1–E3, supplies a missing P1 deadline, or automatically satisfies a publisher rule. P1-only software MUST make no L1 claim. If a publisher requires L1, enforce a separate gate requiring a live Demonstrated result plus the publisher's predeclared evidence and disclosure requirements. Require P1 production eligibility independently. Failure of either gate blocks automated intake. Do not infer missing L1 from an unmarked older draft.

### 6.1 Mandatory publisher policy

Publishers requiring L1 MUST select a versioned, independently provisioned policy before inspecting the submission. Record its identifier, revision, SHA-256 digest of the canonical criteria, and effective requirements. The policy specifies the minimum number of selected exports, minimum separation of first and last token issuances, earlier file disclosure, text comparison mode and optional delay warning tolerance. These criteria do not alter the L1 evidence finding.

The saved requirement triggers evaluation even when the submitter omits the index. Missing evidence blocks intake. A verifier unable to evaluate a required profile MUST withhold automated approval. Local overrides may strengthen the thresholds or disclosure requirement. They cannot weaken the policy or silently authorize text analysis. A delay warning alone does not block intake.

Keep the P1 assessment separately visible. Use only the combined result for automation when L1 is mandatory. A policy digest identifies the criteria used. Publishers must authenticate the policy source and enforce the expected revision independently.

## 7. Privacy and limits

An H1 file exposes the full ancestry of its selected head. Hiding an intermediate snapshot does not hide revisions included in a later H1. Stable IDs, file digests, sizes, timing and comparisons can link submissions. Preview the exact disclosure. Default to withholding earlier file contents. Retain private snapshots securely, offer export and deletion controls, and explain that already shared records cannot be recalled. No individual keystrokes, device tracking, writing schedules or S1 sessions are required.

A verifier should bound total work across all files, reuse checked receipts, and compare each revision record once per presented graph. Long projects may exceed OMP 0.1 verifier limits. Report that as incomplete verification. This draft does not define cross-witness migration, archival renewal, a transparent public log, or proof that prose evolved continuously.
