# I6 differential — differential-i6-12 (acceptance-citation snapshot)

- Run: `engine-task-state`, invocation `differential-i6-12`.
- Input snapshot: `92c10b69e82faccf5ea6a0750e3727ff629b12e29cd3dca33af6cb3cf531eaa0`
- Result: **PASS** (exit 0, first attempt; no flake). Oracle re-verified clean.
- Engine binary SHA-256 `1afcb9e3…f78b`, byte-identical to the previous eight runs.
- No repository edits. Outputs under `/tmp/opencode`.

## Oracle

- Path: `/tmp/opencode/openspec-oracle`
- Commit: `f1cd852f4edce22b8df9548a4df889172ca8ff25`
- Clean before and after; `bin/openspec.js` and `dist/cli/index.js` present; identity hashes unchanged.

## Engine build

```
CARGO_TARGET_DIR=/tmp/opencode/differential-i6-12/target cargo build --locked --offline
```

Exit 0, 40.88s. Binary 72,126,800 bytes, SHA-256 `1afcb9e31228b52116856419a64185c92deccc0d3bbcf54935df4282f8ebf78b` — identical to prior runs.

Source aggregate over sorted `src/**`, `test/**`, `Cargo.toml`, `Cargo.lock`: `638b9240…d56a` before/after, unchanged. HEAD `77958ec2…`.

## Differential run

- Exit code **0**
- PASS **322**, FAIL **0**, SKIP **0**, expected NORMALIZE **24**
- Final line: `PASS I4 families complete`; I5 `view`/`version`/`config`/`update` families passed.
- Log: `/tmp/opencode/differential-i6-12/run.log`
- Known mode-zero EACCES race did not recur; no rerun needed.

Identity lines:

```
IDENTITY upstream_commit=f1cd852f4edce22b8df9548a4df889172ca8ff25 upstream_cli_sha256=ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6 dist_tree_sha256=a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d lock_sha256=4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28
IDENTITY node_path=/home/dever/.nvm/versions/node/v26.14.0/bin/node node_version=v26.14.0 node_sha256=60d8c15fd5297c82b93afb606a1031a05abff9d2b7d00dc7db1a280198a774bb engine_path=/tmp/opencode/differential-i6-12/target/debug/pentapro engine_sha256=1afcb9e31228b52116856419a64185c92deccc0d3bbcf54935df4282f8ebf78b
```

## Integrity

No repository files edited; all outputs under `/tmp/opencode`. Nothing staged/committed/pushed/installed globally; index 0 staged. Source fingerprint unchanged; no harness/engine processes left running.

## Limits

- Node v26.14.0 vs CI Node 24.
- Known oracle mode-zero EACCES race did not recur.
- Differential authenticates build bytes/checkout identity, not dist provenance/runtime dependency trust.
- I4 security/filesystem-root guard is unit-tested only.
