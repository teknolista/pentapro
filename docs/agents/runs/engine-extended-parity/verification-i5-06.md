# Verification — I5 `engine-extended-parity` (`verify-i5-06`)

- Invocation: `verify-i5-06`; run `engine-extended-parity`; task `verify-i5-06`; role `factory_verifier`; record version 21.
- Packet input snapshot: `fa02c31d154ab52ff92959f646fe9cdad23a8235eefb9f4c68ceef8073d5a84f`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Observed source fingerprint: **`fa02c31d…`** recomputed at receipt and again after every check and before writing this report with `PYTHONDONTWRITEBYTECODE=1 python3 skills/software-factory/scripts/run_state.py snapshot --project .`; identical both times and equal to `run.json` v21.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (unchanged).
- Frozen engine: `/tmp/opencode/verify-i5-06/pentapro`, built once from this snapshot with `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-06/target cargo build --locked --offline` (rc 0, 47 s), SHA-256 **`8ed4de2ec541702adee7648a981468220d2e80dd4179d42885189b849c625591`**. Every probe and the differential used this binary; it stayed byte-identical through the gate.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25` (clean), `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, Node `v26.14.0`.
- Environment: Linux host; `rustc 1.100.1`, `cargo 1.100.1`, Python `3.12.6`, GNU `timeout` at `/usr/bin/timeout`.
- Model/host metadata: requested/observed `opencode-go/deepseek-v4.1-flash` (agent `factory-verifier`, host `opencode`). Token/usage telemetry unavailable; not observed. Engine program build metadata is not a proof of runtime.
- Mode: read-only for source, tests, contract and Git index. The only project writes are this report and the mandatory root `AGENTS.log` prompt append; both are excluded from the factory fingerprint. No commit, stage, archive, publication or network action.
- Events: `verify-i5-06` `dispatch_requested` and `dispatched` are present in `events.jsonl` with input snapshot `fa02c31d…`; only the orchestrator writes shared events.

## Verdict

**Changes required — one blocking gap.** The dispatched `review-i5-05` C1s is fixed and the global-config *update* path is fixed, but the dispatched **global-config FIFO `init` criterion is not met**: `init` still blocks on a FIFO at `$XDG_CONFIG_HOME/openspec/config.json` (rc 124). Everything else in the packet — C1s project `openspec/config.yaml` FIFO with `github-copilot`, global `update`/`--dry-run` FIFOs, the previously fixed marker/shared-skill/symlink cases, normal idempotence and the full gate — passes on a stable snapshot. If the developer deliberately scopes the global-`init` FIFO out as a follow-up residual, the remaining criteria are all satisfied; it is reported as blocking because the packet explicitly grouped `init/update/dry-run` under "no hang".

| Requested confirmation | Result |
|---|---|
| `update` with `github-copilot` configured and `openspec/config.yaml` FIFO — no hang | **Pass** — rc 0, 145 ms |
| `update --dry-run` with `github-copilot` configured and `openspec/config.yaml` FIFO — no hang | **Pass** — rc 0, 148 ms |
| Global `config.json` FIFO: `update` — no hang | **Pass** — rc 0, 172 ms |
| Global `config.json` FIFO: `update --dry-run` — no hang | **Pass** — rc 0, 156 ms |
| Global `config.json` FIFO: `init` — no hang | **Fail** — rc 124 at `timeout 10` (fresh and extend) |
| Previously fixed marker FIFO `init` (fresh + extend) | **Pass** — rc 1, named `non-regular managed path`, no hang |
| Previously fixed shared-skill FIFO `update --dry-run` / `init` | **Pass** — rc 0 plan / rc 1 refusal, no hang |
| Symlinked `.claude` and `.claude/skills` | **Pass** — rc 1, coherent `OpenSpec Setup Incomplete` block, no outside write |
| Normal idempotent `init` / re-`init` / `update --force` / `update --dry-run` | **Pass** — rc 0 across the sequence |
| Full gate (fmt, clippy, 471 tests, 322 differential, validators, `git diff --check`) | **Pass** |
| Snapshot before/after identical (gate binding) | **Pass** — `fa02c31d…` → `fa02c31d…`; HEAD unchanged |

## C1s — project `openspec/config.yaml` FIFO with `github-copilot` (fixed)

Reproduced on the frozen binary exactly as in `review-i5-05` (`init --tools github-copilot`, replace `openspec/config.yaml` with a FIFO, run `update`/`--dry-run`). Both now return quickly with no `timeout` kill:

| Probe | rc / elapsed | Output |
|---|---|---|
| `compat openspec update .` | **rc 0**, 145 ms | `✓ All 1 tool(s) up to date (v2.2.0)` / `Tools: github-copilot` |
| `compat openspec update . --dry-run` | **rc 0**, 148 ms | `No changes: skills are up to date.` |
| FIFO after both | unchanged | `file` reports `fifo (named pipe)` — the guard refused the read; it was not opened or overwritten |

The read path is now guarded: `read_copilot_opt_in` (`update.rs:802-807`) uses `ops.exists` + `ops.read`, which route through `RealOps::read` → `guard_read_path` (`plan.rs:166-188`, `237-241`) and `Recorder::read` (`plan.rs:639-666`). No straight `fs::read_to_string` remains on the project config leaf in `update.rs`.

Integrity check beyond "no hang": with Copilot files actually present (`init --tools github-copilot --copilot-cloud`), then a config FIFO, `update` and `--dry-run` both return rc 0 and preserve both managed files byte-for-byte (`copilot-setup-steps.yml` 783 B, `openspec.agent.md` 3181 B; hashes stable). The guard's refusal is treated as "no opt-in signal", not `Some(false)`, so nothing is removed.

## Global config FIFO — update/dry-run fixed, `init` still blocks

**Fixed (update):** `read_regular_text` (`mod.rs:261-266`, `fs::metadata(...).filter(is_file)` before reading) now backs the global-profile reads at `update.rs:595`, `:623`, `:643`; the migration write is a same-directory temp + `rename` (`init.rs:1289-1307`), so renaming over a FIFO path does not open the pipe. Probes (FIFO re-created immediately before each run):

| Probe | rc / elapsed | Result |
|---|---|---|
| `update .` with global `config.json` FIFO | **rc 0**, 172 ms | no hang; migration replaces the FIFO with a regular JSON file (expected bounded write) |
| `update . --dry-run` with global `config.json` FIFO (before any non-dry update) | **rc 0**, 156 ms | no hang; plan prints `add …/openspec/config.json`, FIFO untouched |
| `update .` with FIFO re-created | **rc 0**, 146 ms | no hang |

**Still blocking (init):** a FIFO at `$XDG_CONFIG_HOME/openspec/config.json` hangs `init`:

| Probe | rc / elapsed | Output |
|---|---|---|
| fresh `init --tools agents --no-animation` | **rc 124**, 10 008 ms | empty stdout/stderr; killed by `timeout` |
| fresh `init --tools agents --scope project` | **rc 124**, 10 006 ms | empty; killed by `timeout` |
| extend `init --tools agents` (project already initialised, then FIFO) | **rc 124**, 10 005 ms | empty; killed by `timeout` |

`strace -f` shows the last file operation blocked before the kill:

```
openat(AT_FDCWD, ".../xdg-config/openspec/config.json", O_RDONLY|O_CLOEXEC) = ? ERESTARTSYS
--- SIGTERM ... +++ killed by SIGTERM +++
```

Localisation: running the same fresh `init` with `--profile core` (which skips the workflow read) still hangs, and with `OPENSPEC_SKILLS_SCOPE=project` (which skips the scope read) still hangs; setting **both** succeeds (rc 0) and never touches `config.json`. That isolates two unguarded direct reads in `init.rs`:

- `saved_skills_scope` — `src/compat/integrations/init.rs:546-553`, direct `fs::read_to_string(path).ok()?` at line **548**, reached from `resolve_scope` when no `--scope`/`OPENSPEC_SKILLS_SCOPE` is set.
- `resolve_workflows` — `src/compat/integrations/init.rs:568-579`, direct `fs::read_to_string(path).ok()` at line **578**, reached when no `--profile` is set.

Both bypass the metadata-filtered `read_regular_text` helper that the update path now uses. The two new regression tests cover only update — `test/integrations.rs:1541 update_does_not_hang_on_a_config_fifo_with_copilot` and `:1563 update_does_not_hang_on_a_global_config_fifo` — and there is no `init`-with-global-FIFO test, which is why the suite is green despite the hang.

## Regression probes (previously fixed behaviour)

All under `timeout 10` with `env -i`, isolated `HOME`/`XDG_CONFIG_HOME`/`XDG_DATA_HOME`, `CI=1`, `LC_ALL=C`, `TERM=dumb`, stdin `/dev/null`:

| Probe | rc / elapsed | Result |
|---|---|---|
| FIFO `.agents/skills/.openspec-target`, fresh `init --tools agents` | rc 1, 20 ms | `✖ Error: …/.openspec-target: non-regular managed path: …` |
| FIFO `.agents/skills/.openspec-target`, extend `init --tools claude` | rc 1, 21 ms | same named refusal |
| FIFO `.agents/skills/openspec-propose/SKILL.md`, `update --dry-run` | rc 0, 107 ms | plan `2 file(s) would change` (add skill + add config), no hang |
| FIFO `.agents/skills/openspec-propose/SKILL.md`, fresh `init --tools agents` | rc 1, 14 ms | named `non-regular managed path` |
| `.claude` symlinked outside, `init --tools claude` | rc 1, 125 ms | `OpenSpec Setup Incomplete`; one `Failed: Claude Code (… symlinked managed path: …/.claude)`; no `Created:`; location `6 skills in .agents/skills/` only; stderr `- Setting up Claude Code…` / `✘ Setup failed for Claude Code`; outside dir 0 entries |
| `.claude/skills` symlinked outside, `init --tools claude` | rc 1, 135 ms | same coherent shape naming `…/.claude/skills`; outside dir 0 entries |
| normal `init` → re-`init` → `update --force` → `update --dry-run` | 0 / 0 / 0 / 0 | `Created:` → `Refreshed:` → `Updated:` → `No changes: skills are up to date.` |

Earlier residuals reproduce but are unchanged and out of this packet: the marker FIFO under non-dry `update` is still silent (not re-run this round as a packet criterion), and dry-run plans render an absolute path outside `HOME` as `//tmp/...` (seen again in the shared-skill and global-config dry runs).

## Full gate — actual results (on `fa02c31d…`, binary `8ed4de2e…`)

Raw logs: `/tmp/opencode/verify-i5-06/logs/`.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | **pass** (rc 0) |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-06/target cargo clippy --locked --offline --all-targets -- -D warnings` | **pass** (rc 0; zero diagnostics; 17.6 s) |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-06/target cargo test --locked --offline` | **pass — 471 passed, 0 failed, 0 ignored** (main 197, cli 12, compat 28, completions 11, config_profile 7, integrations 116, store_mutate 32, store_setup 23, version 7, view 11, workset_open 10, worksets 17) |
| `python3 test/differential.py /tmp/opencode/verify-i5-06/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **pass** — rc 0, **322 PASS / 0 FAIL / 24 NORMALIZE**; oracle `f1cd852f…`, CLI `ca136f0e…`, dist `a2d0f750…`, lock `4fa83735…`, Node `v26.14.0`, engine `8ed4de2e…` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **pass** — `495 Markdown files, 1591 local links/anchors, 26 version checks, 0 issues` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **pass** — `Validated 20 evaluation cases.` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **pass** — `OK: 56 in-scope files classified` |
| `git diff --check` | **pass** (rc 0) |

The 471-test total matches `run.json` G-IMPL and is +2 over `verification-i5-05`'s 469, exactly the two new FIFO tests; the `integrations` target moved 114 → 116. No test is skipped or ignored.

## Snapshot integrity (gate binding)

| Point | Fingerprint / HEAD |
|---|---|
| Receipt and binary build (11:29–11:31) | `fa02c31d…` / `ea118a7a…` |
| All FIFO/symlink/idempotence probes | sources unchanged |
| fmt, clippy, 471 tests, differential, validators, `git diff --check` (11:36–11:41) | sources unchanged |
| After the gate and before this report (11:43) | **`fa02c31d…`** / `ea118a7a…` |

- Worktree status hash was stable at `d9024d6f…` (34 entries) before and after the gate; the build/probes/tests wrote only under `/tmp/opencode/verify-i5-06` and the isolated `CARGO_TARGET_DIR`.
- This report and `AGENTS.log` are excluded from the factory fingerprint, so writing them does not disturb the binding.
- Result is bound to `fa02c31d…` + `8ed4de2e…`; `G-VERIFY` may be recorded by the orchestrator only as qualified by the global-`init` gap below.

## Inherited receipts vs checks executed now

- **Inherited (not reused as evidence):** `verification-i5-05.md`, `review-i5-05.md` and earlier reports. Their command results are not restamped.
- **Executed now:** snapshot before/after; one frozen build; the C1s project-config FIFO probes (with and without Copilot files); global config FIFO `init`/`update`/dry-run (including strace and the `--profile`/scope isolation); every previously fixed marker/shared-skill/symlinked-`.claude`/idempotent probe; fmt, clippy, 471 tests, 322/322 differential, three collection validators, `git diff --check`; read-only source trace of the fixed and remaining read seams.

## Residual gaps (this snapshot)

- **Blocking for the packet (global `init`):** `init` still hangs (rc 124, strace-confirmed blocked `openat` on `config.json`) because `init.rs:548` and `init.rs:578` call `fs::read_to_string` directly instead of the metadata-filtered `read_regular_text`. Correction direction: route both through `read_regular_text` (treat a non-regular/absent config as "no saved scope" / "no saved profile") and add `init`-with-global-FIFO tests; no test currently covers it.
- **Non-blocking, pre-existing (not re-probed as criteria):** marker FIFO under non-dry `update` is silent (`No configured tools found.`); C2 stderr wording still differs from the pinned oracle's aggregate line; dry-run absolute paths outside `HOME` render `//tmp/...`; `guard_read_path` metadata-then-open is still a theoretical TOCTOU race; the differential does not exercise FIFO failures, so a green differential cannot detect this class.
- **Coverage:** no `init`-global-FIFO unit test; the two new tests prove non-hang for `update` only. Windows/macOS runtime, real-TTY rendering and `cargo audit` were not run.

## PDSA summary

- **Plan:** read the change contract, `run.json` v21, `review-i5-05`/`verification-i5-05`; recompute the fingerprint; build one frozen binary; reproduce C1s and the global-config FIFO for `init`/`update`/dry-run at the CLI boundary under `timeout`; re-probe the previously fixed cases and idempotence; run the full gate; require the snapshot unchanged.
- **Do:** built `8ed4de2e…`; ran 15+ probes in isolated projects; confirmed C1s and the global `update`/dry-run fixes with no hang; found `init` still hangs on the global FIFO (rc 124, strace-blocked `openat`); ran fmt, clippy, 471 tests, 322/322 differential, three validators and `git diff --check`.
- **Study:** the C1s fix is correct and safe (guarded read, Copilot files preserved); the global fix is complete for `update` but missed both `init` reads (`saved_skills_scope` and `resolve_workflows`). The green suite is explained by update-only tests. The snapshot is stable, so the results are genuinely bound.
- **Act:** report **changes required** for the global-`init` FIFO with exact anchors and a test gap, while recording every other criterion and the gate as passing on `fa02c31d…` + `8ed4de2e…`. No source/test/contract edits were made (read-only role).

## Lesson candidate (for the orchestrator, English)

- **Context:** final verification of a hardening change that added non-regular file guards to project and global config reads after FIFO hangs.
- **Observation:** the project config leaf and the global-config `update` reads stopped hanging, but `init` still blocks on a global `config.json` FIFO because two `init` reads bypass the new `read_regular_text` filter; the suite was green because the two new tests cover `update` only.
- **Cause/confidence:** high — rc 124 and strace-confirmed blocked `openat`; `init.rs:548` (`saved_skills_scope`) and `init.rs:578` (`resolve_workflows`) remain direct `fs::read_to_string`, while `update.rs:595/623/643` use `read_regular_text`. Setting both `--profile` and `OPENSPEC_SKILLS_SCOPE` makes `init` succeed and never touch `config.json`, confirming the two seams.
- **Correction/result:** none applied (read-only role); reported the exact anchors, the isolation matrix and the missing `init` tests.
- **Prevention:** when hardening a read class, grep for every `fs::read_to_string` on the same path family (init *and* update, scope *and* workflow resolution), and add a negative FIFO test per command that reads the path — not only per edited call site.
- **Limits:** Linux only; global-config FIFO is an adversarial/low-likelihood setup; no TOCTOU harness.

## Return

- Invocation ID: **`verify-i5-06`**
- Verdict: **changes required** — one blocking gap: global `init` still hangs (rc 124) on a `$XDG_CONFIG_HOME/openspec/config.json` FIFO (`init.rs:548`, `:578`). C1s project `openspec/config.yaml` FIFO with `github-copilot` (`update`/`--dry-run`) is fixed; global `update`/`--dry-run` FIFOs, marker/shared-skill/symlink regressions, idempotence and the full gate pass.
- Snapshot: `fa02c31d154ab52ff92959f646fe9cdad23a8235eefb9f4c68ceef8073d5a84f` (before = after); HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; engine `8ed4de2ec541702adee7648a981468220d2e80dd4179d42885189b849c625591`.
- Checks: 471 cargo tests (0 failed); 322/322 differential (24 normalize); fmt, clippy `-D warnings`, collection validators and `git diff --check` pass.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append, excluded from the fingerprint).
