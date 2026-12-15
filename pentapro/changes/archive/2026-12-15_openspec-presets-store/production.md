# PRODUCTION — operating I14

Status: accepted on 2026-12-15 and consolidated into the maintained baseline; offline/development operation remains authoritative and no tag, release, deployment or merge is authorized.

## Build and test

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo check --tests --target x86_64-pc-windows-msvc
cargo test --locked
PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity
bash scripts/verify.sh
```

The existing CI matrix remains Linux x86_64, macOS arm64 and Windows Server 2022 x86_64. A platform claim is made only for the executed runner; Windows-target compile/clippy is not native Windows runtime evidence. I14 adds no release, install, network or preset-download job.

Before `I14-ASSET`/`I14-PARITY` can pass, a deterministic OpenSpec 2.4.1 `dist/` (or identity-recorded build artifact) must exist for `scripts/capture_integrations_assets.py` and `scripts/engine/generate_completion_registry.mjs`. If the recorded build cannot be produced, record the prerequisite as unavailable and block those gates; do not hand-copy assets or waive determinism.

## Runtime behavior

- `pentapro compat openspec` stays local, synchronous and offline. Preset repositories are never downloaded, cloned or fetched.
- Preset preparation is command-scoped: only commands that resolve an OpenSpec root with the default preparation fail `preset_download_disabled` for repository-backed links before writes/process. `doctor`, `preset add` and `preset update` resolve roots but opt out; commands that do not resolve a root (store registry commands, `config`, `workset`, `install`, `feedback`, `version`, help, completion) never prepare. `preset add` with a repo URL and linked `preset update` still refuse offline; `preset extract` requires a local folder (`preset_link_invalid`).
- Local preset collections are read fresh per command from `presets/<name>.yaml` and `schemas/`; no cache/daemon/watcher. Preset files/schema dirs/templates must resolve inside the collection after canonicalization.
- `preset add|update|extract` operate only on local folders and project config; they have no `--json`; they write only the targeted config/preset/schema files (and active change metadata during extract), preserve unrelated bytes/comments/line endings, refuse unsafe YAML without writing, and roll back extract on failure. Pre-existing files/folders are never deleted; an incomplete rollback keeps the new copies and reports the kept paths.
- Dedicated store bindings are project-local state under `openspec/.local/`; no command creates, clones, moves, repairs or deletes a store checkout. `store bind`/`unbind` only write/remove the binding and `.local/.gitignore`.
- `update --dry-run` keeps writing nothing and prompting nothing; its plan includes `asks` for the supported `.windsurf`→`.devin` skill prompt only. `--force` always reports false. Global-skill/legacy-cleanup prompts are not implemented or claimed.
- Existing `context --code-workspace` refusals, I13 lifecycle/config behavior, I12 transaction guarantees and I9 offline refusals remain.

## Preset operations

Configuration links use the resolved root's `openspec/config.yaml`/`.yml`:

```yaml
presets:
  - path: ../team-presets
    use: [strict, lightweight]
```

- A local link resolves `path` relative to the config file's directory (absolute paths stay absolute). Each preset file is a strict mapping with required `schema` and optional `context`, `rules`, `operations`, `lifecycle`; its schema resolves in the collection's `schemas/<name>` first, then built-ins, never project schemas. Project/preset duplicate lifecycle action names fail combined lifecycle validation.
- `preset add <preset...> <folder>` validates names/source/presets (new names only; same-folder repeats are idempotent and not revalidated) before editing; it preserves comments and unrelated config bytes, writes absolute input absolute and relative input config-relative, and reports `Linked ...` / `Already linked ...` / new-default lines. A repo URL fails `preset_download_disabled` with no write; a name linked elsewhere fails `preset_name_conflict`.
- `preset update` reports the pinned no-update sentence for local-only projects; a named unlinked repo fails `preset_not_linked`; a linked repo fails `preset_download_disabled` with no write/network/process.
- `preset extract <preset> <folder>` moves exactly `rules`, `operations` and `lifecycle` (context stays), writes the preset and schema copy, links the collection, removes the original project-local schema at the end, updates active changes using the moved schema (or with no metadata) to `preset: <name>`, warns other changes, and rolls back all steps if any write fails. Pre-existing files/folders are never removed. Operator fixes: resolve ownership/path collisions or invalid source config before retrying; an incomplete rollback reports the kept path and requires manual inspection, never blind deletion.
- Preset-selected changes save `preset: <name>` in `.openspec.yaml` (not `schema`); first linked preset is the default, `--preset` selects, `--schema` suppresses selection on creation, and `--preset` + `--schema` is an error. On an existing preset change, `--schema` overrides only schema resolution while the preset's settings/lifecycle still load. `status`/`instructions`/`validate`/`show`/`archive`/`list`/`view` include or resolve `preset` in the pinned shapes; `--schema` per command does not rewrite metadata.
- `doctor`, `preset add` and `preset update` do not prepare linked presets; a broken/missing linked preset does not stop them. Normal root-preparing commands fail on a missing/invalid preset file/settings/schema even when the selected change does not use it. Invalid preset lifecycle alone appears as `lifecycleError` only on `instructions create|apply|archive`, per-preset error on `lifecycle actions` (omitting unconfigured/no-hook presets), and `validate --all` config item; status/generic artifact reads never read lifecycle and it does not fail unrelated commands. `preset update` validates no lifecycle while offline.

## Dedicated checkout operations

```yaml
store:
  id: team
  checkout: dedicated
```

- `openspec store bind <path>` validates the project declares a dedicated store and the target is a healthy checkout of the same store, refuses the registered shared checkout and a nested Git checkout, and writes `openspec/.local/store-checkout.yaml` (`version: 1`, canonical `store`, `path`, `project`) plus `.local/.gitignore` (`*`). Same binding is idempotent; a different/unreadable binding requires explicit `openspec store unbind` first. Bind never creates or deletes the checkout. Symlinked project/checkout paths are canonicalized; a symlinked or special non-regular managed `.local`/binding path fails `store_bind_unsafe_path`, while a plain-file `.local` follows the upstream raw-write path (`store_error`, original file preserved, no partial binding).
- `openspec store unbind` removes only the binding (idempotent when absent) and reports the previous path when readable (`path:null` when not); it never deletes the checkout. It works after a config change. A moved/copied project or foreign store binding is `store_checkout_binding_invalid`; a nested Git checkout is `store_checkout_project_mismatch`; both use `recovery:'user'` and a stop-and-tell-user fix. Missing binding is `store_checkout_unbound` with `recovery:'agent'` and the create-separate-checkout fix; there is no fallback to the registered checkout.
- `--store <id>` run inside a healthy checkout of that store uses the enclosing checkout; inside a dedicated project it uses the binding; otherwise registered resolution is unchanged. Root JSON/`doctor` expose `store_id`/`binding`; human store roots print `Using OpenSpec root:` and `Bound in:` to stderr; `doctor` prints `Store:` and binding lines. `doctor` keeps the I13-D-13 reference-health divergence (store/reference objects stay null/empty).
- `.local/` is self-ignored and not committed. No command clones/repairs/deletes a checkout.

## Update dry-run asks

- `update --dry-run --json` outputs `{changes, notes, failures, asks}` in that order; the error document is `{changes, notes, failures, asks:false, status}`. `asks` is true only when the supported interactive devin prompt would ask (at least one OpenSpec skill dir under `.windsurf`, not `--force`); false for ordinary refreshes, `--force`, command/workflow-only `.windsurf` content, edited legacy files and global skill cases.
- Dry-run never prompts, writes, launches processes or checks the CLI registry. Global-skill/legacy-cleanup prompts are not implemented/claimed (I14-D-11 divergence). `--json` without `--dry-run` remains the existing usage error; human dry-run output preserves the existing plan rendering.

## Assets, version and ledger

- Update `scripts/capture_integrations_assets.py` `PINNED_COMMIT` to `288182470c89874d098609396b98ce129ff4d4ab`, verify/record the existing 2.4.1 identity fields (version/commit/`dist_tree_sha256`/`node_version`/`manifest_sha256`) from a deterministic build, and regenerate; do not hand-copy assets or promise a lockfile digest unless the script gains a tested field. Update integration/completion manifests, includes, catalog assertions and `OPENSPEC_TARGET_VERSION`/`version.rs` to `2.4.1`; no 2.5.x asset is installed. Regenerate `command-registry.json` from the recorded 2.4.1 dist; it adds **10 surfaces** (`preset`, `preset add|update|extract`, `store bind`, `store bind --json`, `store unbind`, `store unbind --json`, `instructions --preset`, `new change --preset`), the 2.4.1 changed descriptions, top-level count 26, and no 2.5.x surface. Reconcile the changed skill files, new `references/project-config.md`, changed workflow templates and regenerated `current-commands.json`.
- Before regenerating the registry, copy the 2.3.0 `command-registry.json` to `pentapro/proof/parity-registry-2.3.0.json` and verify SHA-256 `ae3d32b8…`/197 surfaces; keep `parity-registry-2.2.0.json` (`c58d3c5e…`/192). The consolidated ledger `pentapro/proof/parity-ledger.json` stays the frozen 2.3.0 base (363 rows) during implementation; `pentapro/changes/openspec-presets-store/parity-ledger-i14.json` holds only I14 delta rows with unique surface keys and explicit acyclic `supersedes` targets that carry a probe or human_review.
- Add explicit ledger divergence rows for the offline repo policy (`approved-safety-divergence`, I14-D-02), partial asks/legacy command moves (`implemented-divergence`, I14-D-11), unchanged init scope persistence/global prompts (`implemented-divergence`, I14-D-14) and managed-path symlink hardening (`store#effect:symlink-hardening`, `implemented-divergence`, I14-D-09). At acceptance merge overlay rows into the base (upstream 2.4.1/`28818247…`/new hash), retain both snapshots, remove the overlay, and generate the capability matrix from I9 + I13 + I14 (I14 statement column 3). Generalize parity/merge/matrix tooling with negative controls (duplicate keys, cyclic/double supersession, missing probes, missing build, missing family) without deleting history or weakening I9/I13 checks. The 79-surface baseline and I13 43-matrix/15-requirement counts stay unchanged. Pre-acceptance, `test_capability_matrix.py` exercises generation/negative controls in temp directories and requires a matching generated matrix only when the I14 overlay is absent; with the overlay present, matching historical artifacts are checked and zero is allowed, so `scripts/verify.sh` passes without weakening the post-acceptance check.
- Record build identity in `pentapro/changes/openspec-presets-store/registry-source.json` and `asset-source.json`; if the recorded build is unavailable, record capture/differential evidence as unavailable/blocked with risk, not a pass.

## Compatibility and migration

- No data migration for existing projects without presets/dedicated maps; `update --dry-run --json` adds `asks` (existing fields preserved) and `compat openspec version` moves to 2.4.1. Existing `.openspec.yaml` `schema:` changes stay valid; preset-created changes use `preset:`; both fields may coexist with `preset` winning.
- String stores and `checkout: shared`/absent behave as before; only `checkout: dedicated` requires a binding. A project copied/moved from a dedicated binding fails with the pinned binding-identity error until explicitly unbound/rebound; it never guesses a replacement checkout.
- `init --scope project` remains accepted but does not persist `skillsScope` and adds no global-edit prompt/plan; `init --scope global`, global skill scope/edit prompts, I13-D-13 doctor reference health, I13-D-17 reference escaping and I13-D-19 `skip_specs` rendering remain unchanged/unsupported as recorded. Repo-backed presets are refused offline per the command policy.
- Existing safety refusals remain: no networked `version --check`, `install`, `feedback` or preset downloads; no global skill scope; `context --code-workspace` keeps outside-root/overwrite/symlink refusal matrix; no tag/release/deploy/merge.
- Unsupported 2.5.x/2.6.x surfaces and any unreviewed global/network behavior remain unsupported and must not be advertised.

## Rollback

If I14 fails a gate, restore the previous source/2.3.0 assets/ledger and keep the change active. Do not rewrite project configs, preset collections, change metadata, bindings, ledgers or archived records to manufacture a pass. `preset extract` rollback applies only while the command runs; after a partial failure, preserve the kept paths and inspect before manual recovery. Binding files can always be removed with `store unbind`; checkouts are user-owned and never auto-deleted. If an overlay was partially merged, restore the accepted base+overlay state only through the accepted closure procedure; never move the base during implementation. If the 2.4.1 build is unavailable, leave `I14-ASSET`/`I14-PARITY` blocked rather than substituting hand-made assets.

## Documentation after acceptance

After explicit developer acceptance and consolidation, reconcile the affected baseline records, not only this change:

- `pentapro/product/features.md`: replace the 2.3.0/I14-pending status with the accepted 2.4.1 offline-facade claim (local presets, dedicated checkout, update asks) and its recorded limits/divergences.
- `pentapro/project/architecture.md`: record `presets.rs`/`preset_cmd.rs`/`preset_edit.rs`, binding/root-resolution changes, preset consumers, update-plan asks and the 2.4.1 parity chain.
- `pentapro/production/operations.md`: add preset/binding/update-asks operations and recovery notes.
- `pentapro/proof/verification.md`: record executed evidence, CI runs and unexecuted platform/oracle/build limits.
- `pentapro/process/engine-roadmap.md`: mark I14 accepted/archived and preserve the next-increment sequence; reconcile `pentapro/process/index.md`, `docs/README.md`, `README.md` and `docs/pentapro-unified-development-plan.md` where they name the current version/sequence.
- `skills/pentapro-engine/**`, `plugin.json`/collection metadata and installed project collection: update version/contract description only after acceptance, preserving skill ownership and generated metadata checks; bump according to project convention.
- `pentapro/proof/parity-ledger.json` (merge overlay, upstream 2.4.1, keep 2.2.0/2.3.0 snapshots) and `docs/agents/runs/<i14-run>/capability-matrix.md`/`release-notes-draft.md` are acceptance-consolidation writes, not pre-acceptance writes.
- Do not rewrite historical I9/I12/I13 records or receipts; I14 overlay/matrix own the new claims until accepted.

## Limits

- I14 is not a 2.5.x/2.6.x release and does not implement repository-backed preset downloads, global skills, `init --scope global`, `init --scope project` persistence, global skill-edit prompts, reference-driven doctor health, `skip_specs` warnings/rendering or any release/tag/deploy/merge authority. `update.asks` covers only the supported devin skill prompt.
- Local preset editing targets ordinary block YAML; anchors/aliases/flow/duplicate keys or other unsafe forms fail closed with `preset_edit_failed` instead of being silently rewritten.
- No semantic compliance or model/host trial is claimed by preset settings/lifecycle resolution.
- No cross-platform claim beyond executed runners; local path/binding/name formatting is tested where the platform permits, and Windows native runtime/symlink/junction behavior remains CI-dependent unless executed. 2.4.1 asset/capture evidence requires the recorded build prerequisite.
