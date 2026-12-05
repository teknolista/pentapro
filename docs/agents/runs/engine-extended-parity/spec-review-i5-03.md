# Spec review — I5 `engine-extended-parity` (revision after spec-i5-02)

- Invocation: `spec-i5-03` (attempt 3)
- Run: `engine-extended-parity` (record version 3)
- Input snapshot: `3258a3d3c1399ffd8d74a472b321eb0feda30486aea78bd61bb1e47f6565e7d3`
- Observed HEAD: `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed content: the seven files in `pentapro/changes/engine-extended-parity/`. Their mtimes are 19:47:09–19:48:22; the `spec-i5-03` dispatch is 19:48:32, so the reviewed bytes are the dispatched snapshot.
- Pinned oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `package.json` 2.2.0, clean `git status`, Node `v26.14.0`.
- Mode: read-only for the repository. Only this report and one prompt-log entry were written. No implementation, dependency, commit or archive action performed.
- Prompt logging: the orchestrator dispatch is at `AGENTS.log:3762`; a receiving-agent entry was appended once at `AGENTS.log:3778`.

## Verdict

**changes required**

The revision fixes the substance of B1, B2 and B3 and most of B4–B7, and the path/format corrections are now correct. It still leaves **normative contradictions and one source-parity error** in the rows that implementers and differential fixtures will follow: `I5-R27` still calls the silent `projects.json` write “preflighted … reportable”; `I5-UPD-15` still omits the record-before-later-failure ordering; the proof negative case still does not assert silence; `I5-UPD-17` does not cover the separate global-setup confirmation; the `projects.json` filter rules still miss the 1 MiB cap, control-character filter and exact bytes; `I5-D-14` still labels executable skill instructions as “documentation”; and `I5-UPD-02` still says home is never a project, which the pinned source and a probe contradict. These are spec defects, not wording polish.

## Prior findings: disposition

| Prior finding | Status | Note |
|---|---|---|
| B1 `<globalDataDir>/openspec/projects.json` wrong path | **Resolved** | Every occurrence is now `<globalDataDir>/projects.json` (`product.md:71,84`; `project.md:109`; `production.md:26,38,55`; `oracle-matrix.md:159,190,212`). No `<globalDataDir>/openspec/...` or `openspec/projects.json` remains. Accepted I4 `src/compat/env.rs:86-87` defines `global_data_dir` as `<data dir>/openspec`, so this resolves to `$XDG_DATA_HOME/openspec/projects.json`. |
| B2 fresh init wrote global config | **Resolved** | Fresh `init --tools agents --scope project` wrote only `~/.local/share/openspec/projects.json`; a second (extend-mode) init wrote `~/.config/openspec/config.json` (`{featureFlags,profile,workflows}`). Source `init.ts:258` calls `migrateIfNeeded` only when `extendMode`. `I5-INIT-22` (`oracle-matrix.md:162`), `I5-R20` (`product.md:71`), `I5-R27` (`:84`), `production.md:38,55` and acceptance 5 (`product.md:130`) now agree. Residual: “failure does not roll back project setup” is ambiguous because `migrateIfNeeded` can throw before setup. |
| B3 `I5-R9` called completion scripts pinned assets | **Resolved** | `product.md:54` now separates pinned skill text from engine-native completion scripts and forbids embedding the engine version in either. `project.md:60` and `I5-D-11` agree. |
| B4 no `openspec` binary / pinned artifacts invoke it | **Partially** | `I5-D-14` (`product.md:105`; `oracle-matrix.md:285`) records no shim and I9 may add one, but it calls executable skill instructions “documentation” and does not say they are not executable until I9/alias, nor scope acceptance 5/7. See F6. |
| B5 `I5-INIT-19` misstated `projects.json` failure/order | **Partially** | `I5-INIT-19` (`oracle-matrix.md:159`) is now correct (silent best-effort, may run before later failure, no exit impact). But `I5-R27` (`product.md:84`) still says “preflighted, bounded and reportable”; `I5-UPD-15` (`:190`) omits the before-later-failure ordering; `proof.md:89` still does not assert silence. See F1–F3. |
| B6 update global-skill branches/scope prompts unspecified | **Partially** | `I5-UPD-17` (`oracle-matrix.md:192`) now ignores global skills, suppresses the project/global scope prompt, requires a project and returns `update_project_required`. It does not name the separate “Set up OpenSpec skills … on this machine?” confirmation at `update.ts:248-252`, nor its adapted behavior/fixture. See F4. |
| B7 `projects.json` “preserves unrelated entries” wrong | **Partially** | `I5-ENV-04` (`oracle-matrix.md:212`) and `I5-INIT-19`/`I5-UPD-15` now say `{projects:[...]}` only, other keys dropped, absolute canonical, deduped, code-unit sorted, write only when absent. A probe confirmed that. Still missing: 1 MiB read cap, absolute + no-control-character filter, and exact two-space indent + trailing newline. See F5. |

## Blocking findings

### F1 (B5) `I5-R27` still contradicts the silent best-effort `projects.json` write

Spec: `product.md:84` — “Each is preflighted, bounded and reportable”. That “Each” covers the `<globalDataDir>/projects.json` record.

Pinned evidence: `known-projects.ts:93-131` catches every error, writes nothing on failure, and never reports or changes the command exit. It also does not preflight the global write; it attempts it and swallows failures. This directly contradicts `I5-INIT-19` (`oracle-matrix.md:159`) and `I5-UPD-15` (`:190`), both of which say “silent best-effort” and “failure is swallowed and does not change the command exit”.

Required: scope R27’s “preflighted, bounded and reportable” to the explicit `config`/completion/workspace writes, and state `projects.json` as a silent best-effort record with no preflight, failure report or exit effect. The matrix already says this; the product requirement must agree.

### F2 (B5) `I5-UPD-15` omits the record-before-later-failure ordering

Spec: `oracle-matrix.md:190` — “`update` calls `rememberProject` … (only when the project is absent) … Failure does not change the command exit.”

Pinned evidence: `update.ts:211` calls `rememberProject` **before** the `hasProject` check (`:215-219`) and before `updateProject` can fail. A project with `openspec/` is therefore recorded even when the later update fails. `I5-INIT-19` (`:159`) correctly says “during setup, possibly before later failure”; `I5-UPD-15` does not. The revision summary claims both were updated, but only INIT-19 was.

Required: add “possibly before later failure” (or equivalent) to UPD-15, and keep “does not change the command exit”.

### F3 (B5) The `projects.json` proof negative case still does not assert silence

Spec: `proof.md:89` — “Init/update … `projects.json` failure.”

Pinned behavior is silent: no stdout, no stderr, no exit change. The prior B5 required the negative case to assert silence, not a report. The current line only lists the scenario.

Required: specify the assertion: `projects.json` write/read failure leaves stdout/stderr unchanged and the command exit unchanged, with no `Error:`/`status` entry for this side effect.

### F4 (B6) `I5-UPD-17` does not cover the separate global-setup confirmation

Spec: `oracle-matrix.md:192` (UPD-17) — “never shows the project/global scope prompt”.

Pinned evidence: `update.ts:223-252` contains **two** interactive decisions: the scope `select` “Where should OpenSpec keep this project’s skills?” and, when there are no project skills and no global skills, the `confirm` “Set up OpenSpec skills for your coding tools on this machine?” (`:248-252`), which can call `InitCommand({scope:'global'})`. UPD-17 names the first but not the second. Under `I5-D-03` both must be suppressed or adapted, otherwise an interactive engine update can still offer a global install path that the engine then refuses.

Required: state that both update prompts are suppressed/adapted under I5-D-03 (no scope prompt and no global-setup confirmation), add the pinned/adapted behavior and an `i5-upd-*` or `i5-tty-*` evidence row. Also update UPD-03 (`:170`) to reference UPD-17 rather than leaving “unreachable” as the only explanation.

### F5 (B7) `projects.json` filter/format is still incomplete

Spec: `oracle-matrix.md:212` (ENV-04), `:159` (INIT-19), `:190` (UPD-15).

Pinned evidence (`known-projects.ts:30-31,64-66,93-131`):
- reads at most 1 MiB; a larger file is treated as empty;
- keeps only absolute strings without control characters (`\u0000-\u001f`, `\u007f-\u009f`);
- filters recorded projects whose `openspec/` is gone;
- canonicalizes the new project with `realpathSync.native`;
- writes exactly `JSON.stringify({projects:[...]}, null, 2) + "\n"` (two-space indent, trailing newline);
- `UPD-15` says “deduped/sorted” but not code-unit sorting.

A probe with `{"projects":[relative, gone, existing, duplicate, control-char], "other":42}` left only the existing and new absolute projects, with `other` dropped and the two-space/trailing-newline shape. The contract pins the broad shape but not the cap, control-character rule or exact bytes.

Required: add the 1 MiB cap, “absolute and control-character-free”, the gone/unknown handling, exact bytes, and “code-unit sorted” to all three rows (or point them at one ENV-04 definition).

### F6 (B4) `I5-D-14` calls executable skill instructions “documentation”

Spec: `product.md:105`; `oracle-matrix.md:285` — “Pinned skill text and the view footer keep the literal `openspec` as documentation; users may alias it.”

Pinned evidence: the installed asset is not inert documentation. `skills/openspec-propose/SKILL.md:4` grants `allowed-tools: Bash(openspec:*)`; `:28-30` instructs `openspec store list --json`; `:82-87` instructs `openspec new change`, `openspec status`, etc. `skills/openspec/SKILL.md` and the other workflow skills do the same. Under the engine there is no `openspec` executable; the facade is `pentapro compat openspec ...`. Several of those commands are owned/refused by I5-D-08/I6–I9.

The revision records no shim and permits an alias, but it still characterizes the skills as documentation and does not state that they are not executable until I9/alias, nor scope acceptance 5/7 accordingly. A developer could approve D-14 and acceptance could still certify an integration whose installed skills cannot run.

Required: say explicitly that the installed skill text is byte-installed for parity but its literal `openspec` commands are not executable under the engine until a shim or user alias exists; reflect that in the acceptance/limitations text. Alternatively, make the skill text engine-native (a larger divergence). Do not call executable instructions “documentation”.

### F7 (new source-parity error) `I5-UPD-02` says “home is never a project”

Spec: `oracle-matrix.md:169` — “Without global skills, project `openspec/` is required …; home is never a project.”

Pinned evidence: `update.ts:215-219` defines `hasProject` as “directory exists **and** not (`hasGlobalSkills && isHomeFolder`)”. When there are no global skills, a home folder containing `openspec/` **is** treated as a project. Probe: with an isolated HOME containing `openspec/specs`, `openspec/changes` and no global skills, `update` exited 0 with “No configured tools found.” and recorded the HOME path in `projects.json`. The engine ignores global skills under I5-D-03, so this is the engine-relevant path.

Required: change the row to “home is excluded as a project only when machine-global skills are present”; under I5-D-03, a home folder with `openspec/` follows the project path. If the engine intends to refuse home as a project, record that as an explicit divergence (and update proof.md:89’s “home-folder project” negative case) rather than presenting it as pinned.

## Medium findings

### M1. Global-config overwrite mode still contradicts D-13

`production.md:25` says “existing mode preserved where practical”; `I5-D-13` (`product.md:104`) and `I5-CFG-09` (`oracle-matrix.md:133`) say atomic same-directory temp + rename created 0600. A temp+rename replaces the existing inode’s mode, so “existing mode preserved” is false unless the engine chmods the temp to the old mode, which D-13 does not say. The prior M5 asked for this to be resolved. State the overwrite behavior explicitly (e.g. always 0600 on write, mode normalized in differential) or drop the “preserved where practical” clause.

### M2. `I5-R29` still overstates the ordering comparator for specs

`product.md:86` says “names and plan paths use the engine comparator (case-insensitive primary, codepoint tie-break)”. `oracle-matrix.md:51` (VIEW-17) and `:53` (VIEW-19) say spec discovery order is code-point and spec display ties follow discovery id order, not the case-insensitive comparator. Scope R29 to change names/plan paths, or state explicitly that spec discovery/tie order is code-point. The prior M2 asked for this and it remains.

### M3. Glob cap names are wrong

`project.md:95` says “16-pattern/1024-result caps”. `src/core/artifact-graph/outputs.ts:11-18` defines `MAX_BRACE_NESTING = 16` (nesting levels) and `MAX_BRACE_EXPANSIONS = 1024` (expanded patterns), with specific error text (“nests braces more than 16 levels deep”, “expands to more than 1024 patterns”). “16-pattern” is a different rule and would mislead the dependency configuration. Pin the units and the error text in `project.md:95,102` and `proof.md:69`.

### M4. `I5-HUMAN-05` still says the first-install debug line is captured

`oracle-matrix.md:254` says “the Linux first-install debug line are captured”; `I5-D-15` (`product.md:106`; `oracle-matrix.md:286`) says the line is omitted and normalized. Clarify that the oracle line is captured for normalization and omitted from engine output, or change HUMAN-05 to “the oracle’s first-install debug line is captured as a normalization subject”. The prior M4 asked for the choice to be stated in the proof normalization list; it is now there (`proof.md:32`), but HUMAN-05 still reads as if the engine emits it.

### M5. Profile-migration keys/bytes are still not enumerated

`oracle-matrix.md:191` (UPD-16) says “pinned global-config keys/bytes” but does not list them. Probe/source: the extend-mode init wrote `{featureFlags:{}, profile:"core", workflows:[propose,explore,apply,update,sync,archive]}`; `migration.ts:677-701` preserves an existing `delivery` and drops it only when absent. Pin the key set/order (and the `delivery` preservation rule) in UPD-16/INIT-22 so the fixture can assert bytes. The prior under-specification remains.

### M6. `config list --json` key order is still deferred

`oracle-matrix.md:134` (CFG-10) says the key order “is captured from the oracle”, while CFG-09 (`:133`) requires content/key order to match. The order is deterministic (observed: `featureFlags`, `profile`, `delivery`, then extra keys in merge order). The prior M5 asked to pin it; it remains a capture-time decision. This is testable only after capture, so it is medium rather than blocking.

### M7. No plan example for a global-config entry

`I5-PLAN-02/03` (`oracle-matrix.md:182-183`) allow home paths, and `update.ts:391-400` plans a global-config `writeFile` when migration applies, but no plan row/family example covers a global config entry in `changes`. Add one so “dry run writes nothing” is not confused with “the plan has no home path”. Prior under-specification remains.

### M8. Traceability/anchor defects remain

- `I5-UPD-08` (`oracle-matrix.md:175`) anchors `update.ts:259-340` (global skill refresh) for profile migration; the migration call is at `update.ts:382` and `migration.ts:693-701`. Add the correct anchor.
- `I5-PLAN-02` (`:182`) still says “(I5-D-09/I5-D-09)”.
- `I5-INIT-20` (`:160`) reuses the evidence label `i5-init-output`, already used by INIT-18 (`:157`).
- There is no `I5-UPD-14` between UPD-13 and UPD-15; renumber or note the gap.
- Rows appended after blank lines at `:115` (INST-01), `:158` (INIT-19), `:189` (UPD-15) and `:211` (ENV-04) break the GFM table header. Keep each table contiguous.
- `I5-ENV-01` (`:208`) lists `XDG_STATE_HOME`; the only upstream use is the global-skills lock (`skill-installer.ts:69-75`), which I5 refuses. Mark it unused or remove it.

### M9. Status/approval bookkeeping is stale or incomplete

- `change.md:3` still says “revised after `spec-i5-01` … Re-review pending”; `change.md:12` still says “dispatch `spec-i5-02`”; `process.md:38` still says “`spec-i5-02` pending”. This is attempt 3 and should reflect `spec-i5-02` changes required / `spec-i5-03` reviewed.
- `process.md:79` item 18 “Scope confirmation” is not in the G-SPEC approval list mirrored at `change.md:11`, `process.md:39` and `proof.md:19`. Either add it or state it is a scope statement, not an approval item. The prior M3 asked for one list.

### M10. `I5-INIT-22` failure wording is ambiguous

`oracle-matrix.md:162` says “failure does not roll back project setup”. `migrateIfNeeded` at `init.ts:258` runs before structure/skills creation and can throw; the command would fail, though completed earlier work is not rolled back. If the intent is “migration failure fails the command without rollback”, say that; if it is swallowed, the source does not swallow it (`migration.ts:693-701` calls `saveGlobalConfig` directly).

## What was verified as sound in this revision

- **B1 path**: no wrong path remains; accepted I4 `global_data_dir` confirms `<globalDataDir>/projects.json` is `$XDG_DATA_HOME/openspec/projects.json`.
- **B2 fresh/extend init**: isolated-HOME probes confirmed fresh init writes only `projects.json`, while a second extend-mode init writes the global config with `featureFlags/profile/workflows`; source `init.ts:258`.
- **B3 R9 split**: skill text and completion scripts are now distinguished; completion scripts are engine-native and version-free.
- **B7 core format**: probe confirmed `{projects:[...]}` only, other keys dropped, relative/gone/control entries dropped, dedupe and code-unit sort; source `known-projects.ts:93-131`.
- **View/completion/version/config/init/update source sampling**: the view dashboard/static rules, completion shell set/targets/markers, version JSON/human shape, config CRUD/reset/profile, init structure/scope/output, update no-project/plan/drift rows match the pinned source at the cited anchors, apart from the findings above.
- **D-09 normalization**: product/oracle/proof now consistently normalize plan JSON array order only and do not normalize view text/order; VIEW-01 uses exit 1 (not adapter exit 2).
- **COMP-30 / marker ownership**: completion and legacy cleanup now state per-file ownership and never remove a block from an unrelated file; test both coexistence with an upstream `# OPENSPEC:START` block.
- **Feasibility**: the engine-native completion registry/generator, static hashed asset capture, atomic 0600 config, bounded `projects.json` and plan recorder are implementable as scoped. The only proposed new runtime dependency is `globset` 0.4.x. The remaining risks are the global side-effect wording (F1/F2/F5), the global-setup prompt adaptation (F4), the executable skill text (F6), the home-project parity error (F7), and `globset` cap/dotfile post-filtering (M3).

## Remaining under-specification and testability gaps

- Profile-migration key set/order and the `delivery` preservation rule (M5).
- `config list --json` key order (M6).
- A plan example containing a global-config entry (M7).
- Exact `projects.json` bytes/cap/control-character filter (F5).
- `projects.json` failure assertion (F3) and the home-project case (F7).
- Completion/legacy marker coexistence with an upstream block (COMP-30/production.md:75).
- Per-command-set exit routing (I1–I4 exit 2 vs I5 exit 1) is implied but not stated as deliberate; add a sentence if the harness needs it.
- `I5-D-14`’s user-visible consequence (skills/hints not runnable until I9/alias) and acceptance scope (F6).

## PDSA summary

- **Plan**: re-review the revised seven-file contract against the `spec-i5-02` blockers, the accepted I4 baseline, the pinned 2.2.0 source and targeted probes; verify internal consistency, decision/approval sets, feasibility and testability.
- **Do**: read all seven files and the prior two reviews; sampled pinned source (`known-projects.ts`, `init.ts`, `update.ts`, `migration.ts`, `global-config.ts`, `outputs.ts`, `view.ts`, `spec-discovery.ts`, completion installers, `version-check.ts`); ran isolated-HOME probes for fresh/extend init, update no-project and home-with-`openspec/`, and `projects.json` merge/filter behavior. No project edits.
- **Study**: B1/B2/B3 are genuinely resolved. B4–B7 are only partially resolved: cross-cutting fixes landed in the matrix but not in the related requirement/summary/proof rows, and one row (`home is never a project`) was not re-probed after the global-skills policy changed. The `projects.json` path/format is now correct, but the cap/control-character/exact-byte rules are still missing.
- **Act**: report `changes required` with F1–F7 and M1–M10; no implementation, dependency, commit or archive action performed. Correction attempts: not applicable (read-only).

## Lesson candidate (for the orchestrator)

- **Context**: revising a source-derived parity contract after repeated “changes required” spec reviews.
- **Observation**: fixes were applied to the matrix rows but not swept into the related requirement, proof-negative and summary rows (`I5-R27`, `I5-UPD-15`, `proof.md:89`); an executable asset was relabeled “documentation” instead of “installed but not executable”; a policy change (ignore global skills) left a sibling row (`home is never a project`) contradicted by source and probe; and glob cap units drifted from “nesting levels/expanded patterns” to “patterns/results”.
- **Evidence/cause confidence**: high — exact source anchors and isolated-HOME probes; no speculation.
- **Correction/result**: the re-review names the specific contradictions and the required wording/format/probe corrections before G-SPEC.
- **Prevention**: after each blocker fix, grep every mention of the changed premise (silent side effect, global skills, completion assets, path variable, cap units) and re-probe each affected row; keep “pinned”, “engine divergence” and “conditional side effect” explicitly separate; pin exact bytes and failure channels, not just shapes.
- **Limits**: Linux-only oracle under Node 26; Windows/macOS and real TTY rendering were not exercised. Usage/cost metadata for this invocation is unavailable.

## Return

- Invocation ID: `spec-i5-03`
- Verdict: **changes required**
- Snapshot: input `3258a3d3c1399ffd8d74a472b321eb0feda30486aea78bd61bb1e47f6565e7d3`; observed HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed: seven files in `pentapro/changes/engine-extended-parity/`
- Written: this report and one prompt-log entry only
