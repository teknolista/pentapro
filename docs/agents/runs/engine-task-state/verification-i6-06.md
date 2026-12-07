# I6 verification — verify-i6-06

- Run: `engine-task-state`, invocation `verify-i6-06`, start record v27.
- Tested start snapshot: `587634d4fd404f0107a0125984685dc87d8508f4ce8f81a59bc479fa8eb18080`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL**
- The B14-B22 fixes are real and pass independent probes; B11-B13 remain fixed. One blocking evidence-path defect remains: B23.
- Read-only: no repository file or Git-index changes were made. Probes used `/tmp/opencode/verify-i6-06`.

## Remaining blocking finding

### B23 — Evidence accepts a final symlink target (I6-EVID-11, I6-RECEIPT-20, SC03)

`src/plan.rs` routes evidence through `locator_path`, which calls `fs::canonicalize(&full)` before `read_regular`/`receipt_observed`. Canonicalization follows a final symlink, so the later regular-file/single-link checks inspect the target, not the locator.

| Probe | Actual result |
| --- | --- |
| `task evidence --kind receipt --locator link.json` where `link.json -> real.json` | exit 0, `plan_version` 2, evidence linked with `locator: "link.json"` |
| `task status --status running --expect-version 2` | exit 0 |
| `task status --status done --expect-version 3` | exit 0; task `done` with symlinked receipt evidence |
| `task evidence --kind document --locator doc-link.txt` where `doc-link.txt -> doc.txt` | exit 0 |
| Hard-linked receipt evidence (`hard.json`) | exit 1, `evidence_missing` (correctly rejected) |

Contract basis:

- `project.md` plan-v1: "Every evidence target (including a receipt) is a regular file with one hard link, is not a symlink and has no symlinked parent inside the project."
- `oracle-matrix.md`: `I6-EVID-11`, `I6-RECEIPT-20`.
- `proof.md` SC03: "Evidence is regular, single-link and non-symlinked."

This is blocking. It is a residual of the same path-kind class as B18/B19, not the malformed-receipt condition itself.

## B14-B22 status

| ID | Probe executed now | Result |
| --- | --- | --- |
| B14 | Python vs Engine fingerprint over `"` `\` newline, tab, C0 01/02/07/08/0b/0c/0e/1f, CR, DEL 0x7f, space, `café`, `日本`, emoji, combining and invalid-UTF-8 paths; argv `/bin/echo` + all those metacharacters | PASS. Fingerprints both `0d9140f69a4b8f68b58b4091e5946c23ba986561d50a7b030490c39f6f690531`; argv SHA-256 both `f8228dcd97b902df8209487bedbd741cfe1927eb3afaf950f1c6e37061f6cb24`, argument count 11. |
| B15 | `tdd: true`, one criterion, `evidence: []`, RED+GREEN recorded, then `task status --status done` | PASS. Done rejected exit 1 `evidence_missing`; status remains `running`, evidence `[]`. The changed test asserts refusal and state preservation and retains RED/GREEN/environment/order checks. A positive probe with `green.json` receipt evidence then succeeded to `done`. |
| B16 | `task plan show`, `task validate`, `task next` with `plan.json` symlinked and hard-linked | PASS. All six probes exit 1 `unsafe_path`. |
| B17 | `task plan init` with write scope `link/sub/`, `link -> src` | PASS. Exit 1 `plan_invalid`; plan file not created. |
| B18 | `task evidence --kind receipt` with a file containing only `{"git": {...}}` | PASS. Exit 1 `invalid_content: Invalid fields: receipt`; evidence remains `[]`; no default exit/timeout fields. |
| B19 | `tdd record --receipt red-link.json`, `red-link.json -> red.json` | PASS. Exit 1 `unsafe_path`; `tdd.jsonl` not created. |
| B20 | Non-ASCII `occurred_at`/`started_at` in `events append`, `receipt verify`, `tdd verify` and `tdd record` | PASS. All exit 1 `invalid_content: Invalid ISO 8601 timestamp`; no panic, no partial write. |
| B21 | `receipt exec --timeout 1e308` | PASS. Exit 2 `usage_error: timeout is outside the supported range`; no receipt, no panic. |
| B22 | `receipt exec --repo notgit` | PASS. Exit 2 `project_not_found`; no receipt. `--repo` missing path exits 2 `io_error`. Python reference also exits 2. |
| B23 | Final symlink evidence, receipt and document | FAIL — see above. |

## B11-B13 re-check

- B11 PASS: external receipt exit 3 verified with `--expect-exit 3`; mismatch exit 1 `receipt_mismatch`.
- B12 PASS: `run status` after record `snapshot: 42` returns `invalid_content`, no panic.
- B13 PASS: non-leading `show compat --json` reaches native `project-not-found`; leading `compat openspec list --specs` routes through the façade.

## SL1-SL6 criterion table

| Criterion | Evidence executed now | Result |
| --- | --- | --- |
| SL1 — Git identity, fingerprint, run init/snapshot/check/save/status/reconcile, lock, strict JSON | 11 `run_state` tests; B14 fingerprint probe; B12 probe | PASS |
| SL2 — Events schema/transitions, append/summary, canonical JSONL | 5 `events` tests; B20 events probe; event-byte Python differential tests | PASS |
| SL3 — Receipt exec/verify, timeout/signals, publication, ancestry | 10 `receipts` tests; B14 argv, B11, B21, B22 probes | PASS |
| SL4 — Plan schema/DAG/scopes/next/status/evidence | 6 `plan` tests; B16/B17/B18 pass; B23 evidence final-symlink fail | FAIL |
| SL5 — TDD append/order/classification/verify/plan integration | 5 `tdd` tests; B15/B19/B20 probes; positive TDD-done-with-evidence probe | PASS |
| SL6 — Differential/black-box/regression/security sweep | 522 tests and `verify.sh` pass, but the sweep does not cover final-symlink evidence (B23) | PARTIAL |

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i6-06/target cargo clippy --offline --all-targets -- -D warnings` | exit 0, no warnings |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i6-06/target cargo test --offline` | exit 0; 522 passed, 0 failed across 17 test binaries |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i6-06/target cargo test --locked --offline` | exit 0; 522 passed, 0 failed |
| `bash scripts/verify.sh` | exit 0 before and after the parallel contract edits |
| `run_state.py check` | start exit 0, record v27, snapshot `587634d4`; final exit 1, snapshot drift from parallel contract edits |
| `git diff --check` | exit 0 |

Environment: Linux 6.8.0-155-generic x86_64; cargo/rustc 1.100.1; Python 3.12.6; Node v26.14.0; Git 2.56.1. CI specifies Node 24; this run used Node 26.14.0.

## Snapshot and record drift

- At start, the supplied snapshot was current: record v27, snapshot `587634d4`, HEAD `77958ec2`.
- During verification, the parallel `factory_spec` reconciliation edited contract/process files and the run record around 20:50-20:52 local: `change.md`, `process.md`, `proof.md`, `production.md`, `pentapro/process/index.md`, `pentapro/process/engine-roadmap.md`, `run.json` v28, `spec-review-i6-13.md`, `events.jsonl`.
- Final actual working-tree fingerprint at that moment: `089b4467cf5b85dbde2183e6d4eae14ae02aadaab4d16d7f1e6ccb76a88c1eae`. The record pinned `587634d4`, so the final check correctly failed.
- Source and test files were not edited during verification (mtimes unchanged); the code/test results apply to the same `src/` and `test/` content as the start snapshot. The contract gate state is outside this code verification and was not re-audited.
- The contract inconsistency noted in SL6 (`production.md` naming `test/differential_i6.py`) was corrected during this window; the current contract is reviewed separately.

## Non-blocking notes and inherited gaps

- N1 remains: `task next` returns `blocked`/`in_progress` responsible IDs in authored order, not sorted (I6-PLAN-15).
- N2 remains: missing plan gives `io_error` from `task plan show`/`task validate`, while `task next` gives `plan_missing` (I6-PLAN-23/I6-ERR-02).
- N3 remains: `task plan show/init/update` envelope `command` is `"task plan"` rather than the full subcommand.
- N4 remains: receipt `started_at` can carry up to 9 fractional digits while Python emits microseconds; I6-X-01 normalizes.
- N6 remains: `plan_version: 0` is not rejected by `validate_plan`.
- N7 remains: `validate_observed` does not type-check `interruption_signal`.
- Coverage gap: no fixture covers final-symlink evidence (B23) or final-symlink document evidence; the suite covers only symlinked parents. No fixture covers all C0 controls or a positive TDD-done-with-evidence path, though independent probes did.
- Limits: Linux only; no macOS/Windows certification, no adversarial filesystem race testing, no full network/telemetry audit, no independent reviewer verdict, no developer acceptance, no Git delivery.

## PDSA / lesson candidate

Plan: verify B14-B22 and SL1-SL6 on `587634d4` using Python parity probes, negative path/input cases and the full gates. Do: ran fmt/clippy/tests/verify.sh/run-state checks; built the binary; probed fingerprint/argv metacharacters, TDD done gating, plan symlink/hard-link reads, symlinked write scopes, malformed receipts, TDD receipt symlinks, non-ASCII timestamps, huge timeout, invalid repo exit class, and B11-B13. Study: B14-B22 and B11-B13 are fixed by direct evidence; B23 remains because `locator_path` canonicalizes the final symlink before the regular-file check; the parallel spec reconciliation changed the contract/record snapshot mid-run. Act: no source/test edits; report B23 and the stale snapshot to the implementer/orchestrator, and rerun on a fresh reconciled snapshot after the evidence-path fix.

Lesson candidate: a "non-symlinked evidence target" check must inspect the locator path with `symlink_metadata` before any `canonicalize`/`read`; canonicalizing first silently converts a final symlink into its target and defeats the rule. Add receipt and document final-symlink fixtures that also attempt `task status done`. Confidence: high (direct probe). Limits: Linux only; no adversarial race testing.
