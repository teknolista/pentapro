# PROOF — Pro5 CLI rename

## Planned criteria-to-check mapping

| Criterion | Checks |
| --- | --- |
| PRO5-R1 executable/package identity | `cargo build --locked`; `target/debug/pro5 --version` equals `pro5 1.0.0`; temporary-root `cargo install --path . --locked --root <tmp>` smoke and installed `pro5 --version`/`openspec --version`; `openspec --version` equals `2.4.1`; shim forwarding/missing-sibling tests (`test/i15.rs`) asserting explicit `pro5` wording; `Cargo.toml`/`Cargo.lock` diff inspection. |
| PRO5-R2 CLI presentation/completions | Updated Rust tests for help/usage/version, completions generation/install paths and all completion identifiers, completion-tip targets, feedback environment and standalone-install error strings; full `cargo test --locked`. |
| PRO5-R3 preserved identities/state | `python3 scripts/package_plugin.py --check`; `python3 scripts/validate_collection.py`; targeted grep audit against explicit preserve allowlist; cargo metadata check that no `pentapro` binary target exists; native/compat fixtures still pass using `pentapro/`, `.pentapro-engine.lock` and existing state paths. |
| PRO5-R4 docs/metadata | `bash scripts/verify.sh` (includes package/collection/metadata/script/evals/whitespace checks); plugin metadata sync check; README/plugin-distribution skill-version and bundle-history tests; link/anchor check for the renamed README headings and mechanical `pentapro/production/operations.md:16` link update. |
| PRO5-R5 verification/invariants | `cargo fmt --all --check`; `cargo clippy --locked --all-targets -- -D warnings`; `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`; `bash scripts/verify.sh`; Windows-target `cargo check --locked --tests --target x86_64-pc-windows-msvc` and `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` (toolchain presence recorded); `git diff --check`; parity ledger and registry unchanged. |

## Executed evidence

- Tested source snapshot: `7d22261ea36e0e71e6b60f8d19540cec1f8ca893bb1d1219b1bdc8ca5dfb17cf` (`head` `069d5a5c837db48529feceeaef04874a60ba30ee`; active-change docs/edit snapshot changes do not alter source).
- Spec review: `pro5-spec-01` FAIL (B1–B3 blocking, N1–N6 notes); corrected contract re-reviewed as `pro5-spec-02` PASS WITH NOTES (0 blocking; notes applied: generated-heading limit documented, delivery wording, run-record checkpoint). Reports: `spec-review-pro5-01.md`, `spec-review-pro5-02.md`.
- Implementation scope applied: Cargo package/default-run/bin `pro5` (`Cargo.lock` root name); clap name/about/after-help and every Rust usage/hint string; shim sibling lookup/error explicitly `pro5`; feedback environment `Pro5 1.0.0`; standalone-install collision error `Pro5`; completion generation/install names `_pro5*`/`pro5`/`pro5.fish`; tests updated; CI workflow binary/version paths; release manifest package/binary/SBOM IDs and notices; README/routing/engine skill/run-records/lessons current instructions/plugin-distribution metadata and history; skill `1.5.0` and plugin `3.6.12` with synchronized generated metadata/catalog; minimal README anchor link update in `pentapro/production/operations.md:16`. Preserved skill/project/plugin IDs, `pentapro/` spec/state paths, `.pentapro*`, `PENTAPRO_*`, `openspec` shim/2.4.1 behavior, historical run/archive names, and the declared generated capability/release-notes heading limit.
- Commands actually executed:
  - `cargo fmt --all --check` — exit 0.
  - `cargo clippy --locked --all-targets -- -D warnings` — exit 0.
  - `cargo test --locked` — exit 0; **30 result groups, 1131 passed, 0 failed** (final log `/tmp/opencode/pro5-cargo-test-final.log`; 302 unit, 24 i15, 78 i18, 18 i19, 10 parity, etc.).
  - `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` — 10 passed, 0 failed.
  - `cargo check --locked --tests --target x86_64-pc-windows-msvc` — exit 0.
  - `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` — exit 0.
  - `python3 -m unittest discover -s scripts/tests` — **273 tests OK, 14 skipped** (exit 0).
  - `bash scripts/verify.sh` — exit 0: plugin metadata checked; `994 Markdown files, 2737 local links/anchors, 27 version checks, 0 issues`; 66 in-scope script files; 20 evaluation cases; root/skill/quiz/Node suites passed (273 Python OK/14 skipped; 14+26+15+27 Node/other suites OK).
  - `cargo build --locked --release`; `target/release/pro5 --version` → `pro5 1.0.0`; `target/release/openspec --version` → `2.4.1`.
  - `cargo install --locked --path . --root /tmp/opencode/pro5-install-smoke` — installed `pro5` and `openspec`; installed `pro5 --version` → `pro5 1.0.0`; installed `openspec --version` → `2.4.1`.
  - `cargo metadata --locked --no-deps` check — package `pro5`, binary targets exactly `["openspec", "pro5"]` (no `pentapro` target).
  - `python3 scripts/engine/release_manifest.py --output /tmp/opencode/pro5-dist-smoke` — exit 0; manifest engine `pro5`, SBOM component `pro5`, artifacts include `pro5` and not `pentapro`.
  - `python3 scripts/package_plugin.py --sync` / `--check` — synchronized / checked.
  - Targeted grep audit against allowlist — all remaining `pentapro` matches are preserved spec/project/skill/plugin identifiers, `.pentapro*`/`PENTAPRO_*`/temp prefixes, historical/baseline records, or declared generated-heading/internal-fixture references; no current executable/command miss found.
  - `git diff --check` — clean.
- Independent gates on fixed source `7d22261ea36e0e71e6b60f8d19540cec1f8ca893bb1d1219b1bdc8ca5dfb17cf`: `pro5-verify-01` **PASS WITH NOTES** (0 blocking; independent fmt, Linux clippy, full 30 groups/1131 tests, strict parity 10, Windows-target check/clippy, release/install/manifest smoke, `verify.sh`, probes; report `verify-pro5-01.md`) and `pro5-review-01` **PASS WITH NOTES** (0 blocking; 0 unexpected scope changes; notes: deferred baseline reconciliation at acceptance, cosmetic old-name test labels/fixtures allowlisted, optional stronger assertions for manifest/SBOM/notices/completion identifiers/root help; report `review-pro5-01.md`).
- Platform/toolchain observed: Linux host, Rust 1.100.1 / Cargo 1.100.1; Windows target `x86_64-pc-windows-msvc` installed for compile/clippy (native Windows/macOS runtime not executed locally).

## Limits

- Native Windows/macOS runtime is not locally executed; Windows-target compile/clippy is compile evidence only.
- Documented checks establish structural/naming consistency and existing behavior preservation, not host/model trials.
- Generated capability-matrix/release-notes headings remain “PentaPRO Engine” until a separately authorized renderer/history update (historical run artifacts are byte-checked); this is a documentation limit.
- Developer result acceptance: pending; consolidation/archive/commit/push not performed.


## Acceptance and consolidation (2026-12-18)

The developer accepted the reviewed result on 2026-12-18 and authorized consolidation, archive, commit and normal push. Baseline reconciliation updated `pentapro/product/features.md`, `pentapro/project/architecture.md`, `pentapro/production/operations.md`, `pentapro/proof/verification.md`, `pentapro/process/index.md`, `pentapro/process/engine-roadmap.md` and `docs/pentapro-unified-development-plan.md`; the change was archived at `pentapro/changes/archive/2026-12-18_pro5-cli-rename/`; local ignored `.agents/skills` changed files and `.agents/plugin/catalog.json` were synchronized. Final docs-only verification and publication receipts are recorded in `docs/agents/runs/pro5-cli-rename/run.json` and the conversation/receipt closeout. No merge, tag, release or deployment is authorized.
