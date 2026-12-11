# Independent review — round 1

Invocation `ebc-review-01`, `factory-reviewer`, read-only. Reviewed HEAD `0ece4cb` with the uncommitted documentation diff; final-tree validator run 787 Markdown/2557 links/0 issues. The reviewer inspected the full diff, the archived I11/I12 records, I10 proof/product, source spot checks and host/plugin history. It did not rerun Rust checks because no Rust source changed.

Verdict: **changes requested** (five blocking findings, four non-blocking notes).

## Blocking findings and dispositions

| ID | Finding | Disposition |
| --- | --- | --- |
| B1 | I5/I7/I8 sections still asserted Linux-only coverage despite later I9/I12 macOS/Windows evidence. | Corrected in PRODUCT and PRODUCTION with historical boundaries and later-certification references. |
| B2 | I9 still said the three readiness rows remained open and the version stayed 0.1.0. | Reworded to "at I9 closure" and recorded that I10 closed the rows and advanced the candidate to 1.0.0. |
| B3 | I12 roadmap paragraph cited round-6 `i12-verify-06`/`i12-review-06` on `94c2b965`. | Replaced with the accepted `i12-verify-07`/`i12-review-07` on `7826e4d4`; round 6 recorded as preceding. |
| B4 | I12 product limit said Windows crash/read rows remained CI-gated. | Corrected to Unix-gated crash/read matrices and the platform-gated Windows reparse read row. |
| B5 | I11 operation said POSIX/macOS behavior was unchanged although `strict_json`, `--run-id`, receipt temp and `--repo` changed cross-platform. | Scoped "unchanged" to the Windows link/tree guards and stated the cross-platform changes with their CI coverage. |

## Non-blocking findings and dispositions

| ID | Finding | Disposition |
| --- | --- | --- |
| N1 | I11 text used present tense for I12 scope. | Changed to "were I12 scope" and linked the accepted limits. |
| N2 | Oracle-matrix exception pointed only to `proof.md`, but I10 proof has no such statement. | The reason now lives in the change record or archive index; I10 remains the named exception without rewriting its frozen proof. |
| N3 | Baseline-completion section read as completed while review was pending. | Rephrased as the run's consolidation scope under the developer approval. |
| N4 | LL-035 provenance said the finding came from "this review" and claimed checks before review returned. | Rephrased to the orchestrator's pre-publication audit and the checks recorded in the run evidence. |

The reviewer's PDSA candidate (enumerate every stale occurrence named by the prior run, not only the first paragraph) is reflected in the corrected grep and the run evidence. A final re-review on the corrected snapshot is required before the gate can pass.
