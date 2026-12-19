# Cutover measurement and pre-removal evidence

Date: 2026-12-19. Host: Linux 6.8.0-155-generic x86_64, Python 3.12.6, local Rust/Cargo 1.100.1 toolchain (CI declares 1.100.0), Cargo release build `target/release/pro5` (`pro5 1.1.0`).

## Bounded timing observation

- Fixture: disposable Git repo with `README.md` (`seed\n`) and `src/main.rs` (`fn main() {}\n`) committed; no other files.
- Python side: `git show 1ee029be2fe28ce3d16d85da4524797a93766851:skills/software-factory/scripts/run_state.py` extracted to `/tmp/opencode/cutover-helpers/run_state.py` (historical helper removed at cutover).
- Command comparison (25 runs each, subprocess wall time via `time.perf_counter()`):
  - Python: `python3 /tmp/opencode/cutover-helpers/run_state.py snapshot --project <fixture>`
  - Pro5 1.1.0: `target/release/pro5 run snapshot --project <fixture> --json`
- Observed: Python median 175.102 ms / mean 178.793 ms; Pro5 median 19.550 ms / mean 20.000 ms; parsed snapshot objects equal (`fingerprint` and `head`).
- Limits: one operation on one local host; process startup dominates; measurement script and extracted helper were temporary session artifacts, not committed; not a benchmark or universal speedup claim.

## Pre-removal differential checks (historical narrative, not rerunnable after cutover)

Before deleting the nine runtime helpers, differential checks were executed in the same session against the then-present Python helpers on disposable fixtures:

- `run_state.py` vs `pro5 run snapshot/scope/init`: equal snapshot/scope fields and record structure (including active contract hashes and save/check behavior).
- `run_events.py` vs `pro5 events append/summary`: equal summary data for ordered invocations, partial/null usage, retries and restrictive event validation; append file canonical compact JSON verified.
- `command_evidence.py` vs `pro5 receipt exec`: equal v1 receipt fields/exit propagation/timeout/missing-command behavior and deterministic argv hashes.
- `check_delivery_receipts.py` vs `pro5 delivery receipt`: equal staged/committed classification, full-scope negative cases and validated closeout behavior.
- `check_agent_profiles.py` vs `pro5 host check`: equal JSON for all six hosts, metadata/body drift, symlink/hardlink/oversize/invalid cases and unconfigured status.
- `merge_git_templates.py` vs `pro5 setup git-templates`: equal resulting bytes for creation, existing rules, BOM/CRLF/no-final-newline and duplicate-rule fixtures.
- `init_pentapro.py` vs `pro5 init`: equal managed tree and preservation/rerun behavior.
- `publish_quiz.py` vs `pro5 quiz publish`: equal validation/exit behavior and quiz block/key contract (rendering and key formatting verified).
- `prototype_tools.py` vs `pro5 prototype check/build`: equal outputs and accept/reject behavior across the documented fixture and negative mutations.

These temporary differential scripts were not committed; after removal, the same contracts are covered by native Rust suites (`test/helper_parity.rs`, `test/factory_primitives.rs`, `test/run_state.rs`, `test/events.rs`, `test/receipts.rs`, and focused fixtures). Treat the pre-removal statement as historical session evidence, not a reproducible command from the current tree.

## Cutover counts observed

- Removed 18 tracked files: 9 runtime Python helpers + 9 dedicated Python test modules containing 144 `def test_` definitions.
- Script inventory manifest reduced from 72 to 54 in-scope files; `scripts/check_script_inventory.py` reports 54 classified files.
- Retained justified exceptions: `plugin/opencode.mjs`, `skills/pr-quiz/assets/pr-quiz.yml` with `skills/pr-quiz/scripts/tests/workflow.cjs`, `evals/`, `scripts/` (maintenance/CI), `scripts/engine/` (release/parity).
- Post-cutover suite observed at cutover: Cargo 1149 passed/0 failed; Python maintenance suite 218 tests OK/14 skipped; Node workflow 27 + OpenCode plugin 4 passed; `scripts/verify.sh` rc 0. Independent review later added regression/unit tests; the final corrected-snapshot suite is recorded in `pentapro/changes/archive/2026-12-19_factory-pro5-convergence/proof.md` (1156 passed).
