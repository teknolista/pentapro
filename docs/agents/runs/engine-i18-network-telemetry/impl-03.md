# I18 implementation report — invocation `i18-impl-03`

- Run: `engine-i18-network-telemetry`; role: `factory-implementer`; task: correction batch after `i18-verify-01`/`i18-review-01` FAIL on source `38dc9321d15103725fc25f3385396092902f6f671ddb44820c592918a41fe5cf`.
- Invocation: `i18-impl-03`; input snapshot: `e8dfca31adb946493df41718045a85a3500126c1ee054d21ba129746f44254b0`; baseline HEAD: `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Contracts read before editing: all seven updated records under `pentapro/changes/openspec-network-telemetry/`, active overlay `parity-ledger-i18.json`, `impl-01.md`, `impl-02.md`, `verify-i18-01.md`, `review-i18-01.md`, and `spec-review-i18-04.md` (PASS WITH NOTES; 0 blocking delta findings; notes N-1..N-7 remain contract/overlay editorial items for the orchestrator).
- Resulting working-tree source fingerprint (method: sorted modified/untracked files excluding `docs/agents/runs/`, SHA-256 over `relative-path\0bytes\0`): `bc06a1c9c2e1f6b45f4bdec0ecbba5d86aed7d38384f2dd5cb7474e7e9fd7d70` over 71 files. `Cargo.lock` unchanged; no commit, push, archive, run-record or event write performed. Contract/overlay/baseline docs/ledger/archive/README untouched.

## Files changed

### Hook lifecycle / B1

- `src/main.rs` — compat wrapper now resets per-process action state, dispatches, and runs completion-tip/bounded flush only when `take_action()` returned a parser-begun action; removed classifier call. `init` dispatch uses `cli_init_with` callback so the action starts after the real parser succeeds. Native families remain unhooked.
- `src/compat/telemetry.rs` — removed `classify_action` and its duplicate grammar/parser helpers and unit tests; added centralized `ActionContext` lifecycle state with `reset_action_state`, `begin_action(command_path, is_json)` (runs pre-action notice silenty for JSON then tracking, records first action) and `take_action`; kept JSON/completion deferral decisions. Added legacy migration trigger regression unit test.
- Every compat action handler now calls `begin_action` at its actual full-parse success boundary (required positional/usage checks remain before it; semantic/error returns after it still get post-action tip/flush):
  - `src/compat/archive_cmd.rs`, `new_cmd.rs`, `list_cmd.rs`, `show_cmd.rs`, `validate_cmd.rs`, `status_cmd.rs`, `instructions_cmd.rs`, `lifecycle_cmd.rs`, `context_cmd.rs` (context + doctor), `feedback_cmd.rs`, `legacy_cmd.rs` (change/spec list/show/validate), `config_cmd.rs` (path/list/get/set/unset/reset/edit/profile), `version.rs` (version/install), `version_check.rs` (update after dry-run/json validation), `view.rs`, `completion/cli.rs` (generate/install/uninstall; hidden `__complete` has no hook), `preset_cmd.rs` (add/update/extract), `schema_cmd.rs` (schemas/templates/schema which/validate/fork/init), `store/cli.rs` (list/doctor/bind/unbind), `store/operations.rs` (register/unregister/remove), `store/setup.rs`, `workset/cli.rs` (create/list/remove/open, passing parsed JSON), `integrations/cli.rs` (`cli_init_with` callback hook; module remains independently compilable for `#[path]` test harnesses).
- `src/compat/schema_cmd.rs` — experimental schema NOTE prints once before parse/help/error output on failures and after `begin_action` (so non-JSON notice precedes action output) on successful parses.
- `test/i18.rs` — added table-driven parser-rejected forms test (all reported drift forms: store bind/unregister `--yes`, schema validate `--verbose`, spec validate `--strict`, attached `--store=` for context/status/instructions, preset missing args, show/show `--type=spec`, new change `--initiative`, duplicate `--store`/`--json`, missing option arg, feedback usage), accepted parser forms test (`schema which a b`, `schema fork a b c` with notice-before-NOTE and hook tracking), and option-value test (`feedback msg --body --json` / `--body --help` run human path, keep body value, and still track). Replaced tautological `out.status.success() || code.is_some()` assertion with success + JSON object assertion.

### Installer join / B2 and non-blocking fixes

- `src/compat/version_check.rs` — added `InstallTarget::resolved_path(platform)` using host installer join semantics: POSIX literal `<dir>/<name>` concatenation followed by lexical absolute normalization; Windows path-combine append of child components without discarding base (rooted/drive/UNC-like names remain under `<dir>` after normalization). Collision safety, refusal `<target>` display, `samePath` PATH outcome, and default-name detection now use the resolved path/name; strict path-like names cannot bypass the running Engine/shim refusal. Added pure POSIX/Windows join unit test (`/pentapro`, `./../`, `D:\foo`, `C:foo`, UNC, `..`, UNC base).
- `test/i18.rs` — extended collision refusal test with leading-separator/dot-segment/sub/`..` and `/openspec` install names expecting exact resolved `<target>` and no installer spawn.
- `src/compat/network.rs` — bounded stderr reader (`MAX_STDERR_BYTES = 64 KiB`) sharing overflow kill/fail-closed handling; added `spawn_reader` cap/overflow unit test; `test/i18.rs` fake curl mode + overflow test asserting offline mapping and no hang.
- `src/compat/tips.rs` — simplified `tip_decision_for` to infallible `Option<&str>` detection (None retires; installer/metadata `Err` shows), retaining unit coverage; renamed `test/i18.rs` test to `completion_tip_retires_for_installed_engine_target_and_shows_on_installer_error`.
- `test/i18.rs` — added legacy migration integration tests (non-corresponding missing field does not trigger/migrate; corresponding missing field triggers and copies legacy `enabled:false`), adjusted existsSync absent-ancestor/non-directory wording.
- `test/parity.rs` — normalized relative locator tokens (`.`/`..`/`//`) before active-path rejection; added `./` and dot-segment active-path negative controls for evidence and review; added explicit pre-merge matrix-row total `376` assertion in I18 validator test and main parity preflight.
- `scripts/tests/test_capability_matrix.py` — locator normalization helper + active-path alias negative controls, explicit pre-merge `376` matrix-row assertions, updated release-notes assertions.
- `scripts/engine/capability_matrix.py` — release-notes Limits wording now `declared admin/telemetry and user-initiated endpoints and repository-preset Git operations` (removed "opt-in" characterization).

## Findings resolved

- **B1** — action hooks are driven solely from the real parser success boundary via `begin_action`; classifier removed; parser-rejected/help/unknown/usage/duplicate/attached forms produce zero notice/config/tip/network side effects; `__complete` skipped; option values named `--json`/`--help` follow parsed semantics; accepted parser forms hook; recognized post-parse failures still run post-action tip/flush preserving exit/output; native `pentapro` unhooked.
- **B2** — target path resolved with installer join semantics and used for collision/display/PATH/custom-name; leading/rooted path-like `OPENSPEC_INSTALL_NAME` cannot discard dir or bypass Engine/shim refusal.
- **N1** — corresponding-field trigger, non-corresponding-only no-trigger, partial-field legacy `enabled:false` behavior covered by unit + integration regressions.
- **N2** — existsSync absent non-directory ancestor missing/enabled vs existing invalid/non-object/unreadable disabled wording clarified in tests.
- **N3** — infallible detectShell/tip decision simplified; installer metadata `Err` shows tip and unit test coverage retained; test renamed.
- **N4** — normalized active-path locator rejection in Rust and Python parity tests with `./`/dot-segment negative controls.
- **N5** — release-notes wording updated and asserted without "opt-in".
- **N6** — tautological assertion replaced; explicit pre-merge `376` matrix-row assertions added.
- **Verifier notes** — stderr drain bounded with regression test; completion test naming cleaned; 376/470/482/388 counts asserted; acceptance-only baseline reference untouched for acceptance reconciliation.

## Checks actually executed (final snapshot)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | PASS (exit 0) |
| `cargo clippy --locked --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo check --locked --target x86_64-pc-windows-msvc --tests` | PASS (exit 0) |
| `cargo test --locked` | PASS (exit 0) — 29 suite/bin results, **1084 passed, 0 failed** (281 bin unit, 71 `test/i18.rs`, 9 `test/parity.rs`, existing suites) |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | PASS (exit 0) — 9 passed, 0 failed |
| `python3 -m unittest discover -s scripts/tests` | PASS (exit 0) — Ran 258 tests, OK (skipped=6) |
| `bash scripts/verify.sh` | PASS (exit 0) — plugin metadata, 946 Markdown/2658 links/27 version checks 0 issues, 66 inventory files, 20 eval cases, scripts/unit/node suites and diff check |
| `python3 -m py_compile test/differential.py` | PASS (exit 0) |
| `git diff --check` | PASS (clean) |
| `git diff -- Cargo.lock` | empty (unchanged) |

Isolated environment (`CARGO_NET_OFFLINE=true`, temp HOME/XDG, fake `curl`/`sh`/`which`/`gh`, PTY `script(1)` available); no live network used. Windows runtime not executed locally; Windows-target compile/clippy/check + pure join/runner unit tests only.

## Red/green observations (separate from final regression gates)

- Initial `cargo test --test i18` red: compile error `E0658 use of unstable library feature str_as_str` in the new collision-test helper (`engine_name.as_str()` on `&str`). Corrected to `unwrap_or(engine_name)`; `test/i18.rs` then **71 passed, 0 failed**.
- Initial full `cargo test --locked` red: `src/compat/integrations/cli.rs` referenced `crate::compat::telemetry` while `test/integrations.rs`/`test/i17.rs` include `integrations/mod.rs` via `#[path]` as a crate-root module (no `compat` module). Replaced with generic `cli_init_with(args, on_parsed)` and wired the binary hook in `main.rs`; full suite then green.
- Final regression gates above were rerun after all corrections; no remaining failures.

## Gaps and remaining risks

- No live outbound network, native Windows/macOS runtime, or upstream installer/GitHub/PostHog/`gh` availability was verified; deterministic fixtures/target compile remain the local evidence.
- Contract/overlay editorial notes from `spec-review-i18-04` (N-1, N-2, N-4, N-5, N-6, N-7: wording/status/overlay evidence updates) and acceptance-only baseline docs/ledger/archive reconciliation were intentionally not edited in this implementation batch; orchestrator/acceptance owns them.
- Independent re-verification/re-review, developer acceptance, consolidation, archival, commit/push and publication remain pending and outside this role's authority.

## PDSA summary

- **Plan:** Read authoritative updated contract/overlay/review/verify reports; replace classifier with parser-boundary hook lifecycle; fix installer join semantics and non-blocking notes; add table-driven regressions and rerun all local gates.
- **Do:** Implemented centralized lifecycle + handler-boundary calls, host-join resolution, stderr cap, tips simplification, migration/parity/tooling/test updates and report.
- **Study:** Two compile reds exposed an unstable `&str` call and the standalone `#[path]` integration-module boundary; both were corrected without changing tested behavior. Final all-gate run passed with 1084 tests.
- **Act:** Candidate is ready for orchestrator re-verification/re-review; no contract/overlay/run-record/baseline publication edits made.

## Lesson candidates (English)

- **Context:** Action-hook lifecycle in CLI compat layers. **Evidence:** Independent verification/review showed a hand-maintained classifier accepted syntax the real parsers rejected and scanned option values as flags, causing notice/config/network side effects on invalid commands; moving `begin_action` into each handler after full parse made table-driven rejected/accepted/option-value tests green with zero side effects on parse failures. **Cause confidence:** High. **Correction/result:** Single lifecycle state in telemetry initialized by `main`, begun only by real parser success, consumed after dispatch for tip/flush; classifier deleted. **Prevention:** Never approximate command grammar in a second parser; expose an explicit parser-success hook or shared grammar and test both rejected and accepted forms including option values equal to flag names. **Limits:** Semantics at the boundary between parse validation and handler validation still depend on each command's intended usage classification.
- **Context:** Source modules shared between binary and `#[path]` integration-test harnesses. **Evidence:** `src/compat/integrations/cli.rs` failed to compile as part of `test/integrations.rs` when it called `crate::compat::telemetry::begin_action`; the standalone module only has `std/serde` context. **Cause confidence:** High. **Correction/result:** Kept the module self-contained with `cli_init_with(args, impl FnOnce())` and injected the binary hook at dispatch; full suite green. **Prevention:** When a source module is documented/composed as standalone-compilable, avoid absolute crate paths to facade-only modules; use callback/parameter seams from the binary wiring. **Limits:** Requires updating call sites in binary dispatch (only `main.rs` here).
- **Context:** Installer target path safety checks. **Evidence:** `Path::join` discarded the base directory for rooted `OPENSPEC_INSTALL_NAME`, letting a path-like name bypass Engine/shim collision refusal and corrupt display/PATH comparisons; POSIX literal concat normalization and Windows path-combine append matched installer semantics and exact refusal tests. **Cause confidence:** High. **Correction/result:** Resolved path helper used for collision/display/PATH/default-name; path-like name cases refused before spawn. **Prevention:** Compute safety-check paths with the exact installer join/normalization semantics on each platform and never rely on library join behavior when it differs from the target shell/installer. **Limits:** Windows runtime not observed locally; pure unit tests cover join normalization and shall be confirmed by native Windows CI if claimed.
