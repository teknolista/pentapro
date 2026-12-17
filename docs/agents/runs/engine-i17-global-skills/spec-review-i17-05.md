# I17 specification review i17-spec-05

- Invocation: `i17-spec-05`, run `engine-i17-global-skills`, snapshot `7c583058d10d90a40687588c35d4ad5347d90ba8fdc5ca986d66b5bfc87aae94`, record_version 6.
- Verdict: **PASS WITH NOTES** — 0 blocking findings, 7 non-blocking editorial/traceability corrections. Contract reviewable for implementation.
- Verified: B-1 marker-independent `openspec/AGENTS.md` detection and B-2 upgrade-helper no-command-reconcile consistency; all seven contract files against pinned OpenSpec 2.4.1/skills 1.9.1; counts 11 matrix rows/7 requirements, 459 base rows, 470/376 merged target; overlay slugs/dispositions/supersedes exact targets; pure-Rust SHA-1 feasibility; existing test/parity/differential contexts confirmed.
- Non-blocking notes applied on 2026-12-17 before implementation:
  1. production recovery config-integrity wording qualified (cloud files restored; pre-write failures leave config unchanged; write-IO may leave partial config).
  2. project R7 stale differential env pin removed; explicit isolation of HOME/XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME/XDG_STATE_HOME/env overrides, unset `OPENSPEC_SKILLS_SCOPE`, exact `globalSkills`/`asks` compare; propagated to product/matrix/proof.
  3. wildcard locator examples `docs/agents/runs/engine-i17-global-skills/*` replaced by concrete `docs/agents/runs/engine-i17-global-skills/run.json` in product/project R7/proof/matrix rules.
  4. product R6 deferred codex scan shorthand updated to pinned `isToolListed`/`readSkillToolList` fallback semantics (explicit list, pre-list released SKILL.md inference, skills-lock fallback).
  5. production move wording reordered: prechecks before any global/project mutation, then global install and project clearing/removal.
  6. production legacy path display clarified: global Codex prompt paths absolute; repo-local legacy summary paths project-relative.
  7. proof R5 adds missing-target-with-global plan-root assertion; proof R6 adds exact multi-select title assertion `Select tools to set up with the new skill system:`.
- Specification gate passed with notes; implementation proceeds under I17 contract and run record.
