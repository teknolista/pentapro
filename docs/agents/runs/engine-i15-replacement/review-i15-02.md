# Independent implementation re-review — I15 (`engine-i15-replacement`)

## Header

- **Run:** `engine-i15-replacement`
- **Invocation:** `i15-review-02` (focused independent re-review after round-1 corrections)
- **Role:** `factory-reviewer` (fresh independent reviewer; read-only)
- **Record:** `docs/agents/runs/engine-i15-replacement/run.json`, record version 9, state `VERIFY` (read-only for this review; only the orchestrator writes it and `events.jsonl`)
- **Baseline HEAD:** `ea6fdfcf5c6f72410113a064bc4d387e911399de` (branch `main`; all I15 work uncommitted)
- **Assigned/reviewed snapshots (rechecked with `run_state.py snapshot`/`scope` before writing only this report):**
  - Source scope: `46917911c250c0d3e6bc60706e544cd18305e60b3ecbda12cbe2c2dba4809443`
  - Change scope: `a5ed0e8223e39d1777c718f3378df3f839c86f21b39bf3ed5057aac5214991dc`
  - Whole snapshot (`all`, before this report): `9cbcbdbeeabb4b5bd430bee6fa5a4f2e4214dacdf2d1f2cd42a024298a2a5a5a`
  - `docs/agents/runs/` is excluded from the fingerprints. No source, test, contract, run-record, event, index or commit changes were made; this report is the only repository write, created after snapshot capture. All probes and build outputs stayed under `/tmp/opencode/i15-review02`.
- **Environment:** Linux 6.8.0-155-generic x86_64; `rustc 1.100.1`, `cargo 1.100.1`, Python 3.12.6, Node.js v26.15.0, Git 2.56.1; util-linux `script` available (PTY tests executed).
- **Oracle availability:** read-only OpenSpec 2.4.1 checkout at `/tmp/opencode/i14-verify07/oracle-src`, clean working tree, `HEAD = 288182470c89874d098609396b98ce129ff4d4ab`; `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`; executed with Node v26.15.0. The differential harness independently reported `dist_tree_sha256=616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371`.
- **Observed metadata:** host model `DeepSeek V4.1 Flash 1214`, provider/model ID `opencode-go/deepseek-v4.1-flash`; requested reasoning effort, observed effort, usage and timestamps beyond local command logs are unavailable. Orchestrator event/run-record capture is pending orchestrator action.
- **Scope:** focused re-review of the single correction batch after round 1 against `pentapro/changes/openspec-replacement/{change,product,project,production,proof,process,oracle-matrix}.md`, `parity-ledger-i15.json`, `AGENTS.md`/review policy, and prior `review-i15-01.md` / `verify-i15-01.md`: linked-copy classification/refresh, shared scope-save containment, exact legacy file allowlists, router inclusion for non-empty custom profiles, init file-leaf guard, `default-run`, adversarial tests, changed `skill_files_drift`/scope-guard integration risks, and contract/evidence bookkeeping.

## Verdict: **PASS WITH NOTES**

No blocking findings. All three round-1 review blockers (R-B1..R-B3), the round-1 verifier blocker (V-B1), and the actionable round-1 notes (N1 init directory config, N2 `cargo run` default-run, N3 test/evidence gaps) are resolved on the assigned snapshot, with independent probes confirming the corrected behavior and no regression found in the changed drift/containment paths. Residual non-blocking items are documentation/bookkeeping staleness and a few explicitly acknowledged coverage/wording limits.

## Blocking findings

None.

## Non-blocking notes

### N1 (P3, non-blocking) — Stale documentation/bookkeeping text remains after the correction batch

- **Locations:** `pentapro/changes/openspec-replacement/oracle-matrix.md:3` still says "Draft contract ... focused re-review pending; no implementation started" even though implementation, tests and round-1 correction evidence exist; `docs/agents/runs/engine-i15-replacement/implementation-evidence.md:13` says the ledger has "15 rows: 9 pass, 4 explicit divergence rows, plus boundary/regression rows", while `parity-ledger-i15.json` actually has 15 rows = 11 `implemented-pass` + 4 `implemented-divergence`; `src/compat/integrations/mod.rs:14` still states "The router skill is not installed for project sets", contradicting the current I15-D-02 behavior.
- **Trigger/impact:** Developer or downstream reader relying on those statements gets a stale status/count or an incorrect source-doc comment; no runtime behavior is affected. Recommend reconciling these lines during the next bookkeeping/normative edit (no new review round needed for wording).

### N2 (P3, non-blocking) — A few proof/evidence coverage descriptions remain broader than the executed tests

- **Locations:** `pentapro/changes/openspec-replacement/proof.md:23-24`, `test/i15.rs`, `docs/agents/runs/engine-i15-replacement/implementation-evidence.md:62`.
- **Details:** (a) `proof.md` describes "mode/group/symlink tests", but `test/i15.rs` asserts file mode preservation and symlink refusals, not preserved file group ownership; implementation-evidence acknowledges group preservation is not separately tested. (b) `proof.md` says the update predicate matrix covers "update-target project config not store"; the target-only configured-tool case is tested (`test/i15.rs:937-948`), while the direct store-config-substitution case is not separately asserted (also acknowledged as a remaining evidence note). (c) When `script` is unavailable, the PTY tests print an explicit `SKIP ...` marker and return early; the Cargo harness still reports them as `ok`, whereas `proof.md:24` says "unavailable recorded skipped, never passed". On this host `script` was available and all three PTY tests executed and passed; the residual issue is wording/machine-readable skip classification on hosts without `script`.
- **Impact:** Evidence wording can overstate coverage on another host; no defect was found in the exercised Linux behavior. Recommend narrowing proof wording or adding a real skip/record mechanism if accepted.

## Recheck of round-1 findings

| Round-1 finding | Status on corrected snapshot | Evidence |
| --- | --- | --- |
| **R-B1** edited non-SKILL file in linked real copy lost | **Resolved** | `src/compat/integrations/skills.rs:200-259` (`link_spot`) now checks every expected file, rejects link/non-regular/unreadable expected paths as `User`, and only returns `Released` when differing files are released-generated and no user signal exists; missing expected files refresh as documented. Independent probes `/tmp/opencode/i15-review02/probes.py` confirmed edited reference + extra preserved, symlinked expected file/parent preserved with outside target unchanged, and missing reference refreshes copy to link; `test/i15.rs:435-517` exercises edited reference, missing, directory and unreadable expected files. |
| **R-B2** update interactive scope save escaped/replaced symlinked config paths | **Resolved** | `src/compat/integrations/scope_config.rs:62-117` adds component-wise `guard_scope_path` (no symlink ancestors/leaf, regular leaf when present, canonical project containment) used by `saved_project_scope` (`249-266`), `remember_project_skills` (`707-768`), and both atomic writers (`284-391`), with temp canonical containment. Init keeps hard preflight `unsafe_path` via `guard_managed_file` (`init.rs:85-95`, `847-896`). Independent PTY probes confirmed symlinked `openspec` dir, config.yaml symlink, config.yml symlink and dangling symlink all return nonfatal two-line guidance, leave project/outside trees unchanged, create no temp files and do not replace symlinks; normal save through a symlinked project-root alias still works; `test/i15.rs:1040-1143` covers dir/leaf/dangling. |
| **R-B3** router lost for non-empty custom profiles without mapped workflows | **Resolved** | `src/compat/integrations/skills.rs:73-94` derives router inclusion from non-empty effective workflows: `["router"]` and unknown-only lists yield the router; only empty workflows yield no skills. Independent probes confirmed init for `["router"]`, `["unknown"]`, `["router","explore"]` installs the router plus mapped skills and linked router copies; update to `[]` removes both shared and linked skill dirs; `test/i15.rs:253-374` covers these cases. |
| **R-N1** init allowed directory at `openspec/config.yaml` | **Resolved** | `init.rs:85-95`, `1011-1012`, `851-896` add `guard_managed_file` rejecting symlink/non-regular leaf with hard `unsafe_path` before tools/skills. Independent probes confirmed directories at both `config.yaml` and `config.yml` exit 1 with no `.agents`/`.claude` created and directory contents preserved; `test/i15.rs:854-880` covers `config.yaml`. |
| **R-N2** adding second binary broke documented `cargo run --locked -- --help` | **Resolved** | `Cargo.toml:5-16` adds `default-run = "pentapro"`; `cargo run --locked -- --help` exited 0 and printed the native help via isolated target; `README.md:27` documents both binaries/install. |
| **R-N3** test/evidence coverage gaps | **Resolved for actionable items; residual notes in N2** | Added fake-sibling shim stdin/argv/stdout/stderr/exit test (`test/i15.rs:211-249`), router-only/unknown-only/update-to-empty, edited-reference/missing/non-regular/unreadable linked copies, symlink update-save refusals, init directory config, legacy exact allowlists, AGENTS/inline-marker consent, control-character doctor fixture, next-line `NULL` add/extract, and explicit PTY SKIP markers. Group/full update-target-vs-store predicate coverage and PTY skip wording remain noted in N2. |
| **V-B1** overbroad legacy file patterns deleted user files | **Resolved** | `src/compat/integrations/legacy.rs:63-191` mirrors pinned 2.4.1 `LEGACY_SLASH_COMMAND_PATHS`: exact allowlists for `.clinerules` root (3 names), `.qwen/commands` markdown (3 names), `.kilocode/workflows` (12 `opsx-<workflow>.md` + 3 `openspec-*` names); glob patterns remain globs; all directory patterns match oracle. Independent full pattern matrix (`/tmp/opencode/i15-review02/legacy_matrix.py`) across every positive exact/glob path, 19 negative user filenames, mixed force/init/update behavior produced identical remaining file sets to the pinned oracle for Engine and oracle; negative-only dry-run `asks:false` for both, positive-only `asks:true` + `legacy-artifacts` for both. `test/i15.rs:1430-1506` exercises the round-1 probe names and exact matches. |

## Verified items / evidence

- **Correction-source inspection:** read all correction files and callers (`skills.rs`, `scope_config.rs`, `legacy.rs`, `init.rs`, `update.rs`, `preset_edit.rs`, `presets.rs`, `plan.rs`, `Cargo.toml`, `test/i15.rs`, `test/integrations.rs`, `test/i14.rs`, `test/differential.py`, README, contract pillars, matrix, ledger, implementation evidence). Checked changed `skill_files_drift` semantics: it checks all expected files in every existing shared/linked root while skipping nonexistent non-directory roots; current-extra preservation, missing-link detection, broken-parent failure classification and drift reporting behave as documented in probes/tests; no regression found. Checked `guard_scope_path` integration with `saved_project_scope`/prompt predicate and canonical project roots; no outside reads/writes or symlink replacement found.
- **V-B1 all-pattern oracle matrix:** positive/negative/mixed `update --force` remaining sets matched the pinned oracle exactly; negative-only dry-run `asks:false`/no notes for both Engine and oracle; positive-only `asks:true` with `legacy-artifacts` for both. Run against Engine binary SHA-256 `559f6a9a5cb4be5359a391c7537215462daa17c1f193442fe9a26f6d58f057fe` and pinned oracle.
- **Independent probes (`/tmp/opencode/i15-review02/probes.py`, `preset_edges.py`):** all R-B1/R-B2/R-B3/N1 probes passed (edited/symlinked linked copies; symlinked `openspec`/config leaves/dangling/config.yml with unchanged trees/outside targets; project-root symlink normal save; router-only/unknown-only/shrink; config leaf directories); next-line `NULL`/comment/uppercase preset edge probes matched oracle acceptance/rejection. No source edits.
- **Commands actually run on this snapshot (isolated `CARGO_TARGET_DIR=/tmp/opencode/i15-review02/target`, `TMPDIR=/tmp/opencode/i15-review02/tmp`):**
  - `python3 skills/software-factory/scripts/run_state.py snapshot --project .` / `scope --project .` — source `46917911…`, change `a5ed0e82…`, all `9cbcbdb…`, HEAD `ea6fdfcf…`; rechecked after probes, unchanged.
  - `cargo fmt --all --check` — exit 0.
  - `cargo test --locked` — exit 0; 26 test groups, **802 passed, 0 failed** (includes `test/i15.rs` 23 passed; PTY tests executed with `script` present).
  - `cargo run --locked -- --help` (isolated target) — exit 0 (verifies `default-run`).
  - `PYTHONDONTWRITEBYTECODE=1 python3 test/differential.py /tmp/opencode/i15-review02/target/debug/pentapro /tmp/opencode/i14-verify07/oracle-src/bin/openspec.js "$(command -v node)"` — exit 0; **322 PASS, 25 NORMALIZE, 0 FAIL**; log `/tmp/opencode/i15-review02/differential.log`; identity matched pinned commit/CLI SHA above.
  - `python3 /tmp/opencode/i15-review02/legacy_matrix.py` — exit 0, failures 0 (all legacy positive/negative/mixed force + asks comparisons match oracle).
  - `python3 /tmp/opencode/i15-review02/probes.py` — exit 0, failures 0; `python3 /tmp/opencode/i15-review02/preset_edges.py` — oracle-compatible results.
- **Not independently rerun in this focused pass (inherited implementation evidence; verifier expected to cover):** `cargo clippy --locked --all-targets -- -D warnings`, Windows-target clippy/check, `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`, `bash scripts/verify.sh`, acceptance merge/matrix simulation. No native Windows/macOS runtime is claimed.
- **Read-only status:** `git status --porcelain` remained at the initial 33 entries before this report (source/contract/run files only); all generated files/probes are under `/tmp/opencode/i15-review02`; no index/commit/run-record/event edits. `Cargo.lock` unchanged; no new dependency/network/Option B surface observed.

## Exercised snapshots

- **Source:** `46917911c250c0d3e6bc60706e544cd18305e60b3ecbda12cbe2c2dba4809443`
- **Change:** `a5ed0e8223e39d1777c718f3378df3f839c86f21b39bf3ed5057aac5214991dc`
- **All (excluding run metadata):** `9cbcbdbeeabb4b5bd430bee6fa5a4f2e4214dacdf2d1f2cd42a024298a2a5a5a`
- HEAD `ea6fdfcf5c6f72410113a064bc4d387e911399de`; report excluded from scope hashes as run metadata.

## PDSA summary and lesson candidate

- **Plan:** Focused re-review of the single correction batch against the accepted I15 contract, oracle allowlists and repository policy; verify snapshot/oracle identity; run targeted gates/probes beyond the author's tests; keep source/index/run-record read-only.
- **Do:** Inspected correction sources, callers, tests, evidence and contract bookkeeping; ran fmt, full Rust suite (802 passed), default-run check, full differential harness (322 PASS/25 NORMALIZE/0 FAIL), full legacy allowlist Engine-vs-oracle matrix, and independent R-B1/R-B2/R-B3/N1/preset probes under `/tmp/opencode/i15-review02`; rechecked snapshot hashes.
- **Study:** Round-1 blockers and actionable notes are resolved with direct code/test/probe evidence; no blocking regression found in changed `skill_files_drift`/scope-containment/router/legacy paths. Residuals are non-blocking documentation/bookkeeping staleness and coverage/wording limits (N1-N2).
- **Act:** No source correction performed (read-only role). Findings delivered as one batch; no fix/recheck loop needed; two-attempt correction bound not approached (reviewer made none). Orchestrator owns lesson persistence and run-record/event updates.

### Lesson candidate (English; persistence pending orchestrator)

- **Title:** Re-derive allowlists and boundary guards from the pinned oracle and test every entry point, not only the reported reproducer.
- **Context:** `engine-i15-replacement`, review `i15-review-02`, source snapshot `46917911…`, baseline `ea6fdfcf…`; corrections after R-B1..R-B3/V-B1.
- **Evidence:** `review-i15-01.md`, `verify-i15-01.md`, `review-i15-02.md`; probes `/tmp/opencode/i15-review02/{probes.py,legacy_matrix.py,preset_edges.py}`, logs `gates.log`/`differential.log`; source `skills.rs:200-259`, `scope_config.rs:62-117`, `legacy.rs:63-191`, `init.rs:847-896`, `preset_edit.rs:933-969`.
- **Cause/confidence:** High confidence, confirmed by code trace and executed probes. The initial implementation re-implemented shared invariants at second call sites and approximated exact filename allowlists with broad prefix/suffix globs; canonical tests covered only edited `SKILL.md`, non-symlinked configs, mapped custom workflows and user custom filenames, so the regressions passed every gate.
- **Correction/result:** Consolidated batch centralized scope-save containment, checked all expected linked-copy files, derived router from non-empty workflows, matched all oracle legacy patterns exactly, added file-leaf guard and adversarial tests. Re-review confirmed all 23 `test/i15.rs` tests, 802 total tests, 322 differential cases, full legacy oracle matrix and independent probes pass; no blocking findings.
- **Proposed prevention/applicability/next check:** For parity/safety corrections, mechanically compare allowlist tables against the pinned oracle with positive/negative filename matrices, exercise every entry point (init hard guard, update interactive/noninteractive/dry-run, shared/linked copies), assert outside target/tree/symlink immutability and temp cleanup, and keep proof coverage wording tied to assertions actually present. Applies to this repository's skill/config/legacy workflows; limits: Linux runner only, native Windows/macOS execution and inherited clippy/verify/parity gates not rerun here.
