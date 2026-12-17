# I17 correction batch implementation report i17-impl-03

- Run: `engine-i17-global-skills`, invocation `i17-impl-03`, record_version 11, input snapshot `afe496606dc993f3184ef0487c534f7d9e760c4714bb627ab5892b6f589e7cc9`.
- Agent: factory-implementer. Contract: active `pentapro/changes/openspec-global-skills/{change,product,project,production,proof,process,oracle-matrix}.md` against pinned OpenSpec 2.4.1 / skills 1.9.1. Findings source: `verify-i17-02.md`, `review-i17-02.md`.

## Findings fixed

- **B-02-1 / B-R1 legacy-tool upgrade onboarding:** `update.rs` now records every successfully set-up selected legacy tool in `newly_configured` unconditionally (removed `dry_run || force || can_prompt` gate), adds `newly_configured_tools.is_empty()` to the `!force && tools_to_update.is_empty()` up-to-date early return, and emits pinned `No additional refresh needed after legacy migration.` when `!force`, no tools need updating and newly configured tools exist. Onboarding (`Getting started:` / `Learn more:`) now runs for both noninteractive auto-clean and interactive-approved cleanup. Added regression tests for released `.cursor/commands/openspec-proposal.md` auto-clean with no configured tools and PTY interactive approved cleanup with configured claude plus edited cursor, asserting onboarding, pinned line and no `All ... up to date` branch.
- **B-R2 former-folder containment:** `skills.rs` now treats only linked target-path containment failures as tool failures (`Path is outside the allowed directory: ...`); an escaping `<skillsDir>/skills` former folder is caught and silently skips legacy handling like pinned `shared-skill-install.ts`, without failing the tool. Added `github-copilot` `.github/skills -> outside` fixture proving `update --force` succeeds and preserves pinned behavior/outside bytes, plus linked-target containment refusal with no project/config mutation.
- **B-R3 invalid/truthy saved global `skillsScope`:** `global_skills.rs` replaces the string-only helper with parsed JSON-value truthiness (`null`/`false`/`0`/`""` falsy fall through; any truthy value resolves from saved scope; only exact `"global"` chooses global and other truthy values resolve project). `init.rs` uses the enum result. Added tests for saved `"bogus"`, `true`, `1`, `[]`, `{}` (project setup, no global files/lock, config bytes preserved), falsy `null`/`false`/`0`/`""` (default global), and saved `"global"`.
- **Both-fail payload:** replaced the empty-display-name both-fail scenario with a real failed `Codex` project tool failure plus global lock error; asserts exact `OpenSpec update failed for: Codex\nCould not update the skills for this machine: ...` stderr payload and exit 1.
- **Scoped non-blocking fixes:** added interactive legacy multi-select PTY test (title, choices, numeric toggle, filter/search reindex, `none` -> `Skipping tool setup.`, EOF `prompt_eof` preserving files); PTY switch hosted-Copilot accept/decline/EOF/Ctrl-C cancel test (no writes on decline/EOF/cancel); cloud-file unlink rollback failure test (first removed cloud file restored, config/project/global state preserved); released `openspec/AGENTS.md` auto-clean test; extend-mode init profile-migration guard tests for malformed and unreadable global config; strengthened before/after-generation migration timing test with antigravity `.agent` after-generation dry-run deletion; fixed weak assertions/comments (`globalDirectories` unique ids + cursor exclusion, AstrBot directory-only detection); aligned `sanitize_skill_name` to pinned lowercase/collapse/trim/255/fallback rules with focused unit tests (13 names unchanged); Windows `process_running` captures `GetLastError` before `CloseHandle`; Unix `process_running` rejects `0` and pids `> i32::MAX` before `kill(2)` with unit tests; added direct I17 parity negative controls for wrong base/overlay `schema_version` and validator check.

## Changed files (this batch)

- `src/compat/integrations/update.rs`
- `src/compat/integrations/skills.rs`
- `src/compat/integrations/global_skills.rs`
- `src/compat/integrations/init.rs`
- `test/parity.rs`
- `test/support/mod.rs`
- `test/i17.rs`
- `docs/agents/runs/engine-i17-global-skills/impl-03.md`

No acceptance-only baseline docs, proof/process docs, archive/baseline ledger, `run.json`/`events.jsonl`, or prior reports edited. `Cargo.lock` unchanged; `Cargo.toml` still adds only `[[test]] i17`.

## Checks actually executed

- `cargo fmt --all --check` — passed.
- `git diff --check` — clean.
- `python3 -m py_compile test/differential.py` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` — passed.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` — passed.
- `cargo check --locked --target x86_64-pc-windows-msvc --tests` — passed.
- `cargo test --locked` — all 28 test binaries passed (0 failed); key counts: unit 249, `i17` 109, `integrations` 127, `i14` 73, `i15` 24, `i16` 20, `parity` 8, `i8` 41, `compat` 48, `cli` 12, `closeout` 43.
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` — 8 passed.
- `python3 -m unittest discover -s scripts/tests` — 250 tests OK (4 skipped).
- `bash scripts/verify.sh` — exit 0 (collection validation, script unittest/Node suites, whitespace check).
- `python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-verify-20261216/bin/openspec.js "$(command -v node)"` — exit 2: `oracle identity preflight failed: built oracle dist/cli/index.js is missing or unsafe` (pinned oracle build absent; differential comparison unavailable).
- Cargo.lock diff empty; Cargo.toml diff only `[[test]] i17`.

## Limitations / notes

- Full differential comparison not executed because the pinned oracle `dist/cli/index.js` is absent.
- Native Windows/macOS runtime not executed locally; Windows target verified by clippy/check-tests only.
- PTY tests executed locally (`script` available); skip branch retained if unavailable.
- No commit, push, archive, baseline docs/ledger reconciliation, run-record or event edits by implementer.

## PDSA

- **Plan:** correct the three blocking findings against pinned sources, add focused regression/PTY coverage for reviewed gaps, then rerun all affected gates.
- **Do:** implemented source/test corrections in bounded scope; added seven new integration tests plus a sanitize unit test and strengthened existing assertions and parity/unit tests.
- **Study:** full local suite, strict parity, scripts, verify.sh and Windows-target compilation passed; differential remained unavailable due missing oracle build. PTY flows exercised actual switch confirmations and legacy multi-select.
- **Act:** no corrective retry needed beyond the initial clippy borrow fix; no new reusable lesson identified (`No new lesson identified`).
