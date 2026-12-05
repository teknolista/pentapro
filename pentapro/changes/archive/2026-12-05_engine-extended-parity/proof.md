# PROOF — I5 verification plan

## What must be proven

I5 is proven when, on a fixed reviewed snapshot:

1. Every **S** row in [oracle-matrix.md](oracle-matrix.md) has a differential or targeted case with captured oracle behavior (status, stdout, stderr, JSON/document shape and file-tree effects) and the Engine matches after only the declared normalization.
2. Every **D/X** disposition is explicit in the product surface and tested as a refusal or recorded divergence; no deferred feature masquerades as success.
3. I1–I4 behavior is unchanged except the I4-D-01/02 refusals explicitly replaced here: native commands, list/show/validate items, root/store/workset state, YAML bytes, banners and the opt-in facade.
4. Init/update mutations are safe: preserved bytes, plan/apply equality, managed-path refusal, bounded global side effects, no network/prompt in dry run.
5. Completion scripts cover the engine command tree; install/uninstall round-trips preserve rc/profile bytes; `__complete` matches TSV/channels/exits. Byte-equality with the single-command oracle is not claimed (I5-D-11).
6. Interactive paths are exercised on a PTY where feasible; non-TTY paths are exact. `workset open` spawns only declared tools and never fakes success.
7. The full repository gates pass and independent spec/verification/review roles record evidence.

## Gates

| Gate | Required before | Evidence | Status |
|---|---|---|---|
| G-SPEC | Dependent implementation | Five-pillar contract complete; ENG-011/007/006/012 and I4-deferral mapping; matrix reviewed; developer decisions recorded (I5-D-01..15, globset, asset capture, bounded global side effects, I4-D-01/02 scope confirmation); reviewed contract snapshot | **Passed** (`spec-i5-07`, snapshot `ee0126ba…`) |
| G-IMPL | Verification/review | Rust slices with RED/GREEN; differential + targeted harness; asset capture; docs/tests updated | **Passed**: 477 cargo tests; clippy/fmt clean; I5 differential families pass; completion/integration manifests verify |
| G-VERIFY | Developer acceptance | `factory_verifier` report on the integrated snapshot with commands/results/limits | **Passed** (`verification-i5-09.md`; snapshot `204d86d9…`; residuals non-blocking) |
| G-REVIEW | Developer acceptance | Fresh `factory_reviewer` on the same snapshot; blocking findings resolved or explicitly accepted | **Passed** (`review-i5-09.md`; no blocking findings) |
| G-ACCEPT | Consolidation/archive/publish | Explicit developer acceptance with scope/snapshot | **Passed** (developer instructed finalization on 2026-12-05) |
| G-CLOSE | I6 start | Archive/publication receipts per authority; roadmap/index updated | **Passed** (archived; published `6e074b61…`; corrective docs `94aec28…`; CI green) |

A gate cannot be marked passed on a snapshot other than the current fingerprint. Spec review is not result acceptance; passing tests do not imply approval.

## Oracle identity and harness

- Build the pinned checkout (`f1cd852f…`, OpenSpec 2.2.0) in an isolated `/tmp` tree with frozen dependencies and install scripts disabled; record Node version/hash, CLI hash, dist-tree hash, lockfile hash and checkout SHA.
- Extend `test/differential.py` with I5 families. Use separate temporary project and HOME/XDG trees for Engine and oracle; compare exit code, stdout, stderr and persistent file trees (bytes, modes, link targets) before/after.
- Normalize only: the two temporary roots, absolute temp paths in messages, binary identity/version lines, elapsed durations, ANSI SGR/spinner bytes, backup timestamps, the version `install` block/parenthetical (I5-D-12), global-config mode/atomic temp files (I5-D-13), plan JSON array order (I5-D-09), the first-install Node debug line (I5-D-15) and declared parser/library-detail text. Completion scripts are targeted engine-native tests, not differential text (I5-D-11). View text/order is not normalized.
- Never normalize: channels, exit codes, JSON keys, YAML/config bytes (except mode), skill/script asset bytes, `.openspec-target`, `.code-workspace`, or untouched trees.
- Select the oracle environment explicitly: `OPENSPEC_TELEMETRY=0`, `DO_NOT_TRACK=1`, `CI=1`, `OPENSPEC_NO_UPDATE_CHECK=1`, isolated `HOME`/XDG, `LC_ALL=C`, and `--scope project`/`OPENSPEC_SKILLS_SCOPE=project` for init fixtures so the oracle does not write a home skill tree.
- Negative controls: wrong oracle SHA, dirty checkout, missing build, non-regular engine path, missing shell targets → harness exit 2 as before.

## Differential and targeted evidence families

| Family | Approx. cases | Coverage |
|---|---|---|
| `i5-view-*` | 30+ | dashboard, counts, dot-dir changes, ordering, bars, workflow states/warnings, specs, store roots, failures, color/no-color |
| `i5-comp-native-*` | 15 | engine-native scripts: command tree coverage, shell registration/file names, detection, unsupported/undetected errors |
| `i5-comp-inst-*` | 25+ | engine targets, markers, backups, idempotency, no-auto-config, permissions, round-trips |
| `i5-comp-resolve-*` | 12 | `__complete` types/case/absence/outside project/invalid args, TSV order |
| `i5-ver-*` | 12 | human/JSON local version, native version, disabled check, no network |
| `i5-inst-*` | 6 | install version shape, refusal before side effects, exit codes |
| `i5-cfg-*` | 20+ | path/list/get/set/unset/reset/profile, non-scalar get, types, unknown keys, confirmation, bytes, mode |
| `i5-init-*` | 35+ | flags, detection, tools all/none/ids/aliases/retired, structure, anchors, config/language, skills/links/target, Copilot, legacy, output, global side effects |
| `i5-upd-*` | 35+ | no-op/force/drift, shared/own links, command cleanup, released sweep, Copilot, profile config, retired, errors |
| `i5-plan-*` | 12 | dry-run no-write, plan shape/paths/notes/failures, set equality + engine order, JSON envelope |
| `i5-tool-*` | 10 | catalog count/aliases/dirs/universal, no instruction files, adapter cleanup assets |
| `i5-mig-*`, `i5-drift-*`, `i5-ret-*` | 15 | legacy roots, preservation, skill/profile drift, retired amazon-q |
| `i5-env-*` | 8 | global paths, predicate, `projects.json`, platform model |
| `i5-tty-*` | 20+ | store/workset prompts, defaults, validation, decline/Ctrl-C, open-now |
| `i5-open-*` | 15+ | opener selection/no default, argv/env/cwd, signal handoff, workspace file, failures, member boundaries |
| `i5-human-*` | 15+ | exact human lines/channels for view/init/update/config/completion/version |
| `i5-bound-*`, `i5-err-*` | 12 | I1–I4 regression, facade opt-in, refusal envelopes, exit classes |

Exact counts are finalized when oracle captures exist; the matrix row is the unit of coverage, not the test count.

## Test layers

### A. Pure unit tests (no filesystem)

- View formatting/ordering/bar math/name padding/UTF-16 width emulation, change classification including dot dirs, spec sort, workflow prefix.
- Native completion registry/scripts, shell detection precedence, marker rendering, plan diff/paths, deterministic comparator.
- Version classification fixtures, disabled-check semantics, config coercion/defaults/profile derivation.
- Tool catalog lookup/aliases/retired ids; asset hashing; drift classification.
- Prompt validation, TTY predicate, opener selection, workspace content, glob matching semantics including dotfiles, `**` zero components, 16 brace-nesting levels, 1024 expanded patterns, and the pinned errors `Artifact output pattern nests braces more than 16 levels deep: <first 80 chars + '...'>` / `Artifact output pattern expands to more than 1024 patterns: <first 80 chars + '...'>` (ASCII `...`, 80-character truncation).

### B. Filesystem integration tests (temp dirs, isolated env)

- View fixtures: empty, mixed drafts/active/completed, dot-dir change, nested specs, malformed workflow, store root, archive exclusion.
- Completion install/uninstall for engine targets across zsh/bash/fish/PowerShell; marker round-trips; permission/half-marker cases.
- Config/profile CRUD with isolated HOME/XDG; invalid JSON; reset confirmation; non-scalar get; drift notes.
- Init/update lifecycle: missing/empty/git-only/existing roots; tool classes; config preservation; language; Copilot opt-in/out; legacy markers; retired; links vs copies; dry-run vs real tree diff; `projects.json` and profile-config side effects.
- Prompts with a PTY and non-TTY paths; `workset open` with fake editor/agent executables; workspace preflight/overwrite; signal disposition.
- Isolation: before/after snapshots prove no writes outside project/global targets and no member-folder writes.

### C. Oracle cases

Differential where the oracle has observable behavior. Targeted where the engine intentionally diverges or where the oracle is single-command/TTY-specific: completion scripts, version install classification, PTY prompts, global-config mode, plan array order.

### D. Negative and security cases

- Symlinked/non-regular managed paths, escaping links, traversal/control characters in tool ids or shell names.
- Completion rc/profile with half markers, read-only files, BOMs, existing blocks, duplicate lines; uninstall without `--yes` at EOF.
- Config invalid JSON/non-object, unknown keys, reset without `--all`, unwritable config, scope other than global.
- Init/update target outside project, path is a file, home without `openspec/`, `--tools none`, retired/unknown tool, conflicting existing files, interrupted write, and a `projects.json` read/write failure (assert no stdout/stderr output and no exit change; the command continues silently). Under I5 a home folder with `openspec/` is a valid project (UPD-02).
- `workset open` unknown/disabled tool, missing executable, spawn failure, existing workspace, member-folder write attempt, signal handoff.
- No network: assert no registry/DNS/subprocess request in version/install/init/update dry run; oracle run isolated.

### E. Regression

- Full existing suites: `cargo test`, I2–I4 differential, collection validators, script inventory, eval cases.
- Native I1 commands and accepted I4 root/store/workset YAML bytes unchanged; only the I4-D-01/02 refusals are replaced.
- No protected test weakened.

## Asset capture prerequisite

Before implementation slices that depend on generated assets, capture from the pinned checkout:

1. Skill texts/references and exact frontmatter; `.openspec-target` forms.
2. Completion command registry data.
3. Tool catalog.
4. Built-in schema files.
5. Released generated fingerprints.
6. Adapter metadata and current/released command content.
7. Copilot cloud templates.
8. `config.yaml` comment block and default global-config bytes.

Write a manifest with SHA-256 per file; a test verifies hashes and refuses hand-edited assets. Record the capture command, checkout SHA and Node version in the run evidence.

## Required commands (fixed snapshot)

```bash
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
python3 test/differential.py <engine-binary> <pinned-oracle-cli> <node>
PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py
PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases
PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py
git diff --check
```

Plus PTY-specific targeted cases when the environment provides a terminal. Record actual commands, environment, oracle identity and results; do not claim unrun checks.

## Evidence artifacts

- `test/differential.py` — I5 families and negative controls; observations regenerate live in disposable trees.
- `test/view.rs`, `test/completions.rs`, `test/config_profile.rs`, `test/version.rs`, `test/integrations.rs`, `test/workset_open.rs` — Rust tests mapping to matrix families (final names may be split by size).
- `src/compat/completion/assets/manifest.json` — captured completion registry hash.
- `src/compat/integrations/assets/manifest.json` — pinned integration asset hashes, verified by the manifest tests.
- `docs/agents/runs/engine-extended-parity/` — spec/verify/review reports and invocation events.
- `oracle-matrix.md` — the coverage ledger; implementation marks each row's evidence.

## Honest limits

- Linux runtime only; Windows/macOS path/link/profile behavior modeled, not executed (I5-D-07).
- Prompt rendering is functionally equivalent, not byte-identical; PTY evidence is targeted (I5-D-05).
- Networked update check, self-upgrade and standalone install are not implemented (I5-D-01/02).
- Global skill scope, telemetry and completion tip are not implemented (I5-D-03/04); no home-wide install claim.
- `view` covers the static dashboard only; full schema CRUD/status/instructions/templates remain I6.
- Non-ASCII locale collation/readdir order not claimed; plan JSON array order is normalized (I5-D-09), view text/order is not.
- Global config mode 0600/atomic write is a safety divergence; content/key order is compared, mode normalized (I5-D-13).
- Completion scripts are engine-native, not byte-equal to the single-command oracle (I5-D-11).
- Version install classification is the engine standalone mapping; the oracle source classification is normalized/targeted (I5-D-12).
- Embedded assets are pinned to the recorded oracle; a baseline update needs a new change and hashes.
- No `openspec` binary/shim is installed; pinned skill instructions that invoke `openspec` are not executable through the engine until the user aliases it (I5-D-14). No fake executable is provided.
- The Node first-install completion debug line is omitted and normalized (I5-D-15).
- No power-loss durability claim; atomic writes and recoverable partial effects are tested at process boundaries.
- `cargo audit`/RustSec availability must be recorded; no advisory claim without a run.
