# S8 feedback/`config --scope` and registry closure (2026-12-09)

- Change: `engine-full-parity`; slices **S8** and registry completion.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f…`, `bin/openspec.js` `ca136f0e…`, `2.2.0`.

## Feedback

- `feedback` without a message matches the oracle exactly: `error: missing required argument 'message'`, exit 1.
- Any message (with or without `--body`) is an explicit offline refusal per I9-D-03:
  `Feedback submission requires a network request, which this offline engine does not perform.`
  plus an actionable issue-tracker destination. No network, browser, subprocess, file write or body storage is performed.
- The success path was intentionally **not** executed against the oracle to avoid a real network/browser effect; the refusal is the approved divergence.
- Integration test `feedback_refuses_offline_without_side_effects` asserts the exit status, the refusal text and an unchanged project tree.

## `config --scope`

- Accepted I5 engine surface: `config --scope global <cmd>` works; `config --scope project <cmd>` returns `Project-local config is not yet implemented`, exit 1.
- The pinned oracle does not accept `--scope` at all (`unknown option`), so this row is recorded as an **implemented divergence** (`I9-D-04`) rather than oracle parity.
- Covered by the same integration test and existing config/profile tests.

## Registry closure

With `feedback`, `feedback --body` and `config --scope` recorded, the parity ledger now covers **every command and flag in the pinned completion registry** (0 missing surfaces). The remaining G-PARITY gap is matrix behaviour rows (view, audit, delta edges, cross-platform, distribution, licence, performance and cross-cutting evidence), not registry inventory.
