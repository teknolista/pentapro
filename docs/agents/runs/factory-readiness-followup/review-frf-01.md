# Factory review — `frf-review-01`

- **Invocation ID:** `frf-review-01`; **Run:** `factory-readiness-followup`, record version 5.
- **Reviewed snapshot:** `c27b53c88e2216125ad02bb6eae05c6bc6a7d02f5e9c0709aee5432e4f86c910`, HEAD `132b5ed81956686a6745d1c89caf1bdb02e21375`; source `994d0a13…3ec7`, change `a633b5de…4472`.
- **Verdict:** **No blocking findings.** Four non-blocking findings/gaps reported; not release approval.

## Findings

- **F-01 (P2, non-blocking) — verify-parity assertions accepted comments/prefix mutations.** Commenting out `set -euo pipefail`/`cd`/a CI validation command or changing `cd "$(dirname "$0")/.."` to `../..` still passed raw substring checks. Correction requested: parse active non-comment shell/workflow lines, compare exact preamble/commands, add negative mutation controls.
- **F-02 (P2, non-blocking) — capture generation exceptions escaped clean exit-2 handling.** Malformed `package.json` with `--record` or corrupted fingerprints produced Python traceback/exit 1 instead of clean exit 2 (output preserved/staging cleaned), `out.rename(backup)` sat outside guarded block, and the generation-failure test only failed before staging. Correction requested: handle staging failure cleanly without masking KeyboardInterrupt/SystemExit, guard backup rename, add post-capture staging failure and no-prior-output record-failure tests.
- **F-03 (P3, non-blocking) — Clap-core output failures outside guard; stderr untested.** Root `--help`/`--version` to `/dev/full` exit 0 (Clap behavior) while custom runtime print failures exit 1 `io_error`; direct stderr regression missing. Correction requested: route or explicitly document Clap-core exception and add stderr test.
- **F-04 (P3, non-blocking) — proof/run evidence pre-closure drift.** Proof cited `verify-frf-01.md` before created, counts 1102 vs 1103/1104, and run T6 evidence named LL-060..062 while LL-063 existed. Correction requested at closure: final counts/links/task evidence from exact output.

## Scope and checks

Full working-tree diff and untracked change/run/test files inspected. Executed `scripts/verify.sh` rc 0 (1104 Markdown/2979 links/27 versions/0 issues; 55 inventory; 20 cases; 231 Python OK/14 skipped; Node 27+4; whitespace clean), package/validator/inventory checks, focused Python tests 22 OK, `cargo test --locked` all pass (parity 10), fmt/clippy rc 0, focused i17 3/3 foreground, `host check` 18/18 current with 3 metadata customizations, mirrors clean, binary hashes match, lessons 63 entries with 0 post-LL-030. Isolated mutation probes confirmed F-01/F-02; no files edited.

## Limitations

No native Windows/macOS runtime, pinned-oracle replay, live network/host integration or model trials. CI pins Rust 1.100.0/Node 24 vs local Rust 1.100.1/Node 26.15.1. Strict parity not independently rerun by reviewer under `PENTAPRO_PARITY_STRICT=1` (normal parity passed). `verify-frf-01.md`/events were written after dispatch and are excluded from source fingerprint.

## PDSA and lesson candidate

Plan/Do/Study/Act: bounded diff/caller/consumer inspection, full local checks and adversarial probes; core behavior held and no test was weakened; returned non-blocking findings. Lesson candidate: pair preservation/parity safeguards with negative controls at the exact protected boundary (pre-staging failure did not test staging rollback; raw substring assertions stayed green after disabling lines). Correction/result: inject generation-phase failure after staging and parse active non-comment shell/CI lines; verify new negative controls fail. Limits: does not replace real pinned-oracle replay, native Windows/macOS runtime or hosted CI evidence.
