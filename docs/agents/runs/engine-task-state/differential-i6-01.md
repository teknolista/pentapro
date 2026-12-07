# I6 differential — diff-i6-01 (oracle setup and baseline)

- Run: `engine-task-state`, invocation `diff-i6-01`.
- Input snapshot: `ae3ce291f32b3e3eb4aa2c27b80a5f2edc5cbdabd2981f6bc9d56898ca7a1344`
- Result: **baseline PASS** (exit 0), oracle built successfully. Final rerun required after the human-output fix.

## Oracle

- Path: `/tmp/opencode/openspec-oracle`
- Commit: `f1cd852f4edce22b8df9548a4df889172ca8ff25` (OpenSpec 2.2.0; `node bin/openspec.js --version` → `2.2.0`)
- Clean tree before and after: `git status --porcelain=v1 --untracked-files=all` empty. Only ignored `dist/` and `node_modules/` were added.
- `dist/cli/index.js` present (36,485 bytes); `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`; `pnpm-lock.yaml` SHA-256 `4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28`.
- Toolchain: Node `v26.14.0`, npm `12.2.3`, pnpm `10.34.5` via `npx` (not installed globally), Cargo `1.100.1`.
- Commands:
  ```
  git clone --quiet https://github.com/Fission-AI/OpenSpec.git /tmp/opencode/openspec-oracle
  git -C /tmp/opencode/openspec-oracle checkout --quiet f1cd852f4edce22b8df9548a4df889172ca8ff25
  cd /tmp/opencode/openspec-oracle
  npm_config_cache=/tmp/opencode/npm-cache npm_config_store_dir=/tmp/opencode/pnpm-store npx --yes pnpm@10.34.5 install --frozen-lockfile
  ```
  The repo's `prepare` hook built `dist/`; no separate build command was needed. Caches stayed under `/tmp/opencode`; no global installs.

## Engine baseline

```
CARGO_TARGET_DIR=/tmp/opencode/differential-i6/target cargo build --locked --offline
```

Binary `/tmp/opencode/differential-i6/target/debug/pentapro`, SHA-256 `eef46b8633f0332b2fbec5ab0268a4626dfb8d2942c84e9bba26d8b3bc7a599a`, built 07:46:53. Source aggregate SHA-256 before build: `321297265cf12c9f26137b924bf2f962371cb8eb0e0d00c55942c56ff116bdbf`.

The source changed after the binary was linked because the human-output fix was running in parallel (`src/tdd.rs`, `run_state.rs`, `events.rs`, `receipts.rs`, `plan.rs` mtimes 07:49-07:50; current tree temporarily uncompilable mid-edit). The PASS therefore applies to binary `eef46b86…` / source `321297…`, not the final tree. Final rerun is required.

## Differential result

```
cd /home/dever/workspace/teknolista/pentapro
python3 test/differential.py /tmp/opencode/differential-i6/target/debug/pentapro \
  /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"
```

Exit code 0. Log: `/tmp/opencode/differential-i6/run.log` (350 lines): 322 `PASS`, 0 `FAIL`, 0 `SKIP`, 24 expected `NORMALIZE` lines. Final line: `PASS I4 families complete`; I5 families (`view`, `version`, `config`, `update --dry-run --json`) also passed.

Identity lines:

```
IDENTITY upstream_commit=f1cd852f4edce22b8df9548a4df889172ca8ff25 upstream_cli_sha256=ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6 dist_tree_sha256=a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d lock_sha256=4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28
IDENTITY node_path=/home/dever/.nvm/versions/node/v26.14.0/bin/node node_version=v26.14.0 node_sha256=60d8c15fd5297c82b93afb606a1031a05abff9d2b7d00dc7db1a280198a774bb engine_path=/tmp/opencode/differential-i6/target/debug/pentapro engine_sha256=eef46b8633f0332b2fbec5ab0268a4626dfb8d2942c84e9bba26d8b3bc7a599a
```

## Blockers and caveats

- No network, dependency or oracle-build blocker. Preflight accepted the oracle on the first attempt.
- The PASS is a baseline for binary `eef46b86…` / source `321297…`; the final tree was mid-edit and did not compile. A final rerun on the post-human-output snapshot is required.
- No processes left running. Repository HEAD `77958ec2…`; worktree state unchanged by this role; all writes under `/tmp/opencode`.

## Integrity

No repository files, Git index, run records or Git state were modified. No commit, push or global installation.
