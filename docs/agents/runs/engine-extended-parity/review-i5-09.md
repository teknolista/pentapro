# Independent review — I5 `engine-extended-parity` (`review-i5-09`)

- Invocation: `review-i5-09`; run `engine-extended-parity`; agent `factory-reviewer`; host `opencode` (Linux); model `opencode-go/deepseek-v4.1-flash` (requested/observed); token/usage telemetry unavailable.
- Packet input snapshot: `204d86d93e960d9da7016b4f2581b7dd1f5d6395bc8095953e426a0f12ea401e`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Snapshot check: recomputed with the installed factory helper (`run_state.py snapshot --project .`) at receipt and again after every gate and probe — **`204d86d93e960d9da7016b4f2581b7dd1f5d6395bc8095953e426a0f12ea401e`**, HEAD `ea118a7a…`; identical both times and equal to the packet and `run.json` v24.
- Engine: rebuilt once from this source with `CARGO_TARGET_DIR=/tmp/opencode/review-i5-09-target cargo build --locked --offline`, SHA-256 **`072834b279fc25f0fe356be85049f7bb3c5b16603c8346b1bfaa0b8f9637472f`**. Every test, probe, strace and the differential used this binary.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25` (clean); Node `v26.14.0`.
- Mode: read-only for source, tests, contract and Git index. The only project writes are this report and the mandatory root `AGENTS.log` prompt append; both are excluded from the factory fingerprint. No commit, stage, archive, publication or network action.
- Events: `review-i5-09` `dispatch_requested` (input snapshot `204d86d…`) and `dispatched` are present in `events.jsonl`; only the orchestrator writes shared events, and this role appended none.

## Verdict

**PASS — no blocking findings. The `review-i5-08` F1 blocker and its F2/F3 adjacent readers are resolved on the frozen snapshot.**

`view.rs` now has no unguarded content read: every `config.yaml`/`config.yml`, `.openspec.yaml`, `tasks.md`/generated artifact, `schema.yaml` and `spec.md` content open routes through `read_regular` (the module's only `fs::read`), with `is_file` metadata preflight at the schema-listing sites. `global_config::load` refuses non-regular files. The new active-change view test genuinely reaches the formerly unguarded reader. Rebuilt engine: **477 cargo tests, 0 failed**, **322/322 differential**, fmt, clippy `-D warnings`, validators and `git diff --check` clean, snapshot unchanged. Remaining residuals are P3 and non-blocking.

| Dispatched confirmation | Result | Evidence |
|---|---|---|
| All production reads in `view.rs` of config/schema/tasks/`.openspec.yaml` use `read_regular`; no duplicate unguarded resolver remains | **Pass** | Sole `fs::read` is inside `read_regular` (`view.rs:660-665`); call sites `:668`, `:692`, `:834`, `:849`, `:1051`; schema listing uses `is_file` preflight (`:1045-1047`); `strace` on the FIFO fixture shows `statx(…/config.yaml, …, S_IFIFO)` and **no** `openat` |
| `global_config::load` refuses non-regular files | **Pass** | `global_config.rs:66-69`: `metadata.is_file()` before `fs::read`; FIFO probe returns defaults (rc 1 "No openspec directory found", 17 ms), `strace` shows `statx` only, no `openat` |
| view/config/init/update FIFO cases pass; no new defect/weakened test; 477 tests + differential intact | **Pass** | Probes rc 0/1 (max 56 ms, no rc 124); **477 passed / 0 failed** (12 targets); **322 PASS / 0 FAIL**; `view` tests 12→14 incl. the active-change path; no `#[ignore]`/`should_panic` |
| Residuals documented and non-blocking | **Pass (non-blocking)** | R1–R7 below; carried residuals remain traceable to `review-i5-08`/`verification-i5-08`, new observations recorded here; none affects the confirmations |

## Confirmation detail and evidence

### F1 (review-i5-08) — resolved
- `src/compat/view.rs:660-665` `read_regular` is now the module's only content reader: `fs::metadata(path)…filter(is_file)…fs::read(path)`. It is used by `requirement_count` (`:668`), `task_progress` (`:692`), `read_project_schema` (`:834`), `read_change_metadata` (`:849`) and `load_schema_file` (`:1051`).
- `read_project_schema` (`:821-839`) keeps its `exists()` selection between `config.yaml`/`config.yml`, then hands the leaf to `read_regular`; a FIFO is treated as absent (`None`), so schema resolution falls back to `spec-driven` without opening it. The duplicate `view.rs` resolver is therefore guarded, not unguarded; `root.rs:241-252` remains guarded too.
- Reached via `task_progress` (`:677-681`) → `resolve_schema_name_for_change` (`:807-819`) and `workflow_status` (`:755`). Strace of the active-change FIFO fixture shows six `statx` calls on `openspec/config.yaml` (`st_mode=S_IFIFO|0664`) and **zero** `openat` for it; the dashboard renders rc 0 in 18 ms.
- The added regression `test/view.rs:533-548` creates `openspec/changes/active/tasks.md` (no `.openspec.yaml`) plus a `config.yaml` FIFO and asserts rc 0, so it exercises the formerly hanging path. The older no-change test (`:515`) remains as an additional case.

### F2/F3 (review-i5-08) — resolved
- `global_config::load` (`global_config.rs:62-73`) now gates on `fs::metadata(…).is_file()` and returns `GlobalConfig::defaults()` for FIFO/absent/non-file paths; reached from `root.rs:608` and `workset/cli.rs:122`. Probe: neutral dir + global `config.json` FIFO → rc 1 (17 ms), `strace` shows `statx(…, S_IFIFO)` and no open; pre-fix this was rc 124.
- Change `.openspec.yaml` FIFO → rc 0 (7 ms), no open; `tasks.md` FIFO → rc 0 (11 ms); custom `schema.yaml` FIFO → rc 0 (7 ms, warning path); `spec.md` FIFO is filtered by discovery (`list --specs` → rc 0 "No specs found"). No `rc 124` in any case.

## Residuals (all P3, non-blocking)

- **R1 — Inconsistent non-regular semantics between config and change metadata.** `read_project_schema` silently treats a non-regular project config as absent (`view.rs:834`), while `read_change_metadata` returns `Err("Failed to read metadata: not a regular file")` (`view.rs:849-850`), surfaced as a per-change warning. Both avoid the hang (probe rc 0); neither is covered by a dedicated test. Non-blocking consistency note.
- **R2 — Schema listing still advertises a schema whose `schema.yaml` is non-regular.** `collect_schema_names` uses `.exists()` (`view.rs:997`) while `schema_candidate` correctly rejects non-files (`:1045-1047`), so view may warn "not found" for an advertised name. No hang; cosmetic.
- **R3 — Metadata-then-open TOCTOU remains.** `read_regular` (`:661-664`), `global_config::load` (`:66-69`) and `root.rs:241-262` all check metadata before opening; a concurrent swap of a regular file to a FIFO between the two syscalls could still block. This is the existing shared guard pattern, not new to this fix. No concurrent-swap harness was run.
- **R4 — Weak assertions on init/update FIFO tests persist.** `test/integrations.rs:1541`, `:1563`, `:1585`, `:1602` still discard outcomes (`let _ = …`); they prove non-hang but not rc/post-state. Unchanged from `review-i5-08` F6 — not weakened, but regression sensitivity is limited. `config`/`view` tests do assert rc.
- **R5 — No direct unit test for the `global_config::load` non-regular guard.** It is covered indirectly by `test/view.rs:552-571`; a small unit test would tighten the guard.
- **R6 — Misplaced/duplicated doc comment persists.** `src/compat/integrations/mod.rs:260` still carries the `to_posix` sentence above `read_regular_text` (now followed by the correct sentence). Carried cosmetic `R6` from `review-i5-06`.
- **R7 — Coverage gap for non-config FIFO leaves in `view`.** No regression test covers change `.openspec.yaml`, `tasks.md` or custom `schema.yaml` FIFOs, although manual probes pass; the differential still does not exercise FIFO failures, so a green differential cannot detect this class.

## Test-integrity review

- Full suite on the frozen snapshot: **477 passed, 0 failed, 0 ignored** — main 197, cli 12, compat 28, completions 11, config_profile 8, integrations 118, store_mutate 32, store_setup 23, version 7, view 14, workset_open 10, worksets 17. This matches `proof.md:20`, `process.md:41/:52` and `run.json` G-IMPL evidence (477).
- `test/view.rs` is 14 (was 12): the 12 pre-existing view tests (including `view_does_not_hang_on_a_config_fifo`) are all still present, plus `view_does_not_hang_on_a_config_fifo_with_an_active_change` and `view_without_a_project_does_not_hang_on_a_global_config_fifo`; the active-change case is the F1 regression. `test/config_profile.rs` stays 8 and `test/integrations.rs` stays 118, so no prior case was removed.
- No `#[ignore]`, `should_panic` or skipped tests in `src/` or `test/`. The residual weak assertions (R4) pre-date this fix and were already reported; no assertion was weakened by the F1 patch.
- Differential: rc 0, **322 PASS / 0 FAIL** (24 normalizations), including `I5 view/empty` and the I4 families.

## Checks actually run

All on snapshot `204d86d…`, HEAD `ea118a7a…`, engine `072834b2…`.

| Check | Result |
|---|---|
| `cargo build --locked --offline` | Pass; binary SHA-256 `072834b2…` |
| `cargo test --locked --offline` | **Pass — 477 passed, 0 failed** (12 targets) |
| `cargo fmt --all --check` | Pass (rc 0) |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | Pass (rc 0, no diagnostics) |
| `python3 test/differential.py <engine> <oracle/bin/openspec.js> node` | **Pass — rc 0, 322 PASS / 0 FAIL** |
| `validate_collection.py` | Pass — 501 Markdown files, 1591 links/anchors, 26 version checks, 0 issues |
| `run_skill_evals.py --check-cases` | Pass — 20 cases |
| `check_script_inventory.py` | Pass — 56 in-scope files |
| `git diff --check` | Pass (rc 0) |
| `run_state.py snapshot` before/after | Identical `204d86d…`; HEAD unchanged |

Probes (isolated `/tmp/opencode/review-i5-09*`, `env -i`, isolated `HOME`, `timeout 10`, engine `072834b2…`):

| Probe | Result |
|---|---|
| `view` + project `config.yaml` FIFO + active change lacking `.openspec.yaml` | **Pass** — rc 0, 18 ms; strace `statx S_IFIFO`, no open |
| `view` in neutral dir + global `config.json` FIFO | **Pass** — rc 1, 17 ms, "No openspec directory found"; strace no open |
| `config list --json` / `config get profile` + global FIFO | **Pass** — rc 0, 13/10 ms |
| `update` + `projects.json` FIFO | **Pass** — rc 0, 23 ms; replaced by regular file |
| `init --tools github-copilot` + project config FIFO | **Pass** — rc 1, 8 ms, named non-regular refusal; FIFO preserved |
| `update --dry-run` + project config FIFO | **Pass** — rc 0, 56 ms; FIFO preserved |
| Change `.openspec.yaml` / `tasks.md` / custom `schema.yaml` FIFO under `view` | **Pass** — rc 0, ≤11 ms, no open |

Not run: Windows/macOS runtime, real-TTY rendering, `cargo audit` (not installed), concurrent-swap TOCTOU harness, oracle FIFO behaviour.

## Snapshot/process note

- Packet snapshot `204d86d…` is the current frozen source; recomputation matches before and after the whole gate. `git status --porcelain` remained 36 entries (the same tracked modifications plus the untracked change/run directories); no probe residue was left in the repository (all fixtures live under `/tmp/opencode`).
- `run.json` v24 records snapshot `204d86d…`/HEAD `ea118a7a…`, state `VERIFY`, with G-VERIFY/G-REVIEW pending and G-IMPL already citing 477 tests. That evidence is now accurate; I did not modify the record.
- `verification-i5-09` was not yet present when this review began; this report stands alone on the same fingerprint and does not restate its results.

## PDSA summary

- **Plan:** read the dispatch confirmations, `review-i5-08` F1–F6, the fixed `view.rs`/`global_config.rs` code and the new tests; confirm the packet fingerprint; build one frozen engine; trace every content read in `view.rs`; run the full gate plus FIFO probes and strace on the two formerly hanging paths.
- **Do:** `view.rs` has a single guarded content reader; `global_config::load` refuses non-files; 477 tests pass; 322/322 differential; fmt/clippy/validators/`diff --check` pass; all FIFO probes return without `rc 124`, and strace confirms `statx`-only (no `openat`) on the non-regular leaves.
- **Study:** the F1 duplicate resolver is closed and the new active-change fixture genuinely reaches it (strace evidence). Remaining items are consistency/coverage/TOCTOU notes (R1–R7), not blocking defects; the recorded 477 count and guarded-read claims are now accurate.
- **Act:** verdict **PASS, no blocking findings**; record residuals as non-blocking and bound to snapshot `204d86d…` + engine `072834b2…`. No source, test, contract or index edit was made.

## Lesson candidate (English, for the orchestrator)

- **Context:** final re-review of a FIFO guard fix after a duplicate project-config reader in `view.rs` left the new `view` command hanging.
- **Observation:** the fix routed all `view` content reads through one `read_regular` metadata-then-read helper and guarded `global_config::load`; the added regression test includes an active change without `.openspec.yaml`, and strace proves it reaches the guarded project config (`statx` on the FIFO, no `openat`) instead of passing vacuously.
- **Cause/confidence:** high — the original defect was a module-local duplicate resolver plus a fixture that could not reach it; the `view`-outside-project hang came from a fallback global read on the failure path.
- **Correction/result:** none applied (review role); verified resolution on the new snapshot.
- **Prevention:** after guarding a shared resolver, search each command module for its own copy and for global fallbacks reached only after local resolution fails; make each regression fixture construct the state that reaches the guarded read, and confirm with `strace` that the leaf is `stat`ed but not opened.
- **Limits:** Linux only; no concurrent-swap TOCTOU harness; Windows/macOS and real-TTY paths unverified.

## Return

- Invocation ID: **`review-i5-09`**
- Verdict: **PASS — no blocking findings.** `view.rs` reads of config/schema/tasks/`.openspec.yaml` all use `read_regular` (sole `fs::read`) or an `is_file` preflight; no duplicate unguarded resolver remains; `global_config::load` refuses non-regular files; view/config/init/update FIFO probes pass without `rc 124`; 477 tests and 322/322 differential pass; residuals R1–R7 are P3/non-blocking.
- Snapshot: `204d86d93e960d9da7016b4f2581b7dd1f5d6395bc8095953e426a0f12ea401e` (recomputed identical); HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; engine `072834b279fc25f0fe356be85049f7bb3c5b16603c8346b1bfaa0b8f9637472f`.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append).
