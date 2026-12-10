# Dependency advisory review (2026-12-10)

Post-acceptance note (2026-12-10): the advisory CLI entrypoint regressed after this record; the corrected snapshot was rechecked in [engine-i10-reconciliation](../engine-i10-reconciliation/advisory-recheck.md). The `status: pass` result is unchanged.


Closes `I9-BOUND-12`.

## Inputs

| Field | Value |
| --- | --- |
| Lockfile | `Cargo.lock` (85 locked packages) |
| Database | `rustsec/advisory-db` |
| Database revision | `b6bd079d7ce4e1ea314929f0f34728f9a4bef488` (shallow clone, 2026-12-10) |
| Advisories in database | 1620 |
| Advisories matching a locked package | 18 |
| Withdrawn matching advisories | 0 |
| Reviewer | `scripts/engine/advisory_review.py` (stdlib only, no network, no subprocess) |
| Informational advisories on locked packages | 5 (`unsound`: `anstream`, `lock_api`, `mio`, `rustix`, `smallvec`) |

Method: the reviewer parses the TOML front matter embedded in every
`crates/*/RUSTSEC-*.md`, keeps advisories whose `package` is locked, and treats a
locked version as unaffected when it satisfies any `patched` or `unaffected`
requirement. Requirement lists are conjunctions; `patched`, `unaffected`, `^`,
`~`, comparison operators and partial versions are supported. An unsupported range
raises instead of silently passing.

## Findings and remediation

The first review found three applicable advisories on `serde_json 1.0.154`:

| Advisory | Effect | Patched |
| --- | --- | --- |
| `RUSTSEC-2026-0649` | `RawValue` deserialized from a `Map` can hold invalid JSON | `>= 1.0.157` |
| `RUSTSEC-2026-0650` | Parsing untrusted `Value` can overflow the stack (DoS) | `>= 1.0.157` |
| `RUSTSEC-2026-0659` | `bool` map keys can produce a non-UTF-8 error message | `>= 1.0.156` |

Remediation: `cargo update -p serde_json --precise 1.0.157`; the full suite (645
tests), formatting and clippy pass after the update. The re-run reports
`status: pass` with zero findings. Five `informational` advisories on locked
packages are reported as warnings (not gate failures) and are unchanged by the
upgrade.

## Re-run

```sh
git clone --depth 1 https://github.com/rustsec/advisory-db.git /tmp/advisory-db
DB=$(git -C /tmp/advisory-db rev-parse HEAD)
python3 scripts/engine/advisory_review.py --lock Cargo.lock --db /tmp/advisory-db \
  --db-commit "$DB" \
  --output docs/agents/runs/engine-release-readiness/advisory-review.json
```

Raw result: [advisory-review.json](advisory-review.json).

## Limits

The machine-readable result records `database_commit` so the revision is verifiable
without the Markdown. A missing, empty or malformed database fails closed. The
review reflects one database revision and the current lockfile; it is not a
legal opinion, an exploitability proof or a substitute for monitoring future
advisories. Unknown or unsupported advisory ranges fail closed. A withdrawn
advisory is counted and ignored.
