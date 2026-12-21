# Delta verification `fdf-verify-02`

- Invocation: `fdf-verify-02`; run: `factory-determinism-followup`; record `docs/agents/runs/factory-determinism-followup/run.json` v6; input snapshot source `eda0b8c5ca656eafe3ba6c9ecc5820c08f82b4bb4389e6037c3b341332814c51`.
- Reviewed/tested snapshot: HEAD `6343159e895b201deda7b6661181b56ab41f5156`; `pro5 run scope --project . --json`: all `53bf1cb20f4d0d5197ed60f22746d1545bf55102d9753803f125d70cf04591a3`, source `eda0b8c5ca656eafe3ba6c9ecc5820c08f82b4bb4389e6037c3b341332814c51`, change `f16c20bb7f10f25dea2bb505cebeb7960e5ac35e8ff4ca41d528e95fb263f0c9`.
- Contract hashes: `change.md 345952d6…`, `process.md b541ce46…`, `product.md 6eeb5ac7…`, `production.md 277f3211…`, `project.md 1e768039…`, `proof.md f4efe9b8…`; dispositions `22dc6e6a…`.
- Environment: Linux x86_64 Ubuntu kernel 6.8.0, Rust/Cargo `1.100.1`, Python `3.12.6`, Node `v26.15.1`, installed `pro5 1.1.0`/`openspec 2.4.1`. Windows evidence is cross-target compile/clippy only.
- Verdict: **PASS — no blocking findings.** F-01..F-06 are substantively corrected with reproducible local evidence. Three non-blocking evidence/wording precision notes remain.
- Scope: updated `proof.md`/`change.md`/`process.md`, prior verify/review reports, correction diff (`src/audit.rs`, `test/compat.rs`, `scripts/package_plugin.py`, installer/package tests, README/skill wording, lessons, baseline line), mirrors and local binaries. Only this report was created; no source, test, contract, run record/event, lesson or mirror file was edited. Snapshot was unchanged before/after this report.

## F-01..F-06 resolution checks

| Finding | Verdict | Independent evidence |
| --- | --- | --- |
| F-01 `package_plugin.py` intent-to-add refusal | **Resolved** | `scripts/package_plugin.py` checks `git ls-files --others --exclude-standard -z` plus `git diff --name-only --diff-filter=A -z` for skill-package paths and raises before output creation; `test_refuses_intent_to_add_skill_input_until_staged` passed (refusal before output, then staged inclusion). Manual isolated clone probe with `git add -N skills/git-ship/ita-probe.md` returned refusal naming intent-to-add with no output directory. README and plugin-distribution docs state intent-to-add refusal. |
| F-02 strengthened audit tests | **Resolved** | `test/compat.rs` now seeds the actual joined traversal target (`docs/agents/outside-run`), uses matching stored/requested IDs for symlinked run/record/events/metrics fixtures, asserts specific guard refusal messages, adds non-directory runs root, non-regular events, symlinked intermediate `docs`/`agents`, empty-stdout/no-secret assertions; focused `compat audit` 2/2 passed; full compat 49 passed. |
| F-03 ENOTDIR walk-up regression | **Resolved** | `src/audit.rs` treats `NotFound | NotADirectory` on ancestor `docs/agents/runs` probes as absent while still refusing an explicit unsafe/non-directory target; regression test nested/project blocked by regular `docs` file passed; manual installed-binary probe from nested directory returned exit 0 with `runId r1`, state VERIFY. |
| F-04 conflicting-base-PATH installer precedence | **Resolved** | `run_installer` applies `env` before PATH composition (`path_prefix` → `host_bin` → base PATH); new `test_default_host_stubs_override_conflicting_base_path` passes full installer flow with conflicting Darwin/aarch64/failing-getconf base PATH; existing explicit refusal override tests still pass; full installer suite passed. |
| F-05 policy wording harmonization | **Resolved for cited locations** | `retrospective.md` uses standard-route/recorded-fallback wording; `penta-pro/evals/scenarios.md` requires standard Pro5 use when compatible; README active runtime/prototype/receipt paragraphs removed unqualified optional claims; mirrors match updated skills. One heading residual is noted below. |
| F-06 record sync and operations baseline restore | **Resolved** | `change.md` test summary and next action updated; `pentapro/production/operations.md` has no diff and reads current bundle `3.8.2` pending consolidation; `proof.md`/`process.md` describe correction batch and updated evidence; run record v6 snapshot matches. |

## Criterion regression status

| Criterion | Status |
| --- | --- |
| FDF-R1 / FDF-S1 audit containment | **Pass** — strengthened tests + manual ENOTDIR walk-up; POSIX runtime only. |
| FDF-R2 / FDF-S2 i15 reliability | **Pass** — full suite and one targeted i15 run 24/24 passed (10× repeated evidence from prior verification unchanged; `test/i15.rs` unchanged in delta). |
| FDF-R3 / FDF-S3 help/README | **Pass** — `cli_robustness` 12/12, release distribution 5/5, README tokens pass; proof token-wording note below. |
| FDF-R4 / FDF-S4 packaging/inventory/installer | **Pass** — package plugin 15 tests OK (1 optional skip) including intent-to-add; installer 23 tests OK incl. conflicting-base-PATH; inventory 9 tests OK; focused combined suites pass. |
| FDF-R5 / FDF-S5 standard route policy | **Pass** — ownership (3) + factory agents (10) pass; retrospective/penta-pro/README harmonized; validator 0 issues. |
| FDF-R6 / FDF-S6 evidence/closure/refresh/delivery | **Pass for local/evidence scope; downstream pending** — lessons LL-065..LL-068 valid; mirrors identical; fresh release build hash equality; host check current; archive/consolidation/shipper publication/receipt closeout remain pending. |

## Commands executed and results

| Command | Result |
| --- | --- |
| `pro5 run scope --project . --json` | Matches supplied all/source/change snapshots; unchanged after checks/report. |
| `pro5 run check --project . --run-id factory-determinism-followup --json` | Exit 0. |
| `cargo fmt --all --check` | Exit 0. |
| `cargo clippy --locked --all-targets -- -D warnings` | Exit 0. |
| `cargo test --locked` | 33 groups, **1166 passed**, 0 failed/ignored. |
| `cargo test --locked --test compat audit` | 2/2 passed. |
| `cargo test --locked --test i15` | 24/24 passed. |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | 10/10 passed. |
| `cargo check --locked --tests --target x86_64-pc-windows-msvc` | Exit 0. |
| `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | Exit 0. |
| `bash scripts/verify.sh` | Exit 0: **1120 Markdown / 2999 links/anchors / 27 versions / 0 issues**, 55 inventory, 20 eval cases, **241 Python OK / 14 skipped**, Node 27+4, whitespace clean. |
| Focused Python suites (`test_package_plugin`, `test_install_sh`, `test_release_distribution`, `test_check_script_inventory`, `test_instruction_ownership`, `test_factory_agents`) | 65 tests OK, 1 optional Codex skip. |
| `pro5 lessons check --lessons docs/agents/lessons-learned.md --json` | Exit 0; 68 entries; `LL-065`..`LL-068` missing/invalid = `[]`; 99 pre-existing legacy findings unchanged. |
| `pro5 host check --project . --templates skills/setup-pentapro/assets/agents --json` | 18/18 `current`, three OpenCode `metadata_customized` (implementer/verifier/shipper). |
| `python3 scripts/package_plugin.py --check` | `PentaPRO plugin metadata checked`. |
| `python3 scripts/validate_collection.py` | 1120 Markdown / 2999 links / 27 versions / 0 issues. |
| `python3 scripts/check_script_inventory.py` | `OK: 55 in-scope files classified`. |
| `git diff --check` | Exit 0. |
| Manual F-01 probe (isolated clone + `git add -N`) | Refused with intent-to-add message, output not created. |
| Manual F-03 probe (installed binary, nested dir with regular `docs` file) | Exit 0, `runId r1`, state VERIFY. |
| Fresh `CARGO_TARGET_DIR=/tmp/opencode/fresh-pro5-target-v2 cargo build --release --locked --bins` | Exit 0; `pro5 299c1a93f7e2e30a1b025a4107ac51fde181c3ef56e24671864f7b499c28a681`, `openspec f3ab226f9bcbf313501ac10ee2d582dc05493aaaf490886f057fd98bd53058fe`; exact equality with `~/.local/bin` and `target/release`; versions `pro5 1.1.0`, `openspec 2.4.1`. |
| Mirrors/metadata | `.agents/skills == skills`; `.agents/plugin == plugin`; `.opencode/agents` keeps exactly three `model: opencode-go/deepseek-v4.1-flash#high` lines; `.crates.toml`/`.crates2.json` hashes unchanged `8a711d81…`/`ca72f7db…`; historical archived changes and existing run records/events untouched. |

## Findings

### Blocking

None.

### Non-blocking

1. **N-01 — Proof claims a README token assertion not present in the test.** `proof.md:9` says `test_release_distribution.py::test_readme_onboarding_and_distribution_notes` asserts "tracked/staged index export + intent-to-add refusal", but the test token list asserts only the tracked/staged phrase and the generic untracked-refusal phrase; the `intent-to-add` phrase is present in README/plugin-distribution docs and behavior is covered by `test_package_plugin.py` plus the manual probe. Add the token or narrow the proof claim.
2. **N-02 — Minor active-record wording sync.** `process.md` final "Next action" still says dispatch the initial independent verifier/reviewer on the fixed snapshot, while the current state is targeted re-verification/re-review after F-01..F-06 (matching `run.json` and `change.md`). Also `change.md` FDF-R1 says it rejects "non-directory ... intermediate components", while `src/audit.rs` intentionally skips ENOTDIR intermediate candidates during ancestor walk-up and rejects actual selected unsafe roots; clarify "skip during walk-up; refuse selected targets" if desired.
3. **N-03 — README heading remains unqualifiedly optional.** README TOC/section headings still read "Optional maintenance helpers" (`README.md:314,1184`) despite the `receipt exec` paragraph now stating the standard route when available; rename heading for consistency.

## Coverage gaps and limits

- Windows-target check/clippy only; Windows audit runtime and native macOS/Windows runtime remain unverified. Hosted CI on the future commit is not yet observed.
- No live host/model behavioral trial, token/request benchmark, pinned-oracle differential replay or publication/closeout evidence in this delta.
- Consolidation, archive, shipper commit/push, exact remote verification and bounded receipt-only closeout remain pending after acceptance.
- Prior disclosed `fdf-spec` gate provenance remains: gate snapshot now equals current change `f16c20bb…` while `spec-review-fdf-02.md` reviewed `a897d083…`; the run-record reason explicitly records post-spec change-scope synchronization and relies on verification/re-review of the final snapshot.

## PDSA summary

- **Plan:** Independently verify F-01..F-06 corrections against exact prior finding triggers, source/tests/docs and fresh local gates without changing project state except this report.
- **Do/Study:** All six corrections hold with meaningful tests and manual probes; full Cargo/parity/Windows-target/verify/collection checks passed; fresh release build and installed hashes match; only three non-blocking evidence/wording precision gaps remain. Snapshot unchanged before/after.
- **Act:** Return PASS with non-blocking notes; no implementation correction required.

Lesson candidate (English; persistence pending): When a proof row claims a test asserts a documentation token, mechanically grep the named test for that exact token before accepting the mapping; document and assertion updates should land in the same correction batch. Evidence: `proof.md:9` vs `test_release_distribution.py` token list (N-01), with behavior separately covered by `test_package_plugin.py`; confidence confirmed; limit: evidence hygiene only, not runtime behavior.
