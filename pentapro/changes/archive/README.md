# Archived changes

Completed or explicitly cancelled changes are moved here as `YYYY-MM-DD_<name>` using the developer's local archive date. Preserve existing destinations and completed/cancelled disposition separately. The accepted initial native process change is preserved in [2026-11-22_native-sdd-process](2026-11-22_native-sdd-process/change.md).

**Historical snapshot notice (2026-12-21).** Archived change directories are frozen records of their snapshot. Wording inside them such as `Active location`, `publication pending`, `Next action`, unchecked task boxes or links to commands/scripts that were later removed or renamed describes the pre-publication or pre-closeout state at archival, not a current pending operation. Post-publication state lives in `docs/agents/runs/<run-id>/run.json`, events and Git history; historical proof commands may no longer exist in the current tree. Do not reopen or rewrite frozen archives to follow later moves; use the archive index and run records to understand current status.

The `oracle-matrix.md` behavior matrix became a required change pillar from I4 onward. Archived changes that predate it preserve their original pillars; do not retro-add a matrix or treat its absence as a missing current deliverable.

The matrix is required when a change adds or modifies a compatibility behavior surface. A change that only closes readiness/evidence tooling, adds collection instructions, or reconciles records without a new compatibility surface records that reason in its `change.md` or the archive index instead of inventing a matrix. `2026-12-10_engine-release-readiness` is the documented I10 exception: its requirements cover measurement, advisory review, install smoke, independent evidence and version closure, not a new behavior surface. Reconciliations after I4 preserve the original increment's matrix; they do not create a second one.

The 2026-12-20 final harness review is archived at [2026-12-20_harness-final-review](2026-12-20_harness-final-review/change.md); it reconciles templates, version/review/host documentation, profile invariant tests and local collection/Pro5 refresh without a new OpenSpec compatibility surface.


The 2026-12-20 factory readiness follow-up is archived at [2026-12-20_factory-readiness-followup](2026-12-20_factory-readiness-followup/change.md); it fixes review-confirmed asset-capture safety, Pro5 help/host/output-error behavior, process/onboarding documentation, inventory/verify tests and a PTY test stability issue without adding an OpenSpec compatibility surface or release.

The 2026-12-21 factory determinism follow-up is archived at [2026-12-21_factory-determinism-followup](2026-12-21_factory-determinism-followup/change.md); it fixes audit-report containment/identity handling, the i15 ETXTBSY test race, root-help native command listing, qualified README policy/offline/export wording, inventory `.tsx`/`.bash` guard, installer test host determinism, plugin untracked/intent-to-add export refusal and Pro5 standard-route policy without adding an OpenSpec compatibility surface or release.

The 2026-12-21 factory hygiene follow-up is archived at [2026-12-21_factory-hygiene-followup](2026-12-21_factory-hygiene-followup/change.md); it consolidates executable-fixture sweep updates, lessons archive/reset and deferred-plan mapping, script-manifest and review-index relocations, and review-response validation without a production runtime, skill/plugin version or release change.

The 2026-12-21 factory lessons follow-up is archived at [2026-12-21_factory-lessons-followup](2026-12-21_factory-lessons-followup/change.md); it persists lessons LL-071–LL-076, removes the empty lessons placeholder, updates the README review pointer and records post-delivery review corrections without production runtime/version/release changes.

The 2026-12-21 factory review follow-up is archived at [2026-12-21_factory-review-followup](2026-12-21_factory-review-followup/change.md); it closes confirmed review findings for the transition-aware Pro5 archive-gate guard/receipt diagnostics, active skill/guide/template wiring, capability-probed host/untracked-whitespace harness checks, historical notices, README/AGENTS/version sync and lessons LL-077/LL-078 without adding a compatibility surface or release.
