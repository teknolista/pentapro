# PRODUCTION · Change: factory-determinism-followup

## Installation and operation

- No runtime installation format, service, daemon, hook or dependency changes. `pro5` remains version `1.1.0` source; no tag, release asset or installer channel changes.
- Existing projects adopt updated skills through the normal collection installation/update route and Pro5 1.1.0 source binary; the ignored project-local `.agents/` and `.opencode/` mirrors in this checkout are refreshed locally while preserving existing local OpenCode model metadata. Frozen run records and archived changes are not migrated.
- `pro5 audit report --run <id>` remains read-only and works from project subdirectories by walking up to `docs/agents/runs`; invalid IDs or unsafe/symlinked paths now fail before reading. No record/event/metrics schema migration is required.
- `package_plugin.py --output` now requires distribution-eligible skill content in the Git index (tracked/staged) and refuses untracked non-ignored skill files; remove or stage local drafts before exporting. Ignored local installs/secrets remain excluded.
- Installer behavior is unchanged; only its test harness gains deterministic host detection stubs so local non-x86_64 hosts can run functional fixtures.

## Compatibility and recovery

- Format-v1 run records, events, receipts, six-file change records and native lifecycle remain unchanged and usable without Pro5 through documented fallback. Pro5 remains the standard route for applicable deterministic operations when available; missing/incompatible binaries require preserving inputs and reporting unavailable automatic checks.
- Rollback is ordinary Git revert of the change; no persistent migration or automatic rollback is introduced. Any failed local mirror/local-binary refresh is recoverable from the recorded source snapshot and previous binary.

## Verification and limits

- Deterministic evidence: Rust fmt/clippy/test/parity/Windows-target checks, focused audit/i15 tests, Python/Node collection verification, packaging/inventory/installer tests, skill/profile/mirror checks and independent verification/review.
- Limits: native Windows/macOS runtime is hosted CI only; no live model/host behavioral trial, no measured token/request benchmark, no release/tag authority and no historical record rewrite.
