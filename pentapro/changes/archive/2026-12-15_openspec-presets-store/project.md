# PROJECT — design of I14 OpenSpec 2.4.1 presets, dedicated stores and update asks

Status: accepted on 2026-12-15 and consolidated into the maintained baseline; the delivered design matches the reviewed contract with the oracle/editor residual limits recorded in [proof.md](proof.md#limits).

## Architecture

No new runtime crate, network-capable command, model call or global-skill surface. The increment adds preset/collection resolution and config editing, dedicated-checkout binding/root resolution, preset consumers across existing commands, and one new update-plan field. All new code stays inside `src/compat/` and the existing scripts/tests.

- `src/compat/presets.rs` (new): strict link parsing at the resolved root (`path`/`repo`+`sha`/`use`), folder resolution relative to config, collection/preset reading (`presets/<name>.yaml`, collection `schemas/`, `templates/`), containment checks, strict settings/lifecycle re-use, settings/lifecycle merge, change-metadata preset loading (`preset` only, `preset_unreadable`), and change-schema resolution helpers.
- `src/compat/preset_cmd.rs` (new): `preset add <preset...> <folder>`, `preset update [repo]`, `preset extract <preset> <folder>`; exact arguments/output/errors; no `--json`; offline refusals; local config editing and extract plan/rollback.
- `src/compat/preset_edit.rs` (new): targeted top-level YAML edits preserving bytes/comments/line endings, CRLF detection, anchors/flow/aliases/duplicate keys -> `preset_edit_failed`, relative/absolute folder path writing, file creation.
- `src/compat/project_config.rs`: forgiving reader accepts/preserves the `store` string **or** map (warning text updated), keeps `presets` out of forgiving fallback (strict reader owns it), and reuses lifecycle/escaping helpers. Add the store-declaration classifier (`ok`/`non_string`/`invalid_map`) shared with root/pointer/lifecycle consumers.
- `src/compat/root.rs`: `ResolvedRoot` gains `binding: Option<PathBuf>`; strict pointer categories; dedicated binding resolution/no fallback; enclosing-checkout lookup; `--store` precedence; recovery-carrying errors; pointer-only preset rejection; root JSON/banner helpers; root-resolution consumers.
- `src/compat/store/binding.rs` (new): `openspec/.local/store-checkout.yaml` reader/writer/remover and `.local/.gitignore`; writer `version:1` + canonical `store/path/project`; reader accepts non-empty strings and ignores version/unknown keys; managed-path safety.
- `src/compat/store/bind.rs` (new): project/target validation, nested Git, registered checkout, existing binding, idempotence, symlink canonicalization, unbind.
- `src/compat/store/cli.rs`/`operations.rs`/`mod.rs`: `bind`/`unbind` dispatch, help subcommand order, JSON/human payloads and errors.
- `src/compat/new_cmd.rs`: `--preset`, first-linked default, `preset_and_schema`, metadata `preset` only, `created`, `skip_specs` detection from the resolved schema's `generates`, full built-in/project/user schema resolver, config/specs/archive scaffolding, output fields.
- `src/compat/instructions_cmd.rs` / `src/compat/schema` resolution: load change preset, `--schema` override on existing preset changes (settings/lifecycle still loaded), `Preset:`/JSON fields in artifact/create/apply/archive, lifecycleError shape, `instructions create --preset` and rejection outside create.
- `src/compat/status_cmd.rs`, `validate_cmd.rs`, `show_cmd.rs`, `archive_cmd.rs`, `list_cmd.rs`, `view.rs`, `legacy_cmd.rs` legacy `change` commands: preset resolution/errors, status `preset` field/line, batch error entries, archive pre-write stop, list/view task progress via the change's preset schema directory. Task-progress helper accepts a resolved schema directory (same schema name in different collections must not collide).
- `src/compat/lifecycle_cmd.rs`: link-order `presets` arrays and per-preset error entries; read-only behavior.
- `src/compat/context_cmd.rs` (`doctor`): root `store_id`/`binding`/`status` and failure payload; `Store:`/binding human lines; reference health remains I13-D-13.
- `src/compat/diagnostic.rs`: `Diagnostic` gains optional `recovery: "agent"|"user"` serialized when present; root/store errors carry it where pinned.
- `src/compat/integrations/pointer.rs` / `init.rs`: pointer classifier accepts the map form; valid map installs integrations only; malformed map uses the 2.4.1 problem text; no `skillsScope` write.
- `src/compat/integrations/plan.rs`/`update.rs`/`cli.rs`: `asks` in `PlanDocument`/error document and the devin prompt truth table; dry-run remains non-prompting.
- `src/compat/integrations/{assets.rs,catalog.rs,mod.rs}`, `src/compat/completion/{assets.rs,registry.rs}` plus `src/compat/completion/assets/{manifest.json,command-registry.json}`, `src/compat/version.rs`: 2.4.1 assets/registry/version.
- Scripts/tests: `scripts/capture_integrations_assets.py`, `scripts/engine/generate_completion_registry.mjs`, `scripts/engine/merge_parity_overlay.py`, `scripts/engine/capability_matrix.py`, `scripts/tests/test_parity_merge.py` and capability/differential tests; `test/i14.rs` (new), `test/parity.rs`, `test/completions.rs`, `test/integrations.rs`, `test/version.rs`, `test/compat.rs`, `test/i13.rs`, `test/view.rs`, fixtures/fuzz harnesses. Status/validate/show/archive/new/list/lifecycle coverage lives in `test/i14.rs` and the existing suites instead of new per-command test files.

## Preset link contract

### Parsing

`readPresetLinks(root)` reads `openspec/config.yaml` or `config.yml` at the resolved root; no file or a non-mapping document means no links. When YAML fails to parse and the text contains a top-level `presets` key (quoted or not), fail `preset_link_invalid`: `Couldn't read presets from <file>: <first line>` + `Fix the YAML in <file>.`

`presets` must be a list (`presets in <file> must be a list.`; fix `Start each entry under presets with "- repo:" or "- path:".`). Each entry must be a plain object; supported keys are exactly `repo`, `sha`, `path`, `use`. Reject:

- both `repo` and `path` (`sets both repo and path.`);
- unknown keys (`has an unknown field/fields: ...`);
- `repo` non-string/empty (`needs a git repository URL in repo.`);
- invalid repo URL via the 2.4.1 `repoUrlProblem` grammar (HTTPS/SSH only, no credentials, whitespace, backslashes, control characters or leading `-`; messages never echo the URL);
- `sha` missing/short/non-string (`needs the full hash of a commit in sha.`; fix names 40 characters, quoted if digits only);
- `path` non-string/empty (`needs a folder in path.`);
- `sha` with `path` (`sets sha with path.`);
- `path` starting with `~` or a drive-relative form (`has a path that OpenSpec can't use: ...`);
- `use` missing/not a non-empty array (`doesn't list any presets in use.`);
- a `use` element that is not a unique kebab name (`lists '<x>' in use...` / `lists '<x>' twice in use.`);
- an entry with neither shape (`doesn't say where its presets are.`).

Every failure is `preset_link_invalid`, target `config.presets[<index>]`, with the source's fix text. Duplicate preset names across links fail `preset_name_conflict`: `<file> links two presets named '<name>': one from <collection> and one from <collection>.` fix `Remove '<name>' from one of them.`.

`sha` is lowercased. `repo` is trimmed. A relative `path` resolves from config.yaml's directory, with `\` replaced by `/`; POSIX/Windows absolute paths stay absolute on every platform (so a Windows teammate path is missing on Linux rather than relative). A pointer-only repository config with a `presets` key fails `preset_link_invalid`: `<file> only points to the store '<id>', so its presets would be ignored.` fix `Move presets to the store's openspec/config.yaml.` No repository config is merged with a Store config.

### Repository links under the offline policy

Parse/validate repo links fully; at use, any preparing command fails:

- code `preset_download_disabled`;
- target `config.presets`;
- message `This build is offline and cannot download or update preset collections from Git repositories.`;
- fix `Link a preset collection from a local folder instead: openspec preset add <preset> <folder>.`

No download attempt, cache lookup, Git process or filesystem write occurs first. Root-resolving commands prepare by default; `doctor`, `preset add` and `preset update` opt out, and commands that do not resolve an OpenSpec root (store registry commands, `config`, `workset`, `install`, `feedback`, `version`, help, completion) never prepare. `preset add` repo URLs and linked `preset update` still refuse offline.

## Preset collection contract

```text
<collection>/
  presets/<name>.yaml
  schemas/<schema>/schema.yaml
  schemas/<schema>/templates/*
```

- Preset YAML must be a plain mapping; allowed fields exactly `schema`, `context`, `rules`, `operations`, `lifecycle`. Unknown fields fail `preset_invalid`.
- `schema` is required, non-empty, not `.`/`..`, and contains no `\`, `/` or `:`. It resolves in `<collection>/schemas/<name>` first when that folder contains `schema.yaml`, then among built-in schemas; never project-local or user schemas. Missing/invalid schema fails `preset_invalid` with the collection file path/fix.
- Preset settings use the strict parser: invalid rules/operations/context/lifecycle values fail rather than warn; context >50 KiB fails with the I13 message; lifecycle follows I13's strict path/alias/duplicate checks.
- The preset file, schema directory, `schema.yaml` and `templates` must resolve inside the collection after canonicalization. A symlink/junction escaping the collection fails `preset_invalid` (`uses the schema '<name>', which is outside its preset collection.` / `can't be read: ... outside ...`); a link inside is allowed. Windows junction tests run where supported and are recorded unavailable otherwise.
- A missing local collection folder fails `preset_collection_missing`: `The preset collection at <path> isn't on this machine.` fix `To link its presets from a git repo instead, run: openspec preset add <names> <repo>` (the 2.4.1 literal; the suggested repo add would itself hit the offline refusal in this build). The repo variant `The preset collection <repo> isn't downloaded yet.` / `Download it with: openspec list` is unreachable because preparing commands refuse repo links first. A missing preset file fails `preset_not_found`: `There's no preset named '<name>' in <collection>.` fix `Check the name. A preset is a file in the preset collection's presets folder, such as presets/<name>.yaml.` Case-sensitive names are enforced by listing, not opening.
- Collection content is read fresh on each command; no cache, watcher or daemon. Preset-local schemas are not listed by `schemas`, are not accepted by project `schema:`/`--schema`, and are available only through a linked preset.

## Merge contract

- Effective schema: the preset schema; an explicit per-command `--schema` overrides the schema dir for that command only while the preset is still loaded for settings/lifecycle.
- Context: `[preset.context, project.context]` each trimmed, empties removed, joined `\n\n`; absent when empty.
- Rules: per artifact, preset list then project list; empty lists omitted. Preset rules warn only against the preset schema: `Preset '<name>': Unknown artifact ID in rules: "<id>". The preset's schema, <schema>, has: <ids>`. Project rules validate against all available schemas plus every linked preset schema (I13 warning shape).
- Operations: apply/archive `guidance` arrays concatenated preset then project; empty omitted; create has no guidance.
- Lifecycle: preset actions/triggers then project; duplicate action IDs make the combined lifecycle invalid: `The action '<id>' is in both <presetFile> and <projectFile>.` with fix `Rename or remove '<id>' in one of these files: <presetFile>, <projectFile>.` Invalid/conflicting preset lifecycle yields `lifecycleError` only on `instructions create|apply|archive` (exit 0; `status` and generic artifact reads never read lifecycle and emit neither `lifecycle` nor `lifecycleError`), a per-preset `{name,error}` entry on `lifecycle actions` (exit 0; human `Preset: <name>` then `  Error: <issue>` and `  Fix: <fix>`), and a `validate --all` config item `id:lifecycle` whose preset read/parse/lifecycle issues are prefixed `Preset '<name>' (<file>): ` (combined duplicate-action conflict issues keep the unprefixed `The action '<id>' is in both <presetFile> and <projectFile>.` sentence). `preset add` throws `preset_invalid` (`Preset '<name>' from <collection> has invalid lifecycle actions: <issues>` fix `Fix lifecycle in <file>.`) or `preset_lifecycle_conflict` (combined issues/fix). Under the offline policy `preset update` never validates lifecycle: a linked repo refuses `preset_download_disabled`, local-only prints the no-update sentence, and a named unlinked repo fails `preset_not_linked`. `lifecycle actions` omits presets that are unconfigured or configured with no hooks/triggers, but keeps `{name,error}` for invalid/conflicting presets.
- A preset settings/schema/missing-file error is thrown while preparing any preset-preparing command, even for changes that do not use that preset. `doctor`, `preset add`, `preset update` and commands that never resolve an OpenSpec root are exempt.

## Preset commands

`preset add|update|extract` have **no `--json` flag** (upstream 2.4.1 registers none). Failures use human `Error:`/`Fix:` from a `PresetError`; no `{status:[...]}` document is emitted for these three commands.

### `preset add <preset...> <folder>`

1. Parse args; missing -> `preset_arguments_missing` (`Give at least one preset, and then the repo or path to link it from.` fix `Use: openspec preset add <preset...> <repo-or-path>`).
2. De-duplicate names preserving order; validate kebab grammar -> `preset_not_found` (`'<name>' can't be a preset's name. It must be kebab-case with lowercase letters, numbers, and single hyphen separators.` fix `Check the order of the arguments: presets go before the repo or path.`).
3. Resolve source: if `path.resolve(arg)` is an existing directory, local source wins even if the name also looks like a URL. Otherwise run `repoUrlProblem`: invalid -> `preset_link_invalid` (`That isn't a folder on this machine, or a repo URL that OpenSpec can use.` fix `Give the path of a folder, or a URL like https://github.com/acme/presets or git@github.com:acme/presets.git. An HTTPS URL can't include a username or password.`); valid repo URL -> `preset_download_disabled` (offline; target `preset`, message `This build is offline and cannot download or update preset collections from Git repositories.`, fix `Link a local folder instead: openspec preset add <preset> <folder>.`). Nothing is written.
4. Read links. For each name: same-folder link -> `alreadyLinked` and no revalidation; link from another source -> `preset_name_conflict` (`'<name>' is already linked from <collection>.` fix `To use the local folder instead, edit <configPath> by hand.`). New names are validated with `checkPreset` (readPreset + strict settings + schema + preset lifecycle; project lifecycle conflict -> `preset_lifecycle_conflict`).
5. If all names are already linked from the same folder, print `Already linked from <resolved-folder>: <names>.` and stop without editing/validating.
6. Edit only top-level `presets`: create config if absent; append to an existing same-folder entry preserving its original path and first-default order; otherwise append `{path, use}`. Existing bytes/comments/line endings and unrelated keys survive. The written path is the absolute resolved folder when the argument was absolute; otherwise config-relative with `/` separators (or `.`). Unsafe YAML (flow mapping, anchors/aliases needed across settings, duplicate keys, parse errors) fails `preset_edit_failed` (`Couldn't edit <file> automatically.` fix `Edit it by hand.` / `Fix the YAML in <file>.`), no write.
7. Outputs, in order: `Linked <added> from <resolved-folder>.` when added; `Already linked from <resolved-folder>: <already>.` when any; `New changes now use the preset <first> instead of the schema <schema>.` only when the project had no preset link before.

### `preset update [repo]`

Read links. No arg and no repo links -> print exactly `There's nothing to update. This project doesn't link any presets from a repo.` exit 0. Named repo not linked (same-repo normalization ignores trailing `/` and `.git`) -> `preset_not_linked` (`This project doesn't link that repo.` fix `Use one of the repos it links: <repos>` when repo links exist, otherwise `It doesn't link any repos. Link one with: openspec preset add <preset> <repo>`). Named or implicit linked repo -> `preset_download_disabled` (target `preset`, message `This build is offline and cannot download or update preset collections from Git repositories.`, fix `Local-folder presets are read live; no update is needed for a path link.`) before any write/process/checkPreset validation. Local links are never rewritten.

### `preset extract <preset> <folder>`

- Validate kebab name via `assertPresetName`: `preset_not_found` (`'<name>' can't be a preset's name. It must be kebab-case with lowercase letters, numbers, and single hyphen separators.` fix `Check the order of the arguments: presets go before the repo or path.`).
- `folder` must be a local path: resolve; if it exists it must be a directory, else if it doesn't exist it may be created; a repo URL fails `preset_link_invalid` (`The preset collection must be a folder on this machine.` fix `Give the path of a folder. If it doesn't exist, OpenSpec creates it.`). A path that exists as a file fails the same.
- Check name conflicts in source order: already linked -> `preset_name_conflict` `This project already links a preset named '<name>'.`; existing preset file -> `There's already a preset named '<name>': <presetPath>`.
- Parse project `rules`/`operations` with the strict preset parser next; failures are `preset_invalid` (`The project's settings aren't valid: <problem>` fix `Fix <configPath>.`).
- Moved settings are exactly `rules`, `operations`, `lifecycle`. `context` stays in project config. Next read `schema` from project config or default `spec-driven`, strip a trailing `.ya?ml`, and resolve/validate via built-in/project/user; invalid schema -> `preset_invalid` (`Can't use the project's default schema: <error>` fix `Fix schema in <configPath>.`). **After** schema validation, check the schema-dir collision: existing `<folder>/schemas/<name>` (including a built-in schema name) -> `preset_name_conflict` `The preset would use the schema '<name>', and there's already a schema with that name: <newSchemaDir>`. All `preset_name_conflict` from extract use fix `Use a different preset name or folder.`.
- Validate project lifecycle with the I13 reader next; failure is `preset_invalid` (`The project's lifecycle actions aren't valid: <issues>` fix `Fix lifecycle in <configPath>.`).
- Plan in order: (1) create folders (undo removes only newly created empty folders); (2) copy a non-built-in schema dir to `<folder>/schemas/<name>` (undo removes it); (3) write the preset file (`schema` + moved text normalized to `\n`; validate by re-reading; undo removes it); (4) write config edits (remove `schema`/moved keys, add/append same-folder link `use: [name]`); (5) rewrite active change metadata: no `.openspec.yaml` -> `{preset: <name>}`; metadata with `schema: <moved>` and no `preset` -> replace with `preset: <name>` preserving other fields/bytes; other changes untouched; (6) for a project-local schema only, remove the original `openspec/schemas/<name>` after the copy is safe (undo restores from the copy). A user/machine schema copy is kept; a built-in schema is not copied.
- On step failure, undo in reverse; if undo fails after a prior undo error, keep newly created copies and report `preset_extract_incomplete` (`Couldn't create the preset: <reason> Then couldn't put everything back: <errors> Kept <paths>, so that nothing is lost.` fix `Undo the rest by hand. Check <folder> and the project's openspec folder.`). On a clean undo report `preset_extract_failed` (`Couldn't create the preset: <reason> Nothing was changed.` fix `Fix the problem, then run the command again.`). Never remove pre-existing files/folders.
- Success stdout: `Created the preset <name>: <presetPath>`; `Changes that now use it: <ids>` when non-empty; the two-line note:
  ```
  The preset is linked by its path, which works only on this machine. Once you push <folder> to a git repo, link it from there:
    openspec preset add <name> <repo>
  ```
  (preceded by a blank line). Warning when moved settings existed and other active changes remain: stderr `Warning: these changes no longer get the project's <moved>: <ids>`. A broken linked preset already present blocks extract because extract prepares presets (normal root resolution).

## Change metadata and consumer contract

- `.openspec.yaml` accepts `schema` or `preset`; at least one is required. Both may be present; `preset` wins and schema validation is skipped. `preset` must be a non-empty string. Invalid YAML mentioning `preset`, or an empty/non-string `preset`, fails `preset_unreadable` (`Can't tell which preset the change '<name>' uses.` fix `Fix preset in <metadataPath>.`). `x-*`/unknown-key behavior stays I13's.
- New change resolution: `--preset` + `--schema` -> `preset_and_schema` (`Choose either --preset or --schema. They can't be used together.` fix `Remove --schema to use the preset's schema, or --preset to use no preset.`); `--schema` disables presets; otherwise explicit preset or first linked preset; no preset -> project schema/default. Unlinked preset -> `preset_not_linked` (`There's no linked preset named '<name>'. Linked presets: ...` or `This project doesn't link any presets.`; change variant `Change '<name>' uses the preset '<x>', which isn't linked.`; for a new change the fix is `Link it with: openspec preset add <kebab-name-or-'<preset>'> <repo-or-path>`, for an existing change `Link it again with: openspec preset add <kebab-name-or-'<preset>'> <repo-or-path>`, with the same literal template as 2.4.1).
- `createChange` writes `{preset} | {schema}`, `created: YYYY-MM-DD`, and `skip_specs:true` iff the resolved schema has no artifact whose `generates` path is under `specs/`. It scaffolds `openspec/specs`, `openspec/changes/archive` and `openspec/config.yaml` (`schema: <defaultSchema>`) when absent, never writing a per-command `--schema` into config.
- JSON/human fields:
  - `new change`: `{change:{id,path,metadataPath,schema,preset?},root}`; human `Schema:` then `Preset:` when present (from the creation message).
  - `status`: JSON `preset` when the change uses one; human `Change:`, `Schema:`, `Preset:`.
  - artifact instructions: JSON `preset`; human tag `<artifact ...>`, blank, `Preset:`, blank, then existing fields.
  - `instructions create`: JSON `preset`; human `## Create Inputs`, blank, `Preset:`, blank.
  - `instructions apply`: JSON `preset`; human `## Apply: <change>`, `Schema:`, `Preset:`, blank.
  - `instructions archive`: JSON `preset`; human `## Archive Inputs: <change>`, blank, `Preset:`, blank.
  - `--preset` outside `instructions create` (with `--change`) is rejected: `--preset works only with: openspec instructions create. A change already has its preset or schema.` JSON fallback `change_error`; exit 1.
  - `instructions create --schema other` on a missing schema stays `change_error` `Schema '<name>' not found...` with `root`.
- Consumer matrix:
  - `status --change` and `status --all`: per-change preset resolution; a failing change yields `preset_not_linked`/`preset_unreadable`/`preset_not_found` in its status array without aborting the other changes.
  - `validate <change>`, `validate --changes`, `change validate`: call preset loading before validation; unlinked/unreadable/missing preset fails the item/command; `--all` adds the `id:lifecycle` config item for preset/project lifecycle issues (valid false, exit 1).
  - `show <change>`, `change show`: resolve the preset before reading/rendering; failure is a status/error without partial output.
  - `archive <change>`: prepare/resolve presets before any write/rename; failure JSON `{archive:null, root, status:[preset_*]}` and the change/metadata remain intact; archived `.openspec.yaml` keeps `preset`.
  - `list`: still lists a change whose preset is unlinked; task progress resolves through that change's preset schema dir; unresolvable metadata falls back without failing the listing.
  - `view`: task progress uses each change's preset schema directory, so the same schema name in two collections can track different files.
  - `schemas`/`schema`/`templates`: preset-local schemas are not listed or addressable.
- Task-progress helper takes a resolved schema directory (not just a schema name) and is shared by list/view/status.

## Dedicated store checkout contract

### Pointer declaration

`store:` is a plain id string or a map:

```yaml
store:
  id: team
  checkout: dedicated   # optional; shared when omitted
```

Classifier (shared by root, init pointer guard, store register/setup, lifecycle pointer detection):

- string -> `ok`, id validated later (`invalid_store_id` for bad grammar);
- `null`, number, boolean, list -> `non_string`;
- object with non-string `id`, any key besides `id`/`checkout`, or `checkout` not `shared`/`dedicated` -> `invalid_map`;
- object with string id and omitted/valid `checkout` -> `ok`.

Pinned problems/fixes:

| Reason | Problem | Fix |
| --- | --- | --- |
| `unparseable` | `the config file could not be read as YAML` | `Fix the YAML syntax in <file>.` |
| `non_string` | `the store key must be a store id, or a map with id and checkout` | `Edit <file> so the store key is a registered store id, or remove it.` |
| `invalid_map` | `a store map needs an id, and may only add checkout set to 'shared' or 'dedicated'` | `Edit <file> so store is an id, or a map with id and an optional checkout ('shared' or 'dedicated').` |

Root resolution wraps it as `Invalid store declaration in <file>: <problem>.` code `invalid_store_pointer`, target `store.pointer`. The forgiving `readProjectConfig` accepts and preserves a valid map and warns for invalid: `Warning: ignoring invalid store: field in <path> (must be a store id, or a map with id and checkout).` Init uses code `store_pointer_invalid` with the same problem text and refuses before writes; a valid pointer installs integrations only, never a binding; `--language` on a pointer repo keeps `store_pointer_language`. Store register/setup refuses a bad map with `invalid_store_pointer` and the `invalid_map` message. Lifecycle pointer-only detection treats a valid map as a pointer (inert fields warning unchanged). Planning-shaped roots ignore the pointer; a valid value warns `Warning: <file> declares store '<id>', but this directory is a real OpenSpec root; the declaration is ignored.`; a malformed value is ignored in root resolution (doctor may report `root_pointer_invalid`).

### Binding file

Path `openspec/.local/store-checkout.yaml` (config project root). Directory ignores itself: `openspec/.local/.gitignore` contains `*\n`, created exclusively (existing file preserved). Writer YAML:

```yaml
version: 1
store: team
path: /canonical/checkouts/team
project: /canonical/project
```

Writer canonicalizes `path`/`project`; reader accepts any mapping with non-empty string `store`, `path`, `project`, ignores `version` and unknown keys, and does not require absolute/canonical paths. Reading a missing file or `ENOTDIR` means none; YAML/read/shape errors are unreadable (`it needs store, path, and project` / first parse-error line). A non-regular binding file (symlink, FIFO) is unreadable for root resolution and unsafe for bind/unbind. Only bind/unbind write/remove the file; no checkout is created, moved or deleted.

### Bind/unbind

`store bind <path>`:

1. Walk up to the nearest qualifying project; none -> `store_bind_no_project` (`No project that declares a store was found from the current directory.` fix `Run this from inside a project whose openspec/config.yaml declares a store.`).
2. Planning shape -> `store_bind_not_a_pointer_project` (`<root> is itself an OpenSpec root, so it has no store checkout to bind.` fix `Run this from a project whose openspec/config.yaml declares a store.`).
3. Pointer missing/shared/bad map/not dedicated -> `store_bind_not_dedicated` (`<configPath> does not declare a store with checkout: dedicated, so there is nothing to bind.` fix `Declare the store as a map with "checkout: dedicated" in <configPath>, or keep using the registered checkout.`).
4. Nested `.git` between cwd and project -> `store_checkout_project_mismatch` (see R12 text/fix).
5. Resolve target from cwd; canonicalize; `checkStoreCheckout(id,target)` requires existing dir, `<target>/.openspec-store/store.yaml` matching id and a healthy OpenSpec root. Problem variants: `<path> does not exist.`; `<path> is not a store checkout (no <metadataPath>).`; `<path> is a checkout of store '<actual>'.`; `<path> is not a healthy OpenSpec root: <problems>`; `<path> has unreadable store metadata: <error>`. Any problem -> `store_bind_not_a_checkout` (message = problem, fix `Bind an existing checkout of the <id> repository.`).
6. Registered shared checkout path equal to target -> `store_bind_registered_checkout` (`<target> is the registered (shared) checkout of '<id>'. A project with checkout: dedicated cannot bind it.` fix `Create a new, separate checkout based on it and bind that. If you cannot, stop and tell the user.`).
7. Managed-path check first, regardless of whether a binding appears to exist (`openspec/.local` that is a symlink or special non-regular path, or a binding path that is a symlink/special non-regular file -> `store_bind_unsafe_path`, so a symlinked binding can never return `changed:false`). Then judge the existing binding: none -> write with exclusive creates (`openspec/.local` as a plain file follows the upstream raw-write path: `store_error`, no partial binding, original file preserved); same store/path/project -> success `changed:false`; different/unreadable -> `store_bind_already_bound` (`This directory already has a store checkout binding (<current>).` fix `Stop and tell the user. To switch checkouts on purpose, run openspec store unbind first.`). Concurrent binds: the winner writes; a loser observing EEXIST re-reads the binding and returns idempotent `changed:false` when it matches, otherwise `store_bind_already_bound`.

All bind and unbind error diagnostics carry `target: "store.checkout"`. Success JSON `{store, project, path, binding, changed, status:[]}`; failure `{store:null, project:null, path:null, binding:null, status:[diagnostic]}`. Human success: `Bound store '<id>' for <project> to <path>` (changed) or `Store '<id>' is already bound to <path>`; then `Binding file: <binding>`. Error human `Error:` + `Fix:`.

`store unbind`:

- nearest project or `store_bind_no_project`;
- nested Git -> `store_checkout_project_mismatch`;
- no binding -> `{project,path:null,removed:false,status:[]}` human `No store checkout binding for <project>.`;
- readable binding -> remove, `{project,path:<previous>,removed:true,status:[]}` human `Removed the store checkout binding for <project>. The checkout at <path> was not deleted.`;
- unreadable binding -> remove, `{project,path:null,removed:true}` human `Removed the store checkout binding for <project>. The checkout was not deleted.` (no "at <path>");
- unsafe managed path -> `store_bind_unsafe_path`; raw removal error -> `store_error`. Never removes the checkout or any file inside it. Works even if config changed or no longer declares a store.

### Root resolution and `--store`

`ResolvedRoot {path, source, store_id?, binding?}`. Root JSON object uses `store_id` and `binding` exactly; no `binding` for shared/registered/`--store` enclosing roots.

`--store <id>` order: (1) `findEnclosingStoreCheckout(start,id)` — nearest ancestor with store metadata; if healthy and matching, use it (source `store`, no binding); if unhealthy/mismatched, return null and continue; (2) nearest qualifying project: if not planning shape and pointer malformed -> `invalid_store_pointer`; if it declares the same id with `checkout: dedicated` -> dedicated resolution (below); (3) registered store. It never jumps to the registered checkout past a dedicated declaration.

Dedicated resolution: validate id (`invalid_store_id`), assert no nested Git, read binding:

- none -> `store_checkout_unbound`, target `store.checkout`, `recovery:'agent'`, message `This project needs its own checkout of '<id>'.`, fix:
  `Create a new, separate checkout of the <id> repository for this directory.` + when registered: ` You can base it on the registered checkout at <path>` + only when the registered store has a remote: ` (remote: <remote>)` + `, but that checkout itself cannot be bound.` + ` Do not reuse a checkout that already exists unless the user named it. If the user or project has not said where to put it, or you cannot write outside this project, clone it into <project>/openspec/.local/<id> (Git ignores that folder once bound). Then run: openspec store bind <new-path>. If you cannot create it, stop and tell the user.`
- unreadable -> `This project's store checkout is unavailable: the binding file <file> cannot be read (<problem>).`
- wrong store -> `...: the binding is for store '<other>', but this project declares '<id>'.`
- wrong project -> `...: the binding was made for <path>. This directory looks copied or moved.`
- checkout unhealthy/missing -> `...: <checkout problem>`
  all four are `store_checkout_binding_invalid`, target `store.checkout`, `recovery:'user'`, fix `Stop and tell the user. Do not create a replacement checkout: the old one may hold uncommitted planning work. Once they confirm, run openspec store unbind, then openspec store bind <path>.`
- nested Git -> `store_checkout_project_mismatch`, target `store.checkout`, `recovery:'user'`, message `<nested> is a separate Git checkout inside <project> and has no openspec/config.yaml of its own. The store checkout bound to <project> belongs to that directory, not this one.`, fix `Bring openspec/config.yaml into this checkout (for example by updating its branch), then rerun.`

Shared/string roots keep the registered behavior. A pointer-only repo with presets fails `preset_link_invalid`. Human root banner is stderr: `Using OpenSpec root: <id> (<path>)` then `Bound in: <binding>` when bound, for every store-selected command including `show`. Root-emitting JSON consumers: `list`, `show` (change and spec), `validate`, `archive`, `status --change`, `status` with no active changes (and `status --all`), `instructions create/artifact/apply/archive`, `new change`, `lifecycle actions`, `context`, `doctor`. `schemas` success is rootless; `status` without `--change` when changes exist errors with a rootless `change_error`. These stay exactly as pinned.

### Doctor

- JSON success: `{root:{path,source,store_id?,binding?,healthy,status:[diagnostics]}, store:null, references:[], status:[]}` with root diagnostics shaped `{severity,code,message,target?,fix?}`. `store`/`references` remain the I13-D-13 divergence (no store/reference health claim); `healthy` comes from the resolved root inspection; top-level `status` stays `[]` while `root.status` may carry the malformed-pointer warning `root_pointer_invalid` (this is the recorded I13-D-13 boundary, not a reference/store-health claim).
- JSON failure: `{root:null, store:null, references:[], status:[diagnostic]}` on stdout, exit 1 (including `store_checkout_*`).
- Human: `Doctor`, blank, `Root`, `  Location: <path>`, `  OpenSpec root: ok|unhealthy`; if store root `  Store: <id> (metadata ok|invalid)`; if binding `  Bound checkout: <path>` and `  Binding file: <binding>`; root diagnostics as `  - message` + `    Fix: ...`; then the existing References section (`(none declared)`; no reference health claim). Store metadata validity is recomputed from the resolved checkout's `<path>/.openspec-store/store.yaml` (present and matching id); no remote/origin/drift claim. The placement of `root_pointer_invalid` in `root.status` (rather than top-level `status`) and the empty `store`/`references` objects are explicitly part of the recorded I13-D-13 `doctor#effect:reference-health` divergence; no full relationship-health parity is claimed.

## Update plan contract

- `PlanDocument` field order `changes`, `notes`, `failures`, `asks`; failure document `changes`, `notes`, `failures`, `asks:false`, `status`.
- `asks = true` iff `!force` and at least one skill directory exists under `<project>/.windsurf/skills/<catalog skill>` (the Engine's devin consent seam). `--force` always false. Dry-run sets the flag without prompting; non-dry-run behavior is unchanged.
- Not claimed/always false: command/workflow-only `.windsurf` content (Engine moves only skills; 2.4.1 moves commands too), edited legacy command files/home prompt files (no cleanup consent prompt), global skill scope/setup/switch prompts (I9-D-04). These are recorded divergences (I14-D-11) and ledger rows.
- Dry run performs no write, prompt, process launch or version check. `--json` without `--dry-run` stays `--json is only available with --dry-run.` (stderr usage error, empty stdout). Human dry-run rendering is unchanged (no `asks` line); error `status` taxonomy unchanged.

## Assets, version and parity

- `scripts/capture_integrations_assets.py` pins `28818247…` and requires a deterministic 2.4.1 `dist/core/...js` (or an identity-recorded build artifact). Without it, `I14-ASSET`/`I14-PARITY` are blocked; the contract does not waive determinism. The existing capture record fields (`schema_version`, package, version, commit, `dist_tree_sha256`, `node_version`, `manifest_sha256`) are the required identity evidence; a lockfile digest is not promised unless the script is extended with a tested field.
- 2.4.1 registry deltas: new top-level `preset`; `preset add|update|extract`; `store bind`/`store bind --json`; `store unbind`/`store unbind --json`; `instructions --preset`; `new change --preset` (**10 new surfaces**, 197 -> 207); changed descriptions `init --force` (`Clean up legacy files and discard affected global skill edits without prompting`), `update --force` (`Rewrite current skills and discard affected global skill edits without prompting`), `config profile` (`Configure workflow profile (interactive picker, or by name)` with positional `name` instead of `preset`); top-level command count 26. Changed assets include all updated skill files, new `skills/openspec/references/project-config.md`, changed workflow templates (`src/core/templates/workflows/explore.ts`, `project-root.ts`, `router.ts`, new `project-config.ts`) and the regenerated `current-commands.json`; `schemas/` is unchanged from 2.3.0.
- Completion/help tests update the 25->26 count, the store subcommand order (`setup, register, unregister, bind, unbind, remove, list (ls), doctor`), help strings and nested flag flattening.
- Parity: copy 2.3.0 registry to `pentapro/proof/parity-registry-2.3.0.json` and verify SHA-256 `ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2`/197 surfaces; keep 2.2.0 `c58d3c5e…`/192. Base ledger stays 2.3.0/363 rows. Overlay `parity-ledger-i14.json` upstream 2.4.1/commit/new hash with only I14 rows.
- Supersedes rules: a row may target an existing row from an earlier family (I14 -> I13 or I9; I13 -> I9); target must exist, be unique, have exactly one probe or human_review, and not be superseded twice; cycles/self/forward references fail; chains are allowed and a superseded row may itself supersede. I14 rows use unique surface keys (for example `instructions#effect:preset-selection` supersedes `instructions#effect:no-preset`; `version#effect:openspec-2.4.1` supersedes `version#effect:openspec-target`). Historical rows are never deleted or rewritten.
- Pre-acceptance `test/parity.rs` accepts base 2.3.0 + I14 overlay and verifies the base against the 2.3.0 snapshot; post-acceptance accepts merged 2.4.1 only and still verifies both historical snapshots. Generalize `merge_parity_overlay.py` (OLD 2.3.0/NEW 2.4.1), `capability_matrix.py` (I14 family, statement column 3), `test_parity_merge.py`, `test_capability_matrix.py`, differential/completion tests. **All 10** new registry surfaces and every I14 matrix row must be ledger-covered; the 79-surface baseline and I13 43/15 counts stay. Explicit divergence rows: `presets#effect:repo-download-offline` (`approved-safety-divergence`, I14-D-02), `update#effect:asks-global-prompts` and `update#effect:legacy-command-moves` (`implemented-divergence`, I14-D-11), `init#effect:scope-persistence` (`implemented-divergence`, I14-D-14), `store#effect:symlink-hardening` (`implemented-divergence`, I14-D-09).
- Pre-acceptance capability-matrix test/verify behavior must be explicit: `scripts/tests/test_capability_matrix.py` keeps exercising generation and negative controls in temporary directories, but `test_repository_artifacts_are_current` requires a matching generated matrix only when the I14 overlay is absent (post-acceptance). While the overlay exists, matching historical artifacts are checked and zero matching artifacts is allowed, so `scripts/verify.sh` passes pre-acceptance without weakening the post-acceptance requirement.
- Probe manifest: new I14 `default|env|json|exit|effect` rows carry exactly one probe (fixture `empty` only) or human_review; superseded probes are skipped; new registry surfaces get rows; `parity-probes.json` and fixtures/fuzz generator are updated with the I14 probes. No fabricated probes.

## Pinned diagnostics and outputs

All messages are literals for tests; `<...>` are runtime values. Paths use the host separator except displayed config-relative paths (`/`). Preset errors are `severity:"error"`; their `target` follows the 2.4.1 source: `config.presets` for link-list/duplicate/pointer-preset/collection-missing and `config.presets[<i>]` for an entry link error; `preset` for preset read/use/not-found/invalid/not-linked/unreadable/and-schema, add name/conflict, checkPreset lifecycle and `preset_lifecycle_conflict`; `target` is omitted for `preset_arguments_missing`, YAML edit failures (`preset_edit_failed`), extract-created `preset_link_invalid`/`preset_name_conflict` from `taken`/`findFolder`, and extract failure rollback codes. Store/root errors use `{severity,code,message,target?,fix?,recovery?}`; bind/unbind and dedicated root-resolution diagnostics carry target `store.checkout` (invalid pointer uses `store.pointer`, `store_id` uses `store.id`).

| Code | Trigger and pinned literal |
| --- | --- |
| `preset_arguments_missing` | `preset add` no args: `Give at least one preset, and then the repo or path to link it from.` fix `Use: openspec preset add <preset...> <repo-or-path>` |
| `preset_link_invalid` | Link/config/extract problems: exact variants listed in the link and extract sections (list, entry, both repo/path, unknown keys, repo URL, sha, path, use, malformed `presets`, pointer-only presets, extract folder). Target `config.presets[<i>]`/`config.presets`/`preset` as named; fixes from the source. |
| `preset_name_conflict` | Duplicate link names; `preset add` conflict; extract name/preset/schema collision. Messages/fixes in the sections above. |
| `preset_not_found` | Missing preset file; invalid add name. See sections. |
| `preset_not_linked` | Change uses unlinked preset; `preset update` named repo not linked. See R7/update. |
| `preset_collection_missing` | Local folder missing at use: `The preset collection at <path> isn't on this machine.` fix `To link its presets from a git repo instead, run: openspec preset add <names> <repo>`. The repo variant `The preset collection <repo> isn't downloaded yet.` fix `Download it with: openspec list` is unreachable under the offline policy. |
| `preset_invalid` | Preset/config content failures: collection read, unknown fields, schema, settings, context, escaping links, extract project settings/lifecycle. See sections. |
| `preset_lifecycle_conflict` | `preset add` combined lifecycle conflicts only (offline `preset update` never validates): combined issues text + fix naming both files. |
| `preset_unreadable` | Change metadata preset empty/non-string/invalid YAML naming `preset`. See R7. |
| `preset_edit_failed` | Unsafe config edit: `Couldn't edit <file> automatically.` fix `Edit it by hand.`; parse variant `Couldn't read <file>: <err>` fix `Fix the YAML in <file>.` |
| `preset_extract_failed` / `preset_extract_incomplete` | Extract rollback messages in R6. |
| `preset_download_disabled` | Offline repo use/add/update: message/fixes in R1/R2/update. |
| `invalid_store_pointer` | `Invalid store declaration in <file>: <problem>.` with the three problem/fix rows above. Target `store.pointer`. |
| `invalid_store_id` | Existing I4 grammar error for a syntactically accepted but invalid id (including map ids). |
| `store_bind_no_project` | No project: literal/fix in bind section. |
| `store_bind_not_a_pointer_project` | Planning root: literal/fix in bind section. |
| `store_bind_not_dedicated` | Missing/shared/malformed pointer: literal/fix in bind section. |
| `store_bind_not_a_checkout` | Target missing/unhealthy/wrong metadata/not a directory: `<problem>` fix `Bind an existing checkout of the <id> repository.` |
| `store_bind_registered_checkout` | Target equals registered checkout: literal/fix in bind section. |
| `store_bind_already_bound` | Different/unreadable/non-regular existing binding: literal/fix in bind section. |
| `store_bind_unsafe_path` | Managed `.local`/binding path is a symlink or special non-regular file: `The project's local state path is not a real directory or regular file: <path>.` fix `Inspect it and remove the symlink or file yourself before binding again.` Target `store.checkout`. |
| `store_checkout_unbound` | Dedicated root without binding: literal/fix/recovery in R12. |
| `store_checkout_binding_invalid` | Unreadable/foreign/unhealthy/copied binding: literal/fix/recovery in R12. |
| `store_checkout_project_mismatch` | Nested Git checkout: literal/fix/recovery in R12. |
| `store_error` | Unclassified bind/unbind I/O (e.g. `.local` as a file in the upstream shape): raw message, no `fix`, exit 1; no partial binding/checkout change. |
| `store_path_not_supported` | Existing hidden `--store-path` refusal unchanged. |

### Additional pinned message/fix literals

These copy the pinned OpenSpec 2.4.1 source exactly (tests assert them; `<...>` are runtime values):

- `repoUrlProblem` ([git.ts](https://github.com/Fission-AI/OpenSpec/blob/288182470c89874d098609396b98ce129ff4d4ab/src/core/presets/git.ts)):
  - not allowed problem `needs an HTTPS or SSH URL in repo.` fix `Use a URL like https://github.com/acme/presets or git@github.com:acme/presets.git. For a local folder, use path instead.`
  - HTTPS credentials problem `has a username or password in its repo URL.` fix `Remove the @ and everything between it and https://.`
  - SSH password problem `has a password in its repo URL.` fix `Remove the password: the part between the : and the @, and the : itself.`
- Add invalid name: `'<name>' can't be a preset's name. It must be kebab-case with lowercase letters, numbers, and single hyphen separators.` fix `Check the order of the arguments: presets go before the repo or path.`
- Add conflict fix (local): `To use the local folder instead, edit <configPath> by hand.` (repo target: `To use this one instead, remove '<name>' from presets in <configPath> first.`)
- `preset_not_found` fix: `Check the name. A preset is a file in the preset collection's presets folder, such as presets/<name>.yaml.`
- `preset update` named-unlinked fixes: `Use one of the repos it links: <repos>` or `It doesn't link any repos. Link one with: openspec preset add <preset> <repo>`.
- Extract collisions: `This project already links a preset named '<name>'.`; `There's already a preset named '<name>': <presetPath>`; `The preset would use the schema '<name>', and there's already a schema with that name: <newSchemaDir>` — all with fix `Use a different preset name or folder.`
- Extract settings/schema/lifecycle: `The project's settings aren't valid: <problem>` fix `Fix <configPath>.`; `The project's lifecycle actions aren't valid: <issues>` fix `Fix lifecycle in <configPath>.`; `Can't use the project's default schema: <error>` fix `Fix schema in <configPath>.`
- CheckPreset invalid lifecycle: `Preset '<name>' from <collection> has invalid lifecycle actions: <issues>` fix `Fix lifecycle in <file>.`
- Lifecycle conflict: `The action '<id>' is in both <presetFile> and <projectFile>.` fix `Rename or remove '<id>' in one of these files: <presetFile>, <projectFile>.`
- Validate `--all` config issue: `Preset '<name>' (<file>): <issue>` (preset read/parse/lifecycle issues only; combined duplicate-action conflict issues keep the unprefixed conflict sentence).
- `lifecycle actions` human preset group: `Preset: <name>` then `  Error: <issue>` / `  Fix: <fix>` or hook groups with action lines as in I13.
- `store_bind_not_a_pointer_project` fix `Run this from a project whose openspec/config.yaml declares a store.`; `store_bind_not_dedicated` fix `Declare the store as a map with "checkout: dedicated" in <configPath>, or keep using the registered checkout.`; `store_bind_no_project` fix `Run this from inside a project whose openspec/config.yaml declares a store.`
- `checkStoreCheckout` problems: `<path> does not exist.`; `<path> is not a store checkout (no <metadataPath>).`; `<path> is a checkout of store '<actual>'.`; `<path> is not a healthy OpenSpec root: <problems>`; `<path> has unreadable store metadata: <error>`.
- Unbound fix includes `(remote: <remote>)` only when the registered store has a remote; otherwise `You can base it on the registered checkout at <path>, but that checkout itself cannot be bound.`
- `store_bind_unsafe_path`: `The project's local state path is not a real directory or regular file: <path>.` fix `Inspect it and remove the symlink or file yourself before binding again.`

Output literals are pinned in the sections above; tests assert exact lines and JSON key order. Error documents carry `status` last; success store payloads carry `status:[]`.

## Decisions

| ID | Decision |
| --- | --- |
| I14-D-01 | Oracle is OpenSpec **2.4.1** at commit `288182470c89874d098609396b98ce129ff4d4ab`; 2.5.x/2.6.x behavior is out of scope. |
| I14-D-02 | Preserve the offline safety model with a **command-scoped** policy: root-resolving commands using default preparation refuse repo-backed preset links with `preset_download_disabled`; `doctor`, `preset add` and `preset update` opt out, and commands that never resolve a root (store registry, `config`, `workset`, `install`, `feedback`, `version`, help, completion) never prepare. `preset add` repo URL and linked `preset update` still refuse offline; `preset extract` repo URL is `preset_link_invalid`; no network/clone/fetch/Git process. Approved safety divergence until separately authorized. |
| I14-D-03 | `presets` links are strict at the resolved root; repo/local shapes share one parser; relative paths resolve from config.yaml; repo links parse/refuse at use; pointer-only repo presets error. |
| I14-D-04 | Preset collections are local folders with `presets/` and optional `schemas/`; schema resolution is collection-first then built-in, never project-local; preset settings/lifecycle are strict; escaping symlinks/junctions fail; no cache. |
| I14-D-05 | Preset add/update/extract are local-only/offline, have no `--json`, preserve unrelated bytes/comments/line endings, refuse unsafe YAML without writing; extract moves exactly rules/operations/lifecycle (context stays), copies/removes project schemas per source, updates active changes, rolls back on failure and preserves pre-existing files. |
| I14-D-06 | First linked preset is the default; `--preset` selects, `--schema` suppresses selection (but on an existing preset change only overrides schema resolution while settings/lifecycle still load); both flags fail `preset_and_schema`; preset changes store only `preset`; existing schema changes remain valid; all change-reading consumers resolve presets. |
| I14-D-07 | Merge order is preset then project for context (blank-line join after trim), rules, operation guidance and lifecycle; preset schema authoritative; duplicate lifecycle action IDs conflict; preset rules validate only against the preset schema; project rules against all schemas + linked presets. |
| I14-D-08 | `store: {id, checkout}` is strict/additive; string and `shared` are equivalent; dedicated uses only a project binding; exact pointer problems/fixes; all pointer consumers (root, init, store register/setup, lifecycle, config reader) agree; existing precedence/`--store-path` refusal preserved. |
| I14-D-09 | Binding writer emits `version:1`/canonical `store,path,project`; reader accepts non-empty strings and ignores version/unknown keys; `.local/.gitignore` is `*`; bind/unbind validate/idempotently refuse/never create or delete checkouts; symlinked target/project paths are canonicalized (upstream), while a **symlinked/special non-regular** `.local` or binding file fails `store_bind_unsafe_path` (Engine hardening; ledger divergence). A plain-file `.local` follows the upstream raw-write path (`store_error`, original preserved, no partial binding). |
| I14-D-10 | Root precedence, dedicated errors/recovery, `--store` enclosing-checkout behavior, root JSON `binding`, stderr banner, and doctor root/failure/binding shapes are pinned; no registered fallback/recovery; doctor keeps the I13-D-13 reference-health divergence (store/reference objects stay null/empty). |
| I14-D-11 | `asks` is a partial 2.4.1 truth table: only the `.windsurf`→`.devin` **skill** consent prompt (false with `--force`); command/workflow moves, edited/global legacy cleanup prompts and global skill prompts are explicit divergences/not claimed; field order and `asks:false` error document are pinned; dry-run has no side effects. |
| I14-D-12 | Assets/version/completion move to 2.4.1 from a recorded deterministic build (a prerequisite; missing build blocks, not waives); 2.2.0/2.3.0 snapshots preserved; base+overlay strict parity; I14 rows use unique keys and explicit acyclic `supersedes` (target with probe/human_review); probes/manifest updated; acceptance merges, removes overlay, generates three-family matrix. |
| I14-D-13 | Lifecycle semantics are per-command: `preset add` throws `preset_invalid`/`preset_lifecycle_conflict`; offline `preset update` never validates (repo refusal/no-op/not-linked); only `instructions create|apply|archive` return `lifecycleError` exit 0 (status/artifact reads never read lifecycle); `lifecycle actions` returns per-preset errors exit 0 and omits unconfigured/no-hook presets; `validate --all` fails with the config item. No blanket command failure. |
| I14-D-14 | Do not reopen I9-D-04 (`init --scope`/global skills), I13-D-13 (doctor reference health), I13-D-17 (reference escaping), I13-D-19 (`skip_specs` rendering), I9-D-03 refusals, I12 transactions, or publication authority. `init --scope project` stays accepted but adds no `skillsScope` persistence or global-edit prompt. |
| I14-D-15 | Platform/oracle claims only from executed evidence; Windows-target compile/clippy is not native runtime proof; unavailable capture/differential/harness/build evidence is recorded as unavailable/blocked, never passed. |

## Compatibility

- Existing 2.3.0/legacy commands, flags, aliases, JSON fields, exit classes and I13 behavior remain; `preset`, present-related preset fields and `store bind|unbind` are additive. `--preset` becomes accepted on `new change` and `instructions create`; rejection elsewhere is pinned. I13's unknown `--preset` test is superseded.
- `store:` string stays accepted; map form additive; existing stores/worksets/root resolution and I12 guarantees remain. `init --scope project` remains accepted but writes no `skillsScope`; `--scope global` remains refused.
- New preset fields are omitted when absent; projects without presets see no preset output change except `update --dry-run --json` gains `asks:false`, the error document gains `asks:false`, and the version/registry move to 2.4.1.
- Repository-backed presets fail explicitly instead of silently downloading; local presets work offline; no global skill scope or network call is introduced. Existing archived records/I9/I13 baselines are not rewritten; the I14 overlay owns new claims until acceptance.

## Risks

- Preset config editing must preserve comments/bytes and refuse anchors/aliases/flow/duplicate keys; a naive full YAML rewrite could alter user formatting or drop unknown keys. Mitigate with byte-level targeted edits and extract plan/undo tests.
- Preset schema/settings/lifecycle merge can leak a preset-local schema into project selection or drop project settings; test schema isolation, merge order, warnings, and strict failures on every preparing command.
- Offline refusal must be command-scoped and occur before writes/process; test preparing vs non-preparing commands, named-unlinked update, add with a broken repo link present, and sentinels.
- Dedicated bindings are path/identity/security sensitive: canonicalization, symlinked target/project, managed-path symlinks, copied/moved projects, nested Git, registered checkout refusal, no fallback, and no checkout mutation must be tested. Windows path formatting is compile-only unless CI executes it.
- `--store` inside a bound checkout must not bypass dedicated semantics; cover every root JSON consumer, banner, doctor, and rootless command.
- `asks` can drift from the actual prompt; derive it from the same devin seam and test skill/command-only/force/edited/legacy/error cases. Do not claim 2.4.1's unsupported prompts.
- Ledger/test generalization can weaken I9/I13 checks or mishandle supersession; preserve negative controls, unique keys, probe rules, historical snapshots, and both pre/post branches.
- 2.4.1 asset/registry reproduction depends on a build that may be unavailable; record it as a blocking prerequisite and never hand-copy or fabricate evidence.
