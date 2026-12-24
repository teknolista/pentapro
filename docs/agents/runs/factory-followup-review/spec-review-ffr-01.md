# Specification review `ffr-spec-01` — NOT READY

**Context:** `fresh assignment` — invocation `ffr-spec-01`, task `FFR-T1` attempt 1, run `factory-followup-review`, record v2 state `CONTRACT`, HEAD `bb5a59bb9e02f119e85af889e8c9afdae0277d13`. Observed session/agent ID `ses_d56f2d8bcffetYydwB8lywGds5`. Read-only: no files, index entries or shared records modified.

**Exercised snapshot (`pro5 run scope`, unchanged source):**
- source `a27178b415db45adbfcaf14c1bbd0a6aa0a9957282cc0e92cf3f37eeee4974ee`
- change `36e2698feb0e53b7fe0b914f17f643ee336cff7a9a68083e65039fb909af393e`
- all `a8d9b1093241c21946196e9f4335aadf16fa64555c8aa0d8af1162a95b865651`

## Blocking findings

- **B-01 — Invalid receipt-only validation command.** `product.md:10` omitted mandatory `--base <sha>` for `pro5 delivery receipt --staged --validate`; exact command exits 2 `usage_error: --base required` (`src/delivery_receipts.rs:481,530-531`; delivery-closeout/git-ship prescribe `--base <primary-sha> --staged --validate --json`). Correction: use `pro5 delivery receipt --project <root> --base <primary-sha> --staged --validate --json` and state only changed existing `run.json`/`events.jsonl` are staged.
- **B-02 — Missing required lessons argument.** `product.md:9` used `pro5 lessons check --strict` without `--lessons <file>`, which exits 2 `usage_error: --lessons is required` (LL-082; S2 already had correct form). Correction: use `pro5 lessons check --lessons docs/agents/lessons-learned.md --strict` (optionally `--json`).
- **B-03 — Lifecycle sequencing contradicted metrics timing.** `change.md:16` placed metrics before closure-delta verification/review while other contract records require capture after the last closure-delta step. Correction: reorder to acceptance/baseline reconciliation → archive → closure-delta verification/fresh closure review and fixes → pre-primary metrics capture/summarize → final gates → shipper publication; reorder the FFR-R4 sentence chronologically.
- **B-04 — Pre-primary "final event summary" infeasible.** `change.md:10`, `product.md:8`, `project.md:8`, `proof.md:8` asked for "final event summary" before primary commit, but shipper/retrospective/closeout events occur later and receipt-only closeout cannot alter `metrics.jsonl`. Correction: define explicit pre-primary observation cutoff after the last source-changing verification/review/closure-delta step and before the primary commit; capture/report the event summary at that cutoff; state later shipper/retrospective/closeout events are excluded from the ledger and disclosed separately; `coverage: complete` only for the declared pre-primary window, `partial` for any omitted/unavailable portion, never whole-run coverage from the pre-primary ledger.

## Non-blocking findings

- **N-01:** Name the prior comprehensive-review closure reports explicitly (`docs/agents/runs/factory-comprehensive-review/{verify-fcr-05,verify-fcr-06,review-fcr-05,review-fcr-06}.md`) with outcomes (verify-fcr-05 PASS, review-fcr-05 CHANGES REQUESTED, verify-fcr-06 PASS WITH NOTES, review-fcr-06 NO BLOCKING FINDINGS); update review index with statuses; avoid implying this run's own future reports.
- **N-02:** Include `skills/software-factory/references/roles.md` in metrics-timing synchronization.
- **N-03:** Add traceability owners to S2/write scope: baseline notes `pentapro/product/features.md:5`, `pentapro/production/operations.md:5`; `skills/software-factory/SKILL.md:6`; README lines 244/353; `plugin.json:3`, `.codex-plugin/plugin.json:3`, `.antigravity-plugin/plugin.json:3`, `package.json:3`; `docs/reference/plugin-distribution.md:5,217-219` adding a current-version history heading required by `scripts/tests/test_package_plugin.py:134-143`; `scripts/tests/test_instruction_ownership.py:366,379-380`.
- **N-04:** Preserve `#installation-and-activation` with an ATX heading (e.g. `### Installation and activation` inside a single `## Install PentaPRO` area), not an HTML anchor; `validate_collection.py` scans ATX headings only; keep `#install-pentapro` on the H2 and update TOC/subsection links.
- **N-05:** Scope frozen wording to "pre-existing frozen archived change directories, run records/reports and historical generated drafts byte-unchanged (excluding this run's new archive/run evidence)"; include frozen `verify-fcr-05.md:29` exit-summary residual alongside `events.jsonl:54` and `run.json` T5 chronology residuals.
- **N-06:** `.pentapro-tx-*.tmp` is already generically ignored by root `*.tmp`; explicit pattern is clearer but describe accurately; mention `.pentapro/` journal state consistently in README troubleshooting/production.
- **N-07:** Remove `--offline` from both clippy and `cargo test` standard README troubleshooting commands while retaining cache note (`cargo fetch --locked`), or state offline optional separately; use `python3 scripts/package_plugin.py --check` for executable acceptance.
- **N-08:** State README/SKILL-EVALUATION wording precisely: 14 entries are the dated 2026-11-06 Android/quiz source inventory (not current 27-skill collection); the seven named suites are recovery-control suites rather than all `test/*.rs`; `SKILL-EVALUATION.md:132` duplicates only the Rust-suite list.
- **N-09:** Name expected report paths/IDs and minimal installed-binary smoke commands (`~/.local/bin/pro5 --version`, `~/.local/bin/openspec --version`, `pro5 host check`, `pro5 lessons check --strict --json`, archived `pro5 run check-records --json`), while keeping run record/events authoritative.
- **N-10:** Disposition must explicitly reject stale/contradictory attachment claims (e.g. outdated Cargo/Python counts, LL-071..LL-092/45 archives, "100% ready", contradictory unrun-check statements), plus regex false-positive and unlinked-resource/scenario no-op claims.

## Feasibility facts verified (no blocking issue)

Baseline 27 skill packages, 47 existing archive dirs (48 after this change), 23 lessons (25 after LL-094/LL-095), 14 missing generic-owner rows (13→27), README line 37 length 5,830 chars; `CONTRIBUTING.md`/`SECURITY.md`/`.editorconfig`/pillars exist; `origin/main` equals `bb5a59b…`; tags only `v1.0.0-test.1`/`v1.1.0`; `.gitignore` lacks explicit lock/stage/`.pentapro/` patterns while `*.tmp` covers tx tmp; mirrors and local Pro5 1.1.2/openspec 2.4.1 match expectations; `pro5 host check` 18/18 current with 3 customizations; `python3 scripts/package_plugin.py --check` passes; current `validate_collection.py` 1244 Markdown/3246 links/27 versions/0 issues; active `check-records` 0; Windows MSVC target installed.

**Limits:** read-only static specification review; no full verify.sh, Cargo/Windows target builds, hosted CI, network, installation or refresh executed; no file/index/record edits.

**PDSA:** Plan — read policy/run record/contracts/owners and verify claims. Do — inspect traceability, counts, CLI help/behavior, mirror/host state and metadata owners. Study — counts/feasibility confirmed; two invalid commands, a lifecycle contradiction and infeasible final-summary requirement plus ownership/wording gaps found. Act — return concrete corrections; no edits.

**Lesson candidate:** validate verbatim acceptance commands and lifecycle sequencing against current CLI help and authoritative owners before spec sign-off (covered by existing LL-072/LL-082; no new lesson persisted for this candidate).
