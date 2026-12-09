# PROCESS — I8 execution, decisions and authority

## Flow (required)

1. Open the change and complete the five pillars and behavior/oracle matrix — done 2026-12-08.
2. Run independent **spec review** on the saved contract — done 2026-12-08 (`spec-i8-01` FAIL; `spec-i8-02` PASS WITH NOTES; reports in the run directory).
3. Resolve blocking spec-review findings and record editorial notes; update the reviewed contract snapshot — done 2026-12-08.
4. Present **I8-D-01..15** for explicit developer approval — approved 2026-12-08; reconciled contract confirmed 2026-12-09.
5. Implement in Rust in bounded, verified slices — done 2026-12-09 (SL1–SL6; the behavioral tests were authored alongside the implementation and no RED-first capture was preserved; the deviation is recorded in the run directory and was accepted with the result).
6. Run independent verification and review on a fixed snapshot; fix and re-gate — done 2026-12-09 (`verify-i8-01..09`; final PASS `verify-i8-09`; `review-i8-01..03`; final PASS `review-i8-03`).
7. Request explicit developer acceptance of the reviewed result — accepted 2026-12-09 with consolidation/archive/commit/normal-push scope.
8. Consolidate, archive, commit and push only under the accepted authority; record receipts — done 2026-12-09 (pillars consolidated; change archived; publication receipts in the run record).

No implementation starts before G-SPEC-REVIEW passes and G-DECISIONS is approved. A spec-review verdict is not developer acceptance. Passing tests are not acceptance. I9 does not start before I8 is accepted, consolidated, archived and published unless the developer explicitly changes the order.

## Authority

- The 2026-12-08 developer request authorized opening I8, authoring this contract and dispatching independent spec review.
- On 2026-12-08 the developer explicitly approved I8-D-01..15 and authorized implementation up to the independent verification/review gates ([approval record](../../../../docs/agents/runs/engine-host-automation/decisions-i8-approval.md)). On 2026-12-09 the developer approved the reconciled contract, including the post-review clarifications, and authorized implementation.
- It does **not** authorize result acceptance, consolidation, archive, commit, push, merge, release or deployment.
- No publication authority is inferred from review, tests, role returns, elapsed time or this contract.
- The developer's recorded programme rules apply: sequential I8 → I9, one change per increment, explicit result acceptance, and no inferred publication authority.

## Decisions approved before implementation

These decisions were **explicitly approved by the developer on 2026-12-08** and confirmed with the reconciled contract on 2026-12-09. They were not implied by opening the change, by a spec-review verdict or by passing tests.

| ID | Approved decision |
| --- | --- |
| I8-D-01 | I8 is project-scoped only. No global/user setup, host invocation, agent dispatch, network, telemetry, model call or Git mutation. |
| I8-D-02 | I8 uses the native JSON envelope, `--project` Git-root resolution, exit classes 0/1/2, stderr errors with empty stdout, and no ANSI in JSON. Read-only findings exit 0 unless `--strict` is set. |
| I8-D-03 | Host inventory is limited to the six project-local catalog directories. A present profile proves only file presence; capability remains `unverified`. |
| I8-D-04 | Metadata parsing is bounded: Markdown frontmatter through the existing `saphyr` dependency; simple top-level Codex TOML only. Unsupported/nested values are `unknown`; no new parser dependency is added. |
| I8-D-05 | Instruction text is never printed; inventory reports its byte length and SHA-256. Permission values are not printed; only key names are reported. Custom model/effort/mode/tools values are preserved and reported as declared. |
| I8-D-06 | `host diagnose` compares the six conventional roles, reports missing/duplicate/invalid/shadowed profiles and Cursor precedence, and never claims live discovery. |
| I8-D-07 | `setup plan` is create-only plus idempotent `.gitignore`/`.gitattributes` line ensure. It does not replace, complement or merge README/AGENTS.md/CLAUDE.md content; those are manual items. |
| I8-D-08 | README, license, AGENTS.md and CLAUDE.md decisions are explicit. `create` requires a matching create action; `preserve` requires an existing file. A legacy `AGENTS.log` is never created or rewritten. |
| I8-D-09 | `setup apply` requires an explicit authorization file bound to the canonical plan SHA-256 and the pre-apply `source` snapshot `S0` as provenance. The first apply checks current == `S0`; recovery/retry use journaled per-action hashes. The Engine records the authorization but cannot authenticate the human or the referenced message. |
| I8-D-10 | Setup apply uses a strict journal and explicit `setup recover rollback|complete`. No automatic retry, repair, cleanup or lock deletion. Power-loss multi-file atomicity is not claimed. |
| I8-D-11 | Bundle inventory/verify use SHA-256 and a strict manifest, are read-only, and never replace files. License handling verifies presence/hash and declared identifier only; it makes no legal compatibility claim. |
| I8-D-12 | Lessons check/candidates are read-only. Adoption and English prose remain orchestrator actions; the Engine validates structure, PDSA attempt bounds and unknown-cause honesty, and deduplicates candidates. |
| I8-D-13 | One assurance policy covers Vibe and SDD. `scope`, `checks` and `developer-acceptance` are always mandatory; SDD also requires `spec-review`, `verification` and `independent-review`. Cost/attempt limits cannot remove or weaken them. |
| I8-D-14 | Metrics are explicit, run-local, append-only records. Unknown values are `null`, never zero. No automatic collection, telemetry, provider pricing inference or savings claim is made. |
| I8-D-15 | The receipt-only Git diff classifier deferred by I7-DEF-01 (which named I8 or the existing Python helper) is re-deferred to I9 or the existing Python helper. Because this changes the earlier target, the developer confirmed the re-deferral in the approval recorded in [decisions-i8-approval.md](../../../../docs/agents/runs/engine-host-automation/decisions-i8-approval.md). I8 does not claim it, and makes no I9 parity, cross-platform, release or 1.0 claim. |

## Scope size and slices

| Slice | Scope | Depends | Matrix families |
| --- | --- | --- | --- |
| SL1 | CLI routing, native envelope/error plumbing, catalog/path helpers, host inventory/diagnose | — | `I8-HOST-*`, `I8-STATUS-*` |
| SL2 | Bundle inventory and manifest verification | SL1 | `I8-BUNDLE-*` |
| SL3 | Lessons check and candidate validation/deduplication; profile resolution | SL1 | `I8-LESSON-*`, `I8-PROFILE-*` |
| SL4 | Setup plan validation, authorization, journaled apply and recover | SL1 | `I8-SETUP-*` |
| SL5 | Metrics record and summarize | SL1 | `I8-METRIC-*` |
| SL6 | Regression, documentation and integration journeys | SL1–SL5 | `I8-BOUND-*` |

Slices are planning units, not separate approvals. Starting implementation authorizes the full approved increment, not one slice.

## Tasks and gates

- [x] I8-T1 — independent spec review on the saved contract (`factory-spec`); blocking findings resolved; `spec-i8-02` PASS WITH NOTES; reviewed snapshot recorded.
- [x] I8-T2 — present I8-D-01..15 for explicit developer approval — done 2026-12-08, reconciled contract confirmed 2026-12-09; evidence [decisions-i8-approval.md](../../../../docs/agents/runs/engine-host-automation/decisions-i8-approval.md).
- [x] I8-T3 — implement SL1–SL6 with targeted tests and real RED/GREEN for behavior changes — done 2026-12-09.
- [x] I8-T4 — run `fmt`, `clippy`, build, the full Rust suite and `scripts/verify.sh`; record exact outputs — done 2026-12-09.
- [x] I8-T5 — independent verification on the fixed snapshot — done 2026-12-09.
- [x] I8-T6 — independent review on the same snapshot; correct accepted blocking findings and re-gate — done 2026-12-09.
- [x] I8-T7 — present the reviewed result for explicit developer acceptance — done 2026-12-09.
- [x] I8-T8 — consolidate the accepted behavior into the pillars, archive the change, and publish only under the accepted authority; record receipts — done 2026-12-09.

Gates follow [proof.md](proof.md#gates). A gate is updated in place on retry; no attempt-history gate is created.

## Risks and dependencies

- Depends on accepted I7 closeout transactions, strict JSON and path-safety helpers. Reuse them without changing I7 formats.
- Bounded metadata extraction can under-report custom fields; it must report `unknown`, not guess. Parser expansion is a separate reviewed change.
- Setup apply can be interrupted between files; the journal must expose the exact applied set. No multi-file power-loss claim.
- Bundle manifests are self-declared; hash equality is not publisher identity or legal approval.
- Metrics depend on host-exposed values; unknown remains unknown and cross-task comparisons are not established.
- Linux remains the exercised runtime; cross-platform behavior is I9.

## Resumption and reconciliation

- On resume, reread this contract, the latest run record, the actual source tree and any setup journal before replaying an action.
- If a setup apply succeeded but its record write failed, inspect the targets and journal, then reconcile the record; do not re-apply blindly.
- If spec review or decisions change the contract, mark affected gates stale and re-run the affected review; do not carry a stale PASS forward.
- An interrupted or failed apply is reported exactly; rollback/complete is explicit and requires the same authorization identity and journaled per-action state, not `current == S0`.
- No I8 command creates a run directory, edits `run.json`/`events.jsonl`, publishes a commit or changes host/global configuration.

## Next action

I8 is closed and published. G-SPEC-REVIEW passed with notes (`spec-i8-02`), G-DECISIONS passed (`decisions-i8-approval.md`), implementation and verification/review passed on source `36bae45d…`, and the developer accepted the result on 2026-12-09 with consolidation/archive/commit/normal-push scope. Publication receipts are in `docs/agents/runs/engine-host-automation/run.json`. I9 starts only as a new change after the developer decides; merge, release and deployment remain unauthorized.
