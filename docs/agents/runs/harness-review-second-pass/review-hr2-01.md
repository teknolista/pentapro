# Peer review report — hr2-review-01

- Run: `harness-review-second-pass`
- Invocation ID: `hr2-review-01`
- Role: `factory-reviewer`
- Task: `hr2-t5-review`, attempt 1
- Record: `docs/agents/runs/harness-review-second-pass/run.json` v4 (`state: VERIFY`)
- Input fingerprint: `d4503bc923724061a052201ea141886a3eeba92b88ea8560f276d703f49c398b`
- Tested snapshot: `main` at `41ce17b135496aec58c3049a30050c36f9a1c627` plus working-tree changes `README.md` and `docs/agents/lessons-learned.md`, and untracked active change and run directories; Git index unchanged. Source hashes at review: `README.md` `e2899560f5c63472b5be74ab0fca8d55ed6b892e8ddde51ad576461c589b220c`; `docs/agents/lessons-learned.md` `7a2fffb4b94b452007d81ebb120a6710fe0aeb75dae9e005041405afa578dfbe`; proof `3a6f582bbebcdb95d74c355d7d92b10e3a833b5aff8d0ea2bba2088bfae51fad`.
- Snapshot note: `verify-hr2-01.md` and terminal verify events appeared during this review. They are excluded from source fingerprints; the source fingerprint remained `d4503bc...` and `run.json` remained v4 while this review ran.
- Verdict: **Changes requested** — 1 blocking finding and 5 non-blocking findings.

## Blocking findings

### HR2-REV-01 (P2, Blocking) — Contract and proof do not account for appended `LL-054`; proof contains a false criterion statement

- Location: `pentapro/changes/harness-review-second-pass/proof.md:7`; `pentapro/changes/harness-review-second-pass/change.md:8` and `:10`; `pentapro/changes/harness-review-second-pass/product.md:15`; `pentapro/changes/harness-review-second-pass/project.md:14`; `pentapro/changes/harness-review-second-pass/process.md:11`; actual `docs/agents/lessons-learned.md:658-682`.
- Trigger: Compare the accepted change contract and HR2-R1 criterion with the implemented lessons diff. The contract says the lessons file appends `LL-053` only (`change.md` scope, `process.md` HR2-T2, `project.md` risk mitigation), and `proof.md` line 7 says byte preservation proves "only `LL-053` appended at end". The implementation appends both `LL-053` and `LL-054` (+4628 bytes; entries count 54). `proof.md` line 23 and `run.json` `hr2-implementation` reason acknowledge `LL-053`/`LL-054`, contradicting `proof.md` line 7.
- Impact: The reviewed contract has no requirement or scope entry for `LL-054`; a verifier following the written HR2-R1 criterion cannot satisfy "only `LL-053` appended at end". Accepting this snapshot would archive a false proof statement and an untraced deliverable in a change whose purpose is record consistency.
- Evidence and confidence: Confirmed by `git diff -- docs/agents/lessons-learned.md`, the lessons JSON (`54` entries including `LL-053` and `LL-054`), byte-prefix check, and the contract text. Timestamps also show the lessons file was written after `hr2-spec-03` completed, so the added `LL-054` was not in the reviewed contract.
- Correction direction: Reconcile the contract and proof with the implemented `LL-054` (add it to scope/requirements/project/process/proof criteria and remove the "only `LL-053`" assertion), or remove `LL-054` from the delivered artifact. If the contract is changed, perform the targeted delta specification recheck required by `process.md`.
- Regression check: Re-run the lessons schema/boundary check, byte-prefix check, `validate_collection.py`, and inspect contract/proof text so every appended lesson is named consistently in requirements, scope and proof.

## Non-blocking findings

### HR2-REV-02 (P3, Non-blocking) — `LL-053` says advance authorization was recorded only in prose, ignoring run-record operation authorization fields

- Location: `docs/agents/lessons-learned.md:663` and `:665`; compare `docs/agents/runs/harness-review-followup/run.json` operations `hrf-commit` and `hrf-push`.
- Trigger: Read `LL-053`'s trigger statement that the developer's advance delivery authorization was recorded "only in `change.md`/`process.md`". The frozen `harness-review-followup/run.json` also records it in `operations[].authorization` (`"Developer request 2026-12-19: corrections + final factory-shipper invocation"` and `"Developer request 2026-12-19: normal branch push via factory-shipper"`).
- Expected / actual: Accuracy requires saying that authorization existed only as prose and free-text operation authorization strings, without an acceptance-type run-record gate of kind `review` and basis `all`. Actual wording says "only in `change.md`/`process.md`" and calls the acceptance basis not machine-visible, overlooking the operation authorization fields.
- Impact: The lesson's factual account of the prior run is overstated, though its prevention (record an explicit acceptance gate) remains valid.
- Evidence and confidence: Confirmed by direct inspection of the archived run record operations and gates. Operations strings are not a substitute acceptance gate, so the core lesson outcome is supported.
- Correction direction: Reword the trigger and cause to say the authorization appeared in change prose and commit/push operation strings but had no acceptance gate; keep the prevention unchanged.
- Regression check: Compare every factual locator in `LL-053` with the actual `harness-review-followup/run.json` fields before finalizing the lesson.

### HR2-REV-03 (P3, Non-blocking) — `LL-053` "observed result" states this run records `hr2-accept` before the gate exists

- Location: `docs/agents/lessons-learned.md:666`; `pentapro/changes/harness-review-second-pass/run.json` gates (only `hr2-spec`, `hr2-implementation`, `hr2-verify`, `hr2-review`); `process.md:15` HR2-T5b.
- Trigger: Read the "Correction and observed result" field at the fixed snapshot. `run.json` v4 has no `hr2-accept` gate; task `HR2-T5b` is still `pending`. The lesson sentence states in present tense that the `harness-review-second-pass` run records its own `hr2-accept` gate before SHIP/DONE.
- Expected / actual: An "observed result" field should describe observed facts or clearly marked future obligations. The gate is planned, not observed; if T5b were skipped, the frozen lesson would claim an unperformed correction.
- Impact: Minor evidence-accuracy gap in the lesson entry that documents acceptance-gate visibility; lifecycle task T5b already covers the missing gate before SHIP/DONE.
- Evidence and confidence: Confirmed by parsing `run.json` v4 and reading task T5b. `run_state.py check` currently exits 0 while `hr2-verify`/`hr2-review` remain pending; no acceptance gate exists yet.
- Correction direction: Either record `hr2-accept` (with the required kind `review`, basis `all`, snapshot and evidence quoting the developer request) before finalizing the lesson, or word this sentence as planned/future until the gate exists; ensure T5b still completes before SHIP/DONE.
- Regression check: Assert the `hr2-accept` gate fields in `run.json` before SHIP/DONE and confirm the lesson wording matches the observed gate.

### HR2-REV-04 (P3, Non-blocking) — Run task status and process checkboxes disagree with pending deliverables

- Location: `docs/agents/runs/harness-review-second-pass/run.json` tasks (`HR2-T1`–`HR2-T4` `done`, `HR2-T2` evidence `proof.md`); `pentapro/changes/harness-review-second-pass/process.md:10-16`; actual unmodified `docs/reviews.md`, `pentapro/proof/verification.md`, `pentapro/process/index.md`.
- Trigger: Compare `run.json` task states with `process.md`. `process.md` keeps every task checkbox `[ ]`, including `HR2-T1`–`HR2-T4`, which `run.json` marks `done`. `process.md` HR2-T2 includes updating `docs/reviews.md` and reconciling affected evidence/process records, but `docs/reviews.md` is unchanged from `HEAD` and the baseline pillar records are untouched (those items are also described as closure work in `project.md` and `HR2-T6`).
- Expected / actual: Task status/evidence and process checkboxes should describe the completed scope unambiguously; partial completion should not be marked as a fully done task whose text includes pending outputs.
- Impact: Record auditability drift only; project.md explicitly defers the review index and baseline reconciliation to closure, and T6 is still pending. No artifact is corrupted.
- Evidence and confidence: Confirmed from `run.json` v4, `process.md`, and `git status`/`git diff` (only `README.md` and `docs/agents/lessons-learned.md` modified). Expected closure obligations (docs/reviews entry, baseline records, archive, delivery) are legitimately pending at VERIFY.
- Correction direction: Align `process.md` task text/checkboxes with `run.json` (or defer those process items explicitly to T6) and record the exact completed scope/evidence for T2.
- Regression check: Before acceptance/closure, verify every `done` task's described deliverables exist and every pending deliverable maps to a pending task; confirm checkbox states match.

### HR2-REV-05 (P3, Non-blocking) — README "latest maintenance reviews" sentence becomes incomplete once this run is indexed

- Location: `README.md:1055`; `pentapro/changes/harness-review-second-pass/product.md:17` (HR2-R3 requires a `docs/reviews.md` entry for this run).
- Trigger: At closure, HR2-R3 adds the second-pass review entry to `docs/reviews.md`. The README sentence says "The latest maintenance reviews are the 2026-12-19 collection harness review and its follow-up"; after this behavior-neutral maintenance review is accepted and indexed, the newest maintenance review is this second-pass review, not only the prior two.
- Expected / actual: The README maintenance pointer should remain accurate after closure or be scoped to a dated baseline; the current wording matches HR2-R2 literally but is immediately stale once the required new review entry is added.
- Impact: Low reader-navigation inconsistency in maintenance history; links themselves resolve and no unrelated README content changed.
- Evidence and confidence: Strongly supported from the change type, HR2-R3, and the sentence semantics; no post-closure state exists yet.
- Correction direction: At closure either include the second-pass review in the README pointer or qualify the sentence as a baseline-dated pointer; keep links valid and avoid unrelated README edits.
- Regression check: After the review-index update, confirm the README's "latest" claim matches the newest entry in `docs/reviews.md` and `validate_collection.py` reports 0 issues.

### HR2-REV-06 (P3, Non-blocking) — Spec-review event timestamps conflict with the stated retry sequence

- Location: `docs/agents/runs/harness-review-second-pass/events.jsonl:1-6`.
- Trigger: Read the append-only event timeline: `hr2-spec-02-request` is recorded at `2026-12-19T12:10:47Z` and dispatched at `12:11:06Z`, while `hr2-spec-01-completed` is recorded later at `12:13:39Z`. The `hr2-spec-02` reason claims it follows correction of `hr2-spec-01`'s blocking findings, so the findings had to be observed before the retry was requested.
- Expected / actual: Terminal observation timestamps should reflect actual observed times; if completion was observed before the retry, its recorded `occurred_at` is late, or if not, the retry reason overstates knowledge. Each invocation is internally monotonic and the helper accepts the ledger; host receipts are unavailable.
- Impact: Event-derived elapsed time for `hr2-spec-01` (710 s) and overlap analysis may be inaccurate; all terminal events exist and the summary reports no open spec invocation.
- Evidence and confidence: Strongly supported from the ledger text; actual host observation times are unavailable, so this remains an event-record question rather than a proven fabricated event.
- Correction direction: Preserve append-only history; record a note or coverage gap if timestamps reflect delayed recording, and record terminal observations promptly before requesting a dependent retry in future dispatches.
- Regression check: Compare event timestamps with host/session receipts for the next dispatch sequence and verify a dependent retry request is not timestamped before the prior terminal observation.

## Coverage and checks

Reviewed surfaces: all six `pentapro/changes/harness-review-second-pass/` files; `docs/agents/runs/harness-review-second-pass/run.json` v4 and `events.jsonl`; the full `README.md` diff; the full `docs/agents/lessons-learned.md` diff and appended entries; `docs/reviews.md`; archived `harness-review-followup` and `collection-harness-review` run/change records; `pentapro/proof/verification.md`, `pentapro/process/index.md`, `pentapro/production/operations.md`; relevant helper scripts (`validate_collection.py`, `run_state.py`, `run_events.py`, `check_agent_profiles.py`); and the stated baseline facts.

Executed checks and observed results:

- `git status --short --untracked-files=all` and `git diff`: only `README.md` (1 line in/1 out, one added sentence) and `docs/agents/lessons-learned.md` (+26 lines at EOF); no tracked completed run or prior lesson edits; `git diff --check` exit 0.
- `python3 scripts/validate_collection.py`: exit 0, 1022 Markdown files, 2803 local links/anchors, 27 version checks, 0 issues (before this report existed; report added afterward).
- `cargo run --locked -- lessons check --lessons docs/agents/lessons-learned.md --json`: exit 0; parsed `{command,data,schema_version}`; 54 entries, 99 findings; `LL-053` and `LL-054` have no missing/invalid fields (statuses `proposed` and `validated in context`); all findings join an entry, 0 post-`LL-030` findings; `HEAD` bytes are an exact prefix of the new file (+4628 bytes).
- README bracket-free greps for both archive change-record paths succeeded; both targets exist; `git diff -- README.md` shows only the single maintenance sentence.
- `bash scripts/verify.sh`: exit 0; 1022 Markdown, 2803 links/anchors, 27 version checks, 0 issues; 67 in-scope files; 20 evaluation cases; 332 Python tests OK (14 skipped); 27 quiz and 4 OpenCode plugin Node tests OK.
- `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, and `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` (10 passed): all exit 0.
- `diff -rq -x __pycache__ skills .agents/skills` and `plugin .agents/plugin`: exit 0 empty; `check_agent_profiles.py --project .`: exit 0, 18/18 current, customized metadata on opencode `factory-implementer`, `factory-verifier`, `factory-shipper`.
- `run_state.py check --project . --run-id harness-review-second-pass`: exit 0 at v4; `scope` source `d4503bc...`, change `8e5f065c...`, all `7ae06f90...`. `run_state.py check` for `harness-review-followup`: exit 1 with the documented snapshot-drift message, as expected for the frozen completed run.
- `run_events.py summary` for `harness-review-followup`: 6 invocations, 0 open; for `harness-review-second-pass`: 5 invocations, spec/verify/review ledger parses (verify terminal event appeared during review); for `engine-i18-network-telemetry`: fails with the documented attempt-sequence regression, unchanged.
- Baseline facts verified: exactly five pre-rename run records retain root `/home/dever/workspace/teknolista/skills` (`factory-invocation-history`, `native-sdd-process`, `skills-harness-ship`, `skills-receipts-delivery`, `workspace-git-delivery`); `harness-review-followup` v8 has four gates with no acceptance gate; `collection-harness-review` has `rvw-accept`; `engine-i19-config-editor` has `i19-accept`; archived `harness-review-followup/process.md` T6 is unchecked; `gh run list` shows the four cited baseline workflow runs completed `success` on `330221c` and `41ce17b`.
- Preservation check: completed runs, archived changes, `docs/reviews.md`, and all `LL-001`–`LL-052` content remain byte-unchanged; only new files and the two authorized files changed.

## Coverage gaps and unverified premises

- Historical pre-fix `validate_collection.py` failure count (1022 Markdown, 1 issue) and the original link-shaped proof snippet cannot be independently reproduced because the active contract has no saved prior revision; current validator code inspection confirms it scans inline code spans and resolves links relative to the file's directory, and the event outcome corroborates the fix. The `hr2-spec-02` report is not persisted as a file.
- Baseline snapshot counts from the prior review (1016 Markdown, 2795 links, etc.) were not re-executed against `41ce17b`; current counts match the proof and the historical CI runs were verified through `gh`.
- No native Windows/macOS runtime, host/model trials, hosted CI after delivery, archive move, `factory-shipper` publication or receipt closeout were executed or observed because they occur after this review phase. `docs/reviews.md` currently lacks the second-pass entry, as expected before closure.
- The event-timestamp question in HR2-REV-06 cannot be resolved without host/session receipts.

## PDSA summary

- Plan: Establish the fixed source snapshot and review scope; read the six change records, run record/events, README/lessons diff, and applicable factory contracts; verify schema, links, gates, baseline facts, proof commands, and history preservation with read-only or safe checks.
- Do: Inspected all changed and relevant supporting files; ran validation, lessons JSON/prefix checks, README greps/diff, `verify.sh`, Cargo fmt/clippy/test/parity, installed-sync/profile checks, run-state/event helpers, baseline run-record scans, archived-history checks, and GitHub run-list verification.
- Study: All local gates pass and history is preserved; one blocking contract/proof inconsistency concerns undocumented `LL-054` and a false "only `LL-053`" proof statement, with smaller accuracy/bookkeeping issues in `LL-053` and the run/process/README records.
- Act: No source or shared run-record edits were made; findings are reported here for the orchestrator to resolve in one batch before acceptance. Only this review report was written.

## Lesson candidate for orchestrator

- Context and evidence: `harness-review-second-pass` snapshot `d4503bc...`; `proof.md:7` claims only `LL-053` appended while the implementation appends `LL-053` and `LL-054` after the spec gate.
- Cause confidence: Confirmed local record inconsistency; an implementation observation was turned into a new lesson without updating the active scope/requirement/proof text that still described the original single-lesson artifact.
- Correction/result: Recorded as a blocking review finding to be reconciled (or removed) before acceptance.
- Proposed prevention: When an implementation batch adds a new durable artifact or lesson beyond the reviewed contract, update the active contract scope/requirements and every exact-file/count assertion in proof in the same batch, and run the targeted delta spec recheck; grep proof text for "only" claims against actual appended artifacts.
- Limits and next check: Applies to factory change-record hygiene, not product behavior; confirm on the next acceptance snapshot that no proof assertion contradicts the actual diff and that every appended lesson maps to a requirement.
- Persistence status: Pending; orchestrator owns `docs/agents/lessons-learned.md` and must persist or reject the candidate.
