# PRODUCTION — operation, environment and compatibility

## Operating environment

- Local validation uses Linux x86_64 with Rust/Cargo 1.100.1, Python 3.12, Node.js 24; declared CI uses Rust 1.100.0 on Linux/macOS arm64/Windows x86_64. No runtime service, network, daemon, credential or host-global configuration is required by the change.
- Pro5 continues as the unreleased `1.1.0` source candidate. Existing installed `~/.local/bin` binaries are not automatically updated by this change; local verification may rebuild from source when needed. No GitHub release or installer artifact changes.
- Documentation now tells consumer projects that runtime-family usage errors honor `--json` with a schema_version 1 error object on stderr and exit 2, while `host check --json` keeps its documented raw helper-compatible result/error object. The docs index links the durable parity matrix for migration/history lookups.

## Compatibility and migration

- On-disk `run.json`, `events.jsonl`, receipt, plan/TDD, delivery and OpenSpec facade formats are unchanged. OpenSpec 2.4.1 output/behavior remains unchanged.
- Human-mode usage errors remain stderr + exit 2; JSON-mode usage errors change from plain text to the documented schema_version 1 JSON error envelope (intentional contract fix). Required-option paths listed in PROJECT move from `invalid_content`/exit 1 to `usage_error`/exit 2 (including `run init --objective`, `run save --input/--expect-version`); `events summary --input` moves from exit 1 plain text to `usage_error`/exit 2; audit no-command/unknown-command/missing-option/missing-`--run` usage paths move from exit 1 behavior to `usage_error`/exit 2; delivery-receipt usage vs validation failures are split as documented while validation keeps `invalid_content`/exit 2; audit operational JSON uses `audit_error`/exit 1 preserving human `Error:`/exit 1; quiz validation/publication failures and prototype validation/build failures use `invalid_content`/exit 1 in JSON mode while preserving human `error:`/exit 1. Existing success envelopes/raw `host check --json` shapes are unchanged. `receipt exec` child arguments after `--` remain untouched. Leading `--project` before `quiz`/`receipt`/`audit` is an explicit `usage_error`/exit 2; non-runtime routes (`compat`, `archive recover`, Clap) keep baseline behavior/output.
- Existing `docs/agents/runs` records, archived changes and lessons remain readable/frozen. New run evidence is additive under `docs/agents/runs/factory-review-reconciliation/`.
- No package inventory/version changes: plugin bundle `3.8.0`, skill versions, generated host metadata and local `.agents/skills` mirrors stay synchronized as-is.

## Operational verification and recovery

- Verification commands: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, Windows-target `cargo check --locked --tests --target x86_64-pc-windows-msvc`, Windows-target clippy, `cargo test --locked`, `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`, `bash scripts/verify.sh`, `python3 scripts/package_plugin.py --check`, `target/debug/pro5 host check --project . --templates skills/setup-pentapro/assets/agents --json`, mirror diff, CLI probe matrix, `git diff --check`, and a staged/untracked whitespace check (`git diff --cached --check` after staging or an equivalent verified untracked-file check) before shipper handoff.
- Publication via `factory-shipper` commits the reviewed snapshot to `origin/main` normally; the orchestrator then records actual CI observations in the run and publishes the bounded receipt-only closeout. If CI fails, inspect the failing target and correct under a new authorized increment rather than rewriting history.
- No rollback data migration is needed; source revert would restore previous CLI error text only.
