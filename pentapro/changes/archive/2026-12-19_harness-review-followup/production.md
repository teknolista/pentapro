# PRODUCTION — Harness review follow-up

## Development and runtime operations

- No runtime behavior, CLI, schema, dependency or installation procedure changes. `bash scripts/verify.sh` remains the collection gate; Cargo gates remain separate as documented in `AGENTS.md` and `skills/pentapro-engine/SKILL.md`.
- Rollback is a normal source revert. Historical run records and archived changes are preserved and never rewritten for this change.
- The ignored project-local installation under `.agents/` and `.opencode/` is derived state. Refresh it from canonical `skills/`, `plugin/` and `skills/setup-pentapro/assets/agents/` after authorized source changes while preserving local metadata customizations; tracked `.github/agents/` remains canonical source.

## Verification environment

- Linux local host, Rust/Cargo 1.100.x, Python 3.12.6, Node 26.15.1, Git. The declared CI runtime family remains Rust 1.100.0, Python 3.12 and Node.js 24; local Node 26.15.1 runs the collection Node tests (quiz workflow, OpenCode plugin) and the manual pinned-oracle replays, so it is recorded as a local delta against CI's Node 24.
- Pinned OpenSpec 2.4.1 oracle available locally at `/tmp/opencode/openspec-2.4.1` for manual replay checks only.
- Limits: no native Windows/macOS runtime, no live host/model trial and no network service is exercised. Hosted CI is observed through the repository's existing workflows after publication.
