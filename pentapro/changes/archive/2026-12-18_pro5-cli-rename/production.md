# PRODUCTION — Pro5 CLI rename

## Installation and runtime

- `cargo build --locked` now produces `target/debug/pro5` (and `target/debug/openspec` shim); `cargo build --release --locked` produces `target/release/pro5` (`.exe` on Windows) beside `openspec`.
- `cargo install --path . --locked` installs `pro5` and `openspec` from the same directory. Keep them together so `openspec` can find sibling `pro5`.
- Existing projects need no migration: `pentapro/`, `.pentapro-engine.lock`, `.pentapro/` transaction data and all record formats are unchanged. Invocations must use `pro5`; the package no longer builds an old executable target. A stale `~/.cargo/bin/pentapro` from an earlier install is not removed by `cargo install` and can shadow expectations only when explicitly invoked; remove it manually if present. Old completion files (`_pentapro`, bash `pentapro`, `pentapro.fish`, `PentaproCompletion.ps1`) are not deleted by the new uninstall target; remove them manually if present.
- The `openspec` shim keeps forwarding to `compat openspec` and reports `2.4.1` for its raw version; only its sibling lookup and error text name `pro5`/Pro5.
- Release tooling and CI smoke now use `pro5` artifact paths, checksum names and version output. Release/tag/publish actions remain separately authorized.

## Compatibility and support

- Skill ID `pentapro-engine`, project/plugin `pentapro`, `pentapro/` directory, `openspec` shim and compat namespace are unchanged; skill/plugin versions advance for documentation/metadata only (`pentapro-engine` 1.5.0, plugin 3.6.12).
- Scripts or aliases still calling `pentapro` receive command-not-found only where no stale old binary remains; update them to `pro5`. No automatic alias, symlink or migration is provided.
- If `openspec` reports it cannot locate its sibling (error explicitly names `pro5`/Pro5), verify `pro5` sits in the same directory and has execute permission.
- If a consumer has local installed copies of skills, resynchronize from source after acceptance; existing project records and customizations are preserved.
- Rollback is a normal code/docs revert; no persisted data migration is involved. Reinstalling an older release would restore the old binary name.

## Operational limits

- Generated capability-matrix/release-notes headings remain “PentaPRO Engine” until a separate authorized renderer/history update, because historical run artifacts are byte-checked by `scripts/tests/test_capability_matrix.py`; this is an explicit documentation limit, not an executable-name omission.
- Local Linux verification plus Windows-target compile/lint checks where available; native macOS/Windows runtime depends on CI. Historical run/archive records intentionally keep the old `pentapro` name. Existing `.pentapro*` state paths and `PENTAPRO_*` environment variables remain unchanged.
