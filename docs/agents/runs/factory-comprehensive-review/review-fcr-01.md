# Implementation review `fcr-review-01` — CHANGES REQUESTED

**Verdict: CHANGES REQUESTED** — 2 blocking, 5 non-blocking findings.

**Invocation / context**
- Invocation `fcr-review-01`, task `FCR-T3-REVIEW` attempt 1, run `factory-comprehensive-review`, record v5, state `VERIFY`.
- Context: **fresh assignment** (new session; distinct from `fcr-spec`/`fcr-verify-01`). Observed agent/session ID: `ses_d57ef776cffeHEWKGp8ZAFbo3v` (`OPENCODE_SESSION_ID` and `fcr-review-01-dispatched`); supplied model `opencode-go/deepseek-v4.1-flash`; requested effort/usage unavailable.
- Read-only; no project files or Git index edited.

**Tested snapshot (`pro5 run scope --project . --run-id factory-comprehensive-review --json`)**
- source `bfcb89a9b55476644e63aabb1c629dbfe7fb0b1336839bd1f0a88b1054443115`
- change `910ee81cb57fa22d70584471aff88c778e8842005e84e879938e46162fa6f9b3`
- all `d8441cffb2c59c048af01e5e65074ca9d2aada89ccb7943bf68dae6584880ff6`
- HEAD `994f8193f99c7cd895928e54e83690b639acbc10`
- Contract hashes: change `f6d50034…`, product `d4d6a111…`, project `4fda9fbd…`, production `3802eda3…`, proof `b8d5bc07…`, process `1afa1432…`.

## Findings

- **FCR-REV-01 — Blocking, P2 — `.editorconfig` no longer sets space indentation for Python.**
  - Locations: `.editorconfig:12-20`; `scripts/tests/test_instruction_ownership.py:511-512`; `pentapro/changes/factory-comprehensive-review/product.md:7`.
  - Trigger/evidence: `py` was removed from the `indent_style = space` glob, and the new `[*.py]` section sets only `indent_size = 4`; no `indent_style` applies to Python now. The requirement is “Python 4-space indent”—the regression removes the explicit space style. The focused test only checks the substring `[*.py]\nindent_size = 4`, so it stays green.
  - Correction: add `indent_style = space` to `[*.py]` (or retain Python in the space-style section) and assert both settings in the test.
- **FCR-REV-02 — Blocking, P2 — `test_perf.py` does not assert the required 800-artifact corpus.**
  - Locations: `scripts/tests/test_perf.py:28-43`; `scripts/engine/perf.py:152-199,371`; `product.md:10`; `proof.md:10`.
  - Trigger/evidence: FCR-S4 states “perf test asserts 800 artifacts,” and proof.md claims `test_perf.py` checks 800 artifacts. The test calls `write_corpus(..., changes=2)` and asserts `len(changes) * 8` (=16); it never asserts 800 or the default `changes=100`. The default corpus does currently create 800 artifacts, but mutating `perf.py:371` to `changes=50` would pass every test while README/parity text still says 800 artifacts.
  - Correction: assert the default corpus produces 800 artifacts (call defaults or assert default 100×8 explicitly) in addition to per-change artifact count.
- **FCR-REV-03 — Non-blocking, P2 — Parent-symlink `--templates` contract mismatch.**
  - Locations: `product.md:10`, `production.md:7`, `project.md:16`; `src/profile_check.rs:1173-1187`; `test/factory_primitives.rs:1080-1144`.
  - Trigger/evidence: With `--templates <symlinked-parent>/templates`, `target/debug/pro5 1.1.2` exits 2 with raw JSON `status: invalid` / reason “template directory must be a real directory without symlink parents.” Product/production say parent-symlink paths “remain refused by existing per-profile safety checks” (which previously yields profile-level invalid / exit 1). `project.md` permits tested equivalent early failure, and the new test codifies exit 2, so the contract wording is internally inconsistent rather than behavior being unsafe. Reconcile product/production acceptance wording with the chosen early check (or restore the prior profile-level path if exact behavior is required).
- **FCR-REV-04 — Non-blocking, P3 — Active `change.md` lifecycle/status is stale.**
  - Locations: `pentapro/changes/factory-comprehensive-review/change.md:3,18,20` vs `process.md:7,11-13`; `docs/agents/runs/factory-comprehensive-review/run.json` `fcr-spec` gate/task T3; `spec-review-fcr-02.md:5`.
  - Trigger/evidence: `change.md` still says `Draft; ... awaiting delta fcr-spec-02 review`, Lifecycle ends at “awaiting delta fcr-spec-02,” and Next action says “request delta specification review,” while `run.json` records `fcr-spec` passed, T2 done, T3 running, and process.md says implementation complete. Current contract hashes also differ from the hashes captured in `spec-review-fcr-02`; run.json discloses editorial updates, but the stale status contradicts that bookkeeping claim. Update `change.md` status/lifecycle/next action before T4 archival and keep the editorial contract-hash disclosure accurate.
- **FCR-REV-05 — Non-blocking, P3 — Single-token non-SPDX license misclassified as CycloneDX id.**
  - Locations: `scripts/engine/release_manifest.py:91-104`; `scripts/tests/test_release_manifest.py:95-113`.
  - Trigger/evidence: `cyclonedx_license("Proprietary")` returns `{"license":{"id":"Proprietary"}}`; it is not a valid SPDX id and violates the fallback contract for non-SPDX text. The test only exercises a multi-word non-SPDX value (`"Custom License"`). The actual current dependency scan produced only valid SPDX shapes (MIT/Apache-2.0/Unlicense/Zlib etc.), so current output is unaffected.
  - Correction: validate single-token values against a SPDX identifier allowlist/check and fall back to `{"license":{"name":...}}` for unrecognized text; add a regression case.
- **FCR-REV-06 — Non-blocking, P3 — Root-package exclusion test does not cover `main()` wiring.**
  - Locations: `scripts/tests/test_release_manifest.py:115-125`; `scripts/engine/release_manifest.py:233-240`.
  - Trigger/evidence: The test passes `exclude_id="root-id"` directly to `packages()`; it never exercises `main()`’s root lookup/exclusion call. Reverting `rows = packages(metadata)` would leave all tests green while root `pro5` returns to dependency inventory/SBOM/notices. My actual `release_manifest.py` probe confirms current output correctly excludes root `pro5` (85 dependencies/SBOM components; app metadata `pro5 1.1.2` retained; no `| pro5 |` notice).
  - Correction: add a test that exercises `main()` or a testable root-resolution helper and fails if root exclusion is removed.
- **FCR-REV-07 — Non-blocking, P3 — Setup `SKILL.md` entrypoint lacks explicit setup-only scaffold restriction.**
  - Locations: `skills/setup-pentapro/SKILL.md:20`; compare `skills/setup-pentapro/references/factory-setup.md:7`, `references/repository-setup.md:37`, `product.md:8`.
  - Trigger/evidence: Product FCR-S2 names `SKILL.md` among the setup docs that specify only-missing `pentapro/changes/` + `archive/` directories and no pillar/README scaffolds without explicit specification initialization. `SKILL.md` says “Prepare the native ... directories ... following factory setup” but does not itself state the missing-only/no-pillar/authorized-`pro5 init` restriction; the linked reference does. Add the concise restriction to the entrypoint and test it.

## Checks and coverage

- Full diff inspected: 105 tracked modified files plus untracked `pentapro/changes/factory-comprehensive-review/` and `docs/agents/runs/factory-comprehensive-review/`; frozen archive/run records and existing run reports unchanged; local ignored mirrors match canonical (`diff -qr skills .agents/skills` empty; `.agents/plugin` matches).
- Passed locally:
  - `pro5 run status`, `run check`, `run check-records`, `validate factory-comprehensive-review --json` (snapshot current, no blockers/stale gates, active 0 findings; pending T3–T5 expected).
  - `bash scripts/verify.sh` reached all stages successfully (observed 1226 Markdown / 3220 links / 27 version checks / 0 issues; 59 inventory; 20 eval cases; 261 Python tests OK / 14 skipped; Node 27+4; host check; whitespace checks).
  - `cargo test --locked` exit 0; `cargo fmt --all --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0.
  - Targeted Python suites 90 tests OK / 11 skipped (release manifest/distribution, perf, capability matrix, instruction ownership, setup templates, factory agents, package release).
  - `package_plugin.py --check`, `validate_collection.py`, `package_release.py --check-tag v1.1.2`, `pro5 lessons check --strict` (23 entries / 0 findings), `git diff --check` and untracked whitespace scan.
  - `target/debug/pro5 1.1.2` probes: metrics rejected all four invalid combinations and accepted valid unknown/null/none + reported/partial + short timestamp; audit duration numeric 60.5s with nanoseconds, `unknown` for unparseable timestamp and missing dispatch, `skillUsage` `"unknown"` despite event `skill`; host check missing/file/symlink-directory/parent-symlink exit 2 raw JSON.
  - Real `release_manifest.py` build probe: manifest artifacts match bytes, manifest excluded from own artifacts, `SHA256SUMS` covers every file including manifest, stable repository URL, root `pro5` absent from third-party outputs.
  - `pro5 host check --templates skills/setup-pentapro/assets/agents --json`: 18/18 current with three OpenCode metadata customizations preserved.
- Limits: local Linux x86_64 only; I did not run PENTAPRO_PARITY_STRICT parity, Windows cross-target check/clippy, hosted CI, remote/install/release actions, native macOS/Windows runtime, or model/host trials. Installed `~/.local/bin/pro5` remains 1.1.1 as expected for T5; new-behavior probes used `target/debug/pro5` 1.1.2. The original contract bytes behind `spec-review-fcr-02` hashes are untracked/unavailable for a diff; only the disclosed editorial edits and current hashes were checkable.

## PDSA summary
- **Plan:** Review all changed/untracked implementation work against FCR-R1..R4, contracts, tests, release tooling, Pro5 behavior and version/docs sync.
- **Do:** Inspected the complete diff and new files; ran collection, Rust, Python and Pro5 CLI probes; verified frozen-record and mirror boundaries.
- **Study:** Core runtime/release/version/template corrections work and local gates pass; found the two blocking config/test evidence gaps and contract/doc/test edge gaps above.
- **Act:** Return CHANGES REQUESTED with one-batch correction directions; no edits made.

## Lesson candidate (pending orchestrator)
When relocating a glob into a dedicated config section or documenting a generated corpus size, assert effective inherited settings and default totals—not only substrings or proportional formulas on reduced fixtures. Confirmed in this review: `.editorconfig` lost `indent_style=space` while the test stayed green, and `test_perf.py` checked `len(changes)*8` on 2 changes instead of the documented 800-artifact default. Prevention: add assertions for inherited config keys and default/actual generated totals; limits: this addresses config/fixture drift, not model/host behavior.
