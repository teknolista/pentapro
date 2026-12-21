# PRODUCT · Change: factory-review-followup

No product behavior changes. This is a maintenance follow-up for the PentaPRO collection and Pro5 factory tooling.

## Requirements and observable acceptance

| ID | Requirement | Observable acceptance / scenario |
| --- | --- | --- |
| FRF-R1 | Pro5 prevents newly produced vacuous/restamped change-scope gates while preserving valid closure across archival, and keeps specific receipt history errors. | **FRF-S1:** Saving a newly added or changed passed gate with `basis: change` while the active change scope is the empty-set digest (no active change, including after archival of this run) fails with `invalid_content` and an actionable message; saving pending gates succeeds; a passed `change` gate stamped while active that matches the previous record is preserved unchanged when this change is archived, and subsequent post-archive saves and `pro5 run check` succeed with it. `pro5 delivery receipt --base <short-sha> --validate` exits 2 and names the complete-SHA requirement instead of the generic unknown-history text; classify-only still returns `mode: full` for invalid history. |
| FRF-R2 | Active instructions wire Pro5 native/record commands, role identities and corrective re-review without duplicating ownership. | **FRF-S2:** Skill texts and references name `pro5 new/list/show/validate`, the `factory-retrospective` role, Planner main-session ownership, delta re-review after substantive code/test corrections, `events summary`, post-closeout `run check` drift, and active-change stamping; orchestrator-only `metrics record` ownership is explicit while the read-only retrospective uses `metrics summarize`/references and never writes. All 36 role templates include the Pro5 standard-route/fallback rule and tracked Copilot copies remain byte-identical. Both guides state the standard route and contain no wording calling Pro5 record commands optional. |
| FRF-R3 | Harness and documentation reflect the same contracts and historical boundaries. | **FRF-S3:** `verify.sh` fails on whitespace in an untracked non-ignored file, runs host-profile comparison when a built/installed Pro5 supports the command, and declares unavailable/incompatible Pro5 honestly; CI mirrors the full-lane commands and mutation tests fail when a guard is weakened. Archive/review indexes carry the snapshot notices and missing entry; README/AGENTS verification prose, runtime references, skill/template versions, plugin metadata and plugin-distribution history agree (bundle 3.9.0). |
| FRF-R4 | The follow-up closes through the native factory lifecycle. | **FRF-S4:** Spec, verify, review and accept gates are recorded with evidence; collection/Cargo/parity/host checks pass; the change is archived; `factory-shipper` publishes the reviewed primary commit and bounded receipt closeout confirms remote refs; ignored project collection and local Pro5 install are refreshed. |

## Compatibility and preserved behavior

- Existing v1 `run.json`, `events.jsonl`, receipts and archived change records remain valid and unmodified. The save guard rejects newly produced invalid change-gate states while preserving valid pre-archive passed gates through archival; historical frozen records are not rewritten.
- Pro5 commands remain local and noninteractive except their already documented exceptions. No new CLI family is added.
- Collection packages remain installable independently with the same 27 skills and MIT notices. No user-facing runtime requirement on Pro5 installation is introduced for ordinary specification/skill use.
- Fail-closed behavior is preserved: invalid revision history stays full-scope; malformed or incomplete records cannot pass validation; unavailable Pro5 is reported, not simulated.

## Non-goals

Release/tag, compatibility-surface changes, new skills, new dependencies, behavioral model trials proving efficiency, and historical-record rewriting are out of scope. Deferred `PDP-*` proposals remain proposals.
