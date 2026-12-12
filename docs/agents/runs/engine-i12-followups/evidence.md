# I12 follow-ups — evidence

Maintenance run closing the four items recorded after the I12 documentation synchronization. No Engine behavior, CLI, journal or dependency change.

## Changes

- **Android evaluation briefs.** Authored matching/ambiguous/nonmatching scenarios with false-success controls for `android-background`, `android-data-layer`, `android-di-koin`, `android-error-handling`, `android-integration-testing`, `android-ui-testing` and `android-unit-testing`. `android-module-structure` already had a brief; an earlier draft overwrote it and was restored byte-identically, so that package keeps version 1.4.1. `technical-research` also gained a brief, and the inherited `behavior-testing` row was corrected to its existing brief. Patch versions for the eight changed packages and plugin 3.6.5; `docs/reference/evaluation-coverage.md` now records a brief for all 27 packages.
- **Lesson-schema policy.** `docs/agents/lessons-learned.md` now states the frozen boundary: `LL-001`–`LL-030` are historical, `LL-031` onward must use the current schema, legacy checker findings are informational, and supersession uses a new entry instead of rewriting history.
- **Host discovery evidence.** `docs/reference/host-readiness-checklist.md` records 2026-12-11 read-only probes: GitHub Copilot CLI 1.0.124 listed 27/27 project skills; OpenCode 2.5.1 and Antigravity CLI 1.5.28 listed all six factory roles. Codex, Claude Code and Cursor were not installed. `README.md` states that scoped status instead of "revalidation pending".
- **Windows journey timeout.** In `test/windows_journeys.rs`, the positive control no longer sleeps for 12 s before writing its markers (timeout raised 30 → 60 s). The negative case keeps the 12 s delayed marker, so the termination property is unchanged; the change removes the slow-runner timeout that failed the CI rerun on 2026-12-11 (source was byte-identical to the commit that passed).
- **Installed collection.** `.agents/skills` and `.agents/plugin` refreshed from source; 12/12 OpenCode and Antigravity profiles current.

## Commands actually executed

| Command | Result |
| --- | --- |
| `bash scripts/verify.sh` | exit 0 — 778 Markdown, 2537 local links/anchors, 27 version checks, 0 issues; Python 223 OK (1 skip); 14/26/15 helper suites; Node 27 + 4 |
| `python3 scripts/package_plugin.py --check` | exit 0 |
| `python3 scripts/validate_collection.py` | exit 0, 0 issues |
| `python3 scripts/check_script_inventory.py` | exit 0, 61 files |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo check --tests` / `clippy --all-targets` for `x86_64-pc-windows-msvc` | exit 0 |
| `cargo test --locked` | 678 passed, 0 failed, 0 ignored |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0 |
| `copilot skill list` / `opencode debug agents` / `agy agent` | 27/27 skills; 6/6 roles; 6/6 roles |
| `check_agent_profiles.py --host opencode --host antigravity` | current 12/12 |

## Limits

The Android briefs are authored scenarios, not executed model trials. The Windows timeout change is validated by compilation and the Linux suite locally; the Windows journey itself runs only in CI, which is observed after the push. Host probes establish discovery on the named versions only, not model behavior or permissions.
