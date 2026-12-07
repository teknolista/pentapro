# PROCESS — I6 execution, decisions and authority

## Flow (required)

1. Open change (this directory) — done 2026-12-06.
2. Complete PRODUCT/PROJECT/PRODUCTION/PROOF/PROCESS and the behavior/oracle matrix — done.
3. Independent **spec review 01** (`factory_spec`) — **FAIL** (B1–B13, N1–N22); report `spec-review-i6-01.md`.
4. Correct and **spec review 02** — **FAIL** (RB1–RB4, NN1–NN12); report `spec-review-i6-02.md`.
5. Correct and **spec review 03** — **FAIL** (SB1–SB2, N1–N9); report `spec-review-i6-03.md`.
6. Correct SB1–SB2/N1–N9 and **spec review 04** — **PASS WITH NON-BLOCKING NOTES** (NB1–NB5); report `spec-review-i6-04.md`.
7. Apply the editorial notes and **spec review 05** — **FAIL** (B1 overlap status, N1–N5); report `spec-review-i6-05.md`.
8. Unify the overlap model and **spec review 06** — **PASS WITH NON-BLOCKING NOTES**; report `spec-review-i6-06.md`.
9. Apply the review-06 notes, the invalid-plan/evidence/JSON decisions and the status metadata; **spec review 07** — **FAIL** on stale approval/status metadata (B1–B2).
10. Correct the approval/status propagation and traceability notes; **spec review 08** — **FAIL** (B3 dependency authority, N8–N10 range/links).
11. Correct the remaining approval/authority/range text; **spec review 09** — **FAIL** (B4 residual line), and **spec review 10** — **FAIL** (review-state propagation/link).
12. Propagate review state and authorization through the stable G-SPEC-REVIEW reference; run successive spec reviews from 11 onward (current state in `run.json`). The run directory and event log are the authoritative ledger; do not restate numeric gate status in this flow.
13. Developer approval (G-DECISIONS) — **granted 2026-12-06** for I6-D-01..22, I6-X-02 and the proposed dependencies; implementation authorized after G-SPEC-REVIEW passes.
14. Implement in Rust in small verified slices with real RED/GREEN evidence where behavior changes.
15. Run independent **verification** and **review** on a fixed snapshot; fix and re-gate.
16. Request explicit **developer acceptance**.
17. Consolidate, archive, commit and push only per approved authority; record receipts.

No implementation starts before G-SPEC-REVIEW and G-DECISIONS. A spec-review verdict is not developer acceptance. Passing tests are not acceptance. I7 does not start before I6 is accepted, consolidated, archived and published unless the developer explicitly changes the order.

## Scope size and slices

| Slice | Scope | Depends | Matrix families |
| --- | --- | --- | --- |
| SL1 | Git identity, v1 fingerprint, run init/snapshot/check/save/status/reconcile, shared lock, strict ordered JSON reader | — | `i6-run-*`, `i6-err-*` |
| SL2 | Event v1 schema/transitions, append/summary, canonical JSONL, corruption refusals | SL1 | `i6-events-*` |
| SL3 | Receipt v1 execution, timeout/signals, publication, verify, ancestry probe | SL1 | `i6-receipt-*` |
| SL4 | Plan v1 schema, DAG/depths/cycles, scopes, next/all, status/evidence CAS, plan commands | SL1 | `i6-plan-*`, `i6-evidence-*` |
| SL5 | TDD v1 append/order/classification, record IDs, verify, plan integration (`tdd: true`) | SL3, SL4 | `i6-tdd-*` |
| SL6 | Differential harness, black-box/fixtures, I1–I5 regression, security sweep, docs/help | SL1–SL5 | `i6-bound-*`, all negatives |

Each slice is not done because unit tests pass; its matrix rows need targeted or differential evidence. A slice that changes a shared format updates all affected fixtures.

## Tasks

| ID | Task | State | Evidence |
| --- | --- | --- | --- |
| I6-P1 | Open change and baseline reconciliation (I5 closure, current source, helper formats) | Done (2026-12-06) | This package; accepted I5 archive/publication; current HEAD |
| I6-P2 | Finalize five pillars and behavior/oracle matrix | Done | Five pillar files plus [oracle-matrix.md](oracle-matrix.md) |
| I6-P3 | Spec reviews 01–03 and corrections | Done — 01/02/03 FAIL | review 01/02/03 reports and findings maps |
| I6-P4 | Spec reviews and review-state propagation | **Tracked in `run.json`** | Review reports and findings maps under `docs/agents/runs/engine-task-state/` |
| I6-P5 | Developer decision approval (I6-D-01..22, I6-X-02, dependencies) | Done (2026-12-06) | Developer message: approve the set and start implementation after pendências; I6-D-22 approved during contract reconciliation on 2026-12-06 |
| I6-P6 | Implement SL1–SL6 | **Tracked in `run.json` (authoritative)** | Rust tests, fixtures, differential evidence |
| I6-P7 | Verification gate | **Tracked in `run.json` (authoritative)** | `factory_verifier` report on fixed snapshot |
| I6-P8 | Independent review gate | **Tracked in `run.json` (authoritative)** | `factory_reviewer` report on same snapshot |
| I6-P9 | Developer acceptance, consolidation, archive, publication | Accepted 2026-12-07; consolidation/archive/commit/push authorized (see run record) | Explicit acceptance plus authorized delivery receipts |

## Gates

| Gate | Required before | Evidence required | Status |
| --- | --- | --- | --- |
| G-SPEC-REVIEW | Dependent implementation planning | Five pillars complete; ENG-013–016/029 mapped; matrix reviewed; findings resolved; reviewed contract snapshot; decisions enumerated | **Tracked in `run.json` (authoritative)** |
| G-DECISIONS | Dependent implementation | Explicit developer approval of I6-D-01..22, the I6-X-02 timestamp narrowing and dependency additions | **Passed (2026-12-06)** |
| G-IMPL | Verification/review | SL1–SL6 with RED/GREEN; fixture/differential evidence; no unapproved dependency | **Tracked in `run.json` (authoritative)** |
| G-VERIFY | Developer acceptance | Required checks on a fixed snapshot; independent verifier report; gaps explicit | **Tracked in `run.json` (authoritative)** |
| G-REVIEW | Developer acceptance | Fresh independent reviewer on the same snapshot; blocking findings resolved | **Tracked in `run.json` (authoritative)** |
| G-ACCEPT | Consolidation/archive/publish | Explicit developer acceptance with scope/snapshot | **Passed — developer acceptance 2026-12-07** |
| G-CLOSE | I7 start | Archive/publication receipts per authority; roadmap/index updated | Archive 2026-12-07; publication tracked in run record |

## Decisions before implementation

Decided on 2026-12-06. I6-D-01..22, I6-X-02 and the dependencies were explicitly approved by the developer on 2026-12-06; this document records that approval and the implementation authorization after G-SPEC-REVIEW passes. The matrix uses `I6-DEF-*` for deferrals to avoid colliding with these decision IDs.

1. **I6-D-01 — Separate run-scoped plan with explicit authority.** Add `plan.json` v1 under the existing run directory. `run.json`/`events.jsonl` stay byte-compatible v1 with no new fields. Plan commands may read `run.json` only to validate run identity and branch; they never rewrite it and never use `run.json.tasks` as plan authority. `run save` never reads the plan; `run reconcile` reports the separation and duplicate task IDs without mutating either file. There is no automatic projection or multi-file transaction in I6. Plan criteria are execution-level; canonical acceptance criteria remain in the change contract.
2. **I6-D-02 — Additive plan evolution.** Task IDs, dependencies, owners, write scopes and `tdd` are immutable after creation; criterion IDs and statements are immutable after first use. `task plan update` may only append new tasks (`pending`, empty evidence) and new criteria to pending tasks. Existing status/evidence cannot be changed through plan update; `done` tasks are immutable. Status/evidence change only through `task status`/`task evidence` under CAS; identical updates are no-ops. A `done` task is terminal in I6.
3. **I6-D-03 — Deterministic eligibility.** `next` orders by longest dependency depth then task ID and returns `task`, `complete`, `blocked`, `in_progress`, `scope_overlap` or `invalid`. `task next`/`--all` require active-set scope disjointness (including running tasks) and return data status `scope_overlap` on conflict; the running transition fails `task_scope_overlap`. Overlap is an eligibility diagnostic, not a structural plan error.
4. **I6-D-04 — Scope grammar.** Write scopes are normalized project-relative POSIX prefixes. Absolute paths, empty segments, `.`/`..`, backslashes and symlinked managed parents are invalid. A dependent task may reuse its predecessor's scope; only concurrently eligible tasks must be disjoint.
5. **I6-D-05 — Exit classes.** Every native I6 command except `receipt exec` keeps 0 success, 1 operational/validation/blocked, 2 usage/configuration. `receipt exec` propagates the child status without remapping (`124` timeout, `126`/`127` spawn failure, `128 + signal` for signal termination); pre-spawn validation also returns 2, so a child exit 2 shares the status; receipt publication is the normal-path distinction and a post-child publication failure is stderr with no receipt. A richer global taxonomy (3/4/5) remains a later ADR.
6. **I6-D-06 — SHA-256 dependency.** Add `sha2` 0.10.x (MIT OR Apache-2.0, RustCrypto) for fingerprint and receipt hashes. It is widely used but not independently audited here; crate internals may use `unsafe`. If rejected, an in-tree implementation with standard test vectors is the fallback, equally unaudited, and needs a recorded decision.
7. **I6-D-07 — Timestamp dependency.** The approved dependency set includes `time` 0.3.x with `default-features = false` plus `std`, `parsing`, `formatting` (MIT OR Apache-2.0) as the preferred implementation for the pinned timestamp grammar and the recorded `I6-X-02` narrowing relative to the helper's broader `fromisoformat` acceptance. The implementation selected the permitted in-tree `time_util` fallback instead; `time` was not added. The grammar and `I6-X-02` narrowing remain as approved.
8. **I6-D-08 — Unix process-group dependency.** Add `libc` 0.2.x as a `cfg(unix)` target dependency for `killpg`, process-group creation and signal disposition. If rejected, receipts kill only the child and record the divergence; timeout/signal parity is then not claimed.
9. **I6-D-09 — Receipt-backed TDD.** Add `tdd.jsonl` v1 binding an explicit `record_id` and task/criterion/phase to an existing receipt path and SHA-256. RED rejects timeout, interruption, 124, 126, 127 and any negative (signal) exit as `tdd_environment_failure`; GREEN/refactor require exit 0. RED precedes GREEN; GREEN precedes refactor. The Engine never edits, deletes or backfills.
10. **I6-D-10 — TDD applicability.** A plan task declares `tdd: true` only when behavior-changing. Done then requires RED+GREEN per criterion; refactor is optional. Non-TDD tasks still require criterion evidence.
11. **I6-D-11 — Platform evidence.** Linux is executed and tested. macOS/Windows path, timestamp and process-group behavior is unit-modeled; native certification is deferred to I9.
12. **I6-D-12 — Shared lock and no concurrency.** All cooperating writers use `.run.lock`. Rust and Python never write the same run concurrently. Stale locks are reported and never auto-removed. Read-only status/validate/next/verify commands do not take the lock except `events summary`, which follows the helper and takes it for a consistent read.
13. **I6-D-13 — Receipt compatibility.** Receipt v1 matches `command_evidence.py` for shape, argv hash, snapshot, timeout and exit/interruption semantics; a signal-terminated child stores the raw negative wait status while the command exits `128 + signal`; timestamps/duration are normalized in differential evidence. Publication uses temporary + hard link and never overwrites.
14. **I6-D-14 — Evidence locality and stability.** Evidence locators are existing repo-relative regular, single-link, non-symlinked files with no symlinked parent. Receipt evidence stores SHA-256 and the observed exit/timeout/interruption/fingerprint/HEAD object. External URLs, remote evidence and arbitrary execution are out of scope.
15. **I6-D-15 — No implicit effects.** Engine-controlled paths perform no network, telemetry, model call, host dispatch, Git publication, credential access or database write. Only `receipt exec` spawns caller-supplied argv; its effects are caller-owned, not sandboxed or attested. No record/plan/evidence string is executed.
16. **I6-D-16 — New formats are Engine-owned.** `plan.json`/`tdd.jsonl` have no Python oracle and are not migrated into existing runs. Task commands report `plan_missing` until an explicit plan exists. `task plan show`/`task validate` still report invalid-plan diagnostics.
17. **I6-D-17 — No cross-record projection.** `run.json.tasks` and plan tasks remain separate; `DONE` in the run record is run-level completion, not plan completion. `run reconcile` reports plan incompleteness and duplicate task IDs. No automatic synchronization or multi-file transaction is claimed.
18. **I6-D-18 — Narrow compat routing.** Change `main.rs` so only a leading `compat` token is treated as the compat route, instead of rejecting any argument equal to `compat`; this lets I6 values and `receipt exec -- tool compat` work. Existing valid I1–I5 invocations are preserved; previously rejected non-leading `compat` values now reach their command. A regression test records the behavior change.
19. **I6-D-19 — In-tree ordered JSON.** Implement the ordered, duplicate-key-rejecting JSON reader/emitter in `src/strict_json.rs`; do not enable `serde_json/preserve_order` or add `indexmap`. The reader preserves member order for `run.json`/`plan.json`; events/TDD use canonical sorted keys. This keeps the approved dependency set unchanged.
20. **I6-D-20 — Evidence verification depth.** Receipt evidence is re-hashed by `task validate` and `task status done`; `task next` checks structure only. Non-receipt evidence has existence/kind checks but no digest. `task done` does not require the evidence snapshot to equal current; TDD ancestry remains the receipt-based check. This is an explicit limit, not a claim of semantic freshness.
21. **I6-D-21 — Plan output channels.** Structural failures for plan init/update and task status/evidence are error envelopes with exit 1 and no write; `task validate` returns `{valid,diagnostics}` data with 0/1; `task plan show` returns `{valid,plan}` data with exit 0 for a readable invalid plan and an error only for unreadable/malformed input; `task next` returns data `{status:"invalid",diagnostics}` for a readable invalid DAG and an error only for a missing/unreadable plan. `run status` exits 0 on a successful report even with findings; `run reconcile` exits 1 on findings.
22. **I6-D-22 — Embedded differential evidence (developer-approved 2026-12-06).** I6 differential checks live in the Rust integration suites (`init_bytes_match_python_helper`, `event_bytes_match_python_helper`, `receipt_fields_match_python_helper`) rather than a separate `test/differential_i6.py`. This supersedes only the separate `test/differential_i6.py` expectation; the remaining proof and production required commands are unchanged, and the checks still run against the installed Python helpers. The approval range is I6-D-01..22.

## Authority

- The developer authorized opening I6, writing the contract and running spec review on 2026-12-06. On 2026-12-06 the developer approved I6-D-01..22, I6-X-02 and the dependencies and authorized implementation after G-SPEC-REVIEW passes. Commit, push, merge, release and deployment remain unauthorized.
- Spec review, implementation, verification, review, acceptance, consolidation, archive, commit and push are separate steps. Only explicit developer acceptance covers the reviewed result and its recorded scope.
- The orchestrator alone writes the run record/events. Roles return evidence and invocation IDs; they do not write shared state.
- No historical run, event, timestamp or approval is fabricated. A missing capture is reported as a gap.
