# Independent implementation review — I15 (`engine-i15-replacement`)

## Header

- **Run:** `engine-i15-replacement`
- **Record version:** 8 (state `VERIFY`; `run.json` read-only for this review)
- **Invocation:** `i15-review-01`
- **Role:** `factory-reviewer` (fresh independent reviewer; round 1 for implementation; no earlier implementation review existed)
- **Baseline HEAD:** `ea6fdfcf5c6f72410113a064bc4d387e911399de`
- **Assigned/reviewed snapshots (verified before writing only this report):**
  - Source scope: `cb3f3960ff5df22bc3af69a7b77fbd77bc55c12e2a118ddb44eae55edded7eae`
  - Change scope: `b4a7b7f50db700144fe63fb0a6915fd4db1f88bec1174bb694176cd2c0fff5ee`
  - Whole snapshot (`all`): `d103a9212794dfce061546fb90f3609911b9bd394091adf4023cac8476b63690`
  - `docs/agents/runs/` is excluded from source/all fingerprints; this report is the only file written by this review and was written after snapshot capture.
- **Environment:** Linux 6.8.0-155-generic; `rustc 1.100.1`, `cargo 1.100.1`, Python 3.12.6, Node.js v26.15.0, Git 2.56.1, util-linux `script` 2.39.3.
- **Pinned oracle availability:** read-only OpenSpec 2.4.1 checkout at `/tmp/opencode/i14-verify07/oracle-src`, clean working tree, `HEAD = 288182470c89874d098609396b98ce129ff4d4ab`; `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`; executable with Node v26.15.0 for differential/probes.
- **Scope:** complete uncommitted I15 Option A diff over baseline (26 modified tracked files plus new `src/bin/openspec.rs`, `src/compat/integrations/scope_config.rs`, `test/i15.rs`, fixtures, contract files and `parity-ledger-i15.json`), against `pentapro/changes/openspec-replacement/*`, repository `AGENTS.md`/project policy, and the software-factory reviewer/run-record contracts. Read-only review; probes under `/tmp/opencode/i15-review01`; no source, test, contract, run-record, index or commit changes.

## Verdict: **FAIL**

Three blocking findings. All repository test suites and the differential harness pass, but independent probes reproduce contract-violating behavior in linked-copy preservation, update interactive scoped-config containment, and router inclusion for a non-empty router-only custom profile. Non-blocking findings cover an init guard edge, a broken documented `cargo run` command, and test/evidence coverage gaps.

## Blocking findings

### B1 (P1, blocking) — Updated non-SKILL file in a user-linked real copy is silently destroyed

- **Location/origin:** `src/compat/integrations/skills.rs:198-236` (`link_spot`, especially lines 226-234), consumed by `install_shared_skills` at lines 381-401; new I15-D-11 classification.
- **Trigger:** In a project initialized/updated for a linked tool, replace the tool's skill symlink (for example `.claude/skills/openspec`) with a real copy of the published skill folder, edit only `references/answers.md` (leaving `SKILL.md` at published bytes), and run `openspec update`.
- **Expected:** I15-R2 / I15-D-11 require a user-owned/edited linked copy (`LinkSpot::User`) to be preserved unchanged and reported as drift; an edited reference file is a user edit even when `SKILL.md` is unchanged.
- **Actual:** `skill_dir_is_current_expected` is false because the reference differs, but `link_spot` then compares only `SKILL.md` content with expected/released fingerprints. Since `SKILL.md` matches expected, it returns `LinkSpot::Released`, and `install_shared_skills`/`link_skill` convert the directory to a symlink, deleting the edited reference. Probe `/tmp/opencode/i15-review01/probe-user-copy-ref`: update exited 0, `.claude/skills/openspec` became a symlink, and `references/answers.md` became regenerated content (`MY IMPORTANT EDIT` lost). Existing fixture only edits `SKILL.md`, so the bug passes tests.
- **Impact:** Silent data loss in a routine `update`; breaks the declared Engine safety divergence from 2.4.1 for user-edited linked copies.
- **Confidence/evidence:** Confirmed by direct filesystem probe and code trace. The oracle would overwrite the edited copy too, but Engine's declared safety contract explicitly promises preservation for user-edited/user-owned copies; the current classifier only recognizes edits in `SKILL.md`.
- **Correction direction / regression check:** Classify a linked real copy as `User` whenever any expected file that differs from current published bytes is not explainable as released generated content (and when any expected file is unreadable/non-regular); only return `Released`/`Copy` after verifying all expected files, not `SKILL.md` alone. Add regression tests for edited non-SKILL files, missing/stale references, unreadable expected files, non-expected link targets, and lone-extra preservation.

### B2 (P1, blocking) — Interactive `update` scope save writes outside the project through symlinked config paths and replaces config symlinks

- **Location/origin:** `src/compat/integrations/update.rs:213-225` (`run_with` scope prompt save) calling `scope_config::remember_project_skills` without any managed-path guard; `src/compat/integrations/scope_config.rs:45-58` (`existing_config_path`), `219-276` (`write_atomic_existing`), `278-325` (`write_atomic_new`), `631-691` (`remember_project_skills`). The helpers use `Path::exists` and `fs::metadata` (which follow symlinks) and create/rename temp files through the supplied parent path without checking symlinks or containment.
- **Trigger 1 (project escape):** Project has `openspec` as a symlink to a directory outside the project containing `config.yaml` (no `skillsScope: project`), a configured tool exists, and a terminal user runs `openspec update` and accepts the scope prompt (Enter). Probe `/tmp/opencode/i15-review01/probe-symlink`: Engine printed `Saved "skillsScope: project". Commit openspec/config.yaml...` and appended `skillsScope: project` to the **outside** `config.yaml`, writing a temp/rename through the symlink.
- **Trigger 2 (symlink replacement):** `openspec/config.yaml` itself is a symlink to an outside file; interactive accept replaces the project symlink with a regular file and reports Saved (probe `/tmp/opencode/i15-review01/probe-symlink-config`) instead of refusing or reporting a nonfatal save failure with no writes. Init catches symlinked config paths via `guard_managed`, but the update interactive path bypasses it.
- **Expected:** I15-D-03/D-09 and I15-R3/R4 preserve managed-path hardening/project containment and require the same safe edit with symlink/non-regular config path guards (`unsafe_path` or nonfatal no-write failure), never writes outside the canonical project root.
- **Actual:** Update interactive scope persistence has no containment/symlink/non-regular checks and follows symlinked directories/files; outside files can be modified and config symlinks are silently replaced.
- **Impact:** Project-scoped write escapes the project root; violates offline/project-scoped safety, managed-path symlink hardening, and safe-edit requirements. Only reachable with interactive prompt acceptance, but that is the supported acceptance path.
- **Confidence/evidence:** Confirmed by two probes; root cause confirmed by code trace (init preflight guard is not invoked by `update` and `scope_config` itself does not guard).
- **Correction direction / regression check:** Enforce component-wise managed-path validation (`guard_managed`/`RealOps` equivalent: no symlink ancestors or leaf, existing path regular or absent, canonical temp+target stay within canonical project root) inside the shared scope-save path before any temp creation; report nonfatal guidance/no write (or hard refusal where contract requires). Add PTY/deterministic tests for symlinked `openspec`, symlinked/dangling `openspec/config.yaml`, non-regular config, and verify outside targets and symlinks are unchanged.

### B3 (P2, blocking) — Router disappears for a non-empty custom profile containing only `router` (or no mapped workflow)

- **Location/origin:** `src/compat/integrations/skills.rs:73-91` (`project_skill_dirs`), specifically `if !dirs.is_empty()` at line 85 before adding the router. The loop skips `ROUTER_WORKFLOW`, so a workflow list such as `["router"]` leaves `dirs` empty and the function returns no skills.
- **Trigger:** Set global config `{"profile":"custom","workflows":["router"]}` and run `openspec init --tools claude --scope project` (or run `update` on an existing project with that profile). Probe `/tmp/opencode/i15-review01/probe-router-only`: Engine init reported `0 skills in .agents/skills/` and installed no `.agents/skills/openspec` or `.claude/skills/openspec`; the same oracle checkout (`/tmp/opencode/i15-review01/probe-router-only-oracle`, Node 26) installed the router skill (`1 skills`, `.agents/skills/openspec/SKILL.md`). On update, `install_shared_skills` takes its zero-workflow removal branch and deletes existing skills.
- **Expected:** I15-R2 / I15-D-02: project profiles with ≥1 workflow install/update/link the router skill; zero-workflow profiles remove all; router is removed only for zero workflows. Oracle `withRouter` returns `["router"]` unchanged for `["router"]` and appends router for any non-empty workflow list.
- **Impact:** Valid non-empty custom profile loses the router and on update can remove the project skill set; behavioral divergence from the pinned 2.4.1 oracle.
- **Confidence/evidence:** Confirmed by Engine vs oracle probe and code trace; tests cover core, `["explore"]` and `[]` only.
- **Correction direction / regression check:** Determine router inclusion from the effective workflow list, mirroring oracle `withRouter`: include the router whenever workflows are non-empty and do not already list router; only empty workflows yield no skills. Add tests for custom `["router"]`, `["router", "propose"]`, unknown-only workflow lists, and update from non-empty to empty profile.

## Non-blocking findings

### N1 (P3, non-blocking) — Init allows a directory at `openspec/config.yaml` instead of the hard non-regular guard

- **Location/origin:** `src/compat/integrations/init.rs:83-93` preflight and `846-881` `guard_managed`; `guard_managed` accepts any directory component, including the config leaf. Probe `/tmp/opencode/i15-review01/probe-dir-config`: with `openspec/config.yaml` as a directory, `init --tools claude --scope project` exited 0, installed skills/tools, left the directory untouched, and printed the nonfatal valid-YAML-mapping save guidance.
- **Expected:** I15-R3/D-03 hard pre-mutation guard for symlink/non-regular managed config paths (`unsafe_path`, exit 1, no writes). The existing FIFO test catches a FIFO, but a directory at the config file path passes the generic directory-permitting guard.
- **Impact:** Malformed config path is not refused before init mutations; no config bytes are overwritten and no path escapes. Edge failure path/contract mismatch.
- **Correction direction / regression check:** Validate managed config leaf paths as absent or regular files (reject directory/FIFO/symlink with `unsafe_path` before writes); add a directory-at-config regression test.

### N2 (P3, non-blocking) — Adding the second binary breaks the documented `cargo run` quickstart

- **Location/origin:** `Cargo.toml:9-16` adds `[[bin]] openspec` without `default-run = "pentapro"`; `README.md:23` still documents `cargo run --locked -- --help`.
- **Trigger/actual:** Running that documented command now exits 101: `error: cargo run could not determine which binary to run... available binaries: openspec, pentapro`. README's new paragraph documents both binaries but does not correct the existing command. CI uses `cargo build`, so CI is unaffected.
- **Expected:** README quickstart remains executable, or the package declares the native default binary.
- **Impact:** Broken documented developer workflow only; no runtime/CI regression.
- **Correction direction / regression check:** Add `default-run = "pentapro"` under `[package]` or update README to `cargo run --locked --bin pentapro -- --help`; optionally verify in docs/CI.

### N3 (P3, non-blocking) — Claimed test/evidence coverage gaps allow the blocking defects and other regressions to pass

- **Location/origin:** `test/i15.rs`, `docs/agents/runs/engine-i15-replacement/implementation-evidence.md` and `pentapro/changes/openspec-replacement/proof.md`.
- **Specific gaps verified against the tests:**
  - `shim_forwards_success_failure_stdin_and_missing_sibling` never sends input: all invocations use `Command::output()`/`Temp::run` with no stdin wiring. An implementation that dropped stdin forwarding would still pass despite I15-R1/evidence naming stdin.
  - Router tests cover shared-folder stale refresh, current-copy extra preservation, and edited-`SKILL.md` user copy, but not stale linked real copies, non-SKILL edited copies (B1), or custom `["router"]` / non-empty-to-empty update transitions (B3).
  - PTY tests return early `ok` when `script` is unavailable rather than recording a skip as the acceptance wording says; here `script` exists and the PTY tests did execute, but unavailable-PTY evidence would be silently reported as passing.
  - Doctor remote-divergence tests cover long ASCII, non-BMP, and U+FEFF, but no control-character fixture despite proof/evidence claiming control-character coverage; there is no direct `sanitize_inline` control-collapse/cap test.
  - Update legacy tests omit `openspec/AGENTS.md` removal/preservation, inline-only marker consent/no-op cleanup, symlinked individual file/ancestor cases, and update-target-vs-store-config scope suppression; scope tests omit group preservation; YAML tests cover accepted forms only for `add` (probe confirmed accepted-form `extract` works, but it is untested; only uppercase `extract` rejection is tested).
- **Impact:** The suite can pass with incorrect behavior in uncovered branches; the implementation evidence overstates several covered cases. Fix the blocking findings and add the corresponding adversarial/negative tests (including unavailable-PTY reporting if required by the contract).
- **Correction direction / regression check:** Add targeted tests for each bullet and update evidence wording to match what actually executes.

## Coverage and verified items

- **Inspected:** every changed tracked file diff and new source/test/contract files (`src/bin/openspec.rs`, `src/compat/integrations/scope_config.rs`, `test/i15.rs`, fixtures, `parity-ledger-i15.json`, scripts/tooling, README/Cargo). Read all five contract pillars plus matrix/ledger and run record; checked policy boundaries (no `Cargo.lock`/dependency changes, no network/telemetry/admin/editor/global-scope additions beyond existing behavior, shim spawn and bounded local Git probes only).
- **R1 shim/version:** code uses sibling `pentapro` with `compat openspec` prepended, `Command::status` inherits stdio/exit; missing sibling exits 1 with empty stdout/no files; raw compat `--version`/`-V` prints `2.4.1\n`; native version unchanged. Probed shim version/help/bogus exit 2. Stdin forwarding not tested (N3).
- **R2 router/skills:** normal core/custom profiles install 7/2 skills plus router and linked copies; shared folder refresh/prune works; current-extra and edited-`SKILL.md` copies preserved; B1/B3 defects reproduced.
- **R3 persistence:** fresh/no-language, `--language`, empty/whitespace/comment-only, BOM/CRLF, block append/replace/comment preservation, flow limit, alias/project no-op, planning-shaped nonfatal, pointer skip, no-tools/omitted/failed setup, read-only, symlink init guard, atomic temp cleanup/mode preservation verified by tests/probes matching contract; B2 update path and N1 directory edge found.
- **R4 updates:** dry-run asks predicate, target-only/saved/devin/legacy contribution, force, noninteractive, interactive accept/decline/read-only save failure verified; differential harness compares router entries and `asks` exactly with only `globalSkills` omitted. B2 update safety gap found; coverage gaps N3.
- **R5 legacy:** mixed all-or-nothing consent, project.md-only consent/hint, project.md+released auto clean, marker-aware directory detection/pruning, markerless preservation, file-parent preservation, edited marker config force, symlinked directory safety, init cleanup regression verified by tests; inline-only marker force leaves markers unchanged (matches oracle own-line block removal) and was noted. Coverage gaps N3.
- **R6 doctor:** JSON/human shape and key order (`root,store,references,status`; `drift` behind then ahead), healthy/unresolved/invalid/unhealthy/registry-unreadable/pointer/inert/self-reference behaviors, read-only tree, failure payload key order, local Git origin/drift/no-upstream/nested/no-repo, long/non-BMP/trim-edge sanitization limit verified through tests and oracle source comparison. No missing implementation defect found beyond coverage gaps (N3).
- **R7 instructions:** skip_specs JSON/text constant/order, dependency `skipped`/done, missing status, blocked warning/Missing, no blocked warning on skipped dependency, apply/status consistency verified.
- **R8 YAML:** accepted same-line/next-line/URI/`null`/`Null`/`~`/empty/`[]` forms with BOM/CRLF/comments via list/add (and accepted-form `extract` probes including next-line comment), uppercase `!!NULL`/URI rejection exact code/target/message/fix/no-write/no-folder via list/add/extract verified; decoys fail closed.
- **R9 parity/tooling/boundaries:** overlay has 15 rows (11 `implemented-pass`, 4 `implemented-divergence`), covers I15 matrix 11 and requirements 9, unique keys, supersedes I13-DOCTOR/I13-MX-REG-04/I14-PAR-REG-02, human_review locators exist; strict parity passes; capability matrix third-column parsing and same-version merge behavior tested; 2.2.0/2.3.0 snapshots unchanged; no new runtime dependency/network/global surface.
- **Commands actually run (on this host, this snapshot):**
  - `cargo fmt --all --check` — exit 0
  - `cargo clippy --locked --all-targets -- -D warnings` — exit 0
  - `cargo test --locked` — exit 0; 797 passed, 0 failed across 26 result groups (includes `test/i15.rs` 18 passed; PTY tests executed with `script` present)
  - `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` — exit 0; 6 passed
  - `PYTHONDONTWRITEBYTECODE=1 python3 test/differential.py target/debug/pentapro /tmp/opencode/i14-verify07/oracle-src/bin/openspec.js "$(command -v node)"` — exit 0; 322 PASS, 0 FAIL, 25 declared NORMALIZE lines (log `/tmp/opencode/i15-review01/differential.log`)
  - `python3 -m unittest discover -s scripts/tests -p 'test_*.py'` — exit 0; 240 tests, OK (2 skipped)
  - `git diff --check` — exit 0
  - Targeted probes in `/tmp/opencode/i15-review01/` for B1, B2, B3, N1, shim behavior, accepted-null `extract`, zero-workflow update, user-copy variants; all script/tool output stayed outside the repository.
- **Not independently re-run:** `bash scripts/verify.sh` and Windows-target clippy/check (implementation evidence reports pass; platform claims remain runner-scoped). No claim is made here about unavailable Windows/macOS native runtime execution.

## PDSA summary and lesson candidate

- **Plan:** Review the complete uncommitted I15 diff against the active contract, matrix/overlay, and repository policy; confirm snapshot/oracle identity; run focused checks and adversarial probes beyond the author's tests; report findings without editing source.
- **Do:** Read all changed source/tests/contracts; ran fmt, clippy, full cargo suite, strict parity, script tests, differential harness, and targeted probes under `/tmp/opencode/i15-review01`.
- **Study:** Automated gates are green, but probes reproduced three blocking contract/safety defects (B1 edited non-SKILL linked-copy overwrite, B2 update interactive scope-save symlink escape/replacement, B3 router-only custom profile loses router) plus edge/coverage gaps. Causes are localized: `link_spot` classifies from `SKILL.md` only; scope-save guard is only enforced by init preflight, not shared with update/scope_config; `project_skill_dirs` uses resolved dirs rather than workflow non-emptiness; tests cover only the author's canonical fixtures.
- **Act:** No source corrections were made in this read-only review; findings and correction directions are handed to the implementer/orchestrator for one batch, followed by re-review of the new snapshot. The two-attempt correction bound was not reached (no fixes attempted).
- **Lesson candidate (persistence pending; orchestrator owns `docs/agents/lessons-learned.md`):**
  - *Title/context:* Contract safety invariants are often re-implemented at a second call site—guard every entry point and test the second path.
  - *Evidence/snapshot:* `engine-i15-replacement`, review `i15-review-01`, source snapshot `cb3f3960...`, baseline `ea6fdfcf...`; probes `/tmp/opencode/i15-review01/probe-*`.
  - *Cause (high confidence, confirmed by probes):* Init preflight hardened config symlinks but `update` interactive scope persistence called `scope_config` directly with no shared containment guard; linked-copy classification checked only `SKILL.md`; router inclusion was keyed on resolved skill directories rather than non-empty workflows.
  - *Correction/result:* None applied by reviewer (read-only); representative tests pass, so defect detection required adversarial probes.
  - *Proposed prevention/applicability/next check:* Route all managed-path writes through one containment/regular-file guard tested at every caller; classify copies from all expected files/released fingerprints; derive router presence from the workflow list; add adversarial tests (symlinked parent/config, edited reference-only copy, `["router"]`, unavailable-PTY skip reporting) before claiming parity.
  - *Limits:* Lesson is specific to this repository's skill/config workflows; no model/host reliability claim follows from these probes.
