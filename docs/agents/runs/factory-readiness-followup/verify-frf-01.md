# Factory Verifier Report — `frf-verify-01`

- **Invocation ID:** `frf-verify-01`
- **Run ID:** `factory-readiness-followup`
- **Run record:** `docs/agents/runs/factory-readiness-followup/run.json` — record_version 5, snapshot `c27b53c88e2216125ad02bb6eae05c6bc6a7d02f5e9c0709aee5432e4f86c910`, HEAD `132b5ed81956686a6745d1c89caf1bdb02e21375`
- **Environment:** Linux; Python 3.12.6; Node v26.15.1; rustc/cargo 1.100.1; `x86_64-pc-windows-msvc` target installed; `~/.local/bin/pro5` 1.1.0 and `openspec` 2.4.1. (CI pins Rust 1.100.0/Node 24.)
- **Scope:** Read-only verification; no project files/index/records edited. Negative-control mutations used isolated `/tmp/opencode/frf-neg*` copies.

## Criterion status

| Criterion | Status | Evidence executed |
| --- | --- | --- |
| FRF-R1 asset capture | **PASS** (non-blocking edge gap) | `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts/tests/test_capture_integrations_assets.py -v` → 7 tests OK: wrong commit refused with/without `--record` before touching existing output; capture failure exit 2 no traceback preserving output; record-write failure restores prior output and cleans staging; valid capture writes tree/manifest and records identity. Negative control: baseline capture script + new tests in `/tmp` copy failed 3 failures/1 error, proving pre-fix detection. |
| FRF-R2 Pro5 CLI | **PASS** | `cargo fmt --all --check` rc 0; `cargo clippy --locked --all-targets -- -D warnings` rc 0; `cargo test --locked` **33 groups, 1164 passed, 0 failed**; strict parity 10 passed; Windows-target check/clippy rc 0. Tests executed include root-help, `/dev/full`, Antigravity metadata, host unit scalar. Installed `pro5 --help` lists all 17 custom family lines; `--version` 1.1.0. |
| FRF-R3 skill/process wiring | **PASS** | Greps found `pro5 audit report --run` (retrospective.md:5), `pro5 tdd record` (behavior-testing:15), `pro5 change approve` (closure.md:25), task-ledger authority clauses, `--locked`/CI distinction in `pentapro-engine`; `validate_collection.py` 0 issues; `test_factory_agents.py` 10 OK. |
| FRF-R4 docs onboarding | **PASS** | `test_release_distribution.py` 5 OK (warning before install command, quick start, OpenCode/Antigravity rows, Claude/Cursor note, Copyright, release tree); `validate_collection.py` **1103 Markdown, 2979 links/anchors, 27 version checks, 0 issues**; domain index link exists; stale-token grep only historical contexts. |
| FRF-R5 inventory/verify parity | **PASS** | `check_script_inventory.py` → `OK: 55 in-scope files classified`; 15 tests OK across inventory/verify/release; negative controls: baseline inventory fails new missing-path test, removing check from `/tmp` verify.sh fails verify test; verify has strict setup and nine expected commands mirroring CI non-receipt steps with documented normalizations. |
| FRF-R6 PTY sync | **PASS** (environment caveat) | `expect_input` waits markers with 20 s bound; assertions unchanged except injection; focused test 10/10 sequential foreground and 6/6 concurrent foreground-parent passes; full cargo test passed. Shell background `&` sets SIGINT ignored, so such backgrounded Ctrl-C test invocations fail by POSIX async-job rule (not a marker race). |
| FRF-R7 sync/local | **PASS** | `package_plugin.py --check` rc 0; versions bundle 3.8.2, Setup 2.11.2, Software Factory 1.6.1, Behavior Testing 1.3.2, Engine 1.6.1; README matches; mirror diffs empty; three `.opencode/agents` model lines retained; `host check` 18/18 current with exactly three metadata-customized; fresh release/installed hashes match (`pro5` `7dab0825…5042e`, `openspec` `f3ab226f…058fe`); Cargo metadata hashes unchanged; openspec 2.4.1. |
| FRF-R8 evidence/closure | **PARTIAL (pre-closure expected)** | Self-contained dispositions; `verify.sh` rc 0; lessons 63 entries, 99 legacy-only findings, **0 post-LL-030**; frozen archive/run paths 0 changed files; run VERIFY with T1-T7 done and T8 running; acceptance/archive/publication remain ordered after verification/review. |

## Full verification entrypoint

`PYTHONDONTWRITEBYTECODE=1 bash scripts/verify.sh` → **rc 0**: **1103 Markdown files, 2979 local links/anchors, 27 version checks, 0 issues; 55 in-scope files; 20 evaluation cases; 231 Python tests OK/14 skipped; Node 27+4 passed; whitespace clean**.

## Blocking findings

None against FRF-R1..R7. FRF-R8 closure steps intentionally pending.

## Non-blocking findings / gaps

1. **Proof/report synchronization (NB-01/NB-02):** proof recorded pre-closure `1102 Markdown` vs current `1103`, and referenced `verify-frf-01.md`/planned PTY repetitions before saved report; update counts and report reference, noting background-shell SIGINT caveat.
2. **Capture staging exceptions:** missing pinned-oracle source file (probe missing `released-generated-fingerprints.ts`) exits 1 with Python traceback instead of clean exit 2; safety (output preserved/temp cleaned) held; `out.rename(backup)` also sat outside try.
3. **Output-error coverage:** `/dev/full` tests stdout only; stderr shares hook but no direct test; Windows pipe/disk unverified.
4. **Root-help assertion:** asserts presence of 17 lines, not exact family count or Clap core unchanged (diff inspection confirms only `after_help` changed).
5. **Environment delta:** local Rust 1.100.1/Node 26 vs CI 1.100.0/Node 24; `--locked`, no lockfile change; Windows/macOS native runtime and host/model trials remain external.
6. **PTY background note:** do not run Ctrl-C PTY test as shell background job (`&`); foreground/foreground-parent parallel execution is reliable.

## PDSA and lesson candidate

- Plan/Do/Study/Act: reviewed contract/evidence/snapshot, ran focused/full gates and isolated negative controls, matched proof counts, isolated PTY background SIGINT artifact, left source unedited. No second correction loop needed.
- Lesson candidate: when stress-testing signal/PTY tests, run concurrent repetitions under a foreground parent rather than shell async jobs (`&`) because POSIX shells ignore SIGINT for async children; verify signal dispositions before attributing failure to flakiness.
