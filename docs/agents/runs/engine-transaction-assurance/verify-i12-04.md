# I12 independent verification — round 4

Invocation: `i12-verify-04`. Snapshot: HEAD `6a16c77654a70544c9a9318fc8b380cae0db165e` plus the I12 working tree; `source` `c802b5d8b3bfbb11964f69503dae7f4e12f728d57870683a213e0474c96e4785`; `change` `812856c0f26e2d514ab51c941cd3856e160dd94922a0983d1a9f14d4dab4bfd9`; `all` `69fe6102c9f6e74f8cb734f8ab2fcac6fd93124d03fe7e8907e3afec2f796a57`.

Verdict: **PASS WITH NON-BLOCKING findings — local verification only.** No blocking defect was found. AC9 (CI) remains unverified until push; AC10 depends on the round-4 reviewer report.

## Commands actually executed

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo check --tests --target x86_64-pc-windows-msvc` | exit 0 |
| `cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 |
| `cargo test --locked` | exit 0; 22 suites, 678 passed, 0 failed, 0 ignored; unit 221, closeout 43, i8 41 |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; ledger matched |
| `bash scripts/verify.sh` | exit 0; 756 Markdown, 2517 links, 27 version checks, 0 issues; 20 evaluation cases; Python 223 OK/1 skip; Node 27 + 4 passed |
| `python3 scripts/validate_collection.py` | exit 0; 0 issues |
| Nine targeted crash/refusal tests | exit 0 each |
| `run_state.py check` | exit 0; v11, VERIFY, gates consistent with `c802b5d8` |

## Rechecked fixes

1. Archive rollback asserts `rolled_back`, per-file restored `source_sha256`, target absence and a second idempotent rollback across all eight stages.
2. Add completion and the multi-file matrix assert terminal status and second recovery in both directions.
3. The closeout refusal tests parse the exact error code; the human channel is `code: message`, and the helper's JSON branch matches the compact envelope.
4. Setup refusal tests assert `failed` after the refusal in both branches.
5. `setup_apply_refuses_hard_linked_or_oversized_target` drives the apply entry point: `unsafe_path` for the hard link and `invalid_content` for the 128 MiB + 1 sparse target, no journal, bytes unchanged. The sparse fixture is Git-ignored, so the snapshot precondition cannot mask the reader guard.
6. No test, assertion or fixture was deleted, skipped or weakened; no `#[ignore]` exists.
7. A behaviour probe on a temporary repository confirmed `setup recover --action complete` re-verifies a completed journal (external drift yields `io_error`, journal `failed`, external bytes preserved) instead of short-circuiting.

## Non-blocking observations

- Consolidation/modify crash cases assert bytes, status, temp and second recovery but not per-case link count or mode; `add`/`archive` assert `nlink == 1` and the replace unit asserts mode.
- Setup entry points directly exercise hard-link, oversized and linked journal; FIFO and leaf-symlink refusal at a setup path rest on the shared-reader unit test. Windows reparse remains platform-gated.
- The evidence table previously reported stale `verify.sh` counts; corrected to 756 Markdown / 2517 links and the 678 total.
- Proof item 6 (external change at `before-publish`) remains source-inspected; the `after-applied` fixture covers the applied-target branch. `I12-PUB-04` and `I12-READ-04` locators are approximate.

## Unverified

Windows runtime, macOS runtime, power-loss/`fsync` behaviour, unsupported-hard-link filesystems, pre-I12 non-terminal setup journal and CI run IDs. No functional evidence is claimed for those.
