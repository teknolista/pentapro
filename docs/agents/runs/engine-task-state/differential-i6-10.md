# I6 differential — differential-i6-10 (precision-note snapshot)

- Run: `engine-task-state`, invocation `differential-i6-10`.
- Input snapshot: `fb64e0ac898dae437e332132a2122070c0177f387a68237a028eaedb2b5feae0`
- Result: **PASS** on stable reruns (attempt 2 and 3: 322 PASS/0 FAIL, exit 0). One oracle-side flake on attempt 1, documented below.
- Engine binary SHA-256 `1afcb9e3…f78b`, byte-identical to the previous six runs.
- No repository edits. Outputs under `/tmp/opencode`.

## Oracle

- Path: `/tmp/opencode/openspec-oracle`
- Commit: `f1cd852f4edce22b8df9548a4df889172ca8ff25`
- Clean before and after; `bin/openspec.js` and `dist/cli/index.js` present; identity hashes unchanged.

## Engine build

```
CARGO_TARGET_DIR=/tmp/opencode/differential-i6-10/target cargo build --locked --offline
```

Exit 0, 55.93s. Binary 72,126,800 bytes, SHA-256 `1afcb9e31228b52116856419a64185c92deccc0d3bbcf54935df4282f8ebf78b` — identical to previous runs.

Source aggregate over sorted `src/**`, `test/**`, `Cargo.toml`, `Cargo.lock`: `638b9240…d56a` before/after, unchanged. HEAD `77958ec2…`.

## Attempts

1. **Attempt 1: exit 1** at the I4 mode-zero `openspec` case (`test/differential.py:405`) after 58 PASS. Failure:
   ```
   AssertionError: (['validate', 'alpha', '--type', 'spec'],
    (1, b'', b"✖ Error: EACCES: permission denied, scandir '<ROOT>/project/openspec/specs'\n"),
    (1, b'', b"✖ Error: EACCES: permission denied, scandir '<ROOT>/project/openspec/changes'\n"))
   ```
   Log: `/tmp/opencode/differential-i6-10/run-fail1.log`.
2. **Attempt 2 (rerun): exit 0**, PASS 322, FAIL 0 (`run-rerun1.log`).
3. **Attempt 3 (rerun): exit 0**, PASS 322, FAIL 0 (`run-rerun2.log`).

## Flake analysis

For `validate <id> --type spec`, the pinned oracle resolves both lists concurrently (`src/commands/validate.ts:242`, `Promise.all([listChangeIds, getSpecIds])`). With `openspec/` at mode 000, both reject with EACCES; whichever rejection settles first is reported, so the message flips between `openspec/changes` and `openspec/specs`. The Engine deterministically reports `changes`. A 15-iteration isolated reproduction of the exact case produced `changes/changes` every time (matching the oracle normally); the `specs` ordering occurred once under harness load. This is an oracle/harness concurrency flake, not an Engine source regression (source unchanged).

Identity lines (identical in all attempts):

```
IDENTITY upstream_commit=f1cd852f4edce22b8df9548a4df889172ca8ff25 upstream_cli_sha256=ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6 dist_tree_sha256=a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d lock_sha256=4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28
IDENTITY node_path=/home/dever/.nvm/versions/node/v26.14.0/bin/node node_version=v26.14.0 node_sha256=60d8c15fd5297c82b93afb606a1031a05abff9d2b7d00dc7db1a280198a774bb engine_path=/tmp/opencode/differential-i6-10/target/debug/pentapro engine_sha256=1afcb9e31228b52116856419a64185c92deccc0d3bbcf54935df4282f8ebf78b
```

Final stable verdict: `PASS I4 families complete`, 322 PASS/0 FAIL, exit 0.

## Blockers

None for the build or Engine. The only anomaly is the documented oracle-side concurrency flake, outside the Engine source.

## Repository integrity

No repository edits; oracle/build/logs under `/tmp/opencode`. Index 0 staged; HEAD unchanged; nothing committed/pushed/installed globally. Source fingerprint unchanged. No harness/engine processes left running.

## Limits

- Differential used Node v26.14.0 vs CI Node 24.
- The pinned oracle has a concurrency-dependent EACCES message order on the mode-zero case; two stable reruns are the evidence. Re-running may intermittently reproduce the flake.
- Differential authenticates build bytes/checkout identity, not dist provenance/runtime dependency trust.
