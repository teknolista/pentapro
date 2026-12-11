# Windows delayed-grandchild journey — stabilization

Focused maintenance after two CI flakes in `delayed_grandchild_tree_is_terminated` with byte-identical source that had passed on an earlier run.

## Observed failures

- Run on `f6fbf8c`: the **positive control** exceeded its 30 s receipt timeout while sleeping 12 s before writing markers.
- Run on `d06e9fa`: the **negative case** failed at the readiness assertion; the 4 s deadline was shorter than the receipt timeout and left no room for slow PowerShell startup.

Both are timing-margin failures, not termination defects: the same source passed on `216198e` and earlier. The tree-kill assertions (exit 124, absent delayed marker, dead PID) were never weakened.

## Change

In `test/windows_journeys.rs`:

- positive control: writes its markers immediately with receipt timeout 60 s (already stabilized in the previous commit);
- negative case: grandchild delay **12 → 30 s**, receipt timeout **6 → 20 s**, readiness deadline **4 → 20 s**, post-termination wait **25 → 60 s** (2× the delay).

The invariants required by LL-028 hold: delay (30 s) is strictly greater than the timeout (20 s), readiness is asserted before the timeout, and the post-termination wait is at least twice the delay. The termination property and all negative assertions are unchanged.

## Commands actually executed

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo check --tests --target x86_64-pc-windows-msvc` | exit 0 |
| `cargo test --locked` | 678 passed, 0 failed |
| `bash scripts/verify.sh` | exit 0 — 782 Markdown, 2542 links, 27 versions, 0 issues; Python 227 OK (1 skip) |
| `python3 -m unittest scripts.tests.test_lessons_triage` | pass |
| `git diff --check` | clean |

## Limits

The Windows journey executes only in CI; the local run compiles it and runs the Linux suite. The change increases the test's runtime by roughly 30 s. A repeatedly slow runner can still exceed any fixed margin; the chosen constants are documented in the test and in the triage row.
