# omp-verify

Experimental Rust library and offline CLI for [OMP 0.1](../SPEC.md) and [H1](../HISTORY.md). Apache-2.0. No service, account or Node.js runtime is needed. The verifier reads local inputs only. Building with Cargo may require downloading dependencies once.

## Run the examples

From this directory with a current stable Rust toolchain (tested with Cargo 1.99.1):

```sh
cargo build --locked --release
target/release/omp-verify ../examples/evidence.json ../examples/export.txt --pins example-keys.json
target/release/omp-verify ../examples/activity/evidence.json ../examples/history/export.txt \
  --pins example-keys.json --history ../examples/history/history.json
```

The first package discloses one opening for two receipts. The second has three signed receipts and a history with four revisions. Expect baseline 10, final length 11, three typed additions, two deletions and a separate merge removal of two. The activity commitment is checked as an opening only. The session file is not read.

Exit zero prints a JSON summary of the requested checks. Nonzero indicates invalid, unsupported or unreadable input. Diagnostics go to stderr. An omitted history produces null. A required history failure stops the command. Clock regressions list receipt sequences where the witness clock moved backwards. No elapsed time is inferred. The CLI limits each metadata input to 32 MiB and streams the export. Library callers must set their own input limits.

## Key pins and scope

[example-keys.json](example-keys.json) contains only fictional public test keys. Do not trust these keys for real submissions. For another witness independently provision a JSON object with one canonical HTTPS issuer origin and a keys array. Each entry has a unique kid and a key containing the raw 32-byte Ed25519 public key encoded as unpadded base64url. Never use pins from an author as a source of trust. Multiple pins permit different receipt keys but carry no validity or revocation information.

The library entry point is `omp_verify::verify(package_bytes, export_reader, pin_bytes, optional_history_bytes)`. It checks the signed sequence, scope, previous links, disclosed openings, exact export and optionally H1 graph and counts. Canonicalization is limited to the fixed OMP schemas with ASCII keys and safe unsigned integers. It is not a general JSON canonicalizer.

This first milestone does not implement S1 session validation, historical key status, certificate validation, T1 or P1. Nonempty timestamp arrays stop verification as unsupported. Never strip tokens to obtain a passing result. Success establishes consistency against the supplied keys only. It grants no evidence level or authorship determination. This implementation has not undergone independent security review.

## Development

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Tests reuse the repository fixtures. The built executable can be moved independently of the source tree. Provide input paths and a separately obtained pin file at runtime.
