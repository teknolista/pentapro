# PRODUCTION — Harness review second pass

## Development and runtime operations

- No runtime behavior, CLI, schema, dependency or installation procedure changes. `bash scripts/verify.sh` remains the collection gate; Cargo gates remain separate as documented in `AGENTS.md` and `skills/pentapro-engine/SKILL.md`.
- Rollback is a normal source revert. Historical run records, archived changes and the lessons record's earlier entries are preserved; only new records are appended.
- The ignored project-local installation under `.agents/` and `.opencode/` is derived state; verify it remains synchronized (no canonical skill change in this maintenance).

## Verification environment

- Linux local host, Rust/Cargo 1.100.1, Python 3.12.6, Node 26.15.1, Git 2.56.1. The declared CI runtime family remains Rust 1.100.0, Python 3.12 and Node.js 24; local Rust 1.100.1 and Node 26.15.1 are recorded as local deltas.
- Limits: no native Windows/macOS runtime and no live host/model trial; hosted CI is observed after publication through the existing workflows.
