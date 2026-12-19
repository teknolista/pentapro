# PRODUCTION — Collection, harness and script coverage review

## Development and runtime operations

- No runtime behavior, CLI, schema, dependency or installation procedure changes. `bash scripts/verify.sh` remains the collection gate; Cargo/Engine gates remain separate as documented in `AGENTS.md` and `skills/pentapro-engine/SKILL.md`.
- Generator test fixtures run entirely in temporary directories using Node and Git; they do not require the pinned OpenSpec checkout and do not write repository outputs.
- The ignored project-local installed collection is derived state under `.agents/` and `.opencode/`; refresh from canonical `skills/`, `plugin/`, and `skills/setup-pentapro/assets/agents/` after changes. Tracked `.github/agents` remains canonical source under version control. Preserve ignored host metadata customizations (exact OpenCode `model` values) and confirm `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .` returns `current` with expected `metadata_customized` flags.
- No migration/migration schema; rollback is a normal source revert for tracked files and re-sync of ignored installed copies. Historical evidence and frozen archived changes are preserved.

## Verification environment

- Linux local host with Rust/Cargo 1.100.1, Python 3.12.6, Node 26.15.1; hosted CI remains Linux/macOS/Windows for Engine workflow and Ubuntu Node 24 for collection workflow.
- Limits: synthetic generator tests validate local logic/refusals/identity recording, not live pinned-oracle regeneration; optional MCP SDK smoke remains environment-dependent; native cross-platform runtime is inherited from prior Engine evidence and not re-executed for this docs/test-only change.
