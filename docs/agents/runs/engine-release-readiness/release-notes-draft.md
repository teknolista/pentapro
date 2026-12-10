# PentaPRO Engine release notes (draft)

**Status: not a release.** This draft is generated from the parity ledger.
Publication, tagging, merge and deployment require separate G-RELEASE
authority. No 1.0 claim is made while matrix rows remain open.

- Version: `1.0.0`
- Commit: `0b7f7466dab8aa7296137dd343365ba8a15fa4e2`
- OpenSpec baseline: 2.2.0 (`f1cd852f4edce22b8df9548a4df889172ca8ff25`)

## Covered capabilities

| Disposition | Rows |
| --- | ---: |
| `approved-safety-divergence` | 6 |
| `implemented-divergence` | 2 |
| `implemented-pass` | 282 |

## Known gaps

None.

## Limits

- Findings come from the ledger and run record; this draft does not
  establish semantic correctness, legal compatibility or remote state.
- Linux is the only locally exercised platform in this draft; macOS and
  Windows claims require their native CI evidence.
- No telemetry, network check or persistent Engine cache is present.
