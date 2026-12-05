# Spec review — I5 `engine-extended-parity` (revision after spec-i5-01)

- Invocation: `spec-i5-02` (attempt 2)
- Run: `engine-extended-parity` (record version 3)
- Input snapshot: `0f67366ae52164613b57455ff4de3eeba22d1cfbeb110a2255df0199b45e4f2c`
- Observed HEAD: `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed content: the seven files in `pentapro/changes/engine-extended-parity/`; all mtimes precede the 19:35:21 dispatch, so the reviewed bytes are the dispatched snapshot.
- Pinned oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `package.json` 2.2.0, clean `git status`, Node `v26.14.0`.
- Mode: read-only for the repository. Only this report and one prompt-log entry were written. No implementation, dependency, commit or archive action performed.
- Prompt logging: this prompt was captured at `AGENTS.log:3720` by the orchestrator; a second receiving-agent entry was appended at `AGENTS.log:3742` so the subagent receipt is recorded once.

## Verdict

**changes required**

The revision genuinely fixes the substance of H1, H3, H4, H5, H6 and H7 and most of M1–M14. The remaining problems are narrower than the previous round but still include **normative contradictions and parity errors**, not wording polish: a wrong global data path in six places, a claim that fresh `init` writes the global config (verified false), `I5-R9` still declaring completion scripts to be pinned asset bytes, pinned artifacts that invoke a nonexistent `openspec` binary, and the update global-skill branches being wrongly called unreachable. These cannot be left to implementation because they change observable behavior and differential fixtures.

## Prior findings: disposition

| Prior finding | Status | Note |
|---|---|---|
| H1 completion prefix infeasible | **Resolved in substance** | `I5-D-11` (`product.md:102`), `I5-R5` (`product.md:47`), COMP-04..10 (`oracle-matrix.md:67-73`), acceptance 2 (`product.md:125`), proof (`proof.md:32,42-44,146`) all describe engine-native `pentapro` scripts with a `compat openspec` subtree and no byte-equality. Residual: `I5-R9` still says completion scripts are pinned asset bytes (B3). |
| H2 uncovered global writes | **Partially** | Rows exist (INIT-19, UPD-15/16, ENV-04, process 17), but the path, the init/update scope, the failure semantics and the format are wrong or under-specified (B1, B2, B5, B7). |
| H3 default/global scope contradiction | **Resolved** | `I5-INIT-10` (`oracle-matrix.md:148`) now states the pinned order ends at `global` and the engine refuses any resolved global; `I5-ENV-06` (`:211`), D-03 (`product.md:94`), R15/R18 (`product.md:66,69`) agree. Probe confirms the pinned default is global (installed 7 skills in `~/.agents/skills`). |
| H4 config write semantics | **Resolved in substance** | D-13 (`product.md:104`), CFG-09/10 (`oracle-matrix.md:132-133`), production table (`production.md:25`), proof normalization (`proof.md:32,145`). Residuals: key order still deferred and overwrite-mode wording (N5). |
| H5 ordering | **Resolved in substance** | Deterministic comparator (`project.md:82-87`, D-09), plan set-equality + engine order (`I5-R21`, PLAN-02/07, acceptance 5). Residual contradiction: "view array order" normalization (M2). |
| H6 version classification | **Resolved** | D-12 (`product.md:103`), VER-02 pins `OpenSpec 2.2.0 (standalone)` (`oracle-matrix.md:109`), proof targeted/normalized (`proof.md:32,82`). |
| H7 missing assets | **Resolved** | project.md assets 1–8 (`project.md:57-68`), process decision 15 (`process.md:76`), proof prerequisite (`proof.md:99-112`). Verified counts: 35 adapters, 4,010-line fingerprints, 2 Copilot cloud files. |
| M1 dot dirs in view | Resolved | `I5-VIEW-10` (`oracle-matrix.md:44`); probe: `.hidden` appears as a Draft change. |
| M2 non-scalar config get | Resolved | `I5-CFG-03` (`:126`); source `commands/config.ts:391-404`. |
| M3 profile preset | Resolved | `I5-R12` (`product.md:60`), `I5-CFG-05` (`:128`); only `core` is a preset. |
| M4 exit-code classes | Mostly | `product.md:110`, VIEW-21 (`:55`), COMP-28 (`:101`) agree; VIEW-01 still says "adapter errors" (M1). |
| M5 workset create/open | Resolved | `I5-R23` (`product.md:77`), TTY-09/10 (`:227-228`), acceptance 6 (`:129`). |
| M6 global-only branches marked | Partially | UPD-03/08 and CFG-07 now mark/adapt them, but "unreachable" is wrong for pre-existing home state and the update scope prompts are missing (B6). |
| M7 skill metadata | Resolved | `I5-R9` (`product.md:54`), asset item 1 (`project.md:59`), `I5-INIT-21` (`:160`); observed frontmatter `metadata.version: "1.0"`, no `generatedBy`, target `claude own-files\n`. |
| M8 human goldens | Partially | HUMAN-01..06 added and INIT-20 pins output variants; the first-install debug-line decision is still open (N4). |
| M9 mode table | Resolved | `production.md:18-31`, `I5-ENV-05` (`:210`). |
| M10 traceability/approval | Partially | Families and INST rows now exist; the approval lists still disagree (M3). |
| M11 glob semantics | Mostly | Fixtures and dependency text added (`project.md:95,102`); caps/dotfile mechanics not pinned (N6). |
| M12 PTY evidence targeted | Resolved | D-05, PROOF 6/12, `I5-TTY-12`. |
| M13 primary message | Resolved | `I5-OPEN-03` (`:233`) states the first-saved-not-first-surviving condition; source `workset.ts:390-400`. |
| M14 prompt/preconditions | Resolved | TTY-02 (`:220`), CFG-05 stdout TTY (`:128`), OPEN-07 signal discipline (`:237`), INIT-09 `detectAgents` (`:147`). |

## Blocking findings

### B1. `<globalDataDir>/openspec/projects.json` is the wrong path (and contradicts the accepted I4 baseline)

Spec: `product.md:84` (R27), `project.md:109`, `production.md:26,38,55`, `oracle-matrix.md:158` (INIT-19), `:188` (UPD-15).

Accepted I4 defines `global_data_dir(env, platform)` as `<data dir>/openspec` — `src/compat/env.rs:86-87` — and the archived I4 matrix writes `<globalDataDir>/stores/registry.yaml` and `<globalDataDir>/worksets/...` directly under it. The same revision's own `I5-ENV-04` (`oracle-matrix.md:209`) correctly says `$XDG_DATA_HOME/openspec/projects.json`.

Therefore `<globalDataDir>/openspec/projects.json` resolves to `$XDG_DATA_HOME/openspec/openspec/projects.json`. Fix all six occurrences to `<globalDataDir>/projects.json` (or spell the ENV-04 path everywhere). `I5-OPEN-08`'s `<globalDataDir>/worksets/...` is correct and shows the intended convention.

### B2. "Init applies profile migration to the global config" is false for a fresh init

Spec: `product.md:71` (R20), `product.md:84` (R27), `project.md:109`, `production.md:38` step 4, `production.md:55`, acceptance 5 (`product.md:128`).

Verified against the pinned oracle in isolated HOME trees:

- `init --tools agents --scope project` on a fresh project wrote only `~/.local/share/openspec/projects.json`; **no** `~/.config/openspec/config.json`.
- `init --tools agents` (default global) wrote the global skill tree and `projects.json`; **no** global config.
- Only a second (extend-mode) init wrote the config: `{featureFlags, profile:"core", workflows:[...]}` — consistent with `init.ts:258` (`if (extendMode) migrateIfNeeded(...)`) and `migration.ts:631-675` (migration only when raw config lacks `profile` and workflows are installed).

For `update`, migration is at `update.ts:382` and is dry-run-planned at `update.ts:391-400`; it is also conditional on `computeProfileMigration`. An engine that follows R20 literally will create an extra global config on fresh init and fail `i5-init-*`/`i5-env-*` differential comparisons. Reword R20/R27/production step 4/acceptance 5 to: init records `projects.json`; **extend-mode init and update** may additionally apply the one-time profile migration; fresh init does not.

This also reconciles the claim with `I5-INIT-19`, which correctly lists only `projects.json`.

### B3. `I5-R9` still declares completion scripts to be pinned asset bytes

Spec: `product.md:54` — "Generated skill text and completion scripts are the pinned asset bytes and must not embed the engine version".

This directly contradicts the revised completion contract: `I5-R5` (`product.md:47`), `I5-D-11` (`product.md:102`), COMP-04..10 (`oracle-matrix.md:67-73`), and `project.md:60` ("Scripts are generated from this data; no byte-equality claim"). The oracle's scripts are `openspec`-targeted single-command scripts; they cannot be the `pentapro`-targeted bytes.

Fix: split the sentence — installed skill text is the captured asset bytes (`metadata.version: "1.0"`, no `generatedBy`); completion scripts are generated from the captured registry, are engine-targeted, and must not embed the engine version. Otherwise an implementer following R9 would try to embed oracle scripts.

### B4. Pinned artifacts invoke an `openspec` binary that the contract says does not exist

Spec: `product.md:54` (pinned skill bytes), `project.md:59` (captured skill text), `oracle-matrix.md:247` (HUMAN-01 pins the `view` footer `Use openspec list ...`), `oracle-matrix.md:167` (UPD-02 pins `Run 'openspec init' first.`), `oracle-matrix.md:279` (D-11 rationale: "no `openspec` binary exists").

Pinned evidence: the installed skills are not inert documentation. The oracle's `skills/openspec-propose/SKILL.md:28-30,82-87` instruct agents to run `openspec store list`, `openspec list --json`, `openspec context --json`, `openspec schemas --json`, `openspec new change`; `skills/openspec/SKILL.md:49,57` and `skills/openspec-apply-change/SKILL.md:14-16` do the same, and the frontmatter grants `allowed-tools: Bash(openspec:*)` (observed in the installed asset). Several of those commands are explicitly refused/owned by I6–I9 under I5-D-08.

Under the engine there is no `openspec` executable; the facade is `pentapro compat openspec ...`. So I5 installs skills and prints hints that cannot run, while D-11 uses "no `openspec` binary exists" to justify engine-native completions. That is a product-level contradiction, not just a documentation gap. The contract must pick one and record it:

1. ship an `openspec` compatibility shim/alias in I5 (with tests and an owner), or
2. adapt skill/hint text to `pentapro compat openspec ...` as a declared divergence (no longer pinned bytes, breaking R9/M7), or
3. state explicitly that installed skills and pinned hints are byte-installed for parity but are **not executable** until I9, and scope acceptance 5/7 accordingly.

As written, acceptance could certify an integration that no agent can use.

### B5. `I5-INIT-19` misstates `projects.json` failure and ordering semantics

Spec: `oracle-matrix.md:158` — "records the project ... after successful setup ... failure is reported without claiming project setup success"; `product.md:84` R27 — "Each is preflighted, bounded and reportable"; `production.md:26` — "bounded, atomic write".

Pinned evidence: `known-projects.ts:93-131` catches every error and returns silently — it is deliberately best-effort and never reports or fails the command. `init.ts:352-360` calls `rememberProject` **before** `displaySuccessMessage` and before the failed-tools throw, so the project is recorded even when the command later fails. `update.ts:211` records before the project update as well.

Fix the row to: best-effort, silent, recorded before failure reporting; a write failure changes neither stdout/stderr nor exit. Then the proof negative case (`proof.md:89`) must assert silence, not a report. Remove "reportable" from R27 for this side effect (or scope it to the bounded target, not failure reporting).

### B6. Update's global-skill branches and scope prompts are not unreachable and are unspecified

Spec: `oracle-matrix.md:168` (UPD-03 "unreachable under I5-D-03"), `:173` (UPD-08 "global skill refresh is refused"); `product.md:77` (R23 covers only store/workset prompts); `product.md:71` (R20 lists update reconciliation but no scope prompt).

Pinned evidence: `update.ts:211-230` reads the **existing** `~/.agents/skills` (`readGlobalSkills`) before doing anything; `hasGlobalSkills` changes the flow (project optional; `refreshGlobalSkills` at `update.ts:259-340`). `update.ts:223-252` asks "Where should OpenSpec keep this project's skills?" with a `Switch to global` choice that calls `InitCommand({scope:'global'})`, and offers a "Set up OpenSpec skills ... on this machine?" global setup. I5-D-03 only governs init's *resolved* scope; a user with global skills installed by the real CLI (or the differential oracle) reaches these branches.

Required: define the engine behavior when pre-existing global skills are present (ignore with a recorded note and update the project only, or refuse with a named code), and mark the update scope/global-setup prompts adapted/refused with pinned text or an explicit non-interactive behavior. Add rows and fixtures (`i5-upd-*`, `i5-tty-*`). Otherwise a differential HOME containing upstream global skills will diverge, and a naive implementation can write home skills against D-03.

### B7. `I5-ENV-04` "preserves unrelated entries" is wrong for the pinned writer

Spec: `oracle-matrix.md:209` — "uses the pinned schema/order, and preserves unrelated entries"; `:188` (UPD-15 "refreshes the known-project record").

Pinned evidence (`known-projects.ts:36-131`): reads at most 1 MiB; keeps only absolute strings without control characters; dedupes; canonicalizes the new project with `realpathSync`; drops recorded projects whose `openspec/` no longer exists; sorts with default `.sort()` (UTF-16 code units); writes exactly `{"projects":[...]}` with two-space indent + trailing newline; **drops any other top-level key**. A probe with `{"projects":[relative, gone, existing, duplicate, control-char], "other":42}` left `{"projects":[existing, new]}` and no `"other"`.

So "preserves unrelated entries" would instruct the opposite of the oracle for unknown keys and invalid/gone entries. Also, `update` only writes when the current project is absent (`rememberProject` early-returns when recorded) — it does not "refresh" or prune on every run. Pin the schema, canonicalization, filter/sort rules and write-on-new-project-only behavior.

## Medium findings

### M1. `I5-VIEW-01` still calls usage errors "adapter errors"

`oracle-matrix.md:35` says `--json`/extra args/unknown options "are adapter errors"; `:55` (VIEW-21), `product.md:40` (R1), `project.md:50` and `product.md:110` all say implemented I5 commands use the pinned Commander channel/exit 1, not adapter exit 2. Change VIEW-01 to "pinned Commander errors, exit 1". Probe: `view --json` → stderr `error: unknown option '--json'`, exit 1.

### M2. View ordering normalization contradicts R4 and acceptance 1, and spec order is not the comparator

`product.md:86` (R29), `oracle-matrix.md:277` (D-09), `proof.md:32,294` normalize "array order for plan/view comparisons". `view` is a text stdout document (`proof.md:31` compares text), there are no arrays to reorder, `product.md:43` (R4) says text/spacing/**ordering** are not normalized, and acceptance 1 (`product.md:124`) requires the pinned dashboard ordering. Restrict the normalization to plan arrays and keep view fixtures order-unambiguous (as `project.md:87` already intends).

Separately, spec lines are emitted in discovery order (`view.ts:77` stable sort by count; `spec-discovery.ts:63-66` sorts **code-point**, not `localeCompare`), while R29 says "names ... use the engine comparator (case-insensitive primary)". `I5-VIEW-19` is correct; scope R29 to change names/plan paths, or state that spec discovery/tie order is code-point.

### M3. The approval set still differs across records

- `change.md:11`: I5-D-01..13 + `globset` + pinned asset capture + bounded global side effects.
- `process.md:60-78`: the same 13, dependency, assets, plus item 16 "Scope confirmation" and item 17 "Global side effects".
- `proof.md:19` (G-SPEC evidence): I5-D-01..13, `globset`, asset capture — omits global side effects (and scope confirmation).
- `run.json:81` (orchestrator-owned): "I5-D-01..12, globset, asset capture approval" — stale and missing D-13/global side effects.

Make one list and mirror it verbatim in G-SPEC evidence. (Not editing the run record here.)

### M4. First-install debug line is still undecided

`oracle-matrix.md:83` (COMP-15): "The 2.2.0 Linux debug line is reproduced or normalized as declared"; `proof.md:56` (HUMAN-05): "OS-specific Node text is normalized/modeled". Probe: first `completion install fish` prints the Node ENOENT debug line to **stdout** with the absolute target path. Decide whether the engine reproduces it byte-for-byte (feasible) or omits/normalizes it; a targeted test cannot normalize its own output subject. Also state the choice in the proof normalization list.

### M5. Config exactness: list key order and overwrite mode

`oracle-matrix.md:133` (CFG-10) defers `config list --json` key order to "captured from the oracle", while CFG-09 requires "content/key order match the pinned JSON". The order is deterministic (observed: `featureFlags`, `profile`, `delivery`, then extra keys in merge order); pin it. `production.md:25` says "existing mode preserved where practical" — untestable and potentially inconsistent with atomic-temp 0600; state the behavior on overwrite (e.g. always 0600, matching D-13).

### M6. Glob caps and dotfile mechanics are not pinned

`project.md:95` says globset must be "configured for" dotfile exclusion, but globset has no dotfile option — the engine must filter (pinned uses `dot:false`). Also the pinned caps are explicit constants: 16 nesting levels and 1,024 expansions (`src/core/artifact-graph/outputs.ts:11-18`), with specific error text. `project.md:102` asks for "braces (including the cap)" without values. Pin `16`/`1024`, the error text, and the engine-side dotfile/dirs/dedupe/sort filters; otherwise the fixtures cannot assert parity.

### M7. Marker ownership after the engine-native rename

`production.md:45` and COMP-11..18 keep `# OPENSPEC:START`/`# OPENSPEC:END` while the script names/targets become `pentapro`. On a machine with the real CLI's block, the engine will treat it as its own managed block, replace it on install and remove it on uninstall. R6 says it must not overwrite "unrelated shell content"; this block is not unrelated, but the coexistence decision is unstated. State whether the block is intentionally shared (same managed surface) or use engine-specific markers, and test both.

### M8. Minor traceability/anchor defects

- `I5-UPD-08` anchors `update.ts:259-340` (global refresh), but profile migration is at `update.ts:382-400`; add the correct anchor.
- `I5-PLAN-02` says "(I5-D-09/I5-D-09)" (`oracle-matrix.md:180`).
- `I5-UPD-14` does not exist between UPD-13 and UPD-15; either renumber or note the gap.
- `I5-INIT-20` reuses `i5-init-output` as its evidence label, already used by INIT-18.
- Rows appended after blank lines (`oracle-matrix.md:114,157,187,208`) render without a table header in GFM; keep each table contiguous.
- `I5-ENV-01` still lists `XDG_STATE_HOME`, which no in-scope path uses once global skills are refused; mark it unused or remove it.

## Under-specification and testability gaps (non-blocking if the above are fixed)

- **Plan entries for global side effects**: when a migration applies, the dry-run recorder plans a global-config `add`/`update` (observed in source `update.ts:391-400`). PLAN-02/03 allow home paths, but no row/family example covers a global config entry in `changes`; add one so "dry run writes nothing" is not confused with "plan has no home path".
- **`projects.json` canonicalization**: `I5-INIT-19` says "pinned path/format" but not `realpath` vs raw input. A relative/symlinked `init <path>` will diverge otherwise; pin it with the schema (B7).
- **Profile migration keys**: UPD-16 says "pinned keys/bytes"; observed keys are `featureFlags`, `profile`, `workflows` (and an existing `delivery` is preserved). Pin the key set/order in the row.
- **Completion registry derivation**: the asset is "native + compat" derived data, not a verbatim checkout file; project.md:68's "all assets are from the pinned checkout" should say derived assets are generated by the capture script and hashed the same way.
- **`openspec`-named strings**: even if B4 is resolved by option 3, list the user-visible strings that remain oracle-named (view footer, update no-project hint, skill text) so acceptance reviewers do not expect them to run.
- **Exit-code taxonomy**: I1–I4 commands keep adapter exit 2 while I5 commands use exit 1 for the same shape; state that this is deliberate per-command-set routing so the harness does not treat it as a regression.
- **Feasibility**: the completion/schema/assets/global-write design is implementable as scoped (registry-driven generator, read-only schema subset, static hashed assets, atomic 0600 config, bounded `projects.json`). The risks are the wrong `projects.json` path (B1), the conditional migration (B2), pre-existing global skills (B6), `globset` post-filtering/caps (M6), and marker ownership (M7), all fixable in the contract.

## What was verified as sound in this revision

- `view` dot-directory inclusion, active formatting/order, workflow markers, empty/summary/footer shape, `view --json` exit 1, no writes (`oracle-matrix.md:35-58`; probe).
- Completion shell set, detection, install targets/markers/backups/idempotency/mode, `__complete`, no global config creation (`:64-102`; probe of `completion install fish`).
- `version` JSON shape/order, `disabled` update object, human `(standalone)` mapping (`:108-118`; source `version-check.ts:675-740`, `cli/index.ts:170-190`).
- Config get/list/reset bytes/`unsupported_editor_launch`/profile presets (`:124-133`; probes: reset wrote `{"featureFlags":{},"profile":"core"}\n`, `list --json` key order, absent get exit 1).
- Init fresh/global/extend behavior, `.openspec-target` forms, relative links, output variants, config template, 87-tool catalog (`:140-160`; probes).
- Release fingerprints, 35 adapters and two Copilot cloud files exist in the pinned checkout.
- Prior H1/H3/H5/H6/H7 evidence design and the M1/M2/M3/M5/M7/M9/M12/M13/M14 corrections.

## PDSA summary

- **Plan**: re-review the revised seven-file contract against the spec-i5-01 findings, the accepted I4 baseline, the pinned 2.2.0 source and targeted runtime probes; verify internal consistency, decision/approval sets, feasibility and testability.
- **Do**: read all seven files and the prior review; sampled pinned source (view, completions, installers, version, config, init, update, migration, known-projects, worksets/openers, outputs/globs); ran isolated-HOME oracle probes for `view` (dot dir/exit/footer), `completion install fish`, `config reset/list/get`, `init` fresh project/global/extend, linked tool target, and `projects.json` merge behavior.
- **Study**: the revision fixes the substance of all seven high findings and most mediums, but cross-cutting fixes left untouched statements inconsistent (R9, global path, update global branches) and over-generalized one observation (init profile migration) into a requirement the oracle does not satisfy. The global path and fresh-init migration would create direct differential failures; the `openspec`-named skill/hint issue would ship a non-functional integration.
- **Act**: report `changes required` with the seven blocking and eight medium findings above; no implementation, dependency or repository edit performed. Correction attempts: not applicable (read-only).

## Lesson candidate (for the orchestrator)

- **Context**: revising a source-derived parity contract after a "changes required" spec review.
- **Observation**: fixes were applied per finding but not swept across untouched requirements (`I5-R9` still called completion scripts pinned bytes), a path variable was combined incorrectly (`<globalDataDir>/openspec/...`), one probe result was generalized into an unconditional requirement (fresh init profile migration), and a sibling-surface argument ("no `openspec` binary") was not extended to installed skills/hints.
- **Evidence/cause confidence**: high — reproduced with isolated-HOME oracle runs, exact source anchors and accepted-I4 path definitions; the skill/hint usability issue is directly visible in the pinned asset text and contract rows.
- **Correction/result**: the re-review names the specific contradictions and the required conditional/format/path corrections before G-SPEC.
- **Prevention**: after any finding that changes a cross-cutting premise (command name, global write set, ordering), grep every mention of that premise and re-probe each affected requirement; keep shared path variables defined once against the accepted baseline; distinguish "pinned behavior", "engine divergence" and "conditional side effect" explicitly.
- **Limits**: Linux-only oracle under Node 26; Windows/macOS and real TTY rendering were not exercised.
