# I17 correction batch implementation report i17-impl-02

- Run: `engine-i17-global-skills`, invocation `i17-impl-02`, tasks I17-T3..T8 correction batch. Agent: factory-implementer.
- Contract: active I17 `change.md`, five pillars, `oracle-matrix.md`; input findings from `verify-i17-01.md` and `review-i17-01.md`.

## Findings fixed

- **B1 (R6) after-generation migrations:** Added pinned `MigrationTiming` split (`kimi`/`devin` before generation; `codex` `.codex → .agents` and `antigravity` `.agent → .agents` after generation) in `legacy.rs`; migrated only `SKILL.md`/managed files with pinned path containment, redundant-copy classification (raw equality, Codex/generic dual-reference equivalence, released fingerprints), divergent-copy keep and exact kept-in-place notices; before-generation runs before generation; after-generation runs after replacement skills for generated/refreshed/upgraded tools and shared-root stragglers in update (real and recorder dry-run planned view), and after generated project skills in init; upgrade helper applies after-generation moves and skips failed tools. Added regressions for custom `.codex` preservation on `update --force`, dry-run move/deletion planning, init project-scope generation, upgrade path, and antigravity divergent/redundant handling.
- **B2 (R1/R2 platform):** Windows link creation now builds a real NTFS junction reparse point to the absolute target via `CreateFileW`/`DeviceIoControl(FSCTL_SET_REPARSE_POINT)` (no privileged `symlink_dir`, no new crate); Windows process liveness queries `OpenProcess` + `GetExitCodeProcess` with conservative error handling. Added `#[cfg(windows)]` junction/liveness unit test and `#[cfg(unix)]` liveness test; Windows target compile/clippy verified locally; native Windows execution unavailable locally.
- **B3 (R4):** Shared installer validates per-tool target/former skill directories with pinned `assertPathWithin` semantics and collects `ToolFailure`s (including empty-workflow path); `remove_project_skills` check-only and cleanup paths inspect/propagate all installer failures before global install/project mutation. Added escaping tool-dir fixture proving refusal before mutation.
- **B4 (R4):** `--language` applicability validation moved after pointer classification and before scope resolution/global setup/project legacy cleanup, matching pinned ordering. Added global mismatch/no-mutation, project mismatch/released-legacy preservation, matching project/global config, and no-config tests.
- **B5 (R4/R5):** Added shared `global_config_is_unreadable` guard; init-move, init extend migration, and update profile migration skip unreadable/unparseable/non-object configs and leave bytes untouched (no `[]` → `{}` rewrite); valid maps still migrate preserving fields. Tests cover malformed, array/scalar/null roots, unreadable permissions, dry-run no write, and valid map preservation.
- **B6 (R1/R3):** Added exact Codex predicate helper `codexHome = trimmed CODEX_HOME || home/.codex; exists(codexHome) || exists("/etc/codex")` with injected `/etc/codex` path for deterministic tests; removed home fallback when custom `CODEX_HOME` set. Added blank/custom/missing/`/etc/codex` and cwd-sensitive `detectInstalledAgents` tests.
- **Non-blocking:** Added exhaustive 79-agent table/order/skills-dir/global-dir/universal/read-canonical/env-override test; extend-mode move/profile-migration test; strengthened weak CODEX_HOME and both-fail assertions; explicit PTY SKIP lines when `script` unavailable; env isolation for `SARVAM_HOME`/`FLATPAK_XDG_CONFIG_HOME` in `test/differential.py` and `test/i17.rs` fixtures; lossy UTF-8 decoding for global prompts with invalid-UTF-8 preserved/reported test; updated stale `init.rs`/`mod.rs` global-scope comments; added display-name failure mapping unit test.

## Changed files (this batch)

- `src/compat/integrations/legacy.rs`
- `src/compat/integrations/update.rs`
- `src/compat/integrations/init.rs`
- `src/compat/integrations/skills.rs`
- `src/compat/integrations/global_skills.rs`
- `src/compat/integrations/mod.rs`
- `test/i17.rs`
- `test/differential.py`
- `docs/agents/runs/engine-i17-global-skills/impl-02.md`

No acceptance-only baseline docs, archive/baseline ledger, `run.json`/`events.jsonl`, or prior reports edited. `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i17`.

## Checks actually executed

- `cargo fmt --all --check` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` — passed.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` — passed.
- `cargo check --locked --target x86_64-pc-windows-msvc --tests` — passed.
- `cargo test --locked` — exit 0; unit 248, i17 101, integrations 126, i14 73, i15 24, i16 20, parity 8, etc.; total all binaries passed.
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` — 8 passed.
- `python3 -m unittest discover -s scripts/tests` — 250 tests OK (4 skipped).
- `bash scripts/verify.sh` — exit 0.
- `git diff --check` — clean.
- `python3 -m py_compile test/differential.py` — passed.
- `python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-verify-20261216/bin/openspec.js "$(command -v node)"` — exit 2: `oracle identity preflight failed: built oracle dist/cli/index.js is missing or unsafe`.

## Limitations / unavailable checks

- Full differential oracle comparison not executed; pinned oracle dist/cli/index.js is absent.
- Native Windows runtime execution unavailable in local Linux environment; Windows junction/liveness verified by compile/clippy/test compilation only.
- No commit, push, archive, baseline docs/ledger reconciliation, or run-record edits by implementer.
