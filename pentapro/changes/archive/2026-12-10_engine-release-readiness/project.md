# PROJECT — design of the readiness closure

## Architecture

No new Engine command, flag, environment variable, runtime dependency or output shape is introduced. The closure adds evidence tooling and CI steps around the existing binary:

- `scripts/engine/perf.py` gains an archive-planning measurement. It observes the existing archive transaction externally with `strace`: the interval between creating the exclusive `.pentapro-engine.lock` and creating the first `.pentapro/archive/<txn>/` directory is the post-lock planning and staging preparation that precedes any project mutation. Validation and root resolution run before the lock and are covered by the `validate` scenario; the method records that boundary explicitly. No dry-run mode is added, so the compatibility surface stays exactly as pinned.
- `scripts/engine/advisory_review.py` is a stdlib-only reviewer. It parses the TOML front matter embedded in RustSec `RUSTSEC-*.md` files, compares each advisory's `patched`/`unaffected` requirement ranges with the locked versions from `Cargo.lock`, and fails on an applicable advisory. It never calls a network or a subprocess; the database revision is an input.
- `.github/workflows/engine.yml` gains one install/upgrade/remove/rollback smoke per target, executed after the release build on the same runner. The smoke copies the artifact into a temporary prefix, runs it, replaces it with the verified previous copy, runs it again, removes it, and asserts that an unrelated project directory survives.
- The version gate changes only `Cargo.toml`, `Cargo.lock` and the exact version assertion in `test/version.rs`.

## Data and formats

The advisory output is `{"schema_version": 1, ... "findings": [], "status": "pass"}`; it is recorded as both JSON and a human review. The performance record keeps its existing shape and adds one scenario plus a `methods` object. The parity ledger gains rows for `I9-PERF-07`, `I9-BOUND-12` and `I9-REL-01` that reference the new evidence.

## Decisions

- **RR-D-01** — Planning is measured by observing the existing transaction boundary rather than by adding a dry-run surface, because the pinned OpenSpec registry has no such flag and adding one would be a compatibility divergence.
- **RR-D-02** — The advisory review uses a pinned RustSec checkout and a local matcher instead of `cargo-audit`, because the tool is not installed and the review must be reproducible and offline after the checkout.
- **RR-D-03** — Install/upgrade/remove/rollback runs on each certified runner in CI rather than locally, because local Linux cannot certify macOS or Windows behavior.
- **RR-D-04** — `1.0.0` is a candidate version, not a release claim; publication remains a separate authority.

## Risks

- `strace` may be unavailable or denied by ptrace policy; the harness then records planning as not measured instead of inventing a value.
- Advisory ranges use Compound requirements and pre-release versions; the matcher supports the operators present in the database and fails closed on an unsupported range.
- CI install smoke adds runtime but no production dependency.
