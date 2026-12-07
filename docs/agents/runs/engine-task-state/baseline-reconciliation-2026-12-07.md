# I6 post-acceptance baseline reconciliation — 2026-12-07

This dated note records historical facts about the frozen `engine-task-state` execution record and the accepted I6 baseline. It is excluded from the source fingerprint because it lives under `docs/agents/runs/`. It does not change `run.json`, `events.jsonl`, the archived I6 contract or Engine behavior.

## Frozen snapshot fingerprint

- `run.json` (record v102, state `DONE`) records `snapshot.fingerprint = 1714a714c9777a00821466a4a5504608585a5db501aac1bb2e62969f8b10e6c7` at `snapshot.head = 4a59b37a2af0882c2a8b9e1c039a7648db74eb7b`.
- A clean checkout of `4a59b37` fingerprints as `7b1dca35e2ba18a176bae17c74b670f5829080baf7e4e4fbb08710cf5dcd3c94`.
- Applying the `skills/setup-pentapro/references/sources.md` blank-line removal to `4a59b37` reproduces `1714a714…` exactly. That edit was uncommitted during I6 closeout, was excluded from the I6 delivery per `acceptance-i6-10.md` note 3, and was later published in `73347f6`.
- The fingerprint function covers tracked and untracked non-ignored working-tree content, matching `run_state.py`. The frozen record therefore describes the working tree observed at closeout, not a clean checkout of its recorded HEAD. The record is preserved as historical evidence and is not rewritten.

## Open invocation

- `events.jsonl` contains `verify-i6-01` with `dispatch_requested` and `dispatched` on 2026-12-06 and no terminal event; no `verification-i6-01.md` exists.
- The capture remains open. No terminal event, outcome or timestamp is invented.
- The accepted verification evidence is `verification-i6-20.md` on the accepted snapshot; the earlier open invocation is a recorded capture gap, not a passing gate.

## Later maintenance

- `015a71f`, `9d81f8c` and `73347f6` are post-I6 process/maintenance commits. `015a71f` introduced scoped factory gates (`source`/`change`/`all` and gate `basis`) in `src/run_state.rs`, `test/run_state.rs` and `skills/software-factory/scripts/run_state.py`; `73347f6` published the `sources.md` edit described above.
- Those commits do not change the accepted I6 contract or this frozen record. Their CI at `73347f6` is green: Rust 47916795854 and collection 47916795867.

## Pointer

- The accepted I6 behavior is consolidated into PRODUCT, PROJECT, PRODUCTION and PROOF by the archived [engine-baseline-reconciliation change](../../../../pentapro/changes/archive/2026-12-07_engine-baseline-reconciliation/change.md).
