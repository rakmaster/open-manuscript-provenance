# H1 local fixture

Run `node examples/history/check.mjs` from the project root. The check uses only Node.js built-ins. See the [history profile](../../HISTORY.md).

| Revision | Parents by row | Change | Result |
|---|---|---|---|
| 1 | None | Existing baseline | 10 |
| 2 | 1 | Typed 3 offline | 13 |
| 3 | 1 | Deleted 2 on another device | 8 |
| 4 | 2 and 3 | Merge removes 2 relative to row 2 | 11 |

[history.json](history.json) is canonical JSON without a final newline. [export.txt](export.txt) includes its final LF. [openings.json](openings.json) contains the two **unsigned** example openings. Their digests are fixed test expectations. Anyone can replace both openings and recompute these digests. Real verification requires the signed receipt checks in SPEC §5 before accepting the pair. The separate [base example](../) exercises signatures on different data.

The script checks one graph at a time. It cannot check ID reuse across reports, the source of activity, or whether a client omitted an event. It is a fixture test, not a verifier for untrusted submissions.
