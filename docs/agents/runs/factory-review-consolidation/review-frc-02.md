# Delta re-review `frc-review-02` — Changes requested

- **Invocation:** `frc-review-02`, attempt 2; task `FRC-T3-REVIEW`; run `factory-review-consolidation`, record_version 5; fresh read-only `factory-reviewer`.
- **Snapshot:** HEAD `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e` + corrected working tree; no files edited by review.
- **Scope hashes:** source `60adea07922e17399dbb10f8aab3a8c5951ada9fc66705cbbf8fc027f6db8462`; change `c3b165ff0b3b7bf0da4ecddec9f8d1f628ac3aff010f3a3c34009d29efeced6d`; all `3f49a689c13234e03c66e748e13568862d8ab367e6fd6930c4ac46052f56d5fa`; head `9c5af73…`.
- **Verdict:** **Changes requested** — 1 new blocking finding (B-04), 1 non-blocking (N-04); all prior B/N findings resolved.

## Blocking finding

- **B-04 — Historical committed post digest truncated/incorrect in both provenance records.** Actual old blob hash `bff4f6b3d400a012099a8416d65dcc27e690dbafe35605cea4287e5a8f4368d6`; disclosure and summary recorded missing `cc` (62 chars) `bff4f6b3d400a012099a8416d65d27e690dbafe35605cea4287e5a8f4368d6`. Need correct full 64-char historical digest in both, recompute current post hash (editing summary changes it), update disclosure; validate frozen files/tests. Note prior B-03 current replacement hash was correct for prior bytes.

## Non-blocking finding

- **N-04 — Archive completeness test can be satisfied by prose links outside index section.** Test searched entire README; recent dirs referenced in prose could mask deleted index bullet. Correction: parse only lines under `## Complete archive index` and compare exact bullet list/directory listing.

## Prior findings resolution

- B-01 archive index: resolved (45 unique sorted links, all targets exist, validator 0 issues).
- B-02 packaged guide exceptions: resolved (section + assertions).
- B-03 current replacement hash: resolved for then-current bytes; see B-04.
- N-01 mutation cases: resolved (weakened CI host check and engine rewrite/version rollback mutations pass).
- N-02 README historical observation link: resolved.
- N-03 plan Section 9 clickable links: resolved.

## Checks executed

Targeted Python suites 39 OK; run_state check_records 9 passed; compat audit_report 3 passed; cargo fmt/check; git diff --check; validate_collection 1209 MD/3190 links/0 issues; inventory 59; package check; eval cases 20; lessons 18/0; check-records active 5/0; frozen diff exit 0; archive index 45/45; scope hashes. Limits: delta pass only; full verify/Cargo suites/CI/hosted/T4/T5 not run.

## PDSA summary

- Plan: recheck prior findings, inspect corrections, run targeted checks.
- Do/Study: archive index/packaged guide/mutations/cross-links fixed; exact hash check found B-04 and N-04.
- Act: Changes requested with single blocking correction; no edits.

## Lesson candidate (English)

Verify full recorded digests (64 hex chars) rather than prefixes; extract tokens and compare exact `sha256sum`/`git show`.
