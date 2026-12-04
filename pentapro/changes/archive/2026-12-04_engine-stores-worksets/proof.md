# PROOF — I4 verification plan

## What must be proven

I4 is proven when, on a fixed reviewed snapshot:

1. Every **S** row in [oracle-matrix.md](oracle-matrix.md) has a differential case with captured oracle behavior (status, stdout, stderr, JSON/document shape and file-tree effects) and the Engine matches after only the declared normalization.
2. Every **D/O/X** disposition is explicit in the product surface and tested as a refusal or recorded divergence; no deferred feature can masquerade as success.
3. I1–I3 **item** behavior is unchanged (native CLI, list/show/validate discovery, parsing, validation rules/order, strict mode); the I2/I3 conservative root preflight is deliberately superseded only for the three bound commands, with the affected protected fixtures updated under explicit developer approval and replaced by I4 oracle cases. No other accepted test is weakened.
4. Mutating operations are safe at the filesystem level: preserved bytes, created-path ledger, rollback, locking, atomic writes, no member-folder writes, and a nonroot permission case.
5. The full repository gates pass and independent spec/verification/review roles record evidence.
6. The matrix is source-derived until the pinned oracle is built and captured; a row is not "passed" before that capture. G-SPEC also requires the developer decisions listed in [process.md](process.md#decisions-before-implementation).

## Gates

| Gate | Required before | Evidence | Status |
|---|---|---|---|
| G-SPEC | Dependent implementation | 5-pillar contract complete; matrix recovered; `factory_spec` review recorded; findings resolved on a fixed snapshot | Passed (`spec-i4-04`; re-confirmed by `verify-i4-02`/`review-i4-02`) |
| G-IMPL | Verification/review | Rust slices with RED/GREEN; differential + isolation harness; docs/tests updated | Passed (221 tests; 314 differential PASS/0 FAIL, 24 normalizations; logs `/tmp/opencode/i4-orchestrator-diff2.log`) |
| G-VERIFY | Developer acceptance | `factory_verifier` report on the integrated snapshot with commands/results/limits | Passed with documented gaps (`verification-i4-02.md`; code snapshot `92678f79…`) |
| G-REVIEW | Developer acceptance | Fresh `factory_reviewer` on the same snapshot; blocking findings resolved or explicitly accepted | Passed with non-blocking findings (`review-i4-02.md`; code snapshot `92678f79…`) |
| G-ACCEPT | Consolidation/archive/publish | Explicit developer acceptance with scope/snapshot | Pending explicit developer acceptance |
| G-CLOSE | I5 start | Archive/publication receipts per authority; roadmap/index updated | **Passed** (published `7f59e0ca4d62cc7ffc3dea614422a4df25d5d860`; CI observed in progress at handoff) |

A gate cannot be marked passed on a snapshot other than the current fingerprint. Spec review is not result acceptance; passing tests do not imply approval.

## Oracle identity and harness

- Build the pinned checkout (`f1cd852f…`, OpenSpec 2.2.0) in an isolated `/tmp` tree with frozen dependencies and install scripts disabled; record Node version/hash, CLI hash, dist-tree hash, lockfile hash and checkout SHA.
- Differential harness (extend `test/differential.py`): separate temporary project and HOME/XDG trees for Engine and oracle; compare exit code, stdout and stderr, parse JSON only to normalize declared fields, and compare persistent file trees (bytes, modes, link targets) before/after. Never normalize issue order, missing fields, warnings, channels or YAML bytes.
- Normalize only: the two temporary roots, absolute temp paths embedded in messages, binary identity/version lines, elapsed durations. Record every normalization in the case output.
- Negative controls: wrong oracle SHA, dirty oracle checkout, missing build, non-regular Engine path → harness exit 2 (as in I2/I3).

## Differential evidence (2026-12-04)

The harness was extended with I4 families and run against the built pinned oracle (`f1cd852f…`; CLI `ca136f0e…`, dist `a2d0f750…`, lock `4fa83735…`; Node `v26.14.0`, UID 1000). Result: **314 PASS lines**, including 253 I4 lines (root/store/workset/env/security/superseded, including unreadable-registry and unreadable-metadata fallback comparisons) plus 61 I1–I3 cases; 24 declared normalizations, 0 failures. Raw logs: `/tmp/opencode/i4-orchestrator-diff2.log` and `/tmp/opencode/i4-07-diff-final2.log` (the orchestrator must cite them as local evidence, not repo history).

Mismatches found by the oracle and corrected in the Engine: unknown-id period, remove fix placeholders, `left_on_disk:null`, workset name in the members-required fix, POSIX lock error codes, and unreadable `openspec/specs` list behavior. One contract correction was required: an **unreadable registry** propagates the raw I/O error to the command fallback, while only a structurally invalid registry is `invalid_store_registry` (`I4-ROOT-13`). The `store_registry_changed` pre-lock race and the `store_remove_unsafe_path` hardening were fixed and re-verified (unit/manual evidence; see verify/review reports and residual limits).

Declared exclusions (not parity claims): deferred `workset open`/TTY flows, supported-subset help, adapter duplicate/unknown-option policy, parser technical detail, partial-deletion tree order, Git-init setup in differential (covered by Rust tests), filesystem-root remove integration (unit), file-start CLI root, Windows/macOS runtime and non-`LC_ALL=C` locale. Security evidence covers D-09 symlink refusals, remove symlink/trailing-slash/`..`/home guards, lock contention, permission-denied managed dirs, and write-boundary checks. These exclusions are honest limits, not passing rows.

## Test layers

### A. Pure unit tests (no filesystem)

- Id grammar (`kebab`, folder-safe labels), `~` expansion, path joins, platform config/data paths, root precedence ordering, pointer classification, schema validation, canonical YAML emit, opener merge/enablement, JSON model key order.
- Boundary cases: empty/`.`/`..`/separator ids, non-ASCII, long paths, CRLF configs, comments-only/empty YAML, quoted strings, escapes, duplicate keys, wrong `version`, unknown keys, nullable/optional fields.

### B. Filesystem integration tests (temp dirs, isolated env)

- Root fixtures: nearest, no-Git ancestor, phantom `openspec/` dir, real root + ignored pointer, config-only pointer, malformed pointer, empty config, declared/global default precedence, stale default, registered-store hint, implicit-root policies, symlinked start paths/specs.
- Store lifecycle: setup on missing/empty/dot/git-only/healthy/beta-only/beta-files/non-empty/file/nested-git/pointer targets; with/without Git; identity missing; rerun (including missing artifact); conflicts; rollback; register/unregister/remove; doctor states; invalid registry; legacy `repos`; `--remote` new/existing/observed-origin/empty; group missing/unknown subcommands.
- Worksets: create/list/remove round-trip, labelled/symlinked members, duplicate labels, bad names, unknown/disabled tools, invalid opener config, corrupt state from all commands, lock contention, atomic-write failure, group missing/unknown subcommands.
- Isolation: before/after snapshots prove no writes outside allowed roots (HOME/config, member folders, unrelated repo files), and that `store register`/`unregister`/`workset` do not commit or stage anything; old `context-stores/` is untouched.

### C. Differential oracle cases

At least the matrix rows, organized as fixture families:

| Family | Approx. cases | Focus |
|---|---|---|
| `i4-env-*` | 8 | XDG/HOME/platform paths, config defaults/invalid, openers, git env scrub |
| `i4-root-*` | 30+ | all precedence, declaration, hints, banners, JSON/human errors, config parse |
| `i4-store-*` | 65+ | setup/register/list/doctor/unregister/remove, remote, groups, Git, conflicts, rollback, safety, JSON envelopes |
| `i4-ws-*` | 25+ | create/list/remove, members, tools, groups, state corruption, locks |
| `i4-mig-*` | 8 | `repos`, `project.md`, conversion, old `context-stores`, no implicit migration |
| `i4-bound-*` | 16 | list/show/validate with `--store`, flags, superseded preflight, regression |
| `i4-human-*` | 15+ | human stdout/stderr/exit for the above |

Exact counts are finalized when the oracle captures exist; the matrix row is the unit of coverage, not the test count. A row may have several fixtures; no row may be left without an explicit disposition.

### D. Negative and security cases

- Traversal/absolute/relative ids, `..`, separators, `.`/`..` labels, path escaping via symlinks; lexical member paths.
- Filesystem root/home/symlink/broken-symlink/trailing-separator deletion guards (I4-D-04) and the missing-root warning / non-directory `store_remove_path_not_directory` short-circuits, with exact codes/channels/order; assert the guard branch order and that `unregister` remains available.
- Managed state symlink refusal (`unsafe_managed_path`, I4-D-09); symlinked root discovery remains upstream-compatible.
- Read-only parent, permission-denied directory (nonroot UID), missing HOME/XDG, relative XDG values.
- Lock contention and stale lock; temp-file cleanup; concurrent registry/workset writers.
- Git absent, identity missing, commit hook/signing failure, probe timeout/oversize, `GIT_DIR` decoy.
- Unknown/duplicate flags, `--store-path`, interactive-only flows (exact TTY predicate), deferred `workset open`; assert exit 2 and no mutation.
- Malformed YAML wrapper parity and accepted-document parser semantics (duplicate keys, anchors/merge keys, scalar edges) for I4-D-03.

### E. Regression and superseded-fixture delta

- Full existing suites: `cargo test` (native, compat, validation), I2/I3 **item** fixtures, `test/differential.py` I2/I3 controls, collection validators, Node harness checks.
- Native I1 commands must not change output or touch `openspec/`.
- The following protected assertions are explicitly superseded by I4 and must be rewritten only after developer approval, with oracle-captured outcomes (see PRODUCT "Superseded I2/I3 behavior"):
  - `test/compat.rs::missing_root_and_conservative_rules` — malformed config no longer yields exit 2 `unsupported root selection`.
  - `test/compat.rs::reject_global_config_and_store_without_mutation` — invalid global config and the non-marker sentinel no longer yield exit 2; files remain unchanged.
  - `test/compat.rs::explicit_directory_symlink_and_mode_zero_preflight` — mode-zero specs follows upstream `list_error`/EACCES exit 1 (oracle-captured; `fs.access` only checks existence).
  - `test/compat.rs::permission_matrix_selected_read_error_and_preflight_refusal` — each mode-zero path yields its command-specific `unreadable_config`/`validate_error` outcome, not a blanket exit 2.
- Every other I2/I3 assertion remains green; any additional supersession must be listed here before editing tests.

## RED/GREEN and slices

Implement in small vertical slices, each with a failing test first:

1. Env/global config/paths + YAML wrapper/schemas (unit, then canonical bytes).
2. Root resolver + `--store`/`--store-path` + banners/JSON, wired to list/show/validate (differential).
3. Store read-only: list + doctor + metadata/registry parsing/legacy `repos`.
4. Store mutations: setup (no Git), setup (Git), register, unregister, remove; rollback/conflicts/safety.
5. Worksets: state + create/list/remove + tools; explicit `open` refusal.
6. Migration/legacy rows, human-output sweep, security/permission sweep, differential capture and docs.

A slice is not "done" because unit tests pass; its matrix rows need differential evidence (or a recorded divergence) and the isolation checks.

## Required commands (fixed snapshot)

```bash
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
python3 test/differential.py <engine-binary> <pinned-oracle-cli> <node>   # I4 families
PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py
PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases
PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py
git diff --check
```

Plus the repository's Python/Node helper suites when the snapshot touches them. Record actual commands, environment, oracle identity and results; do not claim unrun checks.

## Evidence artifacts

- `test/differential.py` — I4 families and negative controls; oracle observations are regenerated live in disposable project/HOME trees, not stored as committed `test/fixtures/i4-*.json` files.
- Harness tree snapshots — in-memory before/after path, byte, mode and link-target comparisons; no committed `i4-*.tree` files.
- `test/compat.rs`, `test/store_setup.rs`, `test/store_mutate.rs`, `test/worksets.rs` — Rust tests mapping to matrix behavior families.
- `docs/agents/runs/engine-stores-worksets/` — spec/verify/review reports and invocation events.
- The change's `oracle-matrix.md` — the coverage ledger; implementation must mark each row's evidence.

**Documentation errata (2026-12-04, post-acceptance):** the original list named `test/fixtures/i4-*.json`, `test/fixtures/i4-*.tree`, `test/store.rs` and `test/root.rs`, which do not exist; the actual artifacts are listed above. No behavior, evidence or acceptance changed. The `i4-*` identifiers in `oracle-matrix.md` are coverage labels; `test/differential.py` prints command-derived labels such as `PASS I4 root/nearest list json`, so map by behavior family rather than literal string.

## Honest limits

- Linux only for runtime evidence; Windows/macOS path rules are modeled, not executed (I4-D-05).
- Finite fixture corpus; no claim of complete upstream parity beyond the matrix.
- Malformed-YAML parser detail and `invalid_opener_config` schema detail are accepted/normalized divergences (I4-D-03); accepted-document behavior and stable wrappers are corpus-bounded.
- Interactive/TTY and `workset open` are unimplemented by design (I4-D-01/02); upstream TTY color/spinner output is not reproduced.
- `cargo audit`/RustSec is unavailable in this environment; no advisory evidence is claimed for `saphyr`/the lockfile in this snapshot.
- Remaining accepted edge divergences observed by independent review: permission-denied `stat` paths in `path_kind` surface as structural errors instead of raw EACCES; a non-string `defaultStore` differs from the oracle; unreadable worksets state uses Rust OS text; degraded Git-probe warning shape differs from Node's; Git URL normalization case/trailing-slash, opener-map ordering and D-09 register metadata check-to-write are residual edges.
- `i4-store-registry-changed` is unit/manual-verified, not a committed differential case; `i4-store-git-probe-timeout` is unit/manual-verified; `context-stores/`, `init`/`update` refusal and doctor invalid-registry/id-mismatch lack dedicated committed differential cases.
- Concurrency evidence is contention/lock based, not a proof against every crash window; no power-loss durability claim.
- Git behavior depends on the user's installed Git, hooks and signing configuration; the Engine controls argv and timeouts, not those external behaviors.
- Human deletion failure prints the pinned "Files were already missing" line alongside the warning, matching the oracle's rendering; JSON is accurate.
