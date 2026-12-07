# I6 delivery and CI correction

- Accepted result: snapshot `92c10b69e82faccf5ea6a0750e3727ff629b12e29cd3dca33af6cb3cf531eaa0`, developer acceptance 2026-12-07 with notes.
- Archived contract: `pentapro/changes/archive/2026-12-07_engine-task-state/`.
- Primary source commit: `383124a3e8b3034c0974a4c735a571a4a9b768cf` (pushed, but the Rust CI workflow failed).
- Corrective source commits: `749bca145883dea263857bae66ae13300788827c` and `4a59b37a2af0882c2a8b9e1c039a7648db74eb7b`; the latter is the delivered product revision.
- Confirmed remote: `origin/main` returned `4a59b37a2af0882c2a8b9e1c039a7648db74eb7b` after the corrective push.

## CI failure and correction

- Rust workflow `47856783733` on `383124a` failed because the differential tests resolved the Python helpers through the untracked `.agents/skills` installation.
- `749bca1` changed the tests to the tracked `skills/software-factory/scripts/` helpers; `4a59b37` applied rustfmt required by CI.
- Local checks after the correction: `cargo fmt --all --check`, `cargo clippy --offline --all-targets -- -D warnings`, `cargo test --offline`, and `bash scripts/verify.sh` all passed.
- GitHub Actions on `4a59b37`: Rust workflow `47858087835` succeeded; collection workflow `47858087794` succeeded.

## Administrative closeout

- `547d1b0` and `9c901a6` were receipt-only run-record commits. The collection validator rejected `9c901a6` with "Closeout changed governing gates": the orchestrator-direct delivery did not use a `factory_shipper` invocation, and the corrected source changed the gate snapshot, so the receipt-only exception did not apply.
- This closure record and the run record are therefore delivered as a normal documentation commit rather than the receipt-only exception. No source behavior changed.
- The run record remains authoritative for gates, operations and the delivered revision.

## Limits

- The unrelated modification to `skills/setup-pentapro/references/sources.md` remains uncommitted and is excluded from I6 delivery.
- The inherited limits recorded in `acceptance-i6-10.md` remain: human error-path coverage, `receipt verify --repo`, deterministic receipt temp name, recursive `strict_json`, missing `--run-id` exit-class inconsistency, Linux-only execution, Node 26 vs CI Node 24, and the pinned oracle's documented mode-zero EACCES concurrency flake.
