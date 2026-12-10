# Independent re-review — I11 fix batch (`i11-review-02`)

Reviewed snapshot: source `3fe90f27e19339c602da31cbe114c86bd0a3e1486fd243791fb53f0313d53097`.

## Verdict

**Changes requested** — B1 and N1–N5 were confirmed resolved, but the N3 fix
introduced one new blocking defect in its Windows test.

## Blocking finding

- **B2 (P2)** — the new exec-level Windows test created its temporary Git
  repository from `std::env::temp_dir()` without canonicalizing it. On Windows
  `fs::canonicalize` returns a verbatim `\\?\` path, while `receipt::exec`
  rejects a receipt parent whose canonical form differs from the supplied path
  (`unsafe_path`). The test would therefore panic before reaching the timeout
  path, so the Windows unit-test evidence for the failed-helper case could not
  exist.

## Confirmed resolved

- B1 timing arithmetic (12 s delay > 6 s timeout after the correction, 25 s
  post-kill wait, 30 s positive control).
- N1 cwd-vs-`--repo` and absolute-external receipt tests.
- N2 production query seam and Windows two-link test.
- N4 guard armed only after a successful `create_new`.
- N5 unconditional temp working directory.
- N6 accepted as declared behavior.

## Fix batch applied after this review

| Finding | Correction |
| --- | --- |
| B2 | The Windows test canonicalizes its temp repo after creation before calling `exec`. |
| P3 (test seam) | The failed-helper seam is a thread-local instead of a process environment variable. |
| P3 (evidence) | Evidence counts updated (receipts 15). |
| Test strength | A Windows test asserts the production `taskkill` resolution is an absolute System32 path; the journey timeout is 6 s for a 2 s readiness margin. |

Re-check: fmt, Linux and Windows-target clippy, Windows-target check,
`cargo test --locked` (215 unit, receipts 15), strict parity and
`scripts/verify.sh` all pass.

## Limits

Windows execution remains unavailable; the timing and canonicalization fixes
are reasoned from documented behavior and in-repo precedent. This report covers
the pre-fix snapshot; a final focused re-review is pending.
