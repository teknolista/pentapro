# PROJECT — Pro5 Linux test installer

## Existing boundaries and preserved contracts

- `src/compat/version_check.rs` owns the OpenSpec-compatible `install`/`version --check` facade and must not change: its `OPENSPEC_*` environment names, OpenSpec installer base and 2.4.1 behavior are pinned compatibility surface. There is no top-level `pro5 install`; the compat command is reached as `pro5 compat openspec install` (or `openspec install` through the shim). The new Pro5 distribution channel is separate and uses `PRO5_*` variables.
- `src/bin/openspec.rs` resolves the sibling `pro5` binary by fixed name; the new archive/installer must install both names together and must not offer custom main-binary renaming.
- `scripts/engine/release_manifest.py` remains the owner of manifest, license inventory, CycloneDX SBOM, notices and base checksums in `<64 lowercase hex>  <name>\n` sorted format; `scripts/engine/README.md` documents release tooling. A new packaging helper extends its output into target-specific release assets without altering its existing default outputs; copied metadata remains verbatim (its internal `sbom`/artifact references keep `release_manifest` local names, not the published prefixed names; published `SHA256SUMS` is the name binding).
- `.github/workflows/engine.yml` remains the push/PR validation workflow; the new `.github/workflows/release.yml` owns tag-triggered publication and must not run on ordinary pushes. Existing action pins use SHA-pinned checkouts and `persist-credentials: false`; repository `GITHUB_TOKEN` must be allowed to create/upload/publish releases (`contents: write` on the release job); a 403/permission failure blocks publication without claiming success.
- Repository scripts are tracked in `docs/script-inventory-manifest.json` and `docs/reference/factory-script-inventory.md`; new installer/helper/test files must be classified there.

## Decision record

### INS-D1 — Distribution channel: GitHub Releases + raw-main installer

- **Status:** Proposed (within developer-authorized strategy; implementation proceeds after spec review).
- **Context and constraints:** repository is public under `teknolista/pentapro`; user wants a GitHub-hosted channel analogous to OpenSpec; no custom domain/infrastructure or package-manager publication is authorized; existing `cargo install` requires a checkout and Rust 1.100.
- **Alternatives considered:** (a) publish only `cargo install --git`/source instructions — rejected, not a standalone installer/download; (b) custom domain/GitHub Pages — rejected, requires DNS/infra ownership not requested; (c) package managers (Homebrew/Scoop/WinGet/npm) — rejected for this test slice, each needs separate accounts/validation/authority; (d) GitHub Releases assets plus `scripts/install/install.sh` bootstrapped from raw `main` — selected.
- **Decision and rationale:** host the installer at `scripts/install/install.sh` (raw main URL), release archives/checksums as GitHub release assets, and pin via `PRO5_VERSION`; zero new infrastructure, directly testable from this repository.
- **Consequences, tradeoffs and risks:** raw `main` bootstrap is mutable between releases; users can pin `PRO5_VERSION` but the script itself comes from `main` (same model as OpenSpec README); GitHub availability/network required; no custom branding URL. Revisit with a domain or signing in PDP-01.
- **Affected requirement/component IDs:** INS-R1, INS-R2, INS-R4, INS-R5.
- **Reconsideration trigger:** need for a stable non-GitHub URL, signed/attested installs, or non-Linux channels.

### INS-D2 — Supported target: Linux x86_64 glibc only with PATH-fake test seams

- **Status:** Proposed.
- **Context and constraints:** CI has certified Linux x86_64 (`ubuntu-24.04`), macOS arm64 and Windows x86_64; developer asks for Linux-only test installers now; only glibc Linux is built in CI and no musl artifact exists.
- **Alternatives considered:** (a) reuse OpenSpec's multi-platform installer with Pro5 asset names — rejected because it would advertise or mis-map unbuilt musl/macOS/Windows assets; (b) build extra targets now — rejected, requires new runners/toolchains/verification outside request; (c) explicit Linux x86_64 glibc v1 installer rejecting others — selected.
- **Decision and rationale:** detect `uname -s`/`uname -m` and glibc via `getconf GNU_LIBC_VERSION`/`ldd` checks; reject other hosts with explicit messages before any download. Tests use PATH-prefixed fake `uname`/`getconf`/`ldd` executables rather than production test hooks; future platforms add assets and branches under a separate change.
- **Consequences, tradeoffs and risks:** non-Linux users keep `cargo build/install` source route; musl/Alpine users unsupported for now; unsupported-host tests must exist so the script never silently installs an incompatible binary.
- **Affected requirement/component IDs:** INS-R1, INS-R6.
- **Reconsideration trigger:** Linux arm64/musl, macOS or Windows artifacts built and verified in CI.

### INS-D3 — Archive contents, verbatim metadata, checksum format and replacement guarantee

- **Status:** Proposed.
- **Context and constraints:** standalone users need both commands for the compatibility facade; the `openspec` shim locates sibling `pro5` by fixed name; `release_manifest.py` currently produces a single `pro5` binary and target-neutral metadata names; POSIX rename is atomic per path, not across two files.
- **Alternatives considered:** (a) publish only raw `pro5` and tell users to build the shim separately — rejected, inconsistent with `cargo install` installing both; (b) publish two independent bare assets — possible but adds two checksum/atomicity steps; (c) deterministic `.tar.gz` containing `pro5` and `openspec` plus prefixed verbatim metadata assets and one `SHA256SUMS` — selected; (d) multi-file journaled install — overkill/unsupported for a two-binary installer, instead staged backup/restore with explicit crash-window limit.
- **Decision and rationale:** archive `pro5-linux-x64.tar.gz` holds exactly `pro5` and `openspec` (regular files, 0755, normalized metadata, gzip mtime 0). Metadata from `release_manifest.py` is copied verbatim to `pro5-linux-x64.<name>` assets; `LICENSE`/`OPENSPEC-LICENSE` copied unchanged when present; `SHA256SUMS` sorted `<64 lowercase hex>  <filename>\n` covers all published files except itself. Installer validates every checksum line has that shape, rejects duplicate filename entries, requires exactly one line for `pro5-linux-x64.tar.gz`, validates archive members exactly equal `{pro5, openspec}`, extracts only those names into a fresh staging dir, rejects symlink/non-regular files, backs up existing regular targets, moves replacements same-directory (atomic per file) and on replacement failure restores both backups, reporting restore failure explicitly. Existing target directories/symlinks/other non-regular files are refused before replacement. A crash/SIGKILL between the two renames can leave a mixed pair; no journaling/multi-file atomicity is promised.
- **Consequences, tradeoffs and risks:** archive format requires `tar` on install; copied manifest keeps internal local names (`sbom.cdx.json`, unprefixed artifact entries) — documented metadata limitation, files hashed by published `SHA256SUMS`; no custom install name option (preserves shim invariant); replacement failures can restore except actual crash window; Windows/macOS archives later need their own naming rules.
- **Affected requirement/component IDs:** INS-R1, INS-R3, INS-R6.
- **Reconsideration trigger:** release needs signed archives, multiple Linux targets in one release, a shim that resolves renamed siblings, or multi-file transactional install.

### INS-D4 — Test release version, `latest` ordering and workflow publication semantics

- **Status:** Proposed.
- **Context and constraints:** `Cargo.toml` reports candidate `1.0.0`; repo records treat tagging/release as separate authority; user explicitly authorizes publishing a Linux test installer/download and a local install test; no GA 1.0 release is authorized.
- **Alternatives considered:** (a) tag `v1.0.0` as a normal release — rejected, would imply GA 1.0 and conflict with candidate status; (b) locally serve artifacts only — rejected, user asked to distribute from GitHub like real projects and test the public flow; (c) tag `v1.0.0-test.1` as a GitHub prerelease with Linux x64 assets only, marked pre-release, published by a tag-triggered workflow — selected.
- **Decision and rationale:** shared strict tag grammar (`v<major>.<minor>.<patch>[-prerelease]`); workflow triggered only on `v*` tags, on `ubuntu-24.04`, validates via tested `package_release.py --check-tag` against `Cargo.toml` core, runs gates, packages, smoke-tests installer from packaged output over loopback, creates/reuses a draft (refusing an already-published release), uploads non-`SHA256SUMS` assets with `--clobber` (draft only), uploads `SHA256SUMS` last, verifies the uploaded asset set matches packaged filenames, then publishes; suffixed tags are pre-releases. Top-level `contents: read`; release job `contents: write`. No auto-tagging or branch-push trigger. Installer `latest` uses Atom feed order, extracts unique valid tags, stable tier first then prerelease tier (any complete stable beats any complete prerelease regardless of age; within tier feed order), probes `SHA256SUMS` with 404 skipping and other failures failing closed, and handles prerelease-only feeds so `v1.0.0-test.1` installs by default now. `PRO5_DOWNLOAD_URL` bypasses feed resolution.
- **Consequences, tradeoffs and risks:** `v1.0.0-test.1` is public/permanent history (do not move/delete after publication); failed workflow leaves a draft or no release, never an incomplete published release; re-running a failed workflow reuses a draft for same tag and never overwrites a published release; tag creation must occur only after accepted delivery; workflow depends on repository Actions token release permissions (fails closed on 403); stable-first tiering means a very old complete stable outranks a newer prerelease by design.
- **Affected requirement/component IDs:** INS-R2, INS-R3, INS-R5.
- **Reconsideration trigger:** actual GA release authorization, tag convention change, need for manual dispatch/re-publication, or SemVer-vs-feed ordering requirement.

### INS-D5 — Non-mutating PATH guidance

- **Status:** Proposed.
- **Context and constraints:** Linux default install dir `~/.local/bin` may not be on every user's `PATH`; repository norms avoid silently changing global host configuration; user asked for Linux installer only (no Windows registry behavior to mirror).
- **Alternatives considered:** (a) edit shell startup files automatically — rejected, surprising mutation of user global config; (b) require caller to pre-add PATH — rejected, poor UX; (c) print exact `export PATH=...` hint when missing — selected.
- **Decision and rationale:** install into deterministic directory and print an actionable hint; never write dotfiles. Idempotent install path is known via `PRO5_INSTALL_DIR`.
- **Consequences, tradeoffs and risks:** first-time users must add PATH manually; script output must not leak values or make misleading claims; README documents default directory.
- **Affected requirement/component IDs:** INS-R1, INS-R4.
- **Reconsideration trigger:** approved shell-integration feature requested separately.

### INS-D6 — Keep compatibility `install` untouched and document the distinction

- **Status:** Proposed.
- **Context and constraints:** `src/compat/version_check.rs` maps the OpenSpec-compatible `install` command (`pro5 compat openspec install` / `openspec install`) to upstream OpenSpec installer/releases with `OPENSPEC_*` variables and `openspec` naming; parity tests pin that behavior. There is no top-level `pro5 install`, and non-technical users might conflate the compat command with Pro5's own installer.
- **Alternatives considered:** (a) repurpose the compat `install` command to download Pro5 — rejected, breaks pinned OpenSpec 2.4.1 compatibility and its env/output contract; (b) add a new native `pro5` self-install command — out of scope/complexity; (c) keep compat `install` unchanged and document that Pro5's standalone installer is the README shell command — selected.
- **Decision and rationale:** zero Rust/CLI/parity changes; README text near install instructions clarifies the distinction without claiming `pro5 install` exists.
- **Consequences, tradeoffs and risks:** compatibility users retain existing OpenSpec `install` behavior; documentation must use the exact compat invocation, not a nonexistent top-level command; future unification needs its own compatibility change.
- **Affected requirement/component IDs:** INS-R4, INS-R6.
- **Reconsideration trigger:** developer requests native Pro5 self-install behavior with explicit parity impact decision.

### INS-D7 — Integrity model, source validation and testable transport fallbacks

- **Status:** Proposed.
- **Context and constraints:** release asset and `SHA256SUMS` share origin; transport must be HTTPS (or loopback HTTP for fixture tests); OpenSpec installer establishes source-validation pattern; no signing keys/provenance infrastructure is authorized.
- **Alternatives considered:** (a) accept any URL/scheme — rejected, plain remote HTTP could swap both binary and checksum; (b) add signature verification now — rejected, requires key management/release signing work under PDP-01; (c) HTTPS/loopback-only parsing of host (rejecting userinfo and malformed ports), same-origin SHA-256 verification, documented integrity-only limit — selected.
- **Decision and rationale:** POSIX `check_source` mirrors OpenSpec's host-aware checks; strict `<64hex>  file` checksum parsing with duplicate/malformed rejection; member validation and regular-file checks before execution; checksum computed before extraction/execution; existing binary preserved on failure or restored on replacement failure; no `curl -k`, no config weakening. Transports use `curl` when present else `wget`; checksum uses `sha256sum` else `shasum -a 256`; probe status distinguishes 404 (skip) from other failures; missing tools fail clearly before effects.
- **Consequences, tradeoffs and risks:** GitHub TLS + repository/release compromise trust remains; checksum catches corruption/truncation/mirror mistakes, not a malicious publisher; users should pin `PRO5_VERSION` for reproducibility; wget/shasum fallback path must be exercised via PATH-controlled tests.
- **Affected requirement/component IDs:** INS-R1, INS-R2, INS-R6.
- **Reconsideration trigger:** supply-chain hardening/signing authorized (PDP-01/PDP-08).

## Risks and mitigations

- **Workflow YAML, permission or `gh` upload ordering defect:** static tests assert structure/order/permissions; tag validation helper has unit tests; hosted run is exercised by the authorized test tag; draft-then-publish and asset-set check prevent incomplete public release; published-release reuse refusal protects history.
- **Installer portability/fallback bug in POSIX shell:** write strictly POSIX `sh`, avoid bashisms/associative arrays, test with local fixture server and PATH-faked tools/hosts under `sh`; only advertise Linux x86_64 glibc.
- **Two-file replacement failure:** staged backups plus restore attempt for replacement failures; failure-injection test with old and new distinct bytes; documented crash window between renames.
- **Release asset naming mismatch with installer:** package/helper tests assert exact archive name, metadata names, checksum grammar/selection; hosted smoke installs from packaged output before publish; live install test verifies end-to-end.
- **Accidental Rust/parity surface drift:** tasks restrict writes to scripts/workflow/README/docs/new change records; final diff inspection confirms no `src/`/`test/`/Cargo/parity changes; mandatory Cargo gates including Windows target recorded.
- **Overclaiming support/trust:** README and proof state Linux x64 glibc test-only, pre-release, mutable raw-main bootstrap, no signing; no GA release claim; metadata verbatim limitation documented.
- **Permanent public tag typo or bad release:** workflow validates tag grammar/core against Cargo version and runs gates before draft; only create/push `v1.0.0-test.1` once after local verification passes; published release reuse is refused.
