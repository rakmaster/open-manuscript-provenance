# Simulated publisher report · P1

**E1 · Witnessed export (test key only)**
**Production intake blocked. Editorial criteria not demonstrated.** The submitted bytes match. No independent timestamp accompanies the export. The publisher requires E2, valid H1 and a direct bound on the final export by 1 July 2026 00:00:00 UTC inclusive. The history requirement is met. The evidence cannot establish the deadline. This says nothing about human authorship or whether the writing occurred before July.

## Evaluation record

This is a fixed training scenario. The fictional verifier OMP Example 1 uses OMP 0.1, H1, S1, T1 and P1. Evaluation time is 2 July 2026 00:00:00 UTC. Simulated trust policy Lab revision 1 pins the active example key for June and July, with status assumed current at evaluation and expiring 1 August 2026 00:00:00 UTC. Editorial policy Example Press revision 1 applies the criteria above. No real publisher or authority is involved.

| Subject | Value |
|---|---|
| Project | UdhSOZZbrfrbYdmvto-L2w |
| Expected and computed export SHA-256 | QxL_6xPVqzZ50TpUg9FQt-hDxRhvtL7HrwIzhJ4cq4E |
| Canonical package SHA-256 | tEHuZv8XktOsuMIn8LSqRPPw-84KjQssedgcj_1EnC4 |
| Issuer and kid | https://witness.example · s1-test |
| Raw Ed25519 key SHA-256 | 4PsYiOou96YNXc_arz8K-g_Y_OAJ7zGoj_Ooj7cISb4 |

All three openings are disclosed. Each signature and link passes under the example key. Each witness decision relies on the simulated active key pin. The first receipt has the required null predecessor. The report ends at sequence 3.

| Receipt | Witness time on 1 June 2026 UTC | Binding | Independent timestamp |
|---|---|---|---|
| 1 · S1 activity | 00:00:00 | Pass | Missing |
| 2 · H1 history | 00:00:01 | Pass | Missing |
| 3 · Export | 00:00:02 | Pass | Missing |

Direct coverage is 0 of 3. There is no TSA, generation time, accuracy or usable upper bound for any receipt. An archived valid token for receipt 3 could establish the deadline. Requesting a new token after the deadline cannot establish it retroactively.

## Client disclosures

H1 covers four revisions including the baseline. S1 assigns both eligible revisions. The [attached H1 and S1 results](../activity/README.md) give the lengths, operation counts, gap disclosures and daily and monthly rows. The witness did not authenticate the March editing dates.

## Reproduction

Run `node examples/publisher/check.mjs` from the repository root. It runs the fixed [S1 checks](../activity/check.mjs), hashes the package and key, and applies the simulated trust assumption. Additional synthetic cases use integer microseconds relative to the example deadline minus 100 microseconds. These exercise all levels, incomplete disclosures and policy boundaries.

The [decision example](decision.mjs) consumes prevalidated states. Only a usable independent T1 bound may be mapped to a passing time check. Keep the original T1 reasons in the full report. This example does not parse arbitrary submissions, provision trust or issue credentials.
