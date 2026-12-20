# Delta Verification Report — `frf-verify-02`

- **Invocation ID:** `frf-verify-02`; Run `factory-readiness-followup`, record_version 6.
- **Tested snapshot:** `ada38f20e94447262f46e3d059304a84e0d9f64d663133a0662f9472c3f3f7e5` at HEAD `132b5ed81956686a6745d1c89caf1bdb02e21375`; independently confirmed before/after checks; unchanged by invocation.
- **Environment:** Linux; Python 3.12.6; Node v26.15.1; rustc/cargo 1.100.1; Windows target installed; `~/.local/bin/pro5` 1.1.0 / `openspec` 2.4.1.
- **Scope:** Read-only; no project files/records/indexes edited; probes under `/tmp/opencode`.

## Verdict

**PASS with non-blocking closure-record findings.** F-01, F-02 and F-03 verified resolved; F-04 (final proof/run record/post-archive counts and task evidence) remains to synchronize at closure from final output. No blocking source/test defects.

## Corrections verified

- **F-01 verify/CI parity — RESOLVED.** `test_verify_sh.py` parses active non-comment lines, verifies exact preamble/nine commands, and includes mutation controls failing when preamble/CI commands/comments are disabled/altered. Focused combined suite 16 tests OK; mutation test passed.
- **F-02 capture staging — RESOLVED.** Staging wraps generation in `try/except Exception` (not KeyboardInterrupt/SystemExit), reports clean `capture staging failed` exit 2, guards backup rename; focused 9 tests OK; independent missing-fingerprints/malformed-package probes rc 2, no traceback, output preserved, no staging leftovers.
- **F-03 Clap-core scope/stderr — RESOLVED.** README documents Clap-core exception; Rust stdout and stderr `/dev/full` tests pass.
- **F-04 record sync — partial at VERIFY, required at closure.** `proof.md` 1104 vs actual 1105 Markdown after review-frf-01; run tasks evidence still had old 7/LL-060..062/1164/1102/231 and stale pending next-action. Must update from final post-archive output.

## Exact checks

| Check | Result |
| --- | --- |
| Snapshot | `ada38f20…` at `132b5ed…` matches record |
| Capture focused | 9 tests OK |
| Inventory/verify/docs focused | 16 tests OK |
| inventory/package/validate | 55 in-scope; metadata OK; 1105 Markdown, 2979 links, 27 versions, 0 issues |
| `scripts/verify.sh` | rc 0: 1105 Markdown, 2979 links, 27 versions, 0 issues; 55 in-scope; 20 cases; 234 Python OK/14 skipped; Node 27+4; whitespace clean |
| Cargo | fmt rc0; clippy rc0; 33 groups, 1165 passed/0 failed; strict parity 10; Windows-target check/clippy rc0 |
| Lessons | 64 entries; findings only through LL-030; 0 post-LL-030 |
| Host/mirrors/local | host check current 18/18 with 3 metadata customizations; skill/plugin mirrors clean; three model lines preserved; installed/release hashes `7dab0825…`/`f3ab226f…`; crates metadata hashes match |
| Frozen paths | 0 changed files in archive/existing runs |

## Residual non-blocking findings

1. **F-04 closure sync:** update proof Markdown count, all `run.json.tasks` evidence/next_action, and archive/baseline final counts from final command output.
2. **Capture residual (low):** `out.parent.mkdir` and `tempfile.mkdtemp` remain before inner staging try; restore `backup.rename(out)` not re-guarded. No output mutation occurs before those points; optional later hardening.
3. **Stderr observability (low):** stderr full test asserts exit 1/empty stdout; message text covered by stdout test.
4. **Environment/limits:** Rust 1.100.1/Node 26 local vs CI Rust 1.100.0/Node 24; no native Windows/macOS runtime, pinned-oracle replay, live network, model trials or host-global changes.
5. **Proof FRF-R5** could mention active-line/mutation controls explicitly (already in mapping text).

## Coverage gaps and PDSA

No native Windows/macOS runtime; no live oracle/installer/model trials; verify CI parity remains one-way by design; `mkdtemp`/parent-mkdir failure untested. Plan: re-verify F-01..F-03 and FRF-R1..R8 evidence; Do: snapshot, focused/full gates, mutation checks, host/mirror/hash checks, malformed/staging probes; Study: all source gates match except report-inclusive Markdown count and stale run tasks; Act: recorded closure-time sync mandatory before acceptance. Lesson candidate: derive final counts only after all reports/archive exist and propagate atomically to proof and run record task evidence.
