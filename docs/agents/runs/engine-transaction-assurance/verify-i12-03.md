# I12 independent verification — round 3

Invocation: `i12-verify-03`. Snapshot: HEAD `6a16c77654a70544c9a9318fc8b380cae0db165e` plus the I12 working tree; `source` `88a9a3eea5f6b1f89af8c8c0e73fcdf441133a6aceebf4d8fb2185f1367790e2`; `change` `051012ae7a4f3e74581889ccaaacd4b75fb3ca31418e1284d4d306512d71a9d4`; `all` `286b1a3d05840270a100b7a452d7668cc739db4a15758fd636897673ff7dab2c`.

Verdict: **PASS WITH NON-BLOCKING findings — local verification only.** No blocking implementation defect or acceptance-criterion gap was found. AC9 (CI) remains unverified until push; AC10 is the separate reviewer report.

## Commands actually executed

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo check --tests --target x86_64-pc-windows-msvc` | exit 0 |
| `cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 |
| `cargo test --locked` | exit 0; 22 suites, 677 passed, 0 failed; unit 221, closeout 43, i8 40 |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; ledger matched |
| `bash scripts/verify.sh` | exit 0; 754 Markdown, 2511 links, 27 version checks, 0 issues; 20 evaluation cases; Python 223 OK/1 skip; Node 27 + 4 passed |
| Targeted crash tests | exit 0 for move-source, archive, add/nested, third-state, setup crash, setup hard-link/oversized, setup external/empty, setup interrupted rollback |
| `run_state.py check --run-id engine-transaction-assurance` | exit 0 |

## Rechecked fixes

1. Setup journal, staged, backup, target and rollback reads use the handle-based transaction reader; hard-linked/symlinked journal is refused.
2. Setup `ensure_lines` publication family comes from `action.backup`; an external empty target is refused and preserved.
3. Closeout move-source third state returns `baseline_changed` on complete and `transaction_conflict` on rollback, preserves source bytes/mode and published target bytes, and leaves a non-terminal journal.
4. External-change refusal preserves bytes and mode for closeout and setup.
5. Add/archive completion asserts exact plan bytes, single-link result, no temp and idempotent second completion; add rollback removes the nested parent and is idempotent.
6. Publication post-link identity, mode, symlink-safe directory cleanup and setup mode preservation are present.

## Non-blocking coverage notes

- Archive rollback in the crash matrix does not assert terminal `rolled_back`, per-file restored source bytes or a second rollback; the shared rollback/status path is covered by the interrupted-rollback and non-crash archive tests.
- Add complete lacks a second complete in one fixture (the rollback direction has one); completion idempotency is covered by the modify matrix and the add rollback path.
- Setup apply-path hard-link/oversized refusal is source-verified; direct tests cover plan and recovery.
- Setup refusal tests do not assert the post-refusal journal status; `failed` is set by inspection.
- Apply-path setup `validate_plan` reads a create target with `fs::read` after `managed_target`; no write occurs and the transaction apply/recover path uses the hardened reader.

## Unverified

Windows runtime execution (cross-target check/clippy only), macOS runtime, power-loss/durability experiment, unsupported-hard-link filesystem, pre-I12 non-terminal setup journal, and CI run IDs. No functional evidence is claimed for those.
