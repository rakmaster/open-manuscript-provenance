# Independent timestamps and witness trust · OMP T1

Discussion draft for [OMP 0.1](SPEC.md). T1 defines a publisher's verification policy and per-receipt decisions. It changes no package bytes. MUST and MUST NOT are requirements. T1 is optional. A publisher may require it for particular claims.

**Example.** A witness signs a receipt dated March 1. An independent authority timestamps it June 1 at 12:00:00 UTC with ±1 second accuracy. The publisher can report that the signed receipt existed by June 1 at 12:00:01 UTC. This does not confirm March 1, when the writing happened, who wrote it or whether the witness operated honestly. A witness compromised in April cannot be cleared by that June token.

## 1. Publisher trust policy

An independent verifier MUST select policy outside the submitted evidence. A pinned local configuration is sufficient. Before checking packages, record the following inputs. They are conceptual fields, not a new wire format.

| Input | Required meaning |
|---|---|
| Policy | Stable identifier, revision, source, issued time, expiry, trusted evaluation time and maximum status age |
| Witness | Exact configured issuer origin, operator and unique kid mapped to one raw 32-byte Ed25519 public key |
| Key lifecycle | Inclusive activation, exclusive end or open end, status and any effective compromise cutoff |
| Timestamp authority (TSA) | Independently provisioned X.509 trust anchors, permitted signer identities, operators, policy OIDs, algorithms, accepted accuracy and revocation sources |
| Acceptance | Which receipts require direct independent bounds, any deadline and whether ordinary retirement requires pre-retirement evidence |

Identify witness keys in reports by SHA-256 of the raw public key, encoded as in SPEC §9. A kid is a lookup hint scoped to its issuer. An unknown issuer or key is unresolved. An explicitly distrusted key is rejected. Neither a matching name, TLS connection, included certificate nor a successful mathematical signature establishes trust. No Wordmill or Manuscript Witness key is privileged.

Publishers MUST assess operational independence, including common control and access to signing keys. A different domain, certificate or corporate label alone is insufficient. A known shared operator is non-independent. Unknown control is unresolved. A TSA cannot bootstrap witness identity and a witness cannot nominate its own trusted TSA.

## 2. Key distribution and incidents

1. Bootstrap through a publisher-approved channel, for example a manually verified fingerprint. Record the source. For automated distribution pin an update verification key separately from receipt signing keys. Authenticate the entire policy, including revision, expiry, scope and removals. Persist the highest accepted revision for each policy. Reject rollback, conflicting contents at one revision and expired updates. Recover a compromised update key through a separate authenticated channel.
2. Rotate by publishing a new kid and key before use. Never reassign a kid. Retain historical keys and status records for old receipts. Distinct signing intervals may overlap. Validate each receipt separately, including a chain spanning rotation. Apply status to all aliases of the same compromised key.
3. Use trusted UTC time for policy freshness. Reject future-dated policy data. Without a trustworthy clock, current status or required historical evidence, report unresolved. Offline verification MUST show policy revision, status as-of time and expiry. A cached signature can still be checked after policy expiry.
4. Keep signing keys separate from account access and storage credentials. On suspected compromise stop signing, preserve records, publish an authenticated incident notice and rotate. Use the earliest plausible compromise instant, never just the announcement date. If unknown, reject the affected key for all receipts. Notify relying parties to re-evaluate cached results. Never silently replace historical signatures.

## 3. Obtaining a timestamp

Use [RFC 3161](https://www.rfc-editor.org/rfc/rfc3161) as updated by [RFC 5816](https://www.rfc-editor.org/rfc/rfc5816). For each selected receipt:

1. Canonicalize the entire signed object containing body and sig under SPEC §3. The message imprint is **SHA-256 of those bytes directly**, without a tag, separator or newline. It differs from the chain link, unsigned body digest, manuscript digest and encoded signature.
2. Send a version 1 TimeStampReq with that imprint, requested policy OID, a fresh positive nonce with at least 128 random bits and certReq true. Include no text, activity data, IDs or openings. The TSA can observe network metadata and correlate repeated imprints.
3. Require granted or grantedWithMods and a token. Reject unapproved modifications. Compare the returned nonce, policy, algorithm and imprint with the request, then perform §4 checks. Quarantine rejected responses. An outage leaves a pending request. Retry with a new nonce against the identical receipt. A later token provides a later observation. Never backdate.
4. Store one successful token per sequence in timestamps as specified in SPEC §3. Encode the DER CMS ContentInfo (TimeStampToken), **not** the response wrapper. Preserve request, response and validation evidence separately for audit. Package-only verifiers cannot reconstruct the original request nonce. They MUST NOT claim to have checked request freshness.

## 4. Verifying a token

Use a maintained CMS and PKIX implementation. Apply size and work limits. Reject duplicate sequence entries and unknown references under SPEC §5. Never follow package or certificate URLs automatically. Use configured evidence sources. Check each supplied token even if independently timed evidence is optional.

- Require strict DER with no trailing bytes, signed TSTInfo version 1, one TSA signer, valid CMS signature and signed attributes, correct content type and digest, and matching ESS signing-certificate identifier per RFC 3161/5816. Reject unsupported critical extensions. Require SHA-256 imprint and exact match to §3. Check policy OID and algorithm allowlists. A legacy certificate identifier does not authorize a weak signature algorithm.
- Validate the TSA signer path under [RFC 5280](https://www.rfc-editor.org/rfc/rfc5280) to a configured TSA anchor. Require a critical extended key usage solely for timeStamping. Check signer identity, constraints, validity and authenticated revocation evidence for the historical time and current incident information. Embedded certificates are untrusted path candidates. Missing or stale required status evidence yields unresolved. A known TSA signing-key compromise invalidates reliance on its tokens under T1, even if backdated before the incident. Routine expiry alone does not erase verifiable historical evidence.
- Parse genTime as UTC retaining fractional seconds. Let A be the signed accuracy (seconds plus milliseconds plus microseconds), or the publisher-approved documented maximum for the exact policy when omitted. Never assume zero. Unknown accuracy yields no T1 bound. Reject accuracy outside policy. Compute L = genTime − A and U = genTime + A without rounding inward. Require certificate authorization over the full uncertainty interval. If the interval crosses an unresolved validity boundary, withhold the bound. A lower edge in the future relative to trusted evaluation time is inconsistent.
- Only a valid, trusted, independent token yields a direct upper bound U. A receipt's existence is established **by U**, with no lower bound on creation. L is an issuance limit for the token only. If received exceeds U, flag the witness clock contradiction and withhold the combined result. Never order overlapping intervals by serial number or infer how early the witness received the data.

## 5. Witness decision for each receipt

Verify the signature and chain under SPEC §§3–5 independently of timestamp status. Resolve the exact key under §1. The following decisions assume a valid signature, current policy and no unresolved incident.

| Key state | Rule |
|---|---|
| Active | Require received within the configured signing interval and no later than trusted evaluation time. This is a consistency check on a witness assertion. |
| Retired normally | Require received within the historical interval. Label reliance on the witness clock explicitly. If policy requires independent retirement evidence, also require U strictly before the exclusive end. |
| Compromised with known cutoff C | Require received in the authorized interval and before C. Accept historical reliance only if a direct independent U is strictly before C and before any earlier signing end. Otherwise withhold trust. |
| Compromise onset unknown or key explicitly denied | Reject reliance regardless of claimed receipt time. |
| Missing key, unresolved status or expired policy | Unresolved. Do not convert missing data into a bad signature or a trusted result. |

A timestamp cannot prove that signing occurred after activation. Historical acceptance assumes controlled key generation and custody before activation. Where that assumption is unacceptable, decline reliance. Reject an interval violation or contradictory clock. A bound at or after a cutoff does not prove forgery. It fails to clear the cutoff.

## 6. Reporting and preservation

For each sequence report issuer, kid, fingerprint, signature and link results, witness decision and reason, received, token status, TSA operator and policy, genTime, accuracy source, U if usable, and any deadline result. Include the policy revision and evaluation time. Distinguish missing, invalid, rejected by policy, unresolved, non-independent and independently bounded. Preserve simultaneous failures. If a deadline is inclusive, only U ≤ deadline establishes it. A later U leaves the deadline unproven.

Require every witness decision and all base checks for a trusted chain. Report the publisher's timestamp requirement separately. A missing optional token leaves the base result intact. Never promote an invalid token into a bound. A timestamp on the last receipt commits indirectly to its linked prefix but supplies no earlier dates or additional directly timestamped receipts. For [S1](ACTIVITY.md) list coverage of activity, history and export separately. Session dates remain client assertions.

Archive canonical receipts, DER tokens, signer chains, signed status evidence, policy snapshots and verification results. Reassess before algorithms or credentials age out. OMP 0.1 has no interoperable renewal envelope. Preserve originals and disclose archival limitations. Replacing a token with a later one cannot recreate an earlier date. Independent timestamps alone do not expose conflicting witness histories.

See the [local conformance exercises](examples/trust/) for token transport and decision boundaries.

[L1](LONGITUDINAL.md) uses both edges of T1 uncertainty intervals to compare token issuance times across snapshots. Only the upper edge bounds receipt existence.
