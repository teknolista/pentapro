# PROJECT — I5 architecture and delivery design

## Baseline

- Accepted Rust engine in `src/`: native I1 (`native.rs`, `manifest.rs`), I2/I3 compat item commands (`compat.rs`, `spec_parser.rs`, `validation_*`), and accepted I4 foundations (`compat/root.rs`, `env.rs`, `global_config.rs`, `yaml.rs`, `git.rs`, `openers.rs`, `store/*`, `workset/*`).
- Tests: `test/cli.rs`, `test/compat.rs`, `test/store_setup.rs`, `test/store_mutate.rs`, `test/worksets.rs`, `test/differential.py`.
- Pinned oracle: `/tmp/opencode/openspec-oracle`, commit `f1cd852f…`, package `@fission-ai/openspec` 2.2.0. Assets and behavioral evidence are captured; the matrix is reviewed and differential/targeted evidence is recorded.
- 2.2.0 is **skills-only**: no per-tool instruction files or slash commands are generated. Command adapters exist only to clean up 1.x output.

## Module design

Keep one binary, no async runtime, no background service, no telemetry.

```text
src/
  main.rs                     native CLI + compat routing
  compat.rs                   facade dispatcher; item commands; command group routing
  compat/
    diagnostic.rs             shared severity/code/target/fix + Node-style I/O text
    env.rs, global_config.rs  env/global config read (I4); I5 adds bounded global writes
    yaml.rs, git.rs           I4 helpers reused
    openers.rs                opener table; I5 adds launch metadata
    interactive.rs            shared prompt/TTY and signal-handoff layer
    root.rs                   I4 resolver reused by view/init/update
    store/*, workset/*        I4 behavior; I5 adds prompts/open
    view.rs                   static dashboard renderer + discovery/counts
    completion/
      registry.rs             native + compat command/flag/positional registry
      scripts.rs              engine-native script generation
      install.rs              shell targets, markers, backups, install/uninstall
      resolver.rs             hidden __complete providers
    version.rs                local version/install classification; disabled check
    config_cmd.rs             config path/list/get/set/unset/reset/profile
    integrations/
      catalog.rs              87 ids, aliases, project skill dirs, retired tools
      detect.rs               project-local detection
      assets.rs               embedded pinned assets + hashes
      skills.rs               skill text/links/copies/.openspec-target
      plan.rs                 dry-run recorder and plan model/formatter
      init.rs                 init flow, structure/config/Copilot/legacy/global side effects
      update.rs               update flow, drift, cleanup, profile sync
      legacy.rs               marker blocks, released fingerprints, retired cleanup
      adapters.rs             legacy command adapter metadata/current+released content
      glob.rs                 bounded brace/glob expansion and matching
      pointer.rs              config-only store: pointer repos
      profile_config.rs       ordered profile-migration config bytes
      prompt.rs               interactive init tool picker
      cli.rs                  init/update argument and output adapters
```

Rules:

- Pure decisions (catalog lookup, plan diff, sorting, path rendering, script registry) are functions over injected inputs; filesystem/subprocess/terminal access stays at the edges.
- The token router produces a typed command. For **implemented I5 commands**, unknown/extra options follow the pinned Commander channel and exit 1; exit 2 remains only for command groups/syntax the facade cannot route. Existing I1–I4 permutations stay valid.
- Native `pentapro` never calls compat code or reads `openspec/`; the facade remains opt-in.
- No `unwrap()` on user input, env, I/O or subprocess in production paths; errors carry code/target/fix.
- ANSI color is emitted only for human TTY output; JSON and piped output are plain.

## Embedded pinned assets

I5 needs deterministic data that is not derivable at runtime. Capture it under `src/compat/integrations/assets/` (and `completion/assets/` where applicable) with a manifest of relative path and SHA-256; no runtime download. All assets are from the pinned 2.2.0 checkout, MIT-compatible with the repository.

1. **Skill bundle** — the published 2.2.0 `openspec`, `openspec-propose`, `openspec-explore`, `openspec-apply-change`, `openspec-update-change`, `openspec-sync-specs`, `openspec-archive-change` plus optional workflow skills (`new`, `continue`, `ff`, `bulk-archive`, `verify`, `onboard`) and their references. Capture the installed text (after `stripVolatileFrontmatter`; no `generatedBy`), not the TypeScript template source. Installed `SKILL.md` frontmatter uses `metadata.version: "1.0"`; `.openspec-target` is `<tool> own-files\n` for linked tools and `agents\n` for the universal target.
2. **Completion command registry** — the native + compat command tree derived from the pinned registry, including flags, positionals, enums, `ls` aliases and hidden entries. Scripts are generated from this data; no byte-equality claim.
3. **Tool catalog** — 87 public ids, `windsurf → devin`, internal installer aliases, detection paths and project skill directories. Static Rust table or JSON asset with a generator test against the pinned snapshot.
4. **Schema data** — the built-in `spec-driven` schema YAML plus project/user schema resolution needed by `view` and `__complete schemas`.
5. **Released generated fingerprints** — the pinned `released-generated-fingerprints.ts` data as a path→hash manifest used by legacy cleanup and command reconciliation.
6. **Command adapter metadata and content** — the 35 adapter definitions and the current/released generated command paths/content needed to delete only generated 1.x files and preserve edited ones.
7. **Copilot cloud templates** — the two generated GitHub Copilot cloud files, markers and content, for opt-in/out and update sync.
8. **Config template** — the pinned `openspec/config.yaml` comment block and the exact default global-config bytes (`{"featureFlags":{},"profile":"core"}` when unset, with the observed key order).

Asset capture is a G-IMPL prerequisite: a script reads the pinned checkout, writes the asset tree and manifest, and a test verifies every hash. A baseline change regenerates them; hand edits are rejected.

## Schema/artifact status subset for `view`

`view` needs change schema, artifact declaration order, output globs and workflow state. I5 implements a **read-only subset** of ENG-009:

- Resolve the schema from change metadata/config, project schema directory, user directory and built-in `spec-driven`.
- Parse artifact ids, `requires`, `generates` globs and `tracks`/`skip_specs` semantics.
- Report state in declaration order: `id✓` generated, `id→` ready, `id (skipped)` skipped specs, bare id blocked; invalid/unknown schema warns and keeps the change Active with task progress.
- Match `generates` with the selected glob engine; fall back to a top-level `tasks.md` exactly where upstream does.
- Full schema CRUD, `schema init/fork/validate/which`, instructions/templates/status commands and the general DAG surface remain outside I5 and are owned by I6.

## Ordering

Node uses ICU `localeCompare` for view names and plan paths; Rust has no portable equivalent. I5 uses a deterministic comparator:

1. Unicode simple lowercase of the full string, compared by code point.
2. If equal, compare the original strings by code point.

This reproduces the observed ASCII corpus (`references/a.md` before `SKILL.md`) without adding ICU. Differential evidence compares plan arrays as a set and normalizes element order; view text fixtures are chosen where the order is unambiguous under this comparator. Non-ASCII/locale-specific collation is not claimed (I5-D-09).

## Dependencies

Existing crates cover JSON, YAML (`saphyr`), regex, CLI parsing and serialization. I5 proposes **one** new runtime dependency:

| Candidate | Version / license | Assessment |
|---|---|---|
| **`globset`** | 0.4.x, MIT OR Apache-2.0 (ripgrep ecosystem) | **Proposed.** Mature, pure Rust, no C/FFI. Must be configured for the pinned `tinyglobby` semantics: manual brace expansion first with the 16-nesting-level/1024-expanded-pattern caps and the pinned errors `Artifact output pattern nests braces more than 16 levels deep: <first 80 chars + '...'>` / `Artifact output pattern expands to more than 1024 patterns: <first 80 chars + '...'>`, `**` zero-component matching, dotfiles excluded, symlinked files followed, directories not expanded, results filtered to files, deduplicated and sorted; containment/traversal guards remain in engine code. |
| Hand-written matcher | — | Rejects valid hand-edited globs and risks silent count drift; not acceptable for parity. |
| `glob` | 0.3.x | Simpler but no brace alternation and weaker `**` semantics. |
| `ignore`/`wax` | larger | Overkill or different semantics; no advantage. |

Decision status: **Proposed, developer approval required before implementation.** If rejected, the fallback is a bounded matcher with an explicitly recorded loss of glob parity and fixtures for supported patterns only. No other dependency is proposed; color/prompt/process code uses the standard library so prompt rendering can be recorded as I5-D-05.

Glob-parity fixtures must cover: dotfiles, `**` matching zero components, braces (including the 16/1024 caps), symlinked files vs directories, dedupe/sort, traversal/absolute-path refusal.

## Init/update design

- `init` computes a plan, preflights all managed paths, then executes with rollback for pre-commit artifacts. It creates only missing structure, preserves existing config/user bytes, writes skills/links/`.openspec-target`, and records planned changes through the same recorder used by `update --dry-run`.
- `update` reuses the recorder, computes drift (version/profile/skill/link/legacy/command leftovers), applies the same operations, and reports notes/failures. Dry run never prompts, checks the registry or writes.
- Project scope only. Any resolved global scope is refused before mutation (I5-D-03); networked upgrade branches are refused (I5-D-01). Update never reads or refreshes machine-global skills, never shows the project/global scope prompt or the global-setup confirmation, and requires a project `openspec/`; with no project it fails with the pinned `No OpenSpec directory found. Run 'openspec init' first.` message regardless of any global skills.
- Global side effects: `<globalDataDir>/projects.json` is a silent best-effort known-project record written during init/update (only when the project is absent; format `{projects:[...]}`, absolute paths with only the new path canonicalized, existing entries retained as written, deduped, `gone` dropped, `unknown` kept, code-unit sorted, other keys dropped). Profile migration writes the global config only on extend-mode init or update when the pinned conditions apply; fresh init does not. Both are bounded and compared in the isolated HOME tree; no global skill tree is written or read.
- Legacy cleanup uses captured released fingerprints, adapter/command content and marker blocks; edited or unreadable files are preserved and reported.
- All writes go through managed-path guards (symlink/non-regular refusal), atomic rename for files and deterministic ordering. Project/completion files follow umask; global config is atomic 0600 (I5-D-13).

## Interactive design

- The TTY predicate follows the pinned rule: `!json && stdin.isTTY && OPEN_SPEC_INTERACTIVE != "0" && !('CI' in env)`. Non-TTY/JSON paths never prompt.
- Store/workset prompts reuse the I4 validation and state operations; prompts only collect values and confirmations. Prompt content/defaults/validation match the matrix; rendering/keys are I5-D-05.
- Workset create saves under the lock with no pre-save confirmation; the subsequent open-now prompt does not roll back the save. Store declines exit 1; Ctrl-C exits 130.
- `workset open` resolves the opener table, uses `--tool`/saved tool/interactive selection with no default, spawns the editor/agent with pinned argv/env/cwd, and handles terminal handoff. `.code-workspace` generation is a deterministic atomic 0600 write to `<globalDataDir>/worksets/<name>.code-workspace`, overwritten on every open; no member-folder writes.
- Signal handling must not use an inherited `SIG_IGN` across `exec`; the parent must survive Ctrl-C while the child receives it (process-group/handler reset). Tests assert the child's signal disposition, not just parent survival.
- Any spawn failure is explicit; no fake launch receipt and no background process left behind.

## Compatibility and safety

- Root/store/workset state and YAML bytes accepted in I4 stay unchanged except where this change explicitly extends them (I4-D-01/02 refusals replaced).
- Completion install modifies only the selected shell's script and rc/profile marker block; backups are timestamped and never pruned automatically.
- Config writes are atomic 0600, preserve unknown keys and never touch project-local config (unsupported scope); differential normalizes mode/atomic temp files.
- Init/update preserve unrelated files and refuse paths outside the project; symlinked managed paths are refused. Global `projects.json`/profile writes are explicit, bounded and tested.
- No telemetry, anonymous id, completion tip, model call, background service or implicit network.
