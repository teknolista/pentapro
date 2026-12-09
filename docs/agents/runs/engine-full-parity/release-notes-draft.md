# PentaPRO Engine release notes (draft)

**Status: not a release.** This draft is generated from the parity ledger.
Publication, tagging, merge and deployment require separate G-RELEASE
authority. No 1.0 claim is made while matrix rows remain open.

- Version: `0.1.0`
- Commit: `ce8cd2d879d95de6de012b8723bb74387748519c`
- OpenSpec baseline: 2.2.0 (`f1cd852f4edce22b8df9548a4df889172ca8ff25`)

## Covered capabilities

| Disposition | Rows |
| --- | ---: |
| `approved-safety-divergence` | 6 |
| `implemented-divergence` | 2 |
| `implemented-pass` | 277 |

## Known gaps

- `I9-DIST-01`
- `I9-PERF-07`
- `I9-PERF-08`
- `I9-REL-01`
- `I9-BOUND-12`

## Limits

- Findings come from the ledger and run record; this draft does not
  establish semantic correctness, legal compatibility or remote state.
- Linux is the only locally exercised platform in this draft; macOS and
  Windows claims require their native CI evidence.
- No telemetry, network check or persistent Engine cache is present.
