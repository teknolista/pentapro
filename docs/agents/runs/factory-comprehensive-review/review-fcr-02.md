# Delta review `fcr-review-02` — CHANGES REQUESTED

**Verdict: CHANGES REQUESTED** — 1 blocking, 2 non-blocking new findings; all `fcr-review-01` findings REV-01..07 are substantively resolved (REV-04 has a residual bookkeeping note).

**Invocation / context**
- Invocation `fcr-review-02`, task `FCR-T3-REVIEW` attempt 2, run `factory-comprehensive-review`, record v6, state `VERIFY`.
- Context: **continued-session delta** (same session as `fcr-review-01`; not fresh). Observed agent/session ID: `ses_d57ef776cffeHEWKGp8ZAFbo3v`. Read-only; no files edited.

**Tested snapshot (`pro5 run scope --project . --run-id factory-comprehensive-review --json`)**
- source `c7f39c5d24f5ad38feab1a393b24c8466b70efeb943b2c543463089edb09ecd9`
- change `e6fe5a6dc8504b56f29573514cc856cf56a989cf4dc22d943cf3e0fb98a218aa`
- all `70fbf6133c19453f4b856f3ed7379ff6b9521afae7e8aa0f62a92d2bc465e320`
- HEAD `994f8193f99c7cd895928e54e83690b639acbc10`
- Contract hashes: change `4afbc184…`, product `b7720705…`, project `10f5ac91…`, production `cce20960…`, proof `cb62ba68…`, process `1afa1432…`.

## New delta findings

- **FCR-REV-08 — Blocking, P2 — Corrected canonical setup skill/eval files were not propagated to the local `.agents/skills` mirror.**
  - Locations: `.agents/skills/setup-pentapro/SKILL.md` vs `skills/setup-pentapro/SKILL.md`; `.agents/skills/setup-pentapro/evals/scenarios.md` vs `skills/setup-pentapro/evals/scenarios.md`; claimed refreshed state in `pentapro/changes/factory-comprehensive-review/production.md` (“Ignored local mirrors … refreshed from canonical sources”) and `product.md:8`.
  - Trigger/evidence: `diff -qr skills .agents/skills` currently reports exactly those two files differ: the mirror still has the old setup wording and omits the new Greenfield session-model/effort wording. The files are ignored (`.gitignore:269`), so Git status/tests do not catch it. This is a regression from the correction batch and leaves the locally installed setup skill stale relative to canonical source. `pro5 host check` still reports 18/18 current with 3 metadata customizations because it checks agent profiles, not skill content.
  - Correction: refresh `.agents/skills` from `skills` (preserving the three local OpenCode model overrides), then verify `diff -qr skills .agents/skills` is empty and rerun `pro5 host check`.

- **FCR-REV-09 — Non-blocking, P3 — `process.md` remains stale after the first verification/review round.**
  - Locations: `pentapro/changes/factory-comprehensive-review/process.md:7,28`; compare updated `change.md:3,18,20` and `run.json` T3 evidence.
  - Trigger/evidence: `process.md` still says “preparing independent verification and fresh implementation review” and next action “dispatch independent verifier and fresh reviewer on implementation snapshot; correct findings…” while `run.json`/`change.md` state `fcr-verify-01`/`fcr-review-01` completed, corrections applied, and delta verification/review awaits. Update phase/next-action text before closure/archive.

- **FCR-REV-10 — Non-blocking, P3 — The SPDX allowlist rejects valid SPDX identifiers/expressions not enumerated in it.**
  - Locations: `scripts/engine/release_manifest.py:91-166` (`SPDX_LICENSE_IDS`, `spdx_identifier`, `cyclonedx_license`); `scripts/tests/test_release_manifest.py:112-132`.
  - Trigger/evidence: direct probes of `cyclonedx_license` show `BSD-4-Clause`, `MIT-0`, `CC-BY-3.0`, `Apache-1.1` → `{"license":{"name":...}}`, and `MIT OR BSD-4-Clause` → `{"license":{"name":"MIT OR BSD-4-Clause"}}`, rather than `license.id` / `expression` required for simple SPDX identifiers and compound SPDX expressions. `LicenseRef-` (empty suffix) is accepted as an `id`. Actual current Pro5 dependency licenses all resolve correctly (verified by real `release_manifest.py` output: 85 dependencies, all invocation/output shapes valid), so current release artifacts are unaffected; this is a future-dependency/contract-precision gap.
  - Correction: use a complete/authoritative SPDX identifier list (or explicitly scope/document the accepted subset and validate expression operands/operator placement), and add representative valid-ID/expression cases plus an invalid `LicenseRef-` case.

## Resolution status of `fcr-review-01` findings

- **REV-01 — Resolved.** `.editorconfig:19-21` now sets `indent_style = space` and `indent_size = 4` under `[*.py]`; `test_instruction_ownership.py` asserts both and passed. No regression found.
- **REV-02 — Resolved.** `perf.py` defines corpus constants/`write_default_corpus`; `test_default_corpus_has_800_artifacts` asserts 100/100/100 defaults and literal 800 artifacts, while `test_corpus_shape` uses `CORPUS_ARTIFACTS_PER_CHANGE`. Tests passed; a change to default `changes` now fails the test.
- **REV-03 — Resolved.** `product.md`, `production.md`, `project.md` and `proof.md` consistently describe early rejection of missing/file/symlink-directory/symlink-parent template paths with raw JSON/exit 2; `test/factory_primitives.rs` covers the parent-symlink case. Contract wording now matches implementation.
- **REV-04 — Resolved (with FCR-REV-09 residual).** `change.md` status/lifecycle/next action updated after `fcr-spec-02`/implementation/`fcr-verify-01`/`fcr-review-01`; run record v6 discloses editorial/acceptance wording snapshot refresh and gate snapshot matches current contract hash `e6fe5a6d…`. `process.md` phase/next action remains stale.
- **REV-05 — Resolved for the requested non-SPDX cases.** `Proprietary`, `Proprietary OR MIT`, `Custom License`, `LicenseRef-Acme`, slash-normalized and parenthesized/WITH expressions behave as intended in tests and probes; remaining allowlist completeness issue is recorded as FCR-REV-10.
- **REV-06 — Resolved.** `provenance_rows` helper and `test_main_excludes_root_from_generated_artifacts` exercise `main()`; tests passed and the real manifest probe confirms 85 dependencies/SBOM components with root absent, `pro5` metadata retained, notices clean, manifest excluded from its artifact list, and `SHA256SUMS` covering manifest and all files.
- **REV-07 — Resolved in canonical source, not in mirror.** `skills/setup-pentapro/SKILL.md` now states only-missing `pentapro/changes/` + `archive/` directories with no pillar/README scaffolds unless specification initialization is authorized; Greenfield eval row includes session-model/effort inheritance and the test pins the SKILL phrase. The corresponding `.agents/skills` mirror is stale (FCR-REV-08).

## Checks and coverage

- **Passed locally**
  - `pro5 run status`, `pro5 run check`, `pro5 run check-records --run-id factory-comprehensive-review --json`, `pro5 validate factory-comprehensive-review --json`: snapshot current, no blockers/stale gates, active 0 findings, pending T3/T4/T5 expected.
  - `cargo test --locked`: exit 0 (33 test binaries, all `test result: ok`); `cargo fmt --all --check`: exit 0; `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
  - `cargo test --locked --test compat audit_report`: 4/4 passed, including first-terminal ordering and missing/unparseable/negative fallbacks.
  - `bash scripts/verify.sh`: exit 0; 1228 Markdown files / 3220 links/anchors / 27 version checks / 0 issues; 59 inventory files; 20 eval cases; 263 Python tests OK / 14 skipped; Node 27 + 4 passed; whitespace/host-check stages completed.
  - `target/debug/pro5 host check --project . --templates skills/setup-pentapro/assets/agents --json`: exit 0; 18 current, 3 OpenCode `metadata_customized`.
  - `target/debug/pro5 lessons check --strict`: exit 0; 23 entries, 0 findings.
  - Real `scripts/engine/release_manifest.py` run to `/tmp/opencode/rmprobe2`: exit 0; manifest artifacts match bytes, manifest excluded from own artifacts, `SHA256SUMS` covers every file including manifest, stable repository URL, 85 dependencies/SBOM components with root `pro5` absent, metadata component `pro5 1.1.2` retained, notices exclude root, actual dependency license shapes all valid.
  - Targeted Python suites for release manifest/instruction ownership/setup template passed; `git diff --check` exit 0; untracked contract/run files whitespace clean.
- **Regression/scope checks**
  - Frozen historical archive/report files unchanged; only tracked `docs/agents/runs/README.md` differs under `docs/agents/runs/`.
  - Ignored `.agents/plugin` matches `plugin/`; `.agents/skills` differs in the two corrected setup files (FCR-REV-08).
- **Limits**
  - Local Linux x86_64 only; I did not rerun `PENTAPRO_PARITY_STRICT` parity or Windows cross-target checks in this delta (verifier/T2 claims them); no hosted CI, remote/install/release actions, native macOS/Windows runtime, or model/host trials. Installed `~/.local/bin/pro5` remains 1.1.1 as expected for T5; new behavior verified via source/tests and `target/debug/pro5` 1.1.2.
  - `fcr-spec` gate snapshot now covers post-verification editorial/acceptance wording; run record v6 discloses this, but no new independent specification review was run on that wording.

## PDSA summary
- **Plan:** Verify the one-batch REV-01..07 corrections, inspect new diffs and claims, and run delta probes/tests for regressions.
- **Do:** Reviewed corrected files and reports; executed full Rust/Python/verify gates, host/lessons/check-records checks, real release_manifest generation, and mirror/frozen-file checks.
- **Study:** All seven prior findings are substantively addressed with passing targeted/full checks; found a missed local skill-mirror refresh plus low-severity process and SPDX-edge issues.
- **Act:** Return CHANGES REQUESTED with one-batch correction directions; no edits made.

## Lesson candidate (pending orchestrator)
After any correction to canonical shipped skill/template files, refresh and verify derived ignored local mirrors in the same batch—host-check coverage of agent profiles does not cover `.agents/skills` content. Confirmed here: `skills/setup-pentapro/{SKILL.md,evals/scenarios.md}` changed while `.agents/skills` retained old bytes and no test caught it. Prevention: add an explicit mirror-diff check to the correction/refresh procedure; limits: ignored mirrors are local derived state and are not part of committed evidence.
