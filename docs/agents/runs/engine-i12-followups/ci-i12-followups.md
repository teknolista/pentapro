# I12 follow-ups — CI verification

Primary commit: `5b7343cf8a19acccd1bbbc2db5591427dc9130d1` on `main`.

| Workflow | Run | Result |
| --- | --- | --- |
| Validate Rust engine | [48863107467](https://github.com/teknolista/pentapro/actions/runs/48863107467) | success — `rust`, `macos` and `windows` jobs passed |
| Validate skill collection | [48863107547](https://github.com/teknolista/pentapro/actions/runs/48863107547) | success |

## Windows journey

The `windows` job executed `test/windows_journeys.rs` **3/3**. `delayed_grandchild_tree_is_terminated` passed (suite 34.48 s); the previous attempt on `f6fbf8c` failed its positive control at the 30 s receipt timeout with byte-identical source. The control now writes its markers without the 12 s sleep and uses a 60 s timeout, while the negative case keeps the delayed marker, the 6 s timeout, the exit-124 assertion, the absent `final` marker and the dead-PID check.

## Scope

The commit changed one Windows test plus documentation, authored evaluation briefs and generated metadata. No Engine behavior, CLI, journal, schema or dependency changed. The Linux suite (678 tests) and strict parity were re-run locally on the same source before the push.

## Limits

CI establishes that the stabilized journey passes on `windows-2022` for this revision; it does not prove the absence of runner-level timing variance. The eight new evaluation briefs (seven Android + technical-research) remain authored scenarios, not executed model trials.
