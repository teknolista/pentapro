# PROCESS — Sprint-oriented delivery

## Authority and baseline

- Developer request (2026-12-19), recorded wording: “O trabalho segue o fluxo nativo e ao final deve acionar o `factory-shipper`.” Combined with the requested native full-cycle delivery, this is recorded as advance delivery authorization and acceptance-gate waiver for this bounded change; final report still presents result, evidence and limits. No merge/tag/release/deploy/force-push/history rewrite is authorized.
- Baseline `main` `1f56fd9`, clean and synchronized with `origin/main`; no active changes before this one.
- `sprint-spec-01` returned Not ready (6 blocking, 6 non-blocking findings); contract revised for re-review `sprint-spec-02`; `sprint-spec-02` returned Not ready (1 blocking proof finding, 6 editorial notes); proof and run record corrected; `sprint-spec-03` returned PASS WITH NOTES (0 blocking; N1–N3 editorial notes applied).
- Correction batch after initial independent gates: `sprint-verify-01` source PASS for SPR-R1–R7 with B1 record-reconciliation finding and notes N1–N4; `sprint-review-01` requested changes REV-01..03 and notes REV-04..05; all findings addressed in one batch (terminology/decision-threshold alignment, setup/simulation wording, production runtime evidence, active-change record and proof reconciliation). `sprint-verify-02` returned PASS with no findings; `sprint-review-02` reported no blocking findings with one non-blocking wording residual REV-04R, which was corrected with setup as grammatical subject and deterministic checks rerun. See `docs/agents/runs/sprint-delivery/verify-sprint-01.md`, `review-sprint-01.md`, `verify-sprint-02.md`, `review-sprint-02.md`.

## Tasks

- [x] SPR-T1 — Independent specification review (`sprint-spec-03` PASS WITH NOTES, 0 blocking after `sprint-spec-01`/`02` corrections).
- [x] SPR-T2 — Sprint rules in `software-factory`, `penta-pro`, `software-delivery`, `setup-pentapro` skills/references/templates, authored evaluation cases, README and guides; corrected per verification/review findings.
- [x] SPR-T3 — Six-task Pro5 convergence plan appended to `docs/pentapro-unified-development-plan.md` without implementing it; proof SPR-R6 passes.
- [x] SPR-T4 — Versions/plugin metadata/mirrors synchronized (`software-factory` 1.5.0, `penta-pro` 4.2.0, `software-delivery` 2.2.0, `setup-pentapro` 2.10.0, bundle 3.7.0; profiles preserved).
- [x] SPR-T5 — Deterministic verification run (`bash scripts/verify.sh` rc 0 and proof rows SPR-R1–R7 rc 0); final corrected-snapshot rerun recorded in PROOF.
- [x] SPR-T6 — Independent verification and review on fixed snapshot: `sprint-verify-01`/`sprint-review-01` findings corrected in one batch; `sprint-verify-02` PASS (no findings) and `sprint-review-02` no blocking findings; REV-04R wording fixed and checks rerun.
- [x] SPR-T6b — Developer acceptance/advance authority recorded as passed run-record gate `sprint-accept` (`kind: review`, required, basis `all`, snapshot matching final all-basis hash, evidence quoting recorded wording, reason noting waiver) before SHIP/DONE; `run_state.py check` exit 0.
- [ ] SPR-T7 — First shipping invocation `sprint-ship-01` stopped before commit on staged candidate whitespace gate (trailing blank line in archived proof.md); proof corrected, gate snapshot reconciled and redispatch follows. Baseline records reconciled (`pentapro/product/features.md`, `pentapro/project/architecture.md`, `pentapro/production/operations.md`, `pentapro/proof/verification.md`, `pentapro/process/index.md`); change archived 2026-12-19. Delivery through `factory-shipper`, remote ref/CI verification and bounded receipt closeout remain owned by the run record after archive.

## Write scope

- Skills/templates/evals under `skills/software-factory/`, `skills/penta-pro/`, `skills/software-delivery/` and `skills/setup-pentapro/`.
- `README.md`, `docs/README.md` if required, `docs/pentapro-unified-development-plan.md`, `docs/reference/plugin-distribution.md`, `docs/reference/SKILL-ROUTING.md`, and current guides `docs/guides/guia-fabrica-changes.md`, `docs/guides/pentapro-cenarios-sdd.md`, `docs/guides/pentapro-simulacao.md`.
- Package/plugin metadata: `plugin.json`, generated `.codex-plugin/plugin.json`, `.antigravity-plugin/plugin.json`, `.claude-plugin/marketplace.json`, `.github/plugin/marketplace.json`, `package.json`, `plugin/catalog.json`.
- Native change records under `pentapro/changes/sprint-delivery/`, run records under `docs/agents/runs/sprint-delivery/`, final archive destination, and baseline records `pentapro/product/features.md`, `pentapro/project/architecture.md`, `pentapro/proof/verification.md`, `pentapro/process/index.md`.
- Ignored project-local `.agents/skills` and `.agents/plugin` mirrors derived from canonical packages. Role templates remain unchanged, so `.github/agents`, `.agents/agents` and `.opencode/agents` are not edited; the three OpenCode model selectors are verified verbatim.
- No Rust source, Cargo manifests/lockfiles, tests under `test/`, scripts/runtime helpers, parity ledger, evaluated fixtures, historical reviews, or archived/historical change records.

## Review, resumption and bounds

- Spec review gate before implementation; independent verify/review before acceptance; ship only under recorded request. Stop on conflicting edits, failed required gates or scope conflict. Historical evidence is read-only.
- If interrupted, reconcile actual files, Git state and run record before resuming; only the orchestrator updates run/event/lesson records.
