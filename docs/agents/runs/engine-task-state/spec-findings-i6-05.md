# I6 spec review 05 — finding resolutions

- Review: `spec-i6-05`, FAIL (B1, N1–N5).
- Final snapshot: captured by `run.json` version 10 before review 06.

| ID | Resolution |
| --- | --- |
| B1 | Unified overlap model: `task next`/`--all` return data `status: scope_overlap` with `conflicts` and exit 1; only the `task status` running transition uses error code `task_scope_overlap`. Updated product R10, project DAG/interface/exit rules/error catalogue, matrix PLAN-08/14/26/27, proof SC02 and production. |
| N1 | Project plan-validation text now names `task next`, `--all` and the running transition. |
| N2 | Exit-2 wording now qualifies normal-path receipt publication and post-child publication failure on stderr. |
| N3 | Process D-03 now includes single `next`, `--all` and the running transition. |
| N4 | Proof SC02 asserts `scope_overlap`, `conflicts` and exit 1 for `next`/`--all`, and `task_scope_overlap` for the running transition. |
| N5 | Production task-next summary lists complete/blocked/in_progress/scope_overlap/invalid and `conflicts`. |
