# Factory delta re-review — `frf-review-02`

- **Invocation ID:** `frf-review-02`; **Run:** `factory-readiness-followup`, record_version 6.
- **Reviewed snapshot:** `ada38f20e94447262f46e3d059304a84e0d9f64d663133a0662f9472c3f3f7e5`, HEAD `132b5ed81956686a6745d1c89caf1bdb02e21375`; scope change `32e45cdd…4e79`, source `0cd219fc…158c`.
- **Verdict:** **No blocking findings.** F-01..F-03 triggers resolved; F-04 closure sync expected; new residual non-blocking findings listed.

## Prior findings status

- F-01 verify-parity mutation gaps: **resolved for reported triggers** (active-line parser, exact ordered command/preamble checks, mutation controls; independent comment/prefix mutations now fail).
- F-02 capture staging exceptions/test boundary: **resolved for reported paths** (clean exit 2/no traceback, guarded backup rename, post-capture staging failure and prior/no-prior output rollback tests; symlinked dist still followed `tree_hash` SystemExit).
- F-03 Clap-core scope/stderr: **resolved** (README/contract scope exception; stderr `/dev/full` Rust test passes; root help/version Clap behavior documented).
- F-04 proof/run evidence sync: **still open, closure-only** (proof 1104 vs live 1105 Markdown; run task evidence old counts/pending).
- Verifier notes: stderr covered; Windows remains limit; root-help test presence-only; environment delta/PTY background note accepted.

## Residual non-blocking findings

- **FR2-01 (P3):** verify structure test checked preamble presence but not ordering; moving `cd`/`PYTHONDONTWRITEBYTECODE` after commands still passed.
- **FR2-02 (P3):** `tree_hash` raised `SystemExit` for symlink/non-regular oracle dist and pre-`try` mkdir/mkdtemp failures escaped clean exit-2 handling (output preserved/staging cleaned; symlink-dist `--record` probe exited 1 without traceback).
- **FR2-03 (P3):** closure evidence/count/task-index synchronization pending (F-04).

## Executed checks

Focused 13 tests OK; `scripts/verify.sh` rc 0 (1105 Markdown/2979 links/27 versions/0 issues; 55 inventory; 20 cases; 234 Python OK/14 skipped; Node 27+4; whitespace clean); `cargo test --locked` 33 groups/1165 passed/0 failed incl parity 10; fmt/clippy rc0; package/validator/inventory rc0; host check 18/18 current with 3 customizations; mirrors clean; lessons 64 entries 0 post-LL-030; `git diff --check` clean. No files edited.

## Limitations and PDSA

Linux local only; no native Windows/macOS runtime, pinned-oracle replay, live network/host/model trials; strict parity not independently rerun by reviewer; run-log artifacts excluded from source identity. Lesson candidate: structure tests strengthened to exact lines must also assert ordering for setup lines whose order changes execution semantics.
