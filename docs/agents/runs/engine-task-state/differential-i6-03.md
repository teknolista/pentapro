# I6 differential — differential-i6-03 (after overlap fix)

- Run: `engine-task-state`, invocation `differential-i6-03`.
- Input snapshot: `acfdb787d55e282cce403a10c6b83b3026743e04fe16a737dcea5af56a883c45`
- Result: **PASS** (exit 0). Oracle re-verified clean.
- No repository edits. Outputs under `/tmp/opencode`.

## Oracle

- Path: `/tmp/opencode/openspec-oracle`
- Commit: `f1cd852f4edce22b8df9548a4df889172ca8ff25`
- Clean before and after: `git status --porcelain=v1 --untracked-files=all` empty.
- `bin/openspec.js` (79 B) and `dist/cli/index.js` (36,485 B) present; identity hashes unchanged.

## Engine build

```
CARGO_TARGET_DIR=/tmp/opencode/differential-i6-03/target cargo build --locked --offline
```

Exit 0, 35.54s. Binary `/tmp/opencode/differential-i6-03/target/debug/pentapro`, 72,126,760 bytes, SHA-256 `d9b38ac2b73538513af495eb54768486f457f1eca24feeb2a9f8d72ef03b0a61`.

Source aggregate SHA-256 over sorted `src/**`, `test/**`, `Cargo.toml`, `Cargo.lock`: `dde2ee4dddcdb256a0bd839dcdfde2ddf3e7a0373023460f90b28181ad9fb0bd` before build, before run and after run — identical. HEAD remained `77958ec2…`. (This aggregate differs from the run-state whole-project fingerprint `acfdb787…`; it is source-drift evidence, not a replacement for the run snapshot.)

## Differential run

```
cd /home/dever/workspace/teknolista/pentapro
python3 test/differential.py /tmp/opencode/differential-i6-03/target/debug/pentapro \
  /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"
```

- Exit code **0**
- PASS **322**, FAIL **0**, SKIP **0**, expected NORMALIZE **24**
- Final line: `PASS I4 families complete`; I5 `view`/`version`/`config`/`update` families passed.
- Log: `/tmp/opencode/differential-i6-03/run.log`

Identity lines:

```
IDENTITY upstream_commit=f1cd852f4edce22b8df9548a4df889172ca8ff25 upstream_cli_sha256=ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6 dist_tree_sha256=a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d lock_sha256=4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28
IDENTITY node_path=/home/dever/.nvm/versions/node/v26.14.0/bin/node node_version=v26.14.0 node_sha256=60d8c15fd5297c82b93afb606a1031a05abff9d2b7d00dc7db1a280198a774bb engine_path=/tmp/opencode/differential-i6-03/target/debug/pentapro engine_sha256=d9b38ac2b73538513af495eb54768486f457f1eca24feeb2a9f8d72ef03b0a61
NOTE: build hash measures bytes, not proof that dist was built from the checkout; runtime dependencies and environment are not authenticated.
NOTE I4 security/filesystem-root guard covered by unit test only
```

## Integrity

No repository files edited; all outputs under `/tmp/opencode`. Nothing staged, committed, pushed or installed globally; index had 0 staged entries. Source fingerprint unchanged; no `cargo`/`rustc`/oracle/harness processes left running.

## Limits

- Node used was v26.14.0; CI specifies Node 24.
- Oracle preflight authenticates build bytes/checkout identity, not dist provenance or runtime dependency trust.
- The I4 security/filesystem-root guard is unit-tested only in this harness.
