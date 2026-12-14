# PROJECT — native factory architecture

Status: accepted scoped baseline, 2026-11-22.

The host main session is the principal exploration/orchestration agent. Six configured specialists handle specification review, implementation, verification, code review, retrospective and Git shipping. Six host adapter families preserve their declared model/effort and role identity conventions; actual native discovery must be verified in the adopting client.

PentaPRO owns specification content and five-pillar reconciliation; Software Factory owns change lifecycle and handoffs; Software Delivery owns tasks and implementation. UI Design authors proposed screens inside the active change, with root PRODUCT updates only during approved consolidation. Other specialist skills retain their existing domains and authority boundaries.

The fixed change records are change.md, product.md, project.md, production.md, proof.md and process.md. Baseline facts, proposed change intent, execution receipts and user acceptance are distinct. Preserve stable requirement/scenario IDs, before/after change intent and all unaffected scenarios. No configurable schema engine, additional orchestration model tier or replacement SDD utility is required. Existing initializer and record helpers are optional conveniences.

Decisions DEC-SDD-1 through DEC-SDD-6, alternatives and risks are preserved in the [accepted change design](../changes/archive/2026-11-22_native-sdd-process/project.md). Historical evidence and source attribution remain intact. Profiles and model statements are not isolation or correctness proofs.


## Rust Engine boundary

The optional Rust Engine lives alongside the skill collection at repository root, with executable `pentapro`. Native CLI services, filesystem controls and presentation do not make existing skills or factory operation depend on the binary. The [accepted I1 architecture](../changes/archive/2026-11-26_engine-foundation/project.md) records the JSON contract, guarded filesystem scope and limitations; OpenSpec compatibility remains future work. The statement above that no replacement SDD utility is required remains true for the skills-only route.


## OpenSpec read adapter I2

The Rust CLI has a separate read-only compatibility adapter and spec parser. Its limited root preflight, external directory-link behavior, pinned upstream semantics and intended refusal boundaries are in the [accepted architecture](../changes/archive/2026-11-27_openspec-reading/project.md) and [behavior contract](../changes/archive/2026-11-27_openspec-reading/product.md). Native I1 behavior and the skills-only route remain independent.


## OpenSpec validation adapter I3

A dedicated validation service reuses the source-compatible parser and conservative root preflight. Its pure core maps parse results and raw content to ordered structured issues; the command layer owns discovery, strict mode and output. JavaScript UTF-16 string semantics are preserved for thresholds, and `regex` is the only runtime crate added by I3. The typed validator's selected-read sequence may follow a capability-directory link and one final `spec.md` link (documented I3-006 divergence from I2 show). No Node runtime, subprocess, dynamic record execution or network is permitted. See the [accepted design](../changes/archive/2026-12-02_openspec-validation/project.md).


## Stores, worksets and root resolution I4

The compatibility router grows a store/workset/root subsystem: root precedence with `--store`/`--store-path`, XDG/global path resolution, registry and workset files written with advisory locks plus atomic temp-and-rename, legacy `project.md`/repos preservation, and Git-optional read paths. Mutation is constrained to the selected store root or the resolved global data directory; the only Git-index exception is `store setup`'s own scoped initial commit. See the [accepted design](../changes/archive/2026-12-04_engine-stores-worksets/project.md).


## Extended parity and integration surfaces I5

The Engine adds a static view renderer, an embedded completion registry with install/uninstall markers, a local version/install classifier, a global config/profile store with atomic 0600 writes, a pinned integration and tool catalog executed by skills-only `init`/`update` planners, interactive prompt flows, and an opener table for `workset open`. Captured upstream assets are bound by SHA-256 manifests. Existing I1–I4 behavior remains unchanged. See the [accepted design](../changes/archive/2026-12-05_engine-extended-parity/project.md).


## Task state, events, receipts and TDD I6

The Engine adds native run-scoped commands (`run`, `task`, `events`, `receipt`, `tdd`) in a delivered flat module layout: `src/run_state.rs`, `src/plan.rs`, `src/events.rs`, `src/receipts.rs`, `src/tdd.rs`, `src/strict_json.rs` and `src/time_util.rs`, routed by `src/main.rs`. The archived I6 [design](../changes/archive/2026-12-07_engine-task-state/project.md) records the original module sketch; the delivered layout is flat and behavior is governed by its [oracle matrix](../changes/archive/2026-12-07_engine-task-state/oracle-matrix.md). Run state and events remain v1-compatible with the Python helpers under one shared `.run.lock`; `plan.json` and `tdd.jsonl` are Engine-owned run-directory records excluded from the source fingerprint. The Engine refuses symlinked, hard-linked or non-regular state, active Git operations, and detached HEAD where the helper requires a branch. Only the explicit `receipt exec` argv is spawned, with no shell and caller-owned effects. See the [accepted design](../changes/archive/2026-12-07_engine-task-state/project.md).

## Approval-bound closeout I7

The Engine adds `change`, `closeout` and `delivery` native surfaces routed from `src/main.rs` to `src/closeout/`: `mod.rs` owns context, safe paths, bounded ID/link checks, status/reconcile and CLI plumbing; `approval.rs` the immutable approval/cancellation chain; `consolidation.rs` staged plans, hashes, ID preservation and plan copies; `archive.rs` dated move/update with collision refusal; `delivery.rs` the read-only plan, append-only ledger and verification; and `transaction.rs` the journal, backups, per-file publication and rollback/complete recovery. Since I12, new targets publish through a deterministic temp plus `hard_link` (no-clobber) and existing targets through temp plus `rename`, with observed-hash/identity reconciliation and parent-directory sync on Unix (see [transaction assurance I12](#transaction-assurance-i12)). Engine-owned records live under `docs/agents/runs/<run>/approvals/`, `closeout/plans/`, `closeout/transactions/` and `delivery.jsonl`; they are excluded from the source fingerprint and never alter `run.json` or `events.jsonl` v1. Mutations share the I6 `.run.lock`, while `closeout status/reconcile`, `delivery plan` and `delivery verify` are read-only. No process spawn, Git mutation or network call is added. See the [accepted design](../changes/archive/2026-12-08_engine-approved-delivery/project.md).

## Host/setup/bundle/lessons/profile/metrics I8

The Engine adds native `host`, `setup`, `bundle`, `lessons`, `profile` and `metrics` families routed from `src/main.rs`; none reaches the compatibility facade. `src/factory.rs` owns the shared envelope, argument parsing, findings/`--strict` exit convention and human-output sanitization. `src/host.rs` owns the six-directory catalog, bounded Markdown/TOML metadata and diagnose comparison; `src/bundle.rs` the SHA-256 inventory and manifest comparison; `src/lessons.rs` record and candidate validation; `src/profile.rs` the mandatory assurance policy; `src/metrics.rs` the append-only run-local ledger; and `src/setup.rs` plan canonicalization, authorization binding, the strict journal with staging/backups, per-file publication through the shared no-clobber/replace primitives and explicit rollback/complete. Setup journals and authorization copies live under `docs/agents/runs/<run>/setup/<plan-id>/`; setup targets stay outside run records. See the [accepted design](../changes/archive/2026-12-09_engine-host-automation/project.md).

## Full parity, cross-platform and distribution I9

The Engine completes the OpenSpec 2.2.0 compatibility facade and adds the I9 distribution surface. `src/compat/` gains `delta.rs` (one shared ADDED/MODIFIED/REMOVED/RENAMED model used by validation and archive), `txn.rs` (root-exclusive `.pentapro-engine.lock`, durable `.pentapro/archive/<txn>/journal.json` with before/after hashes and backups, explicit rollback/complete recovery), `tui.rs` (crossterm interactive `view` with static fallback), and completed `status`, `instructions`, `schema`, `context`, `feedback`, `audit` and legacy-alias modules. `src/platform.rs` centralizes the platform differences (file identity, single-link checks, private-create modes, executable bits, `OsString` conversion, same-file comparison) and the affected modules are `cfg`-split instead of importing Unix APIs unconditionally. The parity inventory is the consolidated [ledger](../proof/parity-ledger.json) projected into `docs/agents/runs/engine-full-parity/capability-matrix.md`; `scripts/engine/release_manifest.py` and `perf.py` own release and performance evidence. No daemon, network dependency, model call or new subprocess surface is added; the accepted I4/I5/I6 effects remain unchanged. I11 later replaced the Windows single-link no-op and `child.kill()`-only cleanup; see [runtime hardening I11](#runtime-hardening-i11). See the [accepted design](../changes/archive/2026-12-10_engine-full-parity/project.md).


## 1.0 readiness tooling I10

I10 adds evidence tooling, not Engine behavior. `scripts/engine/advisory_review.py` parses the TOML front matter of a pinned RustSec checkout and fails closed on a missing, empty or malformed database; the CLI parses arguments before removing a stale output and is covered by a `main()` regression test. `scripts/engine/perf.py` observes the existing archive transaction with `strace` to measure the post-lock planning interval without adding a dry-run surface; `scripts/engine/capability_matrix.py` reads the package version from `Cargo.toml`; and the engine workflow builds a distinct previous artifact for the install/upgrade/remove/rollback smoke and enforces strict parity. The Engine source, the compatibility facade and the accepted I1–I9 module boundaries are unchanged.

## Post-I10 reconciliation

The reconciliation repairs the advisory CLI entrypoint and its tests, makes `run_events.py summary` read-only across a branch change while keeping `append` strict, extends script-inventory scope to `scripts/engine/`, and synchronizes the I10 archive and collection documents. It does not change the Engine source, facade, stored formats or dependencies. See the [reconciliation run](../../docs/agents/runs/engine-i10-reconciliation/run.json).

## Runtime hardening I11

I11 changes existing modules without a new command family, record format or runtime crate. `src/platform.rs` replaces the Windows hard-link no-op with handle-based `single_link_path`/`single_link_file` queries (minimal `cfg(windows)` FFI, reparse-aware `nofollow`, fail-closed query errors) and migrates all 22 guarded call sites in 13 files; `src/receipts.rs` resolves an absolute System32 `taskkill.exe`, bounds its wait, applies `child.kill()` unconditionally before `child.wait()`, publishes receipts through a unique `create_new` temp with cleanup, and validates `--repo` as an existing directory without changing path resolution; `src/strict_json.rs` enforces `MAX_DEPTH = 128` with a parser-level error while callers keep their existing error codes; `src/run_state.rs` returns usage exit 2 for a missing `--run-id`. The pinned facade, native record schemas and `Cargo.toml`/`Cargo.lock` dependency set are unchanged. See the [accepted design](../changes/archive/2026-12-10_engine-runtime-hardening/project.md).

## Transaction assurance I12

I12 hardens the existing journals without a new command family, journal field or output schema. `src/platform.rs` adds `open_read_nofollow` (Unix `O_NOFOLLOW|O_NONBLOCK`; Windows reparse-point flag), handle-based `file_identity`/`link_count_file`/`is_reparse_file` and Unix `sync_dir`; `src/closeout/mod.rs` adds the handle-validated transaction reader, the publication state machine (`publication_temp`, `cleanup_publication_temp`, `publish_new`, `publish_replace`, `remove_file_durable`) and durable `atomic_write_bytes`; `src/closeout/transaction.rs` adds observed-hash reconciliation, move completion, archive empty-directory cleanup and the full completion/rollback matrix; `src/setup.rs` applies the same reader, `created`/`skipped` precedence and publication rules; `src/tx_fault.rs` is a debug-only crash seam. Journals remain v1. See the [accepted design](../changes/archive/2026-12-11_engine-transaction-assurance/project.md).

## OpenSpec 2.3.0 parity refresh I13

I13 adds the shared resolved-root project-config reader and lifecycle resolver without a daemon, cache, network call or process launch. `src/compat/project_config.rs` owns `openspec/config.yaml`/`.yml` resolution, forgiving context/rules/guidance/reference parsing, strict lifecycle validation (including duplicate top-level detection across block, flow and standalone node-property spellings), pointer-only repository rejection, envelope escaping and inline sanitization. `src/compat/references.rs` projects the local store registry into the referenced-store index and `context` working set, including diagnostics and the 50 KiB rendered cap. `src/compat/lifecycle_cmd.rs` owns read-only `lifecycle actions`; `instructions_cmd.rs` routes `create`/`apply`/`archive` and artifact inputs; `context_cmd.rs` emits member objects; `validate_cmd.rs` adds the lifecycle config finding; `yaml.rs` unwraps tags for scalar/mapping/sequence access; `root.rs` keeps pointer resolution forgiving of lifecycle-only document errors. The compatibility target, assets and completion registry are pinned to 2.3.0, and `pentapro/proof/parity-ledger.json` owns the merged 363-row claim with the historical 2.2.0 registry snapshot retained as evidence. See the [accepted design](../changes/archive/2026-12-14_openspec-parity-refresh/project.md) and [reconciliation run](../../docs/agents/runs/engine-i13-reconciliation/run.json).
