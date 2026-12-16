# Open Manuscript Provenance
## Discussion draft 0.1 · 14 December 2026

This proposal defines a portable record of a specific file and its recorded history. Any writing tool, witness or verifier may implement it. Anyone can verify a package with a compatible verifier. No particular application or service account is required. The draft is unreviewed and unsuitable for certification until independently reviewed and tested.

### 1. What a publisher can conclude

A valid package ties the exact bytes of a submitted file to a series of commitments accepted by a named witness. The witness attests to receipt, order and its own observations. A separate timestamp authority can establish that a particular signed receipt existed by a particular time. The verifier independently computes the result.

A writer controls the client. They can simulate activity, backfill local records, start a new history, or omit work before submitting a checkpoint. Even a valid package cannot establish human composition, absence of AI, legal ownership, identity, or continuity of the prose across undisclosed drafts. A long project history alone says nothing about when the final text first appeared.

### 2. Roles and trust

- The **client** keeps plaintext and encryption keys local. Participation is opt-in. Local writing never requires an account or a network connection.
- The **witness** authenticates the submitting account, assigns a random project identifier, maintains an append-only sequence and signs receipts. Writers have no direct write access to this ledger. Corrections are new entries.
- An optional **timestamp authority** independently timestamps the digest of each signed receipt. It receives no manuscript or writing statistics.
- The **verifier** uses issuer keys and authority trust anchors obtained independently of the author. A key supplied inside a package alone confers no trust. A publisher may run its own verifier.
- The **publisher** decides which witnesses and authorities to accept. Reports must identify the operator of each witness.

### 3. Proposed wire format

MUST indicates a requirement for this draft. All structured objects use UTF-8 JSON canonicalized with [RFC 8785](https://www.rfc-editor.org/rfc/rfc8785). Reject duplicate keys, unknown fields, invalid encodings and unsupported versions. Numbers are nonnegative safe integers. Binary values use unpadded base64url. Times use UTC YYYY-MM-DDTHH:MM:SSZ. All hashes are SHA-256.

Define H(tag, object) as the hash of ASCII tag, a single zero byte and the canonical object bytes, in that order. Output is encoded as above. Tags include the version to prevent reuse across contexts.

A package contains exactly four fields.

| Field | Value |
|---|---|
| version | String "0.1" |
| receipts | Nonempty array of signed receipts, in sequence order |
| openings | Array of disclosed checkpoint objects, indexed by their seq field |
| timestamps | Array of objects containing seq and token, the DER RFC 3161 timestamp token encoded as above |

Each checkpoint object contains exactly these fields.

| Field | Value |
|---|---|
| project | Witness-assigned random 16 bytes |
| seq | Integer starting at 1 |
| nonce | Fresh cryptographically random 32 bytes, private until disclosure |
| kind | "draft" or "export" |
| file_hash | SHA-256 of the exact file bytes before cloud encryption |
| stats | null or an object containing typed, pasted, imported and deleted counts |

Counts are client-reported Unicode scalar values since the preceding accepted checkpoint. Count insertion and deletion separately on replacement. Use null when classification is incomplete. Do not infer keyboard input from an unknown source. Counts do not measure the fraction of final text written by hand. Do not collect key codes, raw clipboard data or individual keystroke timings.

The client submits H("omp/0.1/checkpoint", checkpoint), the project, expected sequence and previous receipt hash. Only the commitment and routing information leave the client during witnessing. Back up openings with the encrypted manuscript so they survive device loss.

A signed receipt contains body and sig. The body contains exactly version ("0.1"), issuer (HTTPS origin), kid (issuer key identifier), project, seq, previous, commitment and received (witness UTC time). Previous is null for receipt 1 and H("omp/0.1/receipt", preceding signed receipt) thereafter. Sig is an [Ed25519](https://www.rfc-editor.org/rfc/rfc8032) signature over ASCII "omp/0.1/body", a zero byte and canonical body bytes.

### 4. Witness behavior

Atomically compare the expected head, allocate the next sequence and persist the signed receipt before acknowledging it. Return the original receipt on identical retry. Reject stale or conflicting requests. Preserve both local drafts while resolving concurrent edits. The receipt chain orders submissions and does not establish editorial ancestry.

The witness MUST set received itself. Offline work is witnessed on reconnection. A batch uploaded today cannot earn earlier witnessed dates. Never silently replace accepted records. An append-only database protects against ordinary account edits. A dishonest operator could still sign competing histories. Detecting operator equivocation requires independent publication or cross-checking of heads beyond this draft.

For independent timestamps use [RFC 3161](https://www.rfc-editor.org/rfc/rfc3161) with SHA-256 over canonical signed receipt bytes. Validate the returned imprint, policy, signature, timestamping certificate chain, validity and revocation evidence under publisher policy. Report the authority time separately. A token on the last receipt alone cannot establish earlier dates for preceding receipts.

### 5. Export and verification

The author selects an export, approves disclosures and obtains a receipt for the exact exported bytes. Distribute the manuscript separately from the package. Embedding a receipt in the already-hashed file changes its bytes. A rendered report is a convenience copy.

The verifier MUST independently perform these checks.

1. Parse strictly. Reject duplicate or out-of-range openings or tokens. Require a single project and issuer, consecutive receipts from 1, valid links and trusted signatures for every receipt. Resolve historical keys by issuer and kid under local policy. Report unresolved trust separately from a bad signature.
2. Recompute each disclosed commitment using its nonce. Check project and sequence against its receipt. Require an export opening for the last receipt. Compare its file_hash with the locally calculated digest of the supplied manuscript. Even a metadata-only edit requires a new export receipt.
3. Validate supplied timestamps individually. Distinguish missing, invalid and untrusted tokens. Never label a witness clock as independent time.
4. Derive receipt count, observed dates and disclosure coverage directly from the evidence. Show statistics only as client-reported, with the covered sequences. Never treat missing data as zero. Earlier draft openings without corresponding files prove a commitment to a digest only.
5. Scope results to the presented export and sequence. The author can present an older valid prefix. Never claim this is the latest revision or the entire writing process. A current-head check requires separate author-authorized contact with the witness.
6. Display each result separately. Never accept a verdict, badge, graph or summary supplied by the author. A link or QR code alone cannot verify the file in a publisher's possession.

### 6. Example publisher result

> **Submitted file matches export 628.**
> The witness operated by Example Press signed 628 linked receipts through this export.
> Independent time evidence covers 18 receipts, including the export.
> The author disclosed activity counts for 104 of 628 checkpoints.
> Earlier manuscript contents were not compared. Human authorship was not assessed.

Illustrative data only. A browser verifier should hash files locally and avoid uploading manuscripts. An offline verifier should disclose the date of its trust information.

### 7. Minimum acceptance tests

| Case | Required outcome |
|---|---|
| PDF summary changed, valid package intact | Ignore PDF claims and recompute results |
| One byte changed in manuscript | File mismatch |
| Middle receipt omitted or reordered | Broken chain |
| Counts edited after witnessing | Opening mismatch |
| Author supplies self-signed issuer key | Untrusted issuer |
| Valid history ending at older export | Valid for that export only |
| Three months of offline activity submitted today | Witness evidence starts today |
| Only final receipt independently timestamped | One independent time bound |
| Fabricated counts committed before witnessing | Valid commitment, counts remain unverified |
| Fresh manuscript substituted after years of unrelated drafts | File can match, continuity remains unproven |

### 8. Decisions before release

Publish test vectors and an independent verifier. Review the T1 trust model and define long-term timestamp renewal, retention and deletion policies. Review metadata exposure, including project linkability and activity times. Specify optional evidence for comparing earlier drafts with the final text. Review [patent commitments](PATENT-POLICY.md) for existing contributions and obtain independent cryptographic and publisher review before freezing version 1.0.

### 9. Encoding and interoperability notes

For draft 0.1 the following rules resolve ambiguities in the preceding sections.

- Version is the string "0.1" in both package and receipt body. All field names and enumerated values are case-sensitive. Binary fields are strings. Decode strictly and require re-encoding to produce the identical unpadded base64url string. Digests are 32 bytes and signatures are 64 bytes.
- The signature input is the UTF-8 byte sequence for omp/0.1/body followed by one byte 0x00 and the canonical body bytes. There is no prehash or trailing newline. The previous field hashes the entire signed receipt object, including sig. Timestamps and openings are outside this object.
- Sequence numbers start at 1 and increase by exactly one. The issuer is an HTTPS origin without a trailing slash, path, credentials, query or fragment. Compare it exactly against local configuration. The kid is a nonempty string scoped to that issuer. Never use an untrusted issuer URL for automatic key retrieval.
- File hashing includes all bytes, including any final newline or byte order mark. No Unicode normalization, line ending conversion or format conversion is applied. A DOCX and PDF of the same text require separate export receipts.
- A verifier MUST report a missing or unknown trust anchor as unresolved. A failed signature, chain, opening or file comparison MUST prevent a successful package result. Invalid time evidence MUST be flagged separately and cannot support a time claim. An empty timestamps array supplies no independent time evidence.
- Receipt ordering comes from seq. A clock regression MUST be flagged and elapsed time claims across the regression suppressed. A receipt time records witness acceptance, never an inferred writing date.

The [two-receipt example](examples/) fixes the byte conventions for a draft followed by an export. It contains no independent timestamp. A conforming implementation must also handle the validation rules outside that example.

### 10. Optional writing history

[H1](HISTORY.md) defines a draft artifact containing a revision graph and the digest of the following export. This profile uses two ordinary 0.1 checkpoints. A base verifier makes no claim about the artifact's meaning. History verification requires the additional H1 checks.

### 11. Optional activity reporting

[S1](ACTIVITY.md) adds one ordinary draft checkpoint immediately before the H1 pair. It binds an optional session summary to the exact H1 file. Receipt dates and client-reported editing days have different evidentiary value.

### 12. Independent timing and trust

[T1](TRUST.md) specifies issuer key selection, rotation, incident handling, timestamp verification and reporting under a publisher-selected policy. An independent time bound applies to the signed receipt. It cannot certify the witness clock or client activity dates.

### 13. Publisher reports and evidence certification

[P1](REPORT.md) assigns a level to a specific submission under a named trust policy. It keeps independent timing, client disclosures and publisher requirements separate. It adds no package fields.

### 14. Longitudinal provenance

[L1](LONGITUDINAL.md) selects multiple H1 pairs from one chain using a separate disclosure index. It checks continuity and separation of independent timestamp observations without changing the package format or P1 levels.

### 15. Application identification and verification

[A1](APPLICATION.md) optionally identifies the submitting application at individual checkpoints. It distinguishes client declarations from submissions signed by trusted application keys. Earlier editing tools remain unknown without separate evidence.
