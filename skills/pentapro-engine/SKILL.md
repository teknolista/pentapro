---
name: pentapro-engine
description: Implement, test, verify, measure or release Pro5, the PentaPRO Engine Rust CLI. Use for changes in src/, test/, scripts/engine/, the parity ledger, the OpenSpec compatibility facade, platform portability or the engine CI and release tooling; use software-factory for the change lifecycle, peer-review for independent assessment and cybersec for security audits.
license: MIT
metadata:
  version: "1.6.2"
---

# Develop Pro5 (PentaPRO Engine)

Work on the Rust CLI that implements native PentaPRO records and the pinned OpenSpec compatibility facade. Keep the accepted contract authoritative: the change contract and the parity ledger outrank convenience. Write artifacts in English and converse in the user's language.

## 1. Orient before editing

Read the repository `AGENTS.md`, the active change under `pentapro/changes/`, the consolidated parity ledger at `pentapro/proof/parity-ledger.json` and the relevant run record under `docs/agents/runs/`. Then read the modules you will touch and their callers:

- `src/main.rs` routes families before the clap parser: `compat`, `audit`, `archive recover`, `change|closeout|delivery`, `host`, `setup`, `bundle`, `lessons`, `profile`, `metrics`.
- `src/compat/` owns the OpenSpec facade: `list_cmd`, `show_cmd`, `validate_cmd`, `delta`, `archive_cmd`, `txn`, `status_cmd`, `instructions_cmd`, `lifecycle_cmd`, `project_config`, `presets`, `preset_cmd`, `preset_edit`, `preset_download`, `references`, `schema_cmd`, `context_cmd`, `feedback_cmd`, `config_cmd`, `config_edit`, `global_config`, `network`, `telemetry`, `tips`, `version_check`, `root`, `store`, `env`, `legacy_cmd`, `version`, integration modules (`integrations/global_skills.rs`, `skills.rs`, `scope_config.rs`, `init.rs`, `update.rs`, `legacy.rs`, `plan.rs`) and `src/bin/openspec.rs` for the sibling shim.
- `src/platform.rs` owns every platform difference; do not add unconditional Unix imports elsewhere.
- `src/factory.rs` owns the shared native envelope; `src/host.rs`, `setup.rs`, `bundle.rs`, `lessons.rs`, `profile.rs`, `profile_check.rs`, `metrics.rs`, `plan.rs`, `events.rs`, `receipts.rs`, `delivery_receipts.rs`, `run_state.rs`, `native.rs`, `quiz.rs`, `prototype.rs`, `tdd.rs`, `closeout/` implement the native and factory families.
- `scripts/engine/` owns release manifest/SBOM, advisory review, parity-overlay merge, completion-registry generation, capability/release-note projection and performance tooling; the repository `scripts/engine/README.md` documents their invocation.

## 2. Keep parity mechanically honest

- The compatibility target is OpenSpec **2.4.1** at commit `288182470c89874d098609396b98ce129ff4d4ab` since I14; I1–I19 are accepted and archived, 2.5.x/2.6.x remains out of scope and must not be advertised. `presets.rs` owns strict local/repo link parsing, repo collection resolution, collection/schema containment, preset settings/lifecycle merge and explicit-null reads; `preset_download.rs` owns the user-Git cache/download/SHA lookup/diff layer and 2.4.1 Git security/error profile; `preset_cmd.rs`/`preset_edit.rs` own local and repository `preset add|update|extract` with byte-preserving edits, semantic link-state concurrency checks, explicit-null rejection of uppercase tags and extract rollback (no `--json`); `store/binding.rs`/`store/bind.rs` own dedicated checkout binding; `root.rs` resolves bindings without registered fallback; `project_config.rs`/`references.rs`/`lifecycle_cmd.rs` keep the I13 config/lifecycle surface. Since I15 the package also builds the sibling `openspec` shim (`src/bin/openspec.rs`, raw compat `--version` `2.4.1`) forwarding exactly to `pro5 compat openspec`; `integrations/skills.rs` installs/refreshes the router skill for ≥1 workflow and preserves user copies, `scope_config.rs`/`init.rs`/`update.rs` own containment-guarded atomic `skillsScope: project` persistence and project-scope/devin/legacy `asks`/prompts, `legacy.rs` owns all-or-nothing consent with exact 2.4.1 allowlists and regular-file gating, `context_cmd.rs`/`references.rs`/`git.rs` own doctor relationship health, `instructions_cmd.rs` owns `skip_specs`/blocked rendering. Since I16 repository-backed preset downloads are implemented (superseding I14-D-02) with the global data cache, command-scoped preparation and human-only download notice. Since I17 global skill scope is implemented (superseding I9-D-04 and the global prompt/update scope boundaries): `integrations/global_skills.rs` owns the pinned 79-agent dirs/env/support table, both lock readers, change classification, pure-Rust Git-tree SHA-1, install/refresh/removal/link/copy, machine lock/approval and plan data; `init.rs`/`update.rs`/`plan.rs` own default-global scope resolution, project-to-global move, global refresh/hint, `globalSkills` dry-run plan and expanded `asks`; `legacy.rs` owns global Codex prompt cleanup and legacy-tool upgrade; `scope_config.rs` owns byte-preserving fail-closed `forget_project_skills`. Since I18 network administration and telemetry are implemented (superseding I9-D-03/I5-D-01/I5-D-02/I5-D-04 offline/refusal/omission boundaries while preserving standalone mapping I5-D-12): `network.rs` owns bounded system `curl` argv transport, URL/PATH helpers, URLSearchParams encoding and symlink-aware fail-closed path resolution; `telemetry.rs` owns exact opt-out/CI predicates, legacy corresponding-field migration/atomic writes, notice/UUID/PostHog tracking and parser-boundary action lifecycle; `tips.rs` owns completion/standalone tips; `version_check.rs` owns standalone Atom/SHA probes, version/update reports/live note and safe install target/runner/output; `global_config.rs`/`config_cmd.rs` add strict UTF-8 reads/runtime-key guards; compat handlers call `begin_action` only after real parser success. Since I19 editor launch and `config edit` are implemented (superseding the I5-D-06/I9-D-05 refusal): `config_edit.rs` owns POSIX/Windows editor command splitting, Node-compatible absolute/existence selection, `EDITOR`/`VISUAL` precedence with lossy non-UTF-8 decode, argv-only launch with inherited stdio/env/cwd and `HandoffGuard`, failure/signal reporting, and read-only post-edit classification; `config_cmd.rs` owns edit parser/scope/help/action boundary, atomic 0600 missing-config default creation, broken-symlink replacement preserving target, and the shared exact Zod 4.6.7 validator (JS `featureFlags` own-property ordering, literal `__proto__` skip, `constructor`/`prototype` validation, enums/arrays/telemetry) used by `config set`; accepted I18 hooks stay at parser-success boundary. Accepted divergences remain command-move prompts (I14-D-11 residual), functional prompt rendering (I5-D-05/I17-D-02), lock JSON property order/strict parse-reason detail (I17-D-02), mixed project-fail+global-success failure representation (I17-D-03), fail-closed `forget_project_skills` (I17-D-05), managed-path symlink hardening (I14-D-09), sanitized/escaped reference text (I13-D-17), I15-D-03 byte-preserving config saves/flow-style non-fatal limit, I15-D-06 doctor remote sanitization non-BMP/trim-edge limit, I15-D-08 explicit-null same-line comment placement, I15-D-11 user-edited linked copy preservation, the non-blocking I16-REV3-01 exotic non-ASCII scp-like origin-hint edge (race-path add safety divergence recorded in the I16 contract), I18-D-02..D-08 system `curl` transport/hook-lifecycle adaptation, standalone feed/no npm self-upgrade, fail-closed install target safety, telemetry/config/URL-parser residual, engine-native completion/shell-detection limits, feedback environment/grapheme residual and historical I9 boundary rows, and I19-D-02..D-05 editor split/spawn/platform/OS-error/signal/handoff adaptation (including absent Windows `.cmd`/`.bat` shim), initialization/read/validation strict-parser residuals (duplicate-key/escaped-lone-surrogate rejection, broken-symlink replacement, non-regular refusal, JS `featureFlags` ordering), omitted Commander suggestions/root flags, parent-level `config -- edit` residual, and accepted I18 hook side effects. No new crate or daemon is added; process surface is limited to preset Git, bounded system `curl` for declared version/telemetry HTTPS, pinned installer `sh`/PowerShell, argv-only `which`/`where`/`gh`, direct argv user editor launch for `config edit`, the shim and existing bounded probes. Global writes are limited to documented skill dirs, both lock paths/dirs, global config/telemetry/tip flags, missing-config `config edit` default creation and shared-config/migration/known-project effects. Repository preset changes beyond the accepted I16 contract, upstream 2.5.x surfaces or editor/opener expansions beyond the accepted I19 `config edit` surface require separately authorized scope.
- Every pinned surface has exactly one ledger row. Never add a row to satisfy a gate and never mark `implemented-pass` without a real evidence locator.
- The registry hash in `src/compat/completion/assets/command-registry.json` is pinned in the ledger; changing the registry changes the baseline.
- `cargo test --test parity` is the structural gate; `PENTAPRO_PARITY_STRICT=1 cargo test --test parity` fails on any unreferenced matrix row. Pre-acceptance the test merges a change-scoped delta overlay into the frozen base; post-acceptance it requires the consolidated 2.4.1 base and rejects a remaining overlay, retaining the historical 2.2.0 and 2.3.0 registry snapshots under `pentapro/proof/`.
- Adding a CLI flag, environment variable or output field that the pinned surface does not have is a compatibility divergence. Measure or extend through observation first (see the archive-planning method), not by adding a dry-run.

## 3. Test on the platform that can see the code

- **Declare every integration test** in `Cargo.toml` as `[[test]]`. An undeclared `test/*.rs` compiles nowhere and never runs.
- A file gated with `#![cfg(windows)]` is invisible to Linux clippy. The push/PR engine workflow exercises Linux x86_64, macOS arm64 and Windows natively; the cross-target compile/lint (`cargo check --locked --tests --target x86_64-pc-windows-msvc` and `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`) runs in the tag-triggered release workflow. Run the target checks before shipping.
- POSIX-only suites are gated off Windows on purpose; Windows coverage comes from `test/windows_journeys.rs`. A journey test must be executed at least once before it can be cited as evidence.
- Keep fixtures portable to the declared CI runner images and inspect hosted CI before claiming platform verification: do not assume shells or utilities the runners lack (for example `zsh` or GNU-only flags such as `touch -d`); use available shells/tools or Rust std APIs, gate platform-specific assertions, isolate `HOME`/`XDG_*`/Windows AppData in temp fixtures, and treat local target compile/clippy as compile evidence rather than native runtime.
- The differential harness (`test/differential.py`) needs a pinned OpenSpec checkout; when the oracle is absent, record the harness as not re-executed instead of implying a pass.
- Measure exit codes without a pipe: `cmd >out 2>err; echo $?`.

## 4. Produce reproducible evidence

- Performance: `python3 scripts/engine/perf.py --binary target/release/pro5 --output <run>/performance.json`. Archive planning is measured at the transaction boundary with `strace` (lock to first journal write); no dry-run surface exists.
- Security: `python3 scripts/engine/advisory_review.py --lock Cargo.lock --db <pinned advisory-db> --db-commit <sha> --output <run>/advisory-review.json`. Exit 1 means a locked version matches an applicable advisory; upgrade or record an explicit disposition. Exit 2 means the database input failed closed. Run `--help` or a fixture test before trusting a result; the CLI removes a stale output only after parsing.
- Release: `python3 scripts/engine/release_manifest.py --output dist/` writes the manifest, licence inventory, CycloneDX SBOM, notices and checksums. Regenerate the capability matrix with `--commit <sha>`; the version is read from `Cargo.toml`.

## 5. Respect the release gate

`Cargo.toml`, `Cargo.lock` and `pro5 --version` report the current `1.1.1` source runtime version after the accepted 1.0 candidate baseline, native runtime convergence families and post-release correctness fixes; the latest published release remains `v1.1.0` and source `1.1.1` awaits separate tag/release authority. Any future version advance still requires parity, cross-platform, distribution, licence, performance, verification and review gates. A versioned source build is not a release: tag, release, deployment and registry publication stay separately authorized. The facade keeps reporting the pinned OpenSpec target (2.4.1 since I14). When bumping versions, update Cargo/workflow expected-version assertions and escaped predecessor rewrite patterns together; `test_release_distribution.py` also guards declared `test/*.rs` targets.

## 6. Definition of done

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo test --locked
PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity
bash scripts/verify.sh
```

Report changed behavior, affected modules, the commands actually executed, platform coverage and every remaining limit. A green Linux suite does not certify Windows or macOS; say so.

Authored routing and evidence cases live in [evals/scenarios.md](evals/scenarios.md); they are briefs, not executed host trials.

## Common failure modes

- Undeclared test target: the file exists, the test never runs.
- Linux-only clippy on a `cfg(windows)` file: CI fails on `unused import` or similar.
- Copying the version string in generated artifacts by hand instead of reading `Cargo.toml`.
- Treating `list` as specs: it defaults to changes; use `--specs`, and read `name` (changes) versus `id` (show output).
- Testing only a helper function: run the CLI `--help` and a fixture; the advisory entrypoint once crashed before `parse_args`.
- `receipt exec` requires a real Git root, not an empty `.git` directory.
