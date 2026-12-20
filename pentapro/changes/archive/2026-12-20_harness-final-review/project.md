# PROJECT · Change

Baseline architecture and accepted boundaries are preserved from [PROJECT](../../../project/architecture.md). This change touches developer guidance, test coverage, metadata and local derived installations only.

## Findings and design decisions

- **Baseline findings (2026-12-20):**
  - `scripts/tests/test_agent_profiles.py` was removed by `factory-pro5-convergence`; remaining tests exercise Pro5 `host check` on temporary fixtures but do not assert the repository's tracked `.github/agents/` set or byte-equality to canonical templates. `AGENTS.md` still requires tracked Copilot profiles to remain aligned.
  - `skills/setup-pentapro/assets/runs-readme.md` omits `status`/`reconcile` and the historical-record preservation paragraph present in `docs/agents/runs/README.md`; `skills/setup-pentapro/assets/continuous-improvement.md` omits the final-output count/version/hash verification sentence present in `docs/agents/continuous-improvement.md`.
  - `docs/reviews.md` and the README maintenance pointer omit later 2026-12-19 reviews; `docs/reference/pro5-runtime-parity.md` names nonexistent `test/profile_check` tests; `docs/reference/plugin-distribution.md` lists bundle 3.7.1 before 3.7.0; the local `~/.local/bin/pro5` binary predates the reconciled HEAD source.
- **HFR-D1 — Restore invariants in existing owners:** add the Python canonical-copy test (with a helper and temp-copy mutation negative control that would detect a changed byte) to `scripts/tests/test_factory_agents.py` and the repository `host check` test to `test/factory_primitives.rs` instead of resurrecting a removed Python helper or creating a new script. Reason: covers both file-level drift and the native command against the real checkout without new runtime code. Alternative (a new standalone Python checker) rejected as duplicate maintenance.
- **HFR-D2 — Sync shipped templates and bump package versions:** update the two Setup PentaPRO template assets and add exact assertions in `scripts/tests/test_setup_pentapro_template.py` (run-guide command/history clauses and absence of the repository-specific CI sentence) and `scripts/tests/test_factory_agents.py` (PDSA final-output clause); advance `setup-pentapro` `2.11.0 → 2.11.1` and plugin `3.8.0 → 3.8.1` with regenerated host metadata, README version row, `docs/reference/plugin-distribution.md` current-bundle intro sentence and chronological bundle entry, operations baseline and feature/proof/process records. Reason: package bytes changed and consumers need observable provenance. No other skill version changes; setup evaluation briefs remain unchanged because these are deterministic structural assertions.
- **HFR-D3 — Preserve project-specific vs canonical wording:** project `docs/agents/runs/README.md` keeps its repository-specific CI sentence; the shipped template keeps generic consumer CI wording while sharing command/history guidance (and must not include the repository-specific sentence). Reason: avoid leaking collection-only workflow behavior into every installed project.
- **HFR-D4 — Local install remains source-based:** rebuild/install Pro5 `1.1.0` from verified source into `~/.local/bin` using `cargo install --path . --locked --root "$HOME/.local" --force --no-track` (verified to avoid `.crates2.json`/`.crates.toml` tracking writes) and require post-install hashes to match the freshly rebuilt `target/release/pro5` and `target/release/openspec`, not a stale prior target. Do not publish a tag/release or alter installers. Ignored mirrors refresh from canonical files with exact pre/post OpenCode model-line preservation; no global host configuration changes.
- **HFR-D5 — Evidence and lessons:** write current-schema lessons for the confirmed harness gaps (orchestrator-only writes; implementers return evidence/candidates only), update the review index, host-readiness owners and plugin-distribution validation status with the enumerated 2026-12-20 evidence, and record all gates/publication outcomes plus the exact developer authorization wording in the new run record.

## Risks and constraints

- Test changes must not weaken any existing assertion; new tests are additive and run without optional host CLIs or a prebuilt binary for the Python suite.
- Generated metadata and version references must stay consistent across `plugin.json`, `README.md`, host metadata, `package.json`, and bundle history.
- Ignored `.opencode/agents` custom `model` metadata must remain byte-preserved; no host-global files or user config are modified.
- Local Pro5 install with `--no-track` replaces only the two expected binaries (no Cargo tracking metadata writes); a rebuild from the verified snapshot is required before hash comparison because the existing installed binary and stale target may share a version string.
- No frozen archive, historical run record or prior lesson entry is modified; only append new lessons and create this change's records.

## Decision record

- **ID and status:** HFR-D1..HFR-D5 — accepted for implementation.
- **Context and constraints:** final review with corrections, local refresh and shipping authority; no runtime feature authority.
- **Alternatives considered:** standalone profile checker script (rejected as duplicate); versionless docs-only template sync (rejected because shipped package bytes changed); tag/release-based local install (rejected; no release authority and installer points to old test tag).
- **Consequences and risks:** two new tests increase Python/Rust test counts; template sync updates instances only on future setup rerun; local install changes developer machine binaries but not project source.
- **Affected requirement/component IDs:** HFR-R1..R6, Setup PentaPRO templates, collection test suites, docs references, local `.agents`/`.opencode` mirrors, `~/.local/bin/pro5|openspec`.
- **Reconsideration trigger:** any discovered production Rust behavior defect, parity failure, or mandatory gate failure expands scope only after separate authorization.
