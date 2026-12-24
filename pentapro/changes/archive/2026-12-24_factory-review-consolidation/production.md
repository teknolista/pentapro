# PRODUCTION · Change: factory-review-consolidation

## Installation, operation, compatibility and recovery

- **Pro5 source `1.1.1`:** Build with `cargo build --release --locked`, test with `cargo test --locked`, and install locally with `cargo install --path . --locked --root "$HOME/.local" --force --no-track`. The sibling `openspec` shim remains `2.4.1`. No data/config migration is required; v1 records/receipts remain readable. Recovery is reinstalling the prior binary or reverting source.
- **Published distribution:** Latest published release remains `v1.1.0` (Linux x86_64 glibc, checksums only) and `v1.0.0-test.1` remains immutable. `1.1.1` is source-only pending separate tag/release authority; README installer warning and roadmap/parity explain this. No release workflow is triggered by this change.
- **OpenCode roles:** After refreshing `.opencode/agents`, read-only roles deny host `edit`/write/patch via frontmatter `permission: edit: deny` on OpenCode v2.6.7 (legacy top-level mapping; re-probe after host version change); `read` and shell remain for inspection/checks; model metadata for implementer/verifier/shipper is preserved. Hosts without equivalent template permission retain instruction-level role boundaries (documented). Existing projects adopt via setup rerun/merge preserving custom metadata; rollback is restoring prior profile files.
- **Collection/plugin:** Bundle advances to `3.11.0`; generated host metadata, catalog, README catalog, distribution history and plugin files synchronized. Ignored local mirrors `.agents/skills`, `.agents/plugin`, `.agents/agents`, `.opencode/agents` refreshed from canonical sources without committing ignored copies. Existing installs update via skills CLI/plugin/setup rerun; rollback is previous package version.
- **CI:** `validate.yml` full lane now fails when the just-built Pro5 cannot execute `host check`; receipt-only lane unchanged. `engine.yml` expected-version assertions and predecessor rewrite patterns expect `pro5 1.1.1` and build a temporary `0.9.0` predecessor for install/rollback coverage. Hosted CI observation after push is recorded externally/run record.
- **Documentation:** New `SECURITY.md` (GitHub security advisory/issue reporting route; no invented private contact), `CONTRIBUTING.md`, `.editorconfig`; README update is documentation only. Archive provenance note/summary replacement affects archived inputs content only; frozen records remain unchanged.
- **Metrics/closeout operation:** Run-local `metrics.jsonl` is written before the primary commit and included in that commit; receipt-only closeout changes only existing `run.json`/`events.jsonl` in the selected run. Post-delivery retrospective is read-only and does not write tracked files or invoke `metrics record`.
- **Rollback:** Ordinary source/doc/metadata revert restores behavior; local collection/binary refresh can be repeated from accepted source or reverted to published `v1.1.0`.

## Limitations

- No tag/release, signing, installer or platform expansion is delivered.
- Local runtime verification is Linux x86_64; Windows/macOS runtime evidence remains hosted CI/external, Windows-target local checks compile/lint only if toolchain target available.
- OpenCode permissions protect file-edit tools for read-only roles on the probed host version but do not sandbox shell execution; host permissions remain advisory in other hosts.
- Model/host behavioral trials, pinned-oracle differential replay and optional MCP SDK smoke remain external/limited.
