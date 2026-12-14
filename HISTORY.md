# Writing events and revision history · OMP H1

Experimental profile for [OMP 0.1](SPEC.md). H1 defines a file format for the history of one export. It adds no fields to 0.1 packages. MUST and MUST NOT are requirements. The [worked example](examples/history/) includes a validator for parsed objects.

## 1. What a successful check means

A witness received a commitment to a specific history before accepting the linked export receipt. The history names the same export bytes the publisher checked. Its revision counts are internally consistent. The client can fabricate the entire graph before submission. Neither the witness nor these checks establish how text was produced, whether an earlier draft contained the same prose, or when offline work happened.

**Example.** Two computers start with 10 characters. One types 3 offline. The other deletes 2. Both revisions point to the same parent. A merge that keeps both edits has 11 characters. Relative to the first branch it removes 2. Those 2 are a merge adjustment, never a second user deletion. Witness order cannot resolve this conflict.

## 2. File format

Use the encoding rules in SPEC §3 and §9, including rejection of duplicate keys and unknown fields. The file bytes MUST be the canonical UTF-8 JSON representation, without BOM or trailing newline. Each object has exactly the fields listed. Identifiers are local to this file's history. All counts and intermediate lengths are integers in [0, 2^53 − 1]. Binary fields use canonical unpadded base64url.

| Field | Meaning |
|---|---|
| version | Literal string `omp-history/1` |
| history | Random 16 bytes created locally once per manuscript history, even offline |
| project | 16 bytes matching the OMP witness project at submission |
| export_hash | SHA-256 of the exact exported file bytes |
| head | Revision ID selected for this export |
| revisions | Nonempty array of revisions in parent-before-child order |

The history ID stays stable across devices. A fork intended as a separate book takes a new history ID. Project assignment may happen after writing begins. Do not use a user identifier for either field.

### Revision

| Field | Meaning |
|---|---|
| id | Fresh random 16 bytes, unique within the history |
| parents | Ordered array of zero, one or two distinct earlier revision IDs |
| length | Number of Unicode scalar values in the resulting manuscript text |
| events | Ordered array of events, empty only for a baseline |

Each ID identifies one immutable record. Reuse across exports requires identical record bytes within the same history. A verifier comparing disclosures MUST flag conflicting records. IDs are references, not authentication. The witnessed digest covers the entire file.

Include the head and **exactly** its transitive ancestors, each once. The sole root has no parents and no events. Its length is the baseline, excluded from activity counts. A nonempty baseline represents preexisting text of unknown origin. A revision with one parent records changes from that parent. A two-parent revision records a reconciliation from the first parent, with the second documenting the other branch. Never concatenate parent texts or sum their lengths. More branches require successive merges.

### Event

Every event has exactly `kind`, `added` and `removed`. Counts measure the manuscript text affected, never bytes, words, key presses or time. Count Unicode scalar values as stored without normalization. Count an explicit line break as stored. Exclude formatting, generated separators, titles outside the body, notes and images. Keep the same body selection throughout a history. If the selection changes, record a gap. An export can contain layout and other matter, so its byte length need not match the head length.

| kind | Rule |
|---|---|
| typed | Observed direct text entry, including committed IME input |
| pasted | Observed clipboard insertion, including external paste |
| imported | Insertion from an imported document |
| dictated | Identified speech input |
| correction | Applied editorial suggestion |
| generated | Explicitly identified generated insertion. Never infer from prose |
| copied | Identified duplication from within this manuscript |
| unknown | Observed insertion with uncertain source |
| deleted | Removal only. added MUST be zero and removed positive |
| moved | Internal relocation. Both counts MUST be equal and positive |
| restored | Undo, redo or restoration. At least one count MUST be positive |
| structure | Body-neutral structural or formatting change. Both counts zero |
| gap | Unobserved interval. Both counts null |
| merge | Reconciliation against the first parent. Both counts numeric, possibly zero |

The first eight kinds require positive added and nonnegative removed. A replacement counts both sides under its insertion source. A cut followed by an unrelated paste is two events unless the client identifies a single move. A session boundary, autosave or sync retry alone creates no edit. Coalescing consecutive same-kind edits is permitted only when applying the combined removal then insertion is valid and preserves the result. Event count cannot be interpreted as a count of user actions.

## 3. Validation and reporting

1. Check encoding, field sets, types, identifiers and graph rules. Reject dangling references, repeated IDs, extra branches and cycles. Require exactly one root.
2. For one parent, require at least one event. A gap MUST stand alone. It resets the length to the client's reported revision length and marks coverage incomplete permanently for descendants. Unknown source is distinct from missing observation.
3. For two parents, require exactly one merge event. Forbid merge elsewhere. For each numeric event subtract removed from the current length before adding added. Reject underflow, overflow or a final length different from the stated length. Start with the first parent's length.
4. Report each reachable revision once across the graph, including edits on reconciled branches. Group added and removed separately by kind. Keep moves, restores and merge adjustments separate from ordinary activity. Use exact arithmetic for aggregate totals. These totals describe recorded operations across branches, never surviving text or proportions of authorship. Report baseline length, gaps, unknown input and head length separately. No recorded gaps does not prove uninterrupted observation.
5. Keep H1 totals separate from OMP 0.1 interval stats. Use null for both paired checkpoints' stats. Do not sum cumulative histories across exports.

## 4. Binding to OMP 0.1

1. Freeze an export and its history together. Save the canonical history as a draft artifact. Its file_hash is the direct SHA-256 of those canonical bytes. Submit a normal 0.1 draft checkpoint for this file. The witness receives only a commitment.
2. Submit the export checkpoint immediately next in the same project and chain. If another checkpoint intervenes, submit a fresh pair with new nonces. Never overwrite accepted records. Queue offline pairs until connected. Receipt times describe submission only.
3. Provide the separate history file and both openings with the package ending at that export. Verify the base package and actual export first under SPEC §5, including trusted signatures, commitments and linkage. Then require the penultimate opening to be draft, the final opening export, both stats null, matching project IDs and both file hashes as above. Require export_hash to equal the verified export digest. Check the history rules before reporting success.
4. Missing history or an undisclosed draft opening means history unavailable. Malformed or mismatched supplied history fails H1. Neither outcome upgrades or erases the independent base result. A local file check alone MUST NOT be presented as witnessed history.

## 5. Privacy and limits

Enable recording and disclosure separately by consent. Encrypt private history with the manuscript. H1 discloses its whole graph for the selected head or none of it. Show authors the disclosure before sharing. Stable IDs, lengths and source counts can link reports and reveal sensitive habits. Omit text, device IDs, account names, precise times, clipboard contents and key events. H1 deliberately makes no session-duration claims. Local implementations should limit file size and graph work and report resource limits as an incomplete check.

The optional [S1 profile](ACTIVITY.md) associates whole revisions with disclosed sessions in a separate file. H1 itself carries no timing data.

See [L1](LONGITUDINAL.md) for comparison of immutable records across cumulative H1 snapshots, including merge ancestry and gaps.
