# omp-verify

Experimental Rust library and offline CLI for [OMP 0.1](../SPEC.md), [H1](../HISTORY.md) and [S1](../ACTIVITY.md). Apache-2.0. No service, account or Node.js runtime is needed. The verifier reads local inputs only. Building with Cargo may require downloading dependencies once.

See [L1 longitudinal verification](L1.md) for multi-snapshot checks, independent observations and combined P1 intake.

## Run the examples

From this directory with a current stable Rust toolchain (tested with Cargo 1.99.1):

```sh
cargo build --locked --release
target/release/omp-verify ../examples/evidence.json ../examples/export.txt --pins example-keys.json
target/release/omp-verify ../examples/activity/evidence.json ../examples/history/export.txt \
  --pins example-keys.json --history ../examples/history/history.json --activity ../examples/activity/activity.json
```

The first package discloses one opening for two receipts. The second has three signed receipts and a history with four revisions. Expect baseline 10, final length 11, three typed additions, two deletions and a separate merge removal of two. The second command binds the activity file to the first signed opening and the exact history to the second. Expect two sessions on two dates with two assigned revisions. The merge adjustment appears only in the H1 totals.

## Reading activity results

Use `--activity` with `--history`. Omitting the activity file preserves H1-only verification and returns null for activity. A valid file with no sessions returns a null total. Neither proves zero work. If eligible is zero, coverage is inapplicable. Otherwise compare assigned and unassigned against eligible. Check H1 separately for gaps, baseline and unknown additions.

Daily, monthly and overall minutes sum client-reported session editing minutes. Overlap is possible. The clockWarnings array lists disclosed dates later than the activity receipt's UTC date. These checks cannot confirm the capture process, inactivity thresholds, actual hours worked or authorship. Reports include sensitive dates. Share only with consent.

Exit zero prints a JSON summary of the requested checks. Nonzero indicates invalid, unsupported or unreadable input. Diagnostics go to stderr. An omitted history produces null. A required history failure stops the command. Clock regressions list receipt sequences where the witness clock moved backwards. No elapsed time is inferred. The CLI limits each metadata input to 32 MiB and streams the export. Library callers must set their own input limits.

## Key pins and scope

[example-keys.json](example-keys.json) contains only fictional public test keys. Do not trust these keys for real submissions. For another witness independently provision a JSON object with one canonical HTTPS issuer origin and a keys array. Each entry has a unique kid and a key containing the raw 32-byte Ed25519 public key encoded as unpadded base64url. Never use pins from an author as a source of trust. Multiple pins permit different receipt keys but carry no validity or revocation information.

The library entry point is `omp_verify::verify(package_bytes, export_reader, pin_bytes, optional_history_bytes)`. For S1 use `omp_verify::verify_with_activity(package_bytes, export_reader, pin_bytes, Some(history_bytes), Some(activity_bytes))`. It checks the signed sequence, scope, previous links, disclosed openings, exact export and optionally H1 graph and S1 session data. Canonicalization is limited to the fixed OMP schemas with ASCII keys and safe unsigned integers. It is not a general JSON canonicalizer.

Basic pins mode rejects nonempty timestamp arrays. Never strip tokens to obtain a passing result. Use the [offline T1 guide](T1.md) for publisher policy, witness rotation, timestamp requests, response validation and certificate revocation checks. Token verification requires the local OpenSSL CLI. Use [P1 reports](P1.md) for evidence levels and publisher requirements. Verification grants no evidence level or authorship determination. This implementation has not undergone independent security review.

## Development

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Tests reuse the repository fixtures. The built executable can be moved independently of the source tree. Provide input paths and a separately obtained pin file at runtime.
