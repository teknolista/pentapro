# PROOF — I4 verification plan

## Required before implementation starts

- Spec review completed with blocking findings resolved.
- Command/option matrix, supported/unsupported cases, and oracle source pinned.

## Required for acceptance

- RED/GREEN tests for each behavior group.
- `cargo fmt --all --check`, `cargo clippy --locked --offline --all-targets -- -D warnings`, `cargo test --locked --offline`.
- Differential evidence against pinned OpenSpec 2.2.0 for in-scope cases (Node versions recorded).
- Negative/unsupported-case tests (invalid config, ambiguous root, bad markers, permission boundaries where feasible).
- `scripts/validate_collection.py`, `scripts/run_skill_evals.py --check-cases`, `git diff --check`.
- Independent spec, verification, and review gates on fixed snapshot.

## Evidence limits to report honestly

- Linux exercised unless additional OS evidence is produced.
- Finite corpus; no claim of complete upstream parity beyond in-scope matrix.
- Any unexercised permission/race/migration case remains unverified, not passed.
