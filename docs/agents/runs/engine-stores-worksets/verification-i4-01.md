# I4 independent verification report — `verify-i4-01`

- Invocation: `verify-i4-01` (attempt 1)
- Run: `engine-stores-worksets` (record version 13)
- Role: independent `factory_verifier` (read-only; this report is the only repo file written)
- Assigned snapshot: `d70e683ceae11771bd910229d958a02d0278ccfa863e3b90ad96d6e6904f97b0`
- Observed HEAD: `5003a266d2f5f87b50e851510ef3f2f229ccfb42`
- Snapshot re-checked before and after verification: **identical** fingerprint and HEAD (`python3 skills/software-factory/scripts/run_state.py snapshot --project .`)
- Verdict: **fail** — all executable gates pass and the main cross-surface behavior matches the pinned oracle, but two blocking findings remain (one runtime/test divergence, one contradictory contract expectation). Details in §5.

Environment: Linux, UID 1000 (nonroot), `rustc 1.100.1`, `cargo 1.100.1`, Python 3.12.6, Node v26.14.0, git 2.56.1, `LANG=en_US.UTF-8`; differential run under `LC_ALL=C`.

Pinned oracle: `/tmp/opencode/openspec-oracle`, HEAD `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `git status --porcelain=v1 --untracked-files=all` empty, `bin/openspec.js` sha256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, dist tree sha256 `a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d`, lock sha256 `4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28`; package version 2.2.0; Node `v26.14.0`. Engine binary sha256 measured by the harness: `2db55754e2d68fcf1cae3b85fd736b887a78f3e532ddc2619b871a949a793e27`.

## 1. Gates executed on the fixed snapshot

| Gate | Command | Result |
|---|---|---|
| Format | `cargo fmt --all --check` | **PASS**, exit 0, no diff |
| Clippy | `cargo clippy --locked --offline --all-targets -- -D warnings` | **PASS**, exit 0. Cached run 0.13 s; a fresh-target rerun (`CARGO_TARGET_DIR=/tmp/opencode/verify-i4-01/clippy-target`) also passed in 25.25 s |
| Tests | `cargo test --locked --offline` | **PASS**, exit 0. 6 suites, **214 passed / 0 failed / 0 ignored** (115 unit, 12 `cli`, 28 `compat`, 28 `store_mutate`, 19 `store_setup`, 12 `worksets`); 0 doc-tests |
| Differential | `LC_ALL=C python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js $(command -v node)` | **PASS**, exit 0. **295 PASS / 0 FAIL**, 21 `NORMALIZE`, 1 `NOTE`, 0 `SKIP`; 234 I4 PASS + 61 I1–I3 PASS; 21 declared normalizations |
| Whitespace | `git diff --check` | **PASS**, exit 0 |
| Collection | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **PASS**, 446 Markdown files, 1567 links/anchors, 26 version checks, 0 issues |
| Eval cases | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **PASS**, 20 evaluation cases validated |
| Script inventory | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **PASS**, 54 in-scope files classified |
| Dependency audit | `cargo audit` / RustSec | **UNAVAILABLE** (`error: no such command: audit`); no evidence this G-IMPL obligation ran |

Raw logs are under `/tmp/opencode/verify-i4-01/` (`fmt.log`, `clippy.log`, `clippy-fresh.log`, `test.log`, `differential.log`, `diffcheck.log`, `collection.log`, `evals.log`, `inventory.log`).

The differential harness re-authenticated the oracle SHA, clean checkout, built dist file, Node identity and engine hash on this run; its `IDENTITY`/`NOTE` lines are the authoritative identity record above.

## 2. Criterion-to-evidence mapping

Evidence types below: **D** = differential case (label), **R** = Rust unit/integration test, **M** = manual CLI probe performed during this verification, **I** = source inspection.

### Product requirements I4-R1…R19

| Req | Evidence |
|---|---|
| R1 root precedence | D `root/*` (explicit > nearest/declared > global default > registered hint > implicit), `root/hint matched repository origin`, `root/hint ignores GIT_DIR decoy`; R `src/compat/root.rs` unit tests; product matrix ROOT-01…13 |
| R2 store resolution order/codes/prefixes | D `root/store missing metadata`, `root/store metadata id mismatch`, `root/store unhealthy root`, `root/declared unknown store prefixed`, `root/stale global default`; I `resolve_store_root` |
| R3 global data/config dirs | D `env/HOME fallback setup data and config`, `env/HOME fallback workset data dir`, `env/relative XDG_DATA_HOME joins cwd`; R `src/compat/env.rs` (Linux + modeled Windows/macOS; no runtime claim) |
| R4 global config read/defaults | D `env/invalid global config *`, `env/non-object global config has no warning`, `env/invalid openers *`; R `global_config.rs` **except the warning omission in §6/N1** |
| R5 JSON/human root failure + banner | D `root/* human/json`, `root/explicit store human banner`, `root/no banner` cases; R `test/compat.rs::root_store_flag_precedence_banner_and_json` |
| R6 `--store-path` removal error | D `root/store-path removal error human/json`; R `root_store_selection_errors_and_store_path` |
| R7 store setup/register/unregister/remove/list/doctor surface | D `store/*` labels 70–150; R `test/store_setup.rs` (19), `test/store_mutate.rs` (28), `test/compat.rs` store cases |
| R8 schemas, canonical bytes, legacy `repos`, `--remote` | D `store/list legacy repos read`, `store/unregister drops legacy repos`, `store/setup remote *`, `store/setup new json` tree-bytes; R metadata/registry canonical-byte tests |
| R9 setup plan/preflight/mutate/rollback/idempotent rerun | R `setup_identity_preflight_leaves_no_files`, `setup_commit_failure_unstages_and_rolls_back_created_files`, `setup_rerun_missing_artifact_remote_refresh_and_init_git`, `setup_existing_repository_commits_only_created_files_and_keeps_staged_work`; D rerun/conflict cases |
| R10 one checkout/id conflicts, unhealthy/pointer/nested refusals | D `store/setup path conflict`, `store/setup id conflict`, `store/setup refuses non-empty directory`, `store/setup refuses store pointer`, `store/setup nested git refusal`; R `setup_registry_conflicts` |
| R11 unregister/remove semantics + D-04 | D `store/unregister *`, `store/remove *`, `security/remove symlink, broken symlink and slash guards`, `security/remove user-home guard`, `security/remove '..' traversal guard`; R `remove_*` tests; root guard unit-only (documented) |
| R12 doctor read-only/health/Git facts | D `store/doctor *`; R `store_doctor_git_facts_and_fragile_dirs`, `store_doctor_failure_states`; I no writes in inspect path |
| R13 worksets state/lock/atomic/sorted | D `workset/*` labels 151–192; R all 12 `test/worksets.rs` tests (state bytes/mode 0600, lock busy, corrupt never rewritten, no member writes) |
| R14 `--tool` merge/enablement/invalid config | D `workset/create known tool`, `unknown tool`, `disabled cli opener`, `enabled cli opener`, `invalid opener config`; R `src/compat/openers.rs` + `test/worksets.rs` **but see §5/F1** |
| R15 `workset open` refusal | D `PASS I4 workset/open refused with no spawn or writes (deferred)`, `test/worksets.rs::open_is_refused_without_writing_or_spawning` |
| R16 list/show/validate binding + supersession | D all I1–I3 cases + `bound/*` (`root/explicit store json/show/validate`, `root/store-path`, duplicate/unknown flags), `superseded/*`; R `test/compat.rs` item tests |
| R17 legacy layout preservation | D `root/list project.md implicit`, `store/list legacy repos read`, `store/unregister drops legacy repos`, `store/register *`; gaps for old `context-stores/` and `init`/`update` (§6/N4) |
| R18 native I1 unchanged | `test/cli.rs` 12 PASS, 61 I1–I3 differential PASS; `src/main.rs` native path unchanged; I facade remains opt-in |
| R19 group/alias/envelope/help | D `store/group *`, `workset/group *`, help subset; R `store_group_surface_and_unsupported_mutations`, `group_surface_help_envelopes_and_supported_subset` |

### Matrix S rows

| Matrix group | Evidence | Notes |
|---|---|---|
| ENV-01…06 | D labels 193–202; R env model; D `root/hint ignores GIT_DIR decoy` | Windows/macOS and TTY only modeled |
| ROOT-01…13 | D labels 1–69; R `root.rs` unit tests; 14 unreadable-registry fallback cases | File-start CLI root is unit-only/excluded (documented); `invalid_store_metadata` via root selection is not separately exercised |
| STORE-01…17 | D labels 70–150; R setup/mutate/compat suites | `doctor` invalid-registry and metadata-id-mismatch have no committed test (manual probes passed); `store_registry_changed` has unit + manual end-to-end |
| WS-01…08 | D labels 151–192; R 12 workset tests | **F1**: JSON list with a saved tool and invalid openers diverges |
| MIG-01…05 | D `store/list legacy repos read`, `store/unregister drops legacy repos`, `root/list project.md implicit`, `store/register *`; M `context-stores` probe, M `init` refusal | MIG-04/05 lack committed tests; behavior manually checked |
| BOUND-01…04 | D 61 I1–I3 PASS + `bound/*` + `superseded/*`; R native/compat suites | Supersession behavior matches oracle; contract text for mode-zero is stale (§5/F2) |

## 3. Negative/security verification

| Control | Status | Evidence |
|---|---|---|
| D-09 registry symlink write refusal | **Tested** | D `security/registry symlink write refused (D-09)`; R `managed_registry_symlink_refuses_unregister_write` |
| D-09 store metadata symlink write refusal | **Tested** | D `security/store metadata symlink write refused (D-09)`; R register/setup metadata-symlink tests |
| D-09 worksets state symlink write refusal | **Tested** | D `security/worksets state symlink write refused (D-09)`; R `symlinked_worksets_file_is_refused_for_writes_only` |
| Read-only discovery still follows symlinks | **Tested** | R registry list; D `security/symlinked root discovery parity` |
| Remove symlink/broken link/trailing slash | **Tested** | D `security/remove symlink, broken symlink and slash guards`; R `remove_symlinked_root_and_broken_symlink_are_refused`, `remove_trailing_slash_and_dot_normalize_before_lstat` |
| Remove home, `..`, `.`, non-directory, missing, metadata, nested store | **Tested** | D `security/remove user-home guard`, `'..' traversal guard`, `store/remove *`; R `remove_*` |
| Remove filesystem root | **Unit-only** (documented) | D `NOTE I4 security/filesystem-root guard covered by unit test only`; R `filesystem_root_guard_uses_the_canonical_parent`, `canonical_root_and_home_guards_are_explicit`; no end-to-end CLI case (unprivileged `/` metadata cannot be created) |
| Lock contention/no steal | **Tested** | D `security/worksets lock contention`, `security/registry lock contention`; R lock tests |
| Permission-denied managed dirs (nonroot) | **Tested** | D `security/unwritable registry directory`, `security/unwritable worksets directory`; UID 1000 |
| Write boundaries / no member-folder writes | **Tested** | D mutating cases compare full trees/modes/link targets and allowed prefixes; R `test/worksets.rs::create_path_member_json_writes_only_state` |
| Unreadable registry raw-I/O fallback | **Tested** | 14 differential cases (`root/unreadable registry *`) incl. list/show/validate/store ops; R unreadable-registry unit |
| `store_registry_changed` race | **Unit + manual end-to-end** | R `unregister_rejects_a_backend_changed_after_the_prelock_read`, `remove_checks_the_changed_backend_before_calling_deletion_guards`; manual lock/interleave probe returned `store_registry_changed`, registry persisted changed, folder untouched |
| `store setup` with symlinked registry | **Late-refusal side effect** | Manual: exit 1 `unsafe_managed_path`; default Git leaves complete committed store and `created_files:[]`; `--no-init-git` leaves empty `stores/`. See §6/N2 |
| Old `context-stores/` ignored | **Manual only** | Manual: corrupt old registry did not affect `store list`; no committed test |
| `init`/`update` unsupported | **Manual only** | `compat openspec init` exits 2 with generic unsupported syntax; no committed test |
| Git probe timeout/oversize, Git absent, commit timeout | **Unverified** | Source implements bounds; no test/differential case |
| Windows/macOS runtime, non-C locale, HOME-unset fallback | **Unverified** | Modeled/documented only; no runtime evidence |

## 4. Honesty and deferred surfaces

Explicitly documented and consistent with implementation: TTY prompts (`unsupported_interactive_mode`), `workset open` (`unsupported_workset_open`), `context`/root `doctor`/references, `init`/`update` migrations, parser technical detail (I4-D-03), Windows/macOS runtime (I4-D-05), Git-init setup in differential (covered by Rust tests), filesystem-root remove integration (unit), file-start CLI root, non-`LC_ALL=C` locale.

Inconsistencies found:

- PRODUCT line 61 and PROOF line 90 state that mode-zero `openspec/specs` yields an **empty list / exit 0**; the oracle and Engine actually produce `list_error` / exit 1 with EACCES. This is F2 below.
- `change.md` and `run.json` claim **215 tests**; this snapshot executes **214**. The suite breakdown is unambiguous (115+12+28+28+19+12).
- PROOF describes `env/invalid openers ignored by list`, but the differential case uses an empty workset state; the statement is not true for JSON list with a saved tool (F1).
- `oracle-matrix.md` header still says “pending spec review”; `process.md` task statuses still show implementation tasks Pending while the run record marks them done. Historical/stale status text, not runtime behavior.
- `workset create` human output (and the disabled-opener fix) tells users to run `workset open`, which I4 always refuses. This is the pinned upstream wording required by matrix I4-WS-04; deferral is documented, but the user-facing contradiction should be acknowledged in the limitations.

## 5. Blocking findings

### F1 — `workset list --json` reads the opener table and fails where upstream succeeds

**Reproduction** (isolated HOME/XDG/project; UID 1000):

```bash
# config is valid, create one workset with a saved tool
printf '{}\n' > "$HOME/config/openspec/config.json"
node /tmp/opencode/openspec-oracle/bin/openspec.js workset create beta --member app --tool code --json
# now make the unrelated openers config invalid
printf '{"openers":"invalid"}\n' > "$HOME/config/openspec/config.json"

node /tmp/opencode/openspec-oracle/bin/openspec.js workset list --json
# exit 0; worksets:[{name:"beta",tool:"code",...}], status:[]

target/debug/pentapro compat openspec workset list --json
# exit 1; worksets:[], status:[{code:"invalid_opener_config", ...}]
```

**Cause:** `src/compat/workset/cli.rs:345-355` computes `needs_table` and calls `load_opener_table()` **before** the JSON early return at line 366. The pinned implementation returns the JSON document before resolving labels (`src/commands/workset.ts:317` only reads the table in the human branch), so it never validates `openers` for JSON list.

**Why it is blocking:** a valid, common agent/CI command fails because of an unrelated config value, contradicting I4-WS-05 (stable JSON list) and I4-ENV-04 (unrelated reads must not fail). The existing Rust test `test/worksets.rs:417-421` asserts the Engine behavior, so it encodes the divergence; the differential case `env/invalid openers ignored by list` (test/differential.py:1900-1908) creates no saved workset and therefore misses the failure.

**Expected:** JSON list should not load/validate `openers`; only the human label path should. Add a differential case with a saved tool + invalid `openers` for both JSON and human modes (human should still fail).

### F2 — Contract contradiction on the mode-zero specs superseded fixture

**Artifacts:** `product.md:61` says mode-zero `openspec/specs` means “`list` follows upstream: unreadable specs access yields an empty specs list/exit 0”; `proof.md:90` repeats “mode-zero specs follows upstream empty-list success.”

**Actual captured behavior** (manual oracle and Engine, and the committed differential case `superseded/mode-zero specs list error`):

```json
{"specs":[],"root":null,"status":[{"severity":"error","code":"list_error",
 "message":"EACCES: permission denied, scandir '<project>/openspec/specs'"}]}
```

exit 1. `test/compat.rs::explicit_directory_symlink_and_mode_zero_preflight` asserts exactly this.

**Why it is blocking:** the approved contract states the opposite expected outcome for one of the four developer-approved superseded fixtures. The runtime is oracle-correct; the contract and PROOF text must be corrected to the captured `list_error`/exit 1 behavior before acceptance. This is a contract correction, not a code fix.

## 6. Non-blocking findings and gaps

- **N1 — Missing invalid-JSON warning in opener-reading workset commands.** With invalid `config.json`, oracle `workset create alpha --member app --tool code --json` prints `Warning: Invalid JSON in <path>, using defaults`; Engine prints nothing. Same for human `workset list` with a saved tool. Cause: `load_opener_table()` discards `GlobalConfig.warning`; only the root resolver prints it. I4-ENV-03 says the warning occurs once per process. Output/exit/files otherwise match. Add the warning at the opener-table read (and avoid double-printing after F1 removes the JSON-list read).
- **N2 — D-09 registry symlink refusal in `store setup` is late.** `prepare()` does not preflight the registry path; `commit_registration` refuses at the final write. With default Git the command returns `unsafe_managed_path`/`created_files:[]` while leaving a complete, committed, unregistered store; `--no-init-git` leaves an empty `stores/` parent. This is consistent with the recorded late-registry-failure rule (“do not delete durable files”) and is oracle-parity for a normal registry failure, but it conflicts with PRODUCTION’s “preflight every managed path before mutation” and “a refusal must leave the tree unchanged.” Recommend a plan-time `lstat` of the registry final component before creating artifacts, or explicit reporting of created files on this late refusal. `store register` already rolls back its metadata correctly (manual probe).
- **N3 — Test-count overclaim.** `change.md:3` and `run.json` task evidence say 215 tests; the snapshot runs 214. No test was removed relative to HEAD.
- **N4 — Coverage gaps against PROOF §D/B.** No committed evidence for: old `context-stores/` registry isolation (MIG-05; manual pass), `init`/`update` refusal (MIG-04; manual exit 2), `doctor` invalid-registry and metadata-id-mismatch (manual oracle-parity pass), `store setup`/`register` `~` expansion end-to-end, Git probe timeout/oversize/Git-absent, HOME-unset/XDG-missing fallback, TTY interaction, rename-failure cleanup, and Windows/macOS. `store_registry_changed` is unit-tested and I verified the real CLI interleaving manually; it has no committed differential/integration case.
- **N5 — No `cargo audit`/RustSec evidence.** The contract requires a lockfile audit at G-IMPL; the tool is not installed and no report exists. `saphyr 0.4.1` is exactly pinned and the lockfile is plausible, but the obligation is unverified.
- **N6 — Help subset asymmetry.** `store --help` works; `store list --help` and `store doctor --help` fall through to exit 2 “unsupported compatibility syntax.” I4-D-10 permits an incremental subset, so this is documented rather than a defect, but it is less complete than the workset subcommands.
- **N7 — `invalid_opener_config` message detail is normalized without a dedicated divergence entry.** Oracle emits zod text (`openers: Invalid input: expected record, received string`); Engine emits `expected a mapping of tool ids to settings`. Code/target/fix/exit match; the differential normalizes this as “parser/OS technical detail.” I4-D-03 covers malformed YAML, not this JSON schema text. Either broaden the recorded divergence or align the detail.
- **N8 — Human deletion-failure line is inherited upstream wording.** On a failed `remove_dir_all`, JSON correctly reports `deleted:false`, `left_on_disk:null`, warning `store_files_left_on_disk`; human mode additionally prints `Files were already missing: <root>` (oracle does exactly the same). The contract phrase “does not claim deletion” should acknowledge this pinned line.
- **N9 — Stale status text.** `oracle-matrix.md` still says “pending spec review”; `process.md` marks implementation tasks Pending while `run.json` records them done. Runtime unaffected.

## 7. Verified vs unit-only vs unverified (summary)

- **Verified by executed gates/differential/Rust tests:** all 8 gates above; root precedence/declarations/defaults/hints/implicit; store read/write/setup/register/unregister/remove/list/doctor main paths; workset create/list/remove/open refusal; legacy `repos`; superseded fixtures; D-09 registry/metadata/worksets write refusals; remove guards except filesystem root; lock contention; permission-denied paths; write boundaries; unreadable-registry fallback; 61 I1–I3 regressions.
- **Unit-only (documented):** filesystem-root remove guard; env Windows/macOS model; TTY predicate; YAML quoting helpers; path normalization helpers. (`store_registry_changed` also unit, but manually verified end-to-end here.)
- **Manual probes only (no committed test):** `context-stores` isolation, `init` refusal, `doctor` invalid-registry/metadata-mismatch parity, `store_registry_changed` CLI race, D-09 setup late side effect, deletion-failure human parity.
- **Unverified:** Windows/macOS runtime; non-`LC_ALL=C` locale; HOME-unset fallback; Git timeout/oversize/absent; actual TTY interaction; `cargo audit`/RustSec; crash/power-loss durability; temp-file cleanup on rename failure.

## 8. PDSA

- **Plan:** independently reproduce the fixed snapshot, run every required gate, map matrix S rows and I4-R1…R19 to differential/Rust/source evidence, then probe the negative/security and deferred surfaces rather than trusting the implementation report.
- **Do:** ran fmt/clippy (including a fresh target)/tests/differential/collection/evals/inventory/diff-check; verified oracle identity and cleanliness; read the resolver, store, workset, env, YAML, openers and Git modules plus the new tests; performed isolated manual probes for mode-zero, missing warnings, D-09 setup, registry races, doctor edges, `context-stores` and `init`.
- **Study:** all gates pass; 295/0 differential; the main behavior matches the oracle. Unexpected results: JSON workset list fails on unrelated invalid `openers` (and the Rust test asserts it), the contract contradicts the captured mode-zero outcome, the global-config warning is dropped in workset commands, and D-09 setup refusal is late/partial. Coverage is broad but several PROOF §D cases are absent.
- **Act:** stopped at verification; did not edit source/tests/docs/records; reran the affected gate (fresh clippy) after cache doubt; recorded blocking/non-blocking findings with reproductions. No correction was attempted because this role is read-only; re-verification should follow the F1/F2 fixes.

## 9. Lesson candidate (English, for the orchestrator)

- **Context/trigger:** a differential suite passed 295/0, yet an output-mode-dependent config read still diverged because the failing branch needed a saved state that the differential case did not create.
- **Evidence:** oracle `workset list --json` with a saved tool + invalid `openers` returns worksets (exit 0); Engine returns `invalid_opener_config` (exit 1); the Rust test encoded the Engine behavior, and the differential “invalid openers ignored by list” used an empty state.
- **Cause/confidence:** high — `run_list` loads the opener table before its JSON early return; upstream returns JSON before label resolution. The test was written from implementation behavior rather than oracle capture.
- **Correction/result:** report the divergence; the fix is to move the table load below the JSON return and replace the assertion with oracle-captured JSON/human cases.
- **Prevention/applicability:** differential cases for optional validation must populate the state that reaches the branch, and output modes (JSON vs human) should be separate cases; also validate contract text against the captured oracle before accepting a superseded-fixture row.
- **Limits/next check:** one case; applies to commands whose JSON output omits a derived field, not to all config reads.

## 10. Evidence artifacts

- Run record: `docs/agents/runs/engine-stores-worksets/run.json` (v13, state VERIFY, snapshot/HEAD as above); `events.jsonl` contains the `verify-i4-01` dispatch event; no result event written by this role.
- Contract: `pentapro/changes/engine-stores-worksets/{product,project,production,proof,process}.md`, `oracle-matrix.md`, `yaml-evaluation.md`.
- Logs: `/tmp/opencode/verify-i4-01/*.log`; manual probes under `/tmp/opencode/verify-i4-01/manual-*`.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f…`, clean.
- Source/read-only: `src/compat/**`, `src/main.rs`, `test/**`. No source, test, Cargo, docs or run-record edits were made; `AGENTS.log` was appended once for this prompt and is untracked/ignored.
