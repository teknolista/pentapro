# PRODUCTION — operation of the readiness evidence

## Advisory review

```sh
git clone --depth 1 https://github.com/rustsec/advisory-db.git /tmp/advisory-db
DB=$(git -C /tmp/advisory-db rev-parse HEAD)
python3 scripts/engine/advisory_review.py --lock Cargo.lock --db /tmp/advisory-db \
  --db-commit "$DB" \
  --output docs/agents/runs/<run>/advisory-review.json
```

Exit `0` means no locked version matches an applicable advisory, `1` means at least one finding must be fixed or explicitly dispositioned. The clone is a review input, never a build or runtime dependency. Record the database revision next to the output.

## Performance

```sh
cargo build --release --locked
python3 scripts/engine/perf.py --binary target/release/pentapro \
  --output docs/agents/runs/<run>/performance.json --iterations 10
```

The archive-planning scenario needs `strace`; when it is missing or ptrace is denied the report lists planning under `not_measured` and does not invent a value. The measured interval starts after validation, at the exclusive lock. Timing applies to the recorded reference environment only.

## Install, upgrade, remove and rollback

Each certified runner executes the same sequence after `cargo build --release --locked`: copy the artifact into a temporary prefix, run `--version`, replace it with the verified previous copy (upgrade/rollback), run again, delete it, and confirm an unrelated project directory still exists. The smoke proves artifact handling; it is not an OS package-manager integration.

## Version gate

`1.0.0` is written to `Cargo.toml`/`Cargo.lock` only after every 1.0 gate passes. `compat openspec version` continues to report the pinned `2.2.0`. Tagging, releasing and deploying remain separate authority.

## Limits

- Windows hard-link counting and process-tree cleanup limits are unchanged from I9.
- The advisory review is not a legal opinion and does not cover unpublished or private advisories.
- CI install smoke is not a signed-package verification.
