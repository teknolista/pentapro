# Specification review `frf-spec-01`

- **Task:** `FRF-T1`; **Run:** `factory-review-followup`; **Invocation:** `frf-spec-01` (attempt 1); host session `ses_d669fbf9fffeZv3rPoj0OStHj7`
- **Record inspected:** run.json v1 INTAKE (read-only); input/result snapshot `7129a42602a802884dc27285075be497479d8b511b1c2475eb30ecefb406e05e` at HEAD `9f8daf1c023291a1708fd5c4cf9719d8ffc0af1b`; `change` hash `8bf45c20b39c5accf0be58f31b3537b9fe4eeb9c4eb5214e3fc5aed18962d3dc`.
- **Verdict: Not ready for implementation** — 2 blocking findings, 6 non-blocking findings.

## Blocking findings

- **B-01 — FRF-R1 blocks post-archive record saves.** `run save` validates every passed gate against the current scope hash; after archival `change` scope is the empty-set digest `e3b0c442…`. Rejecting an empty `change` gate while keeping existing stale-gate validation leaves no valid save path for a run whose specification gate was stamped while active and whose closure updates must be saved after archive/publication. 21 archived run records show the old empty-hash workaround. Required: preserve an already-passed pre-archive `change` gate unchanged across the active→archived transition, reject newly added/changed passed `change` gates (empty or non-empty) after archive, accept pending gates, add transition positive/negative tests, and define acceptance-gate/save timing so final record remains saveable and receipt closeout valid.
- **B-02 — `pro5 metrics record` was assigned to a read-only role.** `factory-retrospective` is read-only; `metrics record` appends to `metrics.jsonl`. Assign `record` to the orchestrator only, keep retrospective to read-only `metrics summarize`/references with unknown values preserved, and assert the no-write boundary.

## Non-blocking findings

- **NB-01:** `verify.sh` host check would fail after template edits until ignored local profiles are refreshed; refresh ignored copies before T3 verification (preserving the three OpenCode model lines), not only at closure.
- **NB-02:** Sync `skills/penta-pro/assets/process.md` template version `4.3.2`; update `docs/reference/plugin-distribution.md:5` current bundle sentence; align README/AGENTS verify prose (untracked whitespace + host check); add behavior note for save guard/specific receipt diagnostic where applicable.
- **NB-03:** Proof `pro5 lessons check` command missing required `--lessons docs/agents/lessons-learned.md --json`.
- **NB-04:** Archive has 41 change directories plus README, not 42 archived changes.
- **NB-05:** Define `verify.sh` behavior when PATH `pro5` is installed but incompatible with `host check` (capability check plus explicit skip message; CI target build still enforced).
- **NB-06:** Strengthen FRF-R2 acceptance beyond bare tokens: no optional-guide wording, all 36 templates carry the rule, retrospective read-only boundary assertion, rely on existing ownership duplicate test.

## Checks performed (read-only)

`pro5 run scope --json` (same snapshot twice), `pro5 host check` (18/18 current, 3 metadata_customized), bare `pro5 lessons check` usage error confirming `--lessons` requirement, `check_script_inventory.py` OK 55, `git diff --no-index --check` probes in /tmp (clean exit 1, trailing whitespace exit 3), archive count and template counts (36 templates, 6 tracked Copilot profiles), contract/run evidence search.

Not executed (expected for spec review): full `verify.sh`, Cargo gates, hosted CI, model trials, runtime platforms.

## PDSA summary

- **Plan:** Review the saved six-file contract, policies, affected source/tests/docs and historical closure evidence read-only.
- **Do/Study:** Confirmed most defects; found one lifecycle contradiction in the new guard design and one read-only/write ownership conflict, plus six documentation/verification gaps. Snapshot unchanged.
- **Act:** Correct contract and rerun focused delta spec review before implementation.

## Lesson candidate (persistence pending)

- **Context/trigger:** Proposing a validation guard without tracing the lifecycle transition that produces the rejected state.
- **Evidence:** 21 archived run records with empty-scope `change` gates; `src/run_state.rs` stale-gate validation plus proposed guard blocks post-archive saves.
- **Cause confidence:** Confirmed.
- **Correction/result:** Define preservation across scope transitions and transition tests, not only empty/non-empty negative controls.
- **Proposed prevention:** For stateful validation guards, search historical artifacts for existing workarounds and model the full save lifecycle; reject only newly produced invalid states while preserving valid closure states.
- **Limits/next check:** Applies to stateful validation/migration rules; verify on next guard change with active→finished fixture.
