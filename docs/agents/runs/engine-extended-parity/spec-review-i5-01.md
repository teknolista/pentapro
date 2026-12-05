# Spec review — I5 `engine-extended-parity`

- Invocation: `spec-i5-01` (attempt 1)
- Run: `engine-extended-parity` (record version 2)
- Input snapshot: `e83d7be30a5695d86c1ddc2064c38adfa06c804b54750b144e1642527084bca3`
- Observed HEAD: `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Pinned oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `package.json` version `2.2.0`, clean `git status`, Node `v26.14.0`
- Review target: `pentapro/changes/engine-extended-parity/{change,product,project,production,proof,process,oracle-matrix}.md`
- Mode: read-only. Only this file was written. No implementation, dependency, commit or archive action performed.

## Verdict

**changes required**

The contract is substantially source-derived and many rows are accurate (view is indeed a one-shot dashboard; the 87-tool catalog, completion installer targets, store/workset prompt flows, `workset open` source behavior, version/install validation and plan JSON error shape all checked out). However, several **normative** rows are contradicted by the pinned source, one proposed divergence (`I5-D-11`) is not implementable as specified, and the proof design is incomplete for observable state the oracle actually writes (global config, `projects.json`) and for file modes. Acceptance criteria 2, 5 and 7 cannot be met by the contract as written. These are spec defects, not implementation details.

## What was checked and is sound

Confirmed against the pinned checkout (static reads plus targeted runtime probes on `dist/cli/index.js` / `bin/openspec.js`):

- `view` is a one-shot stdout dashboard, not a TUI (`src/core/view.ts:18-88`); empty root, missing `openspec/`, active workflow line, summary and footer match the matrix's general shape.
- `getActiveChangeIds`/`getArchivedChangeIds` exclude dot dirs and `archive` (`src/utils/item-discovery.ts:16-27,43-54`); `discoverSpecFiles` skips dot/symlinked dirs but follows a symlinked `spec.md` (`src/utils/spec-discovery.ts:29-66`).
- Completion shell set, detection order, installer targets, markers/backups, idempotency, `OPENSPEC_NO_AUTO_CONFIG`, uninstall prompt and `__complete` TSV/exit behavior (sources cited per row below; runtime `completion install fish`, `__complete schemas|changes|bogus`, four `completion generate` scripts).
- `version --json` and `version --check --json` object shape and the `disabled` branch (`src/core/version-check.ts:398-418,675-740`); install version regex (`src/commands/install-standalone.ts:22,129-133`).
- `update --json` without `--dry-run` (empty stdout, exact stderr, exit 1) and thrown dry-run JSON error envelope (`src/cli/index.ts:343-347,440-452`; runtime).
- Store/workset prompt text, defaults, cancel/decline codes and Ctrl-C `Cancelled.`/130 mapping (`src/commands/store.ts:222-389,517-525`; `src/commands/workset-prompts.ts:34-188`; `src/commands/shared-output.ts:19-72`; `src/core/store/operations.ts:906-1048`).
- `workset open` JSON refusal, under-lock regeneration, skip/primary messages, opener table/precedence, argv/env/cwd, 128+n exit mapping, `.code-workspace` path/content/mode and manual fallback (`src/commands/workset.ts:336-501`; `src/core/openers.ts:35-176,287-372`; `src/core/worksets.ts:74-82,388-403`; `src/core/file-state.ts:109-130`).
- 87 public tool ids at the pinned lockfile (`node` import of `dist/core/config.js` → `AI_TOOLS.length === 87`; unique 87).

## High-severity findings (must resolve before G-SPEC)

### H1. `I5-D-11` command-prefix substitution is infeasible; completion acceptance cannot be met

Spec: `product.md:46` (`I5-R5`), `product.md:100` (I5-D-11), `oracle-matrix.md:66-73` (COMP-04..10), `proof.md:42`, `oracle-matrix.md:268` (normalization).

Pinned anchors: `src/core/completions/generators/zsh-generator.ts:52,84` (`#compdef openspec`, `compdef _openspec openspec`), `bash-generator.ts:79` (`complete -F _openspec_completion openspec`), `fish-generator.ts:42` (`complete -c openspec …`), `powershell-generator.ts:77` (`Register-ArgumentCompleter -CommandName openspec …`), and `templates/*-templates.ts` (`openspec __complete …`).

Observation: zsh `#compdef`, bash `complete`, fish `complete -c` and PowerShell `Register-ArgumentCompleter -CommandName` register a **command name**, not a multi-word invocation. `pentapro compat openspec` cannot be substituted for the single name `openspec`: bash/fish would register for three separate commands or fail, zsh/PowerShell would register for a name that does not exist. Adapting correctly requires a `pentapro`-rooted dispatcher that understands `compat openspec` and the command tree — a structural rewrite, not "only the prefix differs". The claim that the scripts are byte-equal after prefix substitution (`I5-COMP-10`) and that only the prefix is normalized (`I5-D-11`, `proof.md:32`) is therefore unsupported.

Required correction: either (a) redefine completion scripts as engine-native, `pentapro`-targeted scripts with a subcommand-aware dispatcher and record the resulting divergence from oracle script bytes (no byte-equality claim), or (b) explicitly decline shell completion parity for the multi-word facade and remove acceptance 2 / the `i5-comp-gen-*` byte-equality claim. Update `I5-D-11`, `I5-R5`, COMP-04..10, `proof.md:42`, and the normalization list. Also state whether install file names remain `_openspec`/`openspec.fish`/`openspec` (currently pinned) while the registration target changes.

### H2. Init/update write global state not covered by `I5-R27` or any divergence

Spec: `product.md:83` (`I5-R27` "All mutations stay within the selected root or the explicit global config target"), `change.md:9`, `oracle-matrix.md:244-255`, `proof.md:31` (HOME/XDG tree compared).

Pinned anchors: `src/core/known-projects.ts:93-116` (`rememberProject` writes `$XDG_DATA_HOME/openspec/projects.json`), called by `src/core/init.ts:251,352` and `src/core/update.ts:211`; profile migration writes the **global config** (`src/core/migration.ts:693-701`; `src/core/init.ts:485-499`; `src/core/update.ts:388-393`).

Observation: a normal `init --scope project` at the pinned commit creates `~/.config/openspec/config.json` and `~/.local/share/openspec/projects.json` in an isolated HOME (observed), and `update` does the same. These are implicit home writes outside the selected root, not "the explicit global config target" (the user never named it). The I5 differential design compares the complete HOME/XDG tree, so the engine will differ unless it reproduces these files or the contract records and normalizes them. This also interacts with I5-D-03/I5-D-04's "no implicit global state" framing.

Required correction: add an explicit decision (new row, e.g. I5-D-13) covering (a) `projects.json` known-project recording and (b) init/update profile-migration global-config writes. Choose implement-with-parity or refuse-with-divergence; if refused, extend the proof normalization and state the user-visible consequence (no future migration list, no global profile). Add matrix rows for these side effects and references from I5-INIT-* and I5-UPD-*.

### H3. Skill-scope default and `OPENSPEC_SKILLS_SCOPE` are contradictory

Spec: `oracle-matrix.md:145` (`I5-INIT-10` "default project"; includes `OPENSPEC_SKILLS_SCOPE` in precedence), `oracle-matrix.md:196` (`I5-ENV-02` "`OPENSPEC_SKILLS_SCOPE` is not used"), `product.md:68` (I5-R18 only says `--scope global` refused).

Pinned anchors: `src/core/init.ts:373-396` — the actual precedence ends with default `'global'`; `--scope` and `OPENSPEC_SKILLS_SCOPE` can select `global`; `--scope` is validated elsewhere (runtime invalid value exits 1).

Observation: `init --tools agents` with no scope installs **7 skills in `~/.agents/skills/`** at the pinned baseline (observed), i.e. the default is global. The engine's project-only policy is a real behavior change, but the matrix presents "default project" as pinned and elsewhere says the env var is unused. That leaves undefined: `OPENSPEC_SKILLS_SCOPE=global`, `skillsScope: global` in saved config, and `--scope` omitted when the only selected tools support global.

Required correction: state the engine rule explicitly (e.g. any resolved `global` scope → `unsupported_global_scope` before mutation; omitted value → project), record it under I5-D-03, remove the I5-ENV-02 contradiction, and require differential init fixtures to pass `--scope project` (or set `OPENSPEC_SKILLS_SCOPE=project`) so the oracle does not write a home skill tree.

### H4. Global-config write semantics are stated as pinned but are not

Spec: `oracle-matrix.md:130` (`I5-CFG-09` "Writes are atomic, mode 0600, preserve unknown keys"), `project.md:107` (0600), `production.md:24` (0600), `proof.md:31` (modes compared).

Pinned anchor: `src/core/global-config.ts:251-265` — `fs.writeFileSync(configPath, …)`, no temporary file/rename, no explicit mode. Observed mode in an isolated HOME: **664** (umask-derived), for both `config set` and `config reset --all --yes`.

Observation: atomicity and 0600 are an engine design choice, not pinned behavior. The differential harness compares modes, so an engine 0600 config will fail `i5-cfg-*` unless this is a declared, normalized divergence.

Required correction: either match the pinned plain/umask write, or record atomic+0600 as an explicit divergence with the exact evidence treatment (and decide whether 0600 is a security requirement worth the divergence). Also pin the exact reset bytes (`{"featureFlags":{},"profile":"core"}` — `delivery` is omitted when unset, observed) and `config list --json` key order, which are not currently specified.

### H5. The ordering contract (`I5-D-09`) does not hold for the plan corpus

Spec: `oracle-matrix.md:98` (I5-D-09 "upstream `localeCompare`/readdir order is matched only for the ASCII fixtures under `LC_ALL=C`"), `oracle-matrix.md:173` (`I5-PLAN-02` changes sorted), `oracle-matrix.md:268` (ordering never normalized).

Pinned anchor: `src/core/update-plan.ts:301-323` sorts changes with `a.path.localeCompare(b.path)`; `src/core/view.ts:136-147` uses `localeCompare` for names.

Observation: under `LC_ALL=C`, Node's `localeCompare` still produced ICU `en-US` ordering and differed from code-point ordering for a normal init plan: `.../openspec/SKILL.md` vs `.../openspec/references/a.md` (localeCompare puts `references/` first; codepoint puts `SKILL.md` first). ASCII uppercase/punctuation paths occur in every skill plan. The engine's codepoint ordering will therefore differ from the oracle plan byte-for-byte.

Required correction: implement a comparator that reproduces the oracle's observed collation for the fixture corpus, or define a narrow declared ordering normalization (currently forbidden), or change the plan-equality criterion to a set comparison (weaker than I5-PLAN-07). Rewrite I5-D-09 with the tested corpus; do not rely on `LC_ALL=C` alone.

### H6. `version` install classification cannot be differential as designed

Spec: `oracle-matrix.md:108-111` (`I5-VER-01..04`), `product.md:53` (`I5-R9`), `proof.md:45` (`i5-ver-*` family), `oracle-matrix.md:268` (normalization).

Pinned anchor: `src/core/version-check.ts:675-708` (`standaloneBinaryPath` vs source/global detection), `:719-740` (human line).

Observation: the proof builds the oracle and runs `node <checkout>/bin/openspec.js`; with that invocation the oracle reports `{"scope":"source","packageManager":null}` and human `OpenSpec 2.2.0 (source)` (observed). The engine intentionally reports `standalone` and `(standalone)` (I5-D-12). `i5-ver-human`/`i5-ver-json` therefore fail unless the `install` block/parenthetical is a declared normalization or the evidence is targeted rather than differential. `I5-VER-04` admits the source-detection is "not claimed", but the evidence family and normalization list do not say how.

Required correction: make `i5-ver-human`/`i5-ver-json` targeted tests with a stated normalization of the install classification (or run a recorded standalone artifact), and pin the engine human line (`OpenSpec 2.2.0 (standalone)`). Add the `install` object/line to the normalization list if differential is kept.

### H7. Missing assets for legacy cleanup, command reconciliation and Copilot cloud

Spec: `project.md:52-61` (embedded assets), `oracle-matrix.md:163,165,169,192-194` (`I5-UPD-05/06/11`, `I5-INIT-16/17`, `I5-TOOL-05`), `product.md:69,72` (I5-R19/R22).

Pinned anchors: `src/core/shared/released-generated-fingerprints.ts` (4,010 lines of released hashes), `src/core/legacy-cleanup.ts` (1,376 lines), `src/core/shared/command-reconcile.ts` (uses `isReleasedGeneratedContent`), `src/core/command-generation/` (35 adapters, 1,251 lines), `src/core/github-copilot/cloud-agent.ts` (660 lines, generates the Copilot files).

Observation: the asset list includes skill texts, completion scripts, the tool catalog and the built-in schema, but not the released fingerprints, the command-adapter metadata/paths, or the Copilot cloud templates. `I5-UPD-05` ("deleted only when byte-equal to current/released output"), `I5-UPD-06` (released-output sweep), `I5-UPD-11`, `I5-INIT-16` and `I5-INIT-15` cannot be implemented or evidenced without them; `I5-TOOL-05` assumes adapter metadata the engine does not have. This is a material scope/asset omission, not a detail.

Required correction: extend the asset plan with (a) released generated fingerprints, (b) adapter metadata + current/released command content, (c) Copilot cloud file content/markers, each with a pinned capture/hash procedure; or explicitly reduce legacy-cleanup parity to a recorded divergence with exact diagnostics. Add these to `process.md:73-75` decisions and the G-IMPL prerequisite.

## Medium-severity findings (correctness and internal consistency)

### M1. `view` includes dot directories; `I5-VIEW-10` is wrong

Spec: `oracle-matrix.md:44` (`I5-VIEW-10` "exclude literal `archive` and dot dirs").

Pinned anchor: `src/core/view.ts:109-110` filters only `entry.name !== 'archive'`; by contrast `src/utils/item-discovery.ts:21` (completion) does exclude dot dirs.

Observed: an `openspec/changes/.hidden` directory appears as `○ .hidden` and increments Draft Changes. Required: remove the dot-dir claim from I5-VIEW-10, or record an explicit engine divergence; add a dot-dir fixture and mark `i5-view-classify` accordingly. Also check `I5-VIEW-11`/`13` fixtures contain no uppercase/dot names unless collation is settled (H5).

### M2. `config get` does not exit 1 for object values

Spec: `oracle-matrix.md:124` (`I5-CFG-03` "exits 1 for absent/non-scalar keys").

Pinned anchor: `src/commands/config.ts:391-404` — only `undefined` sets exit 1; a non-null object is printed as compact JSON with exit 0 (observed: `config get telemetry` prints `{"noticeSeen":true,"anonymousId":"…"}` and exit 0).

Required: correct the row; distinguish `undefined` from non-scalar.

### M3. `config profile [core|custom]` is not the pinned CLI

Spec: `product.md:59` (`I5-R12` "`config profile [core|custom]`").

Pinned anchor: `src/commands/config.ts:560-587` — only `core` is accepted as a positional preset; any other value prints `Unknown profile preset "<x>". Available presets: core` and exits 1 (observed `config profile custom`). The interactive picker configures custom; `custom` is a profile value, not a preset argument. Matrix `I5-CFG-05` is correct; the product requirement is not.

Required: change to `config profile [core]` (or `[preset]` with the pinned error) and keep interactive custom configuration described separately.

### M4. Adapter exit 2 vs "Commander exit 1" is unresolved across rows

Spec: `product.md:107` (exit 2 for unsupported command/shape/flag), `oracle-matrix.md:55` (`I5-VIEW-21` "usage … errors" exit 1), `oracle-matrix.md:101` (`I5-COMP-28` "Commander errors … exit 1"), `project.md:47` (adapter exit 2).

Pinned/runtime: oracle `view --json` and `view extra` exit **1**; the engine adapter currently returns exit **2** for unsupported syntax (`target/debug/pentapro compat openspec view` → 2; `list --bogus` → 2).

Required: classify each error family once. If unsupported flags/commands are adapter refusals, say exit 2 and mark those rows targeted (not differential) for exit code. If some I5 rows intentionally match Commander exit 1, say which and why. Fix I5-VIEW-21 and I5-COMP-28 accordingly.

### M5. `I5-R23`'s decline/mutation sentence conflicts with workset create

Spec: `product.md:76` (`I5-R23` "declines exit 1, Ctrl-C exits 130, and no mutation occurs before acceptance"), `product.md:126` (acceptance 6), matrix `I5-TTY-09/10` (`oracle-matrix.md:213-214`).

Pinned anchor: `src/commands/workset.ts:220-254` — the workset is saved before the `Open it now` prompt; declining that prompt prints the hint and exits 0; Ctrl-C there is treated as decline and keeps the save. Store setup/register/remove declines do exit 1.

Required: scope "declines exit 1 / no mutation before acceptance" to store flows; state workset create saves under the lock with no pre-confirmation and that open-now decline is exit 0. Acceptance 6 should say "non-TTY store/workset prompt paths keep the I4 non-prompting behavior", not blanket "non-TTY paths keep I4 behavior" (workset open must launch noninteractively — `src/commands/workset.ts:404-442`).

### M6. Global-only branches remain in the matrix without a disposition

Spec: `oracle-matrix.md:161` (`I5-UPD-03` "global-skills-only returns after Copilot sync"), `:166` (`I5-UPD-08` "refreshes profile skills"), `:128` (`I5-CFG-07` "router appended to non-empty sets"), `product.md:60` (I5-R13 "router rules").

Pinned anchors: `src/core/update.ts:244-340` (global refresh branch), `src/core/profiles.ts:47-55` (router only for global skill sets), `src/core/migration.ts:693-701`.

Observation: under I5-D-03 those branches are unreachable in the engine; router is never installed for project skills (observed core project install = 7 skills, no router). The rows read as supported parity.

Required: mark these D/adapted with the engine behavior, or remove them from the in-scope matrix; keep the global-config profile migration separate (H2).

### M7. `I5-R9`'s generated-skill-metadata claim is inaccurate

Spec: `product.md:53` ("Generated skill metadata and completion scripts never substitute the engine version for the OpenSpec target version").

Pinned anchors: `src/core/skill-installer.ts:14-20` (uses `generateSkillFiles` then `stripVolatileFrontmatter`), `src/core/shared/skill-generation.ts:78-80` (drops `generatedBy`), installed frontmatter uses `metadata.version: "1.0"` (observed).

Observation: installed skill files contain no OpenSpec target version and no `generatedBy`; substituting the engine version is not the only failure mode — adding any version line is a byte difference. Completion scripts also contain no version.

Required: reword to "generated skill text and completion scripts must be the pinned asset bytes and must not embed the engine version"; pin the exact installed `SKILL.md` frontmatter and the `.openspec-target` format (`<tool> own-files`, observed).

### M8. Human output and generated-file bytes are under-specified

Spec: `proof.md:55` (`i5-human-*` "20+ … for the above"), `oracle-matrix.md:153` (I5-INIT-18 categories only), `oracle-matrix.md:168` (I5-UPD-10 two lines), `project.md:56` (asset capture).

Observed gaps:
- `view` footer is the literal `Use openspec list --changes or openspec list --specs for detailed views` (`src/core/view.ts:88`); the contract neither pins the literal `openspec` prefix nor says it is normalized.
- `update` no-op prints `✓ All 1 tool(s) up to date (v2.2.0)`, a `  Tools: agents` line, a blank, `Use --force to refresh files anyway.`, then a "6 more workflows" note (`src/core/update.ts:1010-1016`; observed) — only two of these are named.
- `init` output varies by scope/tool (`7 skills in .agents/skills/`, `7 skills in ~/.agents/skills/ for every project on this machine`, `7 skills in .agents/skills/ (also in .claude/skills/)`; observed); I5-INIT-18 lists categories, not bytes.
- `openspec/config.yaml` includes a long pinned comment block (`src/core/init.ts:1306-1332`; observed); not pinned.
- `.agents/skills/.openspec-target` is `<tool> own-files\n` for linked tools and `agents\n` for the universal target (observed); not specified.
- First install prints the `console.debug` ENOENT line to **stdout**, including Node's exact `ENOENT: no such file or directory, open '<path>'` text (`src/core/completions/installers/bash-installer.ts:259`; observed); I5-COMP-15 mentions it but does not define normalization/reproduction.

Required: capture and pin these goldens per command (or add them to `i5-human-*` cases), including channels and exact bytes; add the Node debug/error text to the declared normalization or reproduce it exactly; define `.openspec-target` and `config.yaml` content.

### M9. File-mode policy for new generated files is missing; differential compares modes

Spec: `project.md:94` (managed writes/atomic rename), `production.md:24,27`, `proof.md:31` (modes compared). No row states modes for project skills, links, `.gitkeep`, `openspec/config.yaml`, `.openspec-target`, installed scripts or rc/profile.

Observed: oracle writes project skills, `.openspec-target`, `.gitkeep`, `openspec/config.yaml` and completion scripts as **664** (umask 002), and global config as 664; the engine's existing atomic writer uses 0600 (`src/compat/workset/file_state.rs:25`), and the spec requires 0600 for global config.

Required: add a per-surface mode table (umask-following for project/completion artifacts; whatever is chosen for global config) and make it part of the differential normalization or implementation. Without it, `i5-init-*`, `i5-comp-inst-*`, `i5-cfg-*` tree comparisons fail on modes.

### M10. Traceability and approval-set inconsistencies

- `proof.md:46` defines an `i5-inst-*` family, and `oracle-matrix.md:21` names `I5-INST-*`, but no such rows exist: install behavior is `I5-VER-07..09` with evidence labels `i5-inst-version-shape`, etc. Map the family to those rows.
- `i5-human-*` (`proof.md:55`) has no matrix rows; `I5-MIG-*`, `I5-DRIFT-*`, `I5-RET-*`, `I5-ENV-*`, `I5-ERR-*` labels do not appear in the proof families. Add them or state where they are covered.
- `process.md:39` (I5-P4) and `proof.md:19` (G-SPEC) require developer decisions for `I5-D-01..09` + globset; `process.md:59-75` says all 15 proposed items require approval, including I5-D-10..12; `product.md:9` omits them. Make one explicit approval list.
- `product.md:84` (I5-R28) defers full schema CRUD to a "recorded later owner", but no increment is named (roadmap I6–I9 do not mention ENG-009); `product.md:116` similarly leaves `context`, root `doctor` and `references` to "I6–I9" only through I5-D-08. Name the owners or add them to the roadmap map.
- `I5-BOUND-01` (`oracle-matrix.md:233`) says accepted I4 behavior is unchanged, but I4-D-01/02 refusals are explicitly replaced by I5 (I5-R25, I5-OPEN-11). Carve out those refusals.

### M11. Glob semantics for `generates` are under-specified

Spec: `project.md:79-86` (globset proposal), `oracle-matrix.md:50` (I5-VIEW-16), `product.md:84` (I5-R28).

Pinned anchor: `src/core/artifact-graph/outputs.ts:20-28,335-375` — options are `absolute:true`, `braceExpansion:false` (manual brace expansion first), `expandDirectories:false`, `followSymbolicLinks:true`, `onlyFiles:true`; `dot` is not enabled; results are de-duplicated and sorted; containment/traversal guards and a brace-expansion cap apply.

Observation: globset defaults match dotfiles, has its own brace/`**` semantics, and does not reproduce the manual expansion, containment or de-duplication rules. The dependency rationale covers only `**`, braces and character classes, and the matrix does not constrain dotfiles/empty-directory matching.

Required: add a glob-parity fixture set (dotfiles, `**` zero components, braces, symlink following, traversal refusal, dedupe/sort) and state which semantics globset must be configured for; include these in the dependency approval and G-IMPL evidence.

### M12. PTY evidence is not actually differential under I5-D-05

Spec: `proof.md:34` ("PTY cases … compare normalized text"), `product.md:94` (I5-D-05), `oracle-matrix.md:216` (`I5-TTY-12`).

Observation: the oracle uses `@inquirer` searchable multi-select (page size 15, search), arrow keys, spinners and chalk; the engine is allowed to use simple line prompts. Feeding the same key sequence to both cannot produce comparable normalized text once navigation/search differs. The contract should not claim differential PTY text.

Required: define PTY evidence as targeted engine tests asserting prompt content/order/defaults/validation, final state, decline/Ctrl-C exits, plus optional normalized-text comparison only for line-based steps; keep oracle capture as reference evidence, not byte parity.

### M13. `I5-OPEN-03` primary-message condition is too broad

Spec: `oracle-matrix.md:219` ("Skipped members print … and `Using '<name>' …`").

Pinned anchor: `src/commands/workset.ts:390-400` — `Using … as the primary` is printed only when the **first saved** member is not the first survivor; if a later member is skipped and the first survives, only `Skipped …` is printed.

Required: state the condition and add both a "later member skipped" and a "first member skipped" fixture.

### M14. Small prompt/precondition imprecisions

- `I5-TTY-02` (`oracle-matrix.md:206`) says the store path is "required and validated"; the prompt validates only `required` (`src/commands/store.ts:239-250`), with path validation in `prepareStoreSetup`.
- `I5-CFG-05` (`oracle-matrix.md:126`) says non-TTY is refused; the source checks `process.stdout.isTTY` (`src/commands/config.ts:576`), not the general stdin predicate. Pin the stream.
- `I5-OPEN-07` (`oracle-matrix.md:223`): implementing "parent ignores SIGINT/SIGTERM" with `signal(SIG_IGN)` would be inherited across `exec` and stop Ctrl-C reaching the editor/agent. The engine needs a handler that resets on exec (or equivalent process-group behavior). State this constraint and test the child's signal disposition, not just parent survival.
- `I5-INIT-09` (`oracle-matrix.md:144`) omits the machine-global `detectAgents` pre-selection (`src/core/init.ts:860-868`) in addition to project detection.

## Non-blocking notes

- `I5-VIEW-03` "config-only pointer" is narrower than the source: any `openspec/config.yaml|yml` makes the directory a qualifying root (`src/core/project-config.ts:691-696`); observed a config-only dir yields the empty dashboard, not "No root".
- `I5-VIEW-09` "labels use plural nouns even for 1" applies to the Summary only; spec lines use singular `1 requirement` (`src/core/view.ts:76-85`).
- `I5-VIEW-08/14` should mention the literal `    └─ ` workflow prefix and the space-separated artifact text (`src/core/view.ts:55-58,225-239`).
- `production.md:27` says the `.code-workspace` is "beside the workset state or project"; the pinned path is always `<globalDataDir>/worksets/<name>.code-workspace` (`src/core/worksets.ts:74-82`).
- `production.md:57` says "preflight existing files and preserve unrelated keys where upstream preserves them"; upstream overwrites the whole workspace file on every open (`src/core/worksets.ts`/`workset.ts:381-385`). Reword.
- `I5-COMP-15`: the first-install debug line text differs across operating systems (Node `ENOENT` text); pin Linux text and model the rest, or normalize the whole line.
- Existing completion registry advertises commands I5 refuses (`feedback`, `context`, `doctor`; `src/core/completions/command-registry.ts`). This is a coherent "pinned registry" choice, but the contract should state that completion suggestions are pinned parity and do not imply command support.
- `change.md:3` still says "contract … in preparation"; update to "spec review in progress/complete" when the revision lands.
- `I5-VIEW-02` source anchor ranges (`root-selection.ts:147-226,427-436`) are approximate; anchors should be revalidated after the revision. Same for several `cli/index.ts` ranges.
- `I5-D-06` is owned by I9 in the table but implemented by I5; clarify whether I9 owns restoration or review.

## Required corrections checklist (for the spec revision)

1. Redefine completion generation/installation for the `pentapro compat openspec` invocation (H1); either drop byte-equality or record a script divergence; update I5-D-11, I5-R5, COMP-04..10, PROOF normalization and acceptance 2.
2. Decide and document global side effects: `projects.json`, profile-migration global config, default/global skill scope, `OPENSPEC_SKILLS_SCOPE` (H2/H3); add rows/IDs and fixture rules.
3. Reconcile global-config write semantics and modes (H4/M9); pin exact reset/config/list bytes and the per-surface mode table.
4. Replace the invalid `localeCompare`/`LC_ALL=C` premise with a tested ordering contract for plan paths (H5).
5. Make `version` classification evidence targeted/normalized and pin the engine human line (H6).
6. Add released fingerprints, command-adapter/command-content metadata and Copilot cloud assets to the asset plan, or narrow legacy-cleanup parity explicitly (H7).
7. Fix I5-VIEW-10 (dot dirs), I5-CFG-03 (non-scalar get), I5-R12 (profile preset), I5-R23/acceptance 6 (workset create/open), `I5-UPD-03/08`/`I5-CFG-07` global-only rows, and I5-R9 (skill metadata) (M1–M7).
8. Resolve exit-code classes globally (adapter 2 vs pinned semantic 1) and mark affected rows targeted (M4).
9. Pin human output and generated-file bytes for view/init/update/config/completion; add/repair `i5-human-*` and `i5-inst-*` mapping (M8/M10).
10. Add glob-parity fixtures and configure globset semantics (M11); define PTY evidence as targeted, not differential text (M12).
11. Fix the primary-message condition and the small prompt/precondition imprecisions (M13/M14).
12. Make the developer approval set uniform (I5-D-01..12 + globset + assets) and name the deferred owners (M10).

## PDSA summary

- **Plan**: verify the five-pillar contract and matrix against the pinned source and the existing engine, focusing on scope completeness, source accuracy, internal consistency, testability and risk.
- **Do**: read all seven I5 documents; sampled the pinned source (view, completions, version/install, config, init/update, tools, store/workset/open); ran targeted oracle probes for the claims most likely to be inferred from a sibling command (dot-dir filtering, config get/profile, init default scope, global state, no-op text, version classification, completion output/modes, plan ordering).
- **Study**: most rows are accurate; failures cluster around (a) applying a sibling rule to `view`, (b) treating engine design choices (atomic/0600, project-only scope, completed prefix adaptation) as pinned, (c) ignoring oracle home-state side effects and modes in the differential design, and (d) an infeasible single-command completion assumption. Actual results contradicted four normative claims and exposed two evidence-design blockers.
- **Act**: report `changes required`; no implementation authorized or performed. No project file was changed except this report.

## Lesson candidate (for the orchestrator)

- Context: source-derived parity matrices that group several commands.
- Observation: a matrix can copy a rule from a sibling surface (`view` dot-dir filtering from `__complete`) and can treat a design goal as pinned (`config` atomic/0600); differential evidence then encodes the error.
- Cause confidence: high for the specific contradictions (reproduced with runtime probes and exact source anchors); medium for the ordering claim (one corpus, Node ICU behavior).
- Correction/result: targeted probes and exact anchors exposed four wrong rows and a prefix-adaptation impossibility before implementation.
- Prevention: require one runtime probe or exact source line per high-risk row, and explicitly separate "pinned behavior" from "engine design/divergence" in the matrix.
- Limits: the oracle build was the local `dist`/`bin` of the pinned checkout under Node 26; platform-specific behavior (Windows/macOS) was not exercised.
