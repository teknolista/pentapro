# PRODUCTION — Multi-change sprint loop

## Distribution and compatibility

- Skill instruction packages are distributed through existing collection/plugin routes; no new dependency, CLI, environment variable, host permission, daemon or runtime service is introduced.
- Existing installed projects adopt the changed behavior by updating their installed skills/plugin under their own authority. Plugin updates do not rewrite project records, customized agents or existing change/archive history.
- Projects initialized or reconciled with Setup PentaPRO 2.15.0 receive the updated project-instruction pointer; existing projects keep their current instructions until a separately authorized setup/reconciliation update.
- Rollback is ordinary revert of instruction/template/documentation/metadata changes; no on-disk format, migration or external state changes.

## Operational effects

- Sprint state remains in the existing six active-change files and existing run records; no new directory, backlog file, schema or tool needs maintenance. Each planned change's directory is created at its turn; one active change exists at a time.
- The outer loop makes consecutive changes visible in the developer response and records; it changes no default acceptance or publication authority. Merge, deploy, release, force-push and history rewrite remain separately authorized.
- Role templates remain unchanged (the orchestrator sequences existing roles); `.github/agents`, `.opencode/agents`, `.agents/agents` are not edited. Ignored `.agents/skills` and `.agents/plugin` mirrors are refreshed from canonical sources; the three local OpenCode `model: opencode-go/deepseek-v4.1-flash#high` selectors in `.opencode/agents/factory-{implementer,shipper,verifier}.md` remain preserved separately from those mirrors.
- Pro5 source/runtime/version and published releases remain unchanged; deterministic validation uses existing collection/Pro5 commands. Existing archived changes, run histories and lessons are preserved; any new lesson is appended in English and test expectations updated with negative controls.
- Pre-primary metrics/event cutoff is recorded before the primary shipper commit; the receipt-only closeout adds no `metrics.jsonl` or tracked source changes.

## Verification environment

- Local Linux x86_64 host with Python 3.12+, Node.js, Git and installed/build Pro5 1.1.2 (and its `host check`/`run` commands) used for deterministic collection, packaging, mirror/profile and record checks.
- No native macOS/Windows runtime, hosted CI success, model/host behavioral trial or packaged installer execution is claimed by local deterministic checks alone; hosted CI is observed separately after publication under the shipping contract.
