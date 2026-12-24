# Contributing to PentaPRO

PentaPRO is a collection of reusable agent skills, factory role templates and the Pro5 deterministic utility. Contributions should preserve standalone package portability, explicit authority, evidence-based verification and existing user customizations.

## Before opening a change or pull request

1. Read [AGENTS.md](AGENTS.md), the [README](README.md), the [routing map](docs/reference/SKILL-ROUTING.md) and the relevant skill package. Inspect whether a newer decision or active change already owns the topic.
2. Keep one owner per workflow. Update the owning `SKILL.md`/reference/template and its evaluation scenarios instead of creating a duplicate skill. Add or update deterministic tests when behavior or metadata changes; do not weaken existing tests to obtain a pass.
3. Preserve frozen historical run records and archived changes. Add a new dated record/lesson or successor change instead of rewriting history. Keep credentials, private data and unnecessary personal data out of commits.

## Local verification

Use a POSIX environment with Git, Python 3.12+, Node.js 24 and (for Pro5 changes) Rust 1.100.0 with Cargo. Install maintenance dependencies in a suitable environment with `python3 -m pip install -r scripts/requirements-validation.txt` (do not install project dependencies globally just for validation). Then run:

```sh
bash scripts/verify.sh
```

For changes under `src/`, `test/`, `scripts/engine/`, `Cargo.toml` or workflows, also run the Pro5 gates documented in [skills/pentapro-engine/SKILL.md](skills/pentapro-engine/SKILL.md): `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` and applicable Windows-target checks. Report what actually ran and any unavailable environment checks; structural checks are not host or model trials.

## Reporting and release authority

Report security issues as described in [SECURITY.md](SECURITY.md). Commit, push, pull-request, tag/release, merge and deployment actions require the authority stated in the task or project policy; a passing test suite does not grant release authority.
