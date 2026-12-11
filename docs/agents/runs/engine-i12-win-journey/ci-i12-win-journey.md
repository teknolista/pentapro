# Windows journey stabilization — CI verification

Commit: `ffc928552de493be2f09a96adfae9154cb470c3a` on `main`.

| Workflow | Run | Result |
| --- | --- | --- |
| Validate Rust engine | [48876053893](https://github.com/teknolista/pentapro/actions/runs/48876053893) | success — `rust`, `macos` and `windows` jobs passed |
| Validate skill collection | [48876054115](https://github.com/teknolista/pentapro/actions/runs/48876054115) | success |

## Windows execution

`test/windows_journeys.rs` passed **3/3** in 83.36 s. `delayed_grandchild_tree_is_terminated` passed with the widened margins: grandchild delay 30 s, receipt timeout 20 s, readiness deadline 20 s, post-termination wait 60 s. The assertions are unchanged: exit 124, delayed `final.txt` absent, grandchild PID dead.

The two earlier failures on byte-identical source were margin failures, not termination defects: the positive control's 30 s timeout at `f6fbf8c`, and the 4 s readiness deadline at `d06e9fa` (timeout 6 s). The same source had passed at `216198e`.

## Limits

The longer run time is an intentional trade for stable margins. No fixed margin is provably sufficient on an arbitrarily slow runner; the invariant set is documented in the test, the triage row and the run evidence.
