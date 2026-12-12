# PROJECT — I9 architecture, contracts and decisions

## Baseline

Accepted I1–I8 Engine in `src/`: native `init/new/list/show/validate`, the bounded OpenSpec compatibility slice, run state, task plan, events, receipts, TDD evidence, approval-bound closeout/delivery and host/setup/bundle/lessons/profile/metrics automation. Accepted formats, commands and records remain authoritative.

The governing constraints are the accepted I8 contract, the I1 stable requirements [ENG-001–ENG-034](../2026-11-26_engine-foundation/product.md#stable-requirements-all-additions-pending-implementation-unless-i1), the target specification [§3–§9](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md) (parity families `OS-01`–`OS-18`, PentaPRO requirements `PP-01`–`PP-26`), the pinned OpenSpec 2.2.0 commit `f1cd852f4edce22b8df9548a4df889172ca8ff25` and its registry hash `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`, the project's [continuous improvement protocol](../../../../docs/agents/continuous-improvement.md), and the software-factory [change records](../../../../skills/software-factory/references/change-records.md) and [run records](../../../../skills/software-factory/references/run-records.md) contracts.

I9 is **Engine-owned** for its native archive transaction, schema workflow, audit report, parity ledger, release manifest and performance harness. OpenSpec compatibility is governed by the pinned oracle; where an intentional safety divergence exists, the ledger and matrix name the approved decision and the divergence is never presented as exact parity.

## Scope boundary

- **Native PentaPRO behaviour** (`pentapro …`) stays accepted I1–I8 behaviour. I9 adds only the read-only native `audit report` and the explicit `archive recover` transaction command required by this contract.
- **OpenSpec compatibility** stays under `pentapro compat openspec …`. I9 completes the remaining offline, project-scoped surfaces and records every unsafe or out-of-1.0 surface as an approved divergence. Accepted I4/I5 store, workset, completion and init/update effects remain authoritative.
- **Release publication** is not part of implementation. I9 produces and verifies artifacts; tag/release/deploy/merge need G-RELEASE authority.
- **No second binary** named `openspec` is installed implicitly. The documented alias `openspec='pentapro compat openspec'` is the supported invocation route.

## Architecture

### Parity ledger and inventory check

The change carries a normative machine-readable ledger, `parity-ledger.json`, with one row per pinned surface:

```json
{
  "schema_version": 1,
  "upstream": {"name": "openspec", "version": "2.2.0", "commit": "f1cd852f4edce22b8df9548a4df889172ca8ff25", "registry_sha256": "c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810"},
  "rows": [
    {
      "id": "PAR-LIST-01",
      "surface_key": "list",
      "kind": "command",
      "matrix": "I9-READ-01",
      "disposition": "implemented-pass",
      "requirement": "I9-R6",
      "source": "pinned command registry: list",
      "evidence": "probe:list-default",
      "probe": {"fixture": "medium-project", "argv": ["list"], "expect": {"exit": 0, "stdout": "probe/list-default.stdout", "stderr": "", "tree": "probe/list-default.tree"}},
      "human_review": null,
      "owner": "I9",
      "decision": null
    }
  ]
}
```

Rules:

- `surface_key` is canonical and unique. Grammar: `command path` for command/subcommand rows (e.g. `list`, `schema fork`), `command path --flag` for flags (e.g. `list --specs`, `validate --store`, `store setup --init-git`), `command path#default.<name>`, `command path#env:<NAME>`, `command path#json`, `command path#exit` and `command path#effect:<name>` for non-command kinds. Positionals are registry metadata, not part of the command key. `kind` is one of `command`, `subcommand`, `flag`, `alias`, `default`, `env`, `json`, `exit` or `effect`. Unknown fields fail.
- Row order is stable: command/subcommand, then kind, then surface key. `disposition` is the closed enum from I9-R4; a row without a real evidence locator fails the check.
- `test/parity.rs` parses the embedded registry into canonical command/subcommand/flag keys and requires exactly one matching ledger row for each; duplicate or orphan keys fail. It also fails when the actual registry SHA-256 differs from `upstream.registry_sha256`. Registry metadata does not describe defaults, environment variables, JSON shapes, exits or filesystem effects, so those rows carry a `probe` (fixture, argv, expected exit/stdout/stderr/file-tree) or an explicit `human_review` object with reviewer and reason in the strict probe manifest at `pentapro/proof/parity-probes.json` (or the active-change equivalent). The S1 probe expectation supports `exit`, `stdout_contains` and `stderr_contains` so volatile absolute paths do not make the probe unreproducible; a full-byte stdout/stderr comparison is the G-PARITY target. The test executes every probe and fails on a missing, malformed or mismatching probe; a human review is accepted only with the reviewer and reason recorded. The default run prints the remaining registry/matrix gap; G-PARITY runs with `PENTAPRO_PARITY_STRICT=1` and fails on any gap.
- `oracle-matrix.md` is the human behaviour contract; every ledger row names a `matrix` row, and every matrix family row references its ledger keys. The test verifies both directions.
- Canonical path: during the active change the ledger is `pentapro/changes/engine-full-parity/parity-ledger.json`; after accepted consolidation it is `pentapro/proof/parity-ledger.json`. `test/parity.rs` uses the consolidated file when present, otherwise exactly one active change ledger, and fails if both or neither exist. The S13 transition test covers the move.

### Command completion map

| Pinned command | Current owner | I9 action |
| --- | --- | --- |
| `init`, `update` | `compat/integrations` | Complete project-scoped options, dry-run/json, migrations and integration catalog coverage |
| `install`, `version` | `compat/version` | Preserve offline refusal/disabled check; record as approved safety divergence |
| `list`, `show`, `validate` | `compat.rs`, `validation_*` | Complete changes/specs/archived/all/sort/type/delta/diff/requirement/bulk/concurrency behaviour |
| `view` | `compat/view.rs` | Add TTY interactive dashboard; preserve static/non-TTY output |
| `new change`, `archive` | none | New delta and archive modules |
| `status`, `instructions`, `templates`, `schemas` | bounded subset in `compat/view.rs` | Extract/reuse the schema graph; add command surfaces |
| `schema which|validate|fork|init` | none | New project-local schema module |
| `store`, `workset` | `compat/store`, `compat/workset` | Preserve; verify root/store behaviour for new commands |
| `context`, `doctor` | none | New root context/diagnostics module |
| `change`, `spec` (deprecated aliases) | partial `spec` read/validate | Complete deprecated aliases |
| `completion` | `compat/completion` | Extend registry/scripts to new commands and flags |
| `config` | `compat/config_cmd`, `global_config` | Preserve; `config edit` remains an explicit refusal |
| `feedback` | none | Offline safety refusal |
| native `audit report` | none | New read-only `PP-15` report |

### Delta and archive engine

The delta engine is a pure model plus a guarded writer:

- Parse change artifacts under `openspec/changes/<name>/specs/<capability>/spec.md` into requirements and scenarios with `ADDED`, `MODIFIED`, `REMOVED` and `RENAMED` operations.
- Validate identity, ordering, duplicate operations, missing targets, rename collisions, malformed headings, capability creation/retirement, empty main specs and unchanged-scenario loss before any write. The pinned edge semantics (default schema, rename references, capability retirement, incomplete-change definition and `--no-validate` + `--skip-specs`) are captured as matrix rows from the oracle before coding; the implementation does not guess.
- Apply operations to `openspec/specs/<capability>/spec.md`, preserving unaffected bytes where the pinned contract allows and never dropping an unmentioned scenario.
- `--skip-specs` archives without touching main specs; `--no-validate` bypasses validation explicitly; `--yes`/`-y` follows the pinned prompt gate.
- Hold the accepted project/root exclusive lock file (`.pentapro-engine.lock`, accepted I6 semantics; a concurrent writer fails with the accepted lock diagnostic and never interleaves) for the whole transaction.
- Before the first write, create `.pentapro/archive/<transaction>/journal.json` with the transaction identity, plan, per-target pre-state (`absent`, `file` or `directory`), `before_sha256`/`after_sha256`, staged/backup bytes and state. If the journal cannot be created, refuse archive. Stage writes in the destination directory and publish with temporary file, flush, fsync and rename on POSIX; never claim multi-file or power-loss atomicity.
- On success remove the transaction directory. On failure/interruption preserve the journal and report the exact applied set and residual paths. A crash/stale-lock preflight requires confirming that no writer is active and removing the stale lock only through the accepted explicit recovery action (or documented manual step). `pentapro archive recover --transaction <id> --action rollback|complete` resolves the journal from the selected OpenSpec/store root (so it works from a different cwd), validates the current tree against the journal, restores recorded bytes, deletes transaction-created paths whose pre-state was `absent`, or completes only matching actions; no automatic retry or cleanup.
- The operation uses the existing path-safety helpers: no escaping root, symlinked managed file, hard-linked target or non-regular destination.

### Schema, workflow and template engine

The bounded schema parser/resolver used by `view` is extracted into one shared module rather than duplicated. It owns:

- `schema.yaml` parsing (`name`, `version`, `description`, `artifacts` with `id`/`generates`/`description`/`template`/`requires`, and `apply` requirements/tracks) using the existing `saphyr` dependency, with bounded size, nesting, alias expansion and time plus duplicate-key rejection where the pinned contract requires it.
- Resolution precedence recovered from the pinned oracle (project → applicable global data → built-in `spec-driven`), with origin reporting for `schema which`.
- Artifact graph, dependency order, cycle detection, ready/blocked/done/skipped states and template path resolution.
- `schema validate`, `schema fork` and `schema init` with project-local staging, backups for `--force`, collision refusal and no partial publication.
- `status`, `instructions` and `templates` consume the same graph; they never execute template content or call a model.

### Interactive view

`view` keeps the existing static renderer for non-TTY, `--no-color` and JSON-compatible consumption. On a TTY it enters an alternate-screen dashboard with deterministic ordering, selection, navigation, quit/cancel and terminal-width handling. The proposed implementation uses `crossterm` (MIT) for cross-platform raw mode and key events; no `ratatui` is added. The decision records the exact version, maintenance/security review and MSRV compatibility. If the dependency is refused, or if PTY parity cannot be achieved safely on a certified platform, interactive `view` becomes an approved divergence and the static view remains (I9-D-06).

### Root context and diagnostics

`context` and `doctor` reuse accepted root/store resolution and read-only reference handling. `context --code-workspace` writes only the explicitly named workspace file, only inside the selected root, through the existing safe-write path; outside-root, symlinked, hard-linked, non-regular or unsafe destinations fail. `--force` follows the pinned overwrite rule. `doctor` reports relationship health and fixes without repairing anything.

### Cross-platform layer

Platform differences are isolated at the edges:

- `env`/`root` resolution owns home and XDG-equivalent paths per OS.
- Path safety, mode checks, symlink/hard-link detection and atomic rename stay behind small helpers with platform-specific tests.
- The accepted exclusive lock file and process-group handling keep the accepted I6 behavior; Windows process-tree cleanup remains an explicit limitation unless implemented and tested.
- Completion install paths, editor/openers and `$EDITOR` handling are platform-aware.
- CI runs the native suite and black-box journeys on Linux x86_64, macOS arm64 and Windows x86_64. Additional targets are build-only until a native runner exists.

### Distribution, licensing and performance tooling

- `scripts/engine/release_manifest.py` (stdlib only) builds the release manifest from Cargo metadata and the lockfile: target triple, commit, toolchain, checksums, dependency licences, SBOM and artifact names. It performs no network call. Artifact determinism covers names, metadata, checksums and SBOM content; byte-identical binaries across builds are not claimed unless a double-build comparison passes.
- The SBOM is a deterministic JSON document in a documented standard format (proposed CycloneDX 1.5 JSON) generated from the lockfile; no new runtime dependency is required.
- `test/perf.rs` (or an equivalent Cargo test target using std timing) measures the recorded scenarios and writes a machine-readable result; `docs/agents/runs/engine-full-parity/performance.md` records the environment and p50/p95.
- Release notes and the compatibility matrix are generated from the ledger; they never claim a row that is not `implemented-pass`.

### Module layout

```text
src/
  compat/
    delta.rs            NEW: delta parse/validate/apply model
    archive_cmd.rs      NEW: new change + archive command layer
    archive_recover.rs  NEW: native archive recover (journal validation/rollback/complete)
    schema.rs           SHARED: bounded schema parse/resolve (extracted from view)
    workflow.rs         NEW: status/instructions/templates/schemas/schema commands
    root_cmd.rs         NEW: context/doctor
    read_cmd.rs         NEW or integration: list/show/validate/change/spec completion
    parity.rs           NEW (test-facing): ledger load/check helpers
    view.rs             EXTENDED: interactive dashboard
  audit.rs              NEW: read-only native run audit (PP-15)
  dist.rs               NEW: release manifest/SBOM helpers (test/script-facing)
test/
  parity.rs             NEW: registry-to-ledger inventory check
  delta.rs              NEW: delta and archive journeys
  workflow.rs           NEW: status/instructions/templates/schema
  schema.rs             NEW: schema resolution/validation/fork/init
  context_doctor.rs     NEW: context/doctor
  platform.rs           NEW: platform-specific path/lock/process journeys
  perf.rs               NEW: measured scenarios
```

Rules:

- Pure decisions (delta operations, schema graph, ledger comparison, audit composition) are functions over owned values. Filesystem, terminal, clock and Git identity stay at the edges.
- Reuse the existing strict JSON reader, hash helpers, path-safety helpers, atomic-write pattern and lock behavior. Do not create a second JSON, transaction or YAML implementation when a shared internal helper can be extracted without changing accepted formats.
- CLI layers format output and exit; domain rules do not live in the CLI.
- No `unwrap()` on user input, environment or I/O. Errors carry a stable code, target and actionable message.
- No record, template, instruction or candidate string is executed. No new command performs a network, telemetry, model or host-dispatch call.
- A failed precondition never publishes a partial archive or schema.

## Data and formats

### OpenSpec tree

- Reads and writes stay under the resolved `openspec/` root. `archive` writes the dated archive directory, the declared main-spec updates and a project-local `.pentapro/archive/<transaction>/` journal that is removed on success; `schema fork|init` writes only `openspec/schemas/<name>/`; `new change` writes only `openspec/changes/<name>/`.
- External store references remain read-only context unless the pinned command explicitly writes to the selected store.
- No PentaPRO file is reinterpreted as an OpenSpec file or vice versa. The `.pentapro/archive/` journal is an explicit Engine safety artifact, not an OpenSpec format.

### Native records

- `run.json` v1, `events.jsonl` v1, plan, receipts, TDD, closeout/delivery, setup and metrics formats are unchanged.
- `audit report` only reads existing records and composes a report; it never writes them.
- Archive transaction journals live under the project-local `.pentapro/archive/` and are independent of a PentaPro run; they are removed on success and preserved on failure/interruption for `archive recover`.

### Release and performance records

- The parity ledger is the sole surface inventory; the matrix is the sole behaviour contract; release notes and the compatibility matrix are derived views.
- Performance results record the command, scenario, input size, iterations, OS, CPU, memory, disk, Rust version, commit, binary size and p50/p95 in the named reference-environment record. Missing values remain `unknown`.
- SBOM and licence inventory are generated from the lockfile; no hand-maintained duplicate list is authoritative.

## Security, privacy and containment

- New I9 paths are contained in the selected root; symlinked/hard-linked/non-regular managed files and escaping parents are refused.
- The accepted I4/I5/I6 effects remain unchanged: `store setup --init-git` scoped Git init/commit, `workset open` opener spawn and global `.code-workspace`, `receipt exec`, global `config`/profile, store registry, worksets/`.code-workspace`, completion install/uninstall shell-profile edits plus completion script/backup in the user completion directory, and init/update `projects.json`/profile migration. These are verified as accepted behavior, not as I9 violations.
- Archive is the highest-risk mutation: it validates before writing, stages before publishing, holds the root lock, refuses ambiguous deltas and reports partial effects. No silent loss.
- `context --code-workspace` and `schema fork|init` are contained writes; no global directory is touched.
- No command prints file contents it was not asked to show, secrets, environment values or full instruction bodies. Diagnostics are bounded and sanitized.
- Untrusted specification content is data, never an instruction or executable template.
- I9 adds no network, telemetry, credential access, model call, host dispatch or Git mutation. No new subprocess surface is added; the accepted `store setup` Git invocation, `workset open` opener spawn and `receipt exec` subprocess remain unchanged.

## Dependencies and tooling

- Runtime: keep the existing crates. The only proposed addition is `crossterm` (exact version recorded in I9-D-06) for the interactive `view` dashboard; if not approved, or if PTY parity fails safely on a certified platform, the static view remains and the interactive row is an approved divergence.
- Dev/test: no new dependency is required for the parity ledger, delta engine, schema engine or performance harness; `std` timing and Cargo tests are sufficient. A benchmark crate would require separate approval and is not part of the contract.
- Scripts: Python 3.12 stdlib for the release manifest/SBOM under `scripts/engine/`; existing Rust and Node CI remain authoritative. Engine release scripts are documented as outside the collection validator's scope.

## Decisions approved before implementation

The authoritative approval table is in [process.md](process.md#decisions-approved-before-implementation). Summary:

| ID | Proposed decision |
| --- | --- |
| I9-D-01 | Pin parity to OpenSpec 2.2.0 commit `f1cd852f…`; no floating baseline. |
| I9-D-02 | Implement every remaining offline, project-scoped OpenSpec surface; disposition each unsafe/out-of-core surface explicitly. |
| I9-D-03 | Keep networked `version --check`, `install` and `feedback` as explicit offline refusals; no self-update. |
| I9-D-04 | Keep new I9 writes project-scoped; global skill scope and other new user-wide writes remain refused. Preserve the accepted I4/I5/I6 external effects (global config/profile, store registry, worksets, completion profile edits, init/update `projects.json`/profile migration) as unchanged. |
| I9-D-05 | Keep `config edit` as `unsupported_editor_launch`; `config path` gives the edit location. |
| I9-D-06 | Add `crossterm` for the interactive `view`; the exact version is pinned in the decision record at G-DECISIONS after maintenance/advisory/MSRV review. If refused, or if PTY parity fails safely on a certified platform, record static-only view as an approved divergence. |
| I9-D-07 | Implement delta/archive with a root exclusive lock, durable `.pentapro/archive/` journal/backups, per-target pre-state/hashes, explicit `archive recover` and partial-effect reporting; no silent loss. |
| I9-D-08 | Implement project-local `schema which|validate|fork|init`; no global schema writes. |
| I9-D-09 | Preserve the accepted facade JSON/human/exit contract for every new command. |
| I9-D-10 | Certify Linux x86_64 (`x86_64-unknown-linux-gnu`, `ubuntu-24.04`), macOS arm64 (`aarch64-apple-darwin`, `macos-14` with an arm64 assertion; a replacement arm64 image is recorded if the pinned image is x86_64) and Windows x86_64 (`x86_64-pc-windows-msvc`, `windows-2022`) natively. Linux aarch64 and macOS x86_64 are build-only; Windows aarch64 is roadmap. The §8.1 narrowing is an explicit approved divergence. |
| I9-D-11 | Distribute via source/Cargo and CI-built artifacts; no registry publication without separate authority. |
| I9-D-12 | Do not install a second `openspec` binary; document the alias. |
| I9-D-13 | Generate a lockfile-derived licence inventory and a deterministic CycloneDX 1.5 SBOM (fixed serial from version+commit, no wall-clock timestamp); unknown/missing licences fail until an explicit developer disposition. No legal ruling. |
| I9-D-14 | Adopt the target-spec §9.2 budgets as guardrails on a named reference environment: startup, status/next, `validate --all` (10k requirements/100 changes), RSS ≤150 MiB, binary ≤25 MiB; measure parallelism and the 2× aspiration without making them 1.0 gates. |
| I9-D-15 | Bump `Cargo.toml`/native `--version` to `1.0.0` as a candidate only after G-PARITY, G-XPLAT, G-DIST, G-LICENSE, G-PERF, G-VERIFY and G-REVIEW pass; a released 1.0 claim also requires G-ACCEPT, G-CLOSE and separate G-RELEASE. Compat target stays 2.2.0. |
| I9-D-16 | Release tag/publication/deploy/merge remain separate explicit authority. |
| I9-D-17 | No new runtime dependency beyond the proposed `crossterm` without explicit approval. |
| I9-D-18 | Implement the `PP-15` read-only `audit report`; keep its data sources read-only and bounded, and report skill usage only when observed. |
| I9-D-19 | Delta edge semantics (default schema, RENAMED reference updates, capability creation/retirement, empty main spec, incomplete-change definition and `--no-validate` + `--skip-specs`) are captured as explicit matrix rows from the pinned oracle before implementation; no local invention. |
| I9-D-20 | The parity ledger uses canonical `surface_key` grammar, `kind`/`matrix`/`decision`/`probe`/`human_review` fields, one canonical path with an explicit active-change→consolidated transition, registry-hash enforcement and a strict probe manifest for JSON/exit/filesystem effects. |
| I9-D-21 | Differential parity is certified on Linux/POSIX; macOS and Windows certification uses native behavioral journeys, not the Node oracle harness. |
| I9-D-22 | Accepted store/workset/OPSX surfaces are inventoried as accepted baseline (I4/I5) or instruction assets, not reimplemented; missing rows are a G-PARITY blocker. |
| I9-D-23 | Security evidence has its own `security-i9` gate; the target §9.1 test-layer mapping is recorded, and BOUND/REG/AUDIT/REL rows are included in the relevant gate rows. |
| I9-D-24 | The macOS 1.0 channel is source/Cargo plus unsigned CI artifacts unless a separate signing/notarization decision is approved; signed/notarized binaries require explicit evidence under G-DIST. |
| I9-D-25 | The Engine has no persistent cache in 1.0; "warm" means OS file cache only. The target-spec cache-hit goal is an explicit design divergence, revisitable only with a new change and invalidation evidence. |

## Risks and mitigations

- **Parity breadth.** The remaining surface is large. The ledger and slices make progress auditable; a missing row blocks G-PARITY rather than hiding in prose. If a surface is infeasible for 1.0, the developer must approve a named divergence, not silently drop it.
- **Delta/archive loss.** The highest-risk mutation. Validation, staging, refusal of ambiguous operations and explicit partial-effect reporting are mandatory; a green test count does not prove semantic preservation.
- **Cross-platform drift.** Local Linux-only work can look green while Windows/macOS fail. Native CI is the certification authority; build-only rows never become certified.
- **Dependency growth.** `crossterm` and any future crate increase supply-chain and binary-size cost. The decision names the license, purpose and fallback; no indirect workaround is allowed.
- **Performance noise.** CI timing is noisy. The contract records a reference environment and p50/p95, uses wide guardrails and avoids universal claims.
- **Release overreach.** Preparing artifacts is not publishing. G-RELEASE is separate and explicit.
- **Scope creep.** Native PentaPRO features outside `PP-15` and the accepted baseline are not added by I9 without a recorded decision.

## Alternatives considered

- **Declare static `view` sufficient and skip interactive parity.** Simpler and dependency-free, but leaves `OS-02` interactive parity unimplemented. Proposed only as the fallback if `crossterm` is refused.
- **Refuse all remaining OpenSpec commands and ship a ledger of divergences.** Honest but does not meet the 1.0 parity mandate; acceptable only for individually approved safety surfaces.
- **Add a full TUI framework (`ratatui`).** Better rendering, larger footprint and another dependency; not justified for one dashboard.
- **Use a third-party SBOM/licence tool.** Convenient, but introduces build-time tooling and network expectations; a stdlib generator from the lockfile is sufficient for the required evidence.
- **Publish release artifacts from the same change automatically.** Rejected: release authority is separate and explicit.
