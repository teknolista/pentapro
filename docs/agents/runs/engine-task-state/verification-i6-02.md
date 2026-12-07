# I6 verification 02

- Invocation: `verify-i6-02`
- Run: `engine-task-state`, record v22
- Verdict: **FAIL** with B1–B10
- Tested snapshot: `75f3a780454bed7b66d5b9f4352aad4632a4a8f458fd8a5c2699d55c139c3c71`

## Blocking findings

| ID | Finding |
| --- | --- |
| B1 | I1 error codes changed to underscores and `test/cli.rs` altered; test integrity regression. |
| B2 | Relative receipt path rejected. |
| B3 | Pre-spawn receipt failures exited 1 instead of 2. |
| B4 | Non-UTF-8 argv decoded lossily; hash diverged from Python. |
| B5 | Event float canonicalization diverged (`100` vs `100.0`). |
| B6 | Future-dated TDD receipts accepted; test masked by existing GREEN. |
| B7 | Plan/TDD writes ignored detached HEAD/branch. |
| B8 | Symlinked parents accepted for evidence/TDD receipts. |
| B9 | `run status`/`reconcile` panicked on corrupt record. |
| B10 | `task plan show` returned plan as an embedded JSON string. |

## Resolution

All ten were corrected in the implementation after this report: I1/test restored; relative receipt paths; pre-spawn exit 2; OsString/surrogateescape argv; Python-compatible float formatting; TDD future guard; run identity/branch checks; symlink-parent rejection; validated status read; structured plan show. Re-verified by `verify-i6-03`.
