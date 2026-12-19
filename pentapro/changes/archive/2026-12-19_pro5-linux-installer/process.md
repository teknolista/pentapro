# PROCESS — Pro5 Linux test installer

## Authority, baseline and resumption

- Developer request (2026-12-19), quoted in `change.md`: proceed with the Pro5 Linux-only installer strategy, make it downloadable from the GitHub repository `teknolista/pentapro` like normal GitHub projects, test installing on this computer when ready, and update README installation instructions like OpenSpec's README. Combined with “Ok, autorizo a publicação das alterações”, this is recorded as explicit advance bounded delivery authorization for this change: implementation, README/docs/tooling updates, commit and normal push via `factory-shipper`, creation/push of test tag `v1.0.0-test.1`, GitHub prerelease publication of Linux x64 assets, and local installation verification. It excludes GA `1.0.0` release, merge, force-push, history rewrite, deployment, signing/key management, package-manager publication and non-Linux installers.
- Pending provenance publication from the same message was completed before this change opened: commit `59053e873a4a37f6dd3e013d6a4bd0f1a0565b2c` pushed to `origin/main` (and confirmed with `git ls-remote`).
- Spec review gate, implementation/test/review gates, baseline reconciliation, archive and publication evidence remain in `proof.md` and `docs/agents/runs/pro5-linux-installer/run.json` / `events.jsonl`.
- Tasks/slices are owned by the orchestrator with read-only independent review; no overlapping active changes. Preserve unrelated work and historical records. Test-first: write new tests before implementation and capture baseline-red results in `proof.md`.

## Tasks

- [x] INS-T1 — Authored six active-change records, initialized run record, dispatched `factory-spec`; `ins-spec-01` NOT READY corrected in one batch; delta `ins-spec-02` PASS WITH NOTES (0 blocking); planned run operations recorded.
- [x] INS-T2 — Wrote `scripts/tests/test_install_sh.py` first and captured baseline-red (17 failures, missing installer); implemented `scripts/install/install.sh`; all 17 fixture/refusal/rollback/fallback tests pass.
- [x] INS-T3 — Wrote `scripts/tests/test_package_release.py` first and captured baseline-red (5 errors, missing helper); implemented `scripts/engine/package_release.py` (packaging + `--check-tag`); updated `scripts/engine/README.md`, script inventory manifest and inventory docs; 5 tests pass and manifest test green.
- [x] INS-T4 — Wrote `scripts/tests/test_release_distribution.py` first and captured baseline-red; added `.github/workflows/release.yml` and `README.md` Linux test installer section/Contents entry/limits; 4 static assertions pass.
- [x] INS-T5 — Ran focused tests, `bash scripts/verify.sh` (exit 0; 303 Python tests OK/14 skipped), Cargo fmt/clippy/test/strict parity and Windows-target check/clippy, local real-binary packaging/loopback install smoke; evidence recorded in `proof.md`.
- [x] INS-T6 — Independent `factory-verifier` and fresh `factory-reviewer`: `ins-verify-01` FAIL (B1 unknown libc, B2 multiline version) and `ins-review-01` NOT READY (B1 GitHub 302 redirects, N1–N4) all corrected in one batch; delta `ins-verify-02` PASS (0 blocking) and `ins-review-02` PASS WITH NOTES (0 blocking) on `39278a07…`; post-review control-character/README/test cleanup applied and final snapshot verified.
- [x] INS-T7 — Reconciled affected baseline pillars/process records, archived the change at `pentapro/changes/archive/2026-12-19_pro5-linux-installer/`, and prepared reviewed paths for `factory-shipper` delivery under recorded authority; remote commit/CI verification recorded in the run record.
- [ ] INS-T8 — After primary delivery, create/push tag `v1.0.0-test.1`, observe release workflow, verify draft/upload/publish and assets, run documented installer command on this computer, verify installed `pro5`/`openspec` versions and idempotence; record actual live evidence and limits in run record/final report (any follow-up publication requires ordinary checked commit).

## Write scope

- Active change records: `pentapro/changes/pro5-linux-installer/*`; run records: `docs/agents/runs/pro5-linux-installer/*`.
- New/updated implementation/docs: `scripts/install/install.sh`, `scripts/engine/package_release.py`, `scripts/tests/test_install_sh.py`, `scripts/tests/test_package_release.py`, `scripts/tests/test_release_distribution.py`, `.github/workflows/release.yml`, `README.md`, `scripts/engine/README.md`, `docs/script-inventory-manifest.json`, `docs/reference/factory-script-inventory.md`.
- Acceptance-only baseline/reconciliation: affected `pentapro/product/features.md`, `pentapro/project/architecture.md`, `pentapro/production/operations.md`, `pentapro/proof/verification.md`, `pentapro/process/index.md`, archive move.
- No Cargo/src/test Rust/parity/plugin/skill version edits; no temporary artifacts committed; `/tmp/opencode` only for disposable local test evidence.

## Constraints and stop conditions

- Do not publish tag/release before accepted local verification and `factory-shipper` primary push; tag/release is limited to `v1.0.0-test.1` prerelease Linux x64 assets.
- Stop on failed required gates, conflicting user changes, unavailable authorization or repeated non-progress; report exact blocker and actionable recovery. Keep all evidence honest; no claim of native non-Linux testing.
