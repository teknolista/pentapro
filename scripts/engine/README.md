# Engine release tooling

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
python3 scripts/engine/perf.py --binary target/release/pentapro --output docs/agents/runs/<run>/performance.json
```

Timings apply to the recorded reference environment; the harness reports
p50/p95 and never turns an observation into a universal speed claim.
