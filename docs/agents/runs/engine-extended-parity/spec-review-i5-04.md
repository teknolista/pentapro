# Spec review — I5 `engine-extended-parity` (revision after spec-i5-03)

- Invocation: `spec-i5-04` (attempt 4)
- Run: `engine-extended-parity` (record version 5)
- Input snapshot: `b0f56cb02191eb0ea7e09dda8f1b4c8304b79b8cf7654c7c1544fcedf2a4daab`
- Observed HEAD: `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed content: the seven files in `pentapro/changes/engine-extended-parity/`. Their mtimes are 19:57:15–19:57:22; the `spec-i5-04` dispatch is 19:57:39, so the reviewed bytes are the dispatched snapshot.
- Pinned oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `@fission-ai/openspec` 2.2.0, clean `git status`.
- Mode: read-only for the repository. Only this report was written. No implementation, dependency, commit or archive action performed.
- Prompt logging: the orchestrator dispatch entry is at `AGENTS.log:3793-3794`; it contains this invocation's prompt text, so capture is verified. To honor the narrow write scope I did not append a second receiving-agent copy; if the host expects one entry per role process, that entry is pending on the orchestrator.

## Verdict

**changes required** — narrow corrections, no new architectural risk.

F1–F4 and F7 are substantively resolved in the normative matrix/product rows. F5 is resolved in substance but still loose on the `gone`/`unknown` split and on UPD-15's sort wording. F6 is resolved in product/matrix/proof but **the approval summary in `process.md:75` still calls executable skill instructions "documentation"**, the exact defect the prior review blocked. Two smaller contradictions remain: `proof.md:89` still lists a home-folder project as a negative case that `I5-UPD-02` now says is a normal project, and the adapted `update_project_required` path is not consistent with "update never reads machine-global skills". M3/M5/M9 are only partially swept.

## Prior findings: disposition

| Prior finding | Status | Note |
|---|---|---|
| F1 R27 still called `projects.json` preflighted/reportable | **Resolved** | `product.md:84` now separates the silent best-effort record (`not preflighted or reportable; failures swallowed`) from the preflighted/reportable config/completion/workspace writes. `production.md:55` and `project.md:109` agree. |
| F2 UPD-15 omitted record-before-later-failure | **Resolved** | `oracle-matrix.md:188` now says "before the project check", "may run before a later failure". Matches `update.ts:211`. |
| F3 proof negative did not assert silence | **Substantively resolved** | `proof.md:89` now requires unchanged stdout/stderr and unchanged exit with a silent continuation. Wording is awkward ("assert empty stdout/stderr change"); recommend "no change to stdout/stderr". |
| F4 UPD-17 omitted the global-setup confirmation | **Resolved** | `oracle-matrix.md:190` names the `Set up OpenSpec skills ... on this machine?` confirmation and suppresses both prompts. Source `update.ts:226,249`. |
| F5 `projects.json` cap/filter/bytes missing | **Mostly resolved** | `oracle-matrix.md:157,188,210` now pin the 1 MiB cap, absolute/control-character filter, `{projects:[...]}` only, two-space JSON + newline, canonical/dedupe/sort, write-only-when-absent, swallowed failures. Verified against `known-projects.ts:30-31,40-66,93-131` (including the atomic temp + `renameSync` write). Residual precision issues below. |
| F6 D-14 called executable instructions "documentation" | **Partially resolved** | `product.md:105`, `oracle-matrix.md:283`, `proof.md:149` and acceptance `product.md:132` now say the pinned skill text is installed but not executable until an alias. `process.md:75` still says the text "keeps the literal name as documentation". See R1. |
| F7 `home is never a project` | **Partially resolved** | `oracle-matrix.md:167` now correctly says home is excluded only when global skills exist, and a home folder with `openspec/` is a project under I5-D-03. Source `update.ts:217-219`. But `proof.md:89` still lists "home-folder project" as a negative case. See R2. |
| M1 global-config overwrite mode | **Resolved** | `production.md:25,31,52` states atomic replace 0600 and treats mode as the one recorded divergence. |
| M2 R29 spec ordering | **Resolved** | `product.md:86` scopes the comparator to names/plan paths and gives spec discovery code-point order plus stable count-descending display sort; VIEW-17/19 agree. |
| M3 glob cap names | **Partially resolved** | `project.md:95` now says 16 nesting levels / 1024 expanded patterns, matching `outputs.ts:13,18,47-51,141-145`. `proof.md:69` still says "brace/result caps", and the error strings are referenced but not quoted. See R5. |
| M4 HUMAN-05 debug line | **Resolved** | `oracle-matrix.md:252` says the line is omitted and normalized; I5-D-15 agrees. |
| M5 profile-migration keys/bytes | **Partially resolved** | `oracle-matrix.md:189` enumerates `featureFlags`, `profile`, `workflows` and delivery preservation, but not the observed order when delivery is kept (delivery stays third; `workflows` is appended after any extra keys). See R6. |
| M6 `config list --json` key order | **Resolved** | `oracle-matrix.md:133` pins `featureFlags`, `profile`, `delivery`, then explicit optional keys; matches `global-config.ts:168-185` and `commands/config.ts:344-388`. Reset bytes match `DEFAULT_CONFIG` + `withoutUnsetRetiredDelivery`. |
| M7 plan example for global config | **Resolved** | `oracle-matrix.md:187` pins tool `openspec`, `~/...` path, bytes compared; source `update.ts:391-400`, `update-plan.ts:441-455`. |
| M8 traceability/anchor defects | **Resolved except ordering** | UPD-08 anchor fixed, duplicate D-09 removed, INIT-20 evidence renamed, UPD-14 exists, tables contiguous, `XDG_STATE_HOME` removed. UPD-14 is still out of ID order (after UPD-17). See R8. |
| M9 stale status/approval bookkeeping | **Partially resolved** | `change.md:3` and `process.md:38` now reflect `spec-i5-03`; item 18 is in the decision list (`process.md:79`) and `change.md:11`. `proof.md:19` and `process.md:39` summaries still omit the I4-D-01/02 scope confirmation. See R7. |
| M10 INIT-22 failure wording | **Resolved** | `oracle-matrix.md:160` now matches `init.ts:256-258`: legacy cleanup/moves run first, then `migrateIfNeeded`, then project setup; a migration throw is reported and leaves earlier cleanup done. |

## Remaining findings

### R1 (F6 residual) The approval summary still calls executable skill text "documentation"

- `process.md:75` — "No `openspec` shim; pinned text keeps the literal name as documentation; users may alias; I9 may add a shim."
- Contradicts `product.md:105` and `oracle-matrix.md:283`, which say the pinned skill instructions **invoke** `openspec` and are **not executable through the engine** until an alias exists.
- The process decision list is part of the G-SPEC approval set; a developer approving it is still being told the text is inert documentation. Pinned source shows executable commands (`skills/openspec-propose/SKILL.md:4,28-30,82-87`; the same pattern in the other skills).
- Required: replace "keeps the literal name as documentation" with "installed byte-for-byte but not executable until a shim/alias; the footer literal is text", matching `product.md:105`.

### R2 (F7 residual) `proof.md:89` still treats a home-folder project as a negative case

- `proof.md:89` — "Init/update target outside project, path is a file, **home-folder project**, `--tools none`, retired/unknown tool, ...".
- `oracle-matrix.md:167` now says a home folder containing `openspec/` **is** a project when machine-global skills are ignored (the I5 case). Source `update.ts:215-219` confirms `hasProject` only excludes home when `hasGlobalSkills`.
- Flow: security case: a home folder with `openspec/` is a normal project; the refusal case is a resolved **global scope**/global-skill path (I5-D-03), not "home folder". Required: remove "home-folder project" or restate it as "home folder with global-skill install → refused `unsupported_global_scope`/global scope".

### R3 (new consistency gap) The adapted no-project path vs "never reads machine-global skills"

- `oracle-matrix.md:190` — "update never reads/refreshes `~/.agents/skills` ...; a global-only machine fails with adapted `update_project_required`".
- `project.md:108` repeats the adapted `update_project_required`.
- Pinned `update.ts:203-207` reads global skills to compute `hasGlobalSkills`, and only that flag distinguishes a "global-only machine" from any other directory without `openspec/`. An engine that never reads global skills cannot classify the machine; it will fail the same way for every missing project, and `I5-UPD-02` (`oracle-matrix.md:167`) pins that failure as `No OpenSpec directory found. Run 'openspec init' first.`
- Required: state the engine's rule without inventing detection: missing project → the pinned message/exit (and say whether the diagnostic code is `update_project_required` for all such runs); the divergence is that a machine with global skills also fails instead of refreshing them. If a distinct message/code is wanted only for global-skill machines, the spec must allow reading (or stat-ing) that directory, which contradicts D-03 as written.

### R4 (F5 residual) `gone`/`unknown` and sort wording are still not exact

- `oracle-matrix.md:210` — "drop gone entries, keep unknown/gone-on-read semantics" is internally ambiguous; `:157` says only "drop gone entries"; `:188` says "deduped/sorted" without "code-unit".
- Pinned `known-projects.ts:82-90`: read returns only entries whose `openspec/` is a directory (`project`); `gone` and `unknown` are both dropped. `:120-131`: write keeps `unknown` entries (drops only `gone`), prepends/appends the new canonical path, and sorts with JS default (code-unit) `sort()`.
- Required: pin the two operations separately in ENV-04 (and reference it from INIT-19/UPD-15): read = only existing `project` states; write = drop `gone`, keep `unknown`, canonicalize, dedupe, code-unit sort. Add "code-unit" to UPD-15.

### R5 (M3 residual) `proof.md:69` still misnames the caps and the error strings are unquoted

- `proof.md:69` — "the 16/1024 brace/result caps"; the second cap bounds **expanded patterns**, not results.
- `project.md:95` says "their pinned error text" but does not quote it. Pinned: `Artifact output pattern nests braces more than 16 levels deep: <prefix>` and `Artifact output pattern expands to more than 1024 patterns: <prefix>` (`outputs.ts:47-51,141-145`).
- Required: say "16-nesting-level/1024-expanded-pattern caps" in `proof.md:69` and quote the two messages in `project.md:95` (or add a view-workflow-warning row) so fixtures can assert them.

### R6 (M5 residual) Migration byte order with `delivery` kept is not pinned

- `oracle-matrix.md:189` lists `featureFlags`, `profile`, `workflows`, "with `delivery` preserved".
- Source: `getGlobalConfig()` yields `featureFlags`, `profile`, `delivery`, then parsed extras (`global-config.ts:168-185`); `applyProfileMigration` assigns `profile` then `workflows`, and deletes `delivery` only when the raw file lacked it (`migration.ts:677-691`), so a kept `delivery` stays third and `workflows` lands after any extra keys. The listed order (`…profile, workflows`) is only the no-delivery case.
- Required: pin `featureFlags, profile, delivery (if the file had it), <existing extras>, workflows` and say the no-delivery default is `{featureFlags, profile, workflows}`.

### R7 (M9 residual) Approval-set summaries disagree

- `change.md:11` includes "the confirmation that I4-D-01/02 remain in I5 scope" and `process.md:79` has item 18 "Scope confirmation".
- `proof.md:19` G-SPEC evidence and `process.md:39` I5-P4 omit it. Required: add item 18 to both summaries or state it is a scope statement outside the approval set.

### R8 (low) Minor ordering/bookkeeping

- `oracle-matrix.md:191` places `I5-UPD-14` after UPD-15/16/17. Renumber or move it next to UPD-13.
- `oracle-matrix.md:168` (UPD-03) says the global-skills branch is "refused/adapted" but does not point at UPD-17 as the prior review requested; add the cross-reference.
- `proof.md:89` wording "assert empty stdout/stderr change" should read "assert no change to stdout/stderr and the same exit code".
- `change.md:12` still says the next step is to dispatch `spec-i5-04`; it is now dispatched. Bookkeeping only.

## What was verified as sound in this revision

- **F1/R27**: the silent best-effort `projects.json` is now consistently separated from preflighted/reportable writes (`product.md:84`, `production.md:55`, `project.md:109`); UPD-15 and INIT-19 agree.
- **F2**: `rememberProject` runs before `hasProject` and before later failure; source `update.ts:211` vs `:215-252`.
- **F4**: both update prompts are named and suppressed; pinned confirmation text matches `update.ts:249`.
- **F5 core**: verified `known-projects.ts` end to end — 1 MiB size check on one handle, absolute + C0/C1 control-character filter, only `project` entries on read, `gone` dropped / `unknown` kept on write, canonical `realpathSync.native`, JS code-unit sort, exact `JSON.stringify(..., null, 2) + "\n"`, temp file + `renameSync`, every error swallowed, write only when the project is not already listed.
- **F6 substance**: `product.md:105`, `oracle-matrix.md:283`, `proof.md:149`, acceptance `product.md:132` now describe installed-but-not-executable text; only the process summary regressed (R1).
- **F7 substance**: `oracle-matrix.md:167` matches `update.ts:215-219`; only the proof negative remains (R2).
- **M1/M2/M4/M6/M7/M8/M10**: source spot checks matched the revised rows (config list/reset order, spec discovery sort, debug omission, plan global-config entry, `init.ts:256-258` ordering).
- **Table integrity**: no blank lines inside the matrix tables; the duplicate D-09 is gone; `XDG_STATE_HOME` is gone; INIT-20's evidence label is unique.
- **No wrong path remains**: no `openspec/projects.json` or `<globalDataDir>/openspec/...` occurrence.

## Remaining gaps and risk

- R1–R3 are the only ones that could change implemented behavior or what the developer approves; R4–R8 are precision/bookkeeping.
- Oracles for config/migration bytes were verified by source reading, not by executing the extend-mode migration write; a fixture-time byte capture is still required (G-IMPL).
- Windows/macOS and real TTY rendering were not exercised; PTY/open behavior remains G-VERIFY evidence.
- Feasibility unchanged: the only new runtime dependency remains `globset` 0.4.x; `projects.json` and profile migration are bounded, testable side effects.

## PDSA summary

- **Plan**: re-review the seven-file contract against the seven blockers and ten mediums from `spec-i5-03`; verify every claimed fix against the pinned 2.2.0 source and internal consistency; assess remaining gaps and feasibility.
- **Do**: read all seven files and the three prior reviews; sampled pinned source (`known-projects.ts`, `update.ts`, `init.ts`, `migration.ts`, `global-config.ts`, `commands/config.ts`, `outputs.ts`, `spec-discovery.ts`, `update-plan.ts`); checked table/label integrity and path occurrences. No probes needed beyond source for this round; no project edits.
- **Study**: substantive fixes landed in the normative rows. The failure mode is now partial sweeps: a fixed premise was not propagated to the process approval summary (`process.md:75`), the proof negative list (`proof.md:89`), or the no-project diagnostic story (`update_project_required`), and unit/wording fixes stopped one file short (`proof.md:69`, UPD-15 sort, UPD-16 order).
- **Act**: report `changes required` with R1–R8; no implementation, dependency, commit or archive action. Correction attempts: not applicable (read-only).

## Lesson candidate (for the orchestrator)

- **Context**: repeated spec re-reviews of a source-derived parity contract where each round fixes a list of findings.
- **Observation**: this round fixed the normative matrix/product rows but left the same premise in the process approval summary ("documentation"), in the proof negative list ("home-folder project"), and in the adapted-error story (a code that requires reading state the same decision forbids reading); unit fixes also stopped one file short ("result caps").
- **Evidence/cause confidence**: high — exact file:line anchors and pinned source (`update.ts:211,217-219,249`; `known-projects.ts:82-131`; `outputs.ts:13,18`; `migration.ts:677-691`).
- **Correction/result**: the review lists the three propagation gaps and the two precision gaps before G-SPEC.
- **Prevention**: after each fix, grep every occurrence of the changed premise across all seven files (including summaries/proof negatives), and re-derive whether the engine can observe the state a divergence depends on; when pinning units or byte shapes, copy the source constant/error string rather than paraphrasing.
- **Limits**: Linux-only source review under Node 26; no migration/config byte capture executed this round; usage/cost metadata for this invocation is unavailable.

## Return

- Invocation ID: `spec-i5-04`
- Verdict: **changes required**
- Findings: R1–R8 (R1–R3 behavioral/approval; R4–R8 precision/bookkeeping)
- Snapshot: input `b0f56cb02191eb0ea7e09dda8f1b4c8304b79b8cf7654c7c1544fcedf2a4daab`; observed HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed: seven files in `pentapro/changes/engine-extended-parity/`
- Written: this report only
