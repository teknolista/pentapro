# Verification — I5 `engine-extended-parity` (integrated snapshot, re-verification)

- Invocation: `verify-i5-02` (attempt 1)
- Run: `engine-extended-parity`; task `verification`.
- Packet input snapshot: `bab785d75dc90a689220a418333b017297eedf471d9baf11f2a75d0a343524d5`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; packet record version 16.
- Observed snapshot: **`f322131bcfef8a18110cb32dc69886dc0b694f754fd65601054cb0c12da42774`** (recomputed with `.agents/skills/software-factory/scripts/run_state.py snapshot` before the gate, after the gate, and after writing this report). `run.json` on disk was **record_version 17** at arrival and records this same `f322131…` fingerprint.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (matches packet; unchanged before/after).
- Observed engine binary: `target/debug/pentapro` (and the frozen copy used for probes), SHA-256 **`fbd43a9a36757b9fb2f53ecf340eddfc75c3ce2fbbb9283e0365b0d392ae68e5`**.
- Mode: read-only for project source, tests, contract and Git index. This report is the only project write; the mandatory `AGENTS.log` prompt append happened before verification (`docs/agents/runs/` and the log are excluded from the factory fingerprint). No commit, stage, archive, publication or network action.
- Events: `verify-i5-02` `dispatch_requested` + `dispatched` are present in `events.jsonl` with input snapshot `bab785d7…` and session `ses_db9b725cfffeZh73zeA7ZUTj4C`; only the orchestrator appends shared events.

## Snapshot integrity — material caveat

The dispatched fingerprint `bab785d7…` was **not reproducible on receipt**. The worktree changed after dispatch:

- source/test edits at 09:59:20–10:01:13 (`src/compat/integrations/init.rs`, `test/integrations.rs`, `test/view.rs`, `src/compat/view.rs`, `src/compat/config_cmd.rs`, `src/compat/workset/cli.rs`, `src/compat/completion/install.rs`, `test/completions.rs`);
- the orchestrator recomputed `run.json` to record version 17 / snapshot `f322131…` at 10:05.

A concurrent `review-i5-02` session was also running the same differential and cargo builds against this worktree. My first differential run therefore observed two engine builds (`40820e…` at preflight, `fbd43a…` after a concurrent rebuild), so I discarded it and re-ran the whole differential against a frozen copy of the final binary (`/tmp/opencode/verify-i5-02-pentapro`, `fbd43a…`), which is byte-identical to `target/debug/pentapro`. All gate results below are from the stable `f322131…` tree; cargo confirms the artifacts are up to date for it (`Finished … in 0.08s`, no recompilation). The packet's `bab785d7…` bytes cannot be verified and were already superseded before this role started.

## Verdict

**pass (with explicit residual, non-blocking gaps)** — the blocking B1 write-boundary defect is closed on the observed snapshot, and the N3/N4/N5/N7 fixes and the N2/N8 metadata updates are confirmed. All eight required commands pass. Residual gaps are listed below; the most material is that the contract claim about **non-regular** managed paths is only true for symlinks (a FIFO at a managed path hangs `init`), and that N1 is only partially reconciled and N6 remains open. Neither re-opens the outside-project write boundary.

For G-VERIFY the orchestrator may treat the B1/N3/N4/N5/N7 re-check as passed, but the final acceptance snapshot should absorb the residual documentation and non-regular-guard fixes (already planned in `run.json.next_action`).

## B1 — closed: managed-path refusal, no outside writes

Implementation inspected: `src/compat/integrations/plan.rs:97-236`.

- `RealOps` now carries `root` (`RealOps::at(project)` at `init.rs:169`, `update.rs:125`); `write_file`, `remove_file`, `remove_dir`, `link_skill` and `move_file` all preflight through `guard_parents`/`guard_file`.
- `guard_parents` refuses any symlinked component below the root or any path that does not lexically strip the root; `guard_file` additionally refuses a symlinked final component.
- Direct `init` writes that bypassed the seam (B1's R1 follow-up) now use an equivalent `guard_managed` (`init.rs:770-789`) at `create_structure` (dirs and `.gitkeep`), `create_config` (`config.yaml`/`config.yml`) and `persist_copilot_opt_in`. All remaining skill/link/target/Copilot-file writes go through the guarded `Ops`.
- Negative tests present in `test/integrations.rs`: `init_refuses_a_symlinked_managed_directory_and_writes_nothing_outside` (1302), `init_refuses_a_symlinked_skill_file_and_keeps_the_external_target` (1322), `update_refuses_a_symlinked_skill_file` (1344), `init_refuses_a_symlinked_openspec_structure_directory` (1385), `init_refuses_a_symlinked_config_file` (1401). All five passed in the gate.

Independent reproductions (isolated `/tmp/opencode` trees, `env -i`, `CI=1`, isolated `HOME`/`XDG`, engine `fbd43a…`):

| Case | Fixture | Engine result | Outside project | Oracle on same fixture |
|---|---|---|---|---|
| B1 directory escape | `proj/openspec/{specs,changes}`, `proj/.agents -> outside/` | **rc 1**, stderr `✖ Error: …/.agents/skills/openspec-propose/SKILL.md: symlinked managed path: …/proj/.agents`; `.agents` still a symlink | `outside/` empty (`ls -A` count 0); nothing created | **rc 1** (`Path is outside the allowed directory: …/.agents/skills`), writes nothing outside |
| B1 file escape | `proj/.agents/skills/openspec-propose/SKILL.md -> outside-skill.md` (`ORIGINAL`, 8 bytes) | **rc 1**, stderr `✖ Error: …/SKILL.md: symlinked managed path: …/SKILL.md`; link kept | external target still `ORIGINAL`, size 8, mode 664; no skill bytes written | **rc 0**; replaces the symlink with a regular 16 637-byte file, external target still `ORIGINAL` |
| R1-A structure escape | `proj/openspec/specs -> outside/specs` | **rc 1**, `Path is outside the allowed directory: …/openspec/specs (symlinked managed path)` | `outside/specs/` empty (no `.gitkeep`); symlink kept | (review-i5-01 reproduction; oracle rc 1) |
| R1-B config escape | `proj/openspec/config.yaml -> outside-config.yaml` (dangling) | **rc 1**, `Path is outside the allowed directory: …/openspec/config.yaml (symlinked managed path)`; link kept | external file **not created** | (review-i5-01 reproduction; oracle rc 1) |

Interpretation: the write-boundary defect is fixed. The oracle's file-symlink case differs deliberately from the engine (oracle replaces the link and exits 0; engine refuses and exits 1). This is consistent with the reviewed contract (`project.md:111,131`, `production.md:83`, `product.md` I5-R27 require refusal), but it is **not recorded in I5-D-01..15** and real `init`/`update` mutations are not compared by `test/differential.py` (only `update --dry-run --json` is). Residual D-3 below.

Failures found: a **non-regular** managed file is not refused. With `proj/.agents/skills/openspec-propose/SKILL.md` as a FIFO, `init --tools agents` **hung** (`timeout 5` → rc 124, no output) because `symlink_metadata().is_symlink()` is false and `fs::write` blocks opening the FIFO. This contradicts the "symlink/**non-regular** refusal" wording in `project.md:111`, `production.md:83` and `proof.md:89`; the negative tests do not cover it. This is a local denial of service (attacker already needs write access inside the project); it does not write outside the project and is reported as non-blocking residual D-1.

## N3 — closed: half-marker completion install

`test/completions.rs:360` `half_marker_install_keeps_the_script_and_prints_manual_instructions` passed. Live probe with `HOME/.bashrc` containing `# user rc` + `# OPENSPEC:START` (no end marker), isolated env:

- `compat openspec completion install bash` → **rc 0**
- stdout: `✓ Completion script installed successfully for Bash`, `⚠ Invalid marker state in the target file. Found start: true, found end: false`, `To enable completions manually, add the OpenSpec block to your shell profile.`
- the script is installed (`~/.local/share/bash-completion/completions/pentapro`, 11 987 bytes) and `.bashrc` is byte-unchanged (`diff` empty).

Residual: the engine prints concise manual instructions, while the oracle prints the same marker diagnosis plus the literal block to add. The matrix row (`oracle-matrix.md:86`, `I5-COMP-18`) requires "print manual instructions", which is satisfied; exact bytes are not pinned for this row (residual D-4).

## N4 — closed: update preserves an oracle-initialized router skill

`test/integrations.rs:1369` `update_preserves_an_existing_router_skill_from_an_oracle_project` passed. Real journey: `openspec init --tools agents --scope project` (pinned oracle, 7 skills including router `openspec/SKILL.md`) → engine `compat openspec update`:

- rc 0; stdout `Updating 1 tool(s): agents (config sync)` / `✓ Updated: … (v2.2.0)`;
- router preserved with **identical SHA-256** (`d1a7bc41fef98ad98c3b69fa926901908f7b3e95be38b9ade39287056cb3b0b3`) before and after; all 7 directories remain.

Residual: the engine update output diverges from the oracle's up-to-date wording, and real update output is still not differential-covered.

## N5 — closed: config type-error wording

Live probe, isolated global config:

- engine `config set featureFlags.foo --string bar` → rc 1, `Error: Invalid configuration - featureFlags.foo: Invalid input: expected boolean, received string`
- oracle on the same input → rc 1, **byte-identical** message.

## N7 — closed: UTF-16 code-unit known-project ordering

`src/compat/integrations/mod.rs:407` now sorts with `entry.encode_utf16().collect::<Vec<u16>>()`. End-to-end probe: seeded `projects.json` with two existing project entries named `U+1F600` (😀) and `U+E000`, ran `init`; resulting order was `["😀", "\u{e000}", "<new>"]` — UTF-16 code-unit order (`D83D < E000`), which is the JS/`known-projects.ts` order, not UTF-8 byte order (`U+E000` first). No dedicated regression test covers the non-BMP case; the behavior is confirmed only by this probe (residual D-5).

## Contract metadata N1/N2/N6/N8

| Note | State observed | Evidence |
|---|---|---|
| N2 — `I5-INIT-20` "7 skills" | **Fixed** | `oracle-matrix.md:158` now pins `6 skills in .agents/skills/` under I5-D-03 and names the oracle's 7-with-router behavior. Live init printed `6 skills` and created 6 skill dirs. |
| N8 — design drift | **Fixed** | `project.md:40-48` lists the real modules (`init/update/legacy/adapters/glob/pointer/profile_config/prompt/cli`); no `schema_status.rs`/`ordering.rs`. `production.md:6` says Rust `1.100.1`. |
| N1 — stale ledger metadata | **Partially fixed** | Fixed: `oracle-matrix.md:3` status, `project.md:7`, `process.md` P4 Done, single P7 Done, G-SPEC/G-IMPL Passed, on-disk record 17 vs packet 16 explained above. **Still inconsistent:** `proof.md:19` G-SPEC says `Pending` while `run.json`/`process.md` say passed; `proof.md:20` and `process.md:41,52` say `453 cargo tests` while the gate now runs **462** and `run.json` G-IMPL says 462. |
| N6 — capture provenance | **Not fixed (appears unaddressed)** | `proof.md:112` still requires "the capture command, checkout SHA and Node version in the run evidence". The integrations manifest is a flat path→SHA-256 map; the completion manifest records only package/version/commit; `scripts/capture_integrations_assets.py:182-188` writes only that flat map; `run.json`/`events.jsonl` contain no capture command or Node identity. Hashes still verify, but provenance is not durable. |

## Required commands — actual results

Environment: Linux host `black`; `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Python `3.12.6`, Node `v26.14.0`; pinned oracle `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean `git status`. Raw logs: `/tmp/opencode/verify-i5-02-{clippy2,test2,diff2,validate,evals,inventory}.log`; fixtures under `/tmp/opencode/verify-i5-02-*`.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | **pass** (rc 0) |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | **pass** (rc 0, zero diagnostics) |
| `cargo test --locked --offline` | **pass** — **462 passed, 0 failed** across 12 targets: main 196, cli 12, compat 28, completions 11, config_profile 7, integrations 108, store_mutate 32, store_setup 23, version 7, view 11, workset_open 10, worksets 17 |
| `python3 test/differential.py /tmp/opencode/verify-i5-02-pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **pass** — rc 0, **322 PASS / 0 FAIL**, 185 s; single frozen binary `fbd43a…`; identity: oracle commit `f1cd852f…`, CLI `ca136f0e…`, dist `a2d0f750…`, lock `4fa83735…`, Node `v26.14.0` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **pass** — `487 Markdown files, 1591 local links/anchors, 26 version checks, 0 issues` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **pass** — `Validated 20 evaluation cases.` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **pass** — `OK: 56 in-scope files classified in docs/script-inventory-manifest.json` |
| `git diff --check` | **pass** (rc 0). It does not inspect untracked files; `cargo fmt` is the effective whitespace check for the new Rust sources. |

Note on the first differential attempt: it printed engine hash `40820e…` at preflight, then the concurrent review session rebuilt `target/debug/pentapro` to `fbd43a…`; that run is not used as evidence. The frozen-copy rerun above is single-binary and hash-stable before and after.

## Additional re-checks (outside the requested list)

- **R2 (review-i5-01, P2):** `openspec/specs/x/spec.md -> external.md`; engine `view` → rc 1, `✖ Error: Path is outside the allowed directory: …/specs/x/spec.md`, after the dashboard header on stdout; oracle → rc 1 with the same message. Fixed on this snapshot, byte-identical after path normalization.
- **R3/R4 (review-i5-01):** not re-run here. `src/compat/view.rs` and `src/compat/config_cmd.rs` changed at 10:00, which suggests they may also be fixed; the glob-nesting and PTY reset-decline cases remain owned by `review-i5-02`. No claim is made.

## Residual gaps (all non-blocking)

- **D-1 non-regular managed paths are not refused.** FIFO at a managed skill file hangs `init` (rc 124 under `timeout 5`) instead of refusing; only symlinks are checked. Contradicts the "symlink/non-regular refusal" wording; add a `file_type` guard for non-regular leaves and a negative test.
- **D-2 init failure output parity.** On the directory-symlink refusal the engine prints only the stderr error (empty stdout), while the oracle prints the `OpenSpec Setup Incomplete` block plus structure/config guidance. Exit code and containment now agree; the failure rendering is not pinned/compared.
- **D-3 file-symlink behavior differs from the oracle and is undeclared.** Oracle rc 0 + replaces the link; engine rc 1 + refuses (contract-mandated). Record it as a divergence (or route the link replacement through an atomic rename if oracle parity is preferred).
- **D-4 half-marker manual instructions are abbreviated** versus the oracle's literal block (N3 text).
- **D-5 no regression test for N7's non-BMP case**; confirmed by probe only.
- **D-6 N1 partial / N6 open** (see table): `proof.md` gate/test-count rows are stale, and capture command/Node provenance is still not durably recorded.
- **D-7 differential breadth unchanged:** 322 cases with 9 I5 comparisons; real `init`/`update` mutations are still not compared against the oracle (the B1/R1 class remains invisible to the harness).
- **D-8 environment limits:** Linux only; no Windows/macOS runtime, no `cargo audit`/RustSec (not installed), no network assertions beyond no-side-effect checks.

## Claims that cannot be supported as stated (on this snapshot)

- "Symlinked or **non-regular** managed paths are refused" (`production.md:83`) and "All writes go through managed-path guards (**symlink/non-regular** refusal)" (`project.md:111`) — symlink half is true; the non-regular half is false (D-1).
- "Record the capture command, checkout SHA and Node version in the run evidence" (`proof.md:112`) — checkout SHA/package/version exist; capture command and Node version are not recorded (N6).
- `proof.md:19-20` gate/test-count metadata — stale relative to `run.json` and the executed suite (N1).
- The packet snapshot `bab785d7…` — not reproducible on receipt; verified tree is `f322131…`.

## PDSA summary

- **Plan**: re-read `verification-i5-01.md`, the frozen contract and the live run record; recompute the snapshot; run the eight required gates; reproduce both B1 symlink cases (plus the R1 structure/config variants the review added) with oracle side-by-side; verify N3/N4/N5/N7 as real journeys; inspect metadata and negative tests.
- **Do**: detected snapshot drift and a concurrent review build, froze the final binary and re-ran the differential single-binary; reproduced directory/file/config/structure escapes and a FIFO case; ran oracle comparisons for init, config type error and view containment; ran an oracle-init → engine-update migration.
- **Study**: B1 and R1 are closed (rc 1, zero outside writes, external targets intact); N3/N4/N5/N7 and N2/N8 are confirmed; all eight gates pass (462 tests, 322/322 differential). Residual: non-regular paths hang init, N1 partly stale, N6 open, file-symlink and failure-output divergences undeclared.
- **Act**: report pass with explicit non-blocking residuals D-1..D-8; recommend the final acceptance snapshot absorb the non-regular guard and the N1/N6 documentation fixes. No source/test/contract edits made here.

## Lesson candidate (for the orchestrator, English)

- **Context**: re-verification of a multi-agent factory slice while implementer/orchestrator edits were still landing and a second reviewer ran the same gate concurrently.
- **Observation**: the dispatched fingerprint was already stale on arrival (source edits 09:59–10:01 after a 09:58 dispatch), and a concurrent `cargo` build replaced the engine binary mid-differential, so the first differential executed two binary builds. Re-running against a frozen copy produced clean, single-binary evidence.
- **Cause confidence**: high — file mtimes, two different engine SHA-256 values in one differential log, plus a recomputed snapshot equal to the record's new version.
- **Correction/result**: froze the binary, re-ran the differential and reported the drift instead of presenting mixed evidence; the B1 fix was confirmed on the stable tree.
- **Prevention**: dispatch verification/review only after the implementer's write lock is released with an explicitly frozen snapshot; have the harness record and re-check the engine hash per case (or refuse to run if the binary changes mid-run); for write seams, add negative tests for non-regular leaves as well as symlinks, and declare oracle divergences for symlink replacement/refusal.
- **Limits**: Linux only; the final snapshot will change again when D-1/N1/N6 fixes land, so this evidence is snapshot-bound.

## Return

- Invocation ID: `verify-i5-02`
- Verdict: **pass**, with explicit non-blocking residuals (D-1..D-8)
- Blocking findings: **none** (B1 and the review's R1/R2 write/read boundary reproductions refuse with rc 1 and no outside write)
- Snapshot: `f322131bcfef8a18110cb32dc69886dc0b694f754fd65601054cb0c12da42774` (packet `bab785d7…` was stale on receipt); HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Engine binary verified: `fbd43a9a36757b9fb2f53ecf340eddfc75c3ce2fbbb9283e0365b0d392ae68e5`
- Written: this report only
