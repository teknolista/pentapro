# I6 differential — differential-i6-02 (final)

- Run: `engine-task-state`, invocation `differential-i6-02`.
- Input snapshot: `150dcd48b2df2313d9d04aa192cb8cdb457379bc0a0e09341d926eca16b35a3b`
- Result: **PASS** (exit 0). Oracle reused and re-verified clean.
- No repository edits. Outputs under `/tmp/opencode`.

## Oracle

- Path: `/tmp/opencode/openspec-oracle`
- Commit: `f1cd852f4edce22b8df9548a4df889172ca8ff25`
- Clean before and after: `git status --porcelain=v1 --untracked-files=all` empty.
- `bin/openspec.js` and `dist/cli/index.js` present; identity hashes match the earlier build: `upstream_cli_sha256=ca136f0e…`, `dist_tree_sha256=a2d0f750…`, `lock_sha256=4fa83735…`.

## Engine build

```
CARGO_TARGET_DIR=/tmp/opencode/differential-i6-02/target cargo build --locked --offline
```

Exit 0, 34.46s, Cargo 1.100.1. Binary `/tmp/opencode/differential-i6-02/target/debug/pentapro`, SHA-256 `ed99dff03d42fa908ba82cb333c909689a3b30ff65096e7d37ddfb519fd672b1`, 72,126,312 bytes.

Source aggregate SHA-256 over sorted `src/**`, `test/**`, `Cargo.toml`, `Cargo.lock`: `f7e098e28db45738670b7044f87a2882b3e30f3aadb62932747cedfaeffbf595` before build, before run and after run — identical. HEAD remained `77958ec2…`. (This aggregate recipe differs from the run-state whole-project fingerprint `150dcd48…`; it is recorded for source-drift evidence, not as a replacement for the run snapshot.)

## Differential run

```
cd /home/dever/workspace/teknolista/pentapro
python3 test/differential.py /tmp/opencode/differential-i6-02/target/debug/pentapro \
  /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"
```

- Exit code **0**
- PASS **322**, FAIL **0**, SKIP **0**, expected NORMALIZE **24**
- Final line: `PASS I4 families complete`; I5 `view`/`version`/`config`/`update --dry-run --json` families also passed.
- Log: `/tmp/opencode/differential-i6-02/run.log`

Identity lines:

```
IDENTITY upstream_commit=f1cd852f4edce22b8df9548a4df889172ca8ff25 upstream_cli_sha256=ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6 dist_tree_sha256=a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d lock_sha256=4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28
IDENTITY node_path=/home/dever/.nvm/versions/node/v26.14.0/bin/node node_version=v26.14.0 node_sha256=60d8c15fd5297c82b93afb606a1031a05abff9d2b7d00dc7db1a280198a774bb engine_path=/tmp/opencode/differential-i6-02/target/debug/pentapro engine_sha256=ed99dff03d42fa908ba82cb333c909689a3b30ff65096e7d37ddfb519fd672b1
NOTE: build hash measures bytes, not proof that dist was built from the checkout; runtime dependencies and environment are not authenticated.
NOTE I4 security/filesystem-root guard covered by unit test only
```

## Integrity

No repository files edited; all outputs under `/tmp/opencode`. No `git add`/commit/push; index had 0 staged entries. Oracle still clean; no `cargo`/`rustc`/`openspec`/`differential.py` processes left running.

## Limits

- Node used was v26.14.0; CI specifies Node 24.
- `test/differential.py` authenticates the oracle build bytes and checkout identity, not that `dist` was built from the checkout or that runtime dependencies are trustworthy.
- The I4 security/filesystem-root guard is covered by unit test only in this harness.
