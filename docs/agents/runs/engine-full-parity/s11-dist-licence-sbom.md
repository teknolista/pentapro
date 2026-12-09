# S11 distribution/licence/SBOM evidence (2026-12-09)

## Tooling

- `scripts/engine/release_manifest.py` (stdlib only) reads `cargo metadata --locked`, `rustc -Vv`, the Git commit and a release binary.
- It fails on an unknown/missing dependency licence; no network call is made.

## Executed evidence (Linux x86_64 host)

```
cargo build --release --locked
python3 scripts/engine/release_manifest.py --output /tmp/opencode/i9-dist
```

- Artifacts: `pentapro`, `manifest.json`, `dependency-licenses.json`, `sbom.cdx.json`, `LICENSE`, `OPENSPEC-LICENSE`, `SHA256SUMS`.
- `sha256sum -c SHA256SUMS` → **all OK**.
- Manifest: version `0.1.0`, commit `43f833fc8a73…`, target `x86_64-unknown-linux-gnu`, profile `release`, toolchain recorded.
- Dependency licences: **86 dependencies, 0 unknown**.
- SBOM: CycloneDX 1.5, **86 components**, serial `urn:uuid:…` derived from version+commit, **no timestamp field**.
- Determinism: a second run produced byte-identical `sbom.cdx.json` and `dependency-licenses.json`.
- Binary size: **14.56 MiB** (within the 25 MiB guardrail).
- Local smoke: binary runs `--version`, replacement (upgrade) runs again, removal deletes only the binary.

Unit tests: `scripts/tests/test_release_manifest.py` (5 tests) cover UUID determinism, SBOM sorting/no timestamp, unknown-licence detection, checksums/artifacts and notice copying.

## Limits

- Only the Linux x86_64 artifact was produced. No macOS/Windows artifacts, CI run IDs or cross-platform install/upgrade smoke exist yet.
- The version remains `0.1.0`; no 1.0 claim and no tag, upload or publication was made.
- SBOM and licence inventory are structural evidence, not legal advice.

## Third-party notices and rollback smoke (2026-12-09)

- `release_manifest.py` now writes `THIRD-PARTY-NOTICES.md` from the same
  `cargo metadata --locked` inventory, and it is covered by `SHA256SUMS` and the
  manifest artifact list. The notices are an inventory, not a legal ruling.
- A previous-artifact rollback smoke was executed with a release build from
  committed HEAD `43f833fc8a73b323d7d1ecff79870ee0e5dd7224` (pre-I9 worktree,
  SHA-256 `2168e58d…`) and the current I9 working-tree binary.
  - Current binary created a run record and a one-task plan.
  - The previous binary was installed, reported `pentapro 0.1.0`, read the plan
    with `task plan show --json` (`valid: true`, one task) and resolved
    `task next --json` to task `t1`.
  - The run/plan record hashes were unchanged before and after the previous
    binary read.
  - The current binary was reinstalled and read the same plan again.
- This proves a cross-commit previous-artifact read/rollback journey on Linux;
  it does not prove macOS/Windows or a future format migration.

## Per-target release builds in CI (2026-12-09)

Run [48427361067](https://github.com/teknolista/pentapro/actions/runs/48427361067) built
`cargo build --release --locked` on all three certified runners after the
native suite passed.

| Target | Runner | Size (bytes) | Size (MiB) | SHA-256 |
| --- | --- | ---: | ---: | --- |
| Linux x86_64 | Ubuntu 24.04 | 15,269,456 | 14.56 | `4a6d3481f6fb274b121d9a633b758bdcb3a19cca4ec5ed1a614db3dcdf493f9b` |
| macOS arm64 | macOS 26.7.2, arm64 | 13,758,864 | 13.12 | `93aa67f8545ca0de8a99e680d630a69447d5a285ee2549b04a918cdc2c3a4f52` |
| Windows x86_64 | Windows 10.0.20348.5870 | 13,896,192 | 13.25 | recorded by the CI `Get-FileHash` step |

All three are below the 25 MiB guardrail. The Linux artifact remains the only
one with a full manifest/checksum/SBOM/notices container; the CI builds prove
the certified targets produce release binaries but are not uploaded release
artifacts.
