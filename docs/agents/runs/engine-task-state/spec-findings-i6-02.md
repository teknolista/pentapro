# I6 spec review 02 — finding resolutions

- Review: `spec-i6-02`, verdict FAIL (RB1–RB4, NN1–NN12).
- Revised contract snapshot: captured by `run.json` version 5 after these edits.

## Residual blocking

| ID | Resolution |
| --- | --- |
| RB1 | Timestamp grammar is now an explicit narrowing (`I6-X-02`) instead of a false helper-equivalence claim: product R14, project events, matrix EVENT-05/22, proof SC06, process D-07. Canonical helper timestamps remain accepted; exotic `fromisoformat` forms are rejected and tested as a paired corpus. |
| RB2 | Blanket detached-HEAD refusal removed: project fingerprint/Git preconditions and production preconditions now scope branch checks to `run init/check/save` and run-scoped plan/event/TDD commands; `run snapshot` and `receipt exec` accept detached HEAD. |
| RB3 | Plan authority wording fixed: plan commands may read `run.json` only to validate run identity/branch, never rewrite it and never use `run.json.tasks` as plan authority. Applied in product R7, project authority, production, process D-01 and matrix PLAN-22. |
| RB4 | Active-set scope enforcement added: `task next`, `--all` and `pending/blocked → running` check all running tasks plus the proposed task(s); overlap fails `task_scope_overlap`. Product R11, project DAG/state, matrix PLAN-27. |

## Non-blocking

| ID | Resolution |
| --- | --- |
| NN1 | Proof no longer says overlap is a structural DAG error; it is an eligibility diagnostic. |
| NN2 | No-effect claim scoped to Engine-controlled paths; child effects caller-owned. |
| NN3 | Owner changed to one nonempty text value; role identity not validated. |
| NN4 | `events summary` now follows the helper and takes the shared lock for a consistent read without state change; matrix EVENT-23. |
| NN5 | `run save` re-emission now explicitly requires the helper's trailing newline. |
| NN6 | Target-specification trace now cites §5.4–5.6, 6.4–6.7, 7.1–7.2 and 9.x, matching matrix BOUND-17. |
| NN7 | Error catalogue adds `tdd_record_conflict` and `tdd_ancestry_mismatch`. |
| NN8 | `receipt verify` now defines the file-digest meaning of hash, emits `receipt_sha256`, supports `--expect-sha256`, and notes that `argv_sha256` cannot be recomputed. `tdd verify` defines `latest_receipt` as null or `{path, sha256, phase, occurred_at}`. |
| NN9 | Invalid-plan recovery is now an explicit out-of-band edit validated by `task validate`; no CLI replacement is claimed. |
| NN10 | `receipt exec` summaries include 124/126/127, 128+signal and the pre-spawn 2 case. |
| NN11 | Accepted I1–I5 behavior is qualified; only the previously rejected non-leading `compat` token case changes (I6-D-18). |
| NN12 | Scope matching is component-wise (`src/run` does not cover `src/runner`); “plan whose run does not exist” corrected to “run that does not exist.” |
