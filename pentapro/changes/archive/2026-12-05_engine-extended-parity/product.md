# PRODUCT — I5 extended parity and interactive integrations

## Intent

Complete the remaining noninteractive and interactive surfaces of the pinned OpenSpec 2.2.0 baseline (`f1cd852f4edce22b8df9548a4df889172ca8ff25`) that belong to I5, and close the surfaces I4 deferred: the static `view` dashboard, shell completions and the hidden completion resolver, local version reporting, explicit network refusals where the engine is offline-first, global config/profile operations, skills-only `init`/`update` integrations with the supported-tools catalog, interactive store/workset prompts, and real `workset open`/`.code-workspace` generation.

The product goal is **ENG-011 plus ENG-007 and the I4-deferred interactive rows**, not "all OpenSpec parity". ENG-006 (full command inventory) and ENG-012 (opt-in facade) remain cross-cutting obligations: the facade stays opt-in under `pentapro compat openspec ...`, and native `pentapro` defaults never reinterpret `openspec/` files. In this change, a **tool** in `init`/`update` means an entry in the 87-id integration catalog; an **opener** in `workset open` means an entry in the smaller launch table (`code`, `cursor`, `claude`, `codex` plus global overrides). The two catalogs are separate.

Term mapping:

| Term | I5 disposition |
|---|---|
| ENG-011 shell completions | Engine-native scripts for `pentapro` (native + `compat openspec` tree), install/uninstall and `__complete`; no byte-equality with the single-command oracle scripts (I5-D-11); first-run tip declined (I5-D-04). |
| ENG-011 interactive views/prompts | `view` is a **static dashboard** at the pinned baseline, not a TUI; store/workset prompts and `workset open` are implemented. |
| ENG-011 profiles | Global config profile selection, workflow set derivation, drift detection and `config profile`; router only exists for global skill sets and is not installed for project skills (I5-D-03). |
| ENG-011 version/update/install | Local version report implemented; registry check, self-upgrade and standalone download are explicit refusals (I5-D-01/I5-D-02). |
| ENG-011 supported integrations catalog | 87-tool skills catalog, public `windsurf` alias, retired `amazon-q` error, project-scoped Agent Skills installation. |
| ENG-007 init/update integrations | Implemented as the 2.2.0 skills-only integration surface: no per-tool instruction files or slash commands are generated. |
| ENG-006 command inventory | Only the commands named in this change enter I5; other pinned commands keep their I6–I9 owners. |
| ENG-009 residual | The bounded read-only schema/artifact-status subset used by `view`/`__complete schemas` is in I5; full schema CRUD/status/instructions/templates stay with I6. |
| ENG-012 facade | Preserved; no native reinterpretation. |
| I4-D-01 TTY prompts | Interactive store setup/register/remove and workset composition prompts implemented. |
| I4-D-02 `workset open` | Real opener selection/spawn and `.code-workspace` generation implemented, with recorded host divergences. |

## Users and journeys

- **Developer inspecting a project.** Runs `pentapro compat openspec view` and gets the pinned one-shot dashboard: summary counts, draft/active/completed changes, workflow states and specification requirement counts. No TTY is required; piped output is plain text.
- **Shell user.** Generates an engine-native completion script for their shell, installs it with the engine targets/markers/backups, and relies on tab completion for commands, flags, change ids, spec ids and schemas across the native and compat command tree.
- **Developer checking versions.** Runs `version` or `version --json` locally with no network. When they ask for `--check`, the engine reports the pinned `disabled` status instead of contacting a registry; `install` refuses before any download or write.
- **Developer configuring profiles.** Reads and edits global config, selects `core`/`custom` workflows, and sees drift/diagnostics through `config list`, `config profile` and `update` notes.
- **Developer initializing/updating a project.** Noninteractive `init --tools ... --scope project` creates the OpenSpec structure and project-scoped Agent Skills for the selected tools; `update` reconciles skills, links, legacy artifacts and retired-tool output; `update --dry-run --json` emits the deterministic plan without writes or network.
- **Interactive developer.** Store setup/register/remove and workset creation use the pinned prompt content and validation when a TTY is present; `workset open` launches the chosen editor/agent and writes a `.code-workspace` when required.

## In-scope contract

The normative behavior table is [oracle-matrix.md](oracle-matrix.md). These requirements bind the increment:

### View

- **I5-R1** `view` accepts no positional arguments and only `--store`, hidden `--store-path` and global `--no-color`/`-h/--help`; `--json` and extra arguments follow the pinned Commander error channel/exit 1 (not the adapter's exit 2). Root resolution uses the I4 resolver including store banners. `--store-path` keeps its pinned refusal.
- **I5-R2** `view` is a one-shot stdout document, never a TUI: fixed title/rules, Summary, optional Draft/Active/Completed/Specifications sections, fixed 20-cell progress bars, workflow states and footer. No stdin, alternate screen, keys, resize, search, refresh or JSON.
- **I5-R3** Data rules match the matrix: change classification by task count (dot directories **are** included), active ordering by completion then name, spec discovery/count/sort, archive exclusion, control-character sanitization, empty-project output and failure channels/exits.
- **I5-R4** Human stdout is uncolored when piped; `--no-color` disables ANSI; `NO_COLOR`-only behavior is not claimed. Color is normalized in differential evidence; text, spacing, ordering and exits are not.

### Completions

- **I5-R5** `completion generate [shell]` emits **engine-native** scripts for `pentapro` that understand the native command tree and the `compat openspec` subtree. Commands, flags and value providers follow the pinned 2.2.0 registry (including `ls` aliases and dynamic ids); hidden commands remain hidden. Script bytes are not claimed equal to the single-command oracle (I5-D-11). Shell detection order, supported shells and unsupported-shell errors are pinned.
- **I5-R6** `completion install [shell] [--verbose]` and `completion uninstall [shell] [-y/--yes]` use engine-native targets/file names and rc/profile marker blocks, with backups, idempotency, permission checks, messages, streams and exits defined by the matrix. They do not overwrite unrelated shell content and never restore backups automatically. `OPENSPEC_NO_AUTO_CONFIG=1` disables bash/zsh rc configuration where upstream applies it.
- **I5-R7** Hidden `__complete <type>` emits the pinned TSV for `changes`, `specs`, `schemas` and `archived-changes`, is case-insensitive, uses cwd (no root walk), exits 1 for invalid types with no output, and suppresses telemetry/tip. Generated scripts invoke it through the engine command path.
- **I5-R8** The first-run completion tip and its global `completionTipSeen` write are **not implemented** (I5-D-04): no implicit global state, no stderr nudge.

### Version and install

- **I5-R9** Under the compat facade, `version` and `version --json` report the pinned OpenSpec target version (`2.2.0`) and an install classification mapped to the engine binary (`scope:"standalone"`, `packageManager:null`, `location` = binary directory when resolvable; I5-D-12); key order and human lines match the matrix. Native `pentapro --version` keeps the engine version (`0.1.0`). Generated skill text is the pinned asset bytes and must not embed the engine version; installed `SKILL.md` frontmatter matches the captured asset (`metadata.version: "1.0"`, no `generatedBy`). Completion scripts are engine-native generated (I5-D-11) and must not embed the engine version either.
- **I5-R10** `version --check` never performs a network request in I5. It returns the pinned `disabled` status and human "Update check disabled." with exit 0; `offline` is not fabricated. Networked checks and self-upgrade are I5-D-01, owned by I9.
- **I5-R11** `install [version]` validates the positional version shape exactly, then refuses with `install_requires_network` before any download, subprocess or write; the fix names package-manager/offline-mirror alternatives. Standalone installation is I5-D-02, owned by I9.

### Config and profiles

- **I5-R12** `config path`, `config list [--json]`, `config get <key>`, `config set <key> <value> [--string] [--allow-unknown]`, `config unset <key>`, `config reset --all [-y/--yes]` and `config profile [core]` implement the pinned global-config semantics, defaults, coercion, unknown-key policy, confirmation behavior, output and exits. `config profile` accepts only the `core` preset; `custom` is a profile value configured interactively, not a preset. `--scope` accepts only `global`; other scopes fail.
- **I5-R13** Profile derivation matches the pinned core/custom workflow sets, `sync` insertion before archive, store `profile`/`workflows`/`delivery` placement and drift diagnostics. `delivery` is read for compatibility and ignored for installation. The router skill is appended only for global skill sets; project installs do not include it (I5-D-03).
- **I5-R14** `config edit` is refused with `unsupported_editor_launch` (I5-D-06) because it launches a host editor; users can edit the path printed by `config path`.

### Init and update integrations

- **I5-R15** `init [path]` implements the pinned noninteractive surface: `--tools`, `--language`, `--force`, `--profile`, `--no-animation`, `--copilot-cloud`/`--no-copilot-cloud` and `--scope project`; unknown flags/values fail before mutation. A missing target directory is announced and created; a file target fails. Any resolved global skill scope (explicit flag, env, saved config or default) is refused with `unsupported_global_scope` before mutation (I5-D-03); the engine default when scope is omitted is **project**.
- **I5-R16** Tool detection, `--tools all|none|ids`, aliases, retired `amazon-q`, deduplication, invalid-id errors, no-detection errors and the universal `agents` fallback match the matrix.
- **I5-R17** Project setup creates only the pinned structure, `.gitkeep` anchors when empty, `.agents/skills/<skill>/**` from pinned assets, `.agents/skills/.openspec-target`, relative per-tool links (or copies where links are unavailable), and `openspec/config.yaml` only when neither YAML config exists; existing config and user bytes are preserved. `--language` writes only a new config or an identical context.
- **I5-R18** Interactive `init` uses the pinned prompt content/pre-selection/validation when a TTY is present (I5-D-05 records rendering divergence); noninteractive mode is inferred from `--tools`, TTY, `CI` presence, `OPEN_SPEC_INTERACTIVE=0` and stdin. `OPENSPEC_SKILLS_SCOPE=project` is honored; `global` and invalid values are refused; saved `skillsScope` is read with the same rule.
- **I5-R19** Copilot cloud files are opt-in/opt-out with the pinned precedence and preservation rules; legacy cleanup, retired-tool cleanup, marker-block removal, `openspec/AGENTS.md` deletion and `openspec/project.md` preservation match the matrix.
- **I5-R20** `update [path] [--force] [--dry-run] [--json]` reconciles the shared skill set, per-tool links/copies, `.openspec-target`, generated legacy command files, released-output cleanup, Copilot files, profile migration and drift notes. `--json` requires `--dry-run`; a dry run writes nothing, prompts nothing and performs no registry check. Init/update record the project in `<globalDataDir>/projects.json` as a silent best-effort side effect. Profile migration updates the global config only on extend-mode init or update when the pinned conditions apply; fresh init does not write global config. No global skill tree is written.
- **I5-R21** The dry-run plan equals the real update effect for the same state: `{changes,notes,failures}`, deduplicated changes, project-relative POSIX paths (home as `~/...`), emitted note codes and failure semantics match the matrix. Ordering follows the engine comparator in I5-D-09; differential compares plan entries as a set plus stable engine order. Real update exits 1 on tool failures; dry run reports them and exits 0.
- **I5-R22** The supported-tools catalog is the pinned 87 ids with the `windsurf → devin` public alias, the internal installer alias map, the `agents` universal target, and the per-tool project skill directories. No per-tool instruction files or slash commands are generated at 2.2.0; command adapters exist only for legacy cleanup, using captured adapter/command assets.

### Interactive store/workset and open

- **I5-R23** Store setup/register/remove use the pinned prompt sequence, defaults, validation, TTY predicate and cancel/decline behavior: declines exit 1, Ctrl-C exits 130, and no store mutation occurs before acceptance. Workset create saves under the lock **without a pre-save confirmation**; a later `Open it now` decline prints the hint and exits 0, and Ctrl-C there counts as decline while keeping the save. Noninteractive/`--json` store/workset behavior stays exactly as accepted in I4. Prompt rendering is not byte-identical (I5-D-05).
- **I5-R24** `workset open <name> [--tool <id>]` rejects `--json`, resolves the opener table (built-ins + global `openers`, CLI-agent gate), uses `--tool` > saved tool > interactive selection with **no default opener**, launches the editor/agent with the pinned argv/environment/cwd, performs terminal handoff, and regenerates the `.code-workspace` with the pinned path/content/mode. Missing members are skipped with primary reassignment; noninteractive open with a saved tool launches without prompting; failures are explicit, print the manual fallback after preparation, and never fake a launch.
- **I5-R25** The accepted I4 `workset open` refusal is replaced only by the real implementation in this change; until the slice lands, the refusal remains and is not reported as success.

### Compatibility, ordering and preservation

- **I5-R26** Native I1 commands, accepted I2–I4 item behavior, root/store/workset state, YAML schemas and the `pentapro compat openspec ...` facade remain unchanged, except the I4-D-01/02 refusals explicitly replaced here. No new native reinterpretation of `openspec/` files.
- **I5-R27** Project mutations stay within the selected root. The only global writes are: `<globalDataDir>/projects.json`, a silent best-effort known-project record (not preflighted or reportable; failures swallowed); profile-migration updates to the global config only on extend-mode init/update under the pinned conditions; the explicit `config`/completion install targets; and the global `.code-workspace` directory. Config/completion/workspace writes are preflighted, bounded and reportable; unrelated home content is preserved. Symlinked managed paths are refused as accepted in I4.
- **I5-R28** `view` and `__complete schemas` use a bounded read-only schema/artifact-status subset: resolve the built-in `spec-driven` schema and project/user schemas, parse artifact declaration order/requires/generates/tracks/skip semantics, and report the pinned workflow states and warnings. Full schema CRUD and the general schema command surface remain outside I5 and are owned by I6.
- **I5-R29** Ordering is deterministic: change names and plan paths use the engine comparator (case-insensitive primary, codepoint tie-break; I5-D-09). Spec discovery keeps code-point id order and the stable count-descending display sort. Differential normalizes **plan JSON array order only**; view text/order is not normalized. Non-ASCII locale collation and readdir order are not claimed.

## Proposed divergences and deferrals (developer approval required)

| ID | Proposal | Rationale | Owner |
|---|---|---|---|
| I5-D-01 | `version --check` performs no network request; returns `disabled` + "Update check disabled." with exit 0; no self-upgrade. | Offline-first engine; registry/self-upgrade is distribution behavior. | I9 |
| I5-D-02 | `install [version]` validates then refuses with `install_requires_network`; no download/subprocess/write. | No checked offline install path; integrity depends on network TLS+SHA256. | I9 |
| I5-D-03 | Project skill scope only. Any resolved global scope (explicit `--scope global`, `OPENSPEC_SKILLS_SCOPE=global`, saved `skillsScope:global`, or the pinned default) is refused with `unsupported_global_scope`; omitted scope defaults to project. Update ignores machine-global skills, shows no project/global scope prompt or global-setup confirmation, and requires a project `openspec/`; a missing project uses the pinned `No OpenSpec directory found...` message. Router skill is not installed for project sets. | Home-wide writes, locks and per-host global paths are safety-sensitive. | I9 |
| I5-D-04 | No telemetry, anonymous id, completion tip or `completionTipSeen` write. | No implicit global state/network. | I9 |
| I5-D-05 | Prompt rendering is functional and content-equivalent, not byte-identical to `@inquirer`/`ora`/chalk; PTY evidence is targeted, not differential text. Non-TTY output is exact. | Cross-runtime terminal rendering; oracle uses searchable multi-select. | I5 |
| I5-D-06 | `config edit` refuses with `unsupported_editor_launch`; `config path` prints the editable file. | Host editor spawning is not required for parity. | I9 (restoration/review) |
| I5-D-07 | Windows/macOS runtime behavior is unit-modeled, not executed; Linux is the oracle. | No cross-platform runner in I5. | I9 |
| I5-D-08 | `feedback`, hidden `experimental`, OPSX, `context`, root `doctor`, references, archive/apply and commands not named here remain unknown/refused; full schema CRUD/status/instructions/templates are owned by I6, and the remaining named surfaces by I6–I9. | Outside ENG-011/ENG-007 and the I4 deferrals. | I6–I9 |
| I5-D-09 | Deterministic ordering comparator: case-insensitive primary, codepoint tie-break; plan JSON array order normalized in differential evidence, view text/order not normalized. | Node `localeCompare`/ICU is not portable; engine needs deterministic output. | I5 |
| I5-D-10 | Interactive `workset create --tool` keeps the pinned known-only check (a disabled CLI-agent tool can be saved via the wizard); the noninteractive path keeps the enabled check. | Reproduces an upstream asymmetry for parity. | I5 (recorded) |
| I5-D-11 | Completions are engine-native: `pentapro`-targeted scripts with a `compat openspec` subtree, engine file names/targets and no byte-equality claim against the single-command oracle. Command/flag coverage and resolver behavior follow the pinned registry. | The shell `complete`/`compdef` model registers a command name, not a multi-word invocation; no `openspec` binary exists. | I5 (recorded) |
| I5-D-12 | Compat `version` maps the engine binary to `standalone`/null package manager while reporting target `2.2.0`; native `--version` stays `0.1.0`. Differential normalizes the install block/human parenthetical for the oracle's `source` classification. | The engine is a standalone Rust binary. | I5 (recorded) |
| I5-D-13 | Global config writes are atomic (same-directory temp + rename) and created with mode 0600, preserving unknown keys; content/key order match the pinned JSON. Differential normalizes config mode/atomic temp files. | ENG-027 safety; the pinned writer is a plain umask write. | I5 (recorded) |
| I5-D-14 | No `openspec` binary/shim is installed. Pinned skill instructions invoke `openspec` and are not executable through the engine until the user aliases it; the view footer keeps the literal name as text. Completion scripts are engine-native. I9 may add a shim. | Installing a second executable is a host/distribution decision outside I5. | I9 |
| I5-D-15 | The Node first-install `console.debug` ENOENT line is omitted; completion first-install stdout contains only success/instructions. Differential normalizes the debug line. | Node-specific diagnostic noise; engine behavior and messages remain explicit. | I5 (recorded) |

## Output and status contract

- JSON success: one object on stdout, two-space indented, trailing newline, no ANSI, documented key order. JSON failure: the command's null-shape payload plus `status:[diagnostic...]`, exit 1.
- Human output: pinned lines per command on the pinned channel (stdout for results, stderr for errors/banners/warnings); `~` substitution where upstream applies it.
- Exit codes: 0 success; 1 operational/validation/resolution failure and **pinned Commander errors for implemented I5 commands** (unknown/extra options, e.g. `view --json`); 2 only for adapter-level unsupported command groups/syntax that the facade cannot route. Matrix rows name which class applies.
- Diagnostics: `{severity,code,message,target?,fix?}`; the matrix owns the code list.
- No progress spinner or ANSI in JSON; no implicit prompt in noninteractive/JSON runs.

## Non-goals

- Registry update checks, self-upgrade, standalone download/install, release publication (I5-D-01/02).
- Machine-global skills (`--scope global`), telemetry, completion tip (I5-D-03/04).
- Full TUI navigation/refresh; the pinned `view` is static.
- Commands not named in this change: `feedback`, `experimental`, `context`, root `doctor`, references, archive/apply, bulk validation, OPSX, full schema CRUD and unknown future surfaces.
- Merge, release, deployment, version 1.0 claims.

## Acceptance outcomes

1. `view` on a mixed project matches the pinned dashboard text/ordering/exits, including empty, malformed workflow, dot-directory changes and store-selected roots.
2. Engine-native completion scripts cover the native + `compat openspec` command tree; install/uninstall is idempotent and preserves rc/profile bytes outside the managed block; `__complete` matches TSV and exits. Byte-equality with the oracle's single-command scripts is not claimed.
3. Compat `version`/`version --json` match the target/standalone mapping locally; native `--version` stays the engine version; `--check` returns `disabled` with no network; `install` refuses before side effects.
4. `config`/profile operations match the global-config contract, including reset confirmation, non-scalar `get`, and drift notes.
5. Noninteractive `init`/`update` create/reconcile exactly the pinned tree, preserve user bytes, detect drift, and produce a dry-run plan equal to the real effect as a set plus stable engine order; `projects.json` is a silent best-effort write, and profile-config migration occurs only on extend-mode init/update under the pinned conditions.
6. Interactive store/workset prompts follow the pinned content/defaults/validation and decline/Ctrl-C exits; workset create saves before the open-now prompt; `workset open` works on a PTY and noninteractively with a saved tool, never fakes a launch, and leaves member folders untouched.
7. Every in-scope row has differential or targeted evidence, or an approved explicit divergence; every deferred row has an owner and refusal. I5-D-14's non-executable pinned skill text and I5-D-15's omitted debug line are documented limitations.
