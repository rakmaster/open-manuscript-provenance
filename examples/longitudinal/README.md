# Three snapshots, two disclosed files

Run `node examples/longitudinal/check.mjs` with Node.js 22 or later. This offline exercise uses a fictional witness and a fixed public test key. Never use these pins for real submissions.

The [L1 index](index.json) selects three exports in [one signed chain](evidence.json). Each preceding draft commits to the corresponding numbered H1 file. The witness claims dates in January, February and March 2026.

| Export | H1 revisions | Reported head length | File check | Common lines with final |
|---|---:|---:|---|---|
| 2 | 2 | 6 | Bytes matched | 1 of 1 earlier and 3 final |
| 4 | 3 | 12 | Digest only | Not compared |
| 6 | 4 | 17 | Bytes matched | Submitted file |

The baseline is empty. Each transition adds one record. No gaps are recorded. The publisher can verify the middle history against receipt 3 and its export digest against receipt 4 without receiving the middle file. Guessable text can still be tested against the digest.

**Simulation only. L1 is Not demonstrated.** All signatures and openings check out, but there are no T1 tokens. The witness dates alone cannot establish independent observations.

The script separately exercises timing logic with hypothetical accepted issuance windows in seconds from a common origin. For [1,3], [5,7], [9,11] the minimum first-to-last issuance separation is 6 seconds. If the middle window is [3,5], the first two touch and the progression fails. An offline batch can have overlapping windows even after months of work. Conversely, a prepared batch can be submitted over months. Neither outcome describes writing time.

The script checks fixed data and isolated rules. It performs no TSA validation or production trust assessment. See the [T1 exercises](../trust/) for timestamp processing.
