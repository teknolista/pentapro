---
name: pentapro-engine
description: Implement, test, verify, measure or release the PentaPRO Engine Rust CLI. Use for changes in src/, test/, scripts/engine/, the parity ledger, the OpenSpec compatibility facade, platform portability or the engine CI and release tooling; use software-factory for the change lifecycle, peer-review for independent assessment and cybersec for security audits.
license: MIT
metadata:
  version: "1.1.0"
---

# Develop the PentaPRO Engine

Work on the Rust CLI that implements native PentaPRO records and the pinned OpenSpec compatibility facade. Keep the accepted contract authoritative: the change contract and the parity ledger outrank convenience. Write artifacts in English and converse in the user's language.

## 1. Orient before editing

Read the repository `AGENTS.md`, the active change under `pentapro/changes/`, the consolidated parity ledger at `pentapro/proof/parity-ledger.json` and the relevant run record under `docs/agents/runs/`. Then read the modules you will touch and their callers:

- `src/main.rs` routes families before the clap parser: `compat`, `audit`, `archive recover`, `change|closeout|delivery`, `host`, `setup`, `bundle`, `lessons`, `profile`, `metrics`.
- `src/compat/` owns the OpenSpec facade: `list_cmd`, `show_cmd`, `validate_cmd`, `delta`, `archive_cmd`, `txn`, `status_cmd`, `instructions_cmd`, `lifecycle_cmd`, `project_config`, `references`, `schema_cmd`, `context_cmd`, `feedback_cmd`, `global_config`, `root`, `env`, `legacy_cmd`.
- `src/platform.rs` owns every platform difference; do not add unconditional Unix imports elsewhere.
- `src/factory.rs` owns the shared native envelope; `src/host.rs`, `setup.rs`, `bundle.rs`, `lessons.rs`, `profile.rs`, `metrics.rs`, `plan.rs`, `events.rs`, `receipts.rs`, `tdd.rs`, `closeout/` implement the factory families.
- `scripts/engine/` owns release, capability and performance tooling.

## 2. Keep parity mechanically honest

- The compatibility target is OpenSpec **2.3.0** at commit `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e` since I13; 2.4.x presets/dedicated checkout belong to I14 and must not be advertised. `src/compat/project_config.rs` owns resolved-root config parsing, strict lifecycle validation/duplicate detection and envelope escaping; `references.rs` builds the read-only indexed working set; `lifecycle_cmd.rs` is read-only. Accepted divergences remain `doctor` reference health (I13-D-13), sanitized/escaped reference text (I13-D-17) and excluded `skip_specs` rendering (I13-D-19). No config daemon/cache, network, clone or process spawn is added.
- Every pinned surface has exactly one ledger row. Never add a row to satisfy a gate and never mark `implemented-pass` without a real evidence locator.
- The registry hash in `src/compat/completion/assets/command-registry.json` is pinned in the ledger; changing the registry changes the baseline.
- `cargo test --test parity` is the structural gate; `PENTAPRO_PARITY_STRICT=1 cargo test --test parity` fails on any unreferenced matrix row. The parity test checks the frozen 2.2.0 base plus a change-scoped I13 overlay before acceptance and the merged 2.3.0 base after acceptance, retaining the historical 2.2.0 registry snapshot.
- Adding a CLI flag, environment variable or output field that the pinned surface does not have is a compatibility divergence. Measure or extend through observation first (see the archive-planning method), not by adding a dry-run.

## 3. Test on the platform that can see the code

- **Declare every integration test** in `Cargo.toml` as `[[test]]`. An undeclared `test/*.rs` compiles nowhere and never runs.
- A file gated with `#![cfg(windows)]` is invisible to Linux clippy. Run the target lint before shipping: `cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, and `cargo check --tests --target x86_64-pc-windows-msvc`.
- POSIX-only suites are gated off Windows on purpose; Windows coverage comes from `test/windows_journeys.rs`. A journey test must be executed at least once before it can be cited as evidence.
- The differential harness (`test/differential.py`) needs a pinned OpenSpec checkout; when the oracle is absent, record the harness as not re-executed instead of implying a pass.
- Measure exit codes without a pipe: `cmd >out 2>err; echo $?`.

## 4. Produce reproducible evidence

- Performance: `python3 scripts/engine/perf.py --binary target/release/pentapro --output <run>/performance.json`. Archive planning is measured at the transaction boundary with `strace` (lock to first journal write); no dry-run surface exists.
- Security: `python3 scripts/engine/advisory_review.py --lock Cargo.lock --db <pinned advisory-db> --db-commit <sha> --output <run>/advisory-review.json`. Exit 1 means a locked version matches an applicable advisory; upgrade or record an explicit disposition. Exit 2 means the database input failed closed. Run `--help` or a fixture test before trusting a result; the CLI removes a stale output only after parsing.
- Release: `python3 scripts/engine/release_manifest.py --output dist/` writes the manifest, licence inventory, CycloneDX SBOM, notices and checksums. Regenerate the capability matrix with `--commit <sha>`; the version is read from `Cargo.toml`.

## 5. Respect the release gate

`Cargo.toml`, `Cargo.lock` and `pentapro --version` report a candidate `1.0.0` only after parity, cross-platform, distribution, licence, performance, verification and review gates pass. A candidate is not a release: tag, release, deployment and registry publication stay separately authorized. The facade keeps reporting the pinned OpenSpec target (2.3.0 since I13).

## 6. Definition of done

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo test
PENTAPRO_PARITY_STRICT=1 cargo test --test parity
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
