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
committed artifacts are stale.
