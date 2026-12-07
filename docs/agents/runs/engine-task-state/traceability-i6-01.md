# I6 contract traceability — traceability-i6-01

- Run: `engine-task-state`, record v59 (resulting snapshot first recorded at v60; later versions are evidence-only).
- Trigger: developer rejected acceptance for missing traceability of the normalized-duplicate `write_scopes` rule (`acceptance-i6-03.md`).
- Input snapshot: `75e93bc69e8a7012cfcd3af177a0b0212c644d2e6caeebe20cdb01692650b4da`
- Resulting snapshot: `a2ab56fa5cfd1b832507181080d87c7be5dff29c95264f1940c8c7dadb1027a2`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- No code, test, dependency or unrelated changes. No commit/push.

## Edits

1. `oracle-matrix.md` I6-PLAN-07 now states that each task's list is duplicate-free after normalization, with `src/x` + `src/x/` as the failing example.
2. `proof.md` item 4 now includes duplicate write scopes after normalization (`src/x` + `src/x/`) among the plan DAG rejections.
3. `proof.md` `i6-plan-*` coverage family now lists "escaping and normalized-duplicate scopes".
4. `product.md` I6-R9 now includes duplicate-normalized write scopes among the validator diagnoses.

The underlying requirement was already in `project.md:152`; these edits make it traceable across the matrix, proof plan and product requirement without adding a new decision or behavior.

## Verification of edits

- `grep` confirmed all four traceability phrases.
- `git diff --check` rc 0.
- `run_state.py snapshot` produced `a2ab56fa…` at HEAD `77958ec2…`.
- No source/test files changed; the code/tests remain those verified at `75e93bc6`.

## Next gates

Fresh spec review, verification, review and differential are required on the new snapshot because the run-record fingerprint changed. The code behavior and binary are expected to be unchanged; the differential will confirm the rebuilt binary and harness.
