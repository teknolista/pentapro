# PRODUCT — I4 stores/worksets/root/env/migration

## Intent

Extend the accepted OpenSpec-compatible Engine (I1 native; I2 read; I3 validation) with the ENG-010 portability surface: independently registered stores, personal worksets, the full root-selection precedence, environment/global-path resolution, and preservation of legacy layouts. The result is a deterministic Rust CLI that a developer or agent can use to select the right OpenSpec root, manage local stores and worksets, and diagnose them without Node.js, without a network, and without silently redirecting work to a different repository.

The product goal is the **ENG-010 noninteractive store/workset/root/env surface at the pinned OpenSpec 2.2.0 baseline** (`f1cd852f4edce22b8df9548a4df889172ca8ff25`). [oracle-matrix.md](oracle-matrix.md#eng-010-term-mapping) maps every ENG-010 term to an implemented row, a pinned-baseline absence, or an explicit later owner; "full parity" is not claimed for terms the pinned baseline does not contain (worktree, named bindings/scoped overrides) or that belong to I5 (`init`/`update` migrations, `workset open`). Deferred surfaces are explicit refusals, not silent omissions.

## Users and journeys

- **Developer on one machine.** Registers an existing OpenSpec repo as a store, lists/doctors it, runs normal spec commands against it with `--store`, and unregisters or removes it deliberately.
- **Developer with several repositories.** Uses a project `store:` declaration or a global `defaultStore` so commands in a scratch directory resolve the intended store; the resolver prefers an explicit flag, then the nearest real root, then a declaration, then the machine default, and never guesses a store from a Git remote.
- **Agent/CI.** Runs noninteractive commands with `--json` and gets one stable document per invocation, stable exit codes, and actionable diagnostics. No prompts, telemetry or network.
- **Personal views.** Composes a workset from arbitrary folders for a later editor session, lists it, and removes it without touching the folders or writing into them.
- **Legacy project.** A project with `openspec/project.md` or a registry containing the old `repos` map keeps working; nothing is converted or deleted implicitly.

## In-scope contract

The normative behavior table is [oracle-matrix.md](oracle-matrix.md). These requirements bind the increment:

### Root and environment

- **I4-R1** Implement the pinned precedence for compatible commands: explicit `--store` > nearest qualifying local root (real planning root or config-only root, including a declared `store:` pointer) > global `defaultStore` > registered-store hint error > implicit root where the command permits it. A Git-origin match is only a hint in the error.
- **I4-R2** Reproduce store resolution checks in order: id grammar, registry lookup, identity metadata, metadata-id match, root health. Preserve the pinned codes, messages, targets, fixes, ordering, and the `Declared in ...` / `Global defaultStore ...` error prefixes.
- **I4-R3** Reproduce global data/config directory resolution with `XDG_*` precedence and platform fallbacks as an injectable pure model; Linux is the exercised runtime.
- **I4-R4** Read global `config.json` for `defaultStore` and `openers` with the pinned defaults and invalid-file semantics. I4 does not write global config.
- **I4-R5** JSON root failures emit exactly one document on stdout (command null-shape plus `status`), human failures use `Error:`/`Fix:`, exit 1. Store-selected human runs print the root banner to stderr; JSON includes `root.source` and `root.store_id` and never prints the banner.
- **I4-R6** `--store-path` is parsed and rejected with the pinned removal error, never treated as an unknown flag or as a path selector.

### Stores

- **I4-R7** Implement `store setup`, `register`, `unregister`, `remove`, `list`/`ls`, and `doctor` with the pinned flags, JSON shapes, key order, human text, stable id ordering, and exit codes. Interactive prompts are out; noninteractive/`--json` behavior is exact.
- **I4-R8** Store metadata and the machine registry use the pinned strict schemas and paths; canonical serialization must match the oracle corpus; the legacy `repos` key is tolerated on read and dropped on the next write. `--remote` lands only in metadata; the registry records the observed origin, and an existing identity refuses `--remote` with `store_remote_requires_hand_edit`.
- **I4-R9** Setup is plan/preflight/mutate/rollback: create only missing artifacts, never overwrite user bytes, preflight Git identity before mutation, initialize/commit only the declared pathspecs, and roll back pre-commit creations. A registered rerun performs no anchor retrofit and no Git action by default (explicit `--init-git` may act), but still recreates a missing root artifact; its info diagnostic appears only when nothing was created.
- **I4-R10** Enforce one checkout per id and one id per checkout with canonical-path comparison; refuse metadata-id mismatch, config-only pointer roots, non-empty non-healthy targets, and nested Git creation by default.
- **I4-R11** `unregister` forgets registration only; `remove` requires `--yes` outside a TTY, validates metadata identity, refuses to delete a folder containing another registered store, refuses the filesystem root/`$HOME`/symlinked final path (approved safety divergence I4-D-04), removes the registry entry first, and reports missing/failed deletion without claiming success.
- **I4-R12** `doctor` is read-only: root health, metadata, bounded Git facts, no-commit and fragile-directory warnings. It never repairs, clones, fetches or pushes.

### Worksets

- **I4-R13** Implement `workset create`, `list`/`ls`, and `remove` for noninteractive use with the pinned local state (`worksets.yaml`), atomic writes, lock semantics, name/member validation, sorted listing, duplicate/unknown errors and JSON shapes. Nothing is ever written into a member folder.
- **I4-R14** Validate `--tool` against the merged opener table (builtins plus global `openers`), including the disabled CLI-agent openers and `invalid_opener_config`. Opening a tool is deferred.
- **I4-R15** `workset open` is refused explicitly in I4 (human and `--json`); no subprocess, terminal handoff or fake launch receipt. I5 owns the real opener.

### Compatibility and legacy

- **I4-R16** Apply the I4 resolver to `list --specs`, `show <spec> --type spec` and `validate <spec> --type spec`, preserving all existing I2/I3 **item** semantics (discovery, parsing, validation rules/order, strict mode, JSON) while deliberately **superseding** their conservative root preflight (see below); add `--store`/`--store-path` handling. `validate` also reproduces the pinned `unreadable_config`/`unparseable_config` pre-check.
- **I4-R17** Preserve legacy layouts without conversion: `project.md` implicit-root fallback for `list`; registry `repos` tolerance; old `context-stores/` data dir ignored; store register conversion creates metadata only. No `init`/`update` migration runs in I4.
- **I4-R18** Do not change native I1 commands or non-compat defaults. The facade stays `pentapro compat openspec ...`; opening an `openspec/` tree never authorizes a native reinterpretation.
- **I4-R19** `store`/`workset` group missing/unknown subcommands, aliases, JSON one-document behavior and failure envelopes follow the matrix; `--help` is an incremental supported-subset usage.

## Superseded I2/I3 behavior (developer-visible compatibility change)

I4 intentionally replaces the I2/I3 conservative root preflight with the pinned resolver for exactly three surfaces: `list --specs`, `show <spec> --type spec`, `validate <spec> --type spec`. This is not "existing fixtures stay green". The affected protected tests must be updated under this change's authority, with explicit developer approval, and replaced by I4 oracle fixtures:

| Existing test / fixture | Old expectation (I2/I3) | I4 expectation |
|---|---|---|
| `test/compat.rs::missing_root_and_conservative_rules` — malformed `openspec/config.yaml` in a planning-shaped root | exit 2, stderr `unsupported root selection` | Resolver selects the nearest root (planning shape), ignores the pointer; `list` proceeds. Exact success/empty-spec output captured from the oracle. |
| `test/compat.rs::reject_global_config_and_store_without_mutation` — invalid global `config.json` | exit 2, `unsupported root selection` | Nearest root wins before global config is read; command succeeds; the config file is byte-unchanged. |
| same test — `openspec/specs/.openspec-store` sentinel | exit 2, `unsupported root selection` | The marker path is `specs/.openspec-store/store.yaml`; a different sentinel does not disqualify the planning shape; command succeeds; sentinel unchanged. |
| `test/compat.rs::explicit_directory_symlink_and_mode_zero_preflight` — mode-zero `openspec/specs` | exit 2, `unsupported root selection` | `list` follows upstream: `fs.access` only checks existence, then discovery hits EACCES; the result is `list_error` with `EACCES: permission denied, scandir ...`, exit 1 (oracle-captured). |
| `test/compat.rs::permission_matrix_selected_read_error_and_preflight_refusal` — mode-zero `openspec`, `specs`, `changes`, `config.yaml` for `validate` | exit 2, `unsupported root selection` | No preflight: each path produces its command-specific upstream outcome (`unreadable_config` or a `validate_error` EACCES, exit 1), captured per path. |
| I2/I3 no-root and item behavior (other fixtures) | accepted | Unchanged unless a fixture asserts the replaced preflight. |

The exact new bytes/channels/exit codes are captured from the pinned oracle during G-IMPL and become the replacement fixtures. The developer approved this supersession on 2026-12-04; the old tests are replaced only with oracle-captured I4 fixtures, never weakened.

## Output and status contract

- JSON success: one object on stdout, two-space indented, trailing newline, no ANSI, no spinner; documented key order. JSON failure: the command's null-shape payload plus `status:[diagnostic...]`, exit 1.
- Human output: the pinned lines per command on the pinned channel (stdout for results, stderr for errors/banners/warnings); `~` substitution where upstream applies it.
- Exit codes: 0 success; 1 operational/validation/resolution failure (including invalid reports); 2 adapter syntax refusal (unsupported command/shape/flag, deferred surface, TTY-only flow in I4).
- Diagnostics: `{severity,code,message,target?,fix?}`; the matrix owns the code list.

## Non-goals

- Interactive prompts/TTY selection/composition (I4-D-01) and `workset open` (I4-D-02).
- `context`, root `doctor`, references, known-projects, relationship health (I4-D-06).
- `config` writes, profiles, completions, versions/update/install, `init`, archive/apply, bulk validation (existing or later increments).
- Clone/fetch/pull/push/network, telemetry, model calls, background services.
- Windows/macOS runtime certification (unit-modeled only, I4-D-05); version bump/1.0 claims.

## Acceptance outcomes

1. A developer can take an existing healthy OpenSpec repo, register it, select it with `--store` from an unrelated directory, run `list --specs`/`show`/`validate`, see the correct root/banner/JSON, and unregister without touching files.
2. Setup creates a clonable store with canonical files and one initial commit, is idempotent on rerun, and leaves no partial state on pre-commit failure.
3. A project declaration, global default, nearest root, malformed pointer, stale default and registered-store hint each resolve or fail exactly as the matrix says, with no silent store selection.
4. Worksets round-trip locally, reject bad names/members/tools, and never touch member folders.
5. Legacy `project.md` and `repos` data keep working read-only; nothing is converted or deleted implicitly.
6. Every in-scope row has differential evidence or an explicit accepted divergence; every deferred row has a recorded owner and an explicit refusal.
