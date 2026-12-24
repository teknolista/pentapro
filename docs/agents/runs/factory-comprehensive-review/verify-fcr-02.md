# Delta verification `fcr-verify-02` — PASS WITH NOTES

- **Context label:** **continued-session delta** (same session as `fcr-verify-01`); observed agent ID `ses_d57ef777effeSuLSHbhxVlGA8C` (matches `fcr-verify-02` dispatched event). No project files or Git index edited. Supplied model metadata `opencode-go` / `deepseek-v4.1-flash`; requested effort and host/usage observations unavailable.
- **Task/invocation:** `FCR-T3` attempt 2, invocation ID `fcr-verify-02`; run record `docs/agents/runs/factory-comprehensive-review/run.json`, version 6, state `VERIFY`, fingerprint `70fbf6133c19453f4b856f3ed7379ff6b9521afae7e8aa0f62a92d2bc465e320`, baseline/head `994f8193f99c7cd895928e54e83690b639acbc10`.
- **Exercised scope (`pro5 run scope --project . --json`):**
  - source `c7f39c5d24f5ad38feab1a393b24c8466b70efeb943b2c543463089edb09ecd9` (matches `fcr-verify-02` dispatch input snapshot)
  - change `e6fe5a6dc8504b56f29573514cc856cf56a989cf4dc22d943cf3e0fb98a218aa`
  - all `70fbf6133c19453f4b856f3ed7379ff6b9521afae7e8aa0f62a92d2bc465e320` (matches record snapshot)
  - head `994f8193f99c7cd895928e54e83690b639acbc10`
- **Environment:** Linux x86_64; Rust/Cargo 1.100.1, Python 3.12.6, Node v26.15.1; `target/debug/pro5` 1.1.2; `~/.local/bin/pro5` 1.1.1 and `openspec` 2.4.1 (expected pending T5). `run status`: no blockers/stale gates, pending `fcr-verify`/`fcr-review`/`fcr-accept`, expected.

## Finding resolution status

| Finding | Status | Evidence |
| --- | --- | --- |
| **FCR-V-B01** / **FCR-REV-02** — 800-artifact perf test | **RESOLVED** | `scripts/engine/perf.py` adds `CORPUS_SPECS=100`, `CORPUS_REQUIREMENTS_PER_SPEC=100`, `CORPUS_CHANGES=100`, `CORPUS_ARTIFACTS_PER_CHANGE=8`, `write_default_corpus`, and `main()` calls it; `scripts/tests/test_perf.py:test_default_corpus_has_800_artifacts` asserts constants, 100 changes and literal 800 artifacts; `test_corpus_shape` uses the per-change constant. Targeted test and full Rust/Python gates pass. |
| **FCR-V-N01** — audit duration ordering/tests | **RESOLVED** | `src/audit.rs` now selects first `dispatched` and first terminal event in event order (no priority list); direct probe `failed@5s` then `completed@10s` returns `5.0`; `test/compat.rs:audit_report_duration_uses_first_terminal_and_unknown_fallbacks` asserts failed/cancelled/interrupted numeric, open/missing/unparseable/order/negative fallbacks and `skillUsage: "unknown"`. Full `cargo test` passed. |
| **FCR-V-N02** — install-test wording | **RESOLVED** | `docs/reference/factory-script-inventory.md:39` now says `feed-probe/checksum/archive-member/version failure cases`; `scripts/tests/test_release_distribution.py` asserts the new phrase and absence of old `upload failure`/`idempotent upgrades`. Test passes; wording matches tested failure classes. |
| **FCR-V-N03** / **FCR-REV-04** — stale change status | **RESOLVED** | `pentapro/changes/factory-comprehensive-review/change.md:3,18,20` now records spec/implementation/verify/review history and current awaiting-delta state; `run.json` `fcr-spec` gate refreshed to post-editorial change snapshot `e6fe5a6d…` with explanation, no stale gates (`run status`). |
| **FCR-V-N04** / **FCR-REV-07** — setup eval/SKILL precision | **RESOLVED** | `skills/setup-pentapro/SKILL.md:20` now says `Create only missing pentapro/changes/ and pentapro/changes/archive/ directories (no pillar or README scaffolds unless specification initialization is explicitly authorized)`; `evals/scenarios.md` Factory bootstrap (line 8) and Greenfield setup (line 149) both report `session-model/effort inheritance` and missing capabilities; `test_setup_pentapro_template.py` pins SKILL phrase and scenario clauses; targeted 32 tests pass. |
| **FCR-REV-01** — `.editorconfig` Python style | **RESOLVED** | `.editorconfig` `[*.py]` has `indent_style = space` and `indent_size = 4`; `scripts/tests/test_instruction_ownership.py:511-512` asserts both; test passes. |
| **FCR-REV-03** — parent-symlink contract wording | **RESOLVED** | `product.md:10`, `production.md:7`, `project.md:16`, `proof.md:10` now consistently describe missing/file/symlink-directory/path-under-symlink-parent as raw JSON `status: invalid`/exit 2 early check; matches `src/profile_check.rs` and `test/factory_primitives.rs`; direct prior probe and full test pass. No internal contradiction remains. |
| **FCR-REV-05** — non-SPDX license classification | **RESOLVED** | `release_manifest.py` adds `SPDX_LICENSE_IDS`/`spdx_identifier` and allowlist validation; direct probes: `Proprietary` → `{"license":{"name":"Proprietary"}}`, `Proprietary OR MIT` → name fallback, `LicenseRef-Acme` → `{"license":{"id":"LicenseRef-Acme"}}`, `Custom License` → name, slash/compound expressions retained. Actual metadata produces 9 distinct shapes all valid (MIT/Zlib as `id`; other 7 as `expression`). `test_cyclonedx_license_shapes` covers these and passes. |
| **FCR-REV-06** — root exclusion main wiring | **RESOLVED** | `provenance_rows(metadata)` resolves root package and passes `exclude_id`; `main()` uses it; `test_main_excludes_root_from_generated_artifacts` exercises `main()` and asserts dependency/SBOM/notices exclusion plus metadata component. Direct actual manifest build: 85 dependencies/components, root `pro5` absent from dependencies/SBOM/notices, metadata component `pro5` application retained; targeted tests pass. |

## New non-blocking finding

- **FCR-V2-N01 (non-blocking) — Local ignored `.agents/skills` mirror is stale after the correction batch.**
  **Evidence:** `diff -qr --exclude=__pycache__ skills .agents/skills` reports exactly two differences: `.agents/skills/setup-pentapro/SKILL.md` lacks the new setup-only/no-scaffold sentence at canonical `skills/setup-pentapro/SKILL.md:20`; `.agents/skills/setup-pentapro/evals/scenarios.md` lacks the updated Greenfield setup inheritance/missing-capabilities wording at canonical `skills/setup-pentapro/evals/scenarios.md:149`. Other mirrors are current: `.agents/plugin == plugin`; tracked `.github/agents` byte-match canonical templates; `.agents/agents` and `.opencode/agents` match templates with exactly three preserved `model:` overrides; `pro5 host check` is 18/18 current with 3 metadata customizations.
  **Impact:** Tracked/shipped sources and tests are correct, but the project-local installed copy still carries the old setup guidance and `production.md`’s “ignored local mirrors … refreshed from canonical sources” claim is currently inaccurate for `.agents/skills`.
  **Recommendation:** Refresh `.agents/skills` from `skills/` (sync the two changed files or full mirror) before final evidence/closure and re-run `diff -qr --exclude=__pycache__ skills .agents/skills`; if deferred to T5, update the interim evidence wording. No blocking code/test defect.

## Commands executed now

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| `cargo test --locked` | exit 0; 33 suites, 1184 passed, 0 failed, 0 ignored |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 10/10 |
| `cargo check --locked --tests --target x86_64-pc-windows-msvc`; `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | both exit 0 |
| `bash scripts/verify.sh` | exit 0; plugin metadata checked; 1228 Markdown / 3220 links / 27 version checks / 0 issues; 59 inventory; 20 eval cases; 263 Python OK / 14 skipped; Node 27 + 4; whitespace clean |
| `target/debug/pro5 lessons check --lessons docs/agents/lessons-learned.md --json --strict` | exit 0; 23 entries, findings `[]` |
| `target/debug/pro5 host check --project . --templates skills/setup-pentapro/assets/agents --json` | exit 0; `current`, 18 profiles, 3 `metadata_customized` (OpenCode implementer/verifier/shipper) |
| `target/debug/pro5 run check-records --run-id factory-comprehensive-review --json` | exit 0; active, 5 tasks checked, findings `[]` |
| Targeted Python suites (`test_perf`, `test_release_manifest`, `test_setup_pentapro_template`, comprehensive docs test) | 32 tests OK |
| Direct audit CLI probe | `60.25`, `1.5`, first-terminal multi `5.0`, `unknown` fallbacks, `skillUsage: "unknown"` |
| Direct `release_manifest.py` probe + edge calls | exit 0; digest/SHA256SUMS consistency, stable repo URL, 85 deps no root, metadata component retained, all license shapes valid; Proprietary/mixed/LicenseRef behavior correct |
| `git diff HEAD --check` + untracked whitespace scan | exit 0 / all 14 untracked files clean; no staged changes |
| Scope recheck after gates | source/change/all hashes unchanged from dispatch/record |
| Mirrors/templates check | `.agents/plugin` clean, tracked profiles match, 3 OpenCode model overrides retained; `.agents/skills` has the two-file stale mirror note above |

## Inherited vs executed, limits, PDSA

- **Inherited:** prior `fcr-spec` review/gate, `fcr-verify-01` and `fcr-review-01` reports, orchestrator rerun claims, archived/historical evidence. **Executed now:** full Cargo/parity/Windows/verify gates, lessons/host/check-records, targeted Python suites, direct audit/release-manifest probes, mirror comparisons, scope/whitespace checks.
- **Limits:** local Linux x86_64 only; no hosted CI/network, no tag/release/signing/installer actions, no native macOS/Windows runtime, no model/host behavioral trials, no T4/T5 closure/local 1.1.2 installation or receipt closeout.
- **PDSA summary:** Plan — verify each prior finding resolution, inspect correction diffs/tests/docs, run full gates and direct probes, check derived mirrors. Do/Study — all prior blocking/non-blocking findings resolved; all gates pass; found one non-blocking stale local `.agents/skills` mirror caused by post-review skill docs edits. Act — read-only, no edits; report one sync recommendation; tracked implementation ready for T4 pending mirror refresh/evidence accuracy.
- **Lesson candidate (English; persistence pending orchestrator):**
  - **Context/evidence:** After the correction batch edited `skills/setup-pentapro/SKILL.md` and `evals/scenarios.md`, `.agents/skills/` retained the previous copies (two-file `diff -qr`; host check still 18/18 because it checks agent profiles only).
  - **Cause/confidence:** canonical tests intentionally assert tracked/canonical state and do not inspect ignored local mirrors; manual diff caught drift; confirmed.
  - **Correction/result:** tracked deliverables correct; mirror refresh needed before evidence/closure; recommend re-sync and recheck `diff -qr`.
  - **Prevention/limits:** after any correction batch touching skill packages, re-sync ignored `.agents/skills` (and agent/plugin mirrors) and run the mirror diff alongside host check before claiming local evidence; limits: applies to project-local derived mirrors, not repository-tracked acceptance artifacts.
