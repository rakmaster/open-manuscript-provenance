# Application identification and verification · OMP A1

Optional discussion draft for [OMP 0.1](SPEC.md). MUST and MUST NOT are requirements. A1 answers one question per receipt. **Which application can be associated with this submission?**

An author starts in Google Docs, revises in Word and imports the manuscript into Wordmill. If only the final Wordmill submission has verified application evidence, report that observation alone. Earlier editors remain unknown. An [H1](HISTORY.md) import may document preexisting text without identifying its source. This example implies no product support.

## 1. Scope and consent

A client MUST support omission without changing core validity. Obtain opt-in before sending identity to a witness. Permit selective disclosure per receipt. Explain that the witness sees the identifier even if the publisher never does. Omission, removal and lack of support may look identical. Never infer intent.

Identify the submitting application at the witness boundary. A relay identifies itself unless it forwards an originating application's proof intact. Never infer an editor from file metadata, login, user agent, matching content, adjacent receipts or an import. Never fill gaps, infer transfers, join projects or extend a submission claim to the whole manuscript. Even consecutive identical observations leave intervening activity unknown.

## 2. Detached evidence file

Use canonical UTF-8 JSON and the strict encoding, hashing and rejection rules of SPEC §§3 and 9. No core fields or receipt positions change. The file contains exactly version (literal `omp-application/1`) and records (nonempty array sorted by strictly increasing body.seq). Sparse selections are allowed. Each record contains exactly body and sig. Each body contains exactly the following fields.

| Field | Value |
|---|---|
| seq | Positive safe integer selecting a receipt in the presented chain |
| receipt | H("omp/0.1/receipt", selected signed receipt) |
| claim | Submission claim below |
| proof | null for a declaration or the application proof below |

The claim contains exactly issuer, project, seq, previous and commitment matching the receipt body, plus app and release. App is a case-sensitive ASCII product identifier fully matching `[a-z0-9]+([.-][a-z0-9]+)+` with at most 128 characters, for example `org.example.editor`. This syntax implies no domain ownership. Release defaults to null. With separate consent it may be a public release label fully matching `[A-Za-z0-9._-]{1,64}`. Never include account, device, installation or document identifiers in these labels or key IDs. Use product-wide signing identities.

A proof contains exactly kid (application key ID using the non-null release syntax) and sig. Both signatures below use Ed25519 over the ASCII tag, one zero byte and canonical JSON bytes of the specified object, without prehash or trailing newline. Encode each 64-byte signature as unpadded base64url.

| Signature | Tag | Signed object |
|---|---|---|
| proof.sig | `omp-application/1/submission` | Object containing exactly claim and kid with their values above |
| record.sig | `omp-application/1/record` | Record body including proof, signed with the same witness key as the selected receipt |

## 3. Capture

1. Negotiate A1 separately from the core request. Send claim and proof together with the submission. An unsupported witness cannot supply A1. Never silently downgrade a requested proof to a declaration.
2. A signer MUST restrict signing to authorized submissions by that application. Shared secrets bundled in clients, account login alone and services signing arbitrary caller input are insufficient. A proof authenticates a signing credential under policy. It does not attest a running binary or identify who composed text.
3. The witness MUST authenticate and authorize as usual, check structure and compare all five copied fields with the submission it accepts. Reject mismatches. Sign the detached record over the resulting receipt digest and submitted assertion. Commit both atomically before acknowledgement. The witness attests to receipt of the assertion. The verifier independently checks its truth under policy.
4. On identical authorized retry return the original evidence. Reject adding, removing or changing evidence on retry while preserving access to the original receipt. Never backfill an application onto an accepted receipt. Selective disclosure happens after capture.

Contemporaneous capture relies on the witness. A dishonest witness could add a detached record later. A [T1](TRUST.md) timestamp on the receipt does not independently timestamp the detached evidence or date the application signature.

## 4. Verification

Verify core evidence independently. Reject a noncanonical file, duplicate or out-of-range sequences, unknown fields or malformed values as an invalid disclosure. Otherwise evaluate records individually. Require an accepted witness and valid chain through the selected receipt. Recompute its digest, match both sequence numbers and every copied field, verify the outer signature with the receipt key and check any application proof. Never accept a detached record based on an app signature alone.

Select application trust independently of submitter and witness. Record policy ID, revision, source, expiry and evaluation time. Map each unique (app, kid) to one raw 32-byte Ed25519 public key, operator, permitted signing path and current status. Do not reuse a key across products. Reject ambiguous policy configurations before evaluation. Require independent assurance of signing controls under §3. Never fetch keys from submitted identifiers or trust a key solely because a package includes it.

Rotate with a fresh kid and retain historical keys. Check signatures when keys are available. Require active authorization at evaluation time. Retired keys remain unresolved unless explicitly denied. A1 alone cannot establish pre-compromise signing time.

| Result | Conditions |
|---|---|
| Verified application submission | Accepted witness binding and valid proof under an active authorized application key |
| Declared application | Accepted witness binding and null proof. Attribute the name to the client |
| No application evidence disclosed | Absent file or omitted receipt in a structurally valid file |
| Invalid | Structural failure, mismatch, failed signature or definitively invalid underlying chain |
| Rejected | Explicit distrust, revoked key or prohibited signing path |
| Unresolved | Missing key, expired or unavailable trust data, unsupported check or insufficient assurance |

Preserve simultaneous failures. Invalid takes precedence over Rejected, then Unresolved. A failed proof MUST NOT fall back to a declaration. Release is always client-reported. Report issuer, project, policy, receipt numbers, results, signer where established, missing ranges and SHA-256 of the canonical A1 file separately from the package digest. Distinguish supplied labels from trusted display names.

Example report: “Example Editor submitted checkpoint 8 under a verified signing key. No application evidence was disclosed for checkpoints 1–7. Earlier editing tools are unknown.”

## 5. Publisher policy

A1 never changes [P1](REPORT.md) levels. A publisher may require verified submission for the export, specific receipt numbers or every presented receipt. Freeze targets and any allowed product IDs before review. Resolve export under P1 §3. Each target requires a verified result and any configured product match. Missing, declared, invalid, rejected or disallowed evidence is **Not demonstrated**. Unresolved checks, including unsupported required A1 verification, are **Undetermined**. Apply P1 prerequisite and aggregation rules. Even complete receipt coverage cannot establish an uninterrupted editing history.

Optional absence and valid declarations do not block production intake. Supplied invalid, rejected or unresolved evidence blocks automated intake while preserving independently supported levels and editorial results. Test keys force simulation.

## 6. Minimum acceptance tests

| Case | Required outcome |
|---|---|
| Legacy package without A1 | Unchanged base result. Required export identity not demonstrated |
| Only export verified, earlier tool named in file metadata | Export submitter verified, earlier editors unknown |
| Different trusted applications at receipts 1 and 3, receipt 2 omitted | Two observations, no inferred transfer. All-receipts requirement not demonstrated |
| Same application at 1 and 3 | Receipt 2 still unknown |
| Change release and sign only the outer record again | Invalid application signature |
| Strip proof without replacing witness signature | Invalid outer signature |
| Transplant record to another receipt with identical commitment | Invalid receipt binding |
| Unknown key versus revoked key | Unresolved versus Rejected |
| Append identity on retry | Reject change and preserve original receipt |
| Independently timed receipt | No independent time claim for detached evidence |
