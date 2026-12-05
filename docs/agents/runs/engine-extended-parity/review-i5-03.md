# Independent review — I5 `engine-extended-parity` (`review-i5-03`)

- Invocation: `review-i5-03`; run `engine-extended-parity`.
- Packet input snapshot: `9ce80aedf58705f7a9cc44cdfd26c198ff802bdf359207d94175b22160e4dced`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Observed snapshot: **`9ce80aedf58705f7a9cc44cdfd26c198ff802bdf359207d94175b22160e4dced`** — recomputed before and after the review with `.agents/skills/software-factory/scripts/run_state.py snapshot`; it matches the dispatch packet.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (matches packet; unchanged).
- Observed engine binary: `target/debug/pentapro`, SHA-256 **`8ead1d230de8a647cea49c8fa3736930ab684aff2cd1e5946116462559bc15ee`** (rebuilt from this snapshot; stable across the probes).
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, Node `v26.14.0`.
- Mode: read-only for source, tests, contract and Git index. This report is the only project write; the mandatory `AGENTS.log` prompt append happened before review. No commit, stage, archive, publication or network action.
- Events: `review-i5-03` `dispatch_requested` + `dispatched` are present in `events.jsonl` with input snapshot `9ce80aed…` and session `ses_db9994681ffeKb7xjgKRvCqEuN`; only the orchestrator appends shared events.

## Verdict

**Changes required.** The B1r closure itself holds: `init` now exits 1 with `OpenSpec Setup Incomplete` when a per-tool link fails (symlinked `.claude` and `.claude/skills`), writes nothing outside the project, and lets unrelated tools succeed. The prior P1 snapshot-binding problem is resolved (the packet fingerprint is the current worktree). However two requested confirmations fail:

1. **Non-regular managed paths are not refused without hanging.** A FIFO at a shared skill file (`.agents/skills/<skill>/SKILL.md`) or a per-tool link leaf (`.claude/skills/<skill>/SKILL.md`) hangs `init` and `update` (`timeout 10` → rc 124, no output). Only the write path is guarded; `Ops::read` still calls `fs::read_to_string` and blocks. This contradicts `project.md:115,127`, `production.md:83` and `proof.md:86` and the dispatch’s explicit “refused without hanging” check.
2. **Failure output/stderr is not coherent with the oracle or with itself.** A failed tool is still printed under `Created:`, the `Failed:` list repeats the raw tool id once per skill (`claude` six times) with no reason, the `(also in …)` location line still claims links that failed, and a failed configured-but-not-selected tool appears in stdout `Failed:` while its stderr failure line is omitted. Contract `oracle-matrix.md:156` (I5-INIT-18) and `:158` (I5-INIT-20) are normative S rows and require the pinned failure output.

Both defects are bounded and independently fixable; neither re-opens the outside-project write boundary. Details, anchors and correction directions are below.

## Confirmation results

| Requested confirmation | Result | Evidence |
|---|---|---|
| `init` exits 1 with `Setup Incomplete` on a per-tool link failure (`.claude`) | **Pass** | Probe P1: rc 1, `OpenSpec Setup Incomplete`, `✘ Setup failed for Claude Code`; outside dir empty, `.claude` kept as symlink |
| Same for `.claude/skills` | **Pass** | Probe P2: rc 1, `Setup Incomplete`; outside dir empty, link kept |
| Unrelated tools still succeed | **Pass** | Probe P3 `--tools claude,agents`: rc 1; claude failed, `Other / Universal` reports `✔ Setup complete`; `.agents/skills` has the 6 skills |
| No new defect in `skills.rs`/`init.rs`/`cli.rs`; failure counts/output/stderr coherent | **Fail (C2)** | `Created: Claude Code` for the failed tool; `Failed: claude, claude, claude, claude, claude, claude`; stderr/stdout disagree for a configured non-selected tool |
| Non-regular managed paths refused without hanging | **Fail (C1)** | FIFO at shared skill file and per-tool link leaf hangs `init`/`update` (rc 124); only `openspec/config.yaml` is refused |
| Remaining `review-i5-02` findings resolved or documented non-blocking | **Partial** | B1r core fixed; P1 fixed; N5 telemetry text fixed (untested); N3/N7 documented non-blocking; the non-regular residual is still open on the read path |

## Findings

### C1 — Blocking (P2): non-regular managed files still hang on the read path

- **Severity:** P2 (local availability; requires local write access to the project). **Blocking for the stated “non-regular managed paths are refused without hanging” acceptance claim.**
- **Contract:** `project.md:115` (“All writes go through managed-path guards (symlink/non-regular refusal)”), `project.md:127` (init/update refuse symlinked/non-regular managed paths), `production.md:83` (“Symlinked or non-regular managed paths are refused”), `proof.md:86` (negative cases: “Symlinked/non-regular managed paths”), `oracle-matrix.md:294` (security coverage includes non-regular managed paths). Dispatch confirmation item 3.
- **Cause:** the B1r-round guard only covers write/remove/link/move. `src/compat/integrations/plan.rs:145-163` (`guard_file`) refuses a non-regular leaf, but `src/compat/integrations/plan.rs:213-215` (`Ops::read`) is an unguarded `fs::read_to_string`. Two managed read sites precede any guarded write:
  - `src/compat/integrations/skills.rs:268` — `let current = ops.read(&target).ok();` on each shared skill file (`.agents/skills/<skill>/<relative>`);
  - `src/compat/integrations/skills.rs:156` — `ops.read(&skill_file)` in `link_spot` for a per-tool link leaf.
  Opening a FIFO for reading blocks until a writer appears; init/update buffer output until the end, so the command appears to hang with no diagnostics.
- **Reproduction (engine `8ead1d…`, isolated `/tmp/opencode/review-i5-03`, `CI=1`, isolated `HOME`/XDG, `LC_ALL=C`, `timeout 10`):**
  - `proj/.agents/skills/openspec-propose/SKILL.md` = FIFO → `init --tools agents --scope project` → **rc 124**, empty stdout/stderr.
  - same FIFO then `update` → **rc 124**, empty stdout/stderr.
  - `proj/.claude/skills/openspec-propose/SKILL.md` = FIFO → `init --tools claude` → **rc 124**.
  - control: `proj/openspec/config.yaml` = FIFO → **rc 1**, `✖ Error: Path is outside the allowed directory: …/openspec/config.yaml (non-regular managed path)` (guard works).
- **Expected:** a refusal (rc 1, named non-regular/managed path) with no unbounded block, for every managed path the command reads or writes.
- **Impact:** a crafted (or accidental) FIFO inside the project makes `init`/`update` hang indefinitely with no message; the contract’s non-regular-refusal claim remains false for read-before-write paths. The oracle also hangs on these fixtures, but the engine explicitly claims hardening beyond the oracle and the task asks for confirmation.
- **Correction direction:** preflight `Ops::read` (or a dedicated metadata check in `skills.rs` before `ops.read`) with `symlink_metadata` and refuse non-regular leaves; apply the same check in `link_spot`. Add regression cases for a FIFO/socket at a shared skill file, a per-tool link leaf, and `update` (not only `openspec/config.yaml`).
- **Regression check:** the new FIFO cases must hang before the fix and return rc 1 after; the existing `init_refuses_a_non_regular_managed_leaf_without_hanging` and the full suite stay green.

### C2 — Blocking (P2): failure output and stderr are incoherent and not oracle-shaped

- **Severity:** P2 (output correctness/parity). **Blocking for the output-parity acceptance claim** (S rows I5-INIT-18/20).
- **Contract:** `oracle-matrix.md:156` (I5-INIT-18: “Output reports created/refreshed/failed tools … failed tools fail the command”), `oracle-matrix.md:158` (I5-INIT-20: failure/notes lines “exact bytes captured per fixture”), `proof.md:7` (S-row stdout parity after declared normalization).
- **Cause/anchors:**
  - `src/compat/integrations/init.rs:276-280` builds `failed` from **every** `install.failures` entry; `src/compat/integrations/skills.rs:308-313` pushes one `ToolFailure` per failed skill link, and the raw `tool.value` is stored. A single tool therefore repeats once per skill.
  - `src/compat/integrations/init.rs:266-280` computes `created`/`refreshed` from `selected` with no failure filter, so a failed tool is still reported as created.
  - `src/compat/integrations/init.rs:313-335` prints `(also in <tool dir>)` from `selected[].project_skills_dir` regardless of link failure, then `Failed: {failed.join(", ")}` with ids only and no reason.
  - `src/compat/integrations/init.rs:445-466` derives `failure_count` from the same per-skill list and emits stderr lines only for `selected`, so a failed `configured_before` tool gets a stdout `Failed:` entry but no stderr failure line.
  - `src/compat/integrations/cli.rs:152` returns 1 correctly (`outcome.failed > 0`), so the exit contract holds.
- **Reproduction (P1/P2/P3 vs oracle):**

| Case | Engine | Oracle |
|---|---|---|
| `.claude -> outside`, `--tools claude` | `Created: Claude Code`; `6 skills … (also in .claude/skills/)`; `Failed: claude, claude, claude, claude, claude, claude`; stderr `✘ Setup failed for Claude Code` | `Failed: Claude Code (Path is outside the allowed directory: …/.claude/skills)`; no `Created` for Claude; no location claim; stderr `✖ Failed for Claude Code` + `✖ Error: OpenSpec setup failed for: Claude Code` |
| `.claude/skills -> outside`, `--tools claude` | same as above | same pinned line |
| `.claude -> outside`, then `init --tools agents` (claude was configured) | `Failed: claude, …` on stdout; stderr only `✔ Setup complete for Other / Universal`; rc 1 | (oracle refreshes configured tools with its own failure block) |

- **Impact:** the output tells the user a tool that failed was `Created`, claims links that do not exist, and prints a duplicated, reason-free failure list; stdout and stderr disagree for a refreshed failing tool. I5-INIT-18 requires coherent created/refreshed/failed reporting and I5-INIT-20 pins the failure lines.
- **Correction direction:** dedupe `install.failures` by tool, use the display name and the guard reason, exclude failed tools from `Created`/`Refreshed` and from the location parenthetical, include every failed setup tool (selected or refreshed) in stderr, and match the pinned `✖ Failed for …` / `✖ Error: OpenSpec setup failed for: …` wording. Add an exact-bytes failure fixture.
- **Regression check:** `.claude` and `.claude/skills` fixtures assert one failure entry per tool, no `Created` for the failed tool, no false location, rc 1, and the pinned stderr; existing success fixtures stay byte-identical.

### Confirmed resolved / documented non-blocking

- **B1r core — resolved.** `init.rs:215` now keeps `install.failures`; `init.rs:287-291` emits `OpenSpec Setup Incomplete`; `cli.rs:152` returns 1. Probes P1/P2 show rc 1 with no outside write and the symlink kept; P3 shows the unrelated universal tool succeeding (`✔ Setup complete`), with the 6 shared skills installed.
- **P1 (review-i5-02) — resolved.** The dispatched fingerprint `9ce80aed…` is reproducible on receipt and after the review; `run.json` records the same snapshot/head.
- **Non-regular *write* refusal — works.** FIFO `openspec/config.yaml` → rc 1 `non-regular managed path`, no hang; the guard at `plan.rs:145-163` is reached before `fs::write`. The gap is only the unguarded read (C1).
- **N5 — code fixed by probe, untested.** `config_cmd.rs:354,398,408` now emit `Invalid input: expected boolean, received <type>`; probes for `featureFlags.foo`, `telemetry.enabled` and `completionTipSeen` are oracle-shaped. `test/config_profile.rs` still has no telemetry case (only `featureFlags.alpha` at `:312`).
- **N3 — unchanged, documented non-blocking.** Half-marker `completion install bash` → rc 0, script installed, `.bashrc` unchanged, generic `Invalid marker state …` + generic manual line (verification-i5-02 D-4). `test/completions.rs` still asserts only the generic text.
- **N7 — unchanged, documented non-blocking.** `src/compat/integrations/mod.rs:407` UTF-16 sort; no non-BMP regression test (D-5).
- **R3 (view brace caps) — unchanged pre-existing.** No new evidence this round; `src/compat/view.rs` mtime 10:00:18, still silently truncates; unchanged from review-i5-02.

## Test-integrity review

- The full suite is green (**466 passed**) while C1 and C2 are open, so the new tests do not cover the failing behaviors.
- `test/integrations.rs:1435-1452` covers only a symlinked `.claude` directory. It asserts `outcome.failed >= 1` and `Setup Incomplete` but not the failure line, the `Created` exclusion, the location line, or the stderr shape; there is no `.claude/skills` case.
- `test/integrations.rs:1417-1431` covers only a FIFO `openspec/config.yaml`; no shared skill file, per-tool link leaf, or `update` FIFO case (C1).
- N5 telemetry has no test (`test/config_profile.rs` has no `telemetry` match); N7 has no test.
- No pre-existing assertion was weakened; `git diff --check` is clean (it does not inspect the untracked I5 sources/tests, and `cargo fmt` covers the Rust sources).

## Checks actually run

Environment: Linux; `rustc 1.100.1`, `cargo 1.100.1`, Node `v26.14.0`; pinned oracle `f1cd852f…` clean.

| Check | Result |
|---|---|
| `cargo test --locked --offline` | **Pass** — **466 passed, 0 failed** across 12 targets: 197+12+28+11+7+111+32+23+7+11+10+17 |
| `cargo test --locked --offline --test integrations` | **Pass** — 111 passed (includes the new failed-tool and non-regular-leaf tests) |
| `cargo fmt --all --check` | **Pass** (rc 0) |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | **Pass** (finished, zero diagnostics) |
| `git diff --check` | **Pass** (rc 0; untracked I5 files are not inspected) |
| Snapshot recheck (`run_state.py snapshot`) | `9ce80aed…` before and after; HEAD `ea118a7a…` |

Probes (isolated `/tmp/opencode/review-i5-03`, `CI=1`, isolated `HOME`/XDG, `LC_ALL=C`, engine `8ead1d…`, `timeout 10`):

| Probe | Engine | Oracle |
|---|---|---|
| `.claude -> outside`, `init --tools claude` | rc 1, `Setup Incomplete`, outside empty, link kept | rc 1, pinned `Failed: Claude Code (…)` |
| `.claude/skills -> outside`, `init --tools claude` | rc 1, `Setup Incomplete`, outside empty | rc 1 |
| `.claude -> outside`, `init --tools claude,agents` | rc 1; claude failed, `Other / Universal` complete; 6 shared skills | rc 1; only `Created: Other / Universal` |
| `init` then `update` with FIFO `.agents/skills/openspec-propose/SKILL.md` | **rc 124 hang** | (not run) |
| FIFO `.claude/skills/openspec-propose/SKILL.md`, `init --tools claude` | **rc 124 hang** | (not run) |
| FIFO `openspec/config.yaml`, `init --tools agents` | rc 1 `non-regular managed path` | (oracle hangs; engine hardening) |
| `config set telemetry.enabled false --string` | rc 1, `Invalid input: expected boolean, received string` | pinned shape |
| `config set featureFlags.foo bar --string` | rc 1, same zod shape | exact |
| half-marker `completion install bash` | rc 0, script installed, generic manual line, `.bashrc` unchanged | pinned block |
| configured claude, symlinked `.claude`, `init --tools agents` | rc 1; stdout `Failed: claude…`; stderr only agents complete | (oracle refreshes configured tools) |

Not run: Windows/macOS runtime, real-TTY color/rendering, `cargo audit` (not installed), network oracle `install`, a dedicated TOCTOU race harness, and the full 322-case differential (verification-i5-02 ran it on an earlier snapshot; source/test changed at 10:26 after that).

## Residual gaps (non-blocking unless noted)

- **C1** is the material residual; it is blocking for the non-regular-refusal confirmation.
- **C2** is blocking for output parity; exact failure bytes are still not fixture-pinned.
- **N3/N5/N7 test coverage:** no pinned manual block, no telemetry type-error test, no non-BMP sort test.
- **R3:** view brace expansion still silently truncates; no 17-level/1024-pattern CLI case.
- **TOCTOU:** all guards remain check-then-use (`plan.rs:114-163`); a concurrent swap between `symlink_metadata` and the effect is not covered.
- **Partial mutation before refusal:** `create_structure` still runs before `create_config`; a symlinked `config.yaml` leaves `changes/`/`specs/` created (inside the project).
- **Guard bypasses outside the `Ops` seam:** `legacy.rs`/`adapters.rs` empty-dir `std::fs::remove_dir` paths are not routed through `guard_parents` (empty-dir only, low impact).
- **Differential breadth:** real `init`/`update` mutations and per-tool failures are still not compared; the harness would not see C1 or C2.
- **Environment:** Linux only; no `cargo audit`; no Windows/macOS.

## Snapshot/process note

The dispatched fingerprint `9ce80aed…` was stable on receipt, after the full suite, and after the report was prepared; HEAD `ea118a7a…` unchanged. `init.rs`/`cli.rs`/`test/integrations.rs` have mtime 10:26:07–10:26:16 (the B1r propagation change), `config_cmd.rs` 10:26:25 (N5 telemetry text); `skills.rs` 09:51:43 and `plan.rs` 10:15:32. No source/test/contract edit was made by this review. The mandatory prompt log append is the only write outside this report.

## PDSA summary

- **Plan:** read `review-i5-02.md` and `verification-i5-02.md`, the five-pillar contract and the current `skills.rs`/`init.rs`/`cli.rs`/`plan.rs`/`config_cmd.rs`; reproduce the `.claude`, `.claude/skills`, mixed-tool, FIFO and config probes against the pinned oracle; run the full cargo suite, fmt, clippy and the snapshot recheck.
- **Do:** built `target/debug/pentapro` (`8ead1d…`), ran the full suite (466 pass, 111 integration), and executed the probes in isolated trees. Confirmed the B1r exit path and the unrelated-tool success; found the unguarded `Ops::read` hang and the incoherent failure rendering.
- **Study:** the requested exit/`Setup Incomplete` behavior is fixed, but the non-regular guard stops at write/remove/link, and the new failure output mislabels a failed tool as created, duplicates the raw id per skill, and omits stderr for non-selected configured failures. N5 telemetry is fixed but untested; N3/N7/R3 are unchanged and previously documented.
- **Act:** report **changes required** with C1 (non-regular read hang) and C2 (failure output parity) as the bounded blockers, confirm the B1r/P1 closures, and hand the two corrections plus their regression tests to the implementer. No source/test/contract edits were made here.

## Lesson candidate (English, for the orchestrator)

- **Context:** final read-only review of a frozen multi-slice change after a verifier’s blocking symlink finding and a follow-up link-failure propagation fix.
- **Observation:** the exit propagation was fixed, but the negative-path test covered only one of the new failure shapes, and the guard added for “non-regular managed paths” covered writes but not the unguarded `Ops::read` used before every write. A FIFO at a shared skill file still hangs `init`/`update` (rc 124), while the config FIFO is refused. The new failure output also reports a failed tool as `Created` and repeats the tool id per skill.
- **Cause/confidence:** high — reproduced against the pinned oracle and by source trace (`plan.rs:213-215` unguarded read; `skills.rs:268`/`:156`; `init.rs:266-335`, `:445-466`).
- **Correction/result:** none applied (review role); reported C1/C2 with the exact anchors and regression shapes.
- **Prevention:** when a guard claims “non-regular refusal”, assert the full read/write/link/remove path at the CLI boundary, not just the write seam; dedupe failure reporting by tool and test the exact failure fixture; treat stdout and stderr as one contract.
- **Limits:** Linux only; the oracle also hangs on these FIFO fixtures, so C1 is engine-side hardening beyond oracle parity; no TOCTOU harness.

## Return

- Invocation ID: `review-i5-03`
- Verdict: **changes required**
- Blocking: **C1** — non-regular managed files (FIFO at `.agents/skills/<skill>/SKILL.md` or `.claude/skills/<skill>/SKILL.md`) hang `init`/`update` (rc 124) because `Ops::read` is unguarded; **C2** — failure output/stderr is incoherent and not oracle-shaped (`Created` includes the failed tool, `Failed:` repeats the id per skill, location line claims failed links, stderr omits non-selected configured failures).
- Confirmed: B1r core closure (rc 1, `Setup Incomplete`, no outside write, unrelated tool succeeds); P1 snapshot binding resolved; non-regular write refusal for `config.yaml`.
- Snapshot: `9ce80aedf58705f7a9cc44cdfd26c198ff802bdf359207d94175b22160e4dced`; HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; engine `8ead1d230de8a647cea49c8fa3736930ab684aff2cd1e5946116462559bc15ee`.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append).
