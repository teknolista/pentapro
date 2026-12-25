# Archived changes

Completed or explicitly cancelled changes are moved here as `YYYY-MM-DD_<name>` using the developer's local archive date. Preserve existing destinations and completed/cancelled disposition separately. The accepted initial native process change is preserved in [2026-11-22_native-sdd-process](2026-11-22_native-sdd-process/change.md).

**Historical snapshot notice (2026-12-21; clarified 2026-12-24).** Archived change directories are frozen records of their snapshot. Wording inside them such as `Status`, `Current phase`, `Active location`, `publication pending`, `Next action`, unchecked task boxes or links to commands/scripts that were later removed or renamed describes the pre-publication or pre-closeout state at archival, not a current pending operation. Even when later closure verification/review passed, the archived contract preserves the earlier status/checkboxes and the reviewed pre-archive contract bytes; post-publication state lives in `docs/agents/runs/<run-id>/run.json`, events and Git history. Historical proof commands may no longer exist in the current tree. Do not reopen or rewrite frozen archives to follow later moves; use the archive index and run records to understand current status.

The `oracle-matrix.md` behavior matrix became a required change pillar from I4 onward. Archived changes that predate it preserve their original pillars; do not retro-add a matrix or treat its absence as a missing current deliverable.

The matrix is required when a change adds or modifies a compatibility behavior surface. A change that only closes readiness/evidence tooling, adds collection instructions, or reconciles records without a new compatibility surface records that reason in its `change.md` or the archive index instead of inventing a matrix. `2026-12-10_engine-release-readiness` is the documented I10 exception: its requirements cover measurement, advisory review, install smoke, independent evidence and version closure, not a new behavior surface. Reconciliations after I4 preserve the original increment's matrix; they do not create a second one.

The 2026-12-20 final harness review is archived at [2026-12-20_harness-final-review](2026-12-20_harness-final-review/change.md); it reconciles templates, version/review/host documentation, profile invariant tests and local collection/Pro5 refresh without a new OpenSpec compatibility surface.


The 2026-12-20 factory readiness follow-up is archived at [2026-12-20_factory-readiness-followup](2026-12-20_factory-readiness-followup/change.md); it fixes review-confirmed asset-capture safety, Pro5 help/host/output-error behavior, process/onboarding documentation, inventory/verify tests and a PTY test stability issue without adding an OpenSpec compatibility surface or release.

The 2026-12-21 factory determinism follow-up is archived at [2026-12-21_factory-determinism-followup](2026-12-21_factory-determinism-followup/change.md); it fixes audit-report containment/identity handling, the i15 ETXTBSY test race, root-help native command listing, qualified README policy/offline/export wording, inventory `.tsx`/`.bash` guard, installer test host determinism, plugin untracked/intent-to-add export refusal and Pro5 standard-route policy without adding an OpenSpec compatibility surface or release.

The 2026-12-21 factory hygiene follow-up is archived at [2026-12-21_factory-hygiene-followup](2026-12-21_factory-hygiene-followup/change.md); it consolidates executable-fixture sweep updates, lessons archive/reset and deferred-plan mapping, script-manifest and review-index relocations, and review-response validation without a production runtime, skill/plugin version or release change.

The 2026-12-21 factory lessons follow-up is archived at [2026-12-21_factory-lessons-followup](2026-12-21_factory-lessons-followup/change.md); it persists lessons LL-071–LL-076, removes the empty lessons placeholder, updates the README review pointer and records post-delivery review corrections without production runtime/version/release changes.

The 2026-12-21 factory review follow-up is archived at [2026-12-21_factory-review-followup](2026-12-21_factory-review-followup/change.md); it closes confirmed review findings for the transition-aware Pro5 archive-gate guard/receipt diagnostics, active skill/guide/template wiring, capability-probed host/untracked-whitespace harness checks, historical notices, README/AGENTS/version sync and lessons LL-077/LL-078 without adding a compatibility surface or release.

The 2026-12-22 factory sync release is archived at [2026-12-22_factory-sync-release](2026-12-22_factory-sync-release/change.md); it adds the read-only `pro5 run check-records` consistency gate with factory/guide wiring and aligns README/installer/release-distribution documentation for the published Pro5 `v1.1.0` Linux release without new dependencies, skills or OpenSpec compatibility surfaces. Publication, tag/release and receipt evidence are owned by the run record `docs/agents/runs/factory-sync-release/run.json`.

The 2026-12-23 delivery closeout classifier change is archived at [2026-12-23_delivery-closeout-classifier](2026-12-23_delivery-closeout-classifier/change.md); it fixes `pro5 delivery receipt` classification for direct orchestrator delivery without a finished primary `factory-shipper` invocation, adds regression coverage and synchronizes delivery-closeout guidance, docs, versions (Software Factory 1.9.1, bundle 3.10.1) and lesson LL-080 without adding a dependency, skill, OpenSpec compatibility surface or release/tag.

The 2026-12-23 factory metrics pilot change is archived at [2026-12-23_factory-metrics-pilot](2026-12-23_factory-metrics-pilot/change.md); it records bounded metrics-pilot guidance over existing Pro5 `metrics record|summarize`, shared/exclusive-resource delegation wording, authored scenarios/tests, lessons LL-081/LL-082 and versions Software Factory 1.9.2/bundle 3.10.2 without changing Pro5 runtime, CI, intake or release state.


The 2026-12-24 factory review consolidation is archived at [2026-12-24_factory-review-consolidation](2026-12-24_factory-review-consolidation/change.md); it evaluates attached read-only review responses, fixes provenance/audit/OpenCode-permission/CI/inventory/documentation findings, advances Pro5 source to `1.1.1` without a new tag/release, updates Software Factory `1.9.3`/Setup PentaPRO `2.14.0`/Git Ship `2.2.2`/PentaPRO Engine `1.6.2`/bundle `3.11.0`, and records lessons LL-083–LL-091 (21 entries/0 findings) with closure verification/review, publication/CI and local refresh evidence owned by the run record.

The 2026-12-24 comprehensive collection/factory/Pro5 review is archived at [2026-12-24_factory-comprehensive-review](2026-12-24_factory-comprehensive-review/change.md); it corrects documentation/configuration/evidence, portable setup/role templates, factory/CI/retrospective/lessons contracts, Pro5 source `1.1.2` metrics/audit/host-check behavior and deterministic release manifest/SBOM/SPDX/perf/tooling findings, synchronizes versions (Software Factory `1.9.4`, Setup PentaPRO `2.14.1`, Git Ship `2.2.3`, Agent Instructions `1.2.3`, PentaPRO Engine `1.6.3`, bundle `3.11.1`) and records lessons LL-092/LL-093 (23 entries/0 findings); closure-delta verification/fresh closure review, publication/CI and local refresh outcomes are owned by the run record.

The 2026-12-24 factory follow-up review is archived at [2026-12-24_factory-followup-review](2026-12-24_factory-followup-review/change.md); it dispositions attached read-only review responses and synchronizes maintained review/proof/process indexes, README contributor/security/parity/Windows/installation/readability guidance, complete 27-owner routing, script-inventory wording, archive snapshot notice, factory pre-primary metrics cutoff guidance, late lessons LL-094/LL-095 (25 entries/0 findings), `.gitignore` Pro5 local state and Software Factory `1.9.5`/bundle `3.11.2` metadata without Pro5 runtime/source, dependency, skill or release changes (Pro5 source `1.1.2`, published `v1.1.0` immutable); implementation/closure verification/review, publication/CI and local refresh outcomes are owned by `docs/agents/runs/factory-followup-review/run.json`.

**Post-archive provenance exception (2026-12-24).** A dated disclosure note (`docs/agents/runs/factory-metrics-pilot/inputs-disclosure.md`) records hash normalization of two source inputs and replaces the full third-party post under `2026-12-23_factory-metrics-pilot/inputs/` with an attributed summary and source link; frozen contract pillars and run records remain unchanged. This archive index lists every archived change directory as a complete directory-derived index (see the complete list below); links are validated by the collection validator.

The 2026-12-25 multi-change sprint loop change is archived at [2026-12-25_multi-change-sprint](2026-12-25_multi-change-sprint/change.md); it adds planned multi-change discovery/announcement, plan persistence in existing six-file/run records with one active change at a time, automatic continuation after closure while preserving explicit default/advance result acceptance and normal questions/blockers, unchanged single-change/narrow routes, synchronized guidance/templates/guides/evaluations/versions (Software Factory `1.10.0`, PentaPRO `4.4.0`, Setup PentaPRO `2.15.0`, template `4.4.0`, bundle `3.12.0`), LL-099 (29 entries/0 findings) and tests with negative controls without Pro5 runtime/source/tag/release changes; closure-delta verification/review, pre-primary metrics, publication/CI and receipt closeout outcomes are owned by `docs/agents/runs/multi-change-sprint/run.json`.

The 2026-12-25 factory review residuals change is archived at [2026-12-25_factory-review-residuals](2026-12-25_factory-review-residuals/change.md); it evaluates the attached multi-model review responses and fixes confirmed residuals under `FXR-R1`–`FXR-R4`: archive-based deterministic test guard cleanup and duplicate-call fix, conditional visible mirror diffs with local OpenCode exact-six-role model-only override checks, push-only Engine CI receipt `scope` lane with validate/gating/timeout/non-canceling concurrency, and confirmed docs/metadata/version synchronization (Software Factory `1.10.1`, `pentapro-engine` `1.6.4`, bundle `3.12.1`) without Pro5 runtime/source/dependency/skill-inventory/tag/release changes; closure-delta verification/review, pre-primary metrics, publication/CI, local refresh/Pro5 install and receipt closeout outcomes are owned by `docs/agents/runs/factory-review-residuals/run.json`.

## Complete archive index

All archived change directories present in this directory are indexed below; each link points to its preserved `change.md`.

- [2026-11-22_native-sdd-process](2026-11-22_native-sdd-process/change.md)
- [2026-11-26_engine-foundation](2026-11-26_engine-foundation/change.md)
- [2026-11-27_openspec-reading](2026-11-27_openspec-reading/change.md)
- [2026-12-02_factory-invocation-history](2026-12-02_factory-invocation-history/change.md)
- [2026-12-02_factory-quality-upgrade](2026-12-02_factory-quality-upgrade/change.md)
- [2026-12-02_harness-review-hardening](2026-12-02_harness-review-hardening/change.md)
- [2026-12-02_openspec-validation](2026-12-02_openspec-validation/change.md)
- [2026-12-02_receipt-closeout](2026-12-02_receipt-closeout/change.md)
- [2026-12-04_engine-stores-worksets](2026-12-04_engine-stores-worksets/change.md)
- [2026-12-05_engine-extended-parity](2026-12-05_engine-extended-parity/change.md)
- [2026-12-07_engine-baseline-reconciliation](2026-12-07_engine-baseline-reconciliation/change.md)
- [2026-12-07_engine-task-state](2026-12-07_engine-task-state/change.md)
- [2026-12-08_engine-approved-delivery](2026-12-08_engine-approved-delivery/change.md)
- [2026-12-09_engine-host-automation](2026-12-09_engine-host-automation/change.md)
- [2026-12-10_collection-engine-skill](2026-12-10_collection-engine-skill/change.md)
- [2026-12-10_engine-full-parity](2026-12-10_engine-full-parity/change.md)
- [2026-12-10_engine-i10-reconciliation](2026-12-10_engine-i10-reconciliation/change.md)
- [2026-12-10_engine-release-readiness](2026-12-10_engine-release-readiness/change.md)
- [2026-12-10_engine-runtime-hardening](2026-12-10_engine-runtime-hardening/change.md)
- [2026-12-11_engine-transaction-assurance](2026-12-11_engine-transaction-assurance/change.md)
- [2026-12-14_openspec-parity-refresh](2026-12-14_openspec-parity-refresh/change.md)
- [2026-12-15_openspec-presets-store](2026-12-15_openspec-presets-store/change.md)
- [2026-12-16_openspec-replacement](2026-12-16_openspec-replacement/change.md)
- [2026-12-17_openspec-global-skills](2026-12-17_openspec-global-skills/change.md)
- [2026-12-17_openspec-repo-presets](2026-12-17_openspec-repo-presets/change.md)
- [2026-12-18_openspec-config-editor](2026-12-18_openspec-config-editor/change.md)
- [2026-12-18_openspec-network-telemetry](2026-12-18_openspec-network-telemetry/change.md)
- [2026-12-18_pro5-cli-rename](2026-12-18_pro5-cli-rename/change.md)
- [2026-12-19_collection-harness-review](2026-12-19_collection-harness-review/change.md)
- [2026-12-19_factory-pro5-convergence](2026-12-19_factory-pro5-convergence/change.md)
- [2026-12-19_factory-review-reconciliation](2026-12-19_factory-review-reconciliation/change.md)
- [2026-12-19_harness-review-followup](2026-12-19_harness-review-followup/change.md)
- [2026-12-19_harness-review-second-pass](2026-12-19_harness-review-second-pass/change.md)
- [2026-12-19_pro5-linux-installer](2026-12-19_pro5-linux-installer/change.md)
- [2026-12-19_sprint-delivery](2026-12-19_sprint-delivery/change.md)
- [2026-12-19_sprint-followup](2026-12-19_sprint-followup/change.md)
- [2026-12-20_factory-readiness-followup](2026-12-20_factory-readiness-followup/change.md)
- [2026-12-20_harness-final-review](2026-12-20_harness-final-review/change.md)
- [2026-12-21_factory-determinism-followup](2026-12-21_factory-determinism-followup/change.md)
- [2026-12-21_factory-hygiene-followup](2026-12-21_factory-hygiene-followup/change.md)
- [2026-12-21_factory-lessons-followup](2026-12-21_factory-lessons-followup/change.md)
- [2026-12-21_factory-review-followup](2026-12-21_factory-review-followup/change.md)
- [2026-12-22_factory-sync-release](2026-12-22_factory-sync-release/change.md)
- [2026-12-23_delivery-closeout-classifier](2026-12-23_delivery-closeout-classifier/change.md)
- [2026-12-23_factory-metrics-pilot](2026-12-23_factory-metrics-pilot/change.md)
- [2026-12-24_factory-comprehensive-review](2026-12-24_factory-comprehensive-review/change.md)
- [2026-12-24_factory-final-audit](2026-12-24_factory-final-audit/change.md)
- [2026-12-24_factory-followup-review](2026-12-24_factory-followup-review/change.md)
- [2026-12-24_factory-review-consolidation](2026-12-24_factory-review-consolidation/change.md)
- [2026-12-25_factory-review-residuals](2026-12-25_factory-review-residuals/change.md)
- [2026-12-25_multi-change-sprint](2026-12-25_multi-change-sprint/change.md)
