# PROCESS — Pro5 CLI rename

## Authority and baseline

- Developer instruction (2026-12-18) authorizes renaming the Rust utility/executable to Pro5/`pro5` while preserving the skill, project, plugin and related names. Explicit result acceptance remains required before consolidation/archive/commit/push.
- Baseline `main` `069d5a5`; working tree clean at intake.
- Preserve unrelated code and history; historical records/archives keep their original naming. Only the minimal mechanical README anchor link in `pentapro/production/operations.md:16` is updated pre-acceptance; other baseline pillar reconciliation waits for acceptance.

## Tasks

- [x] PRO5-T1 — Author six active-change records and initial run record (`docs/agents/runs/pro5-cli-rename/run.json`).
- [x] PRO5-T2 — Independent `factory-spec` review (`pro5-spec-01` FAIL: B1–B3/N1–N6; corrected contract re-reviewed as `pro5-spec-02` PASS WITH NOTES, 0 blocking; notes applied).
- [x] PRO5-T3 — Implement Cargo/src/shim/completion/feedback/install naming changes; update tests, workflows, release tooling and script tests.
- [x] PRO5-T4 — Update current docs (`README.md`, routing description, engine skill/evals, run-records guidance, lessons current instructions, plugin-distribution history), bump skill/plugin versions and synchronize generated plugin metadata/catalog before verification; update only the mechanical README anchor link in the production baseline.
- [x] PRO5-T5 — Run formatting, clippy, full tests, strict parity, `scripts/verify.sh`, temporary-root `cargo install` smoke, Windows-target check/clippy, targeted grep/metadata audit and whitespace checks; capture evidence in `proof.md`.
- [x] PRO5-T6 — Independent `factory-verifier` and `factory-reviewer` on fixed snapshot: `pro5-verify-01` PASS WITH NOTES (0 blocking), `pro5-review-01` PASS WITH NOTES (0 blocking; notes recorded; no code corrections required).
- [x] PRO5-T7 — Developer accepted the reviewed result on 2026-12-18 and authorized consolidation, archive, commit and normal push. Reconciled baseline pillars/roadmap/verification, archived at `pentapro/changes/archive/2026-12-18_pro5-cli-rename/`, synchronized local `.agents/skills` changed files and `.agents/plugin/catalog.json`; delivery via `factory-shipper`/receipt closeout recorded in the run record and conversation.

## Write scope

- Active change records and run record: `pentapro/changes/pro5-cli-rename/*`, `docs/agents/runs/pro5-cli-rename/*`.
- Code/build/tests: `Cargo.toml`, `Cargo.lock`, `src/**`, `test/**`, `.github/workflows/engine.yml`, `scripts/engine/release_manifest.py`, `scripts/engine/README.md`, `scripts/tests/test_release_manifest.py`.
- Pre-verification docs/metadata: `README.md`, `docs/reference/SKILL-ROUTING.md`, `skills/pentapro-engine/evals/scenarios.md`, `skills/pentapro-engine/SKILL.md`, `skills/software-factory/references/run-records.md`, `docs/agents/lessons-learned.md` current instructions, `docs/reference/plugin-distribution.md`, `plugin.json`, generated `package.json`/`.codex-plugin/plugin.json`/`.antigravity-plugin/plugin.json`/`.claude-plugin/marketplace.json`/`.github/plugin/marketplace.json`/`plugin/catalog.json` via `scripts/package_plugin.py --sync`; mechanical link `pentapro/production/operations.md:16`.
- Acceptance-only: remaining `pentapro/product/*`, `pentapro/project/*`, `pentapro/production/*`, `pentapro/proof/*`, `pentapro/process/*`, archive move, local `.agents/skills` refresh if present.

## Naming audit allowlist

Preserved matches are allowed for: `pentapro/` specification/changes/archive/proof paths; skill/plugin/project identifiers (`pentapro-engine`, `penta-pro`, `pentapro@`, plugin repo/marketplace/manifest fields); `.pentapro*` state/temp prefixes; `PENTAPRO_*` environment variables; historical records/archives (`docs/agents/runs/**`, `docs/history/**`, `pentapro/changes/archive/**`, existing generated artifacts); baseline pillars pending acceptance (except the mechanical README anchor link); generic “Engine”/“Rust Engine” descriptive prose and skill labels (`PentaPRO Engine` as skill label); test fixture/project directories named `pentapro/`; internal test/source temp prefixes; `scripts/tests/test_differential_preflight.py` fixture naming. Any other current executable/command/display reference is a miss to fix.

## Reviews and resumption

- Specification gate: `pro5-spec` (`change` scope) before implementation.
- Implementation/verification/review gates: `source` scope after code/test changes. Bookkeeping-only edits to proof/process/status after the spec gate do not change reviewed product/project/production semantics; record the final change-scope snapshot with the spec gate note.
- Run resumable from active change records and current repository diff; stop on blocking review findings, contract conflict or unexpected unrelated changes. Spec-review report history lives in the run record and is summarized in this contract/process.
