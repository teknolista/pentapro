# I6 differential — differential-i6-05 (documentation-only snapshot)

- Run: `engine-task-state`, invocation `differential-i6-05`.
- Input snapshot: `a2ab56fa5cfd1b832507181080d87c7be5dff29c95264f1940c8c7dadb1027a2`
- Result: **PASS** (exit 0). Oracle re-verified clean.
- Engine binary SHA-256 `1afcb9e3…f78b`, byte-identical to the `75e93bc6` run, confirming unchanged source/build.
- No repository edits. Outputs under `/tmp/opencode`.

## Oracle

- Path: `/tmp/opencode/openspec-oracle`
- Commit: `f1cd852f4edce22b8df9548a4df889172ca8ff25`
- Clean before and after: `git status --porcelain=v1 --untracked-files=all` empty.
- `bin/openspec.js` (79 B) and `dist/cli/index.js` (36,485 B) present; identity hashes unchanged.

## Engine build

```
CARGO_TARGET_DIR=/tmp/opencode/differential-i6-05/target cargo build --locked --offline
```

Exit 0, 43.69s. Binary `/tmp/opencode/differential-i6-05/target/debug/pentapro`, 72,126,800 bytes, SHA-256 `1afcb9e31228b52116856419a64185c92deccc0d3bbcf54935df4282f8ebf78b` — identical to the previous run.

Source aggregate SHA-256 over sorted `src/**`, `test/**`, `Cargo.toml`, `Cargo.lock`: `638b924069d55fe331a5ff3f245ee9f43204b927b231f4c47eb102c7eb82d56a` before build, before run and after run — identical to the `75e93bc6` snapshot run. HEAD remained `77958ec2…`. (This aggregate differs from the run-state whole-project fingerprint `a2ab56fa…`; it is source-drift evidence, not a replacement.)

## Differential run

```
cd /home/dever/workspace/teknolista/pentapro
python3 test/differential.py /tmp/opencode/differential-i6-05/target/debug/pentapro \
  /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"
```

- Exit code **0**
- PASS **322**, FAIL **0**, SKIP **0**, expected NORMALIZE **24**
- Final line: `PASS I4 families complete`; I5 `view`/`version`/`config`/`update` families passed.
- Log: `/tmp/opencode/differential-i6-05/run.log`

Identity lines:

```
IDENTITY upstream_commit=f1cd852f4edce22b8df9548a4df889172ca8ff25 upstream_cli_sha256=ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6 dist_tree_sha256=a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d lock_sha256=4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28
IDENTITY node_path=/home/dever/.nvm/versions/node/v26.14.0/bin/node node_version=v26.14.0 node_sha256=60d8c15fd5297c82b93afb606a1031a05abff9d2b7d00dc7db1a280198a774bb engine_path=/tmp/opencode/differential-i6-05/target/debug/pentapro engine_sha256=1afcb9e31228b52116856419a64185c92deccc0d3bbcf54935df4282f8ebf78b
NOTE: build hash measures bytes, not proof that dist was built from the checkout; runtime dependencies and environment are not authenticated.
NOTE I4 security/filesystem-root guard covered by unit test only
```

## Integrity

No repository files edited; all outputs under `/tmp/opencode`. Nothing staged, committed, pushed or installed globally; index had 0 staged entries. Source fingerprint unchanged; no harness/oracle processes left running.

## Limits

- Node used was v26.14.0; CI specifies Node 24.
- Oracle preflight authenticates build bytes/checkout identity, not dist provenance or runtime dependency trust.
- The I4 security/filesystem-root guard is unit-tested only in this harness.
