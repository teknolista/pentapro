# PRODUCTION — operating I11

## Build and test

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo check --tests --target x86_64-pc-windows-msvc
cargo test --locked
PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity
bash scripts/verify.sh
```

Windows hard-link and process-tree behavior is claimed only after the Windows journey actually runs. The normal CI matrix runs Linux x86_64, macOS arm64 and Windows x86_64; an unavailable Windows runner blocks acceptance and is not converted into a pass.

## Behavioral probes

```sh
# missing required option is a usage error
pentapro run init --project <fixture> --objective x >out 2>err; echo $? # expected 2
pentapro run check --project <fixture> >out 2>err; echo $?    # expected 2
pentapro run save --project <fixture> --input x --expect-version 1 >out 2>err; echo $? # expected 2
pentapro run status --project <fixture> >out 2>err; echo $?   # expected 2
pentapro run reconcile --project <fixture> >out 2>err; echo $? # expected 2

# receipt `--repo` validation (path resolution remains cwd-based)
pentapro receipt verify --repo <existing-dir> --receipt relative.json --json
pentapro receipt verify --repo <missing-dir> --receipt relative.json --json # expected 2
```

## Windows

- Hard links: the guard opens the path with `FILE_FLAG_OPEN_REPARSE_POINT`, queries `GetFileInformationByHandle`, and refuses reparse points/multi-links or query failures. It does not use unstable `MetadataExt::number_of_links` or PATH/current-directory lookup.
- Process tree: resolve `%SystemRoot%\System32\taskkill.exe` via `GetSystemDirectoryW`, invoke it with `CREATE_NO_WINDOW`, null output and `/PID <id> /T /F`; bound the `taskkill` wait to 5 seconds; apply `child.kill()` unconditionally after any `taskkill` result (success, nonzero or timeout), before `child.wait()`, and use the same fallback on spawn/query failure. Timeout only; Windows interruption is unsupported.
- Test: readiness marker before timeout, absence of the final grandchild marker after a wait of at least twice the delay, recorded grandchild PID not alive, longer-timeout positive control, and a copied `cmd.exe` named `taskkill.exe` in the cwd that must not be selected; the tree is still killed.

## Rollback and compatibility

No migration is required. Rolling back restores the documented no-op/`child.kill()`/exit-class/temp-name behavior; recorded data remains readable. Do not roll back by deleting records. If a Windows check cannot run, keep the affected requirement unverified and do not accept/archive the increment.

## Documentation

Update `skills/software-factory/references/run-records.md` only to qualify the Windows cleanup sentence: I11 exercises the Rust `pentapro receipt exec` delayed-grandchild timeout; the Python helper remains POSIX-only and other Windows cleanup remains unvalidated. This is an intentional I11 documentation edit. Do not rewrite historical plugin-distribution records.

## Limits

- I11 does not change Engine `events summary`; that requires a separate accepted-behavior supersession change.
- I11 does not provide race-free TOCTOU protection, multi-file atomicity or power-loss durability; I12 owns those.
- Windows tree termination is best-effort; a process that deliberately escapes the tree may survive. Final temp removal after a successful hard link is best-effort and may leave a temp without invalidating the target.
- Receipt temp/cleanup evidence is Linux-only unit evidence; Windows path behavior is not separately claimed.
- The JSON depth bound is an Engine safety limit, not a format change for normal records.
- No new dependency, release, tag or deployment is part of this increment.
