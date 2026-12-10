# Advisory recheck — 2026-12-10

Closes the I10 review finding that the advisory CLI crashed at the final snapshot.

## Inputs

| Field | Value |
| --- | --- |
| Lockfile | `Cargo.lock` (85 locked packages) |
| Database | `rustsec/advisory-db` |
| Database revision | `b6bd079d7ce4e1ea314929f0f34728f9a4bef488` |
| Advisories in database | 1,620 |
| Advisories matching a locked package | 18 |
| Findings | 0 |
| Status | `pass` |
| Informational advisories | 5 (`unsound`: `anstream`, `lock_api`, `mio`, `rustix`, `smallvec`) |

## Command

```sh
python3 scripts/engine/advisory_review.py --help
DB_DIR=/tmp/opencode/advisory-db
git -C "$DB_DIR" checkout --detach b6bd079d7ce4e1ea314929f0f34728f9a4bef488
test "$(git -C "$DB_DIR" rev-parse HEAD)" = b6bd079d7ce4e1ea314929f0f34728f9a4bef488
python3 scripts/engine/advisory_review.py --lock Cargo.lock --db "$DB_DIR" \
  --db-commit b6bd079d7ce4e1ea314929f0f34728f9a4bef488 \
  --output docs/agents/runs/engine-i10-reconciliation/advisory-recheck.json
```

Observed checkout: `b6bd079d7ce4e1ea314929f0f34728f9a4bef488`. `--help` exits 0 and the review exits 0 with `status: pass`. The result matches the I10 record: zero findings and the same five informational advisories. The `serde_json` remediation to `1.0.157` remains in `Cargo.lock`.

## Regression coverage

`scripts/tests/test_advisory_review.py` now exercises:

- `--help`/argument parsing;
- successful output and stale-result replacement;
- exit 1 on an applicable finding;
- exit 2 with `failed closed` and removal of a stale output for a missing database;
- preservation of an existing output when argument parsing fails.

Raw result: [advisory-recheck.json](advisory-recheck.json).

## Limits

This is one pinned database revision and the current lockfile. It is not a legal opinion, exploitability proof or future-advisory monitoring.
