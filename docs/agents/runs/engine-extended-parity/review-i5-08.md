# Independent review — I5 `engine-extended-parity` (`review-i5-08`)

- Invocation: `review-i5-08`; run `engine-extended-parity`; agent `factory-reviewer`; host `black` (Linux); model `opencode-go/deepseek-v4.1-flash` (requested/observed); token/usage telemetry unavailable.
- Packet input snapshot: `d2b8b407349366fc87861ecfac835efb8eaaf79f92f58d30ac3ffb1f4ed5bb60`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Snapshot check: recomputed with the installed factory helper — full fingerprint **`d2b8b407349366fc87861ecfac835efb8eaaf79f92f58d30ac3ffb1f4ed5bb60`**, HEAD `ea118a7a…`. It matches the packet. During the first half of this review a transient unrelated untracked `openspec/` directory (host-installed `openspec-*` skills) made the fingerprint read `275f99c4…`; the host removed those skills mid-review and the fingerprint returned to the packet value. The engine source was unchanged throughout (no `src/`, `test/` or manifest mtime after 12:02:30).
- Engine: rebuilt from the frozen source with `CARGO_TARGET_DIR=/tmp/opencode/review-i5-08-target cargo build --locked --offline`, SHA-256 **`6b597011d221ba66142493d61682bf4edd3db46f42887e8939106676c151f953`**. All probes, the suite and the differential used this binary.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean; Node `v26.14.0`; Python `3.12.6`.
- Mode: read-only for source, tests, contract and Git index. This report and the mandatory `AGENTS.log` prompt append are the only project writes. No commit, stage, archive, publication or network action.
- Events: `review-i5-08` `dispatch_requested` and `dispatched` are present in `events.jsonl` with input snapshot `d2b8b40…`; only the orchestrator appends shared events.

## Verdict

**Changes required — one blocking gap (`F1`) contradicts the second confirmation.**

The named G2/G3/R4/R5 fixes are all verified: `config_cmd`, `root.rs`, `recorded_paths`, `pointer.rs` and the `init` Copilot path no longer open a non-regular file, and their FIFO probes return normally. Suite, fmt, clippy, differential and `git diff --check` are green (475 tests, 322/322 differential).

However, confirmation 2 ("no direct unguarded read remains for config/projects.json/skill paths in production init/update/view/config") is **not met**: `view` has its **own** unguarded project-config reader at `view.rs:818-836`, independent of the guarded `root.rs` resolver. With a project `openspec/config.yaml` FIFO and at least one change that lacks `.openspec.yaml`, `view` blocks (rc 124, strace-confirmed). The added regression test `view_does_not_hang_on_a_config_fifo` uses a project with no changes, so it never reaches this reader and gives false assurance. The guard expansion covered `root.rs` but missed the duplicate `view.rs` resolver, so this is a defect in the new I5 `view` surface and a same-class negative-control miss (`proof.md:86`).

Additionally, `global_config::load` (`global_config.rs:66`) remains a direct unguarded read of the global config path and is reachable from `view` (`root.rs:608`) when no local root exists; the observed test count (475) does not match the recorded 473; and residual `R6`/weak update assertions persist.

## Confirmation results (dispatch checklist)

| Requested confirmation | Result | Evidence |
|---|---|---|
| `config_cmd`, `root.rs`, `recorded_paths`, `pointer.rs`, `init` Copilot no longer open non-regular managed files | **Pass (named sites)** — but `view.rs` has its own duplicate config reader (F1) | `config_cmd.rs:57-68` (`metadata.is_file` guard); `root.rs:241-252` (`is_regular_file`) before `:262`/`:647`; `mod.rs:359-368` (`read_regular_text`); `pointer.rs:55-58`; `init.rs:82-92`/`:813-848` preflight. Probes P1/P2/P3/P8/P9/P10/P13 rc 0 or clean refusal. |
| No direct unguarded read remains for config/projects.json/skill paths in production init/update/view/config | **Fail** | F1: `view.rs:831` `fs::read` after `.exists()` (`:821`), reached via `resolve_schema_name_for_change` (`:804-816`) from `task_progress` (`:671`) and `workflow_status` (`:750-756`). P14 = **rc 124**; strace ends at `openat(…/proj/openspec/config.yaml, O_RDONLY|O_CLOEXEC) = ? ERESTARTSYS`. Also F2 global config. |
| No new defect / weakened test; 473 tests + differential intact | **Fail on count; pass on suite/differential** | Observed **475 passed / 0 failed** (not 473). Differential **322 PASS / 0 FAIL**. No `#[ignore]`/`should_panic`. `view` regression test misses the active-change path (F1). |
| Residuals documented and non-blocking | **Fail (incomplete)** | F1/F2/F3/F4 are not documented in the change artifacts; only F2's narrower init/update/config instances appear in earlier run reports. `R6` and the weak update assertions persist. |

## Findings

### F1 — Blocking (P2): `view` still opens a non-regular project `config.yaml` through its own resolver

- **Severity:** P2; blocking for confirmation 2 ("no direct unguarded read remains for config … in … view").
- **Anchor:** `src/compat/view.rs:818-836` `read_project_schema` — `yaml_path.exists()` (`:821`) is true for a FIFO, then `fs::read(path)` (`:831`) with no `is_file` guard. Reached from `resolve_schema_name_for_change` (`:804-816`, fallback when no `.openspec.yaml`) via `task_progress` (`:671`) and `workflow_status` (`:750-756`).
- **Trigger:** a project with `openspec/config.yaml` replaced by a FIFO and at least one change directory without `.openspec.yaml` (e.g. `openspec/changes/add-foo/{proposal.md,tasks.md}` regular), then `pentapro compat openspec view`.
- **Evidence (engine `6b597011…`):** probe P14 returns **rc 124** under `timeout 8`; `strace -f` ends at `openat(…/proj/openspec/config.yaml, O_RDONLY|O_CLOEXEC) = ? ERESTARTSYS`. The same project with a regular config is rc 0; the FIFO-config project with **no** change is rc 0, which is exactly why `test/view.rs:515` does not catch it.
- **Expected:** the non-regular managed leaf is treated as absent/refused before any content open, as `root.rs:241-252` now does.
- **Impact:** the shipped I5 `view` command hangs indefinitely on a FIFO at its own project config whenever a change is present. This is the same class and trigger shape as the previously blocking `G3`, which the guard expansion was meant to close; it also violates `proof.md:86` (non-regular managed path negative control).
- **Correction direction:** route `read_project_schema` (and `read_change_metadata`/`schema_candidate`, see F3) through an `is_file()` metadata guard or the guarded helper; add a view test whose fixture contains an active change (without `.openspec.yaml`) plus a config FIFO and asserts rc 0.

### F2 — Residual (P3): `global_config::load` is an unguarded global-config read reachable from `view`/workset

- `src/compat/global_config.rs:62-69` `load` calls `fs::read(&path)` with no regular-file filter. It is reached from `root.rs:608` (`resolve`, when no qualifying local root exists) and `workset/cli.rs:122` (`load_opener_table`).
- **Evidence (engine `6b597011…`):** probe P4 — `view` in an empty directory with a `$XDG_CONFIG_HOME/openspec/config.json` FIFO returns **rc 124**; strace ends at `openat(…/.config/openspec/config.json, O_RDONLY|O_CLOEXEC)`. Without the FIFO the same directory returns the normal "No openspec directory found" rc 1.
- **Disposition:** pre-existing (I4) same class, not introduced by the G2/G3/R4 fix, but it contradicts the broad wording of confirmation 2 and is not documented or scoped. Recommend guarding `load` with `read_regular_text`-style metadata and, if it is accepted as a follow-up, recording it explicitly.

### F3 — Residual (P3): other direct non-regular reads in `view` (change metadata / schema files)

- `src/compat/view.rs:838-846` `read_change_metadata` reads `.openspec.yaml` after `.exists()`; probe P15 (change `.openspec.yaml` FIFO) returns **rc 124**.
- `src/compat/view.rs:684-688` `task_progress` reads `tasks.md` (or resolved artifact files) directly; probe P11 (change `tasks.md` FIFO) returns **rc 124**.
- `src/compat/view.rs:1038-1046` `schema_candidate`/`load_schema_file` reads a schema `schema.yaml` after `.exists()`.
- These are not the confirmed config/projects.json/skill classes (except by loose reading), but they are the same local-DoS shape in the new `view` command and are undocumented. Recommend one guard pattern applied consistently.

### F4 — Residual (P3): test count in the change artifacts is stale (473 vs observed 475)

- `proof.md:20`, `process.md:41`, `process.md:52` and `run.json` G-IMPL evidence state **473 cargo tests**. The frozen snapshot runs **475** (per-target: `197+12+28+11+8+118+32+23+7+12+10+17`). The +3 over `review-i5-06`'s 472 are `config_profile +1`, `integrations +1`, `view +1`, consistent with the three added FIFO tests. The suite is green; only the recorded number is wrong.

### F5 — Residual (P3): misplaced/duplicated doc comment on `read_regular_text`

- `src/compat/integrations/mod.rs:260` still carries "Convert a path to POSIX separators (deterministic output on every host)." immediately above `read_regular_text` (`:262`); the same sentence is the correct comment for `to_posix` (`:269-270`). This is the prior `R6`; cosmetic and previously documented in `review-i5-06`, but still present.

### F6 — Residual (P3): weakened test strength on `update` FIFO cases

- `test/integrations.rs:1541`, `:1563`, `:1602` and `test/integrations.rs:1585` still discard the outcome (`let _ = …`). They prove the call returns (a hang stalls the test) but do not assert rc, refusal or post-state. The new `view`/`config` tests are stronger (they assert success), but the `view` test does not cover F1's active-change path.

## Test-integrity review

- Full suite on the frozen snapshot: **475 passed, 0 failed** across 12 targets (197+12+28+11+8+118+32+23+7+12+10+17). `test/integrations.rs` is 118 tests; `test/config_profile.rs` 8; `test/view.rs` 12. No `#[ignore]`, `should_panic` or skipped tests in `src/` or `test/`.
- New FIFO tests observed passing: `view_does_not_hang_on_a_config_fifo` (`test/view.rs:515`), `config_commands_do_not_hang_on_a_global_config_fifo` (`test/config_profile.rs:319`), `update_does_not_hang_on_a_projects_json_fifo` (`test/integrations.rs:1602`), plus the earlier init/update/marker/skill FIFO tests. None is weakened relative to the prior review.
- Coverage gaps (not weakened tests): `view` is only tested with no changes, so F1 is invisible; no test covers `global_config::load`, change `.openspec.yaml`, change `tasks.md`, or schema-file FIFOs; the differential still does not exercise FIFO failures.

## Checks actually run

All on the frozen snapshot (`d2b8b40…`, HEAD `ea118a7a…`) with engine `6b597011…`, unless noted.

| Check | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/opencode/review-i5-08-target cargo build --locked --offline` | Pass; binary SHA-256 `6b597011…` |
| `cargo test --locked --offline` | **Pass — 475 passed, 0 failed** (12 targets) |
| `cargo fmt --all --check` | Pass |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | Pass (no diagnostics, exit 0) |
| `python3 test/differential.py <engine> /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **Pass — rc 0, 322 PASS / 0 FAIL** |
| `git diff --check` | Pass (tracked modifications; new untracked files are covered by `cargo fmt`) |
| Factory snapshot recheck | `d2b8b40…` at receipt (after a transient unrelated `openspec/` drift that the host removed) == packet snapshot; HEAD unchanged |

Probes (isolated `/tmp/opencode/review-i5-08*`, `env -i`, isolated `HOME`/`XDG`, `CI=1`, `LC_ALL=C`, `TERM=dumb`, stdin `/dev/null`, `timeout 8`, engine `6b597011…`):

| Probe | Result |
|---|---|
| Global `config.json` FIFO, `config list --json` | **Pass** — rc 0 |
| Project `openspec/config.yaml` FIFO, `view` (no changes) | **Pass** — rc 0 |
| `<XDG_DATA_HOME>/openspec/projects.json` FIFO, `update` / `init` | **Pass** — rc 0; FIFO replaced by a regular JSON file (atomic write) |
| Project `config.yaml` FIFO + `github-copilot`, `init` / `update` / `update --dry-run` | **Pass** — rc 1 clean refusal (`init`, non-regular managed path) or rc 0 (`update`); FIFO preserved |
| Shared `SKILL.md` FIFO, `init` | **Pass** — rc 1 refusal (non-regular managed path) |
| Project `config.yaml` FIFO + active change (no `.openspec.yaml`), `view` | **Fail — rc 124** (F1) |
| Empty dir + global `config.json` FIFO, `view` | **Fail — rc 124** (F2) |
| Change `.openspec.yaml` FIFO, `view` | **Fail — rc 124** (F3) |
| Change `tasks.md` FIFO, `view` | **Fail — rc 124** (F3) |
| Spec `spec.md` FIFO, `view` | **Pass** — rc 0 (discovery filters non-regular spec files) |
| strace for the failing cases | blocked `openat(…, O_RDONLY|O_CLOEXEC)` at the named leaf |

Not run: Windows/macOS runtime, real-TTY color/rendering, `cargo audit` (not installed), a concurrent-swap TOCTOU harness, oracle FIFO behavior.

## Snapshot/process note

- The packet snapshot `d2b8b40…` is the current frozen source. A transient unrelated untracked `openspec/` directory (from host-installed `openspec-*` skills) appeared before this review and was removed mid-review by the host; it moved the full fingerprint to `275f99c4…` temporarily but never touched engine source. The final recomputation matches the packet exactly.
- Reading the durable record: `run.json` v23 still records `d2b8b40…` and HEAD `ea118a7a…`, which are now accurate. Its G-IMPL evidence says 473 tests; the true count is 475 (F4). I did not modify the record.
- I made no source, test, contract or index edit. `review-i5-07`/`verification-i5-07` are outside this invocation's snapshot; this report is bound to `d2b8b40…` and engine `6b597011…`.

## PDSA summary

- **Plan:** read the dispatch confirmations, `review-i5-06`, `verification-i5-06`/`07`, the change contract and the changed integration/config/view/root code; freeze the packet snapshot; build; run the full gate; probe every named seam and adjacent config readers with FIFOs.
- **Do:** the named G2/G3/R4/R5 sites are guarded and their probes pass; suite 475/0, differential 322/0, fmt/clippy/`diff --check` pass. Probing the `view` command beyond its no-change fixture exposed F1 (`view.rs:831`, rc 124 with an active change) and the adjacent `global_config`/change-file/schema reads.
- **Study:** the guard expansion verified `root.rs` but the new `view` code has a duplicate config resolver that was not guarded; the regression test's fixture cannot reach it, so the suite stayed green. The recorded 473 is stale (475). The packet snapshot is now stable.
- **Act:** report **changes required** for F1 (P2) with exact trigger/anchors/evidence and a concrete test correction; list F2–F6 as non-blocking residuals that must be documented or scoped. No source/test/contract edit was made here (read-only role).

## Lesson candidate (English, for the orchestrator)

- **Context:** final read-only review of a FIFO-guard expansion that added `is_file`/`read_regular_text` guards to config, projects.json and pointer readers.
- **Observation:** the fix guarded the shared `root.rs` resolver but the new `view` module kept its own `read_project_schema` (`view.rs:831`) that still does `fs::read` after `.exists()`; the regression test used a no-change project, so it could not reach that reader, and the suite stayed green while `view` hung (rc 124) on a config FIFO with an active change.
- **Cause/confidence:** high — strace-confirmed blocked `openat` on the project `config.yaml`; rc 124 probe; anchors `view.rs:818-836`, `:804-816`, `:671`, `:750-756`.
- **Correction/result:** none applied (review role); reported F1 as blocking with a required active-change FIFO test and flagged the adjacent unguarded `global_config::load` and change-file reads.
- **Prevention:** after guarding a shared resolver, search for duplicate resolvers in the new command modules and make each regression test construct the state that actually reaches the guarded code (here: an active change without `.openspec.yaml`), not just the trivial empty project.
- **Limits:** Linux only; first half of the review ran against a transient host-installed `openspec/` drift that later cleared; no TOCTOU harness or oracle FIFO behavior.

## Return

- Invocation ID: **`review-i5-08`**
- Verdict: **changes required** — F1 (P2, blocking): `view` still opens a non-regular project `openspec/config.yaml` via its own resolver (`view.rs:831`; rc 124, strace-confirmed) when an active change lacks `.openspec.yaml`, contradicting confirmation 2 and the `proof.md:86` negative control; the added `view` test does not cover it. The named G2/G3/R4/R5 fixes pass, and 475 tests + 322/322 differential pass.
- Snapshot: input `d2b8b407349366fc87861ecfac835efb8eaaf79f92f58d30ac3ffb1f4ed5bb60` (matches the recomputed frozen fingerprint); HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; engine `6b597011d221ba66142493d61682bf4edd3db46f42887e8939106676c151f953`.
- Checks: 475 cargo tests; 322/322 differential; fmt, clippy `-D warnings`, `git diff --check` pass.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append).
