# Lessons learned

The main session/orchestrator maintains this project record. Factory agents return candidates and evidence; they do not write here. Write every persisted lesson entry in English, including its title and all fields, even when project specifications or conversations use another language. Translate and summarize relevant observations into English; retain technical identifiers and source quotes only when needed, with an English explanation. This applies to the project's lessons record in `docs/` or its approved equivalent and keeps lessons reusable for improving the PentaPRO skills. Keep proposed prevention separate from validated results. Lessons added after publication may remain local until the next authorized commit.

## Format compliance note (2026-12-09)

The read-only `pro5 lessons check` validates this record against the current lesson field schema. Entries written before that schema use older label sets and prose status values; the Engine reports them as legacy findings (for example missing applicability-limits fields and non-enum status text) and never rewrites them. The [entry format](#entry-format) below is authoritative for new entries: use every field and one status value (`proposed`, `in test`, `validated in context`, `superseded` or `discarded`). Treat findings reported on legacy entries as a known historical gap, not as permission to rewrite accepted history.

## Validity and implementability review

The [2026-12-11 triage](lessons-triage-2026-12-11.md) classifies the 33 entries present at review time by present validity, implementable artifact type, existing control and disposition. It does not rewrite historical prose; `LL-012` is retired by a new review, and the four actionable preventions are implemented.

## Legacy schema boundary and check policy (2026-12-11)

Decision: `LL-001`–`LL-030` are frozen historical entries written before the current field schema. `LL-031` onward must use every current field and one status value. `pro5 lessons check` may report the pre-boundary entries as legacy findings; those findings are informational and are not a merge gate. The record is never rewritten to satisfy the checker, and a superseded lesson gets a new entry that names the superseded ID. New entries that produce findings inside the current schema do block adoption until corrected.

## LL-001 — Distinguish host sandbox failures from helper regressions

- Date: 2026-11-21.
- Source: main-session maintenance review; legacy logger CLI test execution.
- Context: Linux host sandbox, Python 3.12.6 and Node 27 alpha; synthetic temporary files only.
- Observation/evidence: Node `spawnSync` reported EPERM; three CLI tests failed while the same synthetic CLI launched by Python passed. A separately authorized retry outside that restriction passed all original 15 tests. See [maintenance evidence](../history/reviews/maintenance-review-2026-11-21.md).
- Cause/confidence: confirmed environment restriction for that execution; not proof that every CLI error has this cause.
- Correction/result: inspect subprocess error/status and repeat only within an authorized boundary. Preserve real failing assertions; a later attachment-redaction regression was independent and needed a code fix.
- Prevention hypothesis: report process-launch errors separately from helper exits so environment restrictions are visible before modifying code.
- Status: validated in context; proposed general prevention.
- Next check: reproduce on the intended CI runtime and retain an ordinary invalid-input control. Never bypass required project gates or broaden permissions merely to turn tests green.


## LL-002 — Review every consumer of a changed specification owner

- Date: 2026-11-22.
- Source: native-sdd-process integrated review, NATIVE-01 and NATIVE-02.
- Context: collection migration from direct root drafting to active-change authorship; published implementation a012b2b76453d6736ad474eebf8f72d8e274895d.
- Evidence: [integrated review](runs/native-sdd-process/integrated-evidence.md) and [retrospective](runs/native-sdd-process/retrospective.md). UI/discovery/generic routes and mandatory-helper wording conflicted with the new contract; corrections and focused independent re-review passed.
- Cause/confidence: incomplete propagation across callers is plausible, medium confidence; a broad source audit is not proof of every model path.
- Proposed prevention: inventory callers and output destinations before an ownership migration; inspect companion prompts/examples as well as primary entrypoints. Owner: migration implementer/reviewer.
- Status: proposed; correction validated in this context, broader prevention unmeasured.
- Next check: use the caller inventory in a later migration and retain independent review for conflicting destinations/helper requirements.
- Persistence/publication: this entry is local post-publication bookkeeping, not part of a012b2b.

## LL-003 — Check closure state separately from link validity

- Date: 2026-11-22.
- Source: native-sdd-process closure review, NATIVE-CLOSE-01.
- Evidence: [closure check](runs/native-sdd-process/closure-evidence.md). Links/preservation checks passed while archive index and preserved PRODUCT still described pending acceptance/implementation; corrected states passed separate re-review.
- Cause/confidence: stale workflow text across moved records, confirmed for this closure; not evidence that publication failed.
- Proposed prevention: compare archive disposition, approval and current execution receipts separately from path/anchor checks. Preserve historical instructions as contextual snapshots instead of rewriting immutable history. Owner: orchestrator.
- Status: proposed; local correction observed, repeated prevention effectiveness unmeasured.
- Next check: exercise a future completed/cancelled archive and inspect wording against authoritative receipts.
- Persistence/publication: local post-publication entry, pending a future authorized commit; do not republish merely to add it.

## Publication context

Dated persistence/publication notes below describe each entry's original observation, not a current pending-work queue. Some late entries were subsequently committed. Inspect actual Git state and the current owning run; never rewrite a completed run or repeat a confirmed push merely to make an old note current.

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


## LL-004 — Validate permanent instruction sections in their destination context

- Date: 2026-11-23.
- Source role/task: factory_retrospective, retrospective-1; factory-invocation-history implementation and consumer adoption.
- Context: Setup PentaPRO 2.2.0 / Software Factory 1.1.0; source publication 24f83cc1ac0cda9ea2f9b8a9ca9cc508c7e90448 and local adoption in eight projects.
- Evidence: [independent correction review](runs/factory-invocation-history/review-final.md), [adoption review](runs/factory-invocation-history/rollout-review.md), [consumer checks](runs/factory-invocation-history/consumer-update.md).
- Observation/cause/confidence: confirmed locally. An H2 extraction initially absorbed temporary template guidance; insertion into an existing instruction file could also absorb its unheaded introduction.
- Correction/result: explicit boundaries for generic setup and existing project context; source-template and destination-insertion regressions passed. All eight planned and installed manifesto sections matched the intended permanent content; reruns changed nothing.
- Proposed prevention: validate exact extracted section content after insertion into fresh and customized destinations, including an unheaded introduction, while preserving unrelated guidance.
- Limits/status: local correction validated; prevention across future templates remains proposed. No model-compliance or motivational benefit measured.
- Next verification: apply these destination-context controls to the next template insertion and compare the resulting section before delivery.
- Persistence/publication: local post-publication lesson; do not recommit/push solely to include it.
- Historical note: the manifesto sections referenced here were removed in Setup PentaPRO 2.6.0; this entry remains as dated evidence.


## LL-005 — Establish installation provenance before replacing package files

- Date: 2026-11-23.
- Source role/task: factory_retrospective, retrospective-1; reviewed eight-project PentaPRO adoption.
- Evidence: [adoption review](runs/factory-invocation-history/rollout-review.md), [actual consumer results](runs/factory-invocation-history/consumer-update.md) and six disposable updater controls recorded there.
- Observation/cause/confidence: confirmed design risk in the draft updater. Matching arbitrary old upstream blobs can classify an intentional local reversion as stock; no real-project loss occurred because the draft was corrected before application.
- Correction/result: use the actual installed baseline or an exact whole-package match to the identified pre-change published baseline; preserve unknown differences as conflicts. Stale-lock and intentional-reversion controls passed; all eight actual adoptions had no unresolved conflicts and matched the published source afterward.
- Proposed prevention: retain accurate installed revision/hash metadata and review a concrete preservation plan before bulk updates.
- Limits/status: fixture behavior and this adoption validated in context; future upgrades and general prevention remain unmeasured/proposed.
- Next verification: rerun both stale-lock and intentional-local-reversion controls on the next package update; verify hashes and preserved local decisions.
- Persistence/publication: local post-publication lesson; no additional publication merely to include it.

## LL-006 — Compare host role bodies as well as installed skill packages

- Date: 2026-11-23. Source: main-session eight-project documentation/tooling review.
- Evidence: [maintenance evidence](runs/workspace-git-delivery/maintenance-evidence.md). All 192 installed skill packages matched current source while several local host role profiles still required the retired workflow; 84 profiles needed reconciliation.
- Cause/confidence: confirmed propagation gap in the inspected files. Prior package equality and invocation-paragraph updates did not establish whole-role workflow consistency. This does not establish which profiles a host actually selected.
- Correction/result: compare the complete workflow body for each selected host against its packaged owner; preserve model/effort metadata and explicit custom runtime requirements. Updated known paragraphs and verified matching bodies plus a zero-operation second plan.
- Proposed prevention: inventory each configured host adapter during collection updates, classify custom differences before writes, and check both package bytes and role-body semantics.
- Status: correction validated locally; generalized prevention and runtime impact remain unmeasured. Next check: repeat during a later upgrade and inspect real host discovery separately.

## LL-007 — Check named workflow owners against the shipped catalog

- Context/trigger: factory-quality-upgrade split UI ownership; a setup template named nonexistent `ui-design-desktop` while Markdown links passed.
- Evidence/snapshot: current [review](runs/factory-quality-upgrade/review.md), baseline6eaf9b9; catalog-to-template regression failed on desktop before correction and passed on terminal. UI presentation assets were also restored and tested in all exports.
- Cause/confidence: confirmed local mismatch; link checks do not parse plain backticked owners or ensure migration asset completeness.
- Correction/result: compare routed template owners with actual plugin skill paths; require each UI owner and its metadata in exports. Independent re-review found no remaining blocker.
- Prevention/limits: retain these semantic/export checks during future migrations; they do not prove every prose reference or real host discovery. Next verification: rerun on the next ownership change and inspect any new routing surface.

## LL-008 — Verify timeout, cancellation and blocked reads separately

- Context/trigger: new command receipt wrapper and PTY pilot had distinct process-lifecycle gaps despite timeout tests.
- Evidence/snapshot: [review](runs/factory-quality-upgrade/review.md), [pilot](runs/factory-quality-upgrade/pilot.md) and final helper/pilot regressions in the current maintenance; baseline6eaf9b9.
- Cause/confidence: confirmed: SIGINT/SIGTERM did not originally reach a detached child group, and a later communicate timeout could not bound an earlier blocking PTY read.
- Correction/result: signal-aware owned-group cleanup/reap and interruption receipt/status; monotonic/select PTY deadline and output bound. Negative controls verify no delayed descendant effect after cancellation/timeout.
- Prevention/limits: test actual failure properties independently, retaining clean controls. POSIX process groups cannot contain intentionally escaped sessions or handle SIGKILL/host crashes. Windows behavior is unvalidated. Next verification: rerun the lifecycle regressions after process-launch/capture changes.


## LL-009 — Check every static root component before canonicalization

- Date: 2026-11-26. Source: Engine I1 independent reviewer/verifier and implement-02.
- Trigger and evidence: the first Engine implementation rejected a symlink as the selected root but accepted a symlink in an intermediate component, writing 22 scaffold files at its destination. An ordinary nested file named pentapro also incorrectly stopped ancestor discovery. See [first review](runs/engine-foundation/review-first.md) and [correction](runs/engine-foundation/correction.md).
- Cause/confidence: confirmed in this local implementation; checking only the final path component before canonicalization hid earlier symlink traversal, and marker detection conflated files with specification directories.
- Correction/result: inspect root components before canonicalization and distinguish ordinary marker files from unsafe symlink markers. Regression assertions failed before correction and passed afterward; 11 integration tests passed in the implementer run. Final independent gates remain separately recorded.
- Proposed prevention/limits: test absolute and relative intermediate links, link-plus-parent traversal, and executable-directory discovery at the actual CLI boundary. Static checks and cooperating locks do not provide a sandbox against hostile concurrent replacement.
- Status: correction validated locally; prevention across future writers remains proposed. Next check: final independent corrected-snapshot verification and later descriptor-relative hardening.

## LL-010 — Verify source-language parser semantics with a pinned oracle

- Date: 2026-11-27. Source: Engine OpenSpec read compatibility, independent review and provisional retrospective.
- Context/evidence: [first review](runs/engine-openspec-read/review-first.md), [correction](runs/engine-openspec-read/correction.md), [final review](runs/engine-openspec-read/review-final.md). Rust whitespace and line-separator behavior differed from JavaScript in observable requirement parsing; the initially passing corpus missed those cases.
- Cause/confidence: source-language lexical behavior was not fully represented in the initial fixtures; confirmed for U+FEFF, U+0085, U+2028 and U+2029 on this port.
- Correction/result: source-compatible handling and differential RED/GREEN regressions passed locally against the pinned OpenSpec reference. Finite examples do not prove complete parser equivalence.
- Proposed prevention: prepare a source-language lexical semantics corpus before the next parser or delta port and compare real executable boundaries. Status: proposed; next verification: exercise the controls on the next parser change and retain any counterexamples.

## LL-011 — Bind differential tests to an identified oracle and isolated fixtures

- Date: 2026-11-27. Source: Engine OpenSpec read compatibility, independent verification and provisional retrospective.
- Context/evidence: [first verification](runs/engine-openspec-read/verification-first.md), [second correction](runs/engine-openspec-read/correction-second.md), [final verification](runs/engine-openspec-read/verification-final.md). The initial harness accepted an arbitrary oracle and reused a project root despite requirements for pinned source and independent fixtures.
- Cause/confidence: harness requirements were incompletely implemented; confirmed by source inspection in this run.
- Correction/result: the harness checks the upstream SHA and clean checkout, records binary/build and Node identities, and compares independent fixtures; wrong-revision and dirty-checkout controls passed. Hashes identify bytes but do not establish build provenance.
- Proposed prevention: make oracle identity, independent fixtures and mutation controls fail closed before comparing outcomes. Status: proposed; next verification: repeat wrong-ref, dirty-ref and mutation controls after a future harness change. Evidence is local to Linux and does not establish general effectiveness.

## LL-012 — Match publish dispatches to the role gate before dispatching

- Date: 2026-12-02. Source: Engine OpenSpec validation run, shipper invocation `ship-i3-01`.
- Context/evidence: [run record](runs/engine-openspec-validate/run.json) (record v24-v28) and [event ledger](runs/engine-openspec-validate/events.jsonl) (`ship-i3-01-*`). The shipper role text required proving `gpt-6-luna` with high effort from host metadata; the host runs Muse Spark with no such attestation.
- Cause/confidence: dispatching a publish role to a host that cannot satisfy its gate; confirmed by the read-only stop with state preserved and no mutation attempted.
- Correction/result: the stop was accepted as correct; the gate was relaxed to the current session model by developer decision (option C) across agent profiles, setup references and skill docs; a re-dispatched shipper (`ship-i3-02`) published commits `9a6d5a9` and `208d05a`, both verified on `origin/main`.
- Proposed prevention: before dispatching publish work, compare the role's stop conditions against the actual host/model metadata, or relax and document the gate first. Status: proposed; next check: confirm the next ship dispatch starts without a model-gate stop.
- Limits: single case; does not establish which model is best for publishing.

## LL-013 — Treat diff-check whitespace notes in authored Markdown as informational

- Date: 2026-12-02. Source: Engine OpenSpec validation run, shipper invocation `ship-i3-02`.
- Context/evidence: staged review of 83 files; `git diff --check` flagged trailing whitespace that is intentional Markdown hard-break double-spacing in the new authored docs.
- Cause/confidence: two-space line breaks are valid Markdown but indistinguishable from stray whitespace to the check; high confidence for prose docs.
- Correction/result: left untouched to preserve rendering; recorded as informational in the ship return.
- Proposed prevention: document that `diff --check` whitespace notes in authored `.md` docs are non-blocking unless the project adopts a no-hard-break style. Status: proposed; next check: apply the rule on the next docs-heavy commit.
- Limits: applies only to prose docs, not code.

## LL-014 — Re-run stale-token sweeps verbatim on policy-phrase removal rounds

- Date: 2026-12-02. Source: Engine OpenSpec validation run, review invocations `review-i3-12`/`review-i3-13`.
- Context/evidence: [review receipt](runs/engine-openspec-validate/review-i3-12.md) found a surviving `Terra/Sol/Luna` prescription in `README.md:249` after a fix round that claimed the session-model wording was complete; [follow-up receipt](runs/engine-openspec-validate/review-i3-13.md) confirmed the fix and a clean re-sweep.
- Cause/confidence: the fix round grepped too narrowly and missed one file; confirmed by the exact before/after diff.
- Correction/result: replaced with session-model wording consistent with `factory-setup.md:28`; renewed sweep across `README.md` and `skills/` returns only provenance, false-positive and intentional-guard hits.
- Proposed prevention: keep the old-token grep list in the change record and re-run it verbatim on fix rounds; token sweeps catch known stale phrases, not novel prescriptions. Status: proposed; next check: reuse the sweep on the next policy-phrase removal.
- Limits: single project; sweep lists must be maintained per removal.

## LL-015 — Bind docs-only follow-ups to pinned hashes and reuse prior controls by hash equality

- Date: 2026-12-02. Source: Engine OpenSpec validation run, verification invocation `verify-i3-13`.
- Context/evidence: [verification receipt](runs/engine-openspec-validate/verification-i3-13.md). The only delta since the fully evidenced PASS was a README paragraph; engine binary (`7c562304…`), fixtures (`065c4910…`), fuzz (`7d6aa9ac…`) and sources were hash-identical, so the prior BOM-mutant control transferred by hash equality while the live matrix re-ran once to bind the new snapshot (`180/180` dual-Node, 82/82 probes, 36 cargo + 165 script tests green).
- Cause/confidence: re-running every control for a prose-only delta wastes independent capacity; hash equality on the exact normalization under test is sufficient transfer for that control; high confidence for this normalization only.
- Correction/result: assert source/fixture hash equality first, then run the live matrix once to bind the new snapshot.
- Proposed prevention: for docs-only deltas, pin engine/fixture/source SHAs and reuse prior mutant controls by hash equality. Status: proposed; next check: apply on the next docs-only follow-up and confirm the mutant still matches by hash.
- Limits: transfer covers only the unchanged normalization, not general equivalence or oracle provenance.

## LL-016 — Retain predecessor hashes when replacing shared evidence artifacts

- Date: 2026-12-02. Source: Engine OpenSpec validation run, spec invocations `spec-confirm-i3-12.md` and `spec-confirm-i3-13.md`.
- Context/evidence: the regenerated 45-case fixture results replaced the 43-case predecessor without retaining its hash, so "prior 43 cases unchanged" rested on reconstruction rather than direct diff; the stronger current 45/90 and 450 regenerations were proven byte-identical from the pinned oracle instead.
- Cause/confidence: in-place replacement without predecessor hashes; confirmed by reviewer and spec notes in this run.
- Correction/result: bound confirmations to recomputed fingerprints before/after, stated dispatched vs current versions, and carried engine hashes; no false continuity claimed.
- Proposed prevention: record superseded hashes before replacement and state regenerate-from-oracle as the decisive check. Status: proposed; next check: retain the predecessor hash on the next evidence regeneration.
- Limits: inapplicable if the oracle or generator itself changed.

## LL-017 — Add the negative test in the exact trigger state after a duplicate resolver is found

- Date: 2026-12-05. Source: Engine extended-parity run, verification `verify-i5-09` and review `review-i5-09`.
- Context/evidence: [review-i5-08](runs/engine-extended-parity/review-i5-08.md) found a second, unguarded project-config reader in `view.rs`; the fix routed every config/schema/tasks/`.openspec.yaml` read through `read_regular`. [Verification-i5-09](runs/engine-extended-parity/verification-i5-09.md) confirmed with `strace` that the FIFO fixture reached six `statx` calls and zero `openat`, proving the test exercised the guarded path rather than passing without touching the read.
- Cause/confidence: two resolvers existed and the first regression test did not enter the duplicate branch; confirmed by the reviewer's line anchors and the strace probe.
- Correction/result: guarded both resolvers; added the negative FIFO case in the exact trigger state (active change without `.openspec.yaml`, plus the no-project global-config fallback); re-verified no hang and no `openat`.
- Proposed prevention: after a review finds a duplicate resolver, add the negative non-regular-file test in the exact trigger state and probe both in-project and fallback branches; confirm the fixture reaches the read with `strace` or equivalent. Status: proposed; next check: apply on the next guarded-read change.
- Limits: Linux/POSIX FIFO behavior; does not cover the metadata-to-open TOCTOU window.

## LL-018 — Keep recorded suite counts synchronized across every artifact

- Date: 2026-12-05. Source: Engine extended-parity run, verification `verify-i5-09` finding F4.
- Context/evidence: `proof.md`, `process.md` and `index.md` still stated 473 cargo tests while the expanded suite had 477; the final verification found the drift and the artifacts were reconciled.
- Cause/confidence: the count was updated in one owner and not the others; confirmed by comparing the recorded number with the gate output.
- Correction/result: all three artifacts now state 477; the gate remains bound to the actual suite output.
- Proposed prevention: after a suite-size change, grep every artifact for the previous count before closing; treat the gate output, not prose, as the authority. Status: proposed; next check: reuse on the next test-count update.
- Limits: single project; counts change with every added test.

## LL-019 — Enumerate accepted exceptions in every absolute negative boundary

- Date: 2026-12-09.
- Source role/task: factory-spec, `spec-i9-01` specification review of `engine-full-parity`.
- Context: PentaPRO Engine I9 contract; repository baseline `43f833fc8a73b323d7d1ecff79870ee0e5dd7224`; reviewed change snapshot `2a102964f7b35cea6cd1a29d38dfa10bb9d65915ebbed3e0a3858dec589601ec`.
- Trigger and observation: the contract claimed "no Git mutation / no host dispatch / no global writes" while accepted I4 `store setup --init-git`, I5 `workset open` and I6 `receipt exec` produce exactly those effects; the absolute wording would have made accepted behavior look like an I9 violation.
- Evidence reference and gaps: [spec-review-i9-01](runs/engine-full-parity/spec-review-i9-01.md), findings B1 and B2, with source anchors in `src/compat/store/setup.rs`, `src/compat/workset/cli.rs` and `src/receipts.rs`.
- Cause and confidence: confirmed by source and accepted matrices; incomplete exception inventory, not a disagreement about intent.
- Correction and observed result: I9-R52/I9-R56, I9-D-04, I9-BOUND-02/03 and the project security section now scope the prohibition to "no new" effects and enumerate the accepted I4/I5/I6 inventory; a focused recheck accepted the correction.
- Proposed prevention and applicability limits: diff every absolute negative boundary against the accepted baseline and list exceptions with evidence; applies to incremental contracts, not to genuinely new surfaces.
- Status: proposed.
- Next verification: reuse the exception-inventory checklist in the next contract that adds a safety boundary.

## LL-020 — Mechanical ledgers need a selector, one canonical path and strict schema before approval

- Date: 2026-12-09.
- Source role/task: factory-spec, `spec-i9-01` and `spec-i9-02` reviews of `engine-full-parity`.
- Context: PentaPRO Engine I9 parity ledger; pinned OpenSpec 2.2.0 registry SHA-256 `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`.
- Trigger and observation: the first contract compared free-text surface names against the registry, placed the ledger at a path that broke the S1 check, and left `human_review`/probe execution undefined; the recheck still found key-grammar and coverage-direction ambiguity.
- Evidence reference and gaps: [spec-review-i9-01](runs/engine-full-parity/spec-review-i9-01.md) B5/B6 and [spec-review-i9-02](runs/engine-full-parity/spec-review-i9-02.md) NB-4..NB-6.
- Cause and confidence: confirmed by attempting to derive a check from the contract text; the ledger lacked a machine-readable key and an explicit lifecycle path.
- Correction and observed result: canonical `surface_key` grammar, `kind`/`matrix`/`decision`/`probe`/`human_review` fields, registry-hash enforcement, a single active-change→consolidated transition and a strict probe manifest are now specified; a focused recheck accepted the correction in substance.
- Proposed prevention and applicability limits: prototype the inventory check against the real registry before approving a parity contract, and keep one canonical artifact path with an explicit transition test. Applies to generated contract inventories; does not prove behavioural parity.
- Status: proposed.
- Next verification: run the prototyped check against the approved contract and record the remaining gap.

## LL-021 — High-risk mutation contracts need locking and durable recovery for the no-run case

- Date: 2026-12-09.
- Source role/task: factory-spec, `spec-i9-01` and `spec-i9-02` reviews of `engine-full-parity`.
- Context: I9 archive/consolidation design; accepted I6 transaction and lock helpers.
- Trigger and observation: the first draft relied on a journal only when a PentaPro run existed, had no lock and no per-target hashes; a crash after some main-spec writes could leave an uncertain tree and concurrent archives could interleave. The recheck also separated stale-lock preflight from failure injection.
- Evidence reference and gaps: [spec-review-i9-01](runs/engine-full-parity/spec-review-i9-01.md) B3 and [spec-review-i9-02](runs/engine-full-parity/spec-review-i9-02.md) NB-2.
- Cause and confidence: confirmed by reading the archive design and the accepted lock implementation; a durable journal is required independently of a software-factory run.
- Correction and observed result: I9-R14/R55, I9-ARCH-14..19 and I9-D-07 require a root exclusive lock, a durable project-contained journal with per-target pre-state/hashes, explicit `archive recover`, stale-lock preflight, cross-cwd resolution and failure/concurrency tests.
- Proposed prevention and applicability limits: apply a mutation checklist (lock, durable journal, backup, partial-effect report, crash and stale-lock tests) at the spec gate. Covers process death and concurrent writers, not multi-file power-loss atomicity.
- Status: proposed.
- Next verification: exercise the checklist during S4 implementation and record RED/GREEN failure-injection evidence.

## LL-022 — Re-run ID, range, anchor and cross-reference checks after every batch correction

- Date: 2026-12-09.
- Source role/task: factory-spec, `spec-i9-02` recheck of `engine-full-parity`.
- Context: post-correction contract snapshot `e7c0ba2d5a2522f01e395acfee697b0485431e038af562ebfe767cd6eb82b65e`.
- Trigger and observation: the batch fix left four orphan matrix rows, an `I9-ACCEPT-01..33` range that included non-existent rows, and decision summaries that stopped at `I9-D-22` while the authoritative table had 25 decisions.
- Evidence reference and gaps: [spec-review-i9-02](runs/engine-full-parity/spec-review-i9-02.md) NB-3 and NB-7; a later read-only conformance review repeated the summary/orphan observation.
- Cause and confidence: confirmed by recomputing the ranges and identifiers; the edits were applied per finding without a whole-document ID pass.
- Correction and observed result: orphan rows were mapped, `I9-D-23..25` were added to the summaries, `I9-DIST-10` was mapped to I9-R37, and the stale "round 2 pending"/gate text was reconciled before approval.
- Proposed prevention and applicability limits: after any batch contract edit, expand every range, verify duplicate/missing IDs, check links/anchors and compare summary tables against their authoritative table. Applies to human-readable contracts and generated inventories.
- Status: validated in context (the post-edit check found and corrected the drift).
- Next verification: run the same expansion check after the S1 ledger and matrix cross-reference are authored.

## LL-023 — Port Unix-only APIs behind one helper and keep Linux behavior pinned

- Date: 2026-12-09.
- Source role/task: factory-implementer, `engine-full-parity` S10 cross-platform port.
- Context: PentaPRO Engine I9; Linux reference host; Windows cross-target check.
- Trigger and observation: `cargo check --target x86_64-pc-windows-msvc` failed with 92 errors from unconditional `std::os::unix` imports, link counts, mode bits and signal/process-group handling.
- Evidence reference and gaps: [s10-platform-evidence](runs/engine-full-parity/s10-platform-evidence.md); local all-target compilation and Linux tests, but no native macOS/Windows runner execution.
- Cause and confidence: confirmed by compiler output; platform properties were spread across modules instead of one boundary.
- Correction and observed result: `src/platform.rs` now owns link/mode/byte-open/file-token helpers; Unix keeps precise checks, Windows uses explicit documented fallbacks; process signals stay cfg(unix) and Windows uses `child.kill()`. Linux suite remains green.
- Proposed prevention and applicability limits: introduce a platform helper before porting, let the cross-target compiler drive the split, and re-run the native suite after each batch. Cross-compilation is not native certification.
- Status: validated in context; native runner evidence remains open under G-XPLAT.
- Next verification: attach the macOS/Windows CI run IDs when runners execute.

## LL-024 — Do not widen documented input grammar to make a fixture pass

- Date: 2026-12-09.
- Source role/task: factory-implementer, `engine-full-parity` S12 performance corpus.
- Context: I1–I8 documented a conservative `[a-z]+` spec-ID restriction; the first 10k-requirement corpus used `capability-000` names.
- Trigger and observation: `show capability-000` was refused as an unsupported spec identifier; a local grammar change would have made the fixture pass by silently broadening accepted behavior.
- Evidence reference and gaps: [s12 performance evidence](runs/engine-full-parity/performance.md); the documented divergence remains in the archived I1 product record.
- Cause and confidence: confirmed by comparing the corpus ID with the documented grammar; the fixture was wrong for the current accepted slice, not the implementation.
- Correction and observed result: the grammar change was reverted and the harness now generates alpha-only IDs; the corpus does not widen I1–I8 behavior.
- Proposed prevention and applicability limits: when a fixture hits a documented divergence, adapt the fixture or open an explicit parity change with oracle evidence; never change the accepted grammar as a test shortcut.
- Status: validated in context.
- Next verification: close the identifier divergence only through a dedicated oracle-backed matrix row.

## LL-025 — A strict parity gate must fail on the honest gap, not be satisfied by invented rows

- Date: 2026-12-09.
- Source role/task: factory-implementer, `engine-full-parity` S13 readiness closure.
- Context: 132 matrix rows were unreferenced; strict `PENTAPRO_PARITY_STRICT=1` failed.
- Trigger and observation: rows with real evidence could be added, but native macOS/Windows runs, per-target artifacts, release notes and the security review were not available; marking those `implemented-pass` would have made the gate green with false claims.
- Evidence reference and gaps: [s13-readiness-gap](runs/engine-full-parity/s13-readiness-gap.md); 111 evidenced rows added, 23 rows left open.
- Cause and confidence: confirmed by mapping each row to actual local evidence or to a missing runner/review.
- Correction and observed result: the ledger now references every evidenced row; strict mode still fails with exactly the 23 open rows, and the run record lists G-PARITY as failed, G-XPLAT unavailable and the remaining gates pending.
- Proposed prevention and applicability limits: treat the strict gate as a readiness signal, not a target to game; keep unavailable evidence explicit and never convert a missing runner into a pass. Applies to any all-or-nothing evidence gate.
- Status: validated in context.
- Next verification: execute the platform matrix and close the listed rows, then rerun strict parity.

## LL-026 — Test the CLI entrypoint, not only the helper function

- Date: 2026-12-10.
- Source role/task: orchestrator, `engine-i10-reconciliation` REC-1/REC-2.
- Context: the I10 advisory review had unit tests for its range logic but none for `main()`.
- Trigger and observation: the final snapshot inserted the stale-output deletion before `parse_args`, so every CLI invocation, including `--help`, raised `UnboundLocalError`. The unit suite stayed green because it called `review()` directly.
- Evidence reference and gaps: [reconciliation contract](../../pentapro/changes/archive/2026-12-10_engine-i10-reconciliation/product.md), [advisory recheck](runs/engine-i10-reconciliation/advisory-recheck.md); the defect was reproduced with `python3 scripts/engine/advisory_review.py --help` before the fix.
- Cause and confidence: confirmed by the traceback and by adding a failing CLI test before the fix; the core function itself was correct.
- Correction and observed result: the entrypoint now parses first, removes a stale output only after parsing, and the suite covers help, success, finding, fail-closed and invalid-argument cases. The pinned recheck returns the same zero-finding result.
- Proposed prevention and applicability limits: for every maintenance or release-evidence script, add at least one `main()`/CLI test or a `--help` smoke in addition to helper tests. This applies to scripts that touch files or external evidence, not to pure library helpers.
- Status: validated in context.
- Next verification: keep the CLI test in the suite and run `--help` in the evidence recipe.

## LL-027 — Rebind independent gates after any post-review snapshot change

- Date: 2026-12-10.
- Source role/task: orchestrator, `engine-i10-reconciliation` REC-3/REC-4.
- Context: `review-rr-02` and `verify-rr-02` ran on `b91ba57`; the final fixes and the advisory regression landed in `de65ca3`, and the change was archived in `c8adff1`.
- Trigger and observation: the run record marked the review/verification gates passed with a source hash from the later commit, but the reports named the earlier snapshot. The final commit was therefore never independently checked, and the advisory regression escaped.
- Evidence reference and gaps: [I10 review](runs/engine-release-readiness/review.md) and [verification](runs/engine-release-readiness/verification.md) name `b91ba57`; the reconciliation run owns the corrected recheck.
- Cause and confidence: confirmed by comparing the report snapshots with `git log b91ba57..de65ca3` and the gate source hash; this is a process defect, not an inference about reviewer intent.
- Correction and observed result: the reconciliation created a new run, fixed the code and records, and dispatched verifier/reviewer on the corrected source snapshot before acceptance. The earlier reports remain historical evidence for their snapshot.
- Proposed prevention and applicability limits: after any review or verification, record the exact source hash with the report; if the source changes, reset the gate or run a recheck on the new hash. Do not relabel an earlier report as final. Applies to all factory gates, especially release and security evidence.
- Status: in test.
- Next verification: inspect the reconciliation reports for the corrected source hash and the absence of open blocking findings.

## LL-028 — A timing-based negative oracle must place its marker after the timeout

- ID and date: LL-028, 2026-12-10.
- Source role and task: factory-reviewer `i11-review-01` and orchestrator `engine-runtime-hardening` I11-T4.
- Project, environment and snapshot: PentaPRO Engine I11, Linux host, Windows journey compiled but not executed; reviewed source `85e40917`, corrected source `05804bfc`.
- Trigger and observation: the Windows tree-termination journey wrote its final grandchild marker 3 s after readiness while the receipt timeout was 8 s. The marker therefore normally existed before the kill, so the "marker absent" assertion could pass without proving termination, and the cwd `taskkill.exe` decoy was masked by the same window.
- Evidence reference and gaps: [review round 1](runs/engine-runtime-hardening/review-i11-01.md), [proof pillar](../../pentapro/changes/archive/2026-12-10_engine-runtime-hardening/proof.md); the corrected timing was reasoned from source only because no Windows runner was available.
- Cause and confidence (confirmed or hypothesis): confirmed by arithmetic on the recorded constants; the underlying tree-termination defect it was meant to detect was never observed.
- Correction and observed result: marker delay 12 s, receipt timeout 6 s, readiness deadline 4 s, post-kill wait 25 s and a 30 s positive control, so the marker can only appear if the tree survived.
- Supersession note (2026-12-10): CI run 48630821476 executed `test/windows_journeys.rs` on Windows Server 2022 x86_64 (3/3, including the delayed-grandchild case) and passed the Linux and macOS jobs, so the prevention is now exercised rather than pending.
- Proposed prevention and applicability limits: for any negative oracle with a delayed signal, assert readiness before the timeout, set the signal delay strictly greater than the timeout and wait at least twice the delay after termination. Applies to timeout, retry and cleanup tests; a longer positive control must exist in the same test.
- Status: validated in context
- Next verification or supersession reference: keep the executed journey in the Windows CI job; a future change to the timing constants must keep the marker delay strictly above the timeout.

## LL-029 — Cross-target compilation is not platform behavior evidence

- ID and date: LL-029, 2026-12-10.
- Source role and task: orchestrator and factory-shipper `i11-ship-01`, `engine-runtime-hardening`.
- Project, environment and snapshot: PentaPRO Engine I11, Linux host; delivered revision `89886f6`.
- Trigger and observation: `cargo check`/`clippy --target x86_64-pc-windows-msvc` passed and the Windows-only unit tests compiled, while the Windows journeys and CI had not run at that snapshot. It was therefore tempting to report the Windows hard-link and tree-termination requirements as verified.
- Evidence reference and gaps: [implementation evidence](runs/engine-runtime-hardening/implementation-evidence.md), [archived change](../../pentapro/changes/archive/2026-12-10_engine-runtime-hardening/change.md); the gap was total absence of Windows execution, not a partially failing run.
- Cause and confidence (confirmed or hypothesis): confirmed; the compile-only status was explicit in the tool output and in the run record gates.
- Correction and observed result: `I11-WIN-LINK`, `I11-WIN-TREE` and `I11-CI` remained `unavailable`, the increment was accepted only with an explicit developer deviation recorded in the contract and run record, and the commit message stated that Windows remained unverified. CI run 48630821476 later executed the journeys on Windows Server 2022 x86_64 and passed, closing the deviation; the lesson's distinction still applies to any future platform-gated claim until its platform runs.
- Proposed prevention and applicability limits: keep compile, lint and cross-target checks as evidence for buildability only; a behavioral row needs an execution on the target platform, and a missing runner stays `unavailable` rather than being folded into a pass. Applies to platform-gated code, FFI and OS-specific process or filesystem behavior.
- Status: validated in context
- Next verification or supersession reference: a follow-up run must execute the Windows journeys and the CI matrix before any Windows support claim.

## LL-030 — Include the invocation's own dispatch events in the delivery scope

- ID and date: LL-030, 2026-12-10.
- Source role and task: factory-shipper `i11-ship-02`, post-CI correction publication.
- Project, environment and snapshot: PentaPRO collection, local Linux session shipping commit `7f47ca7` as a normal push to `main`.
- Trigger and observation: the shipper handoff listed the expected files and omitted `docs/agents/runs/engine-runtime-hardening/events.jsonl`, which the orchestrator had just updated with this invocation's `dispatch_requested` and `dispatched` records. Strict scope checking would have dropped intended record bytes from the primary commit.
- Evidence reference and gaps: the diff was exactly two appended lines naming the live session ID, the dispatch `input_snapshot` equalled `run.json`'s fingerprint, and `run_state.py check` exited 0 with the file present; see [run record](runs/engine-runtime-hardening/run.json).
- Cause and confidence (confirmed or hypothesis): confirmed handoff omission; not evidence that unrelated record changes are safe to include.
- Correction and observed result: the shipper included the two-line append, reported it as a scope deviation, and the commit and push succeeded with the remote ref matching.
- Proposed prevention and applicability limits: role packets should state "plus the orchestrator's dispatch events for this invocation", and any unexpected record diff must be verified as dispatch-only, append-only and fingerprint-consistent before inclusion. Applies to managed delivery handoffs; a record diff with substantive content still needs explicit authorization.
- Status: proposed
- Next verification or supersession reference: apply the wording in the next factory-shipper handoff and confirm no scope deviation is reported.

## LL-031 — Drive crash-matrix assertions from a stage × direction × property table

- ID and date: LL-031, 2026-12-11.
- Source role and task: orchestrator and factory-reviewer, `engine-transaction-assurance` I12-T8/T10.
- Project, environment and snapshot: PentaPRO Engine I12, Linux host; reviewed source `88a9a3ee`; re-verified after the evidence-strengthening batch.
- Trigger and observation: two independent re-reviews found that crash tests combined `complete` and `rollback` in one function and satisfied required properties in only one direction: archive rollback lacked the terminal `rolled_back` status, restored per-file bytes and a second rollback, and the add completion lacked a second complete run.
- Evidence reference and gaps: [review round 3](runs/engine-transaction-assurance/review-i12-03.md), [verification round 3](runs/engine-transaction-assurance/verify-i12-03.md); both recorded the gap as non-blocking because the shared path was covered elsewhere.
- Cause and confidence (confirmed or hypothesis): confirmed by direct test inspection; shared helper functions and a single combined fixture made checklist completion easy without per-direction assertions.
- Correction and observed result: the archive rollback branch now asserts `rolled_back`, each plan `source_sha256` and a second idempotent rollback; the add and multi-file completion paths assert terminal status and a second complete. The strengthened matrix passes.
- Proposed prevention and applicability limits: derive every crash-matrix assertion from an explicit stage × recovery-direction × property table and require terminal status, exact bytes, link/temp state and idempotent second recovery for both directions. Applies to journaled recovery tests; a property may be justified as covered elsewhere only with a named locator.
- Status: validated in context
- Next verification or supersession reference: keep the per-direction assertions in future transaction increments; review the table when a new boundary is added.

## LL-032 — A refusal test must assert the journal status, not only the refused bytes

- ID and date: LL-032, 2026-12-11.
- Source role and task: orchestrator and factory-reviewer, `engine-transaction-assurance` I12-T8/T10.
- Project, environment and snapshot: PentaPRO Engine I12, Linux host; reviewed source `88a9a3ee`.
- Trigger and observation: external-change and concurrent-target refusal tests asserted exit code, error code, bytes and mode, but not the persisted journal status. The setting of `failed` was only verified by source inspection, so a wrong status write would not have failed the test.
- Evidence reference and gaps: [review round 3](runs/engine-transaction-assurance/review-i12-03.md) note 2; the implementation path sets `failed` in `apply_actions` and in the recovery wrapper.
- Cause and confidence (confirmed or hypothesis): confirmed test-coverage gap; no functional defect was observed.
- Correction and observed result: the setup refusal tests now assert `failed` after the refusal in addition to the unchanged bytes and mode, and the closeout refusal tests parse the exact `error.code` instead of a stderr substring.
- Proposed prevention and applicability limits: for a refusal path, assert the durable record state (journal/ledger status), the typed error code and the untouched effect. Applies to journaled and ledger-backed operations; substring checks are acceptable only for free-form messages.
- Status: validated in context
- Next verification or supersession reference: apply the same pattern to new refusal rows in setup and closeout.

## LL-033 — Persist lessons before freezing the run, not after acceptance

- ID and date: LL-033, 2026-12-11.
- Source role and task: orchestrator, `engine-transaction-assurance` I12 closure review.
- Project, environment and snapshot: PentaPRO Engine I12, Linux host; run record v10 at `REVIEW` before the 2026-12-11 batch.
- Trigger and observation: every I12 role returned lesson candidates, but `docs/agents/lessons-learned.md` ended at LL-030 with no I12 entry while the run was already presented for acceptance. The factory contract assigns persistence to the orchestrator and allows a late entry to remain local, but the omission made the run look complete without its learning.
- Evidence reference and gaps: [verification](runs/engine-transaction-assurance/verify-i12-03.md), [review](runs/engine-transaction-assurance/review-i12-03.md), [spec review](runs/engine-transaction-assurance/spec-review-i12.md); candidates existed only in role returns.
- Cause and confidence (confirmed or hypothesis): confirmed; persistence was deferred to a closure step that had not been reached.
- Correction and observed result: the orchestrator consolidated the I12 lessons in English in this record before re-freezing the snapshot for final verification, and recorded lesson persistence as an explicit handoff item in the closure response instead of an implicit step.
- Proposed prevention and applicability limits: treat lesson consolidation as a checkpoint before presenting a result for acceptance, and keep late candidates explicitly marked local rather than silently absent. Applies to factory runs that collect role lessons; publication of lessons follows the authorized commit.
- Status: in test
- Next verification or supersession reference: confirm on the next increment that lessons are present in the run record's closure task before the acceptance gate.

## LL-034 — Treat coupled test-timing constants as one invariant set

- ID and date: LL-034, 2026-12-11.
- Source role and task: orchestrator and factory-shipper, `engine-i12-win-journey` after two CI flakes in `delayed_grandchild_tree_is_terminated`.
- Project, environment and snapshot: PentaPro Engine, `windows-2022` CI runner; source `ffc928552de493be2f09a96adfae9154cb470c3a` and its two failing predecessors on byte-identical source.
- Trigger and observation: the first failure was the positive control's 30 s receipt timeout while it slept 12 s; after that was fixed, the negative case failed its 4 s readiness deadline while the receipt timeout was 6 s. The same source had passed on `216198e`.
- Evidence reference and gaps: [CI verification](../agents/runs/engine-i12-win-journey/ci-i12-win-journey.md), runs 48876053893 (journey 3/3) and prior failures on `f6fbf8c`/`d06e9fa`; no local Windows reproduction.
- Cause and confidence (confirmed or hypothesis): confirmed margin insufficiency, not a termination defect; each constant was reviewed alone instead of as a set.
- Correction and observed result: the negative case now uses a 30 s delay, 20 s timeout, 20 s readiness deadline and 60 s post-termination wait; CI passed 3/3 in 83 s with exit-124, absent marker and dead-PID assertions unchanged.
- Proposed prevention and applicability limits: review readiness, timeout, delay and post-wait together as one invariant set (readiness within the timeout, delay strictly above the timeout, wait at least twice the delay) and document the chosen constants beside the test. Applies to timing-based positive/negative oracles; no fixed margin is provably sufficient on an arbitrarily slow runner.
- Status: validated in context
- Next verification or supersession reference: audit other timing-based tests for the same coupling and keep the documented margins when constants change.

## LL-035 — Consolidate every accepted increment into all five pillars

- ID and date: LL-035, 2026-12-11.
- Source role and task: orchestrator, `engine-baseline-completion` review and documentation maintenance.
- Project, environment and snapshot: PentaPRO collection, Linux host; `0ece4cb` plus the uncommitted documentation synchronization.
- Trigger and observation: I11 was accepted, archived and CI-closed, but only PROOF and the README carried the result. PRODUCT, PROJECT and PRODUCTION still asserted the superseded I6 receipt/`strict_json`/`--run-id`/`--repo` limits and the I9 Windows hard-link/process-tree limits. The I12 change had explicitly deferred "the separate I11 baseline consolidation", but no closure task owned it.
- Evidence reference and gaps: archived I11 and I12 records, `pentapro/product/features.md`, `pentapro/project/architecture.md` and `pentapro/production/operations.md` at `0ece4cb`; the orchestrator's pre-publication audit found the drift, not a failing automated check.
- Cause and confidence (confirmed or hypothesis): confirmed; consolidation was treated as follow-up work rather than a required closure step, so a PROOF-only entry left the current baseline describing replaced behavior.
- Correction and observed result: added the I11 section and explicit supersession notes to the three pillars, linked the accepted I11 contract and CI run, and recorded the oracle-matrix exception for readiness-only changes. The local checks in the run evidence passed after the edit; independent review followed on the final tree.
- Proposed prevention and applicability limits: at every accepted increment, reconcile all five pillars or record the unaffected dimensions with a reason; make the consolidation an explicit closure task, not an implicit follow-up. Applies to accepted changes that alter behavior or documented limits; purely administrative changes may cite unchanged dimensions instead of inventing product requirements.
- Status: proposed
- Next verification or supersession reference: confirm on the next increment that all affected pillars are updated in the same closure, or that unchanged dimensions are explicitly recorded.

## LL-036 — Derive YAML edit spans and moved payloads from parsed nodes and verify semantic equality

- ID and date: LL-036, 2026-12-15.
- Source role and task: orchestrator with factory-verifier/factory-reviewer, `engine-i14-presets-store` I14-T11 review rounds 1–9.
- Project, environment and snapshot: PentaPRO Engine I14, Linux host; final accepted-before-acceptance snapshot `06fa287b…` (change `3acc17dd…`, whole `e92c768b…`).
- Trigger and observation: repeated review rounds found valid-YAML silent corruption in the byte-preserving preset config editor. Text heuristics for top-level spans, keys and trailing lines misclassified plain-scalar flow punctuation, tagged/anchored quoted scalars, tagged/escaped/explicit keys, block-scalar content lines starting `#`, bare-dash preset items, and keep-chomping trailing blank lines; fixed-key-order concatenation also glued an EOF no-final-newline block scalar onto the next moved setting (`line1lifecycle: ...`) while exiting 0.
- Evidence reference and gaps: [implementation evidence](runs/engine-i14-presets-store/implementation-evidence.md), [round-8 verification](runs/engine-i14-presets-store/verify-i14-08.md), [round-7 review](runs/engine-i14-presets-store/review-i14-07.md), [round-9 verification](runs/engine-i14-presets-store/verify-i14-09.md), [round-9 review](runs/engine-i14-presets-store/review-i14-09.md); local Linux parser/engine probes, Windows-target compile only, full differential not completed.
- Cause and confidence (confirmed or hypothesis): confirmed; parser-derived span starts were mixed with remaining line/byte text heuristics, and semantic checks validated only edited config keys or preset shape rather than moved-value equality. High confidence from minimal engine/YAML reproductions.
- Correction and observed result: top-level spans/keys now derive from parsed `MarkedYamlOwned` node spans with byte-offset conversion; collection ends recurse to parsed leaf content ends preserving `#`/trailing blank lines; root flow mappings fail closed by parsed span start/end; metadata annotations fail closed; moved spans are collected in source order with CRLF normalization, non-last newline guard and parsed original-vs-preset equality before writes; add/extract raw-byte and parsed-equality tests cover adversarial shapes. Both round-9 gates passed with notes and no blocking findings.
- Proposed prevention and applicability limits: for byte-preserving YAML editors, derive ranges/keys from the parser AST, avoid text-shape comment/item heuristics, verify semantic payload equality before writes, and include oracle-differential adversarial fixtures for scalar styles, EOF/chomping, flow properties, key spellings, line endings and symlinks. Applies to local structured-text edits; full differential and native-platform behavior still require separate evidence.
- Status: validated in context
- Next verification or supersession reference: apply parser-derived spans and moved-payload equality to the next byte-preserving structured-text editor change and rerun oracle-differential adversarial fixtures; native platform behavior and a full differential remain separate evidence.

## LL-037 — Assert exact raw payloads and effects, not flexible substrings, at contract gates

- ID and date: LL-037, 2026-12-15.
- Source role and task: orchestrator with factory-reviewer, `engine-i14-presets-store` I14-T11 rounds 1–9.
- Project, environment and snapshot: PentaPRO Engine I14, Linux host; source snapshot `06fa287b…` passed both gates with notes.
- Trigger and observation: passing tests initially tolerated wrong failure root shapes/field order, permissive error substrings and missing pre-existing symlink/rollback assertions; independent probes found raw JSON extra fields, collapsed block-scalar newlines and symlink escape paths despite green suites.
- Evidence reference and gaps: [implementation evidence](runs/engine-i14-presets-store/implementation-evidence.md), prior review/verification reports under `docs/agents/runs/engine-i14-presets-store/`; evidence covers local deterministic probes, not native Windows/macOS, CI or full differential.
- Cause and confidence (confirmed or hypothesis): confirmed; parsed JSON comparisons and `contains(...) || contains(...)` assertions did not pin key order, absence of fields, exact bytes/modes or unchanged pre-existing filesystem entries. High confidence from round reports and added raw-order/edge tests.
- Correction and observed result: pinned payload structs/serializers preserve key order; tests assert raw field order and absent `role`, exact messages, unchanged symlink/target/config bytes, no escaped writes, exact preset endings and parsed moved-value equality; evidence wording was reconciled when claims exceeded tests.
- Proposed prevention and applicability limits: for contract-locked CLI output and filesystem mutations, add raw-output/key-order and before/after filesystem assertions (including symlinks, EOF and line endings), avoid permissive disjunctions, and state executed coverage precisely. Applies to deterministic local checks; host/model and platform claims still need their own runs.
- Status: validated in context
- Next verification or supersession reference: use exact raw payload/key-order and before/after filesystem assertions at the next contract gate; host/model and platform claims still require their own runs.

## LL-038 — Test permission-aware cleanup and exact parser/regex edges with adversarial fixtures

- ID and date: LL-038, 2026-12-15.
- Source role and task: orchestrator with factory-verifier/factory-reviewer, `engine-i14-presets-store` consolidated correction batch rounds 10–13.
- Project, environment and snapshot: PentaPRO Engine I14, Linux host; final source snapshot `96b053d0…` (change `29c69c2f…`, whole `3fb61161…`).
- Trigger and observation: after adding directory-mode preservation, rollback cleanup of newly copied read-only schema directories failed with `preset_extract_incomplete` and leftover copies; `file_start_len` diverged from pinned `FILE_START` on no-header multi-blank/trailing-whitespace and tab-after-marker inputs; a whole-file line scan for `presets: !!null` accepted malformed `BadValue` values when a nested or block-scalar decoy line contained that text; and preserved metadata comment lines at EOF without newline glued onto the replacement line.
- Evidence reference and gaps: [implementation evidence](runs/engine-i14-presets-store/implementation-evidence.md), [verify-i14-12](runs/engine-i14-presets-store/verify-i14-12.md), [review-i14-12](runs/engine-i14-presets-store/review-i14-12.md), [verify-i14-13](runs/engine-i14-presets-store/verify-i14-13.md), [review-i14-13](runs/engine-i14-presets-store/review-i14-13.md); local Linux PyYAML/parser/oracle-reconstruction probes, no native Windows/macOS or full differential run.
- Cause and confidence (confirmed or hypothesis): confirmed; happy-path fixtures used writable directories, newline-terminated comment lines, and valid null spellings without decoy lines or exact regex edge matrices. High confidence from minimal reproductions against the identity-verified oracle reconstruction.
- Correction and observed result: undo of created/copied schema dirs now makes them owner-writable before deletion while final removal stays strict; `file_start_len`/suffix trimming model the pinned `FILE_START` semantics; explicit-null detection uses parsed top-level `MarkedYamlOwned` spans; preserved metadata comment lines are always newline-terminated. Added non-default/read-only mode, 46+ header, decoy-null, and EOF-comment tests; final round-13 verify/review both passed with notes and no blocking findings.
- Proposed prevention and applicability limits: whenever a helper is strengthened (comparison, permissions, parsing), add fixtures that exercise the new dimension at its failure boundary (read-only files/dirs, EOF without newline, decoys inside scalar/nested contexts, exact regex whitespace/termination cases); mirror pinned regex/heuristics with explicit adversarial matrices. Applies to local deterministic editors and filesystem rollback; platform/runtime and full differential claims still require separate evidence.
- Status: validated in context
- Next verification or supersession reference: reuse the adversarial fixture dimensions (read-only modes, EOF/no-newline, decoy nulls, exact regex edges) when the next helper is hardened; platform/runtime and full differential evidence remain separate.

## LL-039 — Re-derive oracle allowlists and put managed-path guards in the shared write path

- ID and date: LL-039, 2026-12-16.
- Source role and task: orchestrator with factory-verifier/factory-reviewer, `engine-i15-replacement` I15 Option A round-1 and round-2 verification/review.
- Project, environment and snapshot: PentaPRO Engine I15, Linux host; round-1 source `cb3f3960…` failed; corrected source `46917911…` passed both focused gates with notes; final bookkeeping/comment snapshot `0c716db1…`.
- Trigger and observation: round-1 independent verification/review found four blocking gaps despite green local gates: broad prefix/suffix globs deleted user files under `.clinerules`, `.qwen/commands` and `.kilocode/workflows` where 2.4.1 uses exact allowlists; linked-copy classification checked only `SKILL.md`, so edits to a reference file were converted to a symlink and lost; update interactive `skillsScope` persistence called the config editor without managed-path containment, following a symlinked `openspec` directory and replacing a symlinked config leaf; and a router-only (or unknown-workflow-only) non-empty custom profile lost the router because inclusion depended on mapped skill directories instead of non-empty workflows. A directory at `openspec/config.yaml` also passed init preflight, and the documented `cargo run` command broke after adding a second binary.
- Evidence reference and gaps: [round-1 verify](runs/engine-i15-replacement/verify-i15-01.md), [round-1 review](runs/engine-i15-replacement/review-i15-01.md), [round-2 verify](runs/engine-i15-replacement/verify-i15-02.md), [round-2 review](runs/engine-i15-replacement/review-i15-02.md), [implementation evidence](runs/engine-i15-replacement/implementation-evidence.md); Linux runner gates and identity-verified OpenSpec 2.4.1 probes; no native Windows/macOS runtime or hosted CI run.
- Cause and confidence (confirmed or hypothesis): confirmed; shared safety/parity invariants were re-implemented at a second entry point without the same guard, exact upstream filename allowlists were approximated with globs, linked-copy classification validated only one expected file, and tests covered canonical fixtures rather than adversarial user-copy/config-symlink/router-only shapes. High confidence from direct Engine-vs-oracle and filesystem probes.
- Correction and observed result: one consolidated batch mechanically matched all legacy file allowlists to the oracle table, classified linked copies by every expected file and refreshed missing expected files, centralized component-wise managed-path containment/canonical temp checks in `scope_config` for init and update, derived router inclusion from non-empty workflows, added hard file-leaf init guarding and Cargo `default-run`, and added adversarial tests (18 -> 23 `test/i15.rs` cases; full suite 802, differential 322/25, full legacy oracle matrix 0 failures). Focused round-2 verify and review both returned PASS WITH NOTES with no blocking findings.
- Proposed prevention and applicability limits: when implementing an upstream allowlist, table or security boundary, derive the data mechanically from the pinned oracle and exercise every entry point (init hard guards, update interactive/noninteractive/dry-run, shared/linked copies); classify multi-file artifacts from all expected members; assert unchanged outside trees/targets/symlinks and temp cleanup; and keep proof wording tied to assertions actually present. Applies to local deterministic parity/safety work; platform runtime, CI and full behavioral equivalence still require separate evidence.
- Status: validated in context
- Next verification or supersession reference: apply the same oracle-table and second-entry-point checklist to the next Option B increment; retain round-2 reports and final-snapshot check hashes in the run record.

## LL-040 — Re-read mutable inputs before persistent edits and mirror oracle regex/branch semantics

- ID and date: LL-040, 2026-12-17.
- Source role and task: orchestrator with factory-verifier/factory-reviewer, `engine-i16-repo-presets` I16 repository-backed presets.
- Project, environment and snapshot: PentaPRO Engine I16, Linux host; corrected I16 snapshots `c97c49cd…` and `6b1cf238…` had green suites but round-2/3 probes found update concurrency classification, stale-config add overwrite, shared-helper regex fallback, cache naming UTF-16/ASCII, missing data-dir fallback, and Windows-test portability gaps; final reviewed snapshot `87bb5ad1…` passed both gates with notes.
- Trigger and observation: independent probes found `preset update` returned `preset_edit_failed` for valid concurrent link additions because structural count checks preceded semantic link-state verification; `preset add` edited its pre-download config snapshot and could overwrite unrelated concurrent edits; `repo_name_from_git_url` initially broke `file://` origin hints and then retained Unicode `\w` where upstream JS uses ASCII; cache name mapping used Unicode scalars instead of UTF-16 units; missing global data dir fell back to `.` and wrote inside the project; a raw POSIX errno unit fixture would fail Windows `cargo test`.
- Evidence reference and gaps: [verify-i16-01](runs/engine-i16-repo-presets/verify-i16-01.md), [review-i16-01](runs/engine-i16-repo-presets/review-i16-01.md), [verify-i16-02](runs/engine-i16-repo-presets/verify-i16-02.md), [review-i16-02](runs/engine-i16-repo-presets/review-i16-02.md), [verify-i16-03](runs/engine-i16-repo-presets/verify-i16-03.md), [review-i16-03](runs/engine-i16-repo-presets/review-i16-03.md); local deterministic probes and target checks, no live network or native Windows/macOS runtime.
- Cause and confidence (confirmed or hypothesis): confirmed; summary-level parity and happy-path fixtures missed race-window mutations, cross-caller regex fallthrough, platform error-code width and missing-environment failure paths. High confidence from direct probes and oracle trace.
- Correction and observed result: semantic link-state checks now precede structural gates; `preset add` re-reads and reconciles current config after network work; helper regex uses explicit ASCII classes with upstream URL/scp fallback; cache names use UTF-16 unit replacement/truncation; missing data dir fails closed; overflow/killed classification precedes exit-1 diff acceptance; platform tests use cross-platform ErrorKind fixtures with raw codes gated. Final round-3 verify and review passed with 0 blocking findings; all gates and parity passed.
- Proposed prevention and applicability limits: for any external-work-to-write boundary, re-read current mutable inputs before edit and compare intended semantic state before structural rejection; port upstream regex branches, ASCII/Unicode width and fallback order explicitly with fixtures across callers; add environment-absent and platform-matrix tests. Applies to local deterministic CLI/parity work; native runtime and live network behavior still require separate evidence.
- Status: proposed
- Next verification or supersession reference: carry the re-read/semantic-before-structural and regex/fallback fixture checklist into the next Option B change and verify native Windows CI for platform-specific test additions.


## LL-041 — Match upstream migration timing, keep cleanup pruning inside validated roots, and derive profile classifiers from exact oracle predicates

- ID and date: LL-041, 2026-12-17.
- Source role and task: orchestrator with factory-verifier/factory-reviewer, `engine-i17-global-skills` I17 global skill scope.
- Project, environment and snapshot: PentaPRO Engine I17, Linux host; intermediate corrected snapshots `89289ee0…`, `afe49660…`, `7c429853…` and `9e066b34…` had green gates but independent probes found legacy migration data loss/timing, cleanup pruning outside the project, profile workflow/subset-core misclassification and swallowed legacy-upgrade failures; final reviewed source `95c0db8f…` (snapshot `f33ec8fe…`) passed both gates with notes.
- Trigger and observation: `init`/`update` erased custom `.codex` skills because after-generation renamed-root migrations ran before replacement skills were generated; extend-mode init migrated profiles after skill generation and ignored saved custom workflows when `--profile custom` was supplied; update's subset-of-core classifier diverged from the pinned exact full-core equality; project-to-global move pruning followed a symlinked parent and removed an empty directory outside the project; former-own/legacy skill folders and former-root commands were missed outside the empty-workflow path; noninteractive auto-clean/early-return legacy upgrades dropped onboarding or swallowed tool failures.
- Evidence reference and gaps: [review-i17-01](runs/engine-i17-global-skills/review-i17-01.md), [verify-i17-02](runs/engine-i17-global-skills/verify-i17-02.md), [review-i17-03](runs/engine-i17-global-skills/review-i17-03.md), [verify-i17-04](runs/engine-i17-global-skills/verify-i17-04.md), [review-i17-04](runs/engine-i17-global-skills/review-i17-04.md), [verify-i17-05](runs/engine-i17-global-skills/verify-i17-05.md), [review-i17-05](runs/engine-i17-global-skills/review-i17-05.md); local Linux probes, filesystem fixtures and PTY tests, no native Windows/macOS runtime or full differential.
- Cause and confidence (confirmed or hypothesis): confirmed; the Engine preserved old ordering/predicates and used raw lexical cleanup paths where pinned 2.4.1 migrates before generation, compares exact core sets, scans former/legacy roots for all relevant paths, and only prunes through guarded roots; tests mostly covered the happy path and explicit core config. High confidence from direct Engine-vs-oracle reproductions.
- Correction and observed result: before/after-generation migration timing and preservation were modeled for init/update/upgrade with dry-run planning; extend-mode migration runs before workflow resolution and saved custom workflows are applied; profile migration uses exact full-core equality with former/legacy roots scanned for moves; pruning uses validated guarded roots and skips symlinked ancestors; former-root command removal and former-own/legacy cleanup were unified with prechecks; `newly_configured` and failure reporting are unconditional on real upgrade paths, with pinned guidance/onboarding and no misleading up-to-date output. Final verify-05/review-05 passed with notes (0 blocking) after 125 I17 tests and all local gates green.
- Proposed prevention and applicability limits: for lifecycle migrations, encode ordered phases (before-generation vs after-generation) and assert cross-phase preservation plus dry-run/real equivalence; derive cleanup/prune roots from validated containment guards with no-follow traversal and outside-project probes; port profile/workflow classifiers and root-inclusion sets from the pinned predicates exactly, not as convenient subsets; test failure and noninteractive early-return paths alongside success. Applies to local deterministic CLI/parity work; native platform behavior and full differential still require separate evidence.
- Status: proposed
- Next verification or supersession reference: carry the guarded-prune, migration-order, exact-oracle-predicate and failure-path checks into B3 (network admin/telemetry) and verify native Windows CI for junction/pruning behavior.


## LL-042 — Derive compat hooks from real parser boundaries, and resolve install safety paths with host symlink/`..` semantics

- ID and date: LL-042, 2026-12-18.
- Source role and task: orchestrator with factory-verifier/factory-reviewer, `engine-i18-network-telemetry` I18 network administration and telemetry.
- Project, environment and snapshot: PentaPRO Engine I18, Linux host; intermediate reviewed snapshots `38dc9321…`, `dd02c3c9…`, `35fda527…`, `e23e5a8b…` and `3447865a…` exposed blocking parser/classifier, path-safety, Windows-test and parallel-test issues despite green local suites; final reviewed source `3447865a…` (contract `3767f2fd…`) passed `i18-verify-06`/`i18-review-06` with notes and no blocking findings.
- Trigger and observation: the compat action-hook classifier approximated each command grammar, so parser-rejected forms and option values named `--json`/`--help` could trigger notice/config/network side effects; `Path::join` and lexical normalization collapsed symlink+`..` (for example `link/../pentapro`) before collision comparison, allowing a path-like target to reach the running Engine instead of refusing; Windows drive-relative `OPENSPEC_INSTALL_DIR` and host-assuming unit fixtures were not fail-closed/portable; a copied-engine test immediately executed a freshly copied executable under parallel tests and intermittently failed with `ExecutableFileBusy` (3/12 stress runs); `config set --allow-unknown` bypassed runtime-key prefixes/container objects and lossy UTF-8 decoding rewrote invalid config bytes; token-any locator validation accepted mixed stable+active tokens.
- Evidence reference and gaps: [review-i18-01](runs/engine-i18-network-telemetry/review-i18-01.md), [review-i18-03](runs/engine-i18-network-telemetry/review-i18-03.md), [review-i18-05](runs/engine-i18-network-telemetry/review-i18-05.md), [verify-i18-06](runs/engine-i18-network-telemetry/verify-i18-06.md), [review-i18-06](runs/engine-i18-network-telemetry/review-i18-06.md), implementation reports impl-01..06 and [external-review-evaluation-i18.md](runs/engine-i18-network-telemetry/external-review-evaluation-i18.md); local isolated probes/fake transport and PTY tests, no live network, native Windows/macOS runtime or full Node differential. Five external model responses later converged with no blocking code findings, confirming the remaining items were T8-T10 consolidation/archive/publication plus declared P3 limits.
- Cause and confidence (confirmed or hypothesis): confirmed; duplicating grammar in a hook classifier, using filesystem-library join/lexical collapse before OS symlink resolution, assuming host path semantics in cross-platform tests, executing private binary copies in parallel, and validating only exact reserved keys/existing tokens each left adversarial cases uncovered. High confidence from direct probes (parser-rejected forms, symlink+`..` collision bypass, Windows source/compat checks, config/UTF-8/locator probes and stress reruns).
- Correction and observed result: hooks are driven by `begin_action` at each handler's real parser success boundary (classifier removed) with parsed JSON/option semantics and explicit usage-validation hook skips; install target resolution uses literal installer join with host symlink-aware potential resolution (Windows root-relative/reparse/junction handling and fail-closed ambiguous shapes), fail-closed collision/display/PATH/default-name decisions; tests use platform-derived executable/shim names, localhost-only source and fake-`sh` isolation, host temp fixtures with POSIX-only assertions gated, and hard-link/fallback copy plus bounded `ExecutableFileBusy` retry (15/15 default-TMPDIR copy-fallback and 10/10 workspace-TMPDIR hard-link stress); strict UTF-8 config reads preserve invalid bytes, reserved runtime paths/containers are rejected under `--allow-unknown`, and locator validation rejects any active-normalized token before positive matching. Final source `3447865a…` passed full gates (1096 tests, 286 unit, 78 I18, 9 parity; scripts 258 OK/6 skipped; verify.sh exit 0; Linux + Windows-target clippy/check-tests) and both independent gates with notes.
- Proposed prevention and applicability limits: never approximate command grammar in a second hook parser—expose parser-success hooks or share the grammar and test rejected/accepted forms plus option values equal to flag names; compute safety paths with the exact host installer join and OS symlink/`..` resolution, fail-closed on ambiguous platform shapes, and test path-like/symlink aliases; use platform-derived executable names, localhost-only fixtures and hard-link/retry for copied executables under parallel tests; validate reserved key prefixes/container objects and forbid lossy decoding before rewrites; check deny-list path tokens for every token before existential allow-list matching. Applies to local deterministic compat/CLI and filesystem safety work; native Windows/macOS runtime, hosted CI, live network behavior and full differential still require separate evidence.
- Status: proposed
- Next verification or supersession reference: carry parser-boundary hook, host-join/symlink-aware safety-path, fail-closed platform shape, cross-platform executable fixture isolation and prefix/deny-list validation checks into editor/B4 or the next network/telemetry surface, and confirm Windows-native junction/drive-relative behavior in native CI.

## LL-043 — Run non-host target compile/clippy early for cfg-gated platform code

- ID and date: LL-043, 2026-12-18.
- Source role and task: orchestrator with factory-implementer, `engine-i19-config-editor` I19 source implementation `i19-impl-01` and verification `i19-verify-02`.
- Project, environment and snapshot: PentaPRO Engine I19, Linux host; source `25abe34e…` and final reviewed source `bd2f70f2…`.
- Trigger and observation: Linux-target clippy passed, but Windows-target clippy reported dead code for Unix-only signal mapping variant/helpers gated with `not(unix)`; the Unix host lint could not see the non-Unix cfg branch.
- Evidence reference and gaps: [impl-01](runs/engine-i19-config-editor/impl-01.md), [impl-03](runs/engine-i19-config-editor/impl-03.md), [verify-i19-02](runs/engine-i19-config-editor/verify-i19-02.md); Linux and Windows-target compile/clippy/check-tests run locally; no native Windows runtime.
- Cause and confidence (confirmed or hypothesis): confirmed; host-only lint compilation does not analyze cfg-disabled platform branches. High confidence from the Windows-target clippy failure and green dual-target reruns.
- Correction and observed result: scoped/annotated the Unix-only signal variant/helper for non-Unix dead-code linting and kept dual-target fmt/clippy/check-tests in T4/T5; final source passed both Linux and Windows-target clippy/check-tests and independent verification.
- Proposed prevention and applicability limits: run the non-host target `cargo clippy`/`cargo check --tests` early when adding platform-gated code instead of waiting for final gates, or explicitly cfg-scope/allow non-applicable-platform variants with a reason. Applies to cross-platform Rust crates; target compilation is not native runtime evidence.
- Status: proposed
- Next verification or supersession reference: apply early dual-target lint in the next Rust compat/CLI change and confirm native Windows behavior in native CI/runtime when claimed.

## LL-044 — Probe JavaScript special keys, numeric ordering and parser Unicode edges in Rust compat validation

- ID and date: LL-044, 2026-12-18.
- Source role and task: orchestrator with factory-reviewer/factory-verifier and factory-implementer, `engine-i19-config-editor` I19 review-01 finding B1, correction `i19-impl-03`, and final gates `i19-verify-02`/`i19-review-02`.
- Project, environment and snapshot: PentaPRO Engine I19, Linux host; initial reviewed source `8497f13e…`, corrected final source `bd2f70f2…`.
- Trigger and observation: ordinary schema validation tables passed, but independent review found `featureFlags` record validation diverged from Zod 4.6.7 on literal key `__proto__` (`{"featureFlags":{"__proto__":1}}` should be accepted silently while Engine rejected it), along with numeric-key ordering and strict-parser escaped lone-surrogate behavior that needed explicit residual treatment.
- Evidence reference and gaps: [review-01](runs/engine-i19-config-editor/review-i19-01.md), [impl-03](runs/engine-i19-config-editor/impl-03.md), [verify-i19-02](runs/engine-i19-config-editor/verify-i19-02.md), [review-i19-02](runs/engine-i19-config-editor/review-i19-02.md); identity-verified OpenSpec 2.4.1/Zod 4.6.7 probes, Linux local tests; no native Windows/macOS or live editor/network.
- Cause and confidence (confirmed or hypothesis): confirmed; hand-written Rust validation of JS objects omitted JavaScript record-key semantics (`__proto__` skip, own-property numeric ordering) and the initial oracle table used only ordinary keys. High confidence from direct context-specific reproductions and corrected probes.
- Correction and observed result: shared validator now skips literal `__proto__` in the `featureFlags` record branch like Zod while still validating `constructor`/`prototype` in JS numeric/insertion order; duplicate-key and escaped lone-surrogate strict-parser differences are declared I19-D-03 residuals; unit/integration tests and final 35-case/252-case independent probes matched oracle behavior for corrected cases and declared limits.
- Proposed prevention and applicability limits: when emulating JavaScript/Zod container/schema validation in Rust, include adversarial special property keys (`__proto__`, `constructor`, `prototype`), canonical numeric-index ordering boundaries, and strict-parser Unicode escape edges in oracle probe matrices, and test shared validation callers. Applies to deterministic local compat validation; native platform and live-editor behavior remain separate evidence.
- Status: validated in context
- Next verification or supersession reference: reuse these adversarial cases in the next schema-validator/parser emulation change and recheck if the pinned Zod/OpenSpec target changes.

## LL-045 — Run signal/PTY test suites with default signal dispositions, not inherited background SIG_IGN

- ID and date: LL-045, 2026-12-18.
- Source role and task: orchestrator with factory-verifier, `engine-i19-config-editor` I19 cycle-1 `i19-verify-01` and cycle-2 `i19-verify-02` (also matches inherited I18 observation).
- Project, environment and snapshot: PentaPRO Engine I19, Linux host; cycle-1 source `8497f13e…`, cycle-2 source `bd2f70f2…`.
- Trigger and observation: a backgrounded non-interactive `cargo test --locked` failed `test/i17.rs:4898` (`update_switch_hosted_copilot_confirmation_paths` Ctrl-C path), while the isolated test passed 3/3 and a foreground rerun with default signal dispositions passed all groups; background jobs inherited ignored SIGINT/SIGQUIT.
- Evidence reference and gaps: [verify-i19-01](runs/engine-i19-config-editor/verify-i19-01.md), [verify-i19-02](runs/engine-i19-config-editor/verify-i19-02.md), and inherited I18 verification note `docs/agents/runs/engine-i18-network-telemetry/verify-i18-02.md`; local Linux PTY/signal behavior; native Windows/macOS signal behavior separate.
- Cause and confidence (confirmed or hypothesis): confirmed; backgrounded non-interactive shells can inherit ignored SIGINT/SIGQUIT dispositions, changing PTY signal-test outcomes. High confidence from reproduced background-vs-foreground comparison and unchanged I17 test.
- Correction and observed result: reran the affected test in isolation (3/3) and the full suite in foreground/default dispositions (1127 passed/30 groups on cycle 1; 1131 passed/30 groups on final verify-02); no source change was needed and no derived source correction was applied for the flake.
- Proposed prevention and applicability limits: run signal/PTY suites in foreground or reset SIGINT/SIGQUIT dispositions before spawning the harness, and classify suspected inherited-disposition flakes with isolated plus background-vs-foreground evidence rather than masking deterministic failures. Applies to signal/PTY tests and factory test invocation; it does not replace source diagnosis or native-platform coverage.
- Status: proposed
- Next verification or supersession reference: run the next signal-sensitive suite with default dispositions and record native platform signal tests separately.

## LL-046 — Do not run dependent implementation corrections concurrently with the delta spec review that defines them

- ID and date: LL-046, 2026-12-18.
- Source role and task: orchestrator with factory-spec `i19-spec-04` and factory-implementer `i19-impl-03`, `engine-i19-config-editor` correction cycle.
- Project, environment and snapshot: PentaPRO Engine I19, record_version 8; input full `c092b37e…`, source `8497f13e…`, change snapshot `c43f71dd…`; concurrent `i19-impl-03` advanced source to `bd2f70f2…`.
- Trigger and observation: `i19-spec-04` and `i19-impl-03` were dispatched in parallel; during the delta review the implementation writes changed the working tree, so the supplied source/full snapshot became stale and `run_state.py check` reported a snapshot mismatch while the active change hash remained `c43f71dd…`.
- Evidence reference and gaps: [spec-review-i19-04](runs/engine-i19-config-editor/spec-review-i19-04.md), `docs/agents/runs/engine-i19-config-editor/events.jsonl` and run record versions 8–9; local factory record checks.
- Cause and confidence (confirmed or hypothesis): confirmed; the orchestrator overlapped an implementation batch with the delta specification review that was still establishing its updated acceptance criteria, without freezing the reviewed source/full snapshot first. High confidence from timestamps, mtimes and scope hashes.
- Correction and observed result: the change-scoped delta review remained valid because the change hash stayed `c43f71dd…`; the orchestrator reconciled and refroze `run.json` to the corrected source `bd2f70f2…` and ran fresh `i19-verify-02`/`i19-review-02` on that fixed snapshot (both PASS WITH NOTES, 0 blocking), without reusing stale source evidence.
- Proposed prevention and applicability limits: gate dependent implementation corrections on completion of the delta spec review, or explicitly freeze/bind the reviewed change scope and plan an immediate record refreeze before source-scoped verification if concurrency is truly required. Applies to factory run-record snapshot identity and review sequencing; change-scoped reviews with unchanged change hash remain valid, but source-scoped evidence must be rebound to the corrected source.
- Status: proposed
- Next verification or supersession reference: verify on the next delta-change cycle that spec review and dependent implementation are sequential or that the record refreeze boundary is declared and checked.

## LL-047 — Reconcile shipped template consumers and bundle version metadata in the same maintenance change

- ID and date: LL-047, 2026-12-18.
- Source role and task: orchestrator with read-only general collection audit, `collection-review-2026-12-18`.
- Project, environment and snapshot: PentaPRO collection review at HEAD `6eebbdd`; review edits in progress, Linux local checks only.
- Trigger and observation: the setup instruction template omitted the `## Agent skills` block required by setup documentation and preserved by PentaPRO reconciliation; I16–I19 updated `pentapro-engine` guidance without advancing the skill/plugin version or the bundle history; script-inventory generator metadata still named OpenSpec 2.3.0.
- Evidence reference and gaps: [collection-review evidence](runs/collection-review-2026-12-18/evidence.md) and local tests; no external host/model trial.
- Cause and confidence (confirmed or hypothesis): confirmed locally for the shipped assets: earlier template compression removed the pointer block while downstream owners kept referencing it, and increment commits did not update release metadata consistently. High confidence from repository inspection and test failure/pass evidence.
- Correction and observed result: added a minimal `## Agent skills` template block with conditional triage and a template test; synchronized `pentapro-engine` 1.4.0, Setup PentaPRO 2.9.1, Software Factory 1.4.2 and plugin 3.6.10; added chronological bundle-history entries, a bundle-history/engine-version consistency test, and regenerated metadata with `package_plugin.py --sync`.
- Proposed prevention and applicability limits: when adding or compressing a shipped instruction asset, search consumers and add a regression test for required sections/fields; reconcile version metadata, bundle history and generated manifests in the same change and check them in CI. Applies to collection packaging and documentation maintenance; passing structural tests does not prove downstream model compliance.
- Status: validated in context
- Next verification or supersession reference: rerun the template and bundle-history consistency checks in the next collection maintenance change and confirm hosted CI metadata/links checks.

## LL-048 — Validate terminal factory-helper outcomes and keep documented read-only paths lock-free

- ID and date: LL-048, 2026-12-18.
- Source role and task: orchestrator with read-only general collection audit, `collection-review-2026-12-18`.
- Project, environment and snapshot: PentaPRO collection review at HEAD `6eebbdd`; Linux local synthetic Git fixtures.
- Trigger and observation: the delivery receipt checker accepted a shipper invocation ending in `failed`, `cancelled` or `result_rejected`; `run_events.py summary` created `.run.lock` even though its contract documented a read-only operation, failing on a read-only run directory.
- Evidence reference and gaps: [collection-review evidence](runs/collection-review-2026-12-18/evidence.md); local fixtures in `scripts/tests/test_delivery_receipts.py` and `scripts/tests/test_factory_events.py`.
- Cause and confidence (confirmed or hypothesis): confirmed; helper predicates checked invocation presence and completed open states rather than successful terminal state, and summary reused the writer lock. High confidence from reproductions before correction.
- Correction and observed result: receipt closeout now requires a shipper invocation whose terminal event is `completed` or `result_accepted`, with negative tests for failed/cancelled/rejected outcomes; event summary reads the append-only ledger without creating a lock, with a no-lock and read-only-directory test.
- Proposed prevention and applicability limits: for bookkeeping/authorization helpers, test negative terminal outcomes as well as the happy path, and never acquire a writer lock in a documented read-only path; verify read-only behavior on a restricted directory or with an injected lock failure. Applies to local factory helpers; helper checks do not authenticate remote or host observations.
- Status: validated in context
- Next verification or supersession reference: re-run receipt negative-outcome and read-only summary tests in the next software-factory helper change; verify behavior in hosted CI.

## LL-049 — Verify hosted CI on the declared runners and keep cross-platform fixtures runner-portable

- ID and date: LL-049, 2026-12-18.
- Source role and task: orchestrator with collection-review follow-up and factory-shipper, `engine-ci-portability-2026-12-18`.
- Project, environment and snapshot: PentaPRO Engine and collection on a Linux host at baseline HEAD `df8afd2`; hosted workflow logs were inspected for runs 50305845223, 50306076662, 50363355830, 50363573533, 50370740369 and 50370903606; the correction snapshot is recorded in the run record after verification.
- Trigger and observation: hosted Engine CI had been failing across Linux x86_64, windows-2022 and macOS since I15–I19 while local responses reported green checks. Ubuntu lacked `/bin/zsh`, so `script` failed to launch PTY tests that set `SHELL=/bin/zsh`; Windows unit tests assumed POSIX literal paths and forward-slash joins and classified a file-parent `NotFound` as missing; Windows `test/i15.rs` ignored XDG/AppData isolation and expected a Unix symlink where Windows deliberately copies; macOS failed because the stale-lock fixture called GNU `touch -d`.
- Evidence reference and gaps: [engine-ci-portability evidence](runs/engine-ci-portability-2026-12-18/evidence.md) and the GitHub Actions logs; local Linux suites plus Windows-target compile/clippy/check-tests; native hosted CI results are recorded in that run after publication and are not local runtime evidence.
- Cause and confidence (confirmed or hypothesis): confirmed; acceptance relied on local Linux suites and target compilation without inspecting all declared CI jobs, and fixtures assumed the host's shells, GNU utilities, path literals and symlink behavior instead of the runner matrix.
- Correction and observed result: PTY tests now use `/bin/bash` (available on the Linux/macOS runners) instead of `/bin/zsh`; Windows path/join expectations were made platform-derived and `read_edited_config` restores the non-directory-parent read error after a Windows `NotFound`; `test/i15.rs` isolates `HOME`/`XDG_*`/Windows AppData and gates symlink assertions by platform; the stale-lock fixture sets mtime with Rust `FileTimes` instead of `touch -d`; local Linux suites and Windows-target compile/clippy/check-tests pass, with hosted CI confirmation tracked in the run.
- Proposed prevention and applicability limits: before claiming platform verification, inspect the hosted workflow jobs for the published revision; design fixtures for the declared runner images (portable shells/tools or Rust std APIs, platform-gated assertions and temp isolation for OS-specific home/config variables); apply this to CI-backed cross-platform test suites, not as a substitute for native runtime observation. Local target compilation remains compile evidence only.
- Status: validated in context
- Next verification or supersession reference: confirm the corrected commit's Linux, Windows and macOS workflow jobs in `engine-ci-portability-2026-12-18`, and carry the portability/isolation checklist into the next Engine change.


## LL-050 — Check existing test owners and discriminating assertions before declaring coverage or preservation gaps

- ID and date: LL-050, 2026-12-19.
- Source role and task: orchestrator with factory-spec `rvw-spec-01`, `collection-harness-review`.
- Project, environment and snapshot: PentaPRO collection at `eed9bb62…`; Linux local checks.
- Trigger and observation: the contract claimed tracked `.github/agents` profiles had no automated consistency test and that `check_agent_profiles.py` proved metadata preservation; review found `scripts/tests/test_agent_profiles.py` already checks tracked profiles through the shared helper, while exact six-file/no-skip coverage was missing and `check_agent_profiles.py` still reports `current` when custom metadata is removed (only `metadata_customized` changes).
- Evidence reference and gaps: [spec review](runs/collection-harness-review/spec-review-rvw-01.md), [final review](runs/collection-harness-review/spec-review-rvw-03.md) and local profile tests; local Linux evidence only.
- Cause and confidence (confirmed or hypothesis): confirmed; the existing owner tested body/metadata through the helper but did not constrain the exact tracked file set or verify custom metadata values directly. High confidence for this repository.
- Correction and observed result: contract corrected to extend the existing owner for exact tracked-file/no-extra/no-skip coverage and to compare pre/post `.opencode` metadata values; new generator tests target the genuinely untested scripts.
- Proposed prevention and applicability limits: before claiming a missing test or preservation guarantee, search existing test owners, identify the exact unprotected property, and prove the assertion fails when that property is removed. Applies to harness/test-contract reviews; does not replace full CI or host trials.
- Status: validated in context
- Next verification or supersession reference: rerun `test_agent_profiles.py` and the pre/post OpenCode metadata check in `collection-harness-review`; reuse this check on future profile-sync reviews.

## LL-051 — Partition validator findings by the documented legacy boundary, not only the newest entry

- ID and date: LL-051, 2026-12-19.
- Source role and task: orchestrator with factory-spec, `harness-review-followup` collection review after `collection-harness-review`.
- Project, environment and snapshot: PentaPRO collection at `ebd1685…`, Linux local checks; change contract after `hrf-spec-01` corrections.
- Trigger and observation: the prior 2026-12-19 proof validated only the newly added `LL-050` and described "zero schema findings", while `pro5 lessons check` reported six findings for post-boundary `LL-036`–`LL-038` (each missing `Status` and `Next`). The checker exits 0 despite findings, so a newest-entry spot check can look clean while the record violates its own `LL-031+` policy.
- Evidence reference and gaps: the lessons boundary note in `docs/agents/lessons-learned.md`; the checker JSON on `ebd1685`; the `harness-review-followup` proof. Local static evidence only.
- Cause and confidence (confirmed or hypothesis): confirmed for this record; validation was scoped to the new entry and did not partition the checker's findings by the documented legacy boundary, and exit status alone did not indicate findings.
- Correction and observed result: appended the missing fields to `LL-036`–`LL-038` after confirming their recorded final gates supported `validated in context`; the filtered check now requires zero findings after `LL-030` while `LL-001`–`LL-030` stay byte-unchanged.
- Proposed prevention and applicability limits: when a validator reports per-item findings and a legacy boundary exists, join findings to the governed IDs, require zero findings in the governed zone, and treat exit 0 as insufficient. Applies to schema-validated records with frozen legacy zones; it does not prove the semantic truth of an entry.
- Status: validated in context
- Next verification or supersession reference: reuse the boundary-partition assertion at the next lessons-record update and keep legacy findings informational.

## LL-052 — Execute every proof command verbatim before accepting a contract

- ID and date: LL-052, 2026-12-19.
- Source role and task: orchestrator with factory-spec `hrf-spec-01`, `harness-review-followup` specification review.
- Project, environment and snapshot: PentaPRO collection at `ebd1685…` with the active contract, Linux local checks.
- Trigger and observation: the first contract draft cited commands that were not runnable or not discriminating on the declared baseline: `pro5` was absent from `PATH`, `diff -rq skills .agents/skills` failed only on derived `__pycache__`, `run_events.py summary` lacked `--project`, a fixed lesson range would silently exclude future entries, and recorded counts came from an earlier snapshot. No blocking finding resulted, but the criteria could not be reproduced as written.
- Evidence reference and gaps: the `hrf-spec-01` report in the factory conversation; baseline command output in the run record and proof. Host `PATH` and working-tree artifacts vary.
- Cause and confidence (confirmed or hypothesis): confirmed for the recorded environment; proof commands were authored from intent rather than executed verbatim against the baseline, and stable predicates were not preferred over index ranges.
- Correction and observed result: proof now cites runnable commands (`cargo run --locked -- lessons check …`, `run_events.py --project . summary …`, `diff -rq -x __pycache__ …`), a filtered lessons assertion, an open-ended post-boundary range, and counts re-derived from final output.
- Proposed prevention and applicability limits: before accepting a contract, execute each proof command verbatim in the declared environment, confirm it discriminates the intended condition, exclude derived artifacts and prefer stable predicates over index ranges. Applies to maintenance contracts and check lists; it does not replace full CI or host trials.
- Status: validated in context
- Next verification or supersession reference: rerun the corrected commands after implementation and confirm each fails on the wrong behavior; carry the rule into the next contract.

## LL-053 — Record developer acceptance as a run-record gate when using an advance delivery waiver

- ID and date: LL-053, 2026-12-19.
- Source role and task: orchestrator second-pass review of `harness-review-followup` after the 2026-12-19 collection delivery.
- Project, environment and snapshot: PentaPRO collection at `41ce17b…`, Linux local checks; completed run records `docs/agents/runs/harness-review-followup/run.json` v8 and sibling `docs/agents/runs/collection-harness-review/run.json`.
- Trigger and observation: `harness-review-followup` recorded the developer's advance delivery authorization in `change.md`/`process.md` and in its run `operations[]` authorization strings, but its `run.json` gates were `hrf-spec`, `hrf-implementation`, `hrf-verify` and `hrf-review`, with no acceptance-type gate, while sibling runs record one (`rvw-accept`, `i19-accept`). The delivery was authorized, but the acceptance basis was not represented as a run-record gate.
- Evidence reference and gaps: `docs/agents/runs/harness-review-followup/run.json`; `docs/agents/runs/collection-harness-review/run.json` (`rvw-accept`); `skills/software-factory/references/run-records.md`; the second-pass proof. Local static evidence only.
- Cause and confidence (confirmed or hypothesis): confirmed for this run; the helper schema does not require an acceptance gate, so validation passed while the waiver appeared only in prose and `operations[]` authorization strings, not as a gate.
- Correction and observed result: the completed run is frozen evidence and is not rewritten; this lesson records the practice, and the `harness-review-second-pass` run records its own `hr2-accept` gate (kind `review`, required, basis `all`, evidence quoting the 2026-12-19 developer request, reason noting the advance-delivery waiver) before SHIP/DONE.
- Proposed prevention and applicability limits: before advancing a run to SHIP/DONE, verify the acceptance authority is represented as a run-record gate alongside the spec/verification/review gates; quote the actual wording and grant scope and never invent approval. The helper cannot authenticate an approval; the gate only makes the recorded acceptance visible. Applies to factory runs using advance authorization or a separate acceptance step.
- Status: proposed
- Next verification or supersession reference: confirm on the next factory run that its `run.json` includes the acceptance gate with the recorded authorization wording before SHIP/DONE.

## LL-054 — Keep proof snippets link-inert and re-run collection validation after contract edits

- ID and date: LL-054, 2026-12-19.
- Source role and task: orchestrator with factory-spec `hr2-spec-02`, `harness-review-second-pass` delta specification review.
- Project, environment and snapshot: PentaPRO collection at `41ce17b…` with the active second-pass contract, Linux local checks.
- Trigger and observation: `proof.md` embedded a literal Markdown link to the archive change record `pentapro/changes/archive/2026-12-19_collection-harness-review/change.md` inside an inline code span to describe a grep check. `python3 scripts/validate_collection.py` exited 1 with `missing or outside collection` because the validator resolves that syntax relative to the proof file's directory; the stated zero-issue check could not pass with the contract present.
- Evidence reference and gaps: the `hr2-spec-02` report in the factory conversation; `validate_collection.py` output (1022 Markdown, 1 issue before the fix; 0 issues after). Collection-validator behavior only; not a statement about CommonMark rendering across hosts.
- Cause and confidence (confirmed or hypothesis): confirmed for this validator; proof snippets were authored for readability without anticipating that a code span would be parsed as a link. High confidence from the failing validator line and the corrected 0-issue output.
- Correction and observed result: replaced the link-shaped grep with bracket-free fixed-string checks for the archive paths, made the README link targets explicit in `project.md`, and reran `validate_collection.py` to 0 issues.
- Proposed prevention and applicability limits: after every contract or documentation edit, run the collection validator; in change-record proof/process tables prefer plain paths or bracket-free fixed-string checks, and never embed link syntax that resolves relative to the change directory unless the target exists from there. Applies to collection Markdown maintenance, not a substitute for full `verify.sh` or hosted checks.
- Status: validated in context
- Next verification or supersession reference: rerun `validate_collection.py` to 0 issues after each contract edit in this and future maintenance changes.

## LL-055 — Restore repository-level invariants when replacing helper test suites

- ID and date: LL-055, 2026-12-20.
- Source role and task: orchestrator final harness review, `harness-final-review` baseline discovery and tests-first correction.
- Project, environment and snapshot: PentaPRO collection at `4e9ff916d9c872e052e1f9ad4dfbf8de527298c6`; Linux local checks; active contract reviewed at `hfr-spec-02` snapshot `f858edf8ffe016a16604ded0d8b1ee8d9077aa48adcffd3d627690c5040d2a8f`.
- Trigger and observation: `factory-pro5-convergence` deleted `scripts/tests/test_agent_profiles.py` together with its Python helper; remaining Pro5 tests covered `host check` only on temporary fixtures, so no test asserted that tracked `.github/agents/` is the exact six canonical Copilot files byte-identical to the Setup PentaPRO templates or that `host check` reports the real checkout current.
- Evidence reference and gaps: [run record](runs/harness-final-review/run.json), [spec review](runs/harness-final-review/spec-review-hfr-01.md), `scripts/tests/test_factory_agents.py` and `test/factory_primitives.rs`; local static and deterministic test evidence only.
- Cause and confidence (confirmed or hypothesis): confirmed; the helper-to-native cutover ported command behavior to Rust tests but did not port the repository-level invariant checks. High confidence from repository search and baseline test mapping.
- Correction and observed result: added `github_copilot_profile_mismatches` plus exact-six/canonical-copy assertions and a single-byte mutation negative control to `scripts/tests/test_factory_agents.py`, and a real-checkout `tracked_copilot_profiles_are_current_against_shipped_templates` test to `test/factory_primitives.rs`; both targeted suites pass.
- Proposed prevention and applicability limits: when deleting a helper and its tests, map each existing assertion or invariant to a replacement owner and keep repository-level checks independent of ignored files or a prebuilt binary. Applies to harness maintenance; deterministic checks do not establish host discovery or model behavior.
- Status: validated in context
- Next verification or supersession reference: rerun the profile copy/mutation test and Rust `host check` repository test in later maintenance; verify drift fails the Python negative control.

## LL-056 — Synchronize every current-status owner when templates or dated evidence change

- ID and date: LL-056, 2026-12-20.
- Source role and task: orchestrator final harness review, `harness-final-review` specification delta and documentation/template synchronization.
- Project, environment and snapshot: PentaPRO collection at `4e9ff916d9c872e052e1f9ad4dfbf8de527298c6`; Linux local checks; `hfr-spec-01`/`hfr-spec-02` contract reviews.
- Trigger and observation: the shipped Setup PentaPRO run-guide and PDSA templates omitted guidance already present in project `docs/agents/`; current host-discovery status was duplicated across `README.md`, `docs/reference/host-readiness-checklist.md` and `docs/reference/plugin-distribution.md`; plugin-distribution still named bundle 3.8.0 as current and ordered 3.7.1 before 3.7.0; `docs/reviews.md` stopped before later delivered reviews.
- Evidence reference and gaps: [run record](runs/harness-final-review/run.json), [spec review](runs/harness-final-review/spec-review-hfr-01.md), [delta review](runs/harness-final-review/spec-review-hfr-02.md); local documentation and validator evidence only.
- Cause and confidence (confirmed or hypothesis): confirmed; updates were applied to one owning copy or one dated section without propagating to the shipped template and all current-status owners. High confidence from source diffs.
- Correction and observed result: synced both shipped templates with regression assertions (observed red before sync, green after), advanced Setup PentaPRO to `2.11.1` and plugin bundle to `3.8.1` with regenerated metadata, updated README/plugin-distribution/review history and dated 2026-12-20 host observations while preserving 2026-11-21 and 2026-12-11 historical records; `validate_collection.py` and `package_plugin.py --check` pass.
- Proposed prevention and applicability limits: list all owners of a template clause or dated current-status fact and update non-historical copies together, preserving dated history; apply deterministic validators after each edit. This prevents document drift, not behavioral mismatch; actual host behavior still requires separate discovery or trials.
- Status: validated in context
- Next verification or supersession reference: rerun template/version/link validation and inspect all three current-status owners after the next host or template update.

## LL-057 — Verify local binary refresh against a fresh build and verify CLI side-effect flags

- ID and date: LL-057, 2026-12-20.
- Source role and task: orchestrator final harness review, `harness-final-review` local Pro5 refresh; delta spec review probe.
- Project, environment and snapshot: PentaPRO collection at `4e9ff916d9c872e052e1f9ad4dfbf8de527298c6`; Linux local Cargo 1.100.1; local `~/.local/bin` install.
- Trigger and observation: pre-refresh `~/.local/bin/pro5` and stale `target/release/pro5` shared SHA-256 `67e9688a…` and version `1.1.0` even though `src/main.rs` changed after that build; a disposable probe showed `cargo install` also writes `.crates2.json`/`.crates.toml`, while `--no-track` leaves pre-existing tracking metadata untouched.
- Evidence reference and gaps: [run record](runs/harness-final-review/run.json), [spec review](runs/harness-final-review/spec-review-hfr-01.md), [delta review](runs/harness-final-review/spec-review-hfr-02.md); local install evidence only.
- Cause and confidence (confirmed or hypothesis): confirmed; version/hash equality against an old target does not prove readiness, and the initial install command description omitted Cargo tracking side effects.
- Correction and observed result: rebuilt with `cargo build --release --locked`, installed with `cargo install --path . --locked --root "$HOME/.local" --force --no-track`; fresh `target/release/pro5` and installed binary both `d5257066677ebe13b774717967317c1cc8e6d7988343c34ff0de80d46be746d5`, `openspec` both `f3ab226f…`, pre-existing `.crates2.json`/`.crates.toml` hashes unchanged, and versions/help verified (`pro5 1.1.0`, `openspec 2.4.1`).
- Proposed prevention and applicability limits: record pre-refresh hashes/source revision, rebuild from the verified snapshot before comparing installed hashes, and test side-effect flags with sentinel files before promising exact effects. Applies to local source installs; no tag/release or production runtime claim follows.
- Status: validated in context
- Next verification or supersession reference: repeat fresh-build hash and sentinel comparison on the next local Pro5 install; verify metadata remains untouched.

## LL-058 — Derive proof synchronization claims from the final diff or a stale-token sweep

- ID and date: LL-058, 2026-12-20.
- Source role and task: orchestrator final harness review `harness-final-review`, correction batch after `hfr-verify-01` FAIL B1 and `hfr-review-01` B-01.
- Project, environment and snapshot: PentaPRO collection at implementation snapshot source `913a0f0d…`/full `73608e78…`; Linux local checks.
- Trigger and observation: `proof.md` claimed `pentapro/production/operations.md` current-bundle sentence was synchronized to plugin `3.8.1`, but line 5 still said `3.8.0`; validators and package checks passed because no check parses that baseline sentence. The same review also found the convergence review-index bullet linked intermediate NOT READY/FAIL reports beside a final PASS label.
- Evidence reference and gaps: [verification report](runs/harness-final-review/verify-hfr-01.md), [review report](runs/harness-final-review/review-hfr-01.md), [run record](runs/harness-final-review/run.json); local documentation evidence only.
- Cause and confidence (confirmed or hypothesis): confirmed; evidence rows were authored from intended edits rather than derived from a final version sweep/diff, and review links did not label intermediate corrected rounds. High confidence from source and gate output.
- Correction and observed result: updated operations baseline to 3.8.1, reran validator/verify and version sweep, added this review's index entry with valid run-record link, and relabeled convergence intermediate reports while making final run-record/archived proof primary.
- Proposed prevention and applicability limits: when declaring owner files synchronized, derive the changed-owner list from the actual diff and run an old-version/stale-token grep across non-historical owners before freezing proof; label intermediate failing reports explicitly in history indexes. Applies to documentation/metadata maintenance; does not replace deterministic tests or hosted gates.
- Status: validated in context
- Next verification or supersession reference: rerun stale-token grep and `scripts/validate_collection.py` after the next version/doc sync; confirm proof names match actual changed files.

## LL-059 — Synchronize active-change phase, next action and task checkboxes with run state before review

- ID and date: LL-059, 2026-12-20.
- Source role and task: orchestrator final harness review `harness-final-review`, correction batch after `hfr-review-01` B-02.
- Project, environment and snapshot: PentaPRO collection at implementation snapshot source `913a0f0d…`/full `73608e78…`; Linux local checks.
- Trigger and observation: `change.md` status said Verifying, `run.json` state was VERIFY with HFR-T1..T3 done, and `proof.md` recorded executed checks, but `process.md` still said CONTRACT phase/spec delta pending with every task unchecked and `change.md` next action still said dispatch `factory-spec` then implement.
- Evidence reference and gaps: [review report](runs/harness-final-review/review-hfr-01.md), [run record](runs/harness-final-review/run.json), change/process files; local record evidence only.
- Cause and confidence (confirmed or hypothesis): confirmed; checkpoints updated run state, top-level status and proof but not the prose phase/next-action/task ledger, and deterministic validators do not parse that prose. High confidence from direct comparison.
- Correction and observed result: reconciled phase/next action/task checkboxes in the active change files with run state and recorded the correction batch; re-verification/re-review follow the new snapshot.
- Proposed prevention and applicability limits: pair every run checkpoint/state update with active-change phase, next-action and checkbox edits and inspect stale prose before dispatching review. Applies to active factory-change records; it does not replace run-record schema checks or evidence validation.
- Status: validated in context
- Next verification or supersession reference: compare active change prose with `run.json` state/tasks and run `pro5 run check` before the next review dispatch.

## LL-060 — Validate pinned external oracle identity before mutating generated output

- ID and date: LL-060, 2026-12-20.
- Source role and task: orchestrator with factory review responses, `factory-readiness-followup` asset capture safety task.
- Project, environment and snapshot: PentaPRO collection at `132b5ed81956686a6745d1c89caf1bdb02e21375`, Linux local checks; `scripts/capture_integrations_assets.py` and its tests.
- Trigger and observation: the capture helper checked `git rev-parse HEAD` against the pinned OpenSpec commit only when `--record` was supplied, and only after deleting/recreating `--out`. Without `--record` a different checkout could produce assets labeled with the pinned commit; with `--record` a wrong commit was refused after output was destroyed.
- Evidence reference and gaps: attached read-only review finding F-01; baseline source inspection; new tests for wrong-commit refusal with/without `--record`, generation-failure preservation, valid capture and recorded identity in `scripts/tests/test_capture_integrations_assets.py`.
- Cause and confidence (confirmed or hypothesis): confirmed; identity validation was coupled to the optional record argument and ordered after destructive output handling, and subprocess failures were uncaught.
- Correction and observed result: `capture_integrations_assets.py` now resolves and validates the commit before any output mutation, catches capture failures cleanly, stages generation in a sibling temporary tree and replaces `--out` with restore-on-failure; focused capture tests pass (10/10).
- Proposed prevention and applicability limits: for generators consuming a pinned external oracle, validate identity before side effects, stage output off-target and publish only on success, and test refusal/preservation paths with fixtures. Applies to maintainer capture/generator helpers; it does not replace a real pinned-oracle replay or Rust manifest/hash checks.
- Status: validated in context
- Next verification or supersession reference: rerun the capture test suite and the Rust integration asset tests after any generator or asset-manifest change; verify no wrong-commit invocation can create or replace `--out`.

## LL-061 — Preserve frozen completed run and change records when reviews note stale historical prose

- ID and date: LL-061, 2026-12-20.
- Source role and task: orchestrator evaluating attached read-only review responses for `factory-readiness-followup`.
- Project, environment and snapshot: PentaPRO collection at `132b5ed81956686a6745d1c89caf1bdb02e21375`, Linux local checks; archived changes and run records from 2026-12-19/20.
- Trigger and observation: multiple review responses requested or noted stale `next_action` prose, unchecked archived checklists, missing durable final gate reports for an older convergence run, a non-terminal historical CI observation, mischaracterized historical verify framing and missing historical lesson dispositions. Editing those records would rewrite frozen evidence and fabricating post-hoc reviewer reports would invent provenance.
- Evidence reference and gaps: `skills/software-factory/references/closure.md` and `run-records.md` completed-record rules; archived `factory-pro5-convergence`/`harness-final-review` records cited in the attached responses; this change's disposition table.
- Cause and confidence (confirmed or hypothesis): confirmed policy conflict; the hand-written success-path prose of earlier records is not automatically updated and the repository explicitly freezes completed archival evidence.
- Correction and observed result: historical archives/run records/events/lessons remained byte-unchanged; the successor change records the review disposition, explains why post-hoc reports/events are not created, and applies durable prevention to current guidance ("synchronize active-change prose before review" and reading frozen records as historical checkpoints).
- Proposed prevention and applicability limits: at acceptance, reconcile current owners and future run records; never rewrite a frozen record or invent missing evidence solely to satisfy a later review. Applies to completed factory artifacts; a genuinely authorized historical correction would need explicit separate scope and honest provenance.
- Status: validated in context
- Next verification or supersession reference: inspect the archived disposition table and confirm prior run/change files are unchanged by this change; apply the current-prose sync check before each future review dispatch.

## LL-062 — Convert stdout and stderr write failures into the documented operational exit class

- ID and date: LL-062, 2026-12-20.
- Source role and task: orchestrator with factory review responses, `factory-readiness-followup` Pro5 CLI robustness task.
- Project, environment and snapshot: Pro5 `1.1.0` source at `132b5ed81956686a6745d1c89caf1bdb02e21375`, Linux local checks; `src/main.rs`, `test/cli_robustness.rs`.
- Trigger and observation: `pro5 host inventory --project . --json > /dev/full` panicked while printing to stdout and exited 101, violating the documented exit-1 operational-error contract for output failures such as a full disk or closed pipe.
- Evidence reference and gaps: attached review finding F-03 and reproduced panic output; new Linux-only test in `test/cli_robustness.rs`; README exit-code contract.
- Cause and confidence (confirmed or hypothesis): confirmed; Rust `println!` panics on write failure and `main` did not classify or catch stdout/stderr print panics.
- Correction and observed result: `main` installs a panic hook that recognizes print-to-stdout/stderr write failures, records the output-error class, writes a concise `io_error` stderr line and exits 1; genuine internal panics retain their normal diagnostics/exit path. Focused `cli_robustness` tests pass including `/dev/full`.
- Proposed prevention and applicability limits: CLI write failures on stdout/stderr should map to the documented operational error class, with a platform-gated regression using a full device or failing writer; do not swallow unrelated panics. Applies to Pro5's synchronous CLI output; pipe/disk failure semantics on Windows and broken-pipe edge cases remain separate platform evidence.
- Status: validated in context
- Next verification or supersession reference: rerun the `cli_robustness` suite after output/dispatch changes and confirm `/dev/full` exits 1 without panic text; add platform-specific evidence if Windows behavior is claimed.


## LL-063 — Validate contract SHAs, write-scope closure and proof placeholders before specification review

- ID and date: LL-063, 2026-12-20.
- Source role and task: orchestrator evaluating `frf-spec-01` NOT READY and `frf-spec-02` delta review in `factory-readiness-followup`.
- Project, environment and snapshot: PentaPRO collection at `132b5ed81956686a6745d1c89caf1bdb02e21375`, Linux local checks; active change contract and run record.
- Trigger and observation: `frf-spec-01` found a mistyped full baseline SHA (B-01), an explicit write scope missing owners required by the contract's own proof (B-02), an imprecise verify/CI parity assertion (B-03), and concurrent implementation before the spec verdict (B-04). The delta review also noted proof text/counts lagged the live run record and referenced an as-yet-unwritten verification report.
- Evidence reference and gaps: `docs/agents/runs/factory-readiness-followup/spec-review-frf-01.md` and the delta `frf-spec-02` result; corrected contract files and run record.
- Cause and confidence (confirmed or hypothesis): confirmed; SHAs and owner lists were hand-transcribed without mechanical checks against Git and the final requirement-to-owner map, and proof/runtime counts were edited during review.
- Correction and observed result: corrected the baseline SHA, expanded the explicit write scope to all owners/closure files, defined exact parity assertions, disclosed the concurrent timing and retained-edit reconciliation, froze contract/proof before delta review, and updated run checkpoints with task checkboxes; `frf-spec-02` returned PASS WITH NOTES with 0 blocking.
- Proposed prevention and applicability limits: before requesting spec review, mechanically verify every full SHA with `git rev-parse`, compare the union of acceptance/proof/test owners against the declared write scope, execute/validate proof commands and label planned reports, and pair run checkpoints with task prose. Applies to contract authoring; it does not replace semantic review or independent verification.
- Status: validated in context
- Next verification or supersession reference: apply the pre-review checklist on the next change contract and confirm no contract edits occur during review except recorded notes.


## LL-064 — Pair preservation and parity safeguards with negative controls at the exact protected boundary

- ID and date: LL-064, 2026-12-20.
- Source role and task: orchestrator after `frf-review-01` isolated probes in `factory-readiness-followup`.
- Project, environment and snapshot: PentaPRO collection at `132b5ed81956686a6745d1c89caf1bdb02e21375` plus retained readiness edits; Linux local checks.
- Trigger and observation: raw substring assertions in `test_verify_sh.py` stayed green after commenting out `set -euo pipefail`, `cd`, or a CI validation command, and the capture failure test used a node-capture failure that occurred before staging was created, so it did not exercise the staging rollback boundary.
- Evidence reference and gaps: `docs/agents/runs/factory-readiness-followup/review-frf-01.md` F-01/F-02; isolated `/tmp` mutation probes; updated `scripts/tests/test_verify_sh.py` and `scripts/tests/test_capture_integrations_assets.py`.
- Cause and confidence (confirmed or hypothesis): confirmed; tests asserted presence anywhere in raw text rather than active non-comment lines, and preservation tests triggered failure before the guarded side-effect boundary.
- Correction and observed result: verify/CI tests parse active non-comment shell/workflow lines, compare the exact ordered preamble prefix and commands, and include comment/prefix/reorder mutation controls; capture tests inject failure after Node capture during staging, cover record failure with and without prior output and symlinked oracle-dist refusal, and all pass while mutation probes fail as expected.
- Proposed prevention and applicability limits: for every preservation or parity claim, ask whether the smallest realistic mutation that disables the safeguard makes the test fail, and place failure injection after the effect boundary. Applies to test/control design; does not replace pinned-oracle replay or hosted/native platform evidence.
- Status: validated in context
- Next verification or supersession reference: rerun the mutation controls when `verify.sh`, `validate.yml` or capture publication assumptions change; inspect negative control output in future review.


## LL-065 — Create executable test fixtures outside multithreaded processes to avoid Linux ETXTBSY

- ID and date: LL-065, 2026-12-21.
- Source role and task: orchestrator evaluating read-only review responses in `factory-determinism-followup`, FDF-R2/T3 Linux i15 reliability fix.
- Project, environment and snapshot: PentaPRO collection at `6343159e895b201deda7b6661181b56ab41f5156`; hosted Linux CI run `50690028841`; local Linux Cargo 1.100.1.
- Trigger and observation: hosted `Validate Pro5` Linux failed in `test/i15.rs::shim_forwards_success_failure_stdin_and_missing_sibling` at line 205 with `Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }` after copying the shim binary and spawning it from the multithreaded integration test process.
- Evidence reference and gaps: hosted CI log and annotation; `test/i15.rs` source; 10 consecutive full `cargo test --locked --test i15` runs passed after the fix; local Linux/POSIX evidence only.
- Cause and confidence (confirmed or hypothesis): confirmed from the failing line and test structure: creating/copying an executable opens a write descriptor in the multithreaded test process; a concurrent test's fork can inherit that descriptor briefly until exec, causing the subsequent exec of the new file to return ETXTBSY. The CI log alone did not include which concurrent child held the descriptor, so the exact interleaving is inferred with high confidence.
- Correction and observed result: on Unix, test helpers create the copied shim with a child `cp` and write the fake sibling script through a child `sh` pipeline (then chmod) so the test process never holds a write descriptor to a file it is about to execute; no retries or weakened assertions were added. Windows keeps direct `fs::copy`.
- Proposed prevention and applicability limits: when a test executes a freshly written executable in a multithreaded process on Unix, create the file in a helper process or serialize executable creation against all process spawns; do not mask with blind retries. Applies to test harnesses; similar in-process executable writes in other test binaries (`test/i13.rs`, `test/i16.rs`, `test/i18.rs`, `test/i19.rs`) remain a documented residual risk rather than proof they cannot race.
- Status: validated in context
- Next verification or supersession reference: rerun focused i15 concurrency rounds after test-spawn changes and inspect any ETXTBSY report against this cause; if other binaries flake, apply a shared helper in a separate authorized change.


## LL-066 — Contain read-only audit lookups by ID, canonical root, regular files and stored identity

- ID and date: LL-066, 2026-12-21.
- Source role and task: orchestrator evaluating read-only review responses in `factory-determinism-followup`, FDF-R1/T2 audit containment fix.
- Project, environment and snapshot: PentaPRO collection at `6343159e895b201deda7b6661181b56ab41f5156`; `src/audit.rs`; Linux local checks.
- Trigger and observation: review found `pro5 audit report --run` joined the requested value directly to `docs/agents/runs`, accepted traversal or symlink paths, did not require regular files and did not compare `run.json.run_id` with the requested ID, so a report could read external files or mislabel identity.
- Evidence reference and gaps: static source inspection and new tests `audit_report_rejects_unsafe_paths_and_identity_mismatch` plus extended valid human/subdirectory checks in `test/compat.rs`; no external exploit run; Windows audit runtime not exercised (POSIX test target only).
- Cause and confidence (confirmed or hypothesis): confirmed; the old `find_run_dir` used an unchecked `join` and `is_file`, and `build` trusted the stored `run_id` without comparison.
- Correction and observed result: `audit` now requires `run_state::is_identifier`, canonicalizes the base and asserts canonical `docs/agents/runs`, rejects symlinked/non-directory roots/runs and symlinked/non-regular `run.json`/`events.jsonl`/`metrics.jsonl`, reads via no-follow single-open helper, verifies stored/requested `run_id`, and keeps the valid report format; adversarial tests assert exit 1, empty stdout and no secret leak while valid JSON/human reports and subdirectory lookup pass.
- Proposed prevention and applicability limits: read-only selectors should validate identifier grammar, root containment and file kind before reading, verify record identity, and test traversal/symlink/mismatch/no-leak plus valid subdirectory access. Applies to filesystem-backed audit/report commands; structural checks still do not prove evidence truth and Windows runtime remains separate.
- Status: validated in context
- Next verification or supersession reference: rerun `cargo test --locked --test compat audit` after selector changes and add cross-platform audit runtime tests if Windows behavior is claimed.


## LL-067 — Check every command's documented side effects before labeling a class local or noninteractive

- ID and date: LL-067, 2026-12-21.
- Source role and task: `factory-spec` review `fdf-spec-01` B-01 and `fdf-spec-02` delta in `factory-determinism-followup`; orchestrator README correction.
- Project, environment and snapshot: PentaPRO collection at `6343159e895b201deda7b6661181b56ab41f5156`; active contract and README.
- Trigger and observation: the draft contract required README to call the whole native CLI local/noninteractive while attributing interactive/network operations only to the compatibility facade; review found native `quiz publish` invokes `gh`/GitHub outside `--dry-run` and `receipt exec` spawns caller-authorized argv with caller-owned effects.
- Evidence reference and gaps: `docs/agents/runs/factory-determinism-followup/spec-review-fdf-01.md`; `src/quiz.rs`, `src/receipts.rs`, README command sections; corrected contract passed delta review with 0 blocking.
- Cause and confidence (confirmed or hypothesis): confirmed; the wording classified commands by broad family instead of checking actual process/network/editor effects, risking a different overbroad claim.
- Correction and observed result: README now scopes local/noninteractive wording to native specification commands and local deterministic automation, names `receipt exec` and `quiz publish` exceptions and the compatibility facade's interactive prompts/editor/network surfaces, and `test_release_distribution.py` asserts those qualified tokens; no runtime behavior changed.
- Proposed prevention and applicability limits: before documenting a command class as local/noninteractive/offline, enumerate its commands and inspect source/tests for process spawns, network calls, editor handoff and caller-owned effects; state exceptions explicitly and assert the qualified wording. Applies to documentation and policy claims, not proof of runtime behavior at all boundaries.
- Status: validated in context
- Next verification or supersession reference: rerun README policy-token assertions when command surfaces change and re-check side-effect exceptions against source.


## LL-068 — Test the exact guarded boundary and make each negative control fail on its own guard

- ID and date: LL-068, 2026-12-21.
- Source role and task: `factory-reviewer` `fdf-review-01` findings F-01/F-02 and verification observations in `factory-determinism-followup`; orchestrator correction batch.
- Project, environment and snapshot: PentaPRO collection at `6343159e895b201deda7b6661181b56ab41f5156` plus follow-up implementation snapshot `68430f50…`; Linux local checks; `scripts/package_plugin.py`, `scripts/tests/test_package_plugin.py`, `src/audit.rs`, `test/compat.rs`.
- Trigger and observation: `git add -N` left a skill draft out of `--others` but in `--cached`, so the exporter packaged its working-tree bytes; audit negative fixtures used a traversal target at a different path than the joined value, symlinked fixtures used mismatched stored IDs that could mask a lost symlink guard, and non-regular fixtures asserted only generic failure while proof claimed broader coverage.
- Evidence reference and gaps: `docs/agents/runs/factory-determinism-followup/review-fdf-01.md` F-01/F-02; isolated `/tmp/opencode` intent-to-add and audit probes; updated tests and doc wording.
- Cause and confidence (confirmed or hypothesis): confirmed; guard tests did not reproduce the exact index/file state named in the guarantee, and an unrelated later check could satisfy generic failure assertions.
- Correction and observed result: `package_plugin.py` rejects both untracked entries and intent-to-add index entries before output creation, with staged-inclusion regression tests; audit tests seed the actual traversal target, use matching stored/requested IDs for symlink/non-directory fixtures, assert specific refusal errors for each guard, add missing root/intermediate/non-regular fixtures and an ENOTDIR walk-up regression; docs/proof wording reconciled.
- Proposed prevention and applicability limits: derive negative fixtures from the exact guarantee, assert the specific rejection reason and no-leak output, and check that disabling only the intended guard makes the test fail; use a temporary pre-fix probe when practical. Applies to guardrail tests; does not prove absence of race conditions or every filesystem state.
- Status: validated in context
- Next verification or supersession reference: rerun focused guard suites after index/path logic changes and repeat the specific-guard mutation check for new refusal branches.


## LL-069 — Apply the child-process executable-fixture rule to POSIX integration test binaries

- ID and date: LL-069, 2026-12-21.
- Source role and task: orchestrator evaluating lessons after `factory-determinism-followup`; applying LL-065 prevention across remaining integration test binaries.
- Project, environment and snapshot: PentaPRO collection at `6bc0390c98e471bcc14c32c6d21c92ba3cdd56fc` with local `factory-hygiene-followup` changes; `test/support/mod.rs`, `test/i13.rs`, `test/i16.rs`, `test/i17.rs`, `test/i18.rs`, `test/i19.rs`, `test/version.rs`, `test/workset_open.rs`, `test/store_setup.rs`, `test/worksets.rs`; Linux local checks.
- Trigger and observation: LL-065 documented in-process executable fixture creation; the same inherited write-descriptor window could intermittently cause Linux ETXTBSY when another test thread forks concurrently. A follow-up sweep found additional in-process executable writers in `test/workset_open.rs`, `test/store_setup.rs`, `test/worksets.rs` and `test/version.rs` beyond `i13/i16/i18/i19`; `i18` also had a hard-link/copy/retry workaround for copied binaries.
- Evidence reference and gaps: LL-065; test fixture source sweep for `from_mode(0o755)`/`#!/bin/sh` writers and execution sites; repeated full Cargo suites and focused `i13/i16/i18/i19` runs after the refactor; no new observed CI failure in those binaries prompted this change.
- Cause and confidence (confirmed or hypothesis): confirmed structural risk — in-process write then spawn remained; the actual race window is timing-dependent.
- Correction and observed result: shared `support::write_executable`/`copy_executable` helpers create/copy executables in child processes; `i13/i16/i18/i19`, `workset_open`, `store_setup`, `worksets` and the Unix-gated `version` fixture use them; `i18`'s copy fallback uses child `cp` and its retry helper was removed; `i15` keeps its equivalent local helper (`i15.rs:47` chmods a child-copied file without holding a write descriptor) and `version.rs` retains a Windows-only `fs::copy` outside the Linux/POSIX ETXTBSY class; remaining `0o755` matches are directories, non-executed fixtures or tests intentionally creating non-executable files. `cargo fmt/clippy/test` (33 groups/1166 passed), strict parity 10, Windows-target check/clippy, `scripts/verify.sh`, and repeated focused runs passed.
- Proposed prevention and applicability limits: when a test writes an executable and another test thread may spawn processes, route creation through the shared child-process helper instead of adding retries; keep direct copy only where platform semantics make it irrelevant. Applies to POSIX Rust integration tests; it does not prove race-free behavior for other file types.
- Status: validated in context
- Next verification or supersession reference: rerun `cargo test --locked` and repeated `i13/i16/i18/i19` plus affected integration tests after adding executable fixtures; re-sweep executable writers when adding a new test binary.


## LL-070 — Verify named test-token claims and synchronize policy/proof/record text in one batch

- ID and date: LL-070, 2026-12-21.
- Source role and task: `factory-verifier` `fdf-verify-02` and `factory-reviewer` `fdf-review-02` late lesson candidates from `factory-determinism-followup`.
- Project, environment and snapshot: PentaPRO collection at `6bc0390c98e471bcc14c32c6d21c92ba3cdd56fc`; archived change proof, `scripts/tests/test_release_distribution.py`, archived change/process and run records.
- Trigger and observation: proof claimed a named README test asserted an intent-to-add token while the named test only asserted a related phrase (N-01), and a correction batch left one active `Next action`/scope sentence out of sync until delta review noticed it (N-02). Both were non-blocking but exposed hand-transcribed evidence drift.
- Evidence reference and gaps: `docs/agents/runs/factory-determinism-followup/verify-fdf-02.md` N-01; `docs/agents/runs/factory-determinism-followup/review-fdf-02.md` N-02; final proof/test/record diff.
- Cause and confidence (confirmed or hypothesis): confirmed; proof assertions were written from intent rather than mechanically checked against the named test file, and record edits were split across parallel commands.
- Correction and observed result: narrowed proof wording to the actually asserted test token while keeping behavior coverage attributed to `test_package_plugin.py`, and synchronized README heading, change/process next-action/scope wording and run-record evidence before final closure; delta re-review found no blocking findings.
- Proposed prevention and applicability limits: before claiming a named test asserts a token, grep that test file for the exact literal; update docs, test tokens, proof wording and every canonical active record in one atomic correction batch, then inspect the resulting diff. Applies to evidence/documentation maintenance, not runtime correctness.
- Status: validated in context
- Next verification or supersession reference: run a mechanical token grep for every named-test evidence row in the next review closure and recheck all active Next action/scope fields against `run.json` before shipping.
