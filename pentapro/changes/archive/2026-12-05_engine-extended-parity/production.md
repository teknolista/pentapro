# PRODUCTION — I5 build, operation and recovery

## Runtime and build

- Linux is the exercised runtime; Windows/macOS path/link behavior is unit-modeled only (I5-D-07).
- Rust 1.100.1 with Cargo (validated); the engine runs without Node.js. Node is needed only to build the pinned OpenSpec oracle for differential evidence.
- Build and check:
  ```bash
  cargo build --locked --offline
  cargo fmt --all --check
  cargo clippy --locked --offline --all-targets -- -D warnings
  cargo test --locked --offline
  ```
- Installation remains `cargo install --path . --locked`; no package manager, registry or network is contacted by the engine at runtime.

## Generated files, ownership and modes

| Surface | Location | Mode policy |
|---|---|---|
| OpenSpec structure | `openspec/{specs,changes,changes/archive}` plus `.gitkeep` when empty | umask-following (0666/0777 & ~umask) |
| Project skills | `.agents/skills/<skill>/SKILL.md` + references | umask-following |
| `.openspec-target` | `.agents/skills/.openspec-target` (`<tool> own-files\n` or `agents\n`) | umask-following |
| Per-tool links | Tool-specific project skill directories | relative symlink or copy; umask-following for copies |
| Project config | `openspec/config.yaml` or `config.yml` (pinned comment block) | umask-following; never overwritten |
| Global config | `$XDG_CONFIG_HOME/openspec/config.json` (or platform equivalent) | atomic replace 0600 (I5-D-13); unknown keys preserved |
| Known projects | `<globalDataDir>/projects.json` | umask-following; bounded, atomic write |
| Completion script | Engine-native target per shell plus rc/profile marker block | umask-following; backup before replace |
| Workset state | I4 `worksets.yaml` | unchanged |
| `.code-workspace` | `<globalDataDir>/worksets/<name>.code-workspace` | atomic 0600; whole file overwritten on every open |

Project/completion artifacts deliberately follow umask for oracle parity. Global config is the one recorded mode divergence (I5-D-13); differential normalizes config mode/atomic temporary files.

## Init/update operation

1. Preflight target path, permissions, managed-path symlinks and existing artifacts; no mutation before the plan is valid.
2. Detect tools from project-local signals only; resolve `--tools` (all/none/ids), aliases and retired ids; fail before writes on invalid input.
3. Resolve profile/workflow set and skill scope. Any resolved global scope is refused before home writes; omitted scope is project (I5-D-03).
4. Execute through the plan recorder: create structure, write skills/links/target, write config only when absent, apply Copilot cloud opt-in/out, clean legacy artifacts, record the project in `<globalDataDir>/projects.json` (silent best-effort), and apply profile migration to global config only on extend-mode init/update when pinned conditions apply (never on fresh init).
5. `update` computes drift first, then applies the same operations; `--dry-run` stops after the plan and performs no writes, prompts or registry checks.
6. On failure, report the failing tool/file; keep completed artifacts, do not claim overall success, and leave a recoverable state. Pre-commit artifacts are rolled back where the pinned behavior does.

## Completion installation and removal

- Scripts are engine-native for `pentapro` and understand the native command tree plus `compat openspec`. They are not byte-equal to the oracle's single-command scripts (I5-D-11). The first-install Node debug line is omitted (I5-D-15); completion messages remain explicit.
- Targets use engine file names (`_pentapro`, `pentapro.fish`, `pentapro`, `PentaproCompletion.ps1`) in the user shell completion/profile directories, with rc/profile marker blocks owned by `# OPENSPEC:START`/`# OPENSPEC:END`.
- Install creates parent directories, writes the script (umask mode), configures the rc/profile block, and backs up differing scripts with an ISO-derived suffix. Identical reinstall is a no-op. `OPENSPEC_NO_AUTO_CONFIG=1` disables bash/zsh rc configuration only.
- Uninstall requires `--yes` outside a TTY; it removes the script and managed block and does not restore backups or delete completion directories. Failures on rc configuration do not fail a successful script install; script/permission failures exit 1.

## Global config and known-project operation

- `config list/get/set/unset/reset/profile` read and write only the global config file; `--scope` accepts `global` only.
- Writes are atomic (same-directory temporary + rename), preserve unknown keys, and are created with mode 0600 (I5-D-13). Invalid JSON is reported without destructive reset except for explicit `config reset --all`.
- `config reset --all` requires `--all` and confirmation unless `-y/--yes`; it writes the pinned default bytes `{"featureFlags":{},"profile":"core"}` (delivery omitted when unset) and exits nonzero on invalid input.
- `config edit` is refused; `config path` provides the path for manual editing.
- `init`/`update` record the project in `<globalDataDir>/projects.json` as a silent best-effort write and apply profile migration to the global config only on extend-mode init/update when pinned conditions apply (never on fresh init). Both are bounded and compared in isolated HOME tests; no global skill tree is read or written.

## Workset open operation

- Resolve the workset state and opener table; select the requested `--tool`, the saved tool, or an interactive choice. There is no default opener; a saved unavailable tool fails rather than falling back.
- Spawn the editor/agent with the pinned argv, environment and cwd (first surviving member). Terminal handoff is synchronous; the parent survives Ctrl-C while the child receives it; no orphan process or fake success.
- Generate/overwrite `<globalDataDir>/worksets/<name>.code-workspace` with exact two-space JSON `{folders:[{name,path}]}`, trailing newline, surviving members in saved order, atomic mode 0600. The whole file is replaced on every open; unrelated keys are not preserved.
- A missing executable, spawn failure or interrupted handoff exits nonzero with an actionable message and, after preparation, prints the manual fallback; the workset remains saved.

## Version and network policy

- Compat `version`/`version --json` are local and report target `2.2.0` with the engine's standalone install mapping (I5-D-12). Native `pentapro --version` stays `0.1.0`.
- `version --check` returns `disabled` without a request; `install` refuses before any download or subprocess.
- No telemetry, anonymous id, completion tip or implicit network. `OPENSPEC_TELEMETRY`, `DO_NOT_TRACK`, `CI` and related upstream variables do not create network behavior in the engine.
- Differential evidence may run the pinned oracle in an isolated network-disabled environment; the engine itself never needs network.

## Recovery and support

- Interrupted init/update: inspect the reported plan/failure, remove only confirmed staging paths, and rerun; the engine does not auto-delete unknown user files or stale locks.
- Interrupted config/completion/write: the atomic rename leaves the previous file intact; a leftover temporary file is safe to remove after inspection.
- Completion misconfiguration: rerun install or uninstall `--yes`; the marker block is the ownership boundary. Completion and legacy cleanup share the `OPENSPEC:START/END` marker names but operate on different files and never remove a block from a file they do not own.
- Known-project/profile side effects can be inspected in the printed global paths; removing them manually does not affect project state.
- Diagnostics use stderr `Error:`/`Fix:` or JSON `status`; support requests should include the command, exit code and reported target/path.
- No automatic log rotation, background retry, telemetry or remote support channel is added.

## Security and privacy

- Project mutations are constrained to the selected root; global writes are limited to explicit config/completion/known-project/workspace targets.
- Symlinked or non-regular managed paths are refused; links that escape the project are not followed for writes.
- Tool ids, shell names and versions are validated against static catalogs before use; generated scripts and shell blocks are static templates, not interpolated user input.
- No credentials are read or stored; completion/config/known-project files contain no secrets; error messages avoid dumping file contents.
- `workset open` executes only allowlisted opener definitions from the pinned table/global config; arbitrary shell command execution is not added.

## Capacity and compatibility

- Startup and rendering are linear in project entries; the 87-tool catalog and embedded assets are static.
- Large spec trees follow the pinned discovery rules (nested `spec.md`, dot-directory skip for specs; view includes dot change dirs).
- Asset versions are pinned to the OpenSpec 2.2.0 baseline; a baseline update is a new change with regenerated hashes and differential fixtures.
- Windows/macOS link/copy and profile-path behavior remains modeled until I9 certification.
