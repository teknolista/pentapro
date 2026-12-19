# PROCESS — execution, gates and resumption

## Authority and baseline

- Baseline: `main` `1ee029be2fe28ce3d16d85da4524797a93766851`, clean tree before this change. The published `v1.0.0-test.1` prerelease and all archived records remain immutable.
- Authority: recorded 2026-12-19 developer sprint request for Pro5 runtime convergence Tasks 1–6 through the native factory flow, followed by generating Pro5 `1.1.0`, reflecting the new features in the local and project skills/agents, and triggering `factory-shipper` for normal publication. The recorded request authorized this consolidated sprint across Section 8 Tasks 1–6 as one native change with integrated final gates rather than six separate task changes. Advance bounded delivery covers consolidation/archive, primary commit and normal branch push, and bounded receipt closeout after acceptance. Local source build/install is part of the requested local reflection. Publishing a new GitHub tag/release (including `v1.1.0-test.1`), stable GA release, merge, deploy, force-push, history rewrite, new dependencies and non-Linux installers are excluded/pending separate authorization.
- Only the orchestrator writes the shared run record and lessons; delegated review/verification roles are read-only and return evidence/verdicts.

## Tasks and dependencies (sequential)

- [x] CONV-T1 — Native primitives implemented (`run scope`, `delivery receipt`, `host check`, `setup git-templates`, diagnostics) with positive/negative/native contract tests.
- [x] CONV-T2 — CLI robustness audit and fixes for `task` and runtime-family parsers, missing values/flags/input/help/exit codes; regression suite `test/cli_robustness.rs`.
- [x] CONV-T3 — Runtime helper parity/migration implemented for the nine helpers, preserving v1 formats and envelope/error contracts, exercised by pre-cutover differential checks and native suites after.
- [x] CONV-T4 — Active skills/references/templates and project `docs/agents/runs/README.md` switched to Pro5 with honest unavailable-binary fallbacks; authored eval cases added; local mirrors refreshed while preserving customized OpenCode metadata and canonical Copilot profiles.
- [x] CONV-T5 — README/guides/inventory/versions/plugin metadata/Pro5 1.1.0 and capability matrix synchronized; historical claims preserved with three disclosed dead-link locations across two files retargeted.
- [x] CONV-T6 — Nine runtime Python helpers and their dedicated Python test suites removed; exceptions documented with owners/reasons; `scripts/verify.sh` and required validate/engine workflow cutover/version references updated (justified T6 deviation from T5); cutover counts and bounded timing recorded in `proof.md`.
- [x] CONV-T7 — Specification review (final `conv-spec-05` PASS WITH NOTES), independent `factory-verifier` verification (`conv-verify-04` PASS WITH NOTES), `factory-reviewer` review (`conv-review-04` PASS) and acceptance recorded; baseline pillars reconciled; local Pro5 1.1.0 source build/install verified; change archived under `pentapro/changes/archive/2026-12-19_factory-pro5-convergence/`.
- [ ] CONV-T8 — Primary commit and normal push via `factory-shipper` under recorded advance bounded delivery authorization, followed by one bounded receipt-only closeout; publication facts recorded in the run record. New GitHub tag/release (`v1.1.0-test.1`) remains pending separate authorization.

## Gates

- `conv-spec` (`spec-review`, basis `change`): `conv-spec-01` NOT READY corrected; `conv-spec-02`, delta `conv-spec-03`, `conv-spec-04` and final delta `conv-spec-05` PASS WITH NOTES (0 blocking; final evidence/wording notes applied during consolidation); passed.
- `conv-verify` (`review`, basis `source`): `conv-verify-01` FAIL (live removed-helper command in `pentapro/production/operations.md:109`, stale helper wording at `:62`); `conv-verify-02` FAIL (scanner/TOML defects B1/B2 and snapshot drift B3); `conv-verify-03` PASS on prior frozen snapshot; final `conv-verify-04` PASS WITH NOTES (0 blocking) on frozen source `d6386d08…` with all declared gates and adversarial probes; passed.
- `conv-review` (`review`, basis `source`): `conv-review-01` NOT READY (R-01–R-04) corrected; `conv-review-02` NOT READY (B-R-04 scanner, B-TOML-01 deep TOML) corrected; `conv-review-03` NOT READY (B-TOML-02 malformed Unicode escape panic, B-R-05 quadratic entity/duplicate-attribute paths) corrected with regression tests; final `conv-review-04` PASS (no blocking or non-blocking defects) on frozen source `d6386d08…`; passed.
- `conv-accept` (`review`, basis `all`): passed under the recorded advance bounded delivery authorization for this convergence sprint (native flow, baseline consolidation, archive, local source build/install, primary commit and normal branch push, bounded receipt closeout). No new GitHub tag/release, GA release, merge, deploy, force-push or history rewrite is authorized; local source install is verified post-acceptance and publication facts are recorded in the run record.
- Required release/CI/remote observations are recorded in the run record `docs/agents/runs/factory-pro5-convergence/run.json` and events, not fabricated here.

## Corrections from conv-spec-01

- B1: plugin bundle metadata advanced to `3.8.0` and synchronized (`scripts/package_plugin.py --sync`).
- B2: `.github/workflows/engine.yml` Windows upgrade smoke literals updated to `1.1.0` (tag-version replacement pattern and version assertion).
- B3: project `docs/agents/runs/README.md` updated to Pro5 `run`/`events` commands and no deleted helper references.
- B4: historical edits disclosed and justified as dead-link-only retargets in `change.md`/`product.md`/`project.md`/`proof.md`.
- B5: release/tag/local-install authority narrowed; no new GitHub tag/release is created; local source build/install remains the recorded requested local reflection.
- N1/N2/N3/N4/N5/N6/N7: status wording, final-snapshot counts, evidence locators/historical narrative label, exception owners, OpenSpec feedback-version wording, README published-release wording and T6 CI deviation recorded in the change/proof files; final counts are rerun on the final snapshot.

## Corrections from conv-verify-01

- B1: replaced live `check_agent_profiles.py --project .` maintenance command at `pentapro/production/operations.md:109` with `pro5 host check --project . --templates skills/setup-pentapro/assets/agents --json` and replaced stale present-tense `run_events.py summary` description at `:62` with `pro5 events summary`. Historical milestone claims in other baseline pillars remain pending baseline reconciliation/annotation.
- Notes: NB1 status wording updated; NB2 local source build/install remains pending post-acceptance (recorded); NB3 unconfirmed-primary negative test gap noted as a coverage observation; NB4 historical differential/timing limits are disclosed in `proof.md` and `cutover-measurement.md`.

## Corrections from conv-review-01

- R-01: `src/prototype.rs` resolves output paths relative to cwd, handles bare/nested relative names and rejects directory/`..`/root outputs before side effects (no panic or directory creation); regression tests cover bare/`./`/nested/`..`/root/directory outputs and template-equal output.
- R-02: consumed inputs now include the canonical template, package protection uses the recognized installed `ui-design-web` package root instead of a fixed ancestor depth, and containment checks run before parent creation; tests cover relative `--project` discovery, explicit package templates, external templates and no directory creation on refusal.
- R-03: replaced the permissive TOML reader with a strict parser covering comments after table headers, tables/dotted keys/inline tables/arrays-of-tables, multiline basic/literal strings and escapes, numbers, dates and semantic metadata equality normalization; it rejects unterminated strings, trailing garbage, duplicates, invalid dotted/inline mutations and invalid dates/times; integration and unit tests cover both valid and malformed documents.
- R-04: replaced the naive `<`/`>` scanner with quote-aware tag scanning and text-literal handling for `<`/`<=`/`<3`; tests cover quoted `>`, text `<`, nested allowed tags, entities, malformed quotes and active tags.
- N-01/N-02: staging uses `create_new` randomized names with cleanup and 0600 permissions on Unix; fragment reads are bounded to remaining+1 bytes with an oversized sparse-file regression test.
- N-03: README documents `host check` raw JSON output and error-channel compatibility.
- N-04: added native regression/unit coverage for R-01–R-04, unconfirmed receipt refusal and strict TOML parser semantics (test counts refreshed in `proof.md`).

## Corrections from conv-review-02

- B-R-04: replaced quote-toggle tag scanning with a stateful start-tag/attribute parser: `/` separates attribute names (`x/onclick` yields `x` plus `onclick` and is rejected), quotes inside unquoted values remain value content so later `<script>` tags are seen and rejected, curated HTML5 ASCII/punctuation/whitespace named character references and numeric references are decoded before href/style checks (blocking `&lpar;`/`&rpar;` CSS), and malformed-comment checks are scoped to actual comment bodies so literal `--!>` in text/attributes is accepted.
- B-TOML-01: added TOML nesting limit 128 and key-segment limit 64; replaced quadratic joined-string table bookkeeping with segment-vector paths; deep nested/complex profiles now return `invalid` quickly without stack overflow/hang.
- Non-blocking TOML edges: quoted dotted table keys no longer collide; whitespace after multiline continuation backslash accepted; non-ASCII bare keys and control characters in comments rejected; local-time offsets rejected; datetime values normalized to canonical instant/microsecond equality; expanded unit/integration tests. Output symlink target resolution documented as baseline-compatible.
- conv-spec-03 notes: referenced README compatibility note from proof, removed duplicate README sentence, clarified T3 existing-vs-new family wording, labeled historical link retargets as a disclosed T4/T5 exclusion deviation; baseline pillar historical claims remain scheduled for T7 reconciliation.

## Corrections from conv-review-03

- B-TOML-02: `read_hex_scalar` now checks remaining bytes as an ASCII-hex byte slice before creating a UTF-8 string slice; malformed `\u`/`\U` escapes followed by multibyte text return `invalid unicode escape` without panicking (basic and multiline unit/integration tests added).
- B-R-05: entity decoding is single-pass with bounded lookahead (no end-of-string `find(';')` per `&`), and duplicate-attribute detection uses a hash set; entity-heavy (400k ampersands) and attribute-heavy (50k unique attributes) markup regression test completes well within a 10-second guard.
- conv-spec-04 notes: synced status/gate-history prose (including prior verification/review failures), tightened character-reference wording to the curated subset; residual TOML/CSS baseline limits recorded in proof limits.

## Final gate notes (conv-verify-04 / conv-review-04 / conv-spec-05)

- `conv-verify-04` and `conv-review-04` confirmed B-TOML-02/B-R-05 fixes and all prior blockers on frozen source `d6386d08…` with no blocking findings; `conv-review-04` found no blocking or non-blocking defects.
- `conv-spec-05` notes applied during consolidation: `cutover-measurement.md` updated to local Rust/Cargo 1.100.1 and final 1156-test count; historical review rows now name the removed original helper/test identities; baseline pillars reconciled for accepted Pro5 1.1.0 convergence.

## Verification plan

- Source gates use `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, strict parity, Windows-target check/clippy, `bash scripts/verify.sh`, binary version/build smoke and local source install verification.
- Contract gates use record/link/metadata checks and the independent spec review; final snapshot is captured after all source/baseline edits and before archive moves.
- Resumption: reread run record/events and actual Git state; preserve prior receipts; do not repeat confirmed external effects. Stop dependent work on conflicting edits, failed required gate or missing authority; report exact blocker and resume action.

## Write scope

`src/`, `test/`, `Cargo.toml`/`Cargo.lock`, `README.md`, `AGENTS.md`, `plugin.json`/generated metadata, `.github/workflows/{validate,engine}.yml` (justified T6 cutover/version deviation), `skills/` (instructions, assets, evals, removed runtime helpers), `scripts/verify.sh`, `scripts/tests/`, `docs/` current references/guides and project `docs/agents/runs/README.md`, bounded dead-link-only retargets in two historical files / three link locations (disclosed), `docs/agents/runs/factory-pro5-convergence/`, `pentapro/changes/factory-pro5-convergence/` and reconciled baseline pillars; ignored `.agents/skills` mirror. Preserve unrelated work, historical claims and customized host profiles.
