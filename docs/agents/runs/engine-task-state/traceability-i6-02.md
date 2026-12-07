# I6 contract wording — traceability-i6-02

- Run: `engine-task-state`, record v65 (resulting snapshot first recorded at v66; later versions are evidence-only).
- Trigger: developer rejected acceptance for non-uniform traceability wording (`acceptance-i6-04.md`).
- Input snapshot: `a2ab56fa5cfd1b832507181080d87c7be5dff29c95264f1940c8c7dadb1027a2`
- Resulting snapshot: `802f31f255a36b2902ab5fbb3c0b877e55c363c9d302e46945e8305b87ec236f`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- No code, test, dependency or unrelated changes. No commit/push.

## Edits

1. `oracle-matrix.md` I6-PLAN-07: "a task's list has no duplicate write scopes after normalization (`src/x` + `src/x/` fails)".
2. `proof.md` item 4: "duplicate write scopes after normalization within a task's list (`src/x` + `src/x/`)".
3. `proof.md` `i6-plan-*` family: "escaping scopes and duplicate write scopes after normalization within a task".
4. `product.md` I6-R9: "duplicate write scopes after normalization within a task's list".
5. `traceability-i6-01.md` header: clarifies record v59 and resulting snapshot first recorded at v60; later versions are evidence-only.
6. `verification-i6-13.md` note 1 updated to reflect the corrected label.

The four contract surfaces now use the same phrase; the rule remains the existing `project.md:152` requirement.

## Checks

- `grep` confirms the common phrase across matrix/proof/product; no "normalized-duplicate"/"duplicate-normalized" variants remain.
- `git diff --check` rc 0.
- `run_state.py snapshot` -> `802f31f2…` at HEAD `77958ec2…`.
- No source/test changes; code/tests remain those verified at `75e93bc6`/`a2ab56fa`.

## Next gates

Fresh spec, verification, review and differential are required on the new snapshot because the run-record fingerprint changed. The Engine binary is expected to remain identical; the differential will confirm.
