# Specification review pro5-spec-01

- Invocation: `pro5-spec-01` (`factory-spec`)
- Result: **FAIL** — 3 blocking findings, 6 non-blocking notes; no files edited.
- Blocking:
  - B1 README heading rename breaks validated anchor from `pentapro/production/operations.md:16`; minimal mechanical anchor-link update must be authorized pre-verification or heading slug preserved.
  - B2 Generated plugin metadata/catalog/history and skill/plugin version synchronization must happen before `scripts/verify.sh`; only local `.agents/skills` refresh and baseline-pillar reconciliation wait for acceptance.
  - B3 Naming scope must distinguish skill identity/labels (`pentapro-engine`/PentaPRO Engine) from utility/display references (Pro5/`pro5`) and include `docs/reference/SKILL-ROUTING.md`/chosen current docs in write scope.
- Non-blocking:
  - N1 stale installed `pentapro` binary and old completion files are not removed by `cargo install`/new uninstall; document manual cleanup.
  - N2 list all completion observable identifiers (`_pro5_completion`, `_pro5`, `_pro5_cmd`, `__pro5_complete*`, `$__pro5Complete*`, `_pro5`, `pro5`, `pro5.fish`, `Pro5Completion.ps1`).
  - N3 add `cargo install` smoke, no-`pentapro`-binary target check, exact Windows check/clippy commands and toolchain availability.
  - N4 list preserved internal surfaces/env/temp prefixes/baseline/history and give grep audit allowlist.
  - N5 strengthen shim missing-sibling assertion to require explicit Pro5/`pro5` wording, not path substring.
  - N6 define display-vs-machine naming (`Pro5` prose vs `pro5` IDs), reconcile type/lifecycle/links/process checkbox/proof fields/product wording.
- Correction: all blocking and notes addressed in contract records; re-review requested.
