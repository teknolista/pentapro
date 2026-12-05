# Independent review — I5 `engine-extended-parity` (`review-i5-05`)

- Invocation: `review-i5-05`; run `engine-extended-parity`; session `ses_db97b411effegKczNeEFVH11qp`; agent `factory-reviewer`; host `black`.
- Packet input snapshot: `8ad139ab175ba424f434f939494a2296c66ca692ea00b06ae4eb5c72d10e3f90`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Observed snapshot: **`8ad139ab175ba424f434f939494a2296c66ca692ea00b06ae4eb5c72d10e3f90`** — recomputed at receipt and again after all checks with `skills/software-factory/scripts/run_state.py snapshot --project .`; matches the packet and `run.json` record version 20.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (matches packet; unchanged).
- Observed engine: `target/debug/pentapro`, SHA-256 **`cba97ca62094d9ee3ff4542bbd4e8db402b27c31f9989913ce36490fe3c54ead`**. A fresh `CARGO_TARGET_DIR=/tmp/opencode/review-i5-05-target cargo build --locked --offline` produced the same SHA (29.56 s); all probes below used that content.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25` (clean), `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, Node `v26.14.0`.
- Environment: `rustc 1.100.1`, `cargo 1.100.1`, Python `3.12.6`, Linux host `black`.
- Model/host metadata: requested/observed `opencode-go/deepseek-v4.1-flash` (agent `factory-reviewer`, host `black`); token/usage telemetry unavailable.
- Mode: read-only for source, tests, contract and Git index. This report and the mandatory `AGENTS.log` prompt append are the only project writes. No commit, stage, archive, publication or network action.
- Events: `review-i5-05` `dispatch_requested` and `dispatched` are present in `events.jsonl` with the input snapshot and session above; only the orchestrator appends shared events.

## Verdict

**Changes required — one blocking residual (`C1s`).**

All four requested confirmations pass for the named fixtures:

1. `RealOps::at` is used for init detection and update scans; `guard_read_path` covers the production `RealOps` and `Recorder` read seams; `original_entry` refuses non-regular leaves.
2. No hang on a `.openspec-target` FIFO at fresh or extend `init`, on a shared-skill FIFO at `init`/`update`, or on a shared-skill FIFO at `update --dry-run`; the dry run reports and exits 0.
3. Legitimate managed skill symlinks remain idempotent with no false drift.
4. C2 failed-tool output remains coherent; no regression or weakened test was introduced.

One unclosed read seam of the same class remains on the frozen snapshot: **`update` and `update --dry-run` hang on a FIFO at the project `openspec/config.yaml` when `github-copilot` is configured** (`C1s`). This read bypasses `Ops`/`guard_read_path` through a direct `fs::read_to_string` at `src/compat/integrations/update.rs:807`; it is pre-existing rather than introduced by this fix, but it still contradicts the contract's non-regular managed-path refusal. It is blocking unless the developer explicitly accepts it as a residual with that scope.

## Confirmation results (dispatch checklist)

| Requested confirmation | Result | Evidence |
|---|---|---|
| `RealOps::at` for init detection and update scans | **Pass** | `init.rs:151` `RealOps::at(project.clone())` feeds `detect::available_tools`/`configured_tool_ids`; `update.rs:125` roots the update run. Rootless `RealOps::default()` remains only in tests (`detect.rs:181`, `legacy.rs:453`, `test/integrations.rs:551`). |
| `guard_read_path` covers `RealOps` and `Recorder` reads | **Pass for production paths** | `plan.rs:166-188`; `RealOps::read` `plan.rs:237-241`; `Recorder::read` `plan.rs:639-666`. RealOps is rooted in every production constructor; Recorder guards absolute reads inside the project. |
| `original_entry` refuses non-regular leaves | **Pass** | `plan.rs:752-764` tests `metadata.is_file()` before `read_to_string`; FIFO/socket/dir/symlink-to-non-file return `None` or the link text without opening. Exercised indirectly by the dry-run FIFO test and probe. |
| No hang: `.openspec-target` FIFO, `init` (fresh and extend) | **Pass** | Fresh rc 1 `non-regular managed path`; extend rc 1 same, both well under `timeout 10`. |
| No hang: shared-skill FIFO, `init`/`update` | **Pass** | `init` rc 1 named refusal; non-dry `update` reports the plan failure; `update --dry-run` rc 0 with an `add` plan entry. |
| No hang: `.openspec-target` FIFO, `update`/dry-run | **Pass (no hang); silent behavior remains P3** | Non-dry rc 0 `No configured tools found.`; dry-run rc 0 `No changes: skills are up to date.` No write, but no named refusal. |
| Legitimate symlinked skill links, no false drift | **Pass** | `init --tools claude` rc 0, six `../../.agents/skills/<skill>` links; re-init rc 0 `Refreshed`; `update --dry-run` `No changes: skills are up to date.`; `update` rc 0 `All 1 tool(s) up to date`. |
| C2 failed-tool output coherent | **Pass** | `.claude -> outside`: rc 1, `OpenSpec Setup Incomplete`, exactly one `Failed: Claude Code (could not link …: symlinked managed path: …/.claude)`, no `Created: Claude Code`, no `(also in …)` claim, stderr `✘ Setup failed for Claude Code`, outside directory empty. |
| No new defect / weakened test | **Pass for this fix** | 469 tests pass (prior 467 + two additive FIFO tests); no `#[ignore]`/`should_panic`; C2 assertions intact. `C1s` is a pre-existing unclosed path, not a regression. |
| Residuals documented and non-blocking | **Not fully met** | `C1s` is newly documented here and blocking unless explicitly accepted. The other residuals are documented below and non-blocking. |

## Findings

### C1s — Blocking (P2): `update` still opens a non-regular project config leaf

- **Severity:** P2 (local availability; requires project write access and `github-copilot` configured), blocking for the contract's managed-path refusal.
- **Contract:** `project.md:115` (managed-path guards/non-regular refusal), `production.md:83` (non-regular managed paths refused), `proof.md:86` (negative non-regular managed-path cases), `proof.md:43` (init/update mutations safe, managed-path refusal). The existing init test `test/integrations.rs:1417` already treats `openspec/config.yaml` as a managed leaf.
- **Trigger:** initialize with `--tools github-copilot`, replace `openspec/config.yaml` (or `config.yml`) with a FIFO, then run `pentapro compat openspec update .` or `… update . --dry-run`.
- **Evidence:** both commands return **rc 124** under `timeout 10` with empty output. `strace -f` shows the last file operation blocked on `openat(…/openspec/config.yaml, O_RDONLY|O_CLOEXEC` (no return; process detached at timeout). Init with the same FIFO returns rc 1 `non-regular managed path` (preflight `init.rs:83-93`, `init.rs:950-951`), so the inconsistency is update-specific.
- **Cause:** `update.rs:724-731` `sync_copilot` calls `read_copilot_opt_in`, whose direct `fs::read_to_string(project.join(OPENSPEC_DIR_NAME).join(name))` at `update.rs:804-807` bypasses `Ops` and therefore `guard_read_path`. Update has no config preflight analogous to init's. The Recorder guard therefore does not cover this path in `--dry-run` either.
- **Expected:** a named non-regular refusal (rc 1) before opening the leaf, or a dry-run report that does not open it and exits 0, in every case without an unbounded block.
- **Impact:** a crafted or accidental FIFO at a supported project's config file hangs `update` and its dry run indefinitely, defeating the non-regular managed-path refusal this fix otherwise establishes. No outside write or data leak was observed.
- **Correction direction:** pass the current `Ops` into `sync_copilot`/`read_copilot_opt_in` (guard the read and treat refusal as no opt-in), or preflight `openspec/config.yaml|yml` at update entry with the same non-regular check used by init and return a named refusal. Add regression tests for real update and `--dry-run` with `github-copilot` and a config FIFO; both must be non-hanging (rc 1 refusal, or dry-run rc 0 without opening).
- **Provenance:** this is not introduced by the guard change; the direct read predates the fix. The workspace has no committed baseline for `src/compat/integrations/`, so a byte-level before/after diff is unavailable, but the function shape and the init counterpart are unchanged by this fix.

### P3 — Non-blocking: a FIFO at the global config still hangs init/update

- A FIFO at `$XDG_CONFIG_HOME/openspec/config.json` makes fresh `init` and `update`/`--dry-run` return **rc 124** under `timeout 10`; direct global-config reads are at `init.rs:548-549`, `update.rs:595-596`, `:625-626`, `:645-649` (and the config helper at `update.rs:807`). This is outside the project managed-path guard and pre-existing. Local DoS only; no write or leak. Recommend a follow-up hardening pass for non-regular global config reads.

### P3 — Non-blocking: `update` treats a marker FIFO as “no configured tools”

- With `.openspec-target` replaced by a FIFO, non-dry `update` exits 0 with `No configured tools found.` and dry-run exits 0 with `No changes: skills are up to date.`; detection swallows the guarded read (`detect.rs:23-31`, `update.rs:279-296`). No hang or write, but a corrupted managed marker silently drops the configured tool set. This residual was recorded in `review-i5-04` and is unchanged; an explicit non-regular refusal would be clearer.

### P3 — Non-blocking: per-tool leaf FIFO tolerated with a false location claim

- `init --tools claude` with `.claude/skills/openspec-propose/SKILL.md` as a FIFO returns rc 0, `Setup complete`, and still prints `6 skills in .agents/skills/ (also in .claude/skills/)` although no link was created. No hang or outside write. Anchors `skills.rs:156-168` (`link_spot` maps the guarded read error to `User`), `init.rs:313-335` (location line). Recorded in `review-i5-04`; unchanged.

### P3 — Non-blocking: absolute plan paths render with a double slash outside HOME

- A dry-run plan that includes a global-config migration outside `HOME` displays `//tmp/.../xdg/openspec/config.json` instead of `/tmp/...`; `mod.rs:261-266` joins the `RootDir` component `"/"` with the next component. The plan content and action are otherwise correct; `I5-PLAN-03` expects other absolute paths to stay absolute, and the differential has no split-XDG absolute-path case. Pre-existing output parity gap, non-blocking.

### Recorded residuals not re-probed this round

The known failure-stderr wording divergence (`✘ Setup failed for Claude Code` vs the pinned oracle wording) and generic half-marker guidance remain as recorded in earlier review/verification reports; this round changed neither area. The differential still does not exercise FIFO or real init/update mutations, so `C1s` is invisible to it.

## Test-integrity review

- Full suite: **469 passed, 0 failed** across 12 targets (197+12+28+11+7+114+32+23+7+11+10+17). This is the prior 467 plus two additive FIFO tests; no test is skipped or ignored, and the C2 assertions recorded in `review-i5-04` are still present. Because `test/integrations.rs` is untracked, a full baseline assertion diff was not available.
- New tests: `test/integrations.rs:1499` `init_does_not_hang_on_a_marker_fifo` and `:1517` `dry_run_does_not_hang_on_a_skill_fifo`.
  - The marker test ignores the returned result (`let _ = temp.run_init(...)`), so it proves completion but not the expected rc 1/non-regular refusal. A silent-success regression would pass it.
  - The dry-run test asserts `plan.is_some()` but not the plan shape/action or the absence of failures. It does exercise `Recorder::read`/`original_entry` against the FIFO.
  - Neither test covers extend-mode init with a marker FIFO, update with a marker FIFO, or the blocking `C1s` config FIFO with `github-copilot`.
- No test covers the global-config FIFO or the absolute-path rendering. These are coverage gaps, not weakened tests.
- C2 regression test `init_reports_a_failed_tool_when_its_link_parent_is_symlinked` (`test/integrations.rs:1435`) still asserts the failed count, `Setup Incomplete`, a single reasoned `Failed:` line, no `Created`/location claim, and the stderr failure line; the probe reproduced it.

## Checks actually run

| Check | Result |
|---|---|
| `cargo build --locked --offline` (fresh `CARGO_TARGET_DIR=/tmp/opencode/review-i5-05-target`) | Pass; binary SHA-256 `cba97ca6…` (matches the in-tree binary) |
| `cargo test --locked --offline` | **Pass — 469 passed, 0 failed** |
| `cargo fmt --all --check` | Pass |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | Pass (no diagnostics) |
| `git diff --check` | Pass |
| `python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **Pass — rc 0, 322 PASS / 0 FAIL** |
| `python3 scripts/validate_collection.py` | Pass — 494 Markdown files, 1591 links/anchors, 26 version checks, 0 issues |
| `python3 scripts/run_skill_evals.py --check-cases` | Pass — 20 cases validated |
| Snapshot recheck | `8ad139ab…` before and after; HEAD `ea118a7a…` unchanged |

Probes (isolated `/tmp/opencode/review-i5-05*`, `env -i`, isolated `HOME`/XDG, `CI=1`, `LC_ALL=C`, `TERM=dumb`, `timeout 10`, engine `cba97ca6…`):

| Probe | Result |
|---|---|
| FIFO `.agents/skills/.openspec-target`, fresh `init --tools agents` | rc 1, named `non-regular managed path` |
| FIFO `.agents/skills/.openspec-target`, extend `init --tools claude` | rc 1, named refusal |
| FIFO `.agents/skills/openspec-propose/SKILL.md`, `init --tools agents` | rc 1, named refusal |
| FIFO shared `SKILL.md`, `update --dry-run` | rc 0, plan reports the `add`; no hang |
| FIFO shared `SKILL.md`, `update --dry-run --json` | rc 0, valid `{changes,notes,failures}` |
| FIFO `.openspec-target`, `update` / `update --dry-run` | rc 0 / rc 0; silent, no hang (P3) |
| FIFO `.agents/skills/.openspec-target` plus `.claude` outside, C2 probes | coherent rc 1 failure output as tabulated above |
| Symlinked `.claude`, `init --tools claude` | rc 1; `Setup Incomplete`; one reasoned `Failed`; no `Created`/location; stderr failure; outside tree empty |
| Normal/re-init/update with Claude symlinks | rc 0 / rc 0 / rc 0; no drift |
| FIFO `openspec/config.yaml`, `init` | rc 1, `non-regular managed path` |
| FIFO `openspec/config.yaml` + `github-copilot`, `update` and `--dry-run` | **rc 124 / rc 124 (C1s)**; strace shows blocked `openat` on `config.yaml` |
| FIFO global `config.json`, `init` / `update` / `--dry-run` | rc 124 (residual, non-blocking) |

Not run: Windows/macOS runtime, real-TTY color/rendering, `cargo audit` (not installed), a concurrent-symlink TOCTOU harness, oracle FIFO behavior.

## Snapshot/process note

The packet fingerprint `8ad139ab…` was stable at receipt and after the fresh build, full suite, clippy, the differential, the validators and all probes; HEAD `ea118a7a…` did not move. Source mtimes remained `plan.rs` 10:59:32, `init.rs`/`update.rs` 10:57:09, `test/integrations.rs` 10:57:31, `detect.rs` 09:49:33; no edit occurred during this review. The only project writes are this report and the mandatory `AGENTS.log` append, both excluded from the factory fingerprint. I did not modify source, tests, contract, index, run record or events.

## PDSA summary

- **Plan:** read `review-i5-04`, `verification-i5-04`, the run record and the changed integration files; enumerate every production read seam (not only the two named triggers); rebuild from the frozen snapshot; run the full gates; probe the named FIFO fixtures plus adjacent non-regular project/global config leaves; recheck legitimate symlink idempotence and C2 output.
- **Do:** fresh build produced `cba97ca6…`; 469 tests, fmt, clippy, 322/322 differential and the collection validators passed; the named marker/shared-skill fixtures now return rc 1 or a dry-run rc 0 without hanging, symlink drift is absent, and C2 is coherent. The adjacent config probe exposed `C1s`: `update`/`update --dry-run` still block on a project `config.yaml` FIFO when `github-copilot` is configured.
- **Study:** the fix correctly rooted init detection and guarded the `Ops` read seams, including `original_entry`; the remaining direct config read in `sync_copilot` is outside that seam and therefore outside the new guard. The suite is green because no test covers it. The fix introduced no new regression; the new marker test is weaker than the behavior it names.
- **Act:** report **changes required** for `C1s` with the exact trigger, anchors and regression tests, plus non-blocking residuals; hand the correction to the implementer. No source/test/contract edit was made. The correction was not attempted here (read-only role), so no retry limit applies.

## Lesson candidate (English, for the orchestrator)

- **Context:** final read-only review of an engine change that added non-regular read guards to an `Ops` filesystem seam after FIFO hangs.
- **Observation:** the named rootless-detection and dry-run-seam hangs were fixed, but a direct `fs::read_to_string` in `update`'s Copilot opt-in path still hung `update`/`--dry-run` on a project `openspec/config.yaml` FIFO; the suite was green because the path had no test.
- **Cause/confidence:** high — rc 124 and strace-confirmed blocked `openat`; source `update.rs:724-731`, `:804-807`; init is protected only because it has a preflight.
- **Correction/result:** none applied (review role); reported `C1s` with the trigger, contract anchors and suggested guard/regression fixtures.
- **Prevention:** when hardening a filesystem seam, enumerate every read of a managed path, including direct `fs` calls outside the trait, and add a negative non-regular test per command that reads the path, not just per edited seam. Prefer routing all managed reads through the guarded ops or a shared preflight.
- **Limits:** Linux only; the oracle also hangs on FIFO fixtures, so this is engine hardening beyond oracle parity; no TOCTOU harness.

## Return

- Invocation ID: **`review-i5-05`**
- Verdict: **changes required** — `C1s`: `update`/`update --dry-run` hang (rc 124) on a FIFO `openspec/config.yaml` when `github-copilot` is configured (`update.rs:807` direct read). All requested named FIFO/C2/symlink confirmations pass; no new regression or weakened test.
- Snapshot: `8ad139ab175ba424f434f939494a2296c66ca692ea00b06ae4eb5c72d10e3f90`; HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; engine `cba97ca62094d9ee3ff4542bbd4e8db402b27c31f9989913ce36490fe3c54ead`.
- Checks: 469 cargo tests; 322/322 differential; fmt, clippy, `git diff --check`, collection validators pass.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append).
