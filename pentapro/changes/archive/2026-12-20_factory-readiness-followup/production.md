# PRODUCTION · Change

## Installation and deployment effect

- This change updates repository-maintained scripts, Rust CLI source, skill instructions, tests and documentation. It does not create a release, tag, package upload, consumer deployment or host-global configuration.
- After this change, Pro5 `1.1.0` remains a source candidate distributed by the existing source-build path (`cargo install --path . --locked`) and local rebuild/install; the published Linux test installer continues to deliver `v1.0.0-test.1` until a separately authorized release.
- After this change, README warns before the installer command that the published test release is `1.0.0` and that current runtime commands require the source build. Existing users of the test installer are unaffected; no automatic upgrade occurs.
- Existing v1 `run.json`, events, receipts, change records and lessons need no migration.
- Generated plugin metadata and the plugin bundle version advance to `3.8.2`; `package_plugin.py --sync/--check` owns generated manifests/catalog. Ignored project-local mirrors are refreshed without overwriting local OpenCode model metadata.

## Runtime behavior changes (intended and verified during this change)

- `capture_integrations_assets.py`: commit check runs before side effects for all invocations; output is staged and replaced with backup/restore on publish or record-write failure; temporary staging directories are cleaned.
- `pro5` CLI: root help adds missing family lines; host metadata accepts `subagent`; stdout/stderr print failure exits 1 with `io_error` instead of panic 101. Normal successful/error output schemas and exit classes remain unchanged.
- No file formats, command semantics, dependencies or platform support boundaries change.

## Compatibility, recovery and limits

- Recovery for code/docs edits is an ordinary reviewed revert/patch; generated assets remain protected by the Rust manifest tests and newly added capture tests.
- Windows/macOS runtime evidence remains hosted CI; Linux `/dev/full` output test is platform-gated. Panic boundary behavior on broken pipes matches documented exit-1 operational class.
- Local Pro5 reinstall uses `cargo build --release --locked` and `cargo install --path . --locked --root "$HOME/.local" --force --no-track`, comparing SHA-256 to fresh `target/release/{pro5,openspec}` and checking pre-existing Cargo metadata untouched.
- Manual pinned-oracle replay, network operations and live host/model trials remain unexecuted/declared; README states the exact source/published version distinction.
- Published release channel, signatures, macOS/Windows installers and GA remain unchanged future scope.
