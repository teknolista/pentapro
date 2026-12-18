# I18 implementation report — invocation `i18-impl-02`

- Run: `engine-i18-network-telemetry`; role: `factory-implementer`; task: T5 (`test/i18.rs`, existing suite isolation/superseded expectations, parity/tooling) and T6 local gates.
- Invocation: `i18-impl-02`; input snapshot: `11b226e374ec6193b6b5abf465419d48c3609e51fc006a0b4b53426a0730ee2d`; baseline HEAD: `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Contracts read before editing: all seven records under `pentapro/changes/openspec-network-telemetry/` and `parity-ledger-i18.json`, plus `impl-01.md`. Inspected source/tests/scripts before changes.
- Resulting working-tree source fingerprint (method: sorted modified/untracked files excluding `docs/agents/runs/`, SHA-256 over `relative-path\0bytes\0`): `9976dbf0c826f4d95657e8ab2284bb49e1ffd4eafb4ab63f36cf66361512805d` over 53 files. `Cargo.lock` unchanged; no commit, push, archive, run-record or event write performed.

## Files changed

New:

- `test/i18.rs` — 65 POSIX integration/unit tests with isolated HOME/XDG/fake `curl`/`sh`/`which`/`gh` fixtures and PTY (`script(1)`) coverage. Covers all I18-R1..R7 planned rows: exact telemetry opt-out/CI/config precedence and invalid/non-object/unreadable behavior; legacy spread migration including `enabled:false`/unknown keys/top-level extras/invalid-current in-memory/no-persist/safe persist/JSON silent migration; notice-once/failure-repeat/JSON deferral/noticeSeen gate/UUID/payload/curl hardening/timeout/no-retry/silent failures/ordered 0600 writes/warning-once/config fields; compat-only hooks/nested paths/JSON purity/`__complete`/help/raw-version/unknown-skip/failing-action flush; PTY completion tip gates/leading newline/flag-before-print/field order/retire/installed engine target/detect-error/unwritable-invalid config/standalone suppression; version check disabled/explicit gates/feed tags/order/dedup/unsafe/stopping-tag lower-latest/all-newer-404/exhausted/404-skip/3xx/other/timeout/oversize/missing curl/JSON-human key order/commands/PATH/quoting/no-npm; update dry-run/early `--json`/available Ok/Ok exit1/IntegrationError/offline/current/disabled/no-npm/no-rerun/no-tip; install validation/checkSource accepted+rejected/truthiness/target/missing-home/collision self+shim+symlink resolved `<target>`/POSIX runner argv+env inheritance/stdio/failure/success outcomes/PATH scan/custom name; feedback parser/title grapheme boundaries/body-metadata/URL ordering+encoding/fallback channels/success/gh probes/argv/label retry+note/non-label failure/retry exit/error fallback/no shell/file storage; dependency/test-target inventory. Windows runtime paths/runner/target are additionally covered by pure source unit tests and Windows-target checks.

Updated tests/tooling:

- `Cargo.toml` — only added `[[test]] name = "i18" / path = "test/i18.rs"`.
- Existing CLI suites (`test/cli.rs`, `test/compat.rs`, `test/config_profile.rs`, `test/completions.rs`, `test/version.rs`, `test/i13.rs`–`test/i17.rs`, `test/integrations.rs`, `test/store_mutate.rs`, `test/store_setup.rs`, `test/worksets.rs`, `test/workset_open.rs`, `test/view.rs`, `test/windows_journeys.rs`, `test/i8.rs`, `test/closeout.rs`, `test/delivery.rs`, `test/events.rs`, `test/plan.rs`, `test/receipts.rs`, `test/run_state.rs`, `test/tdd.rs`) — shared spawned-CLI and PTY helpers now isolate/suppress I18 side effects (`OPENSPEC_TELEMETRY=0`, `OPENSPEC_NO_UPDATE_CHECK=1`, `OPENSPEC_NO_COMPLETIONS=1`) while preserving explicit env overrides.
- `test/parity.rs` — I18 family prefix/rank 6, matrix/requirement regex/counts (12/7), `OVERLAY_I18_REL`/`I18_NAME`, full I18 overlay validator (exact 12 surface slugs/dispositions/decisions/supersedes set/locator rejection of active path), main preflight I18 overlay over 470-row base requiring merged I15/I16/I17 and no I15/I16/I17 overlays, merged base requires I18 owner rows, overlay-specific test early-returns when absent, supersedes allowlist includes I18, expanded negative controls (schema/version/commit/hash/owner/id/duplicate id+key/family/matrix/requirement/surface slug/kind/probe/evidence/missing+active review/disposition/decision/missing+wrong+duplicate supersedes/base version/count/overlay count) and probe runner env isolation.
- `test/compat.rs` — superseded `feedback_refuses_offline_without_side_effects` replaced with real parser error + deterministic missing-`gh` fallback assertion (exit 0, formatted warning/block/URL, project unchanged); no other assertions weakened.
- `test/version.rs` — superseded install offline-refusal expectation replaced with real invalid-version exact error, collision refusal against running Engine/sibling shim, and missing-home exact error before spawn (no network).
- `test/differential.py` — added `OPENSPEC_NO_COMPLETIONS=1` to `env_for` and `i4_env`; existing HOME/XDG/proxy/telemetry/update isolation preserved; no live network.
- `scripts/engine/capability_matrix.py` — I18 regex/family/third-column support/docstring; stale release-notes Limits line replaced with accurate no-daemon/model/declared-endpoint/repository-preset Git statement.
- `scripts/engine/merge_parity_overlay.py` — docstring lists I18 same-version 2.4.1 overlay merge.
- `scripts/tests/test_capability_matrix.py` — I18 matrix rows/third column, release-notes limit assertions, I18 overlay 12 rows/7 requirements over 470-row base -> 482 rows/388 matrix rows with 0 open/unresolved, negative coverage/row validation/mutated cases, active-path locator rejection, snapshot hash preservation.
- `scripts/tests/test_parity_merge.py` — I18 same-version merge/real 470+12->482 simulation/duplicate+wrong-version+overlap negatives.
- `pentapro/changes/openspec-network-telemetry/parity-ledger-i18.json` — human_review reasons updated from planned wording to evidence wording only; row count 12, requirements 7, mappings, dispositions, decisions and five supersedes unchanged.

Source fixes/unit tests (behavior preserving except the noted classification fix):

- `src/compat/telemetry.rs` — extracted testable pure path seams `read_current_telemetry_state_at`, `migrate_legacy_telemetry_from_paths`, `update_telemetry_config_at` (same behavior) and added unit tests for legacy spread/current precedence/enabled:false/triggerless/same-path/invalid-current in-memory+refusal/private ordered writes. Fixed `classify_action` so bare/unknown `store`/`workset` group invocations return `None` (usage/unknown failures skip hooks per I18-R2) and updated classification unit tests (`workset --json list` JSON inheritance retained).
- `src/compat/version_check.rs` — extracted pure `installer_script_name` and `installer_invocation` helpers used by `install_standalone`/`run_installer` (same runtime behavior) and added unit tests for exact POSIX/Windows runner argv/script name/env overrides/Windows target/LOCALAPPDATA fallback/truthiness/feed-tag unsafe filtering.
- `src/compat/network.rs`, `src/compat/feedback_cmd.rs`, `src/compat/config_cmd.rs` — unit tests added for PATH scan order/dedup/executable, samePath/realpath/potential, encoding/path compare, platform mapping/title/body/URL, telemetry/runtime config validation; no production behavior change in these files during T5.
- No dependency added; no Cargo.lock change; completion scripts/targets unchanged.

## Checks actually executed (final snapshot)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | PASS (exit 0) |
| `cargo clippy --locked --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo check --locked --target x86_64-pc-windows-msvc --tests` | PASS (exit 0) |
| `cargo test --locked` | PASS (exit 0) — 29 suite/bin results, 1075 passed, 0 failed (incl. 278 bin unit tests, 65 `test/i18.rs`, 9 `test/parity.rs`) |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | PASS (exit 0) — 9 passed, 0 failed |
| `python3 -m unittest discover -s scripts/tests` | PASS (exit 0) — Ran 258 tests, OK (skipped=6) |
| `bash scripts/verify.sh` | PASS (exit 0) — plugin metadata, 942 Markdown files/2658 links/27 version checks 0 issues, 66 inventory files, 20 eval cases, scripts/unit/node suites and diff check |
| `python3 -m py_compile test/differential.py` | PASS (exit 0) |
| `git diff --check` | PASS (exit 0) |
| `git diff -- Cargo.lock` | empty (unchanged) |

## Red/green observations separated from later regression runs

- Initial T5 red: `test/i18.rs` had 54 pass / 10 fail — PTY helper supplied default env after `env_remove` list (support::Pty applies removals last, so telemetry/tip suppression was dropped), unsupported-shell PTY used missing `/bin/tcsh` as `script(1)` shell, one raw key-order check used sorted `serde_json` map, empty-body comparison included differing timestamps, one curl count expected 4 vs actual 6, failing-action stderr assertion was too strict, and a parity negative control asserted `open_ids` instead of `missing_refs`. All corrected without weakening assertions; `test/i18.rs` then 65/65 green.
- Source unit red: `same_path_with_platform` missing-child test expectation was wrong for non-existent lexical fallback (existing file + potential ancestor semantics are separate); corrected test to use existing file for realpath and potential resolver for missing child.
- Clippy red: two style findings in `test/i18.rs` (complex type alias, needless `format!`); fixed.
- Final regression gates above were run after all fixes; no failures.

## Gaps and remaining risks

- No live outbound network was used. Fake `curl`/`sh`/`which`/`gh` fixtures and isolated temp HOME/XDG verified transport arguments, payloads, status/timeout/oversize/silent failure, installer argv/env/stdio and feedback flows; remote GitHub/PostHog/`gh`/installer availability and upstream installer internals remain unverified per `proof.md`.
- Windows runtime was not executed locally; Windows target compile/clippy/check-tests and pure unit tests cover Windows target/quoting/runner/target rules. POSIX PTY tests require `script(1)` (available in this run; no skips in `i18`).
- Timeout tests use short real deadlines against fake sleeping curl (about 1–1.5s each), not live services.
- Active I18 overlay remains unmerged and baseline docs/ledger/archive/run records were untouched pending independent verification, developer acceptance, consolidation and archival.

## PDSA summary

- **Plan:** Read all authoritative contract records/overlay and impl-01 report; add deterministic isolated integration/unit coverage for all I18 rows; update shared test isolation/superseded expectations; update parity/capability/merge tooling and tests; run all local gates.
- **Do:** Implemented `test/i18.rs`, isolation updates across existing suites/differential/parity probes, parity/script/tooling updates, focused source test seams/tests and the store/workset hook-classification fix; updated overlay reasons only.
- **Study:** Red runs exposed test-helper ordering (PTY env removals), script-shell fixture choice, assertion precision, and one source contract defect (bare/unknown store/workset group failures were classified as actions); corrected each within role scope and re-ran affected suites, then all final gates.
- **Act:** All final local gates pass with exact counts above; remaining risks are the declared POSIX/runtime-only evidence limits and pending verifier/reviewer/developer acceptance.

## Lesson candidates (English)

- **Context:** Test helper wrapping `script(1)`/PTY in `tests`. **Evidence:** `test/support/mod.rs` stores removals separately and applies them after all envs inside `run()`, so `.env_remove(X)` plus `.env(X, value)` removes `X` regardless of call order; initial `test/i18.rs` PTY runs lost `OPENSPEC_TELEMETRY=0`/suppression and emitted notices. **Cause confidence:** High (observed failure + helper source). **Correction/result:** Use non-empty defaults via `.env` for host-conflicting variables and reserve removals for variables callers never re-set; PTY tests green. **Prevention:** Test helpers that accumulate env operations should document/apply ordering explicitly or use a single map where setting a key cancels removal. **Limits:** Only affects helper-based PTY spawning, not the production binary.
- **Context:** PTY shell-detection tests using `script -qec` with `SHELL` set to an unsupported, non-installed path. **Evidence:** Setting `SHELL=/bin/tcsh` made `script(1)` fail to execute the shell command before the Engine ran (`script: failed to execute /bin/tcsh`). **Cause confidence:** High. **Correction/result:** Use an installed shell that the Engine does not support (`/bin/sh`) for unsupported-shell detection, and remove `SHELL` for undetected; tests green. **Prevention:** When testing app-level shell detection under `script(1)`, remember `script` itself honors `SHELL`; choose an executable shell that is unsupported by the app rather than a missing binary. **Limits:** Depends on util-linux `script` behavior and host `/bin/sh`.
- **Context:** Compat action-hook classification for command groups with group-failure handlers. **Evidence:** `classify_store`/`classify_workset` returned `Some` for bare/unknown group invocations even though dispatch returns an error usage/group failure; I18-R2 requires unknown/usage parse failures to skip hooks. **Cause confidence:** High (contract + source/test observation). **Correction/result:** Return `None` for bare/unknown group subcommands, retain valid nested/group-JSON paths; unit and integration hook-isolation tests pass. **Prevention:** Map action hooks only to syntactically recognized subcommands whose handler is reached, and test bare/unknown group tokens alongside help/parse failures. **Limits:** Some other recognized commands intentionally classify before handler-level validation (e.g. `update --json`) to preserve the declared failing-action adaptation.
