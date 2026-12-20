# PRODUCTION · Change

Baseline operating contract remains in [PRODUCTION](../../../production/operations.md). This change affects distribution metadata and local developer tooling, not deployed services or consumer runtime behavior.

## Operations and compatibility

- Setup PentaPRO package version advances to `2.11.1`; plugin bundle advances to `3.8.1`. Existing consumers see changes only after an authorized setup rerun or plugin/copy update; existing project instructions, historical records and custom role metadata remain preserved.
- Generated distribution metadata (`.codex-plugin/plugin.json`, `.antigravity-plugin/plugin.json`, `package.json`, `.github/plugin/marketplace.json`, `.claude-plugin/marketplace.json`, `plugin/catalog.json`) is synchronized with `scripts/package_plugin.py --sync`; no new skill or package is added.
- Project-local ignored derived state is refreshed from canonical source: `.agents/skills/`, `.agents/plugin/`, `.github/agents/`, `.agents/agents/` and `.opencode/agents/` (preserving the three existing OpenCode `model` overrides). No user-global configuration, hook, registry or permission is changed.
- Local Pro5 installation uses `cargo build --release --locked` plus `cargo install --path . --locked --root "$HOME/.local" --force --no-track` from the verified checkout, updating `~/.local/bin/pro5` and `~/.local/bin/openspec` only (pre-existing `.crates2.json`/`.crates.toml` metadata remains untouched). Pre-refresh and post-refresh SHA-256 hashes are recorded; post-refresh hashes must equal the freshly rebuilt `target/release/pro5` and `target/release/openspec`. Verification also covers `pro5 --version` = `pro5 1.1.0`, `openspec --version` = `2.4.1`, `pro5 compat openspec --version` = `2.4.1`, and `pro5 --help` exit 0.
- Rollback is ordinary source revert plus reinstall/refresh from the previous verified source/binary; no data migration is needed and no v1 record format changes. No tag, GitHub release, merge, deployment or package-manager publication is performed.
