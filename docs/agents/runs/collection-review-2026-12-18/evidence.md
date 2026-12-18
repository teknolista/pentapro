# Collection review — 2026-12-18

Follow-up review after I19 acceptance and publication: I19 delivered state, scripts/tests, documentation synchronization, skills/agents/factory process/harness and installed collection refresh. Read-only audits ran against the starting snapshot `6eebbdd`; findings were verified against source before correction.

## Confirmed findings and corrections

| Finding | Correction |
| --- | --- |
| Setup template omitted the `## Agent skills` block required by setup guidance and preserved by PentaPRO reconciliation (blocking audit finding B-1). | Added the minimal `## Agent skills` block with issue-tracker, domain and conditional triage pointers to `skills/setup-pentapro/assets/AGENTS.md`; added a template regression test and README description. |
| `pentapro-engine` and plugin version/history metadata stayed at I15 values through I16–I19; bundle history missed 3.6.7–3.6.9 (blocking audit finding B-2). | Synchronized `pentapro-engine` 1.4.0, Setup PentaPRO 2.9.1, Software Factory 1.4.2 and plugin 3.6.10; regenerated host metadata; added chronological bundle entries and a consistency test. |
| Receipt checker accepted shipper invocations ending in `failed`, `cancelled` or `result_rejected` (audit N-1). | Required a shipper invocation whose terminal event is `completed` or `result_accepted`; added negative tests for all three rejected endings. |
| `run_events.py summary` acquired the writer lock and failed on a read-only run directory despite its documented read-only status (audit N-2). | Removed lock creation from summary; added no-lock and read-only-directory tests. |
| Role-ID guidance contradicted hyphenated logical IDs and misstated Copilot profile identity; setup wording implied tracked `.github/agents/` files were disposable local state (audit N-3/N-4). | Standardized logical IDs and the six-host mapping in setup guidance; documented tracked Copilot profiles in root instructions and scoped local-state wording. |
| Stale documentation across README, docs index, unified plan, roadmap, reviews index, run-persistence reference, script inventory, evaluation procedure, run-directory guides and archived I19 proof wording. | Updated Engine evidence/limits/TOC/privacy/validator/differential claims, I1–I19 roadmap/plan references, bundle/version history, run-persistence historical labeling, inventory generator 2.4.1 metadata, GPT-6 Astra reference, receipt-lane wording, tracked-proposal status/index, and I19 proof wording/status. |
| `check_script_inventory.py` patterns were narrower than its documented repository-wide scope; `verify.sh` whitespace check missed staged changes. | Broadened the inventory scan with ignored/archive exclusions and tests for outside-directory and archived-probe behavior; changed whitespace check to `git diff HEAD --check`; documented it. |
| Installed project collection was stale after source edits. | Refreshed `.agents/skills` and `.agents/plugin` from source; verified byte equality and 18/18 profile status with the three OpenCode model customizations preserved. |

## Accepted notes and limits

- Historical run records and archived evidence retain their recorded input paths/fingerprints; those paths were not rewritten. The I19 archived proof received only factual status/wording reconciliation.
- Post-acceptance overlay-specific script tests still skip after overlays are merged and removed; the pre-acceptance simulations ran before merge and current ledger/capability tests cover post-merge behavior. The optional Codex CLI probe remains conditional.
- The archived I19 commit message in `6eebbdd` contains a literal `\n`; the published commit was not rewritten.
- Review lessons `LL-047` and `LL-048` were persisted for template/version-metadata reconciliation and factory-helper terminal/read-only validation.
- Hosted CI and a native Windows/macOS runtime were not executed locally for this review; the Windows-target compile/clippy/check and Linux tests are local evidence. CI validation of the published review commit is recorded in the run record after publication.

## Verification (actual commands)

| Check | Result |
| --- | --- |
| `bash scripts/verify.sh` | exit 0 — 985 Markdown, 2731 local links/anchors, 27 version checks, 0 issues; 273 root tests OK (14 skipped), package suites 14/26/15 OK, 27+4 Node tests, whitespace check |
| `cargo fmt --all --check` | passed |
| `cargo clippy --locked --all-targets -- -D warnings` | passed |
| `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | passed |
| `cargo check --locked --target x86_64-pc-windows-msvc --tests` | passed |
| `cargo test --locked` | passed — 30 groups, 1131 tests, 0 failed |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | passed — 10 tests, 0 failed |
| `target/debug/pentapro lessons check --lessons docs/agents/lessons-learned.md --json` | 48 entries; LL-043–LL-048 current schema valid |
| `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .` | `current`, 18/18 profiles, three OpenCode customizations preserved |
| `diff -rq --exclude='__pycache__' skills .agents/skills`; `diff -rq plugin .agents/plugin` | identical |
| `git diff HEAD --check` | passed |
