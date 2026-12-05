# I5 behavior and oracle matrix

Status: **reviewed contract; behavioral and targeted evidence recorded**. This file is the recovered behavior matrix for the I5 extended-parity surfaces at pinned OpenSpec 2.2.0 (`f1cd852f4edce22b8df9548a4df889172ca8ff25`). It is normative for I5: where this matrix and an implementation convenience disagree, the matrix wins unless the developer accepts a recorded divergence.

## Oracle identity and recovery method

- Reference: `@fission-ai/openspec` **2.2.0**, commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`, MIT (see [source map](#source-map)).
- Checkout used for recovery: `/tmp/opencode/openspec-oracle`; `git rev-parse HEAD` equals the pinned commit and `git status --porcelain=v1 --untracked-files=all` was empty when inspected on 2026-12-04.
- Method: static reading of the pinned TypeScript source/tests plus targeted runtime spot checks for `view`, `version` and `completion` against the built checkout. Behavioral goldens (stdout/stderr/exit/tree bytes) are captured during G-IMPL in disposable trees; a row is not "passing" until that capture exists.
- Coverage-label convention: `i5-*` identifiers are normative coverage labels, not literal harness output. Map by behavior family.

Legend: **S** supported in I5; **D** deferred/refused with an explicit diagnostic; **X** intentional recorded divergence; **O** out of I5 with another owner.

## ENG and deferral mapping

| Term | I5 rows | Disposition |
|---|---|---|
| ENG-011 completions | `I5-COMP-*` | S (tip D) |
| ENG-011 interactive views/prompts | `I5-VIEW-*`, `I5-TTY-*`, `I5-OPEN-*` | S; view is static, not TUI |
| ENG-011 profiles | `I5-CFG-*` | S |
| ENG-011 version/update/install | `I5-VER-*`, `I5-INST-*`, `I5-UPD-*` | S; network branches D |
| ENG-011 supported integrations | `I5-TOOL-*`, `I5-INIT-*`, `I5-UPD-*` | S; global scope D |
| ENG-007 init/update integrations | `I5-INIT-*`, `I5-UPD-*` | S; 2.2.0 is skills-only |
| ENG-006 command inventory | all rows | only named surfaces; rest refused/unknown |
| ENG-012 facade | `I5-BOUND-*` | preserved |
| I4-D-01 TTY prompts | `I5-TTY-*` | S |
| I4-D-02 workset open | `I5-OPEN-*` | S |

## 1. View

The pinned `view` is a **one-shot static stdout document**, not an interactive TUI. It reads no stdin, uses no alternate screen and has no keys, resize, search, refresh or JSON.

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-VIEW-01 | `view` takes no positional args; accepts `--store`, hidden `--store-path`, global `--no-color`, `-h/--help`; `--json`/extra args/unknown options follow the pinned Commander channel and exit 1 (not adapter exit 2). | `cli/index.ts:519-523` | `i5-view-flags`, `i5-view-json-refused` |
| I5-VIEW-02 | `--store <id>` selects a healthy registered store and wins over local roots; `--store-path` keeps the pinned register-then-store refusal, exit 1. | `root-selection.ts:147-226,427-436` | `i5-view-store`, `i5-view-store-path` |
| I5-VIEW-03 | Otherwise the nearest qualifying `openspec/` ancestor wins: `openspec/specs/` or `openspec/changes/` as a planning directory, or any `openspec/config.yaml|yml`; a config-only directory yields the empty dashboard rather than a no-root error. Bare `project.md`-only dirs are skipped. | `root-selection.ts:286-300`; `project-config.ts:691-697`; `planning-home.ts:59-63` | `i5-view-nearest` |
| I5-VIEW-04 | A declared `store:` pointer resolves that store; a malformed pointer errors; a real planning root beats the pointer with a stderr warning. Global `defaultStore` is used only after local/declared fail. | `root-selection.ts:302-358,451-454` | `i5-view-declared`, `i5-view-global-default` |
| I5-VIEW-05 | No root plus registered stores produces the named-store error (optional git-origin hint), never auto-selection. Store-selected runs print `Using OpenSpec root: <id> (<path>)` on stderr. | `root-selection.ts:468-490,556-560` | `i5-view-no-root-stores`, `i5-view-banner` |
| I5-VIEW-06 | No root and no store/default falls back to canonical cwd; missing `openspec/` prints `No openspec directory found` on stderr (no `✗`), empty stdout, exit 1. | `root-selection.ts:492-500`; `view.ts:11-16` | `i5-view-no-dir` |
| I5-VIEW-07 | Empty `openspec/` exits 0 with title/rules, `0 specs, 0 requirements`, Active/Completed zero lines and footer; no Draft/Task sections. | `view.ts:29-85,204-206` | `i5-view-empty` |
| I5-VIEW-08 | Output layout is fixed: blank, `OpenSpec Dashboard`, blank, 60×`═`; Summary; optional Draft/Active/Completed/Specifications sections; blank, 60×`═`, blank, footer literal `Use openspec list --changes or openspec list --specs for detailed views`. | `view.ts:18-88` | `i5-view-layout` |
| I5-VIEW-09 | Summary: spec/requirement totals; Draft only if >0; Active/Completed always; Task Progress only when Active tasks >0; Summary labels use plural nouns even for 1, while per-spec lines singularize `1 requirement`. | `view.ts:76-85,177-218` | `i5-view-summary` |
| I5-VIEW-10 | Changes are immediate directories under `openspec/changes` excluding only literal `archive`; **dot directories are included** and appear as changes (unlike `__complete`). 0 tasks → Draft, all checked → Completed, otherwise Active. | `view.ts:107-133` | `i5-view-classify`, `i5-view-dot-dir` |
| I5-VIEW-11 | Draft lines `  ○ name`, name-sorted; Completed lines `  ✓ name`, name-sorted; archive never appears or affects counts. | `view.ts:29-35,63-69,136,147` | `i5-view-draft-completed`, `i5-view-archive-ignored` |
| I5-VIEW-12 | Active line: `  ◉ name` padded to a min-30/max-48 column (no truncation) + 20-cell `[████░░…] P%`; percentage `Math.round`. | `view.ts:41-54,241-252` | `i5-view-active-format`, `i5-view-width` |
| I5-VIEW-13 | Active order: completion ratio ascending, tie name ascending. | `view.ts:138-146` | `i5-view-active-order` |
| I5-VIEW-14 | Active workflow line starts with literal `    └─ ` then `[schema]` and space-separated artifacts in declaration order; `✓` done, `→` ready, `(skipped)` for skipped specs, bare id blocked. | `view.ts:55-58,225-239`; `graph.ts:73-75` | `i5-view-workflow`, `i5-view-skip-specs` |
| I5-VIEW-15 | Workflow load failure prints a sanitized stderr warning, keeps the change Active with task progress and continues; control characters become `?`. | `view.ts:121-130,220-223` | `i5-view-workflow-warning` |
| I5-VIEW-16 | Task progress resolves the schema `tracks` artifact/globs, falls back to top-level `tasks.md`; nested tasks count; an unchecked sub-task keeps the change Active. | `task-progress.ts:194-299`; `view.test.ts:245-314` | `i5-view-task-progress` |
| I5-VIEW-17 | Specs are discovered recursively by `spec.md`; nested ids use `/`; dot dirs skipped; symlinked dirs not followed; a symlinked `spec.md` file is followed. Discovery id order is code-point; final display sorts by count descending with stable id order. | `spec-discovery.ts:29-66`; `view.ts:76-85` | `i5-view-spec-discovery` |
| I5-VIEW-18 | Requirement count is direct children of `## Requirements`; missing/invalid/read-error specs are still listed with count 0. | `markdown-parser.ts:29-48,155-173`; `view.ts:161-171` | `i5-view-spec-count` |
| I5-VIEW-19 | Specs sort by count descending, ties by discovery id order; line `  ▪ name` padded to 30 + `N requirement(s)`. | `view.ts:76-85` | `i5-view-spec-sort` |
| I5-VIEW-20 | Piped stdout has no ANSI; a TTY enables chalk styles; `--no-color` disables them. `NO_COLOR` alone is **not** honored by the pinned chalk and is not claimed. | `view.ts` styles; runtime PTY check | `i5-view-color`, `i5-view-no-color` |
| I5-VIEW-21 | Exit 0 on success/warnings/empty; exit 1 on missing dir, resolver/store errors, and pinned Commander usage errors (`view --json`, extra args); late directory failures can leave partial stdout (header/rule first). The engine does not use adapter exit 2 for this implemented command. | `view.ts:13-19,107`; `cli/index.ts:539-542` | `i5-view-errors` |
| I5-VIEW-22 | `view` writes no project files. CLI-wide telemetry/tip side effects are **not** implemented (I5-D-04); no network or global write occurs. | `view.ts`; `cli/index.ts:200-249` | `i5-view-no-write` |
| I5-VIEW-23 | Schema resolution for the workflow line uses the change schema, project/user schema dirs and the built-in `spec-driven`; unknown/invalid schema warns and does not abort the dashboard. | `resolver.ts`; `schema.ts`; `instruction-loader.ts:474-520` | `i5-view-schema` |
| I5-VIEW-24 | The dashboard is a snapshot per invocation; no watch/poll/refresh, resize handling or alternate screen. | `view.ts` whole file | `i5-view-static` |

## 2. Completion generate

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-COMP-01 | `completion` is a visible group with `generate [shell]`, `install [shell] [--verbose]`, `uninstall [shell] [-y/--yes]`; no aliases. | `cli/index.ts:716-778` | `i5-comp-help` |
| I5-COMP-02 | Supported shells are exactly `zsh`, `bash`, `fish`, `powershell`; input is lowercased (`ZSH` works); `pwsh`/`ksh`/`tcsh` fail with the pinned message, exit 1. | `factory.ts:53,114-116`; `completion.ts:315-317` | `i5-comp-shells`, `i5-comp-unsupported` |
| I5-COMP-03 | Omitted shell detection: parent process name (`ps -p <ppid> -o comm=`, 1 s) → `$SHELL` basename → Windows PowerShell/COMSPEC heuristics → non-Windows `PSModulePath`. Undetected prints the three-line guidance and exits 1. | `shell-detection.ts:21-159`; `completion.ts:42-74` | `i5-comp-detect`, `i5-comp-undetected` |
| I5-COMP-04 | `generate bash` writes an engine-native bash function and `complete -F _pentapro_completion pentapro` to stdout; it understands native commands and the `compat openspec` subtree, ends with a newline, no stderr, exit 0. No oracle byte-equality. | `bash-generator.ts`; I5-D-11 | `i5-comp-gen-bash` |
| I5-COMP-05 | `generate zsh` starts `#compdef pentapro` and ends `compdef _pentapro pentapro`, with native + `compat openspec` completion functions. No oracle byte-equality. | `zsh-generator.ts`; I5-D-11 | `i5-comp-gen-zsh` |
| I5-COMP-06 | `generate fish` emits engine-native `complete -c pentapro` rules for the native + `compat openspec` tree, including value providers. No oracle byte-equality. | `fish-generator.ts`; I5-D-11 | `i5-comp-gen-fish` |
| I5-COMP-07 | `generate powershell` ends with `Register-ArgumentCompleter -CommandName pentapro` and completes the native + `compat openspec` tree. No oracle byte-equality. | `powershell-generator.ts`; I5-D-11 | `i5-comp-gen-powershell` |
| I5-COMP-08 | All generated scripts include the native command tree plus the `compat openspec` subtree, flags/positionals, `ls` aliases, and dynamic `__complete` calls with stderr redirected; hidden commands/flags are absent. They advertise the pinned OpenSpec commands even when I5 refuses some of them; suggestions do not imply support (I5-D-11). | `command-registry.ts:3-847`; `command-registry.test.ts:82-148` | `i5-comp-registry` |
| I5-COMP-09 | Shell-specific coverage follows the generator model (fish `--no-color`, no `--help`/`--version`, shell positionals list the four shells), adapted to the `pentapro` root and `compat openspec` nesting. | generators; I5-D-11 | `i5-comp-cross-shell` |
| I5-COMP-10 | Script content is generated from the pinned command registry; a baseline change regenerates/hashes the registry and scripts. Byte-equality with the oracle is not claimed. | assets; I5-D-11 | `i5-comp-hashes` |

## 3. Completion install and uninstall

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-COMP-11 | zsh target: Oh My Zsh `$ZSH/custom/completions/_pentapro` (or `~/.oh-my-zsh/...`, `ZSH_CUSTOM` override); standard `~/.zsh/completions/_pentapro`; rc block in `$ZDOTDIR/.zshrc` when absolute else `~/.zshrc`. | `zsh-installer.ts:51-79`; I5-D-11 | `i5-comp-inst-zsh` |
| I5-COMP-12 | bash target `~/.local/share/bash-completion/completions/pentapro` (not XDG); rc block in `~/.bashrc` sourcing the directory. | `bash-installer.ts:60-66`; I5-D-11 | `i5-comp-inst-bash` |
| I5-COMP-13 | fish target `~/.config/fish/completions/pentapro.fish`; no rc edit. | `fish-installer.ts:23-25`; I5-D-11 | `i5-comp-inst-fish` |
| I5-COMP-14 | PowerShell script beside the profile (`PentaproCompletion.ps1`); profile block appended; Windows also handles the 5.1 profile when unset. | `powershell-installer.ts:75-113,231-240`; I5-D-11 | `i5-comp-inst-ps` |
| I5-COMP-15 | First install creates directories, writes the engine script, configures a single `# OPENSPEC:START`/`# OPENSPEC:END` block, and prints success/instructions. The Node first-install debug line is omitted (I5-D-15) and normalized in differential evidence. | installers; `completion.ts:124-260`; I5-D-15 | `i5-comp-inst-first` |
| I5-COMP-16 | Identical script is a no-op: `Completion script is already installed (up to date)`, no backup, exit 0. | installers | `i5-comp-inst-idempotent` |
| I5-COMP-17 | Differing script is backed up as `<target>.backup-<ISO-derived>` before replacement and reports the backup. | installers | `i5-comp-inst-update` |
| I5-COMP-18 | Marker blocks are replaced, never duplicated; half markers fail configuration, keep the script install successful and print manual instructions. | `file-system.ts:349-396`; installers | `i5-comp-inst-markers` |
| I5-COMP-19 | `OPENSPEC_NO_AUTO_CONFIG=1` disables bash/zsh rc edits only; the script is installed with instructions. PowerShell ignores it. | `bash-installer.ts:138`; `zsh-installer.ts:165` | `i5-comp-no-auto` |
| I5-COMP-20 | Permission checks require writable mode bits and access; failures print `✗ ...` on stderr and exit 1; rc-config failure alone exits 0. | `file-system.ts:294-325`; `completion.ts:199-207` | `i5-comp-permissions` |
| I5-COMP-21 | `uninstall` without `--yes` prompts (default no); decline prints `Uninstall cancelled.` and exits 0; non-TTY EOF fails with the pinned prompt error, exit 1. | `completion.ts:230-233` | `i5-comp-uninst-prompt` |
| I5-COMP-22 | Uninstall removes the script and managed block per shell; bash fails if the script is absent even when a block exists; fish/PS require the script; backups are not restored. | installers | `i5-comp-uninst` |
| I5-COMP-23 | Install→uninstall restores original rc/profile bytes (LF/CRLF/BOM cases) and leaves no marker block; repeated round trips are stable. | round-trip tests | `i5-comp-roundtrip` |
| I5-COMP-24 | File modes follow umask (script/rc), not 0600; completion state does not create a global config file. | installers | `i5-comp-modes` |

## 4. `__complete` and completion tip

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-COMP-25 | `__complete <type>` is hidden; types `changes`, `specs`, `schemas`, `archived-changes`, case-insensitive; outputs `<id>\t<description>` lines on stdout, no header/JSON. Generated scripts invoke it through the engine command prefix (I5-D-11). | `cli/index.ts:765-778`; `completion.ts:268-305` | `i5-comp-resolve-types` |
| I5-COMP-26 | Active changes: immediate dirs excluding `archive`/dot dirs, code-unit sorted; archived: archive dirs excluding dot; specs: recursive `spec.md`, `/` ids, dot-dir/symlink-dir skip; schemas: package/user/project order, readdir. | `completion-provider.ts:40-111`; `item-discovery.ts` | `i5-comp-resolve-data` |
| I5-COMP-27 | Root is always cwd; no `--store`/root walk. Invalid type or exception: empty output, exit 1. Valid type outside a project: empty output, exit 0. | `completion.ts:301-309` | `i5-comp-resolve-errors` |
| I5-COMP-28 | Missing/extra args/unknown options on implemented I5 commands follow the pinned Commander channel and exit 1; `__complete` performs no telemetry/tip work. | `cli/index.ts:206-231,774-777` | `i5-comp-resolve-args` |
| I5-COMP-29 | The first-run completion tip and its `completionTipSeen` global write are **not implemented**; no stderr nudge, no global config creation. | `completion-tip.ts` | `i5-comp-tip-absent` (D) |
| I5-COMP-30 | `OPENSPEC:START/END` markers are per-file ownership boundaries. Completion install/uninstall edits only the selected rc/profile; legacy cleanup edits its own files. Neither removes a marker block from an unrelated file. | `file-system.ts:349-396`; `legacy-cleanup.ts` | `i5-comp-markers` |

## 5. Version and install

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-VER-01 | Compat `--version`/`version` reports the OpenSpec target version `2.2.0`; native `pentapro --version` keeps the engine version `0.1.0`. | `cli/index.ts:146-149`; I1 contract; I5-D-12 | `i5-ver-root`, `i5-ver-native` |
| I5-VER-02 | Compat `version` human prints `OpenSpec 2.2.0 (standalone)` (engine mapping; I5-D-12) with no color/ANSI; the oracle's `(source)` line is reference-only/normalized. | `version-check.ts:719-740`; I5-D-12 | `i5-ver-human` |
| I5-VER-03 | `version --json` is one object with key order `schemaVersion, version, install`; `schemaVersion` is literal `1`; install is `{location, packageManager, scope}` with the engine binary mapped to `scope:"standalone"`, `packageManager:null` (I5-D-12). | `cli/index.ts:170-190`; I5-D-12 | `i5-ver-json` |
| I5-VER-04 | Engine install classification is always the standalone mapping; the pinned standalone/source/temporary/project/global vocabulary is retained in the type, and the oracle's npm/source detection is not claimed (I5-D-12). | `version-check.ts:605-709`; I5-D-12 | `i5-ver-install-classes` |
| I5-VER-05 | `version` and `version --json` never perform a network check or telemetry. | `cli/index.ts:168` | `i5-ver-offline` |
| I5-VER-06 | `version --check` returns the pinned `disabled` status and human `Update check disabled.` with exit 0; no request, no `offline` fabrication. `--json --check` adds `update` with `status:"disabled"`, `latest:null`, `command:null`, `canSelfUpgrade:false`. | I5-D-01; `version-check.ts:398-418` | `i5-ver-check-disabled` |
| I5-INST-01 | `install [version]` accepts `latest` or `v?X.Y.Z[-prerelease]`, rejects build metadata/other text before any side effect, exit 1. | `install-standalone.ts:22,129-133` | `i5-inst-version-shape` |
| I5-INST-02 | `install` then refuses with `install_requires_network` before download/subprocess/write; fix names package-manager/offline-mirror alternatives; exit 1. | I5-D-02 | `i5-inst-refused` |
| I5-INST-03 | No self-upgrade offer, npm registry call, GitHub release fetch, PATH edit or standalone binary write exists in I5. | I5-D-01/02 | `i5-inst-no-effects` |
| I5-INST-04 | `install` performs no network even when a version is supplied; no partial destination file is created. | I5-D-02 | `i5-inst-no-partial` |

## 6. Config and profiles

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-CFG-01 | `config --scope` accepts only `global`; other scopes fail before work. Global config path follows XDG/APPDATA/home precedence. | `cli/commands/config.ts:10-19`; `global-config.ts:63-84` | `i5-cfg-scope`, `i5-cfg-path` |
| I5-CFG-02 | `config list [--json]` prints the resolved config in JSON (defaults merged: `featureFlags`, `profile`, `delivery`, plus explicit optional keys) or the human YAML view with `Profile settings:` annotations (`profile` explicit/default, `delivery` retired, workflows core/explicit/none). | `commands/config.ts:344-388` | `i5-cfg-list` |
| I5-CFG-03 | `config get <key>` prints a scalar raw, a non-null object as compact JSON with exit 0, and exits 1 only when the key is absent; `config set` coerces types unless `--string`, rejects unknown keys unless `--allow-unknown`, and preserves unknown keys. | `commands/config.ts:391-458` | `i5-cfg-get-set` |
| I5-CFG-04 | `config unset <key>` removes only the key; `config reset` requires `--all`, prompts `Reset all configuration to defaults?` default no unless `-y/--yes`, decline prints `Reset cancelled.` and leaves config, cancel exits 130, and reset replaces the file with documented defaults (including an unparseable file). | `commands/config.ts:480-510` | `i5-cfg-unset-reset` |
| I5-CFG-05 | `config profile core` sets `profile:"core"` + core workflow list, preserves delivery; any other positional preset (including `custom`) exits 1 with `Available presets: core`; interactive `config profile` without a preset requires **stdout** TTY. | `commands/config.ts:560-587` | `i5-cfg-profile` |
| I5-CFG-06 | `config edit` is refused with `unsupported_editor_launch`; `config path` prints the editable file. | I5-D-06 | `i5-cfg-edit` |
| I5-CFG-07 | Profile semantics: core = propose/explore/apply/update/sync/archive; custom = stored workflows with `sync` inserted before archive/bulk-archive; empty installs nothing. Router insertion applies only to global skill sets; project sets omit it (I5-D-03). | `profiles.ts:14-83` | `i5-cfg-profile-sets` |
| I5-CFG-08 | Drift = missing desired skill, extra deselected skill, legacy copy, shared listing/own-folder mismatch, generated commands; delivery ignored. | `profile-sync-drift.ts:68-152` | `i5-cfg-drift` |
| I5-CFG-09 | Engine writes are atomic (temp + rename) and created with mode 0600 (I5-D-13), preserving unknown keys; content/key order match the pinned JSON and only explicit `config reset --all` replaces an unparseable file. Differential normalizes mode/atomic temp. | `global-config.ts:251-265`; I5-D-13 | `i5-cfg-write` |
| I5-CFG-10 | `config reset --all --yes` writes the pinned default bytes `{"featureFlags":{},"profile":"core"}` (delivery omitted when unset). `config list --json` prints two-space JSON with default keys `featureFlags`, `profile`, `delivery` in that order followed by explicit optional keys as stored; unrelated keys are not preserved by an explicit reset. | `commands/config.ts:480-510`; `global-config.ts:11-54` | `i5-cfg-reset-bytes`, `i5-cfg-list-json` |

## 7. Init

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-INIT-01 | `init [path]` accepts `--tools`, `--language`, `--force`, `--profile`, `--no-animation`, `--copilot-cloud`/`--no-copilot-cloud`, `--scope project`; no `--json`, `--dry-run` or `--no-interactive`. Unknown flags/values fail before mutation. | `cli/index.ts:260-272` | `i5-init-flags` |
| I5-INIT-02 | Missing target directory is announced/created; a file target fails; path canonicalization and permission checks precede writes. | `cli/index.ts:275-291`; `init.ts:190-196,568-579` | `i5-init-path` |
| I5-INIT-03 | Config-only `store:` pointer repos install integrations only; a subdirectory of a pointer repo refuses; malformed pointers refuse before writes. | `init.ts:198-241` | `i5-init-pointer` |
| I5-INIT-04 | Noninteractive predicate: `--tools` given, non-TTY stdin, `CI` key present (even empty/false), or `OPEN_SPEC_INTERACTIVE=0`. | `init.ts:581-585`; `interactive.ts:24-31` | `i5-init-predicate` |
| I5-INIT-05 | Detection is project-local: detection paths, skills dirs, shared `.agents` ownership; bare `.agents`/`.github` do not detect; `.windsurf` maps to `devin`. | `available-tools.ts:28-62`; `config.ts:81-144` | `i5-init-detect` |
| I5-INIT-06 | Noninteractive no-flag/no-detection fails with `No tools detected and no --tools flag provided...`, lists valid ids and names `--tools agents`; exit 1. | `init.ts:843-851` | `i5-init-no-tools` |
| I5-INIT-07 | `--tools all` selects all skill-capable ids; `none` selects none; explicit lists are trimmed/lowercased/aliased/deduped; reserved mixing fails. | `init.ts:938-1008` | `i5-init-tools-parse` |
| I5-INIT-08 | Unknown ids fail with `Invalid tool(s): ...` plus universal hint; retired `amazon-q` fails with Kiro successor guidance. | `init.ts:982-998`; `config.ts:60-78` | `i5-init-tools-errors` |
| I5-INIT-09 | Interactive picker: searchable multi-select, page size 15, pre-selects configured always, project-detected only on first setup, and machine-agent detections via `detectAgents`; requires at least one; empty-search universal hint. | `init.ts:820-936` | `i5-init-picker` |
| I5-INIT-10 | Pinned order is none→project, explicit flag, existing project skills, `OPENSPEC_SKILLS_SCOPE`, saved config, project-only tool/cloud, then **global**. Engine rule: any resolved global (including the pinned default) is refused with `unsupported_global_scope`; omitted scope resolves project; `OPENSPEC_SKILLS_SCOPE=project` is honored, `global`/invalid refused (I5-D-03). | `init.ts:373-396` | `i5-init-scope` |
| I5-INIT-11 | Project setup creates `openspec/{specs,changes,changes/archive}` and anchors empty `specs`/`archive` with `.gitkeep`; existing anchors/populated dirs preserved. | `init.ts:1046-1083`; `openspec-root.ts:274-296` | `i5-init-structure` |
| I5-INIT-12 | Writes `.agents/skills/<skill>/SKILL.md` (+ references), `.agents/skills/.openspec-target`, per-tool relative links or copies; tools reading `.agents/skills` get no duplicate. | `shared-skill-install.ts:69-194`; `skill-links.ts` | `i5-init-skills` |
| I5-INIT-13 | `openspec/config.yaml` is created only when neither YAML config exists; existing bytes preserved. | `init.ts:1306-1332` | `i5-init-config` |
| I5-INIT-14 | `--language` only writes a new config or an identical context; invalid/control/oversized values fail before writes; differing existing context fails. | `init.ts:1246-1304` | `i5-init-language` |
| I5-INIT-15 | Copilot cloud files are opt-in with precedence flag > persisted config > existing files > prompt > skip; flag ignored with warning when Copilot unselected; opt-out removes managed files only. | `init.ts:285-350,602-652` | `i5-init-copilot` |
| I5-INIT-16 | Legacy cleanup removes generated command files, marker blocks, `openspec/AGENTS.md`, preserves user files and `openspec/project.md`; `--force`/noninteractive skip confirm; interactive decline exits 0. | `init.ts:684-735`; `legacy-cleanup.ts` | `i5-init-legacy` |
| I5-INIT-17 | Retired tools are not offered; untouched released output removed; edited files kept/reported; successor advice only when successor unconfigured. | `retired-tools.ts:42-108` | `i5-init-retired` |
| I5-INIT-18 | Output reports created/refreshed/failed tools, skill count/location, removed commands/skills, Copilot outcome, notes, config status, getting-started and restart hints; failed tools fail the command. | `init.ts:1338-1546` | `i5-init-output` |
| I5-INIT-19 | `init` calls `rememberProject` as a **silent best-effort** side effect (during setup, possibly before later failure). Reads cap at 1 MiB and accept only an array of absolute, control-character-free strings; writes keep only `{projects:[...]}` (two-space JSON + newline): raw existing entries retained as written (only the new path canonicalized), deduped, `gone` dropped, `unknown` kept, code-unit sorted; write only when the project is absent; failures swallowed and do not change the command exit. | `known-projects.ts:30-31,40-66,93-131`; `init.ts:251,352` | `i5-init-known-project` |
| I5-INIT-20 | Init output variants are pinned per scope/tool: project (`6 skills in .agents/skills/` under I5-D-03; the oracle prints 7 including the omitted router), linked tool (`... (also in .claude/skills/)`), and failure/notes lines; exact bytes captured per fixture. | `init.ts:1338-1546`; I5-D-03 | `i5-init-output-variants` |
| I5-INIT-21 | `openspec/config.yaml` includes the pinned comment block; `.openspec-target` is `<tool> own-files\n` for linked tools and `agents\n` for the universal target. | `init.ts:1306-1332`; `shared-skill-target.ts:8-38` | `i5-init-config-template` |
| I5-INIT-22 | Fresh init writes no global config. Extend-mode init applies profile migration to the global config only when the pinned conditions apply; migration runs before project setup, and a failure is reported without claiming setup success or creating new project artifacts (completed legacy cleanup may remain). | `init.ts:258`; `migration.ts:693-701` | `i5-init-profile-migration` |

## 8. Update and plan

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-UPD-01 | `update [path]` accepts `--force`, `--dry-run`, `--json`; `--json` requires `--dry-run` else empty stdout + exact stderr + exit 1. | `cli/index.ts:331-347` | `i5-upd-flags` |
| I5-UPD-02 | Without global skills, project `openspec/` is required (`No OpenSpec directory found. Run 'openspec init' first.`). Pinned update excludes the home folder only when global skills exist; because I5 ignores global skills, a home folder with `openspec/` is treated as a project (recorded under I5-D-03). | `update.ts:215-219,352-355` | `i5-upd-no-project`, `i5-upd-home-project` |
| I5-UPD-03 | No configured tools prints `No configured tools found.` + init hint. The global-skills-only return branch is unreachable under I5-D-03 and is refused/adapted, not claimed as parity (see UPD-17). | `update.ts:442-468` | `i5-upd-no-tools` (D) |
| I5-UPD-04 | Update refreshes shared skills, links/copies and `.openspec-target` for configured tools. | `update.ts:559-569`; `shared-skill-install.ts` | `i5-upd-skills` |
| I5-UPD-05 | Generated 1.x command files are deleted only when byte-equal to current/released output; edited/unreadable files are kept and reported. | `command-reconcile.ts:66-192` | `i5-upd-commands` |
| I5-UPD-06 | Released-output sweep removes only unchanged files at paths no current tool reads, when no tool failed and cleanup was not declined. | `update.ts:937-1005` | `i5-upd-sweep` |
| I5-UPD-07 | Copilot cloud files sync only when Copilot is configured and opted in; opt-out/unconfigure removes managed files; customized files preserved. | `update.ts:835-887` | `i5-upd-copilot` |
| I5-UPD-08 | One-time profile migration updates the global config only when the pinned condition applies (explicit bounded side effect); global **skill** refresh is refused under I5-D-03. Project failure does not block completed profile-config steps. | `update.ts:382`; `migration.ts:693-701` | `i5-upd-profile-migrate` |
| I5-UPD-09 | Drift detection covers version/body/reference, profile, missing/extra workflows, unlisted shared tools and command leftovers; `--force` refreshes all configured tools. | `update.ts:470-547,900-929`; `profile-sync-drift.ts` | `i5-upd-drift` |
| I5-UPD-10 | Up-to-date path prints `✓ All N tool(s) up to date (vX)`, a `  Tools: <ids>` line, a blank line, `Use --force to refresh files anyway.`, then any workflow note (the pinned fixture prints `6 more workflows`); exact bytes are captured per fixture. | `update.ts:504-528,1010-1016` | `i5-upd-noop` |
| I5-UPD-11 | Legacy cleanup auto-runs only with `--force` or proven-untouched output; noninteractive without force warns and plans no cleanup; interactive asks. | `update.ts:1292-1392` | `i5-upd-legacy` |
| I5-UPD-12 | Consent-gated moves (`.windsurf → .devin`) occur only with explicit `--tools`/`--force` or interactive consent; declining leaves files and does not claim migration. | `update.ts:1196-1254`; `migration.ts:211-216` | `i5-upd-moves` |
| I5-UPD-13 | No CLI upgrade check, self-upgrade prompt or npm execution occurs; update runs fully offline. | I5-D-01 | `i5-upd-offline` |
| I5-UPD-14 | Update notes/output beyond the no-op line (new-tool hint, profile/workflow notes, setup notes, retired cleanup) are captured per fixture; global-skill notes are absent under I5-D-03. | `update.ts:504-528,1095-1189` | `i5-upd-notes` |
| I5-PLAN-01 | `update --dry-run` uses the same plan recorder, writes nothing, prompts nothing, checks no registry and does not remember the project. | `update.ts:169-175,342-400`; `cli/index.ts:349-362` | `i5-plan-nowrite` |
| I5-PLAN-02 | Plan JSON is `{changes:[{path,action,tool}],notes:[{code,message}],failures:[{tool,error}]}`; changes deduped and sorted by the engine comparator (I5-D-09); no-op writes disappear. Differential compares entries as a set and asserts engine order. | `update-plan.ts:18-66,301-323` | `i5-plan-shape` |
| I5-PLAN-03 | Paths are project-relative POSIX; home paths render `~/...`; other absolute paths stay absolute. | `update-plan.ts:441-455` | `i5-plan-paths` |
| I5-PLAN-04 | Human plan prints no-change text or `N file(s) would change:` with aligned `action path (tool)`, then notes/failures. | `update-plan.ts:521-544` | `i5-plan-human` |
| I5-PLAN-05 | Dry-run failures are recorded in `failures`, stop planning where real update stops, and do not fail the command; real update exits 1. | `update.ts:615-622,768-779` | `i5-plan-failures` |
| I5-PLAN-06 | Notes dedupe by code; emitted codes are `global-skills`, `removed-skills`, `legacy-tool-directories`, `legacy-artifacts`; declared `edited-skills`/`left-alone-skills` are unused. | `update-plan.ts:36-42`; `update.ts:271-277` | `i5-plan-notes` |
| I5-PLAN-07 | Plan equals the real tree diff for the same state as a set (links, copies, deletions, preserved files); stable engine order is asserted separately (I5-D-09). | `update-dry-run.test.ts`; property test | `i5-plan-equality` |
| I5-PLAN-08 | A thrown `update --dry-run --json` error emits exactly one document `{changes:[],notes:[],failures:[],status:[{severity:"error",code:"update_error",...}]}` on stdout and exits 1; `--json` without `--dry-run` prints nothing to stdout, the exact stderr message and exits 1. | `cli/index.ts:343-347,440-452` | `i5-plan-json-error` |
| I5-PLAN-09 | A plan that changes global config (profile migration) lists it with tool `openspec` and a `~/...` path; content is compared against the pinned config bytes and mode normalized (I5-D-13). | `update-plan.ts:441-455`; I5-D-13 | `i5-plan-global-config` |
| I5-UPD-15 | `update` calls `rememberProject` before the project check as a silent best-effort side effect (only when the project is absent; may run before a later failure). `<globalDataDir>/projects.json` keeps only `{projects:[...]}` with raw existing entries retained as written (only the new path canonicalized), deduped, `gone` dropped, `unknown` kept and code-unit sorted; a 1 MiB read cap, control-character filter and exact two-space + newline bytes apply. Failure does not change the command exit. | `known-projects.ts:30-31,64-66,93-131`; `update.ts:211` | `i5-upd-known-project` |
| I5-UPD-16 | Profile migration writes `profile` and adds/replaces `workflows`. `getGlobalConfig()` preserves raw key order and migration replaces `workflows` in place, appending it only when absent. Default order: `featureFlags`, `profile`, `workflows`. If `delivery` is explicitly set, it stays before stored extras; if `workflows` was already stored, it keeps its stored position (e.g. `featureFlags`, `profile`, `workflows`, `defaultStore`, `telemetry`); otherwise it is appended last. `delivery` is removed when unset; extras are preserved. Applies only when the pinned condition holds; differential compares content and normalizes mode (I5-D-13). | `update.ts:382`; `migration.ts:680-705`; `global-config.ts:50-54,168-184`; I5-D-13 | `i5-upd-profile-config` |
| I5-UPD-17 | Machine-global skills are ignored: update never reads/refreshes `~/.agents/skills`, never shows the project/global scope prompt or the `Set up OpenSpec skills ... on this machine?` confirmation, and requires a project `openspec/`. With no project it fails with the pinned `No OpenSpec directory found. Run 'openspec init' first.` regardless of any global skills (I5-D-03). | `update.ts:205-252,259-340`; I5-D-03 | `i5-upd-global-ignored` (D) |

## 9. Tools, migrations and drift

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-TOOL-01 | Catalog has 87 public ids; `windsurf → devin` is the only public alias; internal installer aliases are not `--tools` ids. | `config.ts:80-170,215-224` | `i5-tool-catalog` |
| I5-TOOL-02 | `agents` is the universal target writing `.agents/skills`; errors advertise it. | `config.ts:134-144,190-207` | `i5-tool-universal` |
| I5-TOOL-03 | Per-tool output uses the installer `projectSkillsDir`; linked tools get relative links, copy fallback when links unavailable; shared readers get no duplicate. | `skill-paths.ts:63-75`; `skill-links.ts` | `i5-tool-links` |
| I5-TOOL-04 | 2.2.0 generates no root instruction files or slash commands; marker blocks exist only for legacy cleanup. | `command-surface.ts:28-39`; `config.ts:22-25` | `i5-tool-no-instructions` |
| I5-TOOL-05 | Command adapters are cleanup-only; `skills-invocable` tools are not command-reconciled. Adapter metadata and current/released content come from the pinned asset manifest. | `command-surface.ts:16-39`; assets | `i5-tool-adapters` |
| I5-MIG-01 | Legacy roots: Kimi `.kimi → .kimi-code` (no consent), Devin `.windsurf → .devin` (consent), Codex `.codex → .agents`, Antigravity `.agent → .agents` after generation. | `migration.ts:45-63` | `i5-mig-roots` |
| I5-MIG-02 | Equivalent legacy copies are dropped; divergent copies kept/reported; no moves/deletes through escaping links. | `migration.ts:102-125`; `retired-tools.ts:42-84` | `i5-mig-preserve` |
| I5-DRIFT-01 | Skill currentness is exact published text; CRLF/BOM and version frontmatter normalized; hand-edited shared SKILL.md is overwritten by update and reported. | `skill-installer.ts:14-28`; `generated-fingerprint.ts:8-49` | `i5-drift-skill` |
| I5-DRIFT-02 | Profile drift treats missing/extra workflow skills, unlisted shared tools, own-folder mismatch, legacy copies and command leftovers as drift. | `profile-sync-drift.ts:68-152` | `i5-drift-profile` |
| I5-RET-01 | `amazon-q` is retired: `--tools` fails with Kiro guidance; cleanup removes only released command/skill output and keeps edited files. | `config.ts:60-78`; `retired-tools.ts:42-108` | `i5-ret-amazonq` |
| I5-ENV-01 | Global paths honor `HOME`/`USERPROFILE`, `XDG_CONFIG_HOME` and the platform data/config defaults; project scope is the deterministic offline path. | `global-config.ts`; `skill-installer.ts:69-75` | `i5-env-paths` |
| I5-ENV-02 | `CI` key presence, `OPEN_SPEC_INTERACTIVE=0`, and non-TTY suppress prompts; `OPENSPEC_SKILLS_SCOPE=project` is honored, while `global` and invalid values are refused (I5-D-03). | `interactive.ts:24-31`; `init.ts:380-386` | `i5-env-predicate` |
| I5-ENV-03 | Windows uses copies/checked-out-link handling; macOS/Linux use relative links. Runtime only modeled (I5-D-07). | `skill-installer.ts:122-124`; `skill-links.ts:74-112` | `i5-env-platform` |
| I5-ENV-04 | `projects.json` lives at `<globalDataDir>/projects.json` (global data dir already includes `openspec`). Reads cap at 1 MiB and accept only an array of absolute, control-character-free strings. The read API returns only entries whose `openspec/` is a directory (`project`), dropping `gone` and `unknown`. Writes keep `{projects:[...]}` (two-space JSON + newline): raw entries are deduped, `gone` dropped, `unknown` kept, only the newly added path is canonicalized (existing entries stay as written), then code-unit sorted; write only when absent; failures swallowed. | `known-projects.ts:30-31,40-66,84-106,93-131`; `global-config.ts:106-130` | `i5-env-known-projects` |
| I5-ENV-05 | Mode policy: project/completion/known-project artifacts follow umask; `.code-workspace` and workset state are 0600; global config is atomic 0600 (I5-D-13). Differential compares modes except the declared config divergence. | production mode table; I5-D-13 | `i5-env-modes` |
| I5-ENV-06 | Any resolved global skill scope (`--scope global`, `OPENSPEC_SKILLS_SCOPE=global`, saved `skillsScope:global`, or the pinned default) is refused with `unsupported_global_scope` before mutation; omitted scope is project. | I5-D-03; `init.ts:373-396` | `i5-env-global-scope` |

## 10. Interactive store/workset and open

The interactive predicate is `!json && stdin.isTTY && OPEN_SPEC_INTERACTIVE != "0" && !('CI' in env)`; **presence** of `CI` disables prompts even when empty or `false`. Only stdin TTY is checked; stdout may be redirected. Store/workset groups do not register `--no-interactive`.

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-TTY-01 | Interactive predicate as above; non-TTY/JSON never prompts and keeps the accepted I4 errors. | `utils/interactive.ts:20-31` | `i5-tty-predicate` |
| I5-TTY-02 | `store setup` prompts `Store name` when omitted and `Where should this store live?` (default `~/openspec/<id>`, editable) when `--path` is absent; both prompts require a value; path validation happens in `prepareStoreSetup` after the prompt. | `store.ts:222-250,258-283` | `i5-tty-store-setup-input` |
| I5-TTY-03 | Store setup validates id/remote/path/nesting/pointer/metadata/root/registry before the confirmation; no Git/remote prompt and no mutation before acceptance. | `store.ts:292-331`; `operations.ts:459-546` | `i5-tty-store-setup-preflight` |
| I5-TTY-04 | Store setup confirmation prints the exact summary (`Store`, `Location`, `Git: initialized/not initialized`) and `Create this store? (Y/n)` default **yes**; decline is `store_setup_cancelled`, exit 1, no writes; Ctrl-C prints `Cancelled.`, exit 130. | `store.ts:302-331`; `shared-output.ts:47-59` | `i5-tty-store-setup-confirm` |
| I5-TTY-05 | Store register has no path prompt; conversion prompts only when metadata is absent, with the error text `Turn this OpenSpec root into store '<id>'?`, default **no**, `--yes` bypass. Decline is `store_register_cancelled`, exit 1; accept creates metadata + registry only, never Git/commit. | `store.ts:365-389,547-562`; `operations.ts:791-855` | `i5-tty-store-register` |
| I5-TTY-06 | Store remove confirms only after the id is registered: `Delete local store folder <path>?`, default **no**; decline `store_remove_cancelled`, exit 1; `--yes` bypasses confirmation but not metadata/nested-store safety; registry removal precedes file deletion. | `store.ts:333-363`; `operations.ts:906-1048` | `i5-tty-store-remove` |
| I5-TTY-07 | Workset create wizard: `[1/3]` name (required/kebab), `[2/3]` members (`Folder path:`, first default `.`, add/finish, label only when basename invalid/colliding), `[3/3]` tool (`Open with:`, available only). Empty first member is mandatory; duplicate labels rejected, duplicate paths allowed. | `workset-prompts.ts:34-150`; `workset-input.ts:37-73` | `i5-tty-workset-create` |
| I5-TTY-08 | Interactive `--tool` is checked only as *known*, not *enabled*; a disabled CLI-agent tool can be saved via the wizard even though the noninteractive flag path refuses it. Reproduce this quirk for parity (I5-D-10) or record the divergence explicitly. | `workset-prompts.ts:63-65`; `workset.ts:288-294` | `i5-tty-tool-asymmetry` |
| I5-TTY-09 | Workset save happens under the lock with **no pre-save confirmation** and before the open-now prompt; duplicate names are detected only at save (`workset_exists`); success prints `Saved workset '<name>' (<n> member(s)) to your machine.` | `workset.ts:220-230`; `worksets.ts:299-312` | `i5-tty-workset-save` |
| I5-TTY-10 | After save, `Open it now in <label>?` (default yes) appears only when a tool is saved; decline prints the open hint and exits 0; Ctrl-C at this prompt is treated as decline and keeps the workset saved. | `workset.ts:232-254`; `workset-prompts.ts:165-171` | `i5-tty-open-now` |
| I5-TTY-11 | Workset remove confirmation prints the name and member rows plus `Remove workset '<name>'? (member folders are never touched)`, default no; decline `workset_remove_cancelled`, exit 1; `--yes` bypasses; JSON without `--yes` refuses. | `workset.ts:505-539`; `workset-prompts.ts:173-188` | `i5-tty-workset-remove` |
| I5-TTY-12 | Prompt content/order/defaults/validation match the matrix; ANSI/cursor/redraw/spinner rendering is not byte-identical (I5-D-05). | prompts | `i5-tty-content` |
| I5-OPEN-01 | `workset open` has no JSON mode: `--json` fails with `workset_open_json_unsupported`, one JSON status document, exit 1, before reading or regenerating. | `workset.ts:338-347` | `i5-open-json-refused` |
| I5-OPEN-02 | Under the lock: load the workset, check members, partition surviving/skipped, fail `workset_no_members_available` if none survive, regenerate the workspace file for survivors only, then release the lock before prompts/spawn. | `workset.ts:351-388` | `i5-open-regenerate` |
| I5-OPEN-03 | Each skipped member prints `Skipped '<name>' (<path> is not available).`; `Using '<name>' (<path>) as the primary for this open.` prints **only when the first saved member is not the first survivor**. The primary is the first surviving member in saved order. | `workset.ts:390-400` | `i5-open-skip`, `i5-open-skip-first`, `i5-open-skip-later` |
| I5-OPEN-04 | Opener table = built-ins (`code`, `cursor`, `claude`, `codex`) merged with global `openers`; strict schema; CLI-agent styles (`attach-dirs`) are disabled unless `OPENSPEC_ENABLE_CLI_AGENT_OPENERS=1`. | `openers.ts:35-176` | `i5-open-table` |
| I5-OPEN-05 | Tool precedence: `--tool` > saved tool > interactive selection. No default opener: noninteractive with no saved tool is `workset_tool_required`; a saved unavailable tool fails rather than falling back or prompting. | `workset.ts:404-441` | `i5-open-select` |
| I5-OPEN-06 | Launch argv: workspace-file = `<command> <args...> <absolute .code-workspace>`; attach-dirs = `<command> <args...> <attachFlag> <member>` per surviving member; cwd = first survivor; inherited env; `stdio` inherited; `shell:false`. | `openers.ts:333-372`; `workset.ts:149-153` | `i5-open-argv` |
| I5-OPEN-07 | Terminal handoff: status line before spawn; parent survives SIGINT/SIGTERM while the child receives them (handler must reset on exec or use process-group behavior, not an inherited `SIG_IGN`); child exit code propagates, signal death maps to 128+n (SIGINT 130, SIGTERM 143), unknown signal 129, no error banner for nonzero child exit. | `workset.ts:161-190,449-483` | `i5-open-handoff`, `i5-open-signal-child` |
| I5-OPEN-08 | `.code-workspace` is `<globalDataDir>/worksets/<name>.code-workspace`, exact two-space JSON `{folders:[{name,path}]}` + newline, surviving members in saved order, absolute paths, atomic replace with mode 0600; the whole file is overwritten on every open (no key preservation). | `worksets.ts:63-82,388-403`; `file-state.ts:65,109-130` | `i5-open-workspace` |
| I5-OPEN-09 | Launch failure is `workset_launch_failed` with an installed-alternative fix when available, exit 1; after preparation, failures print the manual fallback (workspace path + members); missing workset/all-missing/JSON refusal do not. | `workset.ts:136-145,462-501` | `i5-open-errors` |
| I5-OPEN-10 | Member folders are never written; the generated workspace and state are the only files touched. `workset remove` deletes the generated file tolerantly (`force:true`). | `worksets.ts:345-357` | `i5-open-write-boundary` |
| I5-OPEN-11 | The I4 `unsupported_workset_open` refusal is replaced only by this implementation; no silent fallback to another tool and no fake launch receipt. | I4-D-02 | `i5-open-refusal-retired` |

## 11a. Human output goldens

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-HUMAN-01 | `view` footer is the literal `Use openspec list --changes or openspec list --specs for detailed views`; section headers, rules, workflow prefix and summary lines are captured byte-for-byte. | `view.ts:18-88` | `i5-human-view` |
| I5-HUMAN-02 | `init` output variants (project/linked-tool/failure/notes) and skill-location phrasing are captured per fixture and match channels/exits. | `init.ts:1338-1546` | `i5-human-init` |
| I5-HUMAN-03 | `update` no-op output includes `✓ All N tool(s) up to date (vX)`, `  Tools: <ids>`, `Use --force to refresh files anyway.` and workflow notes; exact bytes per fixture. | `update.ts:504-528,1010-1016` | `i5-human-update` |
| I5-HUMAN-04 | `config` human output (list annotations, set/unset messages, reset confirmation/cancel) and JSON key order are captured exactly. | `commands/config.ts:344-510` | `i5-human-config` |
| I5-HUMAN-05 | Completion install/uninstall success/instruction/failure lines are captured; the Node first-install debug line is omitted and normalized (I5-D-15); OS-specific Node text is modeled only. | `completion.ts:124-260`; installers; I5-D-15 | `i5-human-completion` |
| I5-HUMAN-06 | Compat `version`/`version --json` human/JSON lines and native `pentapro --version` are captured; install classification is normalized per I5-D-12. | `version-check.ts:719-740`; I5-D-12 | `i5-human-version` |

## 11. Binding, errors and divergences

| ID | Contract | Source anchor | Evidence |
|---|---|---|---|
| I5-BOUND-01 | Native I1 commands and accepted I2–I4 item/root/store/workset behavior are unchanged except the I4-D-01/02 refusals explicitly replaced by I5-R25/I5-OPEN-11; the facade remains opt-in. | I1–I4 contracts | `i5-bound-regression` |
| I5-BOUND-02 | No new native reinterpretation of `openspec/`; compat-only commands stay under `pentapro compat openspec ...`. | ENG-012 | `i5-bound-facade` |
| I5-BOUND-03 | No telemetry, anonymous id, completion tip, model call, background service or implicit network in any I5 path. | I5-D-04 | `i5-bound-offline` |
| I5-BOUND-04 | Deferred/unknown surfaces (`feedback`, hidden `experimental`, OPSX, full schema CRUD, global scope, network install/check) fail with explicit diagnostics, never fake success. | I5-D-01..08 | `i5-bound-refusals` |
| I5-ERR-01 | JSON commands emit one document; failures keep the command null-shape plus `status:[diag]`; human errors use `Error:`/`Fix:`; exits 0/1/2 per contract. | I4 output contract | `i5-err-envelopes` |
| I5-ERR-02 | Diagnostics are `{severity,code,message,target?,fix?}`; I5 codes include `unsupported_interactive_mode`, `unsupported_global_scope`, `install_requires_network`, `unsupported_editor_launch`, `unsupported_workset_open` (only until I5-OPEN lands), and command-specific plan/update/config errors. | matrix | `i5-err-codes` |

## Intentional divergences and deferred surfaces

| ID | Divergence / deferral | Reason | Owner |
|---|---|---|---|
| I5-D-01 | No networked `version --check`/self-upgrade; returns `disabled`, exit 0. | Offline-first engine; distribution behavior. | I9 |
| I5-D-02 | `install [version]` refuses with `install_requires_network` before side effects. | No checked offline installation path. | I9 |
| I5-D-03 | Project skill scope only. Any resolved global scope (`--scope global`, `OPENSPEC_SKILLS_SCOPE=global`, saved `skillsScope:global`, or the pinned default) is refused with `unsupported_global_scope`; omitted scope defaults to project; update ignores global skills, shows no scope prompt and requires a project; router skill is omitted from project sets. | Home-wide writes, locks and host paths are safety-sensitive. | I9 |
| I5-D-04 | No telemetry, anonymous id, completion tip or `completionTipSeen` write. | No implicit global state/network. | I9 |
| I5-D-05 | Prompt/ANSI/spinner rendering is content-equivalent, not byte-identical. | Cross-runtime terminal rendering. | I5 |
| I5-D-06 | `config edit` refuses with `unsupported_editor_launch`. | Host editor spawn not required for parity. | I9 |
| I5-D-07 | Windows/macOS runtime modeled, not executed. | No cross-platform runner. | I9 |
| I5-D-08 | `feedback`, hidden `experimental`, OPSX, full schema CRUD and unnamed commands remain outside I5. | Not in ENG-011/007 or I4 deferrals. | I6–I9 |
| I5-D-09 | Deterministic comparator: case-insensitive primary, codepoint tie-break; differential normalizes **plan JSON array order only** and asserts engine order separately; view text/order is not normalized. Non-ASCII locale/readdir order not claimed. | Node `localeCompare`/ICU is not portable. | I5 |
| I5-D-10 | Interactive `workset create --tool` keeps the known-only check; the noninteractive path keeps the enabled check. | Reproduces the pinned asymmetry for parity. | I5 (recorded) |
| I5-D-11 | Completions are engine-native: `pentapro`-targeted scripts with a `compat openspec` subtree, engine file names/targets and no byte-equality claim against the single-command oracle; command/flag coverage follows the pinned registry. | Shell `complete`/`compdef` registers a command name, not a multi-word invocation; no `openspec` binary exists. | I5 (recorded) |
| I5-D-12 | Compat `version` maps the engine binary to `standalone`/null package manager while reporting target `2.2.0`; native `--version` stays `0.1.0`. | The engine is a standalone Rust binary. | I5 (recorded) |
| I5-D-13 | Global config writes are atomic 0600 when created, preserving unknown keys; content/key order match the pinned JSON; differential normalizes config mode/atomic temp files. | ENG-027 safety; pinned writer is plain umask. | I5 (recorded) |
| I5-D-14 | No `openspec` binary/shim is installed. Pinned skill instructions still invoke `openspec` and are **not executable through the engine** until the user aliases `openspec='pentapro compat openspec'`; the view footer keeps the literal name as text. Completion scripts are engine-native; I9 may add a shim. | Installing a second executable is a host/distribution decision outside I5. | I9 |
| I5-D-15 | The Node first-install `console.debug` ENOENT line is omitted; completion first-install stdout contains only success/instructions; differential normalizes the line. | Node-specific diagnostic noise. | I5 (recorded) |

## Oracle capture backlog (must run before acceptance)

1. View: empty, mixed, active ordering, workflow states/warnings, specs counts/sort, store/declared/global roots, failures, color/no-color.
2. Completion: four generated scripts byte capture; shell detection matrix; install/uninstall per shell (OMZ, ZDOTDIR, PROFILE, no-auto-config, permissions, markers, backups, round-trips); `__complete` types/data/errors.
3. Version/install: human/JSON, install classification fixtures, disabled check, invalid install versions, no-network assertions.
4. Config/profile: path/list/get/set/unset/reset/profile, types/unknown keys, invalid config, confirmation.
5. Init/update: tool detection/catalog, all/none/ids/aliases/retired, structure/config/language/Copilot, skills/links/target, legacy/migrations, dry-run/JSON, plan equality, no-op/force, failures.
6. Interactive: PTY store/workset prompt sequences and cancel/decline; workset open with fake editors/agents; `.code-workspace` content/path; failure cases.
7. Security: symlink escapes, non-regular managed paths, traversal tool ids, injection-shaped shell names, read-only targets, half markers.
8. Regression: I1–I4 suites and differential families, native/facade isolation.

Normalization is limited to the two temporary roots, absolute temp paths in messages, binary identity lines, durations, ANSI/spinner bytes, backup timestamps, the version install classification (I5-D-12), global-config mode/atomic temp files (I5-D-13), the first-install Node debug line (I5-D-15), plan JSON array order (I5-D-09) and declared parser/library-detail text. Completion scripts are targeted engine-native tests, not oracle-text comparisons (I5-D-11). Channels, exits, JSON keys, YAML bytes, asset bytes, `.openspec-target`, `.code-workspace` and untouched trees are never normalized away.

## Source map

| Area | Pinned files |
|---|---|
| View | `src/cli/index.ts` view; `src/core/view.ts`; `src/utils/spec-discovery.ts`; `src/utils/task-progress.ts`; `src/core/artifact-graph/*`; `src/core/schemas/*` |
| Completions | `src/commands/completion.ts`; `src/core/completions/*`; `src/utils/shell-detection.ts`; `src/core/completion-tip.ts` |
| Version/install | `src/core/version-check.ts`; `src/commands/install-standalone.ts` |
| Config/profile | `src/cli/commands/config.ts`; `src/commands/config.ts`; `src/core/global-config.ts`; `src/core/profiles.ts`; `src/core/profile-sync-drift.ts` |
| Init/update | `src/cli/index.ts` init/update; `src/core/init.ts`; `src/core/update.ts`; `src/core/update-plan.ts`; `src/core/available-tools.ts`; `src/core/config.ts`; `src/core/migration.ts`; `src/core/retired-tools.ts`; `src/core/shared/*`; `src/core/legacy-cleanup.ts` |
| Interactive/open | `src/commands/workset.ts`; `workset-input.ts`; `workset-prompts.ts`; `src/commands/store.ts`; `src/core/worksets.ts`; `src/core/openers.ts` |
| Upstream tests | `test/core/view.test.ts`; `test/core/completions/*`; `test/commands/completion.test.ts`; `test/core/version-check.test.ts`; `test/commands/install-standalone.test.ts`; `test/core/init.test.ts`; `test/core/update*.test.ts`; `test/core/available-tools.test.ts`; `test/core/profiles.test.ts`; `test/cli-e2e/*` |
