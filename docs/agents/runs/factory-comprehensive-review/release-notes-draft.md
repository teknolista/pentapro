# PentaPRO Engine release notes (draft)

**Status: not a release.** This draft is generated from the parity ledger.
Publication, tagging, merge and deployment require separate G-RELEASE
authority for this version; open matrix rows and unresolved references remain
reported below.

- Version: `1.1.2`
- Commit: `994f8193f99c7cd895928e54e83690b639acbc10`
- OpenSpec baseline: 2.4.1 (`288182470c89874d098609396b98ce129ff4d4ab`)

## Covered capabilities

| Disposition | Rows |
| --- | ---: |
| `approved-safety-divergence` | 10 |
| `implemented-divergence` | 34 |
| `implemented-pass` | 445 |

## Known gaps

None.

## Unresolved ledger references

None.

## Limits

- Findings come from the ledger and run record; this draft does not
  establish semantic correctness, legal compatibility or remote state.
- Linux is the only locally exercised platform in this draft; macOS and
  Windows claims require their native CI evidence.
- No daemon or model call is present; network activity is limited to
  declared admin/telemetry and user-initiated endpoints and
  repository-preset Git operations.
