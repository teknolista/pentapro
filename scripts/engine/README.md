# Pro5 release tooling

`release_manifest.py` builds a deterministic release manifest, dependency
licence inventory and CycloneDX 1.5 SBOM from Cargo metadata, the lockfile and a
built binary. It is stdlib-only and performs no network call.

```sh
cargo build --release --locked
python3 scripts/engine/release_manifest.py --output dist/
```

Outputs: the binary, `manifest.json`, `dependency-licenses.json`,
`sbom.cdx.json`, `THIRD-PARTY-NOTICES.md`, copied `LICENSE`/`OPENSPEC-LICENSE`
and `SHA256SUMS`.
The SBOM serial is derived from version + commit and no wall-clock timestamp is
written. An unknown or missing dependency licence fails the run; record an
explicit developer disposition before release. Publishing, tagging and
uploading remain separate authority.

`package_release.py` turns `release_manifest.py` metadata plus the built `pro5` and `openspec` binaries into deterministic Linux release assets and validates release tags against `Cargo.toml` (`v<version>` or `v<version>-<prerelease>`):

```sh
python3 scripts/engine/package_release.py --check-tag v1.0.0-test.1
python3 scripts/engine/package_release.py --metadata dist/meta \
  --binary target/release/pro5 --shim target/release/openspec \
  --asset pro5-linux-x64.tar.gz --prefix pro5-linux-x64 --output dist/release
```

Outputs: a deterministic `pro5-linux-x64.tar.gz` (regular `pro5` + `openspec`, mode 0755), verbatim target-prefixed copies of the metadata (`manifest.json`, `sbom.cdx.json`, `dependency-licenses.json`, `THIRD-PARTY-NOTICES.md`; optional `LICENSE`/`OPENSPEC-LICENSE`) and a sorted `SHA256SUMS` covering every asset except itself. Metadata is copied verbatim: internal manifest references keep `release_manifest.py`'s local names (for example `sbom.cdx.json`) while published names are bound by `SHA256SUMS`. `--check-tag` exits 0 for a matching tag and 1 for malformed or mismatched tags. The tag-triggered Linux release workflow builds and publishes these assets; tag, release and upload authority remain separate.

`capability_matrix.py` projects the parity ledger into `capability-matrix.md`
and `release-notes-draft.md`. It is deterministic; `--check` fails when the
committed artifacts are stale. Pass `--commit <sha>` so the generated header
names the source revision being certified.

`perf.py` measures the recorded release budgets against a generated corpus
(100 specs, 10,000 requirements, 100 changes, 1,000 artifacts). It is
stdlib-only, spawns one fresh process per sample, performs no network call and
writes a machine-readable result file.

```sh
cargo build --release --locked
python3 scripts/engine/perf.py --binary target/release/pro5 --output docs/agents/runs/<run>/performance.json
```

Timings apply to the recorded reference environment; the harness reports
p50/p95 and never turns an observation into a universal speed claim.

`advisory_review.py` reviews `Cargo.lock` against a local RustSec advisory
database checkout. It is stdlib-only and performs no network or subprocess
call; a missing, empty or malformed database exits 2 instead of reporting a
stale pass.

```sh
python3 scripts/engine/advisory_review.py --lock Cargo.lock \
  --db /path/to/advisory-db --db-commit <sha> --output docs/agents/runs/<run>/advisory-review.json
```

`merge_parity_overlay.py` merges an accepted change-scoped parity overlay into
the consolidated ledger. It supports the 2.3.0→2.4.1 transition and same-version
2.4.1 merges (I15–I19); the orchestrator removes the overlay only after review.
Pass `--check` to verify that an existing output already matches the merge.

```sh
python3 scripts/engine/merge_parity_overlay.py --base pentapro/proof/parity-ledger.json \
  --overlay pentapro/changes/archive/<change>/parity-ledger-<increment>.json \
  --output /tmp/opencode/merged.json --old-version 2.4.1 --new-version 2.4.1
```

`generate_completion_registry.mjs` is a manual build-time generator for the
embedded OpenSpec completion registry. It requires a built pinned OpenSpec
checkout (default `/tmp/opencode/openspec-upstream`) and supports `--check`
byte comparison instead of writing.

```sh
node scripts/engine/generate_completion_registry.mjs --oracle /path/to/openspec-checkout --check
```
