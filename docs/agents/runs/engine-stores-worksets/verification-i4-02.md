# I4 re-verification report — `verify-i4-02`

- Invocation: `verify-i4-02` (attempt 2, same run)
- Run: `engine-stores-worksets` (record version 14)
- Role: independent `factory_verifier` (read-only; this report is the only repo file written)
- Assigned snapshot: `92678f793dd8a5e15121ecc268e9b2defabcf6670c19de6c8048e158a4b86ef3`
- Observed HEAD: `5003a266d2f5f87b50e851510ef3f2f229ccfb42`
- Snapshot re-checked before and after verification: **identical** fingerprint and HEAD (`run_state.py snapshot --project .`)
- Verdict: **pass with gaps** — both prior blockers (F1 workset JSON list, F2 contract mode-zero text) are fixed and all gates pass; the remaining items are non-blocking documentation/coverage residuals (notably stale D-09 pillar text/exact message and unrun `cargo audit`).

Environment: Linux, UID 1000, rustc 1.100.1, cargo 1.100.1, Python 3.12.6, Node v26.14.0, git 2.56.1. Differential under `LC_ALL=C`.

Pinned oracle: `/tmp/opencode/openspec-oracle`, HEAD `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean; CLI sha256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, dist tree `a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d`, lock `4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28`, Node `v26.14.0`. Engine binary hash measured by the harness: `f12804dbde7a4881062d9fc081b5b7e8255fd2c3993373ff21527415c1f18b46`.

## 1. Gates executed on this snapshot

| Gate | Command | Result |
|---|---|---|
| Format | `cargo fmt --all --check` | **PASS**, exit 0 |
| Clippy | `cargo clippy --locked --offline --all-targets -- -D warnings` (fresh `CARGO_TARGET_DIR`) | **PASS**, exit 0, 16.26 s |
| Tests | `cargo test --locked --offline` | **PASS**, 6 suites, **221 passed / 0 failed / 0 ignored** (119 unit, 12 cli, 28 compat, 29 store_mutate, 20 store_setup, 13 worksets) |
| Differential | `LC_ALL=C python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js $(command -v node)` | **PASS**, **314 PASS / 0 FAIL**, **24 NORMALIZE**, 1 NOTE; 253 I4 + 61 I1–I3 |
| Whitespace | `git diff --check` | **PASS**, exit 0 |
| Collection | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **PASS**, 448 Markdown, 1567 links/anchors, 26 version checks, 0 issues |
| Eval cases | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **PASS**, 20 cases |
| Script inventory | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **PASS**, 54 files |
| Dependency audit | `cargo audit` / RustSec | **UNAVAILABLE** (`no such command: audit`); still no evidence |

Logs: `/tmp/opencode/verify-i4-02/{fmt,clippy,test,differential,diffcheck,collection,evals,inventory}.log`.

This independently confirms the fix round’s reported 221 tests, 314 differential PASS and 24 normalizations.

## 2. F1/F2 closure and adjacent regression probes

### F1 — fixed

Reproduced in isolated HOME/XDG/project trees:

1. Valid config, `workset create beta --member app --tool code --json`.
2. Config changed to `{"openers":"invalid"}`.
3. `workset list --json`:
   - oracle exit 0, returns `{worksets:[{name:"beta",tool:"code",...}],status:[]}`;
   - Engine exit 0, **identical** document.
4. Human `workset list`: both exit 1 with `invalid_opener_config` (message detail remains the known N7 difference; code/target/fix/exit match).
5. Warning counts with invalid JSON:
   - `workset create … --tool code`: 1 warning;
   - `workset list --json`: 0 warnings;
   - `workset list` human with a saved tool: 1 warning.

Cause/implementation: `run_list` now builds views and returns JSON before computing `needs_table`/`load_opener_table`; `load_opener_table` prints `GlobalConfig.warning` once. `test/worksets.rs` now asserts JSON success and human failure, and `invalid_global_config_warns_only_when_openers_are_loaded` covers the counts.

### F2 — fixed

Mode-zero `openspec/specs` against oracle and Engine:

```json
{"specs":[],"root":null,"status":[{"severity":"error","code":"list_error",
 "message":"EACCES: permission denied, scandir '<project>/openspec/specs'"}]}
```

both exit 1. `product.md:61` and `proof.md:90` now state `list_error`/EACCES exit 1 with the oracle-captured explanation. Differential `superseded/mode-zero specs list error` and the Rust fixture pass.

### Adjacent probes

| Probe | Result |
|---|---|
| Multi-document `validate` config (`a\n---\nb`) | oracle and Engine both `unparseable_config`, exit 1; only parser detail differs (declared D-03) |
| Empty config `validate` | both proceed to item validation (not `unparseable_config`); no regression |
| Multi-document config `list` on a planning root | both exit 0, nearest root; pointer ignored |
| Invalid metadata YAML, `list --store` | both `invalid_store_metadata`, target `store.metadata`, same fix |
| Unreadable metadata (mode 000), `list --store` | both fall through to `list_error` with raw `EACCES: permission denied, open '<path>/store.yaml'` |
| Unreadable metadata, `store doctor` | both `store_metadata_invalid` with the same Node-style EACCES message/fix |
| D-09 managed parent symlink (`stores`), `store setup` | Engine exit 1 `unsafe_managed_path`/`store.registry`, no project tree, no commit |
| D-09 store metadata parent symlink (`.openspec-store`) | differential PASS, no mutation |
| D-09 worksets parent symlink (`worksets/`) | differential PASS, no mutation |
| Unrelated ancestor alias (HOME and project themselves symlinked) | setup succeeds through the aliases; not over-blocked |
| Early registry-symlink setup preflight | exit 1 before artifacts; no `stores/` or commit left |
| Help variants (`store list --help`, `doctor --help`, `ls -h`, `--json --help`, workset variants) | exit 0, usage on stdout, empty stderr |
| Degraded Git probe | fake `git status` sleeping past 15 s: doctor exits 0, emits the pinned warning, `has_uncommitted_changes:null`; warning shape unit-tested |

## 3. Documents / counts

Confirmed corrected:

- `product.md:61` / `proof.md:90`: mode-zero = `list_error`/EACCES exit 1.
- `change.md:3`: 221 tests; `proof.md:36` / `process.md`: 314 PASS (253 I4 + 61 I1–I3), 24 normalizations.
- `oracle-matrix.md:3`: “corrected after differential evidence; verification in progress”.
- `process.md` task rows now show implementation slices Done and verification/review In progress.

Still stale/remaining:

- **D-09 pillar text**: `oracle-matrix.md:203` includes the immediate managed parent (`stores`, `.openspec-store`, `worksets`), but `production.md:70` and `project.md:165` still describe only the **final component** and the old “replace it with a regular file” fix. `process.md` decision text is also generic. The matrix is normative, but the pillars should agree.
- **D-09 message**: matrix says `Refusing to use <path>: managed state path is a symlink.` / fix “Replace it with a regular file or remove it.” The new parent branch emits `Refusing to use <parent>: managed state directory is a symlink.` / fix “Replace it with a real directory or remove it.” Differentials assert code/target/no-mutation only; the unit test asserts the directory wording. The exact diagnostic is therefore not contract-consistent (non-blocking; code/target/exit/security match).
- `store/cli.rs` module comment (“Mutating store commands belong to a later slice… nothing in this module writes”) is still stale.

## 4. Remaining non-blocking findings / accepted residuals

- **D-09 `store register` metadata TOCTOU** (review-i4-01 N6) remains: `write_metadata` checks `symlink_metadata` then `fs::write`s; a symlink swapped in between can be followed. Setup’s `create_new` writer does not have the window. Local-attacker model, already accepted as non-blocking.
- **`path_kind` non-ENOENT errors** are still swallowed as `Other`/`Missing`, so target-root permission-denied cases can be reported as `*_path_not_directory` rather than a raw EACCES. Review-i4-01 N6 residual.
- **Malformed `defaultStore` type**: reproduced `{"defaultStore":5}`. Oracle: `no_registered_stores`, message `Global defaultStore '5': Unknown store '5'. No stores are registered.` Engine: `no_openspec_root`. This is an accepted malformed-config edge from review-i4-01 N6, but it is still a parity difference.
- **Git URL normalization** case-sensitivity/trailing-slash (`repo.GIT`, `.git//`) still differs from upstream’s `/\.git\/?$/i`; only the hint suggestion is affected. Review N6 residual.
- **Opener map iteration order** (`serde_json::Map` BTreeMap vs upstream insertion order) can change known-tool lists/first-error precedence for multi-row configs. Review N6 residual.
- **`i4-store-registry-changed`** still has no differential case; unit tests plus my manual CLI interleave probe (registry changed while the lock was held) returned `store_registry_changed`, kept the changed registry and did not delete files.
- **`i4-store-git-probe-timeout`** is not a differential case; the warning is unit-tested and I verified a real timeout warning manually. The warning fires once for the failing probe; a child process holding the pipe can extend wall time beyond 15 s (observed 20 s with a sleeping shim).
- **Old `context-stores/` and `init`/`update`** still have no committed tests (manual: corrupt old registry ignored; compat `init` exits 2 unsupported). MIG-04/MIG-05 remain proof gaps, not observed behavior defects.
- **`store doctor` invalid-registry / metadata-id-mismatch** still lack committed tests (manual oracle-parity pass).
- **`cargo audit`/RustSec** remains unavailable; required by the G-IMPL contract.
- **`invalid_opener_config` detail** (zod vs custom text) is still normalized as “parser/OS technical detail”; I4-D-03 covers malformed YAML, not this JSON schema detail.
- **Human deletion failure** still prints the pinned “Files were already missing” line alongside `store_files_left_on_disk`; JSON remains accurate and oracle-parity.
- **Accepted limits unchanged**: TTY interaction, Windows/macOS runtime, non-`LC_ALL=C` locale, filesystem-root remove end-to-end (unit), file-start CLI root, Git-init setup in differential (Rust), parser technical detail, help-subset not byte parity.

## 5. Verified vs unit-only vs unverified

- **Verified by gates/differential/Rust/manual probes:** all gates above; root/store/workset main behavior; 61 I1–I3 regressions; F1/F2; warning counts; multi-doc/empty config; metadata parse vs I/O; D-09 final and managed-parent refusals; early setup preflight; unrelated ancestor alias; help variants; degraded Git warning; lock contention; permission-denied managed dirs; write boundaries; unreadable-registry/metadata fallbacks; superseded fixtures.
- **Unit-only (documented/residual):** filesystem-root remove guard; env Windows/macOS model; TTY predicate; D-09 diagnostic wording; `store_registry_changed` (plus manual CLI probe); canonical emitter quoting/edge bytes.
- **Unverified:** `cargo audit`/RustSec; Windows/macOS runtime; non-C locale; actual TTY interaction; Git probe timeout as a committed differential (manual only); crash/power-loss durability; old `context-stores`/`init`/`update` as committed cases; some matrix-named differential cases (`i4-store-registry-changed`, `i4-store-git-probe-timeout`).

## 6. PDSA

- **Plan:** re-run every gate on the fixed snapshot, directly reproduce F1/F2 and the adjacent branches named in the fix report, then distinguish fixed from remaining non-blocking findings and check doc consistency.
- **Do:** ran fmt/clippy (fresh target)/221 tests/314-case differential/collection/evals/inventory/diff-check; verified oracle identity; probed JSON/human workset list and warnings, multi-doc vs empty config, metadata parse vs I/O, D-09 parent/ancestor cases, early setup preflight, help variants, and a real degraded-Git timeout.
- **Study:** both prior blockers are fixed; all gates pass; no new runtime regression observed. Remaining items are non-blocking: D-09 pillar/message inconsistency, TOCTOU/path-kind/Git-URL/opener-order/`defaultStore` residuals, missing named differential cases, and no audit. D-09 parent behavior is correct and does not over-block ancestor aliases.
- **Act:** no source/test/doc/run-record edits; report pass with gaps and concrete remaining evidence. No correction attempted in this read-only role.

## 7. Lesson candidate (English, for the orchestrator)

- **Context/trigger:** a fix broadened D-09 from the managed final file to its immediate managed parent; behavior and matrix were updated, but two of the five pillars and the exact diagnostic string were not.
- **Evidence:** matrix D-09 says parent + “managed state path”/“regular file”; production/project say final component only; the parent branch emits “managed state directory”/“real directory”; differentials assert only code/target/no mutation.
- **Cause/confidence:** high — the fix was scoped to code/tests/matrix, and message/consistency checks were not part of the fix loop.
- **Correction/result:** report the gap; update production/project/process and either align the parent message with the matrix or amend the matrix; add an exact-message assertion for the parent refusal.
- **Prevention/applicability:** when a safety divergence’s scope changes, run a cross-pillar consistency check plus exact diagnostic-string assertions, not only behavior tests.
- **Limits/next check:** one divergence; the clearer “directory” wording may be intentionally preferable, in which case the matrix should say so.

## 8. Evidence artifacts

- `docs/agents/runs/engine-stores-worksets/verification-i4-01.md` (prior report); this report is `verification-i4-02.md`.
- Logs under `/tmp/opencode/verify-i4-02/`; manual probes under `f1f2`, `f2`, `multidoc`, `meta-phase`, `d09-setup`, `parent-symlink`, `ancestor-alias`, `git-timeout`.
- Run record observed at v14, snapshot `92678f79…`, HEAD `5003a266…`; gates G-IMPL/G-VERIFY/G-REVIEW remain pending in the record (orchestrator-owned).
- No source, test, Cargo, docs or run-record edits; `AGENTS.log` appended once for this prompt and is untracked/ignored.
