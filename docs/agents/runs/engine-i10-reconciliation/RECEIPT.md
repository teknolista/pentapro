# Publication receipt — 2026-12-10

## Primary delivery

| Field | Value |
| --- | --- |
| Run | `engine-i10-reconciliation` |
| Primary commit | `9e5d690fb9bf4719d3919d6c744fe1579dc1a0fa` |
| Subject | `chore(engine): reconcile the I10 closure and collection records` |
| Push | fast-forward `adea540..9e5d690` to `refs/heads/main`; `git ls-remote` matched |
| Source hash at ship | `efad08ad1b3a0ad80957a629a7fef3dc004349198ca88af1d3c63f3496201c66` (equal to the reviewed source) |
| Collection CI | 48574998022 — success |
| Engine CI | 48574998099 — success on Linux/macOS/Windows, including strict parity and the install/upgrade/remove/rollback smoke |

## Record closeout

The optional receipt-only lane was not used: it cannot restamp gates that were
`pending` at the primary commit, and this closeout records the post-publication
`rec-ci`/`rec-close` results and confirmed operations. A full-checked record
commit is therefore used, with `scripts/verify.sh` green.

- Receipt attempt `77588d0ac45b41bdd896f2b34c881501bb1bcd93`: the collection
  workflow classified it as receipt-only and rejected the gate update
  (`Closeout changed governing gates`). Its content is superseded by this
  full-checked record commit.
- Final record commit: the commit containing this file; full checks in the
  collection and engine workflows.

## Scope

No source, code, test, skill or plugin content changes in the record closeout.
The primary commit remains the reviewed and published implementation.
