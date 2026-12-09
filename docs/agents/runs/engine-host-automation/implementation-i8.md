# I8 implementation evidence — 2026-12-09

- Run: `engine-host-automation`; change: `pentapro/changes/archive/2026-12-09_engine-host-automation/`; contract confirmed 2026-12-09.
- Orchestrator implemented the increment directly in the main session; no factory-role dispatch occurred for implementation, so no invocation events were added.

## Implemented surface

| Slice | Files | Commands |
| --- | --- | --- |
| SL1 | `src/factory.rs`, `src/host.rs`, `src/main.rs` | `host inventory`, `host diagnose` |
| SL2 | `src/bundle.rs` | `bundle inventory`, `bundle verify` |
| SL3 | `src/lessons.rs`, `src/profile.rs` | `lessons check`, `lessons candidates`, `profile resolve` |
| SL4 | `src/setup.rs` | `setup plan`, `setup apply`, `setup recover` |
| SL5 | `src/metrics.rs` | `metrics record`, `metrics summarize` |
| SL6 | `test/i8.rs`, `Cargo.toml` | regression and integration journeys |

All commands are native, noninteractive, use `--project` Git-root resolution and the native JSON envelope; errors go to stderr with empty stdout and exit classes 0/1/2.

## Behaviour highlights

- Host metadata is bounded: Markdown frontmatter through `saphyr`, simple top-level Codex TOML, instruction text never printed, permission/tool values reduced to names, capability always `unverified`, logical roles normalized (`_`→`-`, suffix stripped) before the declared-name comparison.
- Setup plan is strict and canonical; create-only plus idempotent `.gitignore`/`.gitattributes` lines; explicit README/license/AGENTS/CLAUDE decisions; manual items never applied; SHA-256 over sorted-key compact JSON.
- Setup apply requires an authorization bound to the canonical plan and the pre-apply `source` snapshot `S0`, takes the shared run lock, stages sources, writes the journal as `applying`, applies with same-directory temp + fsync + rename, verifies hashes and preserved prefixes, and records `complete` with result snapshot `S1`.
- A completed retry validates `S1` and hashes without re-requiring `S0`; `applying`/`failed` block a new apply; `rolled_back` is terminal and requires a new plan ID.
- Bundle inventory and verification share one schema; inventory output is directly usable as `--manifest`; drift is reported without replacement.
- Lessons check accepts the record's combined label aliases; candidates enforce unique IDs, PDSA attempt/outcome bounds, unknown-cause honesty and canonical deduplication.
- Profile resolution always applies the mandatory checks; cost/attempt limits cannot remove or downgrade them.
- Metrics records are validated before any append, created 0600, append-only and fsynced; unknown stays `null`; summaries aggregate numeric values only.

## Checks executed

| Command | Result |
| --- | --- |
| `cargo fmt --all` | applied; `cargo fmt --all --check` clean |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | clean |
| `cargo test --locked --offline` | 20 suites, 605 tests passed |
| `cargo test --locked --offline --test i8` | 11 integration tests passed |
| `bash scripts/verify.sh` | rc 0; 650 Markdown files, 1969 links, 26 versions, 0 issues |
| `git diff --check` | clean (part of `verify.sh`) |

## Recorded deviations and limits

- **No preserved RED capture.** Behavioural tests were authored alongside the implementation; failing runs were observed during development (setup retry snapshot handling, TOML block parsing, error-envelope tests) and corrected, but RED-first output was not preserved as evidence. This matches the deviation accepted for I7 and remains subject to developer acceptance.
- `setup plan` additionally emits `current_source` so a caller can bind a plan to the current source snapshot without an external tool. This is additive output, not a new format.
- Bundle inventory emits `version`/`license`/`origin` as `null` because a bundle directory does not carry trustworthy identity; verification accepts `null`.
- Metrics ledgers are canonical sorted-key compact JSONL; records are compared canonically for idempotent retry.
- Linux is the exercised runtime; no cross-platform certification, live host discovery, legal license interpretation or multisystem power-loss claim is made.

## Changed paths

`Cargo.toml`, `src/main.rs`, `src/factory.rs`, `src/host.rs`, `src/bundle.rs`, `src/lessons.rs`, `src/profile.rs`, `src/setup.rs`, `src/metrics.rs`, `test/i8.rs`.

## Verification round 1 (`verify-i8-01`) — findings and fixes

The independent verifier returned **FAIL** with six blocking findings and ten non-blocking gaps. All six blocking findings were corrected and a regression test was added for each:

| Finding | Correction |
| --- | --- |
| B1 setup wrote outside the root through a symlinked target parent | `setup` now resolves every create/ensure/preserve/rollback target through `safe_join` and rejects symlinked or non-regular targets (`managed_target`); create parents are created only with `create_dir_safe`. |
| B2 host inventory read an outside profile through a symlinked catalog parent | Catalog directories are resolved with `safe_join`; an unsafe parent is reported as an `unsafe_path` finding and no outside file is read. |
| B3 metrics wrote the ledger outside the root through a symlinked run directory | The run directory is resolved with `safe_join` plus `require_real_dir` before any read or append. |
| B4 failed apply stayed `applying` instead of `failed` | Explicit apply/complete errors now mark the journal `failed` with the exact applied set; `applying` remains only for an actual crash, which recovery handles. |
| B5 rollback of an applied create target ignored tampering | Rollback now compares the current bytes with the journaled `after_sha256` and fails `conflict`. |
| B6 multiline recognized Markdown values were reported as strings | Block-scalar keys are detected from the raw frontmatter and reported as `unknown` (`null`). |

Non-blocking gaps corrected: candidate `--strict` now exits 1 for rejected candidates; the `Source role and task` alias is accepted; `cost_limit` rejects extra keys; `observed`/`reported` metrics reject `null`; human host findings name the role; unknown host keys are reported as a count; bundle `skills` is strictly typed; a non-directory catalog ancestor no longer aborts inventory; usage errors use the native JSON envelope when `--json` is present.

Accepted interpretation: I8-SETUP-15/R15 option (b), "a fresh authorization binds the current snapshot", is satisfied by a new plan/transaction ID whose authorization binds the then-current snapshot; the completed transaction is never re-opened with different authorization bytes.

Regression tests added: `host_rejects_symlinked_catalog_parent`, `host_multiline_recognized_value_is_unknown`, `metrics_rejects_symlinked_run_and_observed_null`, `setup_rejects_symlinked_target_parent`, `setup_rollback_refuses_tampered_create_target`, `lessons_candidates_strict_rejects_invalid_and_profile_cost_is_strict`, `usage_errors_use_the_native_envelope_with_json`; the failed-apply test now asserts the `failed` journal status.

Post-fix checks: `cargo fmt --all --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test` 20 suites / 612 tests passed, `scripts/verify.sh` rc 0.

## Verification round 2 (`verify-i8-02`) — residual finding and fix

The recheck confirmed B1–B6 and eight of nine non-blocking items fixed, but found one same-class containment defect and one documentation mismatch:

| Finding | Correction |
| --- | --- |
| R1 (blocking): `setup apply`/`recover` resolved `docs/agents/runs/<run>` with `root.join`, so a symlinked run directory could be read or locked outside the project. | Both commands now call `require_real_dir` + `safe_join` before reading `run.json`, the journal, or acquiring the lock. Regression test: apply/recover on a symlinked run directory returns `unsafe_path` and no outside `.run.lock` is created. |
| N1 (non-blocking): human host findings omitted the role. | `Finding::message` now includes the role; the diagnose test asserts `[factory-shipper]` appears in human output. |

Post-fix checks: `cargo fmt --all --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test` 20 suites / 613 tests passed, `scripts/verify.sh` rc 0.

## Verification round 3 (`verify-i8-03`) — residual finding and fix

The third round confirmed R1 and N1 fixed and re-passed B1–B6 plus all nine non-blocking items, but found the containment fix was not extended to the journal subpath:

| Finding | Correction |
| --- | --- |
| R2 (blocking): a symlinked `docs/agents/runs/<run>/setup` or `setup/<plan-id>` directory could still be read or written outside the project, and could drive a rollback of an in-root file. | The journal path is resolved with `safe_join` over the full relative path before any existence check, read, lock or write; the run record itself is validated as a regular, single-link, non-symlinked file in both `setup` and `metrics`. Rollback backup paths are resolved with `safe_join`. |
| Adjacent probe: symlinked `run.json`. | Rejected as `unsafe_path` in `setup apply`/`recover` and `metrics` before any read. |

Regression tests: `setup_rejects_symlinked_setup_and_transaction_directories` (both directory levels, apply and recover, outside journal byte-identical afterwards) and `setup_and_metrics_reject_symlinked_run_record`.

Post-fix checks: `cargo fmt --all --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test` 20 suites / 615 tests passed, `scripts/verify.sh` rc 0.

## Verification round 4 (`verify-i8-04`) — PASS WITH NOTES, N2 hardening

The fourth round returned **PASS WITH NOTES**: R2, the symlinked/hard-linked `run.json` probes, B1–B6, R1, N1, the nine non-blocking items and the adjacent `backups`/`staged`/`authorization.json`/`.gitignore` probes all passed. One non-blocking read-only residual remained:

| Finding | Correction |
| --- | --- |
| N2: the apply verification loop used `root.join` for a journal-controlled action path and backup, so a tampered run-local journal could induce an outside read. | The verification loop now resolves both the action path and the backup with `safe_join` before reading. Regression test `setup_verification_rejects_tampered_journal_paths` rewrites the journal backup to `../outside-backup` and requires `unsafe_path`. |

Post-fix checks: `cargo fmt --all --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test` 20 suites / 616 tests passed, `scripts/verify.sh` rc 0.

## Verification round 5 (`verify-i8-05`) — final-symlink variant and fix

All probes passed except one N2 variant: the verification loop used `safe_join` (parent-only) plus `fs::read`, so an inside-root final symlink on a journal-controlled action `path` was followed, allowing an outside read and a false `complete`.

| Finding | Correction |
| --- | --- |
| Tampered action `path` as `../…` or as an inside-root symlink read outside or let a tampered in-root target pass verification. | The verification loop now resolves targets with `managed_target` (final symlink/non-regular rejected) and reads through `read_absolute`. Regression test `setup_verification_rejects_tampered_action_path` covers both `../outside-target` and an inside-root symlink and requires `unsafe_path`. |

Post-fix checks: `cargo fmt --all --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test` 20 suites / 617 tests passed, `scripts/verify.sh` rc 0.

## Independent review round 1 (`review-i8-01`) — blocking finding and fixes

The independent review returned **FAIL** with one blocking conformance defect and eight non-blocking notes. All were corrected:

| Finding | Correction |
| --- | --- |
| B1 (blocking): a completed retry validated only the coarse `result_snapshot`; deleting an applied `docs/agents/` target (excluded from the `source` fingerprint) was reported as an idempotent no-op. | The completed-retry path now calls `verify_completed`, re-reading every journaled action through `managed_target`/`read_absolute` and comparing with `after_sha256` (and the preserved prefix for ensure-lines); a missing/drifted target fails `conflict`. Regression test `setup_completed_retry_detects_deleted_or_drifted_target`. |
| N1 bundle `files` entries were not strictly validated. | Each entry requires exactly `path`/`sha256`/`kind` and a known kind. |
| N2 lessons cause used substring matching (`unconfirmed` passed). | Confidence is matched as a whole token; prose containing `confirmed`/`hypothesis` still passes, `unconfirmed` does not. |
| N3 non-finite numbers in metrics `details` were accepted. | `details` numbers must be finite; the ledger reader rejects non-finite numbers. |
| N4 a nested `tools` sequence was reduced to `[]`. | A non-scalar sequence element makes the value `unknown` (`null`). |
| N5 `profile` `denied` is always empty. | Accepted as cosmetic: weakening fails `policy_invalid`, so there is no denied-but-accepted path to report. |
| N6 envelope `command` used an `i8` prefix. | The envelope now uses the plain command path (for example `host inventory`), matching I1–I7 naming. |
| N7 `lessons check` required `next` even for superseded entries. | `next` is optional when status is `superseded`. |
| N8 human findings could pass control characters from filenames. | Control characters are replaced in human finding messages; JSON remains escaped. |

Post-fix checks: `cargo fmt --all --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test` 20 suites / 619 tests passed, `scripts/verify.sh` rc 0.

## Verification round 7 (`verify-i8-07`) — PASS WITH NOTES, N8 corrected

Round 7 confirmed review B1 and N1–N4/N6/N7 fixed, with full regression passing, but showed the claimed N8 human-output sanitization was not in the code (my earlier edit did not apply after formatting).

| Finding | Correction |
| --- | --- |
| N8: human output could carry raw ESC/BEL from adversarial filenames (JSON was correctly escaped). | `factory::print_human` now sanitizes every human string and finding (control characters → `?`); regression test `human_host_findings_sanitize_control_characters` asserts no raw ESC/BEL in human output. |

Post-fix checks: `cargo fmt --all --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test` 20 suites / 620 tests passed, `scripts/verify.sh` rc 0.

## Review round 2 (`review-i8-02`) — B2 false conflict and fix

The re-review confirmed B1 and N1–N8 fixed but found one new false conflict introduced by the B1 check:

| Finding | Correction |
| --- | --- |
| B2: `verify_completed` treated a missing target as a conflict even for a plan with `ensure_lines: []` and an absent target, which the first apply completes as a no-op. The transaction could never be retried idempotently. | `validate_plan` now rejects an empty `lines` array (`plan_invalid`), closing the semantically empty action at the schema boundary and restoring retry consistency. Regression test `setup_plan_rejects_empty_ensure_lines`. |

Post-fix checks: `cargo fmt --all --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test` 20 suites / 621 tests passed, `scripts/verify.sh` rc 0.
