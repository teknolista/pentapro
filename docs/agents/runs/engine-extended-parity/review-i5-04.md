# Independent review — I5 `engine-extended-parity` (`review-i5-04`)

- Invocation: `review-i5-04`; run `engine-extended-parity`; session `ses_db98b218dffevmsit7b5qrDWG7`.
- Packet input snapshot: `2da9e08fb012cf0616c4ccb8650401517d9bfa9af2fd582a9fa0a83eb54129c2`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Observed snapshot: **`2da9e08fb012cf0616c4ccb8650401517d9bfa9af2fd582a9fa0a83eb54129c2`** — recomputed before and after the review with `.agents/skills/software-factory/scripts/run_state.py snapshot`; it matches the packet and `run.json` record 19.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (matches packet; unchanged).
- Observed engine binary: `target/debug/pentapro`, SHA-256 **`e034e6fe2b2310edff19210c7a481ac60185b7de53971c432aa2af111dd294dc`** (fresh `cargo build --locked --offline`, 0.06 s; used for every probe and the differential).
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, Node `v26.14.0`.
- Environment: Linux; `rustc 1.100.1`, `cargo 1.100.1`, Python `3.12.6`, Node `v26.14.0`.
- Mode: read-only for source, tests, contract and Git index. This report is the only project write; the mandatory `AGENTS.log` prompt append happened before review. No commit, stage, archive, publication or network action.
- Events: `review-i5-04` `dispatch_requested` + `dispatched` are present in `events.jsonl` with input snapshot `2da9e08…` and the session above; only the orchestrator appends shared events.

## Verdict

**Changes required.** C2 (failed-tool output) and the shared-skill read hang are fixed and coherent. One part of C1 remains open: the `Ops::read` non-regular guard is **not applied on two read paths**, so a FIFO still hangs real commands:

1. **`init` hangs on a `.openspec-target` FIFO.** Tool detection runs through `init.rs:151` `RealOps::default()`, whose `read` has `root: None` and therefore skips the guard (`plan.rs:213-239` falls straight to `fs::read_to_string`). `detect::read_tool_list` (`detect.rs:23-31`, reached from `available_tools`/`configured_tools`) opens the marker and blocks: `timeout 10` → **rc 124**; `strace` shows `openat(…/.openspec-target, O_RDONLY) = ? ERESTARTSYS`.
2. **`update --dry-run` hangs on a shared-skill FIFO.** The dry-run `Recorder` seam (`plan.rs:637-656`) has no non-regular check and falls through to `fs::read_to_string`; `timeout 10` → **rc 124**; `strace` shows `openat(…/.agents/skills/openspec-propose/SKILL.md, O_RDONLY)` blocking. I5-R21 requires the dry run to report and exit 0, not hang.

The dispatch’s own confirmation (“`Ops::read` refuses/non-hangs on FIFOs”) therefore fails on these two fixtures. Neither re-opens the outside-project write boundary. C2 is resolved and the full suite/differential are intact.

## Confirmation results (dispatch checklist)

| Requested confirmation | Result | Evidence |
|---|---|---|
| `Ops::read` refuses/non-hangs on FIFOs (shared skill leaf) | **Pass** | FIFO `.agents/skills/openspec-propose/SKILL.md`, `init --tools agents` → rc 1, `✖ Error: …/SKILL.md: non-regular managed path: …` |
| Same for `.openspec-target` / dry-run | **Fail (C1r)** | FIFO `.agents/skills/.openspec-target` + `init` → **rc 124 hang**; shared-skill FIFO + `update --dry-run` → **rc 124 hang** |
| Legitimate managed skill symlinks still work, no false drift | **Pass** | `init --tools claude` → `Created: Claude Code`, six `../../.agents/skills/<skill>` links; re-init → rc 0 `Refreshed`; `update` → rc 0 `All 1 tool(s) up to date`; no failures/drift |
| Failed-tool output: deduped id, reason, excluded from `Created:`/location, stderr line, exit 1 | **Pass** | `.claude` and `.claude/skills` symlinks → rc 1; `OpenSpec Setup Incomplete`; `Failed: Claude Code (could not link …: symlinked managed path …)` once; no `Created`/`(also in …)` for the failed tool; stderr `✘ Setup failed for Claude Code` |
| No new defect / weakened test; full suite + differential intact | **Pass (with coverage gap)** | 467 cargo tests pass; differential 322/322; fmt/clippy/`git diff --check` pass. New tests are additive; **no test covers the two hanging read paths** |
| Residuals documented and non-blocking | **Partial** | C2 and shared-skill fixes hold; C1r is a new/unclosed blocking residual; the other residuals remain documented non-blocking |

## Findings

### C1r — Blocking (P2): non-regular read guard is bypassed on detection and dry-run paths

- **Severity:** P2 (local availability; attacker needs project write access), **blocking for the dispatch’s FIFO confirmation** and for `production.md:83` / `project.md:115`.
- **Contract:** `project.md:110` (init preflights managed paths), `project.md:115` (managed-path guards incl. non-regular refusal), `production.md:83` (symlinked or non-regular managed paths refused), `proof.md:86` (negative non-regular cases), `product.md` I5-R21 (dry run reports and exits 0), `oracle-matrix.md` I5-INIT-20 failure fixtures.
- **Cause — trigger A (init detection):**
  - `src/compat/integrations/init.rs:151` — `let ops = RealOps::default();` (no root).
  - `src/compat/integrations/detect.rs:111-112` `available_tools` and `:150-165` `configured_tools` call `read_tool_list` (`detect.rs:23-31`).
  - `src/compat/integrations/plan.rs:213-239` `RealOps::read` only guards inside `if let Some(root) = &self.root`; with `None` it runs `fs::read_to_string(path)` on the FIFO.
  - Reproduction: `timeout 10 … pentapro compat openspec init --tools agents --scope project` with `.agents/skills/.openspec-target` = FIFO → **rc 124**, empty stdout/stderr; `strace` last syscall `openat(… .openspec-target, O_RDONLY|O_CLOEXEC) = ? ERESTARTSYS`. Fresh init and extend-mode init both hang.
- **Cause — trigger B (update dry-run):**
  - `src/compat/integrations/plan.rs:637-656` `Recorder::read` has no non-regular check (`blocked` only handles staged/deleted ancestors) and falls through to `fs::read_to_string`.
  - Reproduction: `update --dry-run` with `.agents/skills/openspec-propose/SKILL.md` = FIFO → **rc 124**; `strace` shows the blocking `openat` on `SKILL.md`.
- **Expected:** a named non-regular refusal (rc 1) or a dry-run report with rc 0, in every case without an unbounded block.
- **Impact:** a crafted/accidental FIFO at a managed marker or skill file hangs `init` and `update --dry-run` indefinitely with no diagnostics. The contract’s non-regular-refusal claim is still false on these read-first paths, and the newly added guard covers only rooted `RealOps::read`.
- **Correction direction:** apply the non-regular/containment check to every read seam before opening the file — e.g. make `RealOps::read` refuse non-regular leaves even when `root` is `None` (metadata only), and add the same `symlink_metadata`/regular-file check to `Recorder::read` before `fs::read_to_string`. Alternatively pass `RealOps::at(&project)` for detection. Because `read_tool_list` swallows read errors (`.ok()`), the marker case then flows to the guarded write and exits 1; the dry-run recorder then records the planned change without opening the FIFO.
- **Regression check:** add tests for a `.openspec-target` FIFO (fresh and extend init) and a shared-skill FIFO under `update --dry-run`; both must be rc ≠ 124 (init rc 1 via the guarded write, dry run rc 0). Keep the existing `init_refuses_a_non_regular_*` tests green.

### P3 — Non-blocking: per-tool leaf FIFO is tolerated but reported as present

- `init --tools claude` with `.claude/skills/openspec-propose/SKILL.md` = FIFO → rc 0, no hang (guard refuses the read, `link_spot` returns `User`), but stdout still prints `(also in .claude/skills/)` although no link was created. No outside write or hang; the location claim is the only inaccuracy. Low impact; optionally refuse/report the non-regular leaf or suppress the location parenthetical when the link was not created.
- Anchor: `src/compat/integrations/skills.rs:156-168` (`link_spot` maps read error to `User`), `init.rs:313-335` location line.

### P3 — Non-blocking: `update` treats a `FIFO .openspec-target` as “no configured tools”

- `update` (rooted `RealOps::at`, `update.rs:125`) refuses the marker read inside `read_tool_list` (`detect.rs:23-31`) and therefore reports `No configured tools found.` with **rc 0** instead of an explicit non-regular refusal. It does not hang or write, but a corrupted managed marker silently drops the configured tool set. Non-blocking relative to the FIFO-hang confirmation; worth an explicit refusal.

### P3 — Residual parity: failure stderr wording differs from the pinned oracle

- Engine stderr: `✘ Setup failed for Claude Code` (and the synchronous `- Setting up …` line). Oracle pins `✖ Failed for Claude Code` + `✖ Error: OpenSpec setup failed for: Claude Code` (I5-INIT-20). The stdout `Failed:` line is now deduped and carries a reason and no false `Created`/location entry, so the dispatch’s coherence check passes; the stderr bytes are a recorded-or-unrecorded divergence. Recommend recording it under the I5-D table or aligning the wording; not blocking for this dispatch.

## Confirmed resolved (C2 and legitimate symlinks)

- **C2 output coherence — resolved.** `init.rs:266-285` dedupes `failed_ids` (sort+dedup) and filters failed tools out of `created`/`refreshed`; `:313-335` skips failed tools in the `(also in …)` location list; `:466-470` derives `failure_count` from the deduped ids and emits the failure stderr line for every setup tool (selected or configured-before); `cli.rs:152` returns 1. Probes `.claude`, `.claude/skills`, and “configured claude then `--tools agents`” all show rc 1, one `Failed: Claude Code (<reason>)`, no `Created`/location claim for Claude, and a stderr failure line.
- **Shared-skill FIFO — resolved for rooted ops.** FIFO `.agents/skills/<skill>/SKILL.md` under `init`/`update` now returns rc 1 (or a plan failure) with `non-regular managed path`, no hang.
- **Legitimate managed symlinks:** normal `init`/re-init/`update` for `agents` and `claude` are idempotent with no false drift; per-tool links remain `../../.agents/skills/<skill>`.

## Test-integrity review

- Full suite is green (467 passed) while C1r is open, because the failing read paths have no test:
  - `test/integrations.rs:1478` `init_refuses_a_non_regular_shared_skill_without_hanging` covers only the rooted shared-skill install path.
  - `test/integrations.rs:1417` covers only `openspec/config.yaml`; there is no `.openspec-target` FIFO case and no `update --dry-run` FIFO case.
- `test/integrations.rs:1435` `init_reports_a_failed_tool_when_its_link_parent_is_symlinked` is strengthened this round (asserts `failed == 1`, `Setup Incomplete`, a single `Failed: Claude Code (…)`, no `Created: … Claude Code`, a stderr failure line, and no outside write). No pre-existing assertion was weakened; the I5 integration tests are new relative to HEAD, so there is no removed baseline assertion.
- `git diff --check` is clean; `cargo fmt --all --check` and `cargo clippy --all-targets -- -D warnings` are clean.
- The differential has no FIFO/init-mutation coverage, so it cannot see C1r (unchanged breadth gap).

## Checks actually run

| Check | Result |
|---|---|
| `cargo build --locked --offline` | Pass (`Finished`, 0.06 s; binary `e034e6fe…`) |
| `cargo test --locked --offline` | **Pass — 467 passed, 0 failed** across 12 targets: 197+12+28+11+7+112+32+23+7+11+10+17 |
| `cargo fmt --all --check` | Pass (rc 0) |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | Pass (rc 0, zero diagnostics) |
| `git diff --check` | Pass (rc 0) |
| `python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **Pass — rc 0, 322 PASS / 0 FAIL**; engine `e034e6fe…`, oracle `f1cd852f…`, Node `v26.14.0` |
| Snapshot recheck (`run_state.py snapshot`) | `2da9e08…` before and after; HEAD `ea118a7a…` |

Probes (isolated `/tmp/opencode/review-i5-04`, `env -i`, isolated `HOME`/XDG, `CI=1`, `LC_ALL=C`, `timeout 10`, engine `e034e6fe…`):

| Probe | Result |
|---|---|
| FIFO `.agents/skills/openspec-propose/SKILL.md`, `init --tools agents` | rc 1, `non-regular managed path` (fixed) |
| FIFO `.agents/skills/.openspec-target`, `init --tools agents` | **rc 124 hang** |
| FIFO `openspec/config.yaml`, `init --tools agents` | rc 1, `non-regular managed path` (unchanged) |
| FIFO `.claude/skills/openspec-propose/SKILL.md`, `init --tools claude` | rc 0, non-hang, false `(also in .claude/skills/)` (P3) |
| Normal `init --tools agents`; re-init; `update` | rc 0 / rc 0 / rc 0, no drift |
| Normal `init --tools claude`; re-init; `update` | rc 0, symlinks kept, no drift |
| `.claude -> outside`, `init --tools claude` | rc 1, `Setup Incomplete`, one `Failed: Claude Code (…)`, no `Created`, no location claim, stderr failure line |
| `.claude/skills -> outside`, `init --tools claude` | rc 1, same coherent shape |
| configured claude, `.claude -> outside`, `init --tools agents` | rc 1, `Created: Other / Universal`, `Failed: Claude Code (…)`, stderr failure line |
| shared-skill FIFO, `update` (non-dry) | rc 1, `✗ Failed: openspec (… non-regular managed path …)` |
| shared-skill FIFO, `update --dry-run` | **rc 124 hang** |
| `.openspec-target` FIFO, initialized project, `update` | rc 0, `No configured tools found.` (P3) |

Not run: Windows/macOS runtime, real-TTY color/rendering, `cargo audit` (not installed), network oracle `install`, a true concurrent-symlink TOCTOU harness.

## Residual gaps (non-blocking unless noted)

- **C1r (blocking):** `.openspec-target` FIFO hangs `init`; shared-skill FIFO hangs `update --dry-run` (rootless `RealOps` detection + unguarded `Recorder::read`).
- **C1r test gap:** no `.openspec-target` FIFO test and no `update --dry-run` FIFO test.
- **P3:** per-tool leaf FIFO tolerated with a false location claim; `update` on a marker FIFO silently reports no configured tools; failure stderr wording differs from the pinned oracle and is not in the I5-D table.
- **N3:** half-marker completion instructions remain generic (`Invalid marker state …` + generic manual line), documented non-blocking.
- **N5:** telemetry type-error text confirmed by probe only; no automated test (documented).
- **N6:** capture command provenance still not fully recorded (documented).
- **R3:** `view` brace caps still silently truncate; no 17-level/1024-pattern CLI case (pre-existing).
- **TOCTOU:** managed-path guards remain check-then-use (`plan.rs:114-163`); no race harness.
- **Partial mutation before refusal:** `create_structure` still precedes some guarded writes (inside the project only).
- **Guard bypasses outside the `Ops` seam:** `legacy.rs`/`adapters.rs` empty-dir `remove_dir` calls are not routed through the guard (empty-dir only, low impact).
- **Differential breadth:** real `init`/`update` mutations and FIFO/dry-run failures are not compared, so C1r is invisible to the harness.
- **Environment:** Linux only; no cross-platform runtime; `cargo audit` not installed.

## Snapshot/process note

The packet fingerprint `2da9e08…` was stable on receipt and after the full suite, clippy, the differential and the probes; HEAD `ea118a7a…` unchanged. `plan.rs` mtime is 10:41:49, `init.rs` 10:39:38, `test/integrations.rs` 10:40:42, `skills.rs` 09:51:43, `cli.rs` 10:26:07; a fresh `cargo build` confirmed `target/debug/pentapro` (`e034e6fe…`) matches the current sources. The only writes by this review are this report and the mandatory `AGENTS.log` append (both excluded from the factory fingerprint). No source/test/contract edit was made.

## PDSA summary

- **Plan:** read `review-i5-03.md`, `verification-i5-03.md`, `run.json` and the current `plan.rs`/`init.rs`/`skills.rs`/`detect.rs`/`cli.rs`; rebuild; run the full suite, fmt, clippy and the 322-case differential; reproduce the C1 FIFO fixtures (shared skill, marker, per-tool leaf, config), the C2 failure fixtures (`.claude`, `.claude/skills`, configured-before), and the legitimate-symlink re-init/update idempotence.
- **Do:** built `e034e6fe…`; 467 cargo tests passed; 322/322 differential; probes showed the shared-skill/config FIFOs and C2 output fixed, but `init` (marker FIFO) and `update --dry-run` (shared-skill FIFO) still hit rc 124 with `strace` confirming unguarded `openat`.
- **Study:** the C1 fix guarded only rooted `RealOps::read`; detection uses rootless `RealOps::default()` and dry-run uses `Recorder`, whose `read` has no non-regular check. The suite is green because neither path has a test. C2, the shared-skill refusal, and legitimate symlink idempotence are confirmed.
- **Act:** report **changes required** with C1r (two bounded read-path triggers) plus the P3 residuals; hand the correction (guard every read seam / route detection through a rooted ops) and two regression fixtures to the implementer. No source/test/contract edits here.

## Lesson candidate (English, for the orchestrator)

- **Context:** final read-only re-review of a change after a “non-regular read guard” fix was reported complete.
- **Observation:** the guard was applied only to the rooted `RealOps::read`, while `init` tool detection uses a rootless `RealOps::default()` and `update --dry-run` uses the separate `Recorder` seam; a FIFO at `.agents/skills/.openspec-target` and at a shared `SKILL.md` still hung commands (rc 124) with the suite green. C2 output was genuinely fixed.
- **Cause/confidence:** high — strace-confirmed blocking `openat` on both fixtures, source anchors `init.rs:151`, `detect.rs:23-31/111-165`, `plan.rs:213-239` and `:637-656`.
- **Correction/result:** none applied (review role); reported C1r with the exact triggers and the two missing regression fixtures.
- **Prevention:** when a guard is added to a trait method, enumerate every implementation and every construction site (including default/rootless and dry-run seams) and assert the whole read/write path at the CLI boundary; derive negative tests from the originally reported fixtures, not only the edited seam.
- **Limits:** Linux only; the oracle also hangs on FIFO fixtures, so this is engine hardening beyond oracle parity; no TOCTOU harness.

## Return

- Invocation ID: `review-i5-04`
- Verdict: **changes required**
- Blocking: **C1r** — the `Ops::read` non-regular guard is bypassed on (a) `init` tool detection via `init.rs:151` `RealOps::default()` + `plan.rs:213-239` (FIFO `.agents/skills/.openspec-target` → rc 124) and (b) `update --dry-run` via `Recorder::read` `plan.rs:637-656` (FIFO shared `SKILL.md` → rc 124).
- Confirmed: C2 output coherence (deduped id, reason, excluded from `Created`/location, stderr failure line, rc 1); shared-skill FIFO refused (rc 1); legitimate managed skill symlinks idempotent with no drift.
- Checks: 467 cargo tests pass; 322/322 differential; fmt/clippy/`git diff --check` pass.
- Snapshot: `2da9e08fb012cf0616c4ccb8650401517d9bfa9af2fd582a9fa0a83eb54129c2`; HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; engine `e034e6fe2b2310edff19210c7a481ac60185b7de53971c432aa2af111dd294dc`.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append).
