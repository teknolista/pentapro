# PROJECT — design of I13 OpenSpec 2.3.0 parity refresh

## Architecture

No new command family outside the pinned facade and no new runtime dependency. The increment adds one shared config reader, one read-only lifecycle resolver and the referenced-store/working-set projection, then wires them into the existing instruction/context/validate paths.

- `src/compat/project_config.rs` (new): resolves `openspec/config.yaml`/`.yml` from the **resolved root** and exposes:
  - a forgiving `ProjectConfig` for `context`, `rules`, `operations.apply|archive.guidance`, `references` and the existing `schema`/`store`/`skillsScope` fields it must preserve;
  - a strict `lifecycle` read status (`unconfigured`, `ok`, `invalid`) with located issues;
  - a typed `ReferenceDecl` (`id`, optional `remote`) with the pinned normalization.
  Use the existing `yaml.rs`/`saphyr` loader. Do not add a YAML crate. `saphyr` rejects duplicate keys by default; parse the whole document with that behavior, and if a duplicate-key error falls inside the top-level `lifecycle:` block, remove the block and re-read the rest so the invalid lifecycle does not block unrelated fields. A repeated top-level `lifecycle:` is detected from the block structure; if uniqueness cannot be proven, fail closed rather than last-value-wins.
- `src/compat/lifecycle_cmd.rs` (new): `lifecycle actions` parsing, hook validation, trigger ordering, JSON/human rendering and exit behavior. It performs no writes, no network and no agent/process launch.
- `src/compat/instructions_cmd.rs`: load the config once at the resolved root; add artifact context/rules/references, apply context/guidance/references/lifecycle, archive context/guidance/lifecycle, and the `create` branch with context/lifecycle/`lifecycleError`; preserve the existing apply/archive read-only semantics.
- `src/compat/context_cmd.rs`: replace the string `members`/empty-index stub with the 2.3.0 working-set shape, `allowImplicitRoot: false`, `{root:null, members:[], status:[...]}` failure, and the existing `--code-workspace` outside-root/overwrite/symlink refusals. Reference-driven `doctor` health remains the accepted divergence.
- `src/compat.rs`: register the new `project_config` and `lifecycle_cmd` modules.
- `src/compat/validate_cmd.rs`: add the lifecycle config finding to `--all`, `byType.config`, non-zero exit, and the every-validate parse-error rule. `--changes`, `--specs` and single-item validation keep their scope.
- `src/compat/root.rs`: expose the resolved root/config path to the new reader; do not change root precedence, the string `store:` form or I4/I5 store behavior.
- `src/main.rs`: dispatch `lifecycle` before the legacy fallback; add `lifecycle` to the compat usage/help; `instructions` already dispatches.
- `src/compat/completion/assets/command-registry.json`, `manifest.json`, `assets.rs`: regenerate from the 2.3.0 registry; add `lifecycle`/`lifecycle actions`/`--at`/`--json`/`--store`; no 2.4 `preset`/`bind`/`unbind`/`--preset`.
- `scripts/capture_integrations_assets.py`: update `PINNED_COMMIT` to `1cd87c4…` and regenerate from a recorded 2.3.0 build; never hand-copy assets.
- `src/compat/integrations/assets/**`, `assets.rs`, `catalog.rs`, `mod.rs`: install the generated 2.3.0 assets, remove `references/without-skills.md` and update `skill_files`/manifest, update the catalog's pinned commit assertion, and set `OPENSPEC_TARGET_VERSION = "2.3.0"`.
- `src/compat/version.rs`: report the 2.3.0 target only after the parity ledger passes; keep the accepted offline `install`/`--check` refusal classes.
- `test/compat.rs`, `test/integrations.rs`, `test/version.rs`, `test/parity.rs`, `test/differential.py`, `scripts/tests/test_differential_preflight.py`, `test/fixtures/i3-validator-fixtures.json`, `test/fixtures/i3-validator-fuzz.json`, `test/fixtures/generate-i3-fuzz.mjs`, `scripts/engine/capability_matrix.py`, `scripts/tests/test_capability_matrix.py` and affected unit tests: add the I13 matrices, update version-pinned assertions, move the differential oracle pin **and every embedded `source_sha`/fixture/fuzz/generator pin** to `1cd87c4…` and use them for I13 evidence (no 2.2.0-only exception), and make the capability matrix parse both I9/I13 matrix families and the merged ledger.

## Project config contract

### Resolution and precedence

1. Resolve the root exactly as the command already does (`--store`, `--store-path`, repo pointer, nearest root, global default). The config file is `<resolved.path>/openspec/config.yaml`, else `config.yml`.
2. A selected Store root supplies its own config; a repository config is never merged with a Store config.
3. A pointer-only repository config (`store: <id>` with no local planning shape) that also contains a detectable `lifecycle:` key (including a broken alias that still exposes the key) is an error for lifecycle reads: the lifecycle block would be ignored, so the user must move it to the Store config. A wholly unreadable pointer-only config follows the accepted root-selection/`invalid_store_pointer` path; it does not get the pointer-only lifecycle message and is not treated as an ordinary repo-config parse. Other commands that read only `store:` keep their accepted behavior.
4. Missing config is unconfigured; empty/comments-only is unconfigured. `readProjectConfig` is forgiving: an unparseable whole document warns and returns no config, so instruction reads continue without context/rules/guidance/references. The lifecycle read separately reports an invalid block. Every `validate` form fails on an unreadable/unparseable whole config through the pinned parse-error path. Do not conflate “invalid lifecycle block” with “malformed whole document.”
5. Read a fresh snapshot on each instruction/lifecycle/context/validate call. No cache survives a call.

### Forgiving fields (2.2.0/2.3.0 semantics)

- `context`: string, trimmed for emptiness, maximum 50 KiB (UTF-8 bytes). A non-string or over-limit value is **ignored with the pinned warning**, never truncated. Artifact reads use `trim()`; apply/create use the untrimmed value. Preserve line breaks/content inside the envelope; escape only the pinned envelope tags.
- `rules`: mapping from artifact ID to a list of strings. Non-mapping/non-list values are ignored with a warning; a list containing any non-string entry drops that **entire artifact's** rules list with the pinned shape warning; empty strings are filtered. Unknown artifact IDs are warned against the **union of artifacts in all available schemas**, not only the active schema. Rules are additive, never replacing schema guidance.
- `operations`: mapping with optional `apply`/`archive` objects and optional `guidance` arrays. An unknown field warns but the valid guidance is kept; an invalid shape is ignored with the pinned warning. Guidance is returned only for the matching operation.
- `references`: list of strings or `{id, remote}` mappings. Any string is accepted as an ID, including an empty string; duplicate IDs are deduplicated silently, keeping first position and filling a missing remote from a later duplicate (no duplicate warning). A map with a non-string/empty `remote` keeps its ID, drops the remote and warns. Invalid entries drop with one warning; an invalid store ID remains in the index with a `reference_invalid_id` warning. Self-references are omitted. No network is attempted.
- `store`/`skillsScope`: parsed only as needed to preserve the accepted pointer and config semantics. I13 does not implement the 2.4 `{id, checkout}` map or global skill-scope behavior.

### Strict lifecycle

```yaml
lifecycle:
  actions:
    security-review:
      instructions: |
        Review the change for security risks.
      title: Security review
      description: Optional one-line description
  triggers:
    - on: change.apply.before
      action: security-review
      mode: suggest
```

Rules:

- action ID: `/^[a-z0-9]+(?:-[a-z0-9]+)*$/` (digit-leading allowed; trailing/repeated hyphens invalid); required `instructions` trimmed non-empty; optional `title`/`description` trimmed non-empty; unknown action keys fail.
- trigger: required `on`, `action`, `mode`; mode is `suggest` or `auto`; `policy` is rejected as unsupported; unknown trigger keys fail; duplicate keys inside a trigger mapping fail.
- hooks: built-in six plus `custom.<kebab-segment>(.<kebab-segment>)*` using the same kebab grammar.
- reject wrong shapes (`lifecycle: []`, `actions: []`, `triggers: {}`), duplicate action IDs (including duplicate YAML keys), duplicate keys inside action/trigger mappings (including title/description), a repeated top-level `lifecycle:` key, unloadable aliases/alias bombs, duplicate `(on, action)` pairs, references to missing actions, missing/unsupported modes, empty instructions/title/description, non-kebab IDs and malformed hooks. `lifecycle: null`, `actions: null` and `triggers: null` are valid empty collections. For `lifecycle actions`/`lifecycleError`, the individual issue strings are location-free; the enclosing `message`/`fix` names the config file (native path form on Windows). `validate --all` issues use the pinned `{level,path:"lifecycle",message}` shape without a file path; the enclosing report names the config target.
- actions at one hook retain trigger order. A trigger's payload is `{id, mode, title, description?, instructions}`; `title` defaults to the action ID. The handling text is data, not execution.
- built-in checkpoint grouping: `create.before`/`apply.before`/`archive.before` → `before`; `create.completed`/`apply.completed`/`archive.completed` → `completed`. Custom hooks are returned only by `lifecycle actions --at`, not attached to a built-in operation.
- Store root only; pointer-only repo lifecycle fails; no repo+Store merge.

## Instruction output contract

### Artifact reads (`instructions <artifact> --change <id>`)

JSON keeps the current keys and adds, when present:

- `context: string` (trimmed)
- `rules: [string, ...]` for the matching artifact only
- `references?: ReferenceIndexEntry[]` (see below)
- `warnings`/`skipped` are absent in I13; upstream `skip_specs` rendering is explicitly excluded (I13-D-19)

Text order for the current I13 artifact surface is exact:

1. `<task>` / description
2. `<project_context>` with the literal comment `<!-- This is background information for you. Do NOT include this in your output. -->` and escaped context
3. `<referenced_stores>` with the literal comment `<!-- Read-only upstream context. Fetch what you need; cite what you use. -->` when references exist
4. `<rules>` with the literal comment `<!-- These are constraints for you to follow. Do NOT include this in your output. -->` for the matching artifact; each rule is `escapeEnvelopeTags(sanitizeInline(rule, Infinity))` in text, while JSON keeps the raw rule strings (I13-RULE-03)
5. `<dependencies>`
6. `<output>`, `<instruction>`, `<template>`, `<success_criteria>`, `<unlocks>`, closing tag

The upstream 2.3.0 `warnings`/`skipped`/`skip_specs` artifact branches **and the blocked-artifact `<warning>` block** are outside I13: the current Engine has no such JSON/text fields or blocked warning, I13 does not add them, and they are not claimed as 2.3.0 parity (I13-D-19). The opening `<artifact>` tags and existing task/dependency/output/instruction/template/success/unlocks envelope remain as today. Generic artifact reads do **not** call `loadOperationLifecycle`; no `lifecycle`/`lifecycleError`/`operationGuidance` fields are added there (I13-R15). Context/rules/references remain prompt inputs and must not be copied into the generated artifact. The exact literal strings above are normative; any other message/comment is a test failure.

### Referenced-store index

`ReferenceIndexEntry` is `{store_id, root?, specs?: [{id, summary}], fetch?, status: StoreDiagnostic[]}`. The artifact text renders `<referenced_stores>` with the literal comment above; apply text renders `### Referenced Stores` with the literal `Read-only upstream context. Fetch what you need; cite what you use.` line. Reference entry formatting is pinned: `Store <store_id> (<root>):`, `  - <spec-id>: <summary>` (or `  - <spec-id>`), `  Fetch: <recipe>`, `  Note: <message>`, `  Fix: <fix>`; unresolved entries use `Store <store_id>: <message>`. Apply text order is `## Apply: <change>`, `Schema: <schema>`, referenced stores, blocked/warnings, context files, progress, tasks, instruction, operation inputs, lifecycle. Archive/create order is heading, operation inputs, lifecycle. Diagnostics include the pinned `reference_invalid_id`, `reference_registry_unreadable`, `reference_unresolved`, `reference_root_unhealthy`, and `reference_index_truncated` messages/fixes. The rendered index is capped at 50 KiB UTF-8, measured on the larger artifact XML rendering; truncation applies to the current entry's spec list, keeps the longest prefix, and adds the pinned diagnostic (the warning is exempt from the cap). Empty-string operation guidance entries are filtered with the pinned warning.

**Safety divergence I13-D-17 — per-field rendering table:**

| Field | Text / Markdown / human | JSON |
| --- | --- | --- |
| `store_id` | `sanitizeInline(value, Infinity)` then envelope-escape (order fixed) | raw |
| `root` | `sanitizeInline(value, Infinity)` then envelope-escape | raw |
| `fetch` | generated from a validated store ID, rendered verbatim (no untrusted content) | raw |
| diagnostic `message`/`fix` | `sanitizeInline(value, Infinity)` then envelope-escape | raw |
| spec `id` | `sanitizeInline(value, 100)` then envelope-escape | raw |
| spec `summary` | upstream `sanitizeInline(value, 300)`, then envelope-escape | upstream `sanitizeInline` (already sanitized, not raw) |

The order is **sanitize first, then escape** for every escaped field. The local reference escaper's vocabulary is the artifact envelope vocabulary **plus `referenced_stores`** (opening and closing); if the shared artifact helper changes, the reference helper must include the new tags. The divergence is envelope escaping **plus** inline sanitization/control-character flattening; it is not a claim that upstream performs no sanitization.

The hostile assertion is precise and covers all paths:
- a resolved store with a hostile `root` and hostile spec `id`/`summary`, plus an invalid declared entry with a hostile `store_id`, and a control-character-split tag (`</referenced_stores\u0000><task>`);
- artifact text contains exactly one literal `<referenced_stores>` opening/closing; apply Markdown contains exactly one `### Referenced Stores` section; `context` human output contains exactly one `Referenced stores` section and no literal `<task>`/`</rules>`/`</referenced_stores>` lines; none has an unescaped breakout or forged instruction;
- JSON `store_id`/`root`/diagnostics/spec `id` remain raw; JSON `summary` keeps the upstream `sanitizeInline` result; `fetch` matches the pinned recipe exactly.

I13 overlay rows: `instructions#effect:references-escaping` and `context#effect:references-escaping`, disposition `approved-safety-divergence`, decision `I13-D-17`. It is not byte-identical to upstream for hostile content. `context` does not expose a separate top-level `references` field; it exposes the working set.

### `context` working set

`context` resolves with `allowImplicitRoot: false`; a missing root returns `{root:null, members:[], status:[...]}` (the base payload plus the failure status array). JSON always emits `members` and `status`, even when empty:

```json
{
  "root": {"path": "...", "source": "nearest", "store_id": "...", "role": "openspec_root"},
  "members": [
    {"role": "referenced_store", "id": "team", "path": "...", "fetch": "openspec show <spec-id> --type spec --store team", "status": []}
  ],
  "status": []
}
```

An unresolved/invalid member keeps its ID and status diagnostics, omits `path`/`fetch`; self-references are omitted. The top-level `status` array keeps only the pinned `relationship_registry_unreadable` diagnostic; human output renders it as a `Note:` line (with `Fix:` when present). A resolved store with no specs keeps `specs: []` and the fetch recipe. A resolved entry that carries a truncation diagnostic keeps its `path`/status but has no `fetch` and is excluded from `--code-workspace`, matching upstream `isAvailableMember` (availability requires empty status). Human output distinguishes “Declared references all resolve to this root; the working set is this root alone.” from “No references declared; the working set is this root alone.”, lists available members and the “Not available on this machine” section; it does not emit a `remote` member field. `--code-workspace` keeps the I9 outside-root/overwrite/symlink refusals and includes only available members; reference handling must not change that matrix. Reference-driven `doctor` remains a recorded divergence (I13-D-13).

### `instructions create` (no change)

- Resolve the root with implicit creation disabled. Missing root → `{root:null}` failure/status, no writes.
- Return `{root, context?, lifecycle?, lifecycleError?}`; invalid lifecycle yields `lifecycleError`, exit 0, no `lifecycle`.
- With `--change` (optionally `--schema`), dispatch to the schema artifact named `create` exactly as the pinned code does; this follows the generic artifact read and omits lifecycle/guidance (I13-R15). `--schema` alone routes to the artifact-read path and then fails: with available changes it reports `Missing required option --change…`; with no changes it reports the `No changes found. Create one with: …` variant. It never silently falls back to the create branch. Only the no-change create operation form carries lifecycle.
- No `--preset` in I13; a `--preset` argument is rejected as unsupported, not silently accepted.
- Text: `## Create Inputs`, then the project context/operation-inputs/lifecycle sections.

### `instructions apply` / `instructions archive`

- Apply keeps its current change/task/contextFiles/progress/state/instruction/root fields and adds optional `context` (untrimmed), `operationGuidance`, `references`, `lifecycle`/`lifecycleError`.
- Archive keeps `changeName`/root and adds optional `context` (untrimmed), `operationGuidance`, `lifecycle`/`lifecycleError`; it does not read references and never inspects/merges/moves specs.
- Guidance is `operations.<operation>.guidance` only; artifact rules never become operation guidance. Fields are omitted when absent; an empty array is absent.
- Human literals/order are pinned: `## Apply: <change>` / `## Archive Inputs: <change>` / `## Create Inputs`; `### Referenced Stores` then warnings/context files/progress/tasks/instruction for apply; `### Project Context (required instruction input)`; `### Operation Guidance (advisory)`; `### Lifecycle Actions`; `### Lifecycle Config Error`; `Fix:` line; the no-inputs fallback `No project context or operation guidance configured.`. Apply prints the referenced-stores section before context files; archive/create print operation inputs then lifecycle. Apply/create context is printed **verbatim** as an operation input (no `<project_context>` envelope/escape); each guidance line is rendered as `- <sanitizeInline(guidance, Infinity)>`, and lifecycle action title/description are `sanitizeInline`d while instructions are raw. Only artifact reads use the context envelope. The evidence asserts these literals and a multi-line/control-character guidance/lifecycle case, not merely field presence.

## Lifecycle command and validation

- `lifecycle actions` uses the shared root resolver and config reader. Without `--at`, JSON is `{root, hooks: [{hook, actions}]}` for every hook with at least one trigger. With `--at`, JSON is `{hook, root, actions}`. Failure is `{hook?, status}` with no `actions`. Human literals/order are pinned: `Lifecycle actions (<root>)`; each hook line; numbered `  N. <id> (<mode>): <title>` with optional description and `     | <instruction>` lines; the footer `Show one hook with its instructions: ...`; `--at` prints the hook then the numbered actions with instructions; no-trigger output is `No lifecycle actions are configured.` plus the add-actions hint; a valid hook with no triggers prints `No lifecycle actions are configured for <hook>.`
- `--at` validates the hook before reading config. Invalid hook → pinned `invalid_lifecycle_hook`; invalid config → `invalid_lifecycle_config` with issues/fix; exit non-zero.
- `validate --all` adds an invalid finding `{id:"lifecycle", type:"config", valid:false, issues:[{level:"ERROR", path:"lifecycle", ...}]}` with a non-zero exit; a valid configured block yields `{id:"lifecycle", type:"config", valid:true, issues:[], ...}`; an unconfigured block yields no config item. `byType.config` appears in the summary when the item is present. A config-only run (no changes/specs) still emits the lifecycle config item/summary, exits 0 only when the item is valid and no other invalid item exists, and exits non-zero for the invalid form. `--changes`/`--specs`/single-item do not read lifecycle. Every validate form fails on an unparseable whole config.
- JSON payload shapes are pinned: `lifecycle: {before?: [action...], completed?: [action...], handling: string}`; each action is `{id, mode, title, description?, instructions}`; `lifecycleError: {message, issues: [string], fix: string}`. `handling` is the pinned sentence sequence from the 2.3.0 `describeHandling`: “Handle `before` actions once…” / for create “Handle `completed` actions once after `openspec new change` succeeds, before writing any planning artifacts.” / for apply/archive “Handle `completed` actions once, after the operation finishes.” / “Keep the listed order.” plus the exact `suggest`/`auto` sentences. Tests assert the full object shape and handling text, not only presence; the full upstream function is the normative reference.
- No action is executed. `suggest`/`auto` are data/mode text; the CLI has no hook runner, process launch or write.

## Assets and parity

- Update `scripts/capture_integrations_assets.py` `PINNED_COMMIT` to `1cd87c4…`; verify/record the 2.3.0 version, the `dist` **tree hash** using the existing `test/differential.py` convention, the lockfile hash and Node version, generate from that recorded build, and commit the generated assets. Record which captured files come from `dist` versus the checkout's committed `skills/`/`schemas/`; the comparison target is the recorded build output, not a hand-copied tag tree. Update `src/compat/integrations/assets.rs` includes, `assets/manifest.json` hashes, `src/compat/integrations/catalog.rs` pinned assertion, `src/compat/integrations/mod.rs` `OPENSPEC_TARGET_VERSION`, the completion manifest/`assets.rs`, `test/version.rs` and `test/integrations.rs`. Remove 2.3.0-deleted files such as `references/without-skills.md` from includes/manifest. Do not import 2.4 preset/store metadata.
- Add `scripts/engine/generate_completion_registry.mjs` (build tooling, not a runtime dependency): import the **built** 2.3.0 module `dist/core/completions/command-registry.js` from the recorded build, write the JSON, and record the source commit/version/dist tree hash in `pentapro/changes/archive/2026-12-14_openspec-parity-refresh/registry-source.json` (the script's `--record` mode). `scripts/capture_integrations_assets.py --record` records the equivalent asset build identity in `asset-source.json`. Add the generator to `docs/script-inventory-manifest.json`/the inventory check. The generator test is a recorded build-time/manual evidence step: it re-runs the generator against the recorded built `dist` and byte-diffs the output; it is not a `scripts/verify.sh` dependency because verify does not build the Node oracle. If the recorded build is unavailable, record the command as unavailable with its remaining risk, not as a pass. The ledger hash is the SHA-256 of the committed JSON, not the TS source or the metadata file. Include `lifecycle`/`lifecycle actions`/`--at`/`--json`/`--store`; `instructions create` is a behavior row, not a new top-level command.
- Preserve the consolidated I9 base at `pentapro/proof/parity-ledger.json` unchanged. Add the I13 delta overlay at `pentapro/changes/archive/2026-12-14_openspec-parity-refresh/parity-ledger-i13.json` with the 2.3.0/`1cd87c4…`/new hash and only I13 rows. The overlay's `version#effect:openspec-target` row declares `supersedes: PAR-META-02`; the parity test keeps the frozen base row and manifest entry, skips only the superseded 2.2.0 probe, and requires the overlay row to exist. The base human-review prose remains historical; the overlay owns the current 2.3.0 claim. Before regenerating the registry, copy the current 2.2.0 `command-registry.json` to `pentapro/proof/parity-registry-2.2.0.json` and verify its SHA-256 equals `c58d3c5e…`; never overwrite it with the 2.3.0 file. The test merges base+overlay; at acceptance merge the overlay rows into the base, update the base `upstream` to 2.3.0/`1cd87c4…`/new hash, keep the 2.2.0 snapshot as historical evidence, remove the overlay, and generate `docs/agents/runs/engine-i13-parity-refresh/capability-matrix.md` (plus its `release-notes-draft.md` sibling, explicitly a draft) from the merged ledger + both matrix families (I13-D-20). `scripts/engine/capability_matrix.py` gains a repeatable `--matrix` interface that parses both `I9-` and `I13-` families and excludes decision rows; `test_capability_matrix.py` passes both matrices for the I13 artifact, uses I9-only for historical 2.2.0 artifacts, asserts every ledger `matrix` reference resolves in the parsed set (reverse coverage), finds the I13 matrix at the active path before archive and the archived path after, and has a negative control where the I13 family is absent. No existing link, historical record or capability-matrix test is repointed pre-acceptance.
- Generalize `test/parity.rs`:
  - load the consolidated base ledger and the I13 delta overlay; merge their rows (I9 base + I13 overlay before acceptance; the merged consolidated ledger after consolidation), and fail if the base/overlay pair is inconsistent or the overlay is stale;
  - use separate regexes for matrix-row IDs (`I13-<FAMILY>-<n>`) and product requirement IDs (`I13-R<n>`), so `missing_matrix` cannot silently see only requirements;
  - load the I9 archived matrix/product and the I13 active/archived matrix/product; parse I9 `### I9-R` headings and I13 Markdown table `| I13-Rn |` rows;
  - recursively flatten registry commands, flags, subcommands and nested flags (`lifecycle`, `lifecycle actions`, `--at`, `--json`, `--store`), with kind validation;
  - require the five lifecycle surfaces to be ledger-covered; for every other missing nested surface, require an exact match against `nested-registry-baseline.json` (the 79 pre-I13 surfaces in `registry-coverage.md`). A missing surface outside the baseline, a lifecycle surface missing from the ledger, or an extra/stale baseline entry fails; the baseline is a frozen pre-I13 gap, not a wildcard;
  - discover the I13 matrix/product before archive at the active path and after archive by two explicit matches, `pentapro/changes/archive/*_openspec-parity-refresh/oracle-matrix.md` and `.../product.md` (no brace glob); exactly one of active/archived must exist (both present and both absent fail, as do zero/multiple archive matches);
  - accept `I13-` IDs and owner `I13` for I13 rows, keep `I9-`/owner `I9` for I9 rows, and reject a row pointing at the wrong family/source;
  - keep the strict `missing_registry`/`missing_matrix` failures and add negative-unit controls for a missing lifecycle subcommand, a missing I13 matrix row, a wrong-family reference and a missing I9 surface;
  - for `json`/`effect`/`default`/`env`/`exit` rows, use either an extended named fixture probe or a `human_review` whose `reason` names a repository-relative test/report path; the test resolves that path and fails if it is missing. Do not invent a probe. The chosen strategy is recorded per row; the reference-escaping effect rows use `docs/agents/runs/engine-i13-parity-refresh/reference-safety.md`, and behavior rows name `test/i13.rs`/`test/parity.rs`. The verifier/reviewer may append reports later; implementation evidence is not a verifier result.
- `compat openspec version`/`--version` report the static build target 2.3.0 after the change gate passes; they do not read the repository ledger at runtime. Native Engine remains `1.0.0` candidate.
- `compat openspec --help` and `lifecycle --help` include the new command/flags; a help assertion is part of `test/i13.rs`.

## Decisions

| ID | Decision |
| --- | --- |
| I13-D-01 | Oracle is OpenSpec **2.3.0** (`1cd87c4…`); 2.4.x presets/store/update/init surfaces are I14 and are not claimed. |
| I13-D-02 | Settings are read from the resolved root only; no repo+Store merge; pointer-only repo lifecycle fails; malformed whole document and invalid lifecycle block are distinct. |
| I13-D-03 | Artifact context is trimmed and rendered as `<project_context>`; apply/create context is untrimmed; rules are artifact-scoped/additive; guidance is apply/archive-scoped and separate. |
| I13-D-04 | References are an index/working set, not a clone/sync; self-references are omitted; invalid/unresolved entries stay visible with diagnostics; no network. |
| I13-D-05 | Lifecycle is strict and read-only; action IDs use the digit-leading kebab grammar; `lifecycle: null` is empty; invalid lifecycle does not block unrelated commands. |
| I13-D-06 | `instructions create` is added with context/lifecycle/lifecycleError; no `--preset`; custom `create` artifact uses `--change` (optionally `--schema`); `--schema` alone keeps the change-required path. |
| I13-D-07 | 2.3.0 assets are generated by the capture script, not hand-copied; the target version/manifest/includes/tests move together; no 2.4 asset. |
| I13-D-08 | The consolidated I9 ledger remains the canonical base; I13 uses a change-scoped delta overlay and merges it only at acceptance (I13-D-20). This preserves I9-PAR-09's one-canonical-ledger rule; strict parity is generalized without weakening I9. |
| I13-D-09 | No new dependency/network/subprocess/model/global write/tag/release/deploy/merge; I9 refusals and I12 behavior remain. |
| I13-D-10 | No config cache/daemon/watcher; each command reads a fresh snapshot. |
| I13-D-11 | `validate --all` lifecycle findings are additive, use the pinned config shape/summary, and never claim semantic readiness; every validate form fails on an unparseable whole config. |
| I13-D-12 | Rules unknown-ID validation uses the union of artifacts across all available schemas, not only the active schema. |
| I13-D-13 | Reference-driven `doctor` health remains an explicit I13 divergence; `context` gets the 2.3.0 working set, but `doctor` keeps its current behavior. The I13 overlay adds `doctor#effect:reference-health` as `implemented-divergence` with this decision; it does not mutate the I9 `PAR-DOCTOR-01` row. |
| I13-D-14 | `I13-SPEC` is a process gate only; it is not a matrix row/product requirement and cannot affect parity cross-references. |
| I13-D-15 | The parity test uses recursive registry flattening, both product formats/sources and family checks; new effect rows use a named fixture probe or a recorded human_review, never a fabricated probe. |
| I13-D-16 | `context --code-workspace` keeps the I9 outside-root/overwrite/symlink refusal matrix; references do not widen writes. |
| I13-D-17 | Referenced-store text/Markdown/human fields are **sanitized first, then envelope-escaped** (vocabulary includes `referenced_stores`); JSON keeps raw IDs/root/diagnostics and the upstream-sanitized summary. This is a safety divergence from upstream 2.3.0's unescaped rendering, marked as `instructions#effect:references-escaping`/`context#effect:references-escaping` approved-safety-divergence and tested with hostile ID/root/summary/control-character input across artifact, apply and context paths. |
| I13-D-18 | The recursive parity test freezes the 79 pre-I13 nested surfaces in `nested-registry-baseline.json`/`registry-coverage.md` as an explicit coverage gap; the five 2.3.0 lifecycle surfaces must be ledger-covered and any missing nested surface outside the baseline fails. The baseline is not a 2.3.0 claim and is removed per surface when a later change adds evidence. |
| I13-D-19 | Upstream 2.3.0 `skip_specs` artifact `warnings`/`skipped` and the blocked-artifact `<warning>` block are outside I13. The current Engine has no such fields/branch; I13 neither adds nor claims them, and the content order starts at `<task>` after the existing `<artifact>` opening. This is an explicit sub-behavior exclusion, not a hidden parity claim. |
| I13-D-20 | The I9 consolidated ledger remains the frozen canonical base and is not moved. I13 uses a change-scoped delta overlay `parity-ledger-i13.json`; the parity test merges base+overlay and preserves all existing links/history/capability-matrix tests. At acceptance the overlay rows merge into the base and the overlay is removed. This preserves I9-PAR-09's one canonical ledger and avoids a broken pre-acceptance link/test transition. |

## Compatibility

- Existing 2.2.0/legacy command surfaces, flags, aliases and exit classes remain. New optional JSON fields are omitted when empty; `context` always emits `members` and `status` (possibly empty). `context.members` changes from strings to the 2.3.0 member objects; this is a required parity correction, not a silent shape drift. Consumers must use the object shape.
- A project without config keeps its current no-context/no-rules output. A project with config starts receiving context/rules/guidance/references; that is the intended fix.
- A malformed forgiving field is ignored with a warning; a malformed lifecycle block is reported only by `lifecycle actions`, `validate --all` and `instructions create|apply|archive` (operation reads yield `lifecycleError`, exit 0; the former two exit non-zero), not by generic artifact reads, status/list/archive or unrelated validations. A pointer-only repo lifecycle failure follows the same scope. An unparseable whole document fails every validate form.
- The `store:` string pointer remains accepted. The 2.4 `{id, checkout}` map is not accepted in I13; do not silently parse it.
- The 2.3.0 assets may change generated skill text; customized files are preserved per the accepted planner. No global skill scope is introduced. `OPENSPEC_TARGET_VERSION`, the completion manifest and version-pinned tests move to 2.3.0; behavior tests remain otherwise unchanged.
- The facade reports 2.3.0, not 2.4.1. A 2.4-only command/flag must fail as unsupported and must not be advertised in completions/help.
- Reference-driven `doctor` remains the documented I13-D-13 divergence; the ledger must not claim otherwise.

## Risks

- Duplicate YAML keys and repeated top-level `lifecycle:` can be lost through a generic mapping loader. The strict reader must detect them or fail closed; a silent last-value-wins violates I13-R6.
- Context/rules/references injection can forge/close envelope tags if the pinned escape helper is not reproduced. Tests must include `<project_context>`, `</project_context>`, `<referenced_stores>`, `<rules>`, `</rules>` and newlines.
- Resolved-root precedence is correctness- and security-sensitive: a repo config must never override a Store's lifecycle/context. Cover `--store`, pointer-only, self-reference and store path.
- Rules validation against only the active schema would create false warnings for custom schemas; the union is required.
- The 50 KiB reference rendering/truncation and spec summaries add a large content path; a partial implementation can pass a simple fixture while violating the budget. Test resolved specs, diagnostics and truncation.
- Asset churn is large; hand-copying instead of running the capture script leaves a future regeneration regression. A missing removed `without-skills.md` include breaks the manifest/file-count check.
- The base/overlay transition must follow I9-PAR-09; updating the consolidated base pre-acceptance would alter baseline proof. The test must validate the base against the 2.2.0 snapshot, the overlay against 2.3.0, and reject a stale/missing overlay or a base/overlay mismatch.
- Generalizing `test/parity.rs` can accidentally remove an I9 check. Preserve all existing strict checks and add negative controls.
- `context.members` is a shape change; a consumer expecting strings will break. Record it as an intended parity correction and test both JSON and human output.
- Windows path formatting is not proven by a compile check; record runtime rows as unavailable unless executed.
