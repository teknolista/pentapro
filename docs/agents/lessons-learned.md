# Lessons learned

The main session/orchestrator maintains this project record. Factory agents return candidates and evidence; they do not write here. Write every persisted lesson entry in English, including its title and all fields, even when project specifications or conversations use another language. Translate and summarize relevant observations into English; retain technical identifiers and source quotes only when needed, with an English explanation. This applies to the project's lessons record in `docs/` or its approved equivalent and keeps lessons reusable for improving the PentaPRO skills. Keep proposed prevention separate from validated results. Lessons added after publication may remain local until the next authorized commit.

## Archived record (2026-12-21)

The previous living record, entries `LL-001` through `LL-070` (`LL-001`–`LL-068` from the baseline record plus `LL-069`–`LL-070` recorded during the 2026-12-21 maintenance), is preserved as historical evidence in [lessons-learned-archive-2026-12-21.md](lessons-learned-archive-2026-12-21.md). It is not rewritten or renumbered. New lessons start at `LL-071` and use the entry format below. The reset was requested by the developer on 2026-12-21 to collect lessons for upcoming sprints; deferred items were added to the [unified development plan](../pentapro-unified-development-plan.md).

## Entry format

- ID and date:
- Source role and task:
- Project, environment and snapshot:
- Trigger and observation:
- Evidence reference and gaps:
- Cause and confidence (confirmed or hypothesis):
- Correction and observed result:
- Proposed prevention and applicability limits:
- Status: proposed / in test / validated in context / superseded / discarded
- Next verification or supersession reference:

## LL-071 — Mechanically sweep every "all/every/remaining/byte-for-byte" claim before accepting a maintenance change

- ID and date: LL-071, 2026-12-21.
- Source role and task: `factory-spec` reviews `fhf-spec-01`/`fhf-spec-02` in `factory-hygiene-followup`; orchestrator correction batch.
- Project, environment and snapshot: PentaPRO collection at `6bc0390c98e471bcc14c32c6d21c92ba3cdd56fc` plus the hygiene working tree; `test/*.rs`, `docs/agents/lessons-learned-archive-2026-12-21.md`; Linux local checks.
- Trigger and observation: the contract/LL-069 claimed remaining/every integration test binary used child-process executable fixtures, but a source sweep found four more in-process writers; the archive was described as `LL-001`–`LL-070` from the baseline while HEAD had 68 entries and `LL-069`/`LL-070` were new.
- Evidence reference and gaps: `docs/agents/runs/factory-hygiene-followup/spec-review-fhf-01.md` B-01/B-02; test source sweep; archive prefix `head -n 870` compared with HEAD; archive SHA-256 `6619c7f9…` recorded in proof.
- Cause and confidence (confirmed or hypothesis): confirmed; universal scope/preservation claims were written from intent without mechanically enumerating final consumers or comparing archived bytes against the declared baseline.
- Correction and observed result: converted `version`, `workset_open`, `store_setup` and `worksets` writers to shared child-process helpers, documented POSIX sweep exceptions, recorded the baseline/new-entry split and archive hash, and corrected the lesson/contract wording; full Cargo/parity/focused checks passed.
- Proposed prevention and applicability limits: for every "all/every/remaining/byte-for-byte" claim, mechanically sweep matching source consumers and diff archived content against the declared baseline before acceptance, recording split and hashes. Applies to maintenance/evidence claims, not runtime correctness or universal race freedom.
- Status: validated in context
- Next verification or supersession reference: rerun source/archive sweeps whenever test fixtures or archived records change and bind the result to the tested snapshot.

## LL-072 — Synchronize lifecycle prose, task checkboxes, run gates and reviewed contract hashes in one batch

- ID and date: LL-072, 2026-12-21.
- Source role and task: `factory-spec` `fhf-spec-02` NB-01, `factory-verifier` `fhf-verify-01` N-01 and `factory-reviewer` `fhf-review-01` FHF-REV-02/FHF-REV-03 in `factory-hygiene-followup`.
- Project, environment and snapshot: PentaPRO collection at `6bc0390c98e471bcc14c32c6d21c92ba3cdd56fc`; active change/process, `run.json`, `events.jsonl`, proof; Linux local checks.
- Trigger and observation: after `fhf-spec-02` passed, `change.md`/`process.md` still said the delta review was pending and `FHF-T1` unchecked, the run snapshot/task index lagged, and the passed spec gate snapshot was newer than the contract hash the spec reviewer actually reviewed (`f32ddc6d…` → `1ce41ebd…` after editorial edits).
- Evidence reference and gaps: `spec-review-fhf-02.md` NB-01; `verify-fhf-01.md` N-01; `review-fhf-01.md` FHF-REV-02/FHF-REV-03; `pro5 run check`/`run status` and event history.
- Cause and confidence (confirmed or hypothesis): confirmed; record sync updated the run record/proof but not active lifecycle/task prose, and post-review editorial edits changed the contract hash without recording the reviewed baseline hash and delta.
- Correction and observed result: resaved the run record via Pro5 with current snapshot, aligned tasks/gates/next action, synchronized change/process/proof text, and recorded the reviewed contract hash plus editorial-only delta in gate evidence; `pro5 run check` passed and full gates reran.
- Proposed prevention and applicability limits: whenever a gate or lifecycle changes, update change, process, proof and run record atomically, run `pro5 run check`, and record reviewed-vs-final contract hashes when editorial edits follow a review. Applies to bookkeeping consistency, not evidence truth or runtime behavior.
- Status: validated in context
- Next verification or supersession reference: grep active lifecycle/next-action/checkbox text against `run.json` and rerun `pro5 run check` before each next gate or archive.

## LL-073 — Parse active workflow steps and mutate each required guard in static CI tests

- ID and date: LL-073, 2026-12-21.
- Source role and task: `factory-reviewer` `fhf-review-01` FHF-REV-01 in `factory-hygiene-followup`; orchestrator correction batch.
- Project, environment and snapshot: PentaPRO collection at `6bc0390c98e471bcc14c32c6d21c92ba3cdd56fc`; `scripts/tests/test_release_distribution.py`, `.github/workflows/engine.yml`; Linux local checks.
- Trigger and observation: the initial engine-workflow static test stayed green while in-memory mutations removed the standalone `cargo test --locked` step, commented out formatting, removed `workflow_dispatch`/macOS strict parity/`persist-credentials: false`, changed the checkout action SHA or reordered steps.
- Evidence reference and gaps: `docs/agents/runs/factory-hygiene-followup/review-fhf-01.md` FHF-REV-01 and mutation probes; updated test runs 6/6.
- Cause and confidence (confirmed or hypothesis): confirmed; assertions used raw string substrings/comment-inclusive text and did not test mutations or step order.
- Correction and observed result: switched to parsed active non-comment step commands, exact required commands, trigger keys, action pin, checkout credential setting, strict parity per platform and ordered required steps, with a mutation matrix that must fail each weakened variant; test passes 6/6.
- Proposed prevention and applicability limits: static CI/workflow guards should assert active parsed steps and include remove/comment/reorder/weaken negative controls for each required command and security setting. Applies to workflow syntax/contract checks, not proof that hosted CI actually executed or passed.
- Status: validated in context
- Next verification or supersession reference: extend the mutation matrix whenever a new required workflow command or security property is added; rerun focused workflow tests.

## LL-074 — Preserve confirmed run operations verbatim during receipt-only delivery closeout

- ID and date: LL-074, 2026-12-21.
- Source role and task: orchestrator performing bounded delivery closeout for `factory-hygiene-followup` after `fhf-ship-01`.
- Project, environment and snapshot: PentaPRO collection at primary commit `e248e487106a84b70844f90430b02b1327f5455d`; `docs/agents/runs/factory-hygiene-followup/run.json`, staged receipt closeout; Pro5 1.1.0.
- Trigger and observation: after updating the run record to mark commit/push confirmed, `pro5 delivery receipt --base e248e487… --staged --validate --json` exited 2 with `Confirmed operation history was removed or changed` because the already-confirmed `fhf-archive` operation observation had been edited.
- Evidence reference and gaps: durable evidence is `src/delivery_receipts.rs:299-304` (confirmed operation preservation), the `e248e48..b86fe0f` closeout diff (only run.json/events.jsonl changed; `fhf-archive` preserved) and closeout commit `b86fe0f892a4006f0edb53f96da54430ff8cca36`; the original staged validation error/result were ephemeral CLI observations reproduced by the rule above.
- Cause and confidence (confirmed or hypothesis): confirmed; the receipt validator requires every previously confirmed operations array object to remain identical; only planned operations may transition and other fields may update.
- Correction and observed result: restored the committed `fhf-archive` object verbatim while keeping planned commit/push transitions and final state, revalidated the staged index with `pro5 delivery receipt --validate` (exit 0, receipts mode), committed only run.json/events.jsonl and confirmed the remote administrative SHA.
- Proposed prevention and applicability limits: treat confirmed operations as frozen entries; during closeout update only planned operations, task/state/next-action fields and append events; run `pro5 delivery receipt --validate` on the exact staged index before the administrative commit. Applies to v1 receipt-only closeout; the checker validates structure/claims, not remote truth.
- Status: validated in context
- Next verification or supersession reference: validate the staged closeout before every administrative commit and preserve old confirmed operations byte-for-byte.

## LL-075 — Remove empty-record placeholders and assert their absence when populating a template

- ID and date: LL-075, 2026-12-21.
- Source role and task: `factory-spec` `flf-spec-01` B-01 review of `factory-lessons-followup`; orchestrator correction batch.
- Project, environment and snapshot: PentaPRO collection at `b86fe0f892a4006f0edb53f96da54430ff8cca36` plus the lessons follow-up working tree; `docs/agents/lessons-learned.md`; Pro5 1.1.0.
- Trigger and observation: after appending `LL-071`–`LL-074` to the reset lessons record, the file still contained `No lessons recorded yet.` immediately before the entries; `pro5 lessons check` returned 4 valid entries and zero findings because schema validation does not flag contradictory prose placeholders.
- Evidence reference and gaps: `docs/agents/runs/factory-lessons-followup/spec-review-flf-01.md` B-01; lessons record empty-state line preceding the four entries at reviewed snapshot; validator output 4 entries/0 findings.
- Cause and confidence (confirmed or hypothesis): confirmed; populating a templated record preserved its initial empty-state sentence, and the acceptance checks asserted entries/schema but not stale placeholder absence.
- Correction and observed result: removed the empty-state sentence, added a proof check that `No lessons recorded yet` is absent when entries exist, and revalidated the lessons schema/links; the record lists `LL-071`–`LL-075` with zero findings.
- Proposed prevention and applicability limits: when converting an empty template to a populated record, remove/replace empty-state prose and add an explicit absence/token assertion alongside schema validation. Applies to template-to-populated documentation/records; complements, not replaces, schema/link checks.
- Status: validated in context
- Next verification or supersession reference: grep populated records for leftover empty-state markers during review/closure and include the check in proof.

## LL-076 — Execute recorded verification regex commands exactly as written

- ID and date: LL-076, 2026-12-21.
- Source role and task: `factory-spec` `flf-spec-02` NB-01 review of `factory-lessons-followup`; orchestrator correction batch.
- Project, environment and snapshot: PentaPRO collection at `b86fe0f892a4006f0edb53f96da54430ff8cca36` plus the lessons follow-up tree; `pentapro/changes/factory-lessons-followup/change.md` and `project.md`; Linux local checks.
- Trigger and observation: the contract first recorded the script-sweep command with double-escaped regex dots (`\\.py`), which matched a backslash plus any character rather than `.py`; after correction it retained a prose abbreviation (`run_state\.py|...|prototype_tools\.py`), whose `...` alternative matches any three characters and exited 0 with thousands of matches under `skills/` while claiming no matches.
- Evidence reference and gaps: `docs/agents/runs/factory-lessons-followup/spec-review-flf-02.md` NB-01, `review-flf-01.md` FLF-REV-01 and one-line probes; the full nine-name single-escape command copied from the final record returned exit 1/no matches under `skills/`; full-repo provenance/history mentions are nonexhaustive and not active instructions.
- Cause and confidence (confirmed or hypothesis): confirmed; Markdown/escaping layers introduced extra backslashes, and the command was transcribed rather than copied from a real execution.
- Correction and observed result: replaced the abbreviated pattern with the full nine-name single-escape command, copied and executed that exact final-record command (exit 1/no matches under `skills/`), and recorded the exact command/status in proof/contract; alternative fixed-string `-F`/multiple `-e` patterns avoid escaping/abbreviation ambiguity.
- Proposed prevention and applicability limits: copy recorded grep/regex commands from actual shell history and execute them verbatim; reject prose abbreviations/wildcards such as `...` inside recorded `-E` patterns; prefer fixed strings/multiple `-e` patterns; distinguish exit 1 no-match from a broken expression and include a positive control. Applies to documented shell verification, not runtime behavior.
- Status: validated in context
- Next verification or supersession reference: rerun the exact copied command when editing regex-bearing proof text and verify a positive control matches expected input before relying on no-match.

## LL-077 — Model the active-to-archived lifecycle before adding stateful validation guards

- ID and date: LL-077, 2026-12-21.
- Source role and task: `factory-spec` `frf-spec-01` B-01 in `factory-review-followup`; orchestrator contract correction.
- Project, environment and snapshot: PentaPRO collection at `9f8daf1c023291a1708fd5c4cf9719d8ffc0af1b`; `src/run_state.rs`, 21 archived run records with empty-scope `change` gates; Linux local checks.
- Trigger and observation: the first contract required `pro5 run save` to reject empty-scope passed `change` gates, but existing stale-gate validation plus archival left no valid post-archive save path for a run whose specification gate was stamped while active; prior deliveries had worked around it by restamping to the empty-set digest.
- Evidence reference and gaps: `docs/agents/runs/factory-review-followup/spec-review-frf-01.md` B-01; `test/run_state.rs` new active→archived test; `src/run_state.rs` transition-aware save guard.
- Cause and confidence (confirmed or hypothesis): confirmed; the guard was designed from the isolated invalid state without tracing the run's own archive/publish/closeout save sequence or the historical workaround.
- Correction and observed result: save now preserves an identical previously passed `change` gate across archival and rejects only newly added or changed passed `change` gates; `pro5 run check` accepts the preserved gate; active→archived and negative controls pass.
- Proposed prevention and applicability limits: for stateful validation guards, search historical records for existing workarounds, model every producer/consumer of the rejected state through the full lifecycle, and require transition tests in addition to invalid-input controls. Applies to stateful validation/migration rules, not stateless parsers.
- Status: validated in context
- Next verification or supersession reference: extend lifecycle transition coverage when gate/basis states or archival rules change.

## LL-078 — Keep write-capable Pro5 record commands with the orchestrator owner

- ID and date: LL-078, 2026-12-21.
- Source role and task: `factory-spec` `frf-spec-01` B-02 in `factory-review-followup`; orchestrator contract correction.
- Project, environment and snapshot: PentaPRO collection at `9f8daf1c023291a1708fd5c4cf9719d8ffc0af1b`; `src/metrics.rs`, `skills/software-factory/references/{roles,retrospective}.md`.
- Trigger and observation: the first contract assigned `pro5 metrics record|summarize` to retrospective measurement, but `metrics record` appends `metrics.jsonl` while `factory-retrospective` is a read-only role and the orchestrator is the sole shared-record writer.
- Evidence reference and gaps: `docs/agents/runs/factory-review-followup/spec-review-frf-01.md` B-02; corrected references and `scripts/tests/test_instruction_ownership.py` read-only assertions.
- Cause and confidence (confirmed or hypothesis): confirmed; a command family name combined read and write actions, and ownership was stated at family granularity instead of per subcommand.
- Correction and observed result: only the orchestrator may invoke `pro5 metrics record`; the read-only retrospective may inspect/reference the ledger or run `pro5 metrics summarize`, never write; regression assertions cover the boundary.
- Proposed prevention and applicability limits: assign each command subcommand to an explicit owner when its family includes both read-only and mutating operations, especially for read-only roles. Applies to role/write-authority contracts, not command implementation semantics.
- Status: validated in context
- Next verification or supersession reference: recheck role write boundaries whenever a new mutating subcommand family is added to factory instructions.

## LL-079 — Disclose an orchestrator self-review when independent delegation is blocked

- ID and date: LL-079, 2026-12-22.
- Source role and task: orchestrator `FSR-T3` in `factory-sync-release` after the `factory-verifier`/`factory-reviewer` dispatches were blocked.
- Project, environment and snapshot: PentaPRO collection working tree over `34b223099bc63e6e439475728634553386d6926a`; OpenCode Go monthly usage limit blocking subagent execution; Linux local checks.
- Trigger and observation: the independent verifier and fresh reviewer subagents were dispatched but hit the account-wide monthly usage limit before producing reports; the run still needed verification/review evidence to proceed toward acceptance.
- Evidence reference and gaps: `docs/agents/runs/factory-sync-release/events.jsonl` (`fsr-verify-01-failed`, `fsr-review-01-failed`); `verify-fsr-01.md` and `review-fsr-01.md` (both labeled as disclosed self-reviews); the independence gap is real — no independent reviewer examined the code this round.
- Cause and confidence (confirmed or hypothesis): confirmed; an external billing limit, not a process or code defect, prevented the delegated roles from executing.
- Correction and observed result: the orchestrator performed the verification/review directly, labeled both reports as disclosed self-reviews, recorded the failed dispatches as events, and presented the limitation to the developer, who paused and then authorized the recommended corrections; all objective gates were rerun and green.
- Proposed prevention and applicability limits: when a host limit blocks a required independent role, record the dispatch failure, perform a disclosed self-review with objective rerunnable evidence, keep the independence limit explicit in gates and reports, and rerun an independent review in a successor sprint when capacity returns; never present a self-review as independent. Applies to delegation unavailability, not to roles that executed and produced findings.
- Status: superseded
- Next verification or supersession reference: independent role execution was reliably available in later runs (`delivery-closeout-classifier`, `factory-metrics-pilot`) and in the successor `factory-review-consolidation` (`verify-frc-01/02.md`, `review-frc-01/02/03.md`), including independent re-verification of `pro5 run check-records`; the fallback guidance remains historical and is not a routine substitute for available delegation.

## LL-080 — Classify lightweight lanes by eligibility, not only diff shape

- ID and date: LL-080, 2026-12-23.
- Source role and task: orchestrator review of the `factory-sync-release` closeout (`DCC-T1`) in `delivery-closeout-classifier`.
- Project, environment and snapshot: PentaPRO collection at `d32fe980574a2f3bb5bda44288ccb5ac679ec219`; `src/delivery_receipts.rs`, `.github/workflows/validate.yml`; GitHub Actions run `51206445921` observed failed.
- Trigger and observation: the direct-delivery records commit `d32fe98` changed only `docs/agents/runs/factory-sync-release/run.json` after the shipper dispatch failed on the host usage limit. `pro5 delivery receipt --github-output` printed `receipts_only=true` solely from diff shape, then CI ran receipt validation and failed with `Missing finished primary shipper invocation`, although `delivery-closeout.md` says direct delivery has no receipt-only lane and its records commit is an ordinary full-checked commit.
- Evidence reference and gaps: `git show --stat 847a65f..d32fe98`; `pro5 delivery receipt --base 847a65f --head d32fe98 --json/--github-output/--validate`; workflow run `51206445921`; `skills/software-factory/references/delivery-closeout.md`; disclosed self-review of the closeout sequence.
- Cause and confidence (confirmed or hypothesis): confirmed; the classifier checked only Git diff shape and ignored the lane's authority precondition (a finished primary `factory-shipper` invocation) that validation enforced later, so the full lane was never selected.
- Correction and observed result: the classifier now reads target `run.json`/`events.jsonl` from the index or compared commit, validates both, keeps the receipt lane for valid completed-shipper history or malformed/unfinished data, and classifies valid no-shipper direct delivery (including a failed shipper, events-only diff or absent `events.jsonl`) as `full` with an explicit reason; new staged/committed tests cover direct delivery, target-state reads, absent events and malformed/unfinished lanes; the real `847a65f..d32fe98` comparison now classifies `receipts_only=false`.
- Proposed prevention and applicability limits: for every lightweight or administrative lane, test the lane-selection predicate against the same authority precondition as validation, including direct/ordinary fallback, dirty working-tree isolation, absent optional history and malformed-input controls; malformed eligible data must fail validation rather than become a full-lane exemption. Applies to CI classifiers and conditional gates, not unconditional checks.
- Status: validated in context
- Next verification or supersession reference: rerun when receipt/closeout classification rules or CI conditions change; verify full-lane CI on a direct-delivery records commit and receipt-lane CI on a shipper-backed closeout.

## LL-081 — Measure with the existing run-local ledger before adding structural throughput controls

- ID and date: LL-081, 2026-12-23.
- Source role and task: orchestrator evaluation of `pentapro-agent-scale-engineering-proposal.md` and `FMP-T1`/pilot planning in `factory-metrics-pilot`.
- Project, environment and snapshot: PentaPRO collection at baseline `0f8a4690cfb65e1f73582cf8f349c0925c4e29ed`; Pro5 `metrics record|summarize`, `events summary`, `audit report`; archived run directories; Linux local review.
- Trigger and observation: the external X post described high-volume PR/merge-queue/CI tuning, but PentaPRO uses `pentapro` skill intake, direct main and serial orchestration; zero `metrics.jsonl` ledgers existed across baseline runs even though metrics commands and retrospective ownership were already documented, so no local observed baseline justified structural CI/queue changes.
- Evidence reference and gaps: proposal/evaluation; `src/metrics.rs`; baseline counts (66 tracked run.json, 65 events.jsonl, 0 metrics.jsonl across 67 baseline dirs); `docs/agents/runs/factory-metrics-pilot/pilot-baseline.md`; `docs/agents/runs/factory-metrics-pilot/metrics.jsonl`.
- Cause and confidence (confirmed or hypothesis): confirmed; tooling and instructions existed but measurement/adoption had not occurred, so efficiency claims relied on external anecdotes instead of local observations.
- Correction and observed result: bounded pilot guidance added using the existing Pro5 schema (orchestrator write, read-only retrospective, unknown/null/none, no new ledger/gate), three-run read-only baseline recorded, and initial/post-review run-local metrics recorded for this sprint; no structural CI/queue change adopted.
- Proposed prevention and applicability limits: before adopting throughput/parallelism/CI controls, record a small observed baseline with existing run-local mechanisms and compare comparable changes; keep unavailable data null and avoid single-run efficiency claims. Applies to process-efficiency proposals, not correctness/security gates that remain mandatory regardless of measurement.
- Status: validated in context
- Next verification or supersession reference: collect a few comparable future runs and review `metrics summarize`/retrospective evidence before reconsidering selective tests, CI tiers or parallel queues.

## LL-082 — Recompute proof counts and exact commands instead of copying prior summaries

- ID and date: LL-082, 2026-12-23.
- Source role and task: `factory-spec` `fmp-spec-01` N-02 in `factory-metrics-pilot`; orchestrator contract correction.
- Project, environment and snapshot: baseline `0f8a4690cfb65e1f73582cf8f349c0925c4e29ed`; `pentapro/changes/factory-metrics-pilot/proof.md`; current lessons check output.
- Trigger and observation: draft proof pre-filled lessons 10/0 and test counts copied from the prior archived proof while this change adds LL-081/LL-082 and new tests; it also abbreviated the lessons command without the required `--lessons` argument.
- Evidence reference and gaps: `docs/agents/runs/factory-metrics-pilot/spec-review-fmp-01.md` N-02; `pro5 lessons check --lessons docs/agents/lessons-learned.md --json` reported 10 entries before additions; bare `pro5 lessons check` returned `usage_error: --lessons is required`.
- Cause and confidence (confirmed or hypothesis): confirmed; planned proof content was derived from an earlier change instead of recomputing affected counts and copying exact executed command lines.
- Correction and observed result: proof now uses observed outcomes/placeholders until execution, exact command with `--lessons docs/agents/lessons-learned.md --json`, expected 12 entries/0 findings after LL-081/LL-082, and actual gate counts are recorded only after execution.
- Proposed prevention and applicability limits: when authoring a new change's proof, recompute every count affected by added/removed artifacts and copy exact verified command arguments from current checks; never paste prior proof summaries as current evidence. Applies to evidence/status bookkeeping, not runtime behavior.
- Status: validated in context
- Next verification or supersession reference: recheck proof counts against actual command output at verification/acceptance whenever artifacts are added or removed.

## LL-083 — Validate declared write-scope paths against the filesystem before specification review

- ID and date: LL-083, 2026-12-24.
- Source role and task: `factory-spec` `frc-spec-01` B-01 and lesson candidate in `factory-review-consolidation`.
- Project, environment and snapshot: PentaPRO collection at `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e` plus the active corrected contract; `pentapro/changes/factory-review-consolidation/process.md`, archived inputs.
- Trigger and observation: the first contract listed `docs/agents/runs/factory-metrics-pilot/inputs/*` in write scope even though the input files had moved under `pentapro/changes/archive/2026-12-23_factory-metrics-pilot/inputs/`, and omitted the change's future archive destination.
- Evidence reference and gaps: `docs/agents/runs/factory-review-consolidation/spec-review-frc-01.md` B-01; corrected `process.md`; filesystem `test -e`/Git status checks.
- Cause and confidence (confirmed or hypothesis): confirmed; the path was inferred from the related run directory without checking the post-archive location.
- Correction and observed result: write scope now names existing archive input/new note/archive destination paths and states other frozen files stay byte-unchanged; later spec delta accepted the correction.
- Proposed prevention and applicability limits: before spec review, verify every declared write-scope path/glob and exception against the actual filesystem/Git and future archive destination. Applies to narrow exceptions over moved/frozen records.
- Status: validated in context
- Next verification or supersession reference: recheck declared paths whenever records move or write scope changes; record the exact filesystem evidence in the contract/proof.

## LL-084 — Disclose hash normalization and third-party redistribution changes before relying on preservation hashes

- ID and date: LL-084, 2026-12-24.
- Source role and task: attached external review FMP-REV-01/N-05 evaluated in `factory-review-consolidation`.
- Project, environment and snapshot: PentaPRO collection at `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; `docs/agents/runs/factory-metrics-pilot/` and archived `inputs/`.
- Trigger and observation: inputs preserved as untracked developer files had recorded hash prefixes `4d12eb61…`/`968c0b72…`, but committing them after whitespace normalization produced different hashes (`f1e0e154…`/`bff4f6b3…`); the third-party post was also stored in full under the archive.
- Evidence reference and gaps: `docs/agents/runs/factory-metrics-pilot/inputs-disclosure.md`; `sha256sum` of current inputs; frozen run/change records unchanged; original full digests unavailable locally.
- Cause and confidence (confirmed or hypothesis): confirmed; normalization occurred between hash observation and commit, and no prohibition on full third-party text was recorded.
- Correction and observed result: added a dated disclosure note with available prefixes/sources, committed/current hashes, cause and irrecoverability limit; replaced only the full third-party post with an attributed summary and source link, preserving attribution; froze all other records.
- Proposed prevention and applicability limits: treat preservation hashes as evidence to recheck before committing moved inputs; disclose any byte normalization with old/new digests and avoid redistributing full external copyrighted text in repository records; record only evidence actually available. Applies to provenance of externally supplied inputs, not product behavior.
- Status: validated in context
- Next verification or supersession reference: recompute and disclose hashes whenever archived inputs change; validate links and confirm frozen files unchanged.

## LL-085 — Record run-local metrics before the primary commit and keep receipt-only closeout to existing run records

- ID and date: LL-085, 2026-12-24.
- Source role and task: `factory-spec` `frc-spec-01` B-02/NB-01/NB-03 and `frc-spec-02` NB-01/NB-03 in `factory-review-consolidation`.
- Project, environment and snapshot: PentaPRO collection at `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; `skills/software-factory` guidance and `src/delivery_receipts.rs`.
- Trigger and observation: new metrics-before-primary guidance initially conflicted with existing SKILL/execution/retrospective timing that placed retrospective/metrics after primary delivery/closeout; receipt-only lane accepts only existing run.json/events.jsonl, so a new/modified metrics.jsonl would be rejected or escape the lane; a dispatched retrospective return also must precede the freeze.
- Evidence reference and gaps: spec reviews `spec-review-frc-01.md` B-02 and `spec-review-frc-02.md` NB-01/NB-03; `src/delivery_receipts.rs`; updated guidance/tests.
- Cause and confidence (confirmed or hypothesis): confirmed; ordering rule was added locally without tracing all owner instructions and event-recording boundaries.
- Correction and observed result: aligned SKILL/execution/retrospective/delivery-closeout/roles and this change's tasks: record final run metrics before primary commit and include metrics.jsonl there; primary delivery → read-only retrospective return and event recording in existing run.json/events.jsonl → bounded receipt-only closeout/freeze; no post-closeout metrics record.
- Proposed prevention and applicability limits: for any artifact/lane ordering rule, search every owning guidance file and task sequence for temporal conflicts, place artifact creation before a lane that cannot carry it, and finish dispatched-role returns/events before freeze. Applies to multi-artifact closeout and receipt workflows.
- Status: validated in context
- Next verification or supersession reference: test closeout validation on staged records and check guidance/ordering consistency when metrics or retrospective steps change.

## LL-086 — Enforce read-only role boundaries at host permissions where supported without assuming shell isolation

- ID and date: LL-086, 2026-12-24.
- Source role and task: attached external review read-only-permissions finding evaluated in `factory-review-consolidation`.
- Project, environment and snapshot: PentaPRO collection at `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; Setup PentaPRO OpenCode templates and `scripts/tests/test_factory_agents.py`; OpenCode v2.6.7 probe.
- Trigger and observation: four read-only OpenCode role templates had no host permission restriction, so the host treated them like implementer with edit/write/patch allowed; instruction-only read-only is not a security boundary.
- Evidence reference and gaps: `opencode debug agents` probe on v2.6.7; template metadata tests; local mirror with three preserved model overrides; docs record legacy top-level `permission:` mapping and shell limitation.
- Cause and confidence (confirmed or hypothesis): confirmed; role templates expressed boundaries in prose only, and the host supports an edit-deny permission.
- Correction and observed result: added `permission: edit: deny` to the four read-only OpenCode templates only, tests assert positive/negative metadata and implementer/shipper omission; refreshed local mirror preserves model lines and host probe reports host edit denied while read/shell remain.
- Proposed prevention and applicability limits: where a host exposes role permission controls, enforce read-only edit/write denial at the host layer as defense-in-depth, keep tests for allowed roles, document host version/legacy mapping and re-probe after upgrades; shell remains allowed for checks and is not a full sandbox. Applies to host-specific role adapters, not a substitute for sandboxing or human approval.
- Status: validated in context
- Next verification or supersession reference: re-probe `opencode debug agents` after host version/template changes and keep metadata/tests synchronized.

## LL-087 — Generate and assert completeness for directory-derived indexes and mirrored guides

- ID and date: LL-087, 2026-12-24.
- Source role and task: `factory-verifier` `frc-verify-01` B02/B03/N03 and `factory-reviewer` `frc-review-01` B-01/B-02 in `factory-review-consolidation`.
- Project, environment and snapshot: PentaPRO collection working tree over `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`.
- Trigger and observation: archive README claimed a complete directory-derived index while linking only part of the 45 archived directories, and the packaged run-directory guide lacked the historical-exceptions section present in the tracked guide; the collection validator only checks existing links, and existing tests did not assert index completeness or packaged-guide exception clauses.
- Evidence reference and gaps: `verify-frc-01.md` B02/B03/N03; `review-frc-01.md` B-01/B-02; updated `pentapro/changes/archive/README.md`, `skills/setup-pentapro/assets/runs-readme.md`, and `scripts/tests/test_instruction_ownership.py`/`test_setup_pentapro_template.py`.
- Cause and confidence (confirmed or hypothesis): confirmed; completeness and cross-copy sync were assumed from prose rather than mechanically derived/asserted.
- Correction and observed result: generated the complete archive index from the directory listing, added a test requiring every archive directory link, copied the matching historical-exceptions section into the packaged guide, and added template assertions; focused tests pass.
- Proposed prevention and applicability limits: generate directory-derived lists from the filesystem, add completeness/sync assertions and negative controls, and verify mirrored guidance copies together; do not equate link validity with index completeness. Applies to derived documentation/indexes and packaged copies of tracked guides.
- Status: validated in context
- Next verification or supersession reference: rerun completeness tests whenever archive directories or packaged guides change; update the index on archival before acceptance.

## LL-088 — Recompute every recorded provenance hash after the last artifact edit

- ID and date: LL-088, 2026-12-24.
- Source role and task: `factory-verifier` `frc-verify-01` B01 and `factory-reviewer` `frc-review-01` B-03 in `factory-review-consolidation`.
- Project, environment and snapshot: PentaPRO collection working tree over `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; archived inputs disclosure.
- Trigger and observation: the disclosure note recorded `84ec647e…` for the replacement summary, but editing the summary's relative link afterward changed the actual SHA-256 to `41a8acd9…`; verification found the documented digest did not reproduce.
- Evidence reference and gaps: `verify-frc-01.md` FRC-V3-B01; `review-frc-01.md` B-03; `sha256sum` and `git show HEAD:<path> | sha256sum` checks.
- Cause and confidence (confirmed or hypothesis): confirmed; the hash was captured before the final content edit and not recomputed before acceptance.
- Correction and observed result: recomputed the final file digest and updated the disclosure note; verified proposal/current/committed hashes against filesystem and base Git blob; validation passes.
- Proposed prevention and applicability limits: compute all recorded hashes from final artifact bytes after the last edit and include an explicit hash-verification command in proof; distinguish recoverable current hashes from unavailable historical digests. Applies to provenance/evidence records, not cryptographic authenticity.
- Status: validated in context
- Next verification or supersession reference: rerun sha256sum/evidence comparisons whenever a referenced artifact changes; record final values in the acceptance proof.

## LL-089 — Verify full recorded digests, not prefixes

- ID and date: LL-089, 2026-12-24.
- Source role and task: `factory-reviewer` `frc-review-02` B-04 in `factory-review-consolidation`.
- Project, environment and snapshot: PentaPRO collection working tree over `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; provenance disclosure and archived third-party summary.
- Trigger and observation: the recorded historical committed post digest began with the correct `bff4f6b3…` prefix but was 62 hex characters (missing `cc`) and failed exact comparison with the base Git blob; the archived summary repeated the wrong token.
- Evidence reference and gaps: `review-frc-02.md` B-04; exact `git show 9c5af73…:<path> | sha256sum` comparison; `sha256sum` of current files.
- Cause and confidence (confirmed or hypothesis): confirmed; prefix matching was mistaken for full-digest verification, and the typo propagated into two documents.
- Correction and observed result: corrected both records to the full 64-character historical digest, recomputed and updated the current replacement post hash, and added a test checking only the complete archive index list; exact hash checks pass.
- Proposed prevention and applicability limits: extract recorded hex tokens, require 64 characters, and compare exact equality with `sha256sum`/`git show` for every recorded digest; do not treat prefix agreement as verification. Applies to provenance/evidence documentation, not cryptographic authenticity.
- Status: validated in context
- Next verification or supersession reference: rerun exact digest verification whenever referenced bytes or provenance notes change and record the commands/results in proof.

## LL-090 — Run the tracked whitespace check after accountability edits

- ID and date: LL-090, 2026-12-24.
- Source role and task: `factory-verifier` `frc-verify-03` FRC3-B01 and `factory-reviewer` `frc-review-04` B-01 in `factory-review-consolidation`.
- Project, environment and snapshot: PentaPRO collection working tree over `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; five reconciled baseline pillar files after archival.
- Trigger and observation: appending sections to already newline-terminated Markdown left an extra blank line at EOF in five files (`pentapro/process/index.md`, `product/features.md`, `production/operations.md`, `project/architecture.md`, `proof/verification.md`); `git diff HEAD --check` exited 2 with `new blank line at EOF` while untracked whitespace checks passed.
- Evidence reference and gaps: `verify-frc-03.md` FRC3-B01; `review-frc-04.md` B-01; `git diff HEAD --check` before/after fix.
- Cause and confidence (confirmed or hypothesis): confirmed; reconciliation edits appended a final newline without trimming the existing trailing terminator, and whitespace gates were not rerun after those documentation edits.
- Correction and observed result: trimmed each file to one trailing newline; `git diff HEAD --check` exit 0; `validate_collection.py` remained 0 issues.
- Proposed prevention and applicability limits: run the tracked whitespace/diff check (and repository verify script when proportionate) after the final documentation reconciliation edit; catches whitespace only, not content accuracy or snapshot bookkeeping. Applies to Markdown/prose closure edits.
- Status: validated in context
- Next verification or supersession reference: rerun whitespace and collection checks after every post-acceptance record/document edit and before closing the delivery receipt lane.

## LL-091 — Describe operational effects from observed state, not anticipated completion

- ID and date: LL-091, 2026-12-24.
- Source role and task: `factory-verifier` `frc-verify-03` FRC3-B02 and `factory-reviewer` `frc-review-04` B-02/B-03 in `factory-review-consolidation`.
- Project, environment and snapshot: PentaPRO collection working tree over `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; production operations baseline and closure run record.
- Trigger and observation: the accepted production baseline claimed local mirrors were refreshed and `~/.local/bin/pro5` rebuilt/installed `1.1.1` plus hosted CI evidence recorded, while the installed binary was still `1.1.0`, `run.json.operations` was empty, T5 was pending and `pro5 run check` reported a stale snapshot and pending `frc-accept`.
- Evidence reference and gaps: `verify-frc-03.md` FRC3-B02; `review-frc-04.md` B-02/B-03; `pro5 run status`/`run check` and `~/.local/bin/pro5 --version`.
- Cause and confidence (confirmed or hypothesis): confirmed; closure prose described intended T5 outcomes as present state before execution, and final acceptance/save ordering left the record stale.
- Correction and observed result: reworded operations to state T5 performs refresh/install and outcomes are owned by the run record after observation; fixed whitespace, then reconciled the run record snapshot/gates/tasks and reran `pro5 run check` clean.
- Proposed prevention and applicability limits: phrase post-acceptance operations as pending or procedure until the run record confirms observed effects, and perform the final run-record snapshot/gate save after the last document edit; limits: local record checks cannot authenticate external binary/CI claims. Applies to closure baselines and run records.
- Status: validated in context
- Next verification or supersession reference: verify final mirror/binary/remote/CI state directly and record observations in the run record before receipt-only closeout freezes it.

## LL-092 — Re-query CI for the exact commit and record observed status

- ID and date: LL-092, 2026-12-24.
- Source role and task: `factory-shipper` `frc-ship-01` lesson candidate and `factory-retrospective` `frc-retro-01` in `factory-review-consolidation`; guidance/scenario added in `factory-comprehensive-review`.
- Project, environment and snapshot: PentaPRO collection published primary `86c573b0a184f0cd83c8363ab3a496fab0df569b` on `origin/main`; GitHub Actions API queries through `gh`.
- Trigger and observation: the shipper's first `gh run list --commit` after push returned empty before GitHub created workflow entries (reported, not independently reproduced); subsequent queries observed `Validate skill collection` success and `Validate Pro5` queued/in-progress, with Windows/Rust later succeeding and macOS cancelled by hosted-runner capacity before steps. Pending CI at shipper return was recorded truthfully rather than inferred.
- Evidence reference and gaps: `frc-ship-01` completion event and `frc-retro-01` retrospective return; `docs/agents/runs/factory-review-consolidation/run.json` operations/events; workflow runs `51573975974`/`51573975901`; new guidance in `skills/git-ship/SKILL.md`/evals and software-factory closeout/SKILL references.
- Cause and confidence (confirmed or hypothesis): confirmed that queued/in-progress CI must not be treated as success and capacity cancellation is external; transient-empty query behavior is reported only, not locally reproducible. GitHub Actions entry creation is asynchronous relative to push/CLI return.
- Correction and observed result: added bounded post-push CI query/re-query guidance requiring exact commit run IDs/status/time, truthful pending external follow-up and no inference from absence/queue; added authored scenarios and mirror assertions. Not a claim of hosted workflow reliability.
- Proposed prevention and applicability limits: after push, query CI for the exact commit; if empty or queued/in-progress, re-query within a bounded interval and record observed state; never claim no CI triggered or success from absence/queued status; report unresolved CI externally without reopening frozen records. Applies to GitHub CLI/API observation timing; other providers need equivalent queries.
- Status: validated in context
- Next verification or supersession reference: on the next three comparable pushes, record initial and bounded re-query states; verify no premature success/no-CI claims and no excessive polling.

## LL-093 — Label fresh review assignments versus continued-session deltas

- ID and date: LL-093, 2026-12-24.
- Source role and task: `factory-retrospective` `frc-retro-01` finding on `factory-review-consolidation` reports; guidance/lesson adopted in `factory-comprehensive-review`.
- Project, environment and snapshot: PentaPRO collection working tree over `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; phase-1 run `factory-review-consolidation` events/reports and earlier runs `delivery-closeout-classifier`/`factory-metrics-pilot`.
- Trigger and observation: delta review reports (`review-frc-02.md`, `review-dcc-02.md`, `review-fmp-02.md`) called themselves "fresh" while their `events.jsonl` `agent_id` matched the prior review invocation in the same session. Final closure reviews `frc-verify-04`/`frc-review-05` did use new session IDs, but report labels did not distinguish context status.
- Evidence reference and gaps: `docs/agents/runs/factory-review-consolidation/events.jsonl` + `review-frc-02.md`; `docs/agents/runs/delivery-closeout-classifier/{events.jsonl,review-dcc-02.md}`; `docs/agents/runs/factory-metrics-pilot/{events.jsonl,review-fmp-02.md}`; updated roles/SKILL/scenarios in `factory-comprehensive-review`.
- Cause and confidence (confirmed or hypothesis): confirmed; report prose treated delta continuation as fresh and omitted observed agent/session IDs, while guidance only required a fresh reviewer without defining how delta continuations must be labeled.
- Correction and observed result: guidance now requires reports/gates to state `fresh assignment` or `continued-session delta` plus observed agent/session ID, permits same-session only as labeled continuation and requires fresh context for initial implementation and final closure reviews when available; this run's `fcr-spec-02` report labels itself continued-session delta; tests/scenarios pin wording. Frozen reports remain unchanged.
- Proposed prevention and applicability limits: record context status and observed agent ID from actual dispatch events in every review/gate report; verify event IDs when auditing independence; fresh context is still not proof of independent human/model or correctness. Applies to factory review/delta reporting, not to developer acceptance which is a human decision.
- Status: validated in context
- Next verification or supersession reference: audit the next multi-round run's reports/gates against events agent IDs; success means truthful context labels, fresh initial/final review where available and no misleading independence claim.

## LL-094 — Define the pre-primary metrics cutoff explicitly before recording the ledger

- ID and date: LL-094, 2026-12-24.
- Source role and task: `factory-retrospective` `fcr-retro-01` finding and `factory-spec` `ffr-spec-01` B-03/B-04 in `factory-followup-review`.
- Project, environment and snapshot: PentaPRO collection at `bb5a59bb9e02f119e85af889e8c9afdae0277d13`; `docs/agents/runs/factory-comprehensive-review/{metrics.jsonl,events.jsonl,run.json}`; `skills/software-factory/` guidance.
- Trigger and observation: the comprehensive-review ledger was captured before closure-delta verification/review and reported 7 retries/4 verifier/4 reviewer invocations while the final event summary reported 9 retries/6 verifier/6 reviewer; an initial follow-up contract requirement to capture the "final event summary" before the primary commit was infeasible because shipper, local-refresh, retrospective and closeout events occur after that commit and receipt-only closeout cannot modify `metrics.jsonl`.
- Evidence reference and gaps: `fcr-retro-01` return in `docs/agents/runs/factory-comprehensive-review/{run.json,events.jsonl}`; `verify-fcr-06.md`/`review-fcr-06.md`; `spec-review-ffr-01.md` B-03/B-04; updated `skills/software-factory/{SKILL.md,references/roles.md,references/retrospective.md,references/delivery-closeout.md,references/execution.md,evals/scenarios.md}`.
- Cause and confidence (confirmed or hypothesis): confirmed; pre-primary ledgers cannot contain later events, and ambiguous timing/coverage wording allowed an inconsistent "final summary" expectation.
- Correction and observed result: guidance now defines an explicit pre-primary observation cutoff after the last source-changing verification/review/closure-delta step and before the primary commit, requires capturing/reporting the event summary at that cutoff, excludes and discloses later shipper/retrospective/closeout events, allows `coverage: complete` only for the declared pre-primary window covering the full intended scope, requires `partial` for omitted/unavailable portions, and requires an earlier capture to declare its cutoff with `partial`. This run applies the cutoff after closure-delta review and before shipping.
- Proposed prevention and applicability limits: before recording a pre-commit ledger, list later events that cannot be included, declare the observation window in the record/return, and choose coverage for that window only; never present a pre-primary ledger as whole-run coverage. Applies to metrics/evidence timing, not gate truth or post-publication accounting.
- Status: validated in context
- Next verification or supersession reference: on the next representative run, compare pre-primary metrics counts/cutoff with `pro5 events summary`, verify later shipper/retrospective/closeout events are disclosed separately, and confirm no `complete` claim covers omitted events.

## LL-095 — Report per-command exit status and expected nonzero outcomes in evidence summaries

- ID and date: LL-095, 2026-12-24.
- Source role and task: `factory-reviewer` `fcr-review-06` FCR-CL-06-N1 and `factory-spec` `ffr-spec-02` N-01 in `factory-followup-review`.
- Project, environment and snapshot: PentaPRO collection at `bb5a59bb9e02f119e85af889e8c9afdae0277d13`; `docs/agents/runs/factory-comprehensive-review/{verify-fcr-05.md,verification evidence}`; `pentapro/changes/factory-followup-review/{production.md,proof.md}`.
- Trigger and observation: `verify-fcr-05.md` reported a batch including `pro5 run reconcile` as exit 0, but `run reconcile` intentionally exits 1 while required gates or closure invocations are open; separately, shorthand acceptance commands omitted mandatory `--base`/`--lessons`/`--run-id` arguments and failed with exit 2 despite matching intended concepts.
- Evidence reference and gaps: `review-fcr-06.md` FCR-CL-06-N1 (frozen report preserved); reproduced exit 1 for open-gate `run reconcile` and exit 2 for missing required arguments; corrected full commands in `factory-followup-review` contract/proof/guidance.
- Cause and confidence (confirmed or hypothesis): confirmed; aggregated batch summaries hid a command-specific nonzero status, and abbreviated command descriptions omitted required arguments.
- Correction and observed result: contract/proof/guidance use exact full commands; verification summaries should capture each command's exit code and annotate expected nonzero outcomes instead of aggregating heterogeneous Pro5 commands into one status. Frozen historical reports remain unchanged.
- Proposed prevention and applicability limits: record command lines with their own exit statuses (or explicit expected-findings annotations) in new evidence; do not rewrite frozen reports; distinguish expected validation findings from tool/usage failures. Applies to evidence reporting, not command exit semantics themselves.
- Status: validated in context
- Next verification or supersession reference: inspect the next run's verification/closure evidence for per-command statuses or explicit expected-nonzero annotations and confirm no required CLI argument is abbreviated in contract acceptance commands.

## LL-096 — Capture event timestamps from the host clock and separate handoff wait from invocation duration

- ID and date: LL-096, 2026-12-24.
- Source role and task: `factory-retrospective` `ffr-retro-01` finding P2 in `factory-followup-review`; guidance, scenario, exception note and lesson persisted in `factory-final-audit`.
- Project, environment and snapshot: PentaPRO collection at `fee1803a55a7d33076ecaa4b2bf462ee8b2439cf`; frozen `docs/agents/runs/factory-followup-review/events.jsonl`; Software Factory invocation-event and retrospective references.
- Trigger and observation: `ffr-spec-01-request` recorded `occurred_at` `2026-12-24T15:00:00Z` while its observed `dispatched` event was `2026-12-24T17:15:44Z` (an artificial 8,144-second gap); the request time had been pre-filled rather than captured when appended, skewing phase-duration interpretation.
- Evidence reference and gaps: `docs/agents/runs/factory-followup-review/events.jsonl` lines 1–2 and `run.json` retrospective outcome; maintained exception note in `docs/agents/runs/README.md`; updated `skills/software-factory/references/{invocation-events.md,retrospective.md}` and authored scenario. The actual request instant and reason for the wait are unrecoverable from the frozen bytes; do not infer them.
- Cause and confidence (confirmed or hypothesis): confirmed that the recorded request timestamp was pre-filled (it predates dispatch by more than two hours); the cause of the artificial gap is a synchronization defect and any real handoff wait is unknown.
- Correction and observed result: preserved the frozen ledger unchanged, documented the known historical exception, and added guidance requiring actual host-clock `occurred_at` at append (no prefill/backdate/copy/rounding), separate request→dispatch handoff-wait reporting, dispatch→terminal invocation duration only, and disclosure of component intervals for preserved gaps.
- Proposed prevention and applicability limits: capture event timestamps at append from the observed host clock; compute invocation durations only from dispatched→terminal observations; report request→dispatch waits separately and never fold unexplained gaps into duration; disclose preserved historical gaps rather than rewriting bytes. Applies to factory telemetry/evidence timing, not clock authentication or recovery of lost timestamps.
- Status: validated in context
- Next verification or supersession reference: audit the next factory run's event ledger for monotonically observed timestamps, real dispatch/terminal intervals, separate handoff-wait reporting and no placeholder timestamps; preserve documented exceptions unchanged.

## LL-097 — Serialize or isolate concurrent full build/test suites sharing a target

- ID and date: LL-097, 2026-12-24.
- Source role and task: `factory-verifier` `ffr-verify-01` N-02 and `factory-retrospective` `ffr-retro-01` finding P3 in `factory-followup-review`; guidance/scenario/lesson persisted in `factory-final-audit`.
- Project, environment and snapshot: PentaPRO collection working tree during `factory-followup-review` implementation verification on source `8cc40265…`; `test/i17.rs:4898` (`update_switch_hosted_copilot_confirmation_paths`); local Linux Rust/Cargo environment.
- Trigger and observation: one transient PTY test failure occurred while another factory role was active in the shared checkout/target; the unchanged code passed isolated and full reruns during the same verification round.
- Evidence reference and gaps: `docs/agents/runs/factory-followup-review/verify-ffr-01.md` N-02 and rerun evidence; prior retrospective P3; updated `skills/software-factory/references/execution.md` and authored scenario. Parallel activity is temporal correlation only; the underlying PTY race/cause was not proven.
- Cause and confidence (confirmed or hypothesis): confirmed transient failure and passing isolated/full reruns; cause unconfirmed and not proven to be concurrent Cargo/target contention.
- Correction and observed result: added guidance that parallel read-only roles sharing a checkout serialize or isolate full timing-sensitive build/test suites using shared target/cache directories; on an unchanged-code transient failure record the observation and isolated/full rerun outcomes without claiming an unproven cause; scenario/tests pin the rule. This change uses serialized full Cargo gates to avoid overlap.
- Proposed prevention and applicability limits: name shared target/cache/exclusive resources in delegation and choose serial or isolated full-suite execution when timing-sensitive; rerun unchanged-code failures isolated/full and keep test integrity (never weaken/skip). Applies to shared-workspace concurrency, not a claim that all PTY flakes stem from load.
- Status: in test
- Next verification or supersession reference: in the next verification/review pairing, confirm full Cargo/test suites are serialized or isolated and record any transient unchanged-code failures with isolated/full reruns and cause confidence.

## LL-098 — Distinguish aggregate change-scope hash from single-file digest when stamping change gates

- ID and date: LL-098, 2026-12-24.
- Source role and task: `factory-spec` `ffa-spec-02` lesson candidate in `factory-final-audit`.
- Project, environment and snapshot: PentaPRO collection at `fee1803a55a7d33076ecaa4b2bf462ee8b2439cf` plus `factory-final-audit` contract; `sha256(change.md)` `3bb4946…` versus `pro5 run scope` aggregate `change` `eeb7ec5b…`; `src/run_state.rs` gate-basis validation and `skills/software-factory/references/run-records.md`.
- Trigger and observation: role packets quoted a file-only contract digest while `ffa-spec` uses `basis: change`, which Pro5 validates against the six-file aggregate `change` hash; stamping the single-file digest would fail or misrepresent the exercised scope.
- Evidence reference and gaps: `docs/agents/runs/factory-final-audit/spec-review-ffa-02.md` N-01 and `run.json` `ffa-spec` gate evidence; LL-072 already covers reviewed-vs-final contract hash recording.
- Cause and confidence (confirmed or hypothesis): confirmed confusion between a single file digest and the aggregate change-scope gate hash; the semantic review scope was the full six-file contract.
- Correction and observed result: report both hashes distinctly, apply non-normative clarity notes before stamping, recapture `pro5 run scope --json`, and stamp `ffa-spec` initially with the aggregate `change` hash (`6e16c478…`) while recording the reviewed aggregate hash (`eeb7ec5b…`) in the gate reason/report; later non-normative task/closure bookkeeping recaptured the aggregate contract snapshot (observed `bc9cc016…` after T2 bookkeeping; `run.json` is authoritative for the current gate value).
- Proposed prevention and applicability limits: capture `pro5 run scope --json` before specification dispatch and gate stamping, label the aggregate `change` hash separately from the per-file contracts map, stamp change-basis gates with the aggregate value, and recapture after any contract edit; record reviewed-vs-final hashes and distinguish initial spec stamp from later non-normative bookkeeping snapshots. Applies to gate bookkeeping, not semantic review or evidence truth.
- Status: validated in context
- Next verification or supersession reference: on the next active change, verify every passed `change`-basis gate snapshot equals the final `pro5 run scope` aggregate `change` value and that reports/lessons distinguish aggregate and file digests as well as initial versus bookkeeping snapshots.

## LL-099 — Pin ordering words in mutation clauses and label dirty-worktree scope guards

- ID and date: LL-099, 2026-12-25.
- Source role and task: `factory-verifier` `mcl-verify-01` non-blocking observations and `factory-reviewer` `mcl-review-01` MCL-REV-01/02/03/06 in `multi-change-sprint`.
- Project, environment and snapshot: PentaPRO collection working tree on source `5bff13b4f7f40e9c34e18a0b806139ce759047a9615f0ca973de9c09008d0149`; `scripts/tests/test_instruction_ownership.py` and `scripts/tests/test_setup_pentapro_template.py`.
- Trigger and observation: an isolated mutation changing `Before opening the first change` to `After opening the first change` still passed ownership tests because only the announcement phrase was pinned; committing out-of-scope changes under `src/` and `.github/agents/` after HEAD moved left the dirty-worktree scope guard empty; byte-budget proximity assertions (`template + "x"*20 > 19500`, `root_section + "x"*10 > 1800`) would fail after harmless shrinkage while the `<=` guards still passed.
- Evidence reference and gaps: `docs/agents/runs/multi-change-sprint/verify-mcl-01.md`, `review-mcl-01.md`, `verify-mcl-closure-01.md`, `review-mcl-closure-01.md` and the isolated probes recorded in the reviewer return.
- Cause and confidence (confirmed or hypothesis): confirmed; the clause matrix pinned the announcement phrase without its ordering words, the path guard compared only the working tree to HEAD, and budget negative controls depended on current file proximity.
- Correction and observed result: added the timing phrase to mutation-pinned assertions, removed the proximity assertions while retaining the `<=` guards, and qualified the scope-guard evidence as active-worktree/dirty-versus-HEAD only rather than committed branch-vs-base protection.
- Proposed prevention and applicability limits: include ordering/timing words in the same mutation-pinned clause; test byte guards through predicate or synthetic boundary inputs rather than current proximity; state the comparison base for changed-path guards or add an explicit base diff when persistent CI protection is required. Applies to static instruction/test guards, not runtime behavior or semantic review truth.
- Status: validated in context
- Next verification or supersession reference: on the next instruction/test change, verify ordering-word mutations fail and budget tests accept synthetic below/at/above-limit inputs without depending on current file size.
