# I6 review-history wording — traceability-i6-05

- Run: `engine-task-state`, record v79 (resulting snapshot first recorded at v80).
- Trigger: developer rejected acceptance to refine review-history wording (`acceptance-i6-07.md`).
- Input snapshot: `fb6aecba2b39fb559c38735dfef3407f5e2c943729403e3e9453637f3a15a8cf`
- Resulting snapshot: `2914b1871675ff0180bbea2dc295e62528ea655c8d298edf711f01b92424b484`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- No code, test, dependency or unrelated changes. No commit/push.

## Edits

1. `change.md` review history: removes "final" and imprecise "run record" scope; records reviews 14–22 in the run directory/event log (run.json tasks/gates cover 14–16 and 19–22; 17–18 exist as invocation events); states spec-i6-21 passed on `962aa1a4`, spec-i6-22 passed on `fb6aecba`, acceptance pending.
2. `process.md` flow step 12: runs successive spec reviews 12–22 and points to the run directory/event log as the authoritative ledger.
3. `process.md` I6-P9 and G-ACCEPT, `proof.md` G-ACCEPT: cite the latest 2026-12-07 rejection so "Pending" does not imply no attempt occurred.

No gate is newly claimed passed by this edit; the run record remains authoritative.

## Checks

- `grep` confirms no "final spec reconciliation passed", no "reviews 14–21", and no "run spec review 11" remains in the edited surfaces.
- `git diff --check` rc 0.
- `run_state.snapshot` -> `2914b187…` at HEAD `77958ec2…`.
- No source/test changes; code/tests remain those verified at prior snapshots.

## Next gates

Fresh spec, verification, review and differential are required on the new snapshot because the fingerprint changed. The Engine binary is expected to remain identical.
