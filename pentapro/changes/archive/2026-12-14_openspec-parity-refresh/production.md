# PRODUCTION — operating I13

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

The existing CI matrix remains Linux x86_64, macOS arm64 and Windows Server 2022 x86_64. A platform-specific claim is made only for the runner that executed its test; an unavailable Windows path is recorded as unavailable rather than inferred from Linux. I13 adds no release, install or network job.

## Runtime behavior

- `pentapro compat openspec` remains local, synchronous and offline. It reads project files, the selected Store root, generated assets and the local registry; it never downloads, clones, installs or launches an agent.
- `lifecycle actions` is a read-only lookup. It does not execute `suggest`/`auto` actions, edit files, create a run or mutate a Store. A process/PATH sentinel must show no agent launch; a filesystem snapshot alone is insufficient.
- `instructions` reads a fresh project config snapshot per call. There is no daemon, cache, watcher or background refresh.
- `context` returns the 2.3.0 working set: root plus referenced-store members with the pinned member shape. It does not fetch or clone; unresolved members carry diagnostics.
- `validate --all` adds the lifecycle config finding; `--changes`, `--specs` and single-item validation keep their scope. Every validate form fails on an unreadable/unparseable whole config.
- `instructions archive` remains read-only: it does not inspect, merge, move or rewrite specs. Archive mutation still belongs to the accepted archive transaction.

## Configuration operations

A project adds inputs to `openspec/config.yaml` (or `config.yml`) at the resolved root:

```yaml
context: |
  This project targets Rust and YAML.
rules:
  proposal:
    - Include a rollback plan.
operations:
  apply:
    guidance:
      - Keep test summaries concise.
  archive:
    guidance:
      - Summarize the archive outcome.
references:
  - shared-capabilities
lifecycle:
  actions:
    security-review:
      instructions: |
        Review the change for security risks.
      title: Security review
  triggers:
    - on: change.apply.before
      action: security-review
      mode: suggest
```

- Context is global; artifact reads trim it, apply/create keep it untrimmed. Over 50 KiB or non-string is ignored with a warning, not truncated. Rules are artifact-scoped and validated against the union of all schema artifact IDs. Operation guidance is apply/archive-scoped and separate from rules.
- A reference is a Store ID or `{id, remote}` declaration. Duplicate IDs keep the first position and fill a missing remote from a later duplicate; invalid IDs remain with a diagnostic; self-references are omitted. The index renders store/spec summaries and a fetch recipe, capped at 50 KiB with a truncation diagnostic. The CLI never fetches.
- An invalid forgiving field is ignored with a warning; a malformed lifecycle block is reported by `lifecycle actions`, `validate --all` and `instructions create|apply|archive` (operation reads return `lifecycleError`, exit 0; the other two exit non-zero), not by generic artifact reads, status/list/archive or unrelated validation. A malformed whole document makes instruction reads continue without the forgiving fields and makes every `validate` form fail on the parse error.
- A pointer-only repository config must not contain `lifecycle:`; move it to the Store's `openspec/config.yaml`. The error names the config file and the fix.

## Lifecycle operations

`lifecycle actions` lists hooks with at least one trigger. `--at <hook>` validates the hook and returns only that hook's actions with instructions. `suggest` means offer the action and wait; `auto` means follow it without asking first. Those semantics are for the agent; the CLI only resolves data.

An invalid lifecycle block is an operator fix, not an automatic repair:

1. Run `lifecycle actions` or `validate --all` to get the named issue and the config path.
2. Edit the config: remove `policy`, fix the hook/mode/action ID, merge duplicate `lifecycle:` blocks, remove a duplicate trigger/action, or move the block to the Store config.
3. Re-run the read. No command rewrites `config.yaml`.

## Assets, version and ledger

- Update `scripts/capture_integrations_assets.py` `PINNED_COMMIT` to `1cd87c4…`, verify/record the 2.3.0 version and `dist` **tree hash** (the `test/differential.py` convention), lockfile hash and Node version, and regenerate from that recorded build. This is the canonical source; do not hand-copy assets. The generated files must match the recorded build output byte-for-byte and the manifest hashes/includes must be complete; record both the tag commit and build tree hash.
- `src/compat/integrations/mod.rs` `OPENSPEC_TARGET_VERSION`, the completion manifest and version-pinned tests move to 2.3.0 together. Removed 2.3.0 files (for example `references/without-skills.md`) are removed from includes/manifest. No 2.4 preset/store asset is imported.
- The I9 consolidated ledger `pentapro/proof/parity-ledger.json` remains in place and unchanged during I13; the change-scoped delta overlay is `pentapro/changes/archive/2026-12-14_openspec-parity-refresh/parity-ledger-i13.json`; the preserved 2.2.0 registry snapshot is `pentapro/proof/parity-registry-2.2.0.json`. `test/parity.rs` merges base + overlay, validates the base against the snapshot and the overlay against 2.3.0. At acceptance, merge overlay rows into the base, update the base `upstream` to 2.3.0/`1cd87c4…`/new hash, keep the snapshot as historical evidence, remove the overlay, and generate the I13 capability matrix. This preserves I9-PAR-09's one canonical ledger and avoids breaking existing links/history (I13-D-20).
- The parity test recursively flattens registry commands/flags/subcommands/nested flags (`lifecycle`, `lifecycle actions`, `--at`, `--json`, `--store`), parses both I9 heading and I13 table product formats, rejects wrong-family references, and keeps the I9 checks. New effect rows use a named fixture probe or a recorded `human_review`, not a fabricated probe.
- A fresh `init` plan and an `update --dry-run` plan must report the 2.3.0 assets; a repeat is idempotent and customized files are preserved per the accepted planner.

## Compatibility and migration

- No data migration is required for existing projects. A project without the new config keys keeps its current output except for the optional fields that are absent.
- `context.members` changes from strings to 2.3.0 member objects; `context` always emits `members` and `status` (possibly empty). This is an intended parity correction; consumers must use the object shape.
- A project that already has context/rules/operations/references starts receiving them after I13; review the first artifacts after upgrade. A malformed lifecycle block that was previously ignored is now reported by `lifecycle actions`, `validate --all` and `instructions create|apply|archive` (operation reads return `lifecycleError`, exit 0), not by generic artifact reads.
- The `store:` string pointer is unchanged. Do not use the 2.4 `{id, checkout}` map; it is not accepted in I13.
- Reference-driven `doctor` health remains the explicit I13-D-13 divergence; `context` gets the working set, but `doctor` keeps its current behavior.
- Existing safety refusals remain: no networked `version --check`, `install` or `feedback`; no global skill scope; `context --code-workspace` keeps the outside-root/overwrite/symlink refusal matrix; no tag/release/deploy/merge.
- The compatibility target is 2.3.0. A 2.4-only command/flag (`preset`, `--preset`, `store bind|unbind`, `checkout: dedicated`, `update ... asks`) remains unsupported and must not be advertised.

## Rollback

If I13 fails a gate, restore the previous source and keep the change active. Do not rewrite project configs, assets, ledgers or archived records to manufacture a pass. A project that needs the old behavior can keep its existing config absent or revert the Engine binary; the config file is user-owned and is never automatically rewritten. If the I13 overlay was partially merged, restore the accepted base+overlay state only through the accepted closure procedure; the base file is never moved during implementation.

## Documentation after acceptance

After explicit developer acceptance and consolidation, update the affected baseline records, not only this change:

- `pentapro/product/features.md`: replace the "full 2.2.0 parity" claim with the corrected 2.3.0 claim and its limits (context/rules/guidance are prompt inputs; lifecycle is a resolver; references are an index/working set; doctor remains divergent; 2.4 is I14).
- `pentapro/project/architecture.md`: record the shared project-config reader, lifecycle resolver, referenced-store/working-set projection and config-root precedence.
- `pentapro/production/operations.md`: add the config/lifecycle/references operations, asset capture/version refresh and compatibility target.
- `pentapro/proof/verification.md`: record the executed I13 evidence and unexecuted platform/model limits.
- `pentapro/process/engine-roadmap.md`: mark I13 accepted/archived and keep I14 planned for 2.4.x.
- `skills/pentapro-engine/**` and the collection references: update the version/contract description only after acceptance, preserving the existing skill ownership.
- `README.md` (Engine compatibility/1.0 section and differential-harness note), `docs/reference/factory-script-inventory.md` (new build-time generator/capture status) and `docs/script-inventory-manifest.json`/`scripts/check_script_inventory.py` (generator entry): reconcile after acceptance; until then the README remains historical 2.2.0, while the generator itself must be inventoried before `scripts/verify.sh` can pass.
- `pentapro/proof/parity-ledger.json` (merge overlay rows, update upstream to 2.3.0, keep the 2.2.0 snapshot) and `docs/agents/runs/engine-i13-parity-refresh/capability-matrix.md` (generated from both matrix families) are part of the acceptance consolidation, not a pre-acceptance write.
- Do not rewrite historical I9/I12 change records or run receipts. The I13 overlay/matrix own the new claims; consolidate only after acceptance.

## Limits

- I13 is not a 2.4.1 release and does not include presets, dedicated store checkouts, update/init 2.4.1 behavior or global skills.
- Reference-driven `doctor` health is not implemented; it is an explicit divergence (I13-D-13), not a hidden gap.
- No semantic compliance check: context/rules/guidance are instructions, not enforced policy.
- No model/host trial is implied by asset or CLI tests.
- No cross-platform claim beyond the executed runners; lifecycle path formatting is tested where the platform permits it. A Windows-target compile check does not prove native path formatting.
- No release, tag, deployment, merge or publication authority is part of this change.
