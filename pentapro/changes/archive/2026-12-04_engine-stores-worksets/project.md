# PROJECT — I4 architecture

## Baseline

- Accepted Rust engine in `src/`: `main.rs` (native CLI + compat router), `native.rs` (I1), `compat.rs` (I2/I3 list/show/validate), `spec_parser.rs`, `validation_core.rs`, `validation_schema.rs`, `manifest.rs`.
- Tests in `test/cli.rs`, `test/compat.rs`, `test/differential.py`, `test/fixtures/`.
- Current compat surface is a hand-parsed argument router for three commands. I4 must grow it without destabilizing I1–I3.
- Pinned oracle source recovered at `/tmp/opencode/openspec-oracle`, commit `f1cd852f…` (see [matrix](oracle-matrix.md)).

## Module design

Keep one binary and a modular core; no async runtime, no background service.

```text
src/
  main.rs                 native CLI + `compat` entry routing only
  native.rs, manifest.rs  unchanged I1
  compat.rs               compat command dispatcher; item commands; main token routing
  compat/
    diagnostic.rs         shared severity/code/target/fix diagnostics
    root.rs               precedence, pointer read, store resolution, banners
    env.rs                global config/data dirs; injectable Env/Platform
    global_config.rs      config.json read model (defaultStore, openers)
    yaml.rs               strict YAML parse + canonical emit wrapper
    git.rs                bounded local git probes/writes
    openers.rs            builtin+config opener table
    store/
      mod.rs              ids, schemas, paths, managed-path guards
      registry.rs         locked atomic writes, conflicts, legacy `repos`
      setup.rs            store setup plan/execute/rollback
      operations.rs       register/unregister/remove
      inspect.rs          root health, metadata, git facts
      cli.rs              read-only list/doctor plus group dispatch
    workset/
      mod.rs              state, members, canonical serialization
      file_state.rs       locked atomic worksets state
      cli.rs              create/list/remove/open refusal
  validation_*.rs         unchanged I3
```

Rules:

- Pure decisions (id grammar, path joins, schema validation, precedence ordering, JSON models) are plain functions over injected inputs; filesystem/env/subprocess access stays at the edges.
- The token router (main/`compat`) produces a typed command; unsupported/deferred shapes fail before project access with a stable message and exit 2. It must keep the existing I2/I3 accepted permutations.
- Native `pentapro` never calls compat code or reads `openspec/`; the facade remains opt-in.
- No `unwrap()` on user input, env or I/O in production paths; errors carry code/target/fix.

## Dependency decision (approved 2026-12-04)

The store/workset/config formats are YAML. The repository has no YAML dependency today, and AGENTS.md forbids adding one without explicit approval. Options considered:

A bounded evaluation was run on 2026-12-04 in `/tmp/opencode/yaml-eval` and `/tmp/opencode/yaml-js` (outside the repository), comparing candidates against `yaml@2.8.3` (the pinned upstream parser) on representative store/registry/workset documents:

| Candidate | Version / license | Result |
|---|---|---|
| **`saphyr`** | 0.4.1, MIT OR Apache-2.0, rust 1.85 | **Selected and approved.** Active `saphyr-rs` project; README claims YAML 1.2 test-suite compliance. Pure Rust YAML 1.2, owned tree with insertion-ordered mapping, duplicate-key rejection, anchors/aliases resolved, merge key left as a literal `<<` (same as eemeli/yaml), core-schema scalars match (`yes`/`on` stay strings, `0o17`/`0x1f` integers), quoted/block/comments/flow documents parse. Dependencies with `default-features = false`: `hashlink`/`hashbrown`, `ordered-float`/`num-traits`, `saphyr-parser`/`arraydeque`/`thiserror`; no C/FFI. Pin the exact version; pre-1.0 API churn is a risk. |
| `serde_yaml_ng` | 0.10.0, MIT | Viable but drags `unsafe-libyaml` 0.2.11 (Rust port of libyaml with `unsafe`), `indexmap`, `itoa`, `ryu`; serde derive needed; no advantage for three small schemas. |
| `yaml-rust2` | 0.13.2, MIT OR Apache-2.0 | Pure Rust and viable; lower-level than the owned-tree API we need. |
| `serde-saphyr` | 3.0.0-rc.2 | Pre-release; avoid for an accepted increment. |
| `serde_norway` / `serde_yml` | forks | Same `unsafe-libyaml` lineage or low-version fork; no clear maintenance advantage. |
| Hand-written subset parser | — | Rejects valid hand-edited YAML and damages parity. Not recommended. |

**Decision (developer, 2026-12-04): approved `saphyr` 0.4.1.** Add **`saphyr = { version = "0.4.1", default-features = false }`** as the only new runtime dependency, wrap it in `compat/yaml.rs`, perform strict schema validation manually over `YamlOwned` (unknown keys, `version == 1`, string/number types, exactly one document), and keep canonical byte output under our own emitter. The crate's emitter is not used because it adds `---` and differs in quoting/trailing newline; the custom emitter must byte-match the oracle corpus.

Evaluation evidence is recorded in [yaml-evaluation.md](yaml-evaluation.md): the candidate matched the pinned `yaml` package on duplicate-key rejection, merge-key literal handling, anchors, YAML 1.2 core scalars, quoting, block scalars, comments and flow syntax for the corpus; exact malformed-message text remains the recorded divergence I4-D-03. Remaining risks: saphyr is pre-1.0 (pin the exact version and lockfile), parser edge cases still need the fixture corpus/fuzz controls, and the custom emitter's quoting rules need oracle byte tests. License is compatible with MIT; include attribution if distribution rules require it. Security: no C/FFI, but hand-edited YAML remains an attack surface; run `cargo audit`/RustSec against the resolved lockfile and bound parser input in the test harness. Build/runtime cost is small and offline after the lockfile is vendored/cached.

The dependency decision is recorded in `process.md` and was approved on 2026-12-04. If the lockfile audit or oracle fixtures later invalidate `saphyr`, implementation stops and the alternative needs its own approval; the zero-dependency fallback is a hand-written subset parser with an explicit, tested loss of YAML parity — not the default.

- Parse into owned structs with `deny_unknown_fields`, `version == 1`, exact field types; map parse/structure failures to the pinned wrapper codes (`invalid_store_registry`, `invalid_store_metadata`, `invalid_workset_file`) and targets/fixes.
- Emit the three canonical files with explicit serializers (fixed field order, two-space indent, LF, sorted maps) and byte-compare against oracle fixtures. If the crate's emitter cannot match a canonical fixture, add a small format-specific emitter rather than accepting a byte drift.
- Malformed-YAML parser detail is the recorded divergence I4-D-03; the stable wrapper/code/target/fix/exit/channel remain parity.

If the lockfile audit or oracle fixtures invalidate `saphyr`, implementation stops and an alternative requires its own developer approval; the spec stays valid.

## Environment model

```rust
struct Env {
    xdg_data_home: Option<OsString>,
    xdg_config_home: Option<OsString>,
    home: Option<PathBuf>,
    app_data: Option<PathBuf>,      // Windows model
    local_app_data: Option<PathBuf>,
}
enum Platform { Linux, MacOs, Windows }
```

`global_data_dir(env, platform)` and `global_config_dir(env, platform)` implement the pinned precedence. On Linux, `platform` is fixed; unit tests inject the others. `home` comes from `HOME` on Unix and the OS home on Windows (modeled). Path joins must preserve upstream behavior for relative `XDG_*` values (do not silently absolute-ize).

`global_config.rs` reads `config.json`: missing → defaults; invalid JSON syntax → defaults plus one warning per process; a valid non-object → defaults silently; expose `default_store: Option<String>` and raw `openers`. No writing.

## Root resolution algorithm

```text
resolve(selector, start, allow_implicit, env):
  if selector.store_path is set       -> error store_path_not_supported
  if selector.store is set            -> resolve_store(id, source=store)
  else:
    candidate = walk_up_for_openspec_dir(start)      # nearest ancestor with openspec/
    while candidate:
      classify(candidate): planning_shape? pointer_file?
      if planning_shape:
          warn if pointer exists; return root(candidate, nearest)
      if pointer_file:                                # config-only root
          if malformed -> invalid_store_pointer
          if store value -> resolve_store(value, declared), prefix errors
          return root(candidate, nearest)
      candidate = walk_up_for_openspec_dir(parent(candidate))
    if global defaultStore -> resolve_store(id, global_default), prefix errors
    registry = read registry (errors as store errors)
    if registry non-empty -> no_root_with_registered_stores (+ optional origin hint)
    if !allow_implicit -> no_openspec_root
    return root(canonical(start), implicit)
```

Details that are part of the contract:

- `walk_up_for_openspec_dir` starts at the directory of `start` (file → parent), canonicalizes existing paths, and only returns ancestors containing an `openspec/` **directory**.
- `classify` treats `openspec/specs` or `openspec/changes` as planning-shaped only when it is a directory **without** `.openspec-store/store.yaml`; that exclusion prevents the recommended `~/openspec/<id>` layout from making `$HOME` a phantom root.
- `resolve_store` order: id grammar → registry → identity metadata → metadata id match → root health (`openspec/` directory + `config.yaml`/`config.yml` file + no diagnostics) → canonical root. A store root's config content is not parsed for health.
- `declared` and `global_default` wrap the underlying error with their origin prefix and reshape only the unknown/no-registry fix, as pinned.
- The Git-origin hint runs only on the no-root error path, uses `git -C <canonical start>` with repository-location env vars removed, normalizes the repo basename to kebab, and only names a registered id; it never selects.
- Implicit-root policy is per command: `show`/single `validate` allow; `list` allows only when `<cwd>/openspec/project.md` exists; bulk validate keeps `false`.
- JSON models use `source` ∈ `store|declared|global_default|nearest|implicit`; `store_id` is present only for store-selected roots.

## Store data model and operations

Paths (under the resolved data dir):

```text
<store>/.openspec-store/store.yaml        version, id, remote?
<data>/stores/registry.yaml              version, stores{id:{backend{type,local_path,remote?,branch?}}}
<data>/stores/registry.yaml.lock         owner token, 0600
```

Schemas are strict; ids are kebab; registry entries are sorted by id on write; canonical metadata/registry output must match oracle bytes. The legacy top-level `repos` key is accepted on read and omitted on write.

Operation pattern:

1. **Resolve plan** without mutation: id/path, `~` expansion, path kind, git-mode decision, health/pointer/conflict checks, Git identity preflight, registry snapshot.
2. **Mutate with a ledger**: create missing root artifacts; write metadata; optional `git init`; optional initial commit; atomic registry update under lock. Record every created path and whether a commit landed.
3. **Rollback** on pre-commit failure in reverse order; remove a half-made `.git`; remove a directory this run created only when empty. Once a commit landed, do not delete durable files (only the registry write is retryable).
4. **Report** the typed result; warnings are data, not failures.

Registry locking mirrors the pinned contract: `create_new` lock file (0600) with an ownership token, 25 ms polling, 5 s deadline, never steal by age; on timeout return `store_registry_busy` with a stale-lock recovery fix. Reads are lock-free snapshots; writes are atomic temp+rename (0600) with cleanup.

Deletion order for `remove`: registry entry first (so no phantom registration), then folder deletion; a failed deletion leaves recoverable orphan files and a warning. Safety guards (root/home/symlink final component) are checked before the registry removal, so a refusal changes nothing.

## Workset data model

```text
<data>/worksets/worksets.yaml            version, worksets{name:{tool?,members[{name,path}]}}
<data>/worksets/<name>.code-workspace    derived, written only by `open` (deferred)
<data>/worksets/worksets.yaml.lock
```

Names kebab; member labels folder-safe, unique, paths absolute **lexically** (`path.resolve`, no `realpath`, so symlinked member paths round-trip as typed); members keep saved order; workset keys sorted on write. Writes are atomic with 0600. `create/list/remove` never touch member folders. The opener table is validated (builtins + global `openers`), but no process is spawned in I4.

## Git adapter

- Only local, fixed-argv commands: `init`, `var GIT_COMMITTER_IDENT`, `var GIT_AUTHOR_IDENT`, `add -- <pathspecs>`, `commit -m <message> -- <pathspecs>`, `rm --cached -r -f -q -- <pathspecs>`, and probes `rev-parse`, `status --porcelain`, `remote`, `remote get-url origin`, `ls-files -- <dir>`.
- No shell, no network commands, no credential helper invocation of our own; user hooks/signing may still run during `commit`, exactly as upstream. The **origin probe only** removes `GIT_DIR`/`GIT_WORK_TREE`/related variables so a hook-inherited repo override cannot substitute another repository; other probes and writes inherit the environment and address the target via `git -C`.
- Bounded execution: probe timeout 15 s, write timeout 120 s, output cap 16 MiB, reader threads to avoid pipe deadlock, kill on timeout, degraded facts reported as unknown (null), not false. Write timeouts must not SIGKILL during `commit` (index.lock cleanup).
- Git absence is a typed setup error or `null` doctor facts depending on the operation.
- `isGitRepositoryAtRoot` checks `<root>/.git` (file or directory) instead of `git -C` discovery, so a store nested in another repo is not misdetected.

## Managed-state path policy

Registry, store metadata and worksets files are Engine-managed state. Before any read-for-write or write, `lstat` the final component and its immediate managed parent (`stores`, `.openspec-store`, `worksets`): a symlink (including broken) is refused with `unsafe_managed_path` (target `store.registry`/`store.metadata`/`workset.file`, exit 1, command failure envelope, final/parent-specific message and fix). Unrelated ancestor aliases are allowed. This is the recorded divergence I4-D-09. Read-only root/config discovery keeps upstream `stat` semantics (a symlinked `openspec/specs` counts as planning shape); I2 spec-file containment rules remain unchanged.

## Error model

All in-scope errors are typed `Diagnostic { severity, code, message, target?, fix? }`. Root errors and store errors flow through the same JSON `status` envelope; command payload null-shapes differ (`list` includes `specs`/`root`; show/validate only `status`). Human rendering keeps the compat convention (`Error:`/`Fix:`; report-specific formatting for validate). Exit 2 is reserved for adapter/unsupported/deferred syntax before project access.

## Concurrency, races and recovery

- Registry/worksets writers serialize on the lock; readers may observe the previous complete file.
- Atomic rename gives readers a complete old or new file, not a torn write. No power-loss durability claim (upstream does not fsync the directory either).
- A path appearing between plan and execute (`store setup`) is refused with `store_setup_path_changed`; a registration changed between prepare and cleanup is refused with `store_registry_changed`.
- Orphan locks are never stolen; users get the exact path and a retry/delete fix.
- Crashes can leave temp files; they are dot-prefixed and never treated as state. Leftover created artifacts without a registry entry are reported/retried by rerun; the plan ledger avoids deleting pre-existing content.

## Risks and mitigations

| Risk | Mitigation |
|---|---|
| Root selection is subtle (phantom roots, declarations, symlinks). | Port the exact walk/classification and test each matrix row with real trees; no shortcut by config content. |
| YAML parser/serializer drift. | Strict schemas, canonical byte fixtures, recorded parser-detail divergence, differential corpus including quotes/escapes/comments. |
| Git subprocess hangs (network mount, pinentry, hooks). | Timeouts, output caps, reader threads, no-network argv, degraded doctor facts, explicit setup errors. |
| Destructive `store remove`. | Registry-first order, metadata/id checks, nested-store refusal, `--yes`, root/home/symlink guards, warnings instead of false success. |
| Widening compat breaks I2/I3. | Keep item modules intact; route only root/flag handling; treat the replaced root preflight as an explicit developer-approved fixture delta (PRODUCT "Superseded I2/I3 behavior"), not as "all tests unchanged"; run full I1–I3 item regression and differential suites. |
| Protected-test integrity while superseding the preflight. | The old assertions are updated only after developer approval, with new oracle fixtures and exact expected outcomes; no test is weakened to make an implementation pass. |
| Cross-platform paths. | Injectable model + Linux evidence; no claim beyond exercised runtime. |
| Windows locks/rename semantics. | Documented as unverified until I9; no conditional parity claim. |

## Alternatives considered

- A separate `pentapro store` native command: rejected for I4 because ENG-012 requires the compatibility facade to preserve upstream operands and filesystem layout; native store semantics can be designed later.
- Driving the upstream Node CLI as a subprocess: rejected (offline/self-contained, output parity, security).
- Deferring all stores to I5: rejected by the roadmap; I4 is the store/workset increment.
- Using `git2`/libgit2 instead of the git CLI: adds a large native dependency and build burden; the CLI matches the oracle's behavior and is already a declared operational dependency.
