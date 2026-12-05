# Independent review — I5 `engine-extended-parity` (`review-i5-02`)

- Invocation: `review-i5-02`; run `engine-extended-parity`.
- Packet input snapshot: `bab785d75dc90a689220a418333b017297eedf471d9baf11f2a75d0a343524d5`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Earlier full-gate snapshot: **`f322131bcfef8a18110cb32dc69886dc0b694f754fd65601054cb0c12da42774`** (recomputed at 10:01, 10:06, 10:09, 10:13 and 10:14); binary `fbd43a9a36757b9fb2f53ecf340eddfc75c3ce2fbbb9283e0365b0d392ae68e5`.
- Latest full-gate snapshot: **`b228071c1afaedbbd36cf8b2e154be327b5c6c5c1abc2bf71990fd5b4cf41f34`** (10:16:57). `init.rs`/`plan.rs`/`test/integrations.rs` changed at 10:15:32–10:16:23 (non-regular managed-path refusal); binary `0189beaf18d8e01337ba0280bacc397726afea9ab833a4981e1dd6786743fe8b`. I re-ran the **full** suite (463 pass), fmt, clippy, the 322-case differential, the collection validators and the FIFO/`.claude` probes on this snapshot. A later contract-only edit (10:20:22) produced the current fingerprint **`f0b0c305…`** (recomputed at 10:24:05–10:25:06); the snapshot excludes `docs/agents/runs` and `AGENTS.log`, so this report does not change it.
- Observed ledger: `run.json` moved from `record_version` 15/16 to **17** at 10:05:27 and records `f322131b…` (not yet `b228071c…`/`f0b0c305…`); `G-VERIFY` and `G-REVIEW` are still `pending`. The dispatched `bab785d7…` fingerprint is no longer reproducible in the worktree. Observed HEAD throughout: `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Mode: read-only for source, tests and contract. This report is the only project write; the mandatory `AGENTS.log` prompt append happened before review. No commit, stage, archive or network action.
- Scope: fresh review after the B1 symlink-containment fix and the N3/N4/N5/N7 changes, with targeted tests/probes. This is a review of **`f322131b…`** with a post-review re-check of **`b228071c…`**, not of the dispatched `bab785d7…` (see P1). The blocking finding is present on both snapshots.

## Verdict

**Changes required** for the latest full-gate snapshot `b228071c…` (and for `f322131b…`); the blocking finding is identical on both, while `b228071c…` additionally fixes the non-regular hang below.

The original B1 **write escape** is closed on the paths I could reach: `init`/`update` no longer write through `.agents`, `.agents/skills`, `openspec`, `openspec/specs` or `openspec/config.yaml` symlinks, and `update` refuses a symlinked shared skill file. Guard wiring is present and used: `init.rs:180` (`RealOps::at(project)`) for legacy/skills/adapters/copilot, `init.rs:781-796`/`:825`+`:833`+`:918-919`+`:1081` (`guard_managed`) for structure/config/copilot opt-in, `update.rs:125` (`RealOps::at(project)`), and `plan.rs:114-205` for write/remove/link/move/rename. However, the fix is incomplete on the *refusal/exit* contract: `init` discards per-tool link failures from `RealOps::link_skill`, reports `OpenSpec Setup Complete` and `✔ Setup complete`, and exits 0 for a symlinked `.claude` or `.claude/skills` (the oracle exits 1 with `OpenSpec Setup Incomplete`). Contract `oracle-matrix.md:156` (I5-INIT-18) explicitly requires “failed tools fail the command”. That is a blocking defect. The dispatched snapshot also does not match the reviewed one, which is a separate gate-binding problem.

## Findings

### B1r — Blocking: `init` swallows the managed-link guard failure and reports success

- **Severity:** P1 (blocking).
- **Contract:** `oracle-matrix.md:156` (I5-INIT-18: “Output reports created/refreshed/failed tools…; **failed tools fail the command**”); `proof.md:10` (“managed-path refusal”), `proof.md:86` (negative security cases), `project.md:115` (all writes through managed-path guards; symlink/non-regular refusal), `project.md:127` (init/update “refuse paths outside the project; symlinked managed paths are refused”), `production.md:83`.
- **Cause:** `src/compat/integrations/skills.rs:298-318` correctly records a `ToolFailure` when `ops.link_skill` fails, but `src/compat/integrations/init.rs:215-216` keeps only `install.kept` and drops `install.failures`; the output vector is hard-coded empty (`init.rs:276`, `init.rs:330-332`), and `InitOutcome.failed` is therefore always 0 (`init.rs:441-455`). The CLI returns 0 on any `Ok(outcome)` (`src/compat/integrations/cli.rs:144-153`), and `stderr_lines` unconditionally prints `✔ Setup complete for <tool>` (`init.rs:442-450`). The same code was at `init.rs:204-205/265/319-321/430-444/431-439` in the full-gate `f322131b…` snapshot.
- **Reproduction A (current binary):** project with `.claude/skills -> /tmp/…/outside-skills`; `compat openspec init --tools claude --scope project` → **rc 0**, `OpenSpec Setup Complete`, `6 skills in .agents/skills/ (also in .claude/skills/)`, `✔ Setup complete for Claude Code`; `outside-skills` stays empty and `.claude/skills` is still the symlink. Oracle on the same fixture → **rc 1**, `OpenSpec Setup Incomplete`, `Failed: Claude Code (Path is outside the allowed directory: …/.claude/skills)`.
- **Reproduction B (current binary):** whole tool dir symlinked (`.claude -> /tmp/…/outside`); same false success (`rc 0`, `also in .claude/skills/`), no outside write.
- **Why it matters:** the guard does stop the write (the security escape is fixed), but a common “shared dot-directory” symlink now produces a silent, false success and a misleading installed-location line instead of the pinned failure. `update` does the right thing on the same tree (`rc 1`, `✗ Failed: claude (… symlinked managed path …)`), so `init` and `update` now disagree.
- **Smallest correction:** propagate `install.failures` into the init failure list (one entry per failed tool), emit the pinned `OpenSpec Setup Incomplete`/`Failed: <tool>` output and return exit 1; use `outcome.failed` in `cli_init`. Add negative tests for a symlinked per-tool directory (`.claude`, and a `.claude/skills` parent) that assert exit 1, the tool failure line, and no outside write.
- **Regression check:** the new `.claude`/`.claude/skills` reproductions must fail before and pass after; the existing `.agents`/`openspec` tests and the full suite must stay green.

### P1 — Gate binding: dispatched and reviewed snapshots differ

- **Severity:** P1 (process/gate).
- **Observed:** the dispatch packet and the `verify-i5-02`/`review-i5-02` events name input snapshot `bab785d7…` at 09:58, but source edits continued until 10:01:06 (`init.rs` 09:59:20, `test/integrations.rs` 09:59:28, `view.rs` 10:00:18, `config_cmd.rs` 10:00:30, `workset/cli.rs` 10:00:55, `completion/install.rs` 10:01:06). The worktree fingerprint moved `bab785d7…` → `bf7182a1…` → `5394721a…` → `f322131b…` during dispatch/verification. `run.json` was reconciled to `f322131b…` at 10:05:27 (record_version 17).
- **Impact:** the reviewed artifact is not the dispatched artifact. `proof.md:26` says a gate cannot pass on a snapshot other than the current fingerprint. The code conclusions below apply to `f322131b…` and `b228071c…`; if `bab785d7…` was the intended target, this review does not certify it (and it is no longer reproducible).
- **Action:** freeze `b228071c…` (the latest full-gate snapshot) or a later final snapshot, rebuild, and re-dispatch both verification and review on that fingerprint. Do not record `G-REVIEW` against `bab785d7…` or `f322131b…`.

### N3 — Partially fixed: half-marker keeps the script but prints generic, not pinned, instructions

- **Severity:** P2 (non-blocking behavior, output parity).
- **Contract:** `oracle-matrix.md:86` (I5-COMP-18: “half markers fail configuration, keep the script install successful and print manual instructions”); `proof.md:7` requires S-row stdout to match after only declared normalization.
- **Current:** `src/compat/completion/install.rs:274-279` returns the marker error; `:416-431` turns it into a warning; `:517-532` prints `⚠ Invalid marker state …` on **stdout** followed by the generic `To enable completions manually, add the OpenSpec block to your shell profile.` The oracle prints `Unable to configure .bashrc for completions: Invalid marker state in <path>. Found start: true, Found end: false`, then the actual `# Source OpenSpec completions` block and `exec bash` note. Script install, rc 0 and “half-marker does not duplicate” are correct.
- **Test:** `test/completions.rs:360-380` asserts the engine’s `Invalid marker state` / `manually` wording, not the pinned message/block. This is the “codify engine dialogue” pattern flagged in `review-i5-01`.
- **Correction:** emit the pinned `Unable to configure <file> …` line and the shell-specific block (or record I5-COMP-18 as an explicit content divergence); assert the block in the test.

### N5 — Partially fixed: only `featureFlags` type errors match the oracle

- **Severity:** P3 (message detail).
- **Current:** `src/compat/config_cmd.rs:353-356` now emits `featureFlags.<name>: Invalid input: expected boolean, received <type>` (exact oracle match; test `test/config_profile.rs:300-315`). `src/compat/config_cmd.rs:397` (`telemetry.enabled: Expected boolean`) and `:404` (`<key>: Expected boolean`) still use the old text. Probe: `config set telemetry.enabled false --string` → engine `… telemetry.enabled: Expected boolean` vs oracle `… telemetry.enabled: Invalid input: expected boolean, received string`.
- **Correction:** use the zod-shaped message consistently (or declare the parser-detail normalization); add the telemetry case.

### N7 — Fixed: known-project sort is UTF-16 code-unit order

- **Severity:** none (verified); coverage gap.
- **Current:** `src/compat/integrations/mod.rs:407` sorts by `encode_utf16().collect::<Vec<u16>>()`. Probe with two real project entries named `…/\uE000` and `…/😀` pre-seeded in code-point order, then a third project appended: result order was `newproj2`, `😀` (U+1F600), `\uE000` — the UTF-16 unit order (`D83D < E000`), not UTF-8/code-point order. Good.
- **Gap:** no test covers the non-BMP case; the unit/CLI suite would not catch a regression.

### N4 — Fixed: the router skill survives an update over an oracle tree

- **Severity:** none for deletion; residual output divergence.
- **Current:** `src/compat/integrations/skills.rs:284-296` and `:321-338` skip the router directory when pruning; `test/integrations.rs:1369-1381` covers it. Probe: oracle-initialized `.agents/skills` (7 dirs incl. `openspec`), then engine `update` → router still present, no `Removed: … (deselected workflows)`. Good.
- **Residual:** on the same oracle-initialized tree the oracle prints `✓ All 1 tool(s) up to date (v2.2.0)` / `Use --force…`, while the engine prints `Updating 1 tool(s): agents (config sync)` / `✓ Updated: …`. This is a human-output divergence near I5-UPD/HUMAN and is not called out in I5-D-03; real `update` output is not differential-covered.

### R2 — Fixed (this round): `view` refuses an out-of-project `spec.md`

- **Current:** `src/compat/view.rs:645-651` canonicalizes the discovered `spec.md` and returns `Path is outside the allowed directory: …` when it escapes the canonical project root; `test/view.rs:491-516` covers it (rc 1, stderr message). The existing in-project link case still follows. Good; the R2 security/containment gap from `review-i5-01` is closed.

### R3 — Unchanged/partial: view brace caps are silent, not the pinned errors

- **Severity:** P2 (pre-existing; not this round's focus).
- **Current:** `src/compat/view.rs:1357-1400` caps brace expansion at 16/1024 but truncates silently; `resolve_artifact_outputs` (`:1272`) returns `Vec<PathBuf>`, so the CLI cannot emit `Artifact output pattern nests braces more than 16 levels deep: …` / `… expands to more than 1024 patterns: …` and still renders a dashboard. The bounded `integrations::glob` matcher is still not used by `view` for this path. No change in this round.

### Residual behavior/security gaps (non-blocking)

- **Non-regular managed paths — fixed after the full-gate snapshot.** On `f322131b…`, `plan.rs:145-157` (`guard_file`) and `init.rs:770-796` (`guard_managed`) only tested `is_symlink()`; a managed FIFO made `fs::write` block (timeout rc 124). The post-review `b228071c…` source adds a regular-file/dir check in `plan.rs:154-162` and `init.rs` (`non-regular managed path: …`) plus `test/integrations.rs:1415-1431` (`mkfifo` leaf). Re-probed on `b228071c…`: FIFO `openspec/config.yaml` → rc 1 `non-regular managed path`, no hang; the integration target passes 109. (The pinned oracle still hangs on the same FIFO, so this is an engine hardening beyond oracle parity; document the deliberate divergence or keep the guard.)
- **TOCTOU / race.** All guards are check-then-use (`plan.rs:167-173`, `init.rs:825-827`): a path component or final file swapped to a symlink between `symlink_metadata` and `create_dir_all`/`fs::write`/`fs::rename`/`symlink` can still redirect the write. `create_skill_link` (`plan.rs:283-296`) also removes then recreates. No static fixture can exercise this; the contract does not claim race-freedom, but the guard is best-effort, not boundary-enforcing under a concurrent attacker.
- **Lexical `strip_prefix`.** `guard_parents`/`guard_managed` would not reject a path containing `..` that stays lexically under the root. No current caller passes user-controlled `..` (tool ids are catalog-validated; the project is canonicalized at `init.rs:79`/`update.rs:93`), so it is currently unreachable, but it is a latent hazard if a future caller does.
- **Partial mutation before refusal.** `create_structure` (`init.rs:818-839`) runs before `create_config` (`:911-940`); a symlinked `openspec/config.yaml` fails after `changes/`/`specs/` have been created. Everything is inside the project, but `project.md:110` says init “preflights all managed paths, then executes”. The oracle also creates structure first, so parity is close; the contract wording overstates preflight.
- **Config writes are not atomic renames.** `init.rs:931` uses `fs::write` for `config.yaml`; `project.md:115` says “atomic rename for files”. Crash-safety is not tested.
- **`config reset` non-TTY EOF diverges.** Engine `config reset --all </dev/null` → rc 1, custom `requires confirmation` on stderr (`config_cmd.rs:733-749`, `:782`); oracle → rc 130, prompt + `Reset cancelled.` (TTY decline is now correct: rc 0 + `Reset cancelled.`, verified over `script`).
- **`completion uninstall` non-TTY EOF still uses the custom message.** `install.rs:563-568`, `:603` → rc 1, `Uninstall requires confirmation…`; oracle rc 1 with the pinned prompt error `User force closed the prompt…` on stderr (`oracle-matrix.md:89`). TTY decline is now correct (rc 0 + `Uninstall cancelled.`).
- **`workset open --bogus foo` message.** Engine `error: unknown option or argument for 'workset open'` rc 1 (`src/compat/workset/cli.rs:1146`); oracle `error: unknown option '--bogus'` rc 1. Missing-name is now exact (`:777`).
- **`OPENSPEC_NO_AUTO_CONFIG=1`** now prints a warning + generic manual line (`install.rs:416-431`, `:517-532`), not the oracle block; `test/completions.rs:260-291` asserts only `manually`.
- **Symlinked managed *file* refusal vs oracle replacement.** Engine refuses a symlinked shared `SKILL.md` (rc 1, link kept, external `ORIGINAL`); oracle replaces the link with a regular 16 637-byte file (rc 0, external unchanged). Refusal is consistent with `project.md:127` and is safe, but it is an unrecorded oracle divergence (not in I5-D-01..15).
- **Guard bypasses outside the `Ops` seam.** `legacy.rs:378-379` uses `std::fs::remove_dir` (empty-dir only) on a former root; `adapters.rs:134` `std::fs::remove_dir` prunes empty parents. Both only remove empty directories and are normally reached after guarded removals, but they are not routed through `guard_parents`; a symlinked former-root/tool dir with an empty child could remove empty directories outside the project. Low impact; note for a future cleanup.

## Test-integrity review

- **No weakened pre-existing assertions observed.** The full suite (`462 passed, 0 failed`) and the new negative tests are additive. `git diff --check` is clean (it does not inspect the new untracked test files; `cargo fmt` covers the Rust sources).
- **The new symlink tests are narrower than the boundary they claim.** `test/integrations.rs:1300-1413` covers `.agents` (shared write), a shared `SKILL.md` (write failure), `openspec/specs` and `openspec/config.yaml`. It does **not** cover a symlinked per-tool directory (`.claude`, `.devin`) or `.claude/skills`; those are the paths where `init` swallows the guard error (B1r). The suite is green while the false-success path is open — the same “test only the seam that was edited” failure as `review-i5-01`.
- **New tests codify engine text rather than pinned output.** `test/completions.rs:360-380` asserts `Invalid marker state`/`manually`; `test/integrations.rs:1312-1316`/`:1333-1337`/`:1361` accept either `symlink` or `managed`; `test/completions.rs:271-273` asserts `manually`. These pass regardless of whether the pinned oracle text/block is emitted.
- **N7 has no test.** The UTF-16 sort is correct by probe but unprotected.
- **I5-INIT-18 has no failure-path test at all.** There is no test that a failed tool makes `init` exit 1, and `InitOutcome.failed` is dead code.
- **Differential breadth is still dry-run/read families.** `test/differential.py` has nine I5 comparisons; real `init`/`update` mutations, completion installs, reset/uninstall declines and per-tool failures are not compared. The 322-pass differential on `f322131b…` is consistent but does not see B1r.

## Checks actually run

| Check | Snapshot/binary | Result |
|---|---|---|
| `cargo test --locked --offline --test integrations --test view --test completions --test config_profile` | `f322131b…` / `fbd43a9a…` | **Pass** — 108 + 11 + 11 + 7 |
| `cargo test --locked --offline` | `f322131b…` / `fbd43a9a…` | **Pass** — **462 passed, 0 failed** across 12 targets (196+12+28+11+7+108+32+23+7+11+10+17) |
| `cargo test --locked --offline` | `b228071c…` / `0189beaf…` | **Pass** — **463 passed, 0 failed** (196+12+28+11+7+109+32+23+7+11+10+17) |
| `cargo fmt --all --check` | `f322131b…`, `b228071c…` | **Pass** (rc 0 both) |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | `f322131b…`, `b228071c…` | **Pass** (cached, zero diagnostics both) |
| `python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js <node>` | `f322131b…` / `fbd43a9a…` | **Pass** — rc 0, **322 PASS / 0 FAIL**; oracle `f1cd852f…`, Node `v26.14.0` |
| `python3 test/differential.py …` (re-run) | `b228071c…` / `0189beaf…` | **Pass** — rc 0, **322 PASS / 0 FAIL** |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | `b228071c…` | **Pass** — 489 Markdown files, 1591 links/anchors, 26 version checks, 0 issues |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | `b228071c…` | **Pass** — 20 cases |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | `b228071c…` | **Pass** — 56 in-scope files |
| `git diff --check` | `f322131b…`, `b228071c…` | **Pass** (untracked I5 files are not inspected; fmt covers Rust) |
| `cargo test --locked --offline --test integrations` | `b228071c…` / `0189beaf…` | **Pass** — 109 passed (adds `init_refuses_a_non_regular_managed_leaf_without_hanging`) |

Probes (isolated `/tmp/opencode/review-i5-02/…`, `CI=1`, isolated `HOME`/XDG, `LC_ALL=C`), engine `fbd43a9a…` (full-gate `f322131b…`) vs pinned oracle, plus `0189beaf…` re-probes on `b228071c…`:

| Probe (init unless noted) | Engine | Oracle |
|---|---|---|
| `.agents -> outside`, `--tools agents` | rc 1 `symlinked managed path`, outside empty | rc 1, outside empty |
| `.agents/skills -> outside`, `--tools agents` | rc 1, outside empty | — |
| shared `SKILL.md -> outside` | rc 1, external `ORIGINAL`, link kept | rc 0, link replaced with 16 637-byte file, external `ORIGINAL` |
| `openspec/specs -> outside` | rc 1 `Path is outside the allowed directory … (symlinked managed path)`, outside empty | — |
| `openspec/config.yaml -> missing outside` | rc 1, outside not created; `changes/`+`specs/` created first | (verification: rc 1, nothing outside) |
| `openspec -> outside`, `--tools agents` | rc 1, outside empty | — |
| `.claude -> outside`, `--tools claude` | **rc 0**, `Setup Complete`, `also in .claude/skills/`, outside empty | **rc 1**, `Setup Incomplete`, `Failed: Claude Code` |
| `.claude/skills -> outside`, `--tools claude` | **rc 0**, false success, outside empty | **rc 1**, `Setup Incomplete` |
| `.claude -> outside` then `update` | rc 1, `✗ Failed: claude (symlinked managed path …)` | — |
| FIFO shared `SKILL.md` (full-gate `f322131b…`) | **hang** (timeout rc 124) | **hang** (timeout rc 124) |
| FIFO `openspec/config.yaml` (post-review `b228071c…`) | rc 1 `non-regular managed path`, no hang | — |
| half-marker `completion install bash` | rc 0, script installed, generic warning/manual line | rc 0, script installed, pinned block |
| `OPENSPEC_NO_AUTO_CONFIG=1 completion install bash` | rc 0, warning + generic manual line | rc 0, pinned block |
| PTY `config reset --all` blank answer | rc 0, `Reset cancelled.`, unchanged | (pinned) rc 0, `Reset cancelled.` |
| non-TTY `config reset --all` EOF | rc 1, custom message | rc 130, prompt + `Reset cancelled.` |
| PTY `completion uninstall bash` blank answer | rc 0, `Uninstall cancelled.`, script kept | (pinned) rc 0, `Uninstall cancelled.` |
| non-TTY `completion uninstall bash` EOF | rc 1, custom message | rc 1, pinned prompt error |
| `config set featureFlags.foo bar --string` | exact oracle text | exact oracle text |
| `config set telemetry.enabled false --string` | `Expected boolean` | `Invalid input: expected boolean, received string` |
| known-projects non-BMP sort | UTF-16 order (`😀` before `\uE000`) | (contract: code-unit) |
| oracle-init tree then engine `update` | router preserved; `Updating… / ✓ Updated` | router preserved; `All 1 tool(s) up to date` |
| `view` out-of-project `spec.md` | rc 1, `outside the allowed directory` | (pinned) rc 1 |

Not run: Windows/macOS runtime, real-TTY color/rendering, `cargo audit` (not installed), oracle `install` (network), a true concurrent-symlink race harness. `git diff --check` does not see untracked files.

## Residual coverage gaps

- **I5-INIT-18:** no test that a failed tool fails `init`; the `failed` vector is always empty.
- **Per-tool symlinks:** no `.claude`/`.devin`/`.claude/skills` negative tests (the B1r path).
- **N7:** no non-BMP known-projects test.
- **N3/COMP-18/19:** no assertion of the pinned manual block.
- **N5:** no telemetry type-error case.
- **Non-regular paths:** a FIFO leaf test was added on `b228071c…` (`test/integrations.rs:1415-1431`) and the guard now refuses; no device/socket case, and the oracle still hangs, so the divergence is engine-side hardening.
- **R3:** no 17-level/1024-pattern CLI case; `view` still uses its own silently truncating matcher.
- **Real mutations:** differential still does not compare real `init`/`update` trees, completion installs or declines.

## Snapshot/process note

The worktree changed after dispatch: `bab785d7…` → `bf7182a1…` → `5394721a…` → `f322131b…`, with source edits through 10:01:06. `run.json` was reconciled to `f322131b…` (record_version 17) at 10:05:27. While this report was being written, the implementer moved the worktree again to `a9c823d1…` and then **`b228071c…`** (10:15:32–10:16:23), adding the non-regular managed-path refusal (`plan.rs:154-162`, `init.rs` guard, `test/integrations.rs:1415-1431`). I re-ran the full suite (463 pass), fmt, clippy, the 322/0 differential, the collection validators and the FIFO/`.claude` probes on `b228071c…`; B1r is present on both snapshots. After that, only contract metadata changed (proof.md/process.md at 10:20:22: G-SPEC passed, G-IMPL updated to 463 tests), producing the latest observed fingerprint **`f0b0c305…`**; no source/test change. The review cannot certify the dispatched `bab785d7…` fingerprint, and `G-REVIEW` should not be recorded against it. Freeze `f0b0c305…` (or later), confirm the worktree is stable, and re-run/record the gates on that fingerprint.

## PDSA summary

- **Plan:** read `verification-i5-01.md`, the five-pillar contract and the current `init`/`update`/`skills`/`plan`/`completion`/`config`/`view` code; reproduce the B1 boundary and N3/N4/N5/N7 on the current binary; run the repository gates and targeted probes against the pinned oracle.
- **Do:** recomputed the snapshot repeatedly; ran 462 cargo tests on `f322131b…` and 463 on `b228071c…`, plus fmt, clippy, the 322-case differential (both snapshots) and the three collection validators; built isolated symlink/FIFO/half-marker/type-error/UTF-16/router view fixtures and compared oracle vs engine; inspected the new tests.
- **Study:** the write escape is closed and most N-items are fixed, but `init` still discards `install.failures`, so a symlinked per-tool directory yields `Setup Complete`/exit 0 while the oracle fails; the half-marker/no-auto instructions and telemetry type text are not pinned; the worktree moved under the dispatched snapshot (and again to `b228071c…` during reporting, which does fix the non-regular hang).
- **Act:** report **changes required** for `f322131b…`/`b228071c…` with B1r blocking, P1 snapshot binding and the listed residuals; hand the bounded correction (propagate failures, fix `cli_init` exit, add per-tool negative tests, pin the completion block, finish N5) to the implementer, then freeze `b228071c…` (or later), re-run the full gates and re-dispatch. No source/test/contract edits were made here.

## Lesson candidate (English, for the orchestrator)

- **Context:** re-review of a large I5 integration change after a verifier's blocking symlink finding, with the implementer still editing the same worktree.
- **Observation:** the dispatched snapshot `bab785d7…` moved to `f322131b…` and then `b228071c…` during dispatch/verification/reporting; the B1 write escape was fixed, but the guard's error is discarded by `init`, so a symlinked tool directory still yields a false `Setup Complete`/exit 0 while the oracle exits 1. The new negative tests covered the shared `.agents` path, not the per-tool link path where the failure is swallowed.
- **Cause/confidence:** high — reproducible oracle/engine fixtures (`.claude`, `.claude/skills`) on `f322131b…` and on rebuilt `b228071c…`, source anchors `init.rs:215-216`, `:276`, `cli.rs:144-153`, and stable fingerprints.
- **Correction/result:** none applied (review role); reported as B1r with the smallest correction and the missing test shape. The non-regular FIFO guard was added by the implementer on `b228071c…` while this review was being written and now refuses (rc 1).
- **Prevention:** freeze the worktree before dispatch; require the error path of every new guard to be asserted at the CLI boundary (not just the write seam), including per-tool directories; treat `InstallResult.failures` as part of the command contract (`I5-INIT-18`) and test it; bind every gate to a recomputed fingerprint.
- **Limits:** Linux only, one pinned oracle commit, no true TOCTOU harness. On the full-gate snapshot the FIFO hung on both engine and oracle; the `b228071c…` guard now hardens the engine beyond oracle parity, so that divergence should be documented.

## Return

- Invocation ID: `review-i5-02`
- Verdict: **changes required**
- Blocking: **B1r** — `init` drops per-tool link guard failures, reports success and exits 0 for a symlinked `.claude`/`.claude/skills` (oracle exits 1 with `Setup Incomplete`; I5-INIT-18).
- Also gate-relevant: **P1** — reviewed snapshots `f322131b…` and `b228071c…` (both full gates) differ from dispatched `bab785d7…`; re-freeze `b228071c…` (or later) and re-dispatch.
- Snapshot: current `f0b0c305c3cb0cd2101d324bdc45fee34f101628d5d6dd6c38fed4b193e3fe6c` (contract-only change over `b228071c…`; excludes run records); latest full-gate source/test `b228071c1afaedbbd36cf8b2e154be327b5c6c5c1abc2bf71990fd5b4cf41f34` (binary `0189beaf18d8e01337ba0280bacc397726afea9ab833a4981e1dd6786743fe8b`); earlier full-gate `f322131bcfef8a18110cb32dc69886dc0b694f754fd65601054cb0c12da42774` (binary `fbd43a9a36757b9fb2f53ecf340eddfc75c3ce2fbbb9283e0365b0d392ae68e5`); HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Written: this report only (`AGENTS.log` prompt append per repository instructions).
