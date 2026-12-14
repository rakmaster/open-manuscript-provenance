# Example publisher report · S1

Run `node examples/activity/check.mjs` from the repository root. The script checks the signed [fixture](evidence.json) with a [fictional witness key](test-key.pem), validates the [activity file](activity.json) and [history](../history/history.json), checks the [export](../history/export.txt) and prints computed activity. It assumes the fixed fixture format. It does not establish real issuer trust, handle arbitrary packages or verify timestamp tokens.

## Evidence

Export SHA-256 (base64url) `QxL_6xPVqzZ50TpUg9FQt-hDxRhvtL7HrwIzhJ4cq4E` matches. The three signatures from witness.example verify under the test key. The H1 and S1 files match their commitments. The witness reports receiving activity, history and export at 00:00:00, 00:00:01 and 00:00:02 UTC on 1 June 2026, respectively. No independent timestamps were supplied.

## Coverage

Sessions cover 2 of 2 eligible revisions with 0 unassigned. The history reports 0 gaps and 0 unknown-source additions. The baseline has 10 Unicode scalar values. Across H1, typing added 3, deletion removed 2 and reconciliation removed 2 relative to its first parent. The final length is 11.

## Client-reported editing

| UTC day | Sessions | Session editing minutes | Assigned revisions | Typed additions | Deletions |
|---|---:|---:|---:|---:|---:|
| 1 March 2026 | 1 | 1 | 1 | 3 | 0 |
| 2 March 2026 | 1 | 1 | 1 | 0 | 2 |
| March total | 2 | 2 | 2 | 3 | 2 |

Two dates were disclosed. The June receipts cannot establish the March editing dates. Editing minutes count occupied minutes within each session and may overlap. No conclusion about hours worked or human authorship follows.
