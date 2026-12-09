# PROCESS — accepted specification index

Scope: PentaPRO collection native SDD migration. Reconciliation status: Consistent after preservation/link checks; result acceptance received on 2026-11-22. The owner authorized consolidation, archive, commit and normal push with “sim, prossiga”; no additional approval is required for these steps.

The five pillar records own their facts: [PRODUCT](../product/features.md), [PROJECT](../project/architecture.md), [PRODUCTION](../production/operations.md) and [PROOF](../proof/verification.md). [Change control](change-control.md) preserves the governing change identity and authority.

The host main session alone integrates work, records checkpoints and writes lessons. The factory dispatches scoped specialists, obtains specification review before dependent implementation, verifies/reviews integrated work and presents the result for explicit developer acceptance. Default result approval covers consolidation/archive/commit/normal push; explicit separate or local-only instructions prevail. Silence, elapsed time, model verdict and policy approval do not count as result acceptance.

Migration outcome: consolidation, archival and normal publication completed at `a012b2b76453d6736ad474eebf8f72d8e274895d`; the shipper confirmed the remote ref and [CI run 45069113369](https://github.com/teknolista/pentapro/actions/runs/45069113369) passed. The retrospective is complete. The earlier statement that its late receipts and proposed lessons were local described the closure snapshot; those records are now in repository history. Inspect the current owning run and Git state for later maintenance instead of repeating that completed publication.

Resume guidance: do not repeat that completed migration. For new work, establish its own scope/change and inspect current source. Historical execution/publication receipts remain in the [completed run](../../docs/agents/runs/native-sdd-process/run.json); a later maintenance edit does not reopen it or relabel its old evidence as current.

## Current workspace maintenance — 2026-11-23

The [documentation reconciliation](documentation-reconciliation.md) and [tooling provenance](tooling-sync.md) record the 2026-11-23 author review and local synchronization; that is a dated snapshot, and later reviews supersede its counts. The [factory-invocation-history change](../changes/archive/2026-12-02_factory-invocation-history/change.md) was accepted by the developer and archived on 2026-12-02; its recorded source publication and consumer adoption remain historical facts. The [workspace delivery run](../../docs/agents/runs/workspace-git-delivery/run.json) is historical execution evidence; inspect current Git/source state before repeating any delivery.

## Current report-driven maintenance

The [harness-review-hardening change](../changes/archive/2026-12-02_harness-review-hardening/change.md) was accepted by the developer and archived on 2026-12-02. The [assessment](../../docs/harness-review-2026-11-23.md) records recommendation dispositions and executable coverage; completed earlier run fingerprints and evidence remain preserved.

## Factory change closure — 2026-12-02

The developer explicitly accepted and authorized closure/archive for the remaining active factory changes: [factory-invocation-history](../changes/archive/2026-12-02_factory-invocation-history/change.md), [factory-quality-upgrade](../changes/archive/2026-12-02_factory-quality-upgrade/change.md), [harness-review-hardening](../changes/archive/2026-12-02_harness-review-hardening/change.md), and [receipt-closeout](../changes/archive/2026-12-02_receipt-closeout/change.md). Their change records retain the actual publication/CI evidence where it existed; this closure records acceptance, archive, and administrative reconciliation. No merge, deployment, or release authority was inferred.


## Engine program roadmap

The living roadmap for PentaPRO Engine increments is maintained in [engine-roadmap.md](engine-roadmap.md). It records I1–I8 as completed/archived and I9 as the next sequential increment, with one change per increment and the factory flow: open change → spec review → implement in Rust → verify + review → dev acceptance → consolidate/archive/publish. I6 was accepted with notes on 2026-12-07 and archived at [2026-12-07_engine-task-state](../changes/archive/2026-12-07_engine-task-state/change.md). I7 was accepted, independently verified and reviewed on 2026-12-08 and archived at [2026-12-08_engine-approved-delivery](../changes/archive/2026-12-08_engine-approved-delivery/change.md); its contract passed spec review and the decisions were approved before implementation. Contract and final gate state are recorded in the run record; publication is tracked there. I8 was accepted on 2026-12-09 after independent verification and review and archived at [2026-12-09_engine-host-automation](../changes/archive/2026-12-09_engine-host-automation/change.md); its contract also passed spec review and decisions were approved before implementation. Contract and final gate state are recorded in the run record; publication is tracked there.

## Engine delivery

The developer approved the reviewed Engine I1 result and its consolidation/archive/commit/normal-push scope on 2026-11-26. [Engine I1 history](../changes/archive/2026-11-26_engine-foundation/process.md) retains the distinction between accepted native CLI behavior and pending full compatibility and automation. Publication is confirmed separately in the [run record](../../docs/agents/runs/engine-foundation/run.json); do not infer success from approval.


## OpenSpec reader I2 delivery

The developer approved the reviewed limited OpenSpec reader on 2026-11-27, including consolidation, archival, commit and normal push. The [archived I2 change](../changes/archive/2026-11-27_openspec-reading/change.md) records the accepted scope and explicitly pending broader compatibility. Publication status is recorded separately in the [execution record](../../docs/agents/runs/engine-openspec-read/run.json). Continue future increments as new changes; never infer full parity from I2.

## OpenSpec validation I3 delivery

The developer accepted the reviewed I3 result on 2026-12-02, including consolidation, archival, commit and normal push. The [archived I3 change](../changes/archive/2026-12-02_openspec-validation/change.md) records the offline, read-only, explicitly typed single-main-spec validator, its strict warning behavior and the documented symlink-read divergence from I2 show. Publication is recorded separately in the [execution record](../../docs/agents/runs/engine-openspec-validate/run.json): primary `9a6d5a9c429cf2fe29e8940c554c81ad50d75409` with receipt closeouts. Never infer full OpenSpec parity from I3.

## OpenSpec stores/worksets I4 delivery

The developer approved the reviewed I4 result on 2026-12-04, including consolidation, archival, commit and normal push. The [archived I4 change](../changes/archive/2026-12-04_engine-stores-worksets/change.md) records the accepted noninteractive ENG-010 scope (stores/worksets/root/env/migration binding), explicit deferrals (TTY/open/context/config/init-update), and residual limits. Publication status is recorded separately in the [execution record](../../docs/agents/runs/engine-stores-worksets/run.json). Continue with I5 as a new change; never infer full OpenSpec parity from I4.

Post-acceptance documentation pendencies (I1–I4 status text, evidence-artifact paths, coverage-label convention, and an offline differential preflight test) were resolved and published at `09c1725db2ac5208f7a2e1c732b46f29fe7ec62a`; the administrative receipt was `308b5e5e39d190379cb2f2d26dccc9f705dc72f0`. The receipts-only classifier rejected that receipt because it added gates to the run record, so this note is a full-scope corrective commit. No source behavior changed.

## Engine extended parity I5 — archived (2026-12-05)

The [archived I5 change](../changes/archive/2026-12-05_engine-extended-parity/change.md) was opened on 2026-12-04 as the active I5 increment. Its five-pillar contract and 188-row behavior/oracle matrix passed independent spec review at `spec-i5-07` (normative snapshot `ee0126ba…`; two non-blocking wording notes). The developer approved the proposed decision set on 2026-12-05: I5-D-01..15, `globset 0.4.x`, pinned asset capture with SHA-256 manifests, bounded global side effects, and the I4-D-01/02 scope confirmation. S1–S9 were implemented and independently verified/reviewed: 477 cargo tests pass, clippy/fmt are clean, and the I5 differential families pass against the pinned oracle. The developer instructed finalization on 2026-12-05; the change was consolidated, archived and published by normal commit/push. No merge, release or deployment authority was inferred. The [run record](../../docs/agents/runs/engine-extended-parity/run.json) owns execution state.

## Engine extended parity I5 delivery

The reviewed I5 result was accepted under the developer instruction to finalize all pending steps on 2026-12-05. The change was consolidated and archived at [2026-12-05_engine-extended-parity](../changes/archive/2026-12-05_engine-extended-parity/change.md), and the primary delivery was published at `6e074b61e04a953419ce76937c4d387d171291d3`. CI passed for that commit: Rust validation run 47537275792 and collection validation run 47537275797; the corrective documentation commit `94aec28dd847bfd66d8fc858e161f25a48a7e5d8` also passed Rust 47537564415 and collection 47537564461. Delivery was performed by the orchestrator directly rather than through the available `factory_shipper` role, so the run records no primary shipper invocation. The administrative receipt `3253893e7ffb79c5340d11a531a21f2e94276144` changed governing gates and was rejected by receipts-only validation (`Closeout changed governing gates`); independently, its invocation ledger retains 21 dispatches without terminal events (18 verify/review returns and 3 implementer slices). The observed outcomes are documented in `verification-i5-*.md`, `review-i5-*.md` and the run tasks; terminal events were not appended before the delivery records were frozen, and no historical event or timestamp is reconstructed. This full-scope corrective note records the publication facts without changing source behavior. No merge, release or deployment authority was inferred.

## Engine task state I6 — archived (2026-12-07)

The I6 change [2026-12-06_engine-task-state](../changes/archive/2026-12-07_engine-task-state/change.md) was opened on 2026-12-06 and archived on 2026-12-07 after acceptance. It defines deterministic task planning (ENG-013), run checkpoint compatibility/CAS (ENG-014), append-only invocation events (ENG-015), criterion evidence and command receipts (ENG-016) and receipt-backed TDD evidence (ENG-029). The five-pillar contract and behavior/oracle matrix are written. The developer approved I6-D-01..22, the I6-X-02 timestamp narrowing and the dependencies on 2026-12-06; SL1–SL6 are implemented: ordered JSON, run state, append-only events, receipts, plan/DAG/evidence and TDD, with Rust integration tests; I6-D-22 records the embedded differential-evidence decision. The developer accepted the reviewed result with notes on 2026-12-07 and the change is archived. Final gate and publication state are recorded in the run record.

Post-acceptance reconciliation on 2026-12-07 consolidated the accepted I6 behavior into [PRODUCT](../product/features.md), [PROJECT](../project/architecture.md), [PRODUCTION](../production/operations.md) and [PROOF](../proof/verification.md); it also corrected stale increment text and recorded the frozen fingerprint and open-invocation provenance in [baseline-reconciliation-2026-12-07.md](../../docs/agents/runs/engine-task-state/baseline-reconciliation-2026-12-07.md). It did not change Engine behavior, the archived I6 contract or the frozen run record. The reconciliation was published in `2496d3a8521ba1ebc3ac5cd4a7d40931991e31b9`; CI Rust `47925209785` and collection `47925209800` passed. Its `factory_shipper` invocation has no durable run record; the observed delivery is recorded in [shipper-invocation-2026-12-07.md](../../docs/agents/runs/engine-baseline-reconciliation/shipper-invocation-2026-12-07.md).

## Engine approved delivery I7 — archived (2026-12-08)

The I7 change [2026-12-08_engine-approved-delivery](../changes/archive/2026-12-08_engine-approved-delivery/change.md) was accepted by the developer on 2026-12-08 after independent verification and review. It delivers approval-bound, loss-aware closeout for ENG-017/018: immutable approvals bound to a reviewed snapshot, loss-aware consolidation, collision-safe archive with declared link updates, delivery plan/record/verify with explicit effect scope and blockers, and journaled recovery. The Engine performs no Git publication. Publication is recorded in the [run record](../../docs/agents/runs/engine-approved-delivery/run.json); do not infer success from approval.

## Engine host automation I8 — archived (2026-12-09)

The I8 change [2026-12-09_engine-host-automation](../changes/archive/2026-12-09_engine-host-automation/change.md) was accepted by the developer on 2026-12-09 after four read-only verification reports and independent verification/review. It delivers project-scoped ENG-019–024 automation: host inventory/diagnose, setup plan/apply/recover, bundle inventory/verify, lessons check/candidates, profile resolution and local metrics, with no network, model, host dispatch or Git mutation. Publication status and receipts are recorded in the [run record](../../docs/agents/runs/engine-host-automation/run.json); do not infer publication from acceptance alone.
