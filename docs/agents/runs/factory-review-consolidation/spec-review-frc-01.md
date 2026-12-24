# Specification review `frc-spec-01` — NOT READY

- **Invocation:** `frc-spec-01`, task `FRC-T1`, attempt 1, role `factory-spec` (read-only)
- **Run:** `factory-review-consolidation`, record_version 2, state `CONTRACT`
- **Observed snapshot:** `HEAD = origin/main = 9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; working tree contains only untracked `pentapro/changes/factory-review-consolidation/` and `docs/agents/runs/factory-review-consolidation/`.
- **Scope hashes:** source `66af393cdcaf3b78c0ceaae900fdcdab7cb6166957415f43769739bc4dd353f1`; change `8d3fb04373a22a90bc4e412d43dd6bb642a5183352af05475453f0f427e4927d`; all `ad55107d46b7aa55a7c0bc097a802fb09482d0149fbd294d618a8abd19a1f506`; head `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`.
- **Checks:** `pro5 run check-records --run-id factory-review-consolidation --json` → 5 tasks checked, findings `[]`; `run status` → snapshot_stale false.

## Verdict

**NOT READY** — contract well-scoped and core defect premises factually confirmed, but three blocking contract defects require correction before implementation.

## Blocking findings

### B-01 — Write scope names a nonexistent path and omits the authorized archive input

**Evidence:** `process.md:19` lists `docs/agents/runs/factory-metrics-pilot/inputs/*` in write scope. That directory does not exist. Actual inputs live under `pentapro/changes/archive/2026-12-23_factory-metrics-pilot/inputs/`; the post to replace is `pentapro/changes/archive/2026-12-23_factory-metrics-pilot/inputs/tvykruta-i-spent-years-writing-c-and-c-at-microsoft-and-google-the-so.md`. Write scope also omits this change's archive destination.

**Concrete correction:** Name `docs/agents/runs/factory-metrics-pilot/inputs-disclosure.md` (new note only), the exact archived post path (concise attributed summary replacement only), remove nonexistent `docs/agents/runs/factory-metrics-pilot/inputs/*`, cover archive destination `pentapro/changes/archive/2026-12-24_factory-review-consolidation/`, and state all other files in `docs/agents/runs/factory-metrics-pilot/` and all other archived inputs/contracts remain byte-unchanged.

### B-02 — Metrics-before-primary ordering contradicts active guidance and planned T5 sequence

**Evidence:** `project.md:10` requires metrics before primary commit, but `skills/software-factory/SKILL.md:24`, `references/execution.md:27`, and `process.md:15` place retrospective/run metrics after primary delivery/closeout; `delivery-closeout.md:10` and `src/delivery_receipts.rs:35-40` restrict receipt-only lane to existing `run.json`/`events.jsonl`, so a post-closeout `metrics.jsonl` cannot enter it.

**Concrete correction:** Reconcile timing across `process.md`, SKILL.md, execution.md, retrospective.md and delivery-closeout.md: define pre-primary recording of gates/evidence/reviewed lessons/run-local metrics, include `metrics.jsonl` in primary commit, restrict post-primary receipt closeout to existing `run.json`/`events.jsonl`; move this run's metric recording to FRC-T2/T4 before primary commit and add pre-primary `pro5 metrics summarize --run factory-review-consolidation --json` proof; reword FRC-T5 retrospective as read-only/analysis-only returning candidates to conversation/run events without tracked writes.

### B-03 — LL-079 supersession acceptance depends on reports created later without owner/step

**Evidence:** `product.md:7` and `proof.md:7` require LL-079 superseded with independent report references while fresh reports are produced in FRC-T3; FRC-T2 says only "add lessons" and FRC-T4 omits LL-079.

**Concrete correction:** Record LL-079 supersession in FRC-T4 after fresh FRC-T3 verifier/reviewer reports exist, referencing their actual paths, and update proof then; do not require it in pre-verification implementation snapshot.

## Non-blocking findings

- **N-01 — Engine workflow version rewrite patterns:** `engine.yml` uses escaped `1\.1\.0` in sed/PowerShell predecessor conversion and expected assertions; update both expected assertions and rewrite patterns to `1.1.1` and add a `test_release_distribution.py` assertion for the rewrite pattern.
- **N-02 — OpenCode `permission` version-specific:** probe on v2.6.7 confirmed `permission: edit: deny` maps to edit deny while retaining read/shell; V2 documents `permissions` list as current and top-level is legacy. Document supported host version, re-probe expectation and legacy mapping limit; update `test_factory_agents.py` metadata keys and add negative assertions for implementer/shipper.
- **N-03 — Documentation reconciliation under-specified:** archive README pending line; engine-roadmap no-tag claim; plan PDP-01 candidate framing/PDP-02 already-delivered checkboxes/§9 metrics pilot; product/production dated supersession notes; `#pro5-110` anchor change also in `pentapro/production/operations.md:16`; update README host probe evidence (Copilot 1.0.129, OpenCode v2.6.7, Antigravity 1.6.4) and host-neutral capability matrix. Add observable outcomes for these to `product.md`/`proof.md`.
- **N-04 — Script-inventory YAML scope:** explicitly include only executable host/workflow YAML under `.github/workflows/` and `skills/pr-quiz/assets/`; metadata/config YAML stays out; validate `.github/` references (e.g. install.sh → `.github/workflows/release.yml`); stale entries fail with tests.
- **N-05 — Provenance note evidence:** record original prefixes `4d12eb61…`/`968c0b72…` with sources (`run.json`, `events.jsonl`, verification reports), acknowledged committed hashes `f1e0e154…`/`bff4f6b3…`, replacement hash, and that full original digests are not recoverable locally; verify all other frozen run/archive files byte-unchanged.
- **N-06 — Evaluation scenarios/version tokens:** add focused authored scenario rows in `skills/software-factory/evals/scenarios.md`, `skills/setup-pentapro/evals/scenarios.md` and `skills/git-ship/evals/scenarios.md` (and include git-ship evals in write scope) or document why none needed; update hardcoded bundle/version assertions in `test_instruction_ownership.py` and `test_release_distribution.py`.

## Unresolved decisions

- `SECURITY.md` reporting channel: no verified private contact/endpoint; use GitHub security advisories/repository issue guidance truthfully, never invent an email.
- Retain legacy OpenCode `permission:` mapping (works on v2.6.7) and document capability/version limit.
- Define exact curated-complete archive index policy and expected edits for PDP-02/§5/§9.
- This run records its own `metrics.jsonl` before primary commit, reconciled with B-02.

## Verified facts and coverage limits

Confirmed: tags `v1.1.0`/`v1.0.0-test.1` exist; source/Cargo/installed are `1.1.0`; classifier fix `3e8e839` postdates `v1.1.0`; audit/events divergence at `src/audit.rs:407-410` vs `src/events.rs:466`; read-only templates lack permissions while local `.opencode` has three model overrides; `validate.yml:56` skips when `host check --help` fails while `verify.sh` local fallback is intentional; inventory has 55 files and warns on stale; all 31 `test/*.rs` match 31 `[[test]]` declarations; history counts 5 foreign-root DONE runs, 8 legacy non-DONE states, I18 events invalid; lessons 12/0 valid; `validate_collection` 1200 MD/3150 links/0 issues; host check 18/18 current with 3 customized; input hashes match. Coverage limits: contract review only; no implementation, Cargo gates, full verify, hosted CI, model/host trials or remote release API queries.

## PDSA summary

- **Plan:** review six records, policy, skills, tests/scripts/workflows/audit code/evidence; verify claims; check scope/traceability/ordering.
- **Do:** read/lint source and ran read-only Pro5/collection/package/inventory/hash/tag/version/host probes and temporary OpenCode permission probe; no project files modified.
- **Study:** core premises confirmed; three blocking contract defects and six clarifications.
- **Act:** NOT READY with concrete corrections; orchestrator updates contract/run record and requests delta re-review; do not implement while blocking findings remain.

## Lesson candidates (English; persistence pending)

1. Validate every write-scope glob/exception path against actual filesystem/Git before review, especially post-archive moves.
2. For any artifact/lane ordering rule, search all owning guidance and task sequences for temporal conflicts and place artifact creation before a lane that cannot carry it.
3. When a criterion cites future evidence, name the later acceptance step/owner and verify conditionally.
