# PRODUCTION — I9 platforms, distribution and operation

## Scope

I9 turns the accepted local Engine into a distributable 1.0 candidate. It adds no daemon, hosted service, telemetry, background process or runtime network dependency. The binary remains a single synchronous executable. I9 adds no subprocess surface; the accepted I4 `store setup --init-git`, I5 `workset open` and I6 `receipt exec` effects remain unchanged. Project data stays in readable files.

## Platform matrix

| Platform | Target triple | Tier | Pinned runner | Evidence |
| --- | --- | --- | --- | --- |
| Linux x86_64 | `x86_64-unknown-linux-gnu` | Certified 1.0 | `ubuntu-24.04` | Native build, full Rust suite, black-box CLI journeys |
| macOS arm64 | `aarch64-apple-darwin` | Certified 1.0 | `macos-14` with an `uname -m` arm64 assertion (a replacement arm64 image is recorded if needed) | Native build, full Rust suite, black-box CLI journeys |
| Windows x86_64 | `x86_64-pc-windows-msvc` | Certified 1.0 | `windows-2022` | Native build, full Rust suite, black-box CLI journeys |
| Linux aarch64 | `aarch64-unknown-linux-gnu` | Build-only | cross-build (no native runner) | Compiles; no certification claim |
| macOS x86_64 | `x86_64-apple-darwin` | Build-only | cross-build (no native runner) | Compiles; no certification claim |
| Windows aarch64 | `aarch64-pc-windows-msvc` | Roadmap | none | No 1.0 support or artifact promise |

The target specification §8.1 proposed Linux aarch64 and macOS x86_64 as 1.0 priorities. I9 narrows certification to the three native-runner targets above; that narrowing is an explicit approved divergence (I9-D-10), not a silent omission.

Tier rules:

- **Certified** means a native runner executed the full suite and the representative journeys on the exact commit, target triple, toolchain and runner image recorded in the run evidence.
- **Build-only** means the target compiles but no native behavioural certification is claimed.
- **Roadmap** means no support claim and no artifact promise.
- A platform row never becomes certified because a different OS passed, because a cross-compile succeeded, or because a check was skipped.

## CI and toolchain

- Rust `1.100.0`, edition 2024, `--locked` builds.
- CI matrix: `ubuntu-24.04` (x86_64), `macos-14` with an arm64 assertion and `windows-2022` (x86_64) for `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and the black-box journeys that are portable.
- The macOS job asserts the observed architecture before calling itself certified; a wrong-architecture runner fails rather than silently downgrading the claim.
- The existing collection validation workflow and the Engine workflow remain separate. I9 may add a platform matrix job but must not weaken the existing gates.
- Node is required only for the manual differential harness; CI does not build the Node oracle. Differential parity is Linux/POSIX-only; macOS/Windows use native behavioral journeys. A differential run records its Node version and oracle commit.
- Caches may store Cargo downloads and build output, never source, credentials or accepted records.
- A platform job that cannot run (runner outage, unavailable toolchain) is `unavailable`, not passing.

## Platform behaviour

| Area | Linux | macOS | Windows |
| --- | --- | --- | --- |
| Config/data paths | XDG or `$HOME` fallback | `$HOME`/XDG-equivalent | `%APPDATA%`/`%LOCALAPPDATA%` equivalents |
| File modes | `0600`/`0700` where accepted | POSIX modes | Documented ACL/inheritance behaviour; no false `0600` claim |
| Symlink/hard-link checks | Native | Native | Native where supported; junction/reparse behaviour documented |
| Atomic replace | temp + fsync + rename | temp + fsync + rename | temp + replace/rename semantics documented |
| Advisory/exclusive lock | Existing I6 exclusive lock file | Existing I6 exclusive lock file | Existing I6 exclusive lock file and documented fallback |
| Process groups | POSIX process group | POSIX process group | Job-object/process-tree limits documented; no POSIX claim |
| Shell completion | bash/zsh/fish paths | bash/zsh/fish paths | PowerShell/cmd paths; unsupported shells refused |
| Editor/openers | `$EDITOR`/OS opener | `$EDITOR`/`open` | `%EDITOR%`/`start`-equivalent, no shell injection |
| Text | LF | LF | CRLF accepted; output stable and documented |

The implementation must not add a platform-specific native dependency beyond the approved `crossterm` decision (I9-D-06). If a platform cannot support a required behavior safely, the row becomes an explicit divergence or an unsupported-feature diagnostic, never a silent fallback.

## Distribution

### Artifacts

A release build produces, per certified target:

- `pentapro` (or `pentapro.exe`) built with `--release --locked`;
- `SHA256SUMS` covering every artifact;
- `LICENSE`, `src/OPENSPEC-LICENSE` and the third-party notices;
- a dependency licence inventory;
- a deterministic CycloneDX 1.5 JSON SBOM;
- release notes and the capability/compatibility matrix generated from the parity ledger.

Artifact names include the version, target triple and commit short SHA. The manifest records the full commit, toolchain, target, profile and checksums. `scripts/engine/release_manifest.py` (stdlib only, outside the collection validator's scope) generates the inventory, SBOM and checksums; the release build uses path remapping/strip where supported and scans artifacts for local paths and credentials before publication.

### Install, upgrade, remove and rollback

- **Source:** `cargo install --path . --locked` or `cargo build --release --locked`; the README records the supported toolchain.
- **Binary:** copy the target artifact to a user-selected directory on `PATH`; verify `SHA256SUMS` before use.
- **Upgrade:** replace the binary after verifying the new checksum; project files and records are untouched.
- **Remove:** delete the binary; never delete `pentapro/`, `openspec/`, `.pentapro/` or `docs/agents/` project data. Documented cleanup is manual and explicit.
- **Rollback:** reinstall the previous verified artifact; project formats remain readable because I1–I9 preserve accepted formats. A format migration, if ever introduced, needs its own change, backup and dry-run.
- The release installer does not edit shell profiles, global configuration, hosts or Git configuration. The accepted explicit `completion install`/`uninstall` command retains its documented shell-profile behavior; `store setup --init-git` retains its scoped Git effect.

### Channels and authority

- Source/Cargo and CI-built artifacts are the supported 1.0 channels.
- The macOS 1.0 channel is source/Cargo plus unsigned CI artifacts unless a separate signing/notarization decision is approved. If signed/notarized binaries are distributed, the signing identity, notarization result and verification evidence are required under G-DIST.
- Publishing to crates.io, GitHub Releases, Homebrew, Scoop, WinGet or a Linux repository requires G-RELEASE authority. I9 prepares and verifies artifacts; it does not publish by default.
- A tag, release, merge or deployment is an external operation and is recorded separately from the commit.

## Licensing and SBOM

- The Engine is MIT. The OpenSpec notice is preserved. Third-party notices are complete for every distributed artifact.
- The licence inventory is generated from `Cargo.lock`/`cargo metadata`; an unknown or missing licence fails the licence gate until the developer records an explicit disposition in the release manifest.
- The SBOM is deterministic CycloneDX 1.5 JSON: fixed `serialNumber` derived from the Engine version and source commit (SHA-256 formatted as a UUID-shaped value), no wall-clock `metadata.timestamp`, and stable dependency ordering. Its dependency set and versions are verified against the lockfile.
- The Engine does not interpret legal compatibility or relicense third-party material.

## Performance

### Reference environment

Record OS, kernel, CPU, memory, disk type, Rust version, build profile, commit and binary size in a named reference-environment record before measuring. A measurement without its environment is not reusable evidence.

### Scenarios and budgets

| Scenario | Input | Budget (guardrail) |
| --- | --- | --- |
| `--version` fresh process | release binary | p95 ≤ 30 ms on Linux |
| `list` | 100 changes / 1,000 artifacts | p95 ≤ 150 ms cold; warm measured with OS cache |
| `show` | one medium change/spec | p95 ≤ 150 ms |
| `status` / `task next` | 100 changes / 1,000 artifacts | p95 ≤ 150 ms cold; ≤ 75 ms warm where warm means the OS file cache (no Engine cache) |
| `validate --all` | 10,000 requirements / 100 changes / DAG and links | p95 ≤ 2 s on the reference hardware |
| Peak RSS | the 10,000-requirement corpus | ≤ 150 MiB |
| Archive planning | one medium change | p95 ≤ 150 ms |
| Archive execution | one medium change | measured and reported; no separate fixed budget |
| Binary size | release per target | ≤ 25 MiB |

Bounded-parallelism gain and the target-spec ≥2× aspiration are measured and reported, but neither is a 1.0 gate. The `list`, `show` and archive-planning p95 values are non-gating observations; the §9.2 commitments are startup, status/next, validate --all, RSS and binary size. The Engine owns no persistent cache; a "warm" result means a repeated run with the OS file cache, and the §9.2 cache-hit goal is an explicit design divergence. Budgets are guardrails from the target specification, not universal claims. A miss is recorded with the environment, cause and a decision; thresholds are not silently relaxed. A CI smoke job may use wide guardrails to catch gross regressions, but CI timing is not the certification measurement.

### Method

- Warm-up plus repeated fresh-process runs; report p50 and p95, not a single sample.
- No network during measurement; use generated synthetic projects and a fixed filesystem location.
- Measure before optimizing; record the baseline in the run directory. Re-run after material changes.
- No unsafe or correctness-reducing optimization. A new dependency for benchmarking requires approval.

## Release procedure

1. Freeze the reviewed source snapshot and confirm the parity ledger has no required row lacking evidence.
2. Run the full local gates and the certified-platform CI matrix.
3. Build artifacts, checksums, licence inventory, SBOM and release notes.
4. Run install/upgrade/remove/rollback smoke journeys on each certified platform.
5. Record performance measurements and the reference environment.
6. Obtain independent verification and review, then explicit developer result acceptance.
7. Only with separate G-RELEASE authority: create the tag/release, publish artifacts and verify the published identity.
8. Record the release operation and its observation separately from the commit and from the change archive.

## Support and recovery

- Unsupported platforms, commands, options and approved divergences return explicit diagnostics with a fix or the supported alternative.
- Interrupted archive/schema writes leave inspectable staged/temporary state; the Engine reports it and does not auto-repair or auto-delete.
- Corrupt or unsafe records fail closed; preserved bytes are not overwritten. Recovery is an explicit action under the accepted transaction/backup contract.
- Removing the binary never removes project specifications, accepted records or run evidence.
- No telemetry, background update check or remote support channel is installed.

## Operational limits

- No guarantee of power-loss durability or multi-file atomicity; staged writes and journals make effects inspectable.
- No remote, CI, registry or release truth is established by the Engine.
- No legal licence interpretation, model availability, host capability or semantic specification correctness is proven.
- Windows/macOS behavior is certified only on the recorded tiers; other targets remain build-only or roadmap.
