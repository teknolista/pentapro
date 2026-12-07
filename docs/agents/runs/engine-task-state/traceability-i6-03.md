# I6 contract qualifier — traceability-i6-03

- Run: `engine-task-state`, record v69 (resulting snapshot first recorded at v70).
- Trigger: developer rejected acceptance for non-literal qualifier uniformity (`acceptance-i6-05.md`).
- Input snapshot: `802f31f255a36b2902ab5fbb3c0b877e55c363c9d302e46945e8305b87ec236f`
- Resulting snapshot: `962aa1a46bde8ceeb86be0c53bf6607efdc880d54811e1e12a0a51ab1f278622`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- No code, test, dependency or unrelated changes. No commit/push.

## Edits

1. `oracle-matrix.md` I6-PLAN-07: "there are no duplicate write scopes after normalization within a task's list (`src/x` + `src/x/` fails)."
2. `proof.md` `i6-plan-*` family: "duplicate write scopes after normalization within a task's list".

`proof.md` item 4 and `product.md` R9 already used "within a task's list". All four contract surfaces now contain the literal phrase "duplicate write scopes after normalization within a task's list".

## Checks

- `grep` confirms the literal phrase in all four surfaces; no "within a task" variant remains in the contract surfaces.
- No source/test changes; code/tests remain those verified at `75e93bc6`/`a2ab56fa`/`802f31f2`.
- `git diff --check` rc 0; snapshot computed after the edit and recorded in run.json v70.

## Next gates

Fresh spec, verification, review and differential are required on the new snapshot because the fingerprint changed. The Engine binary is expected to remain identical.
