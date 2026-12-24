# Independent review `frc-review-01` — Changes requested

- **Invocation/run/task:** `frc-review-01`, attempt 1; `factory-review-consolidation`, record_version 4, state `VERIFY`; fresh read-only `factory-reviewer`.
- **Observed snapshot:** HEAD `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; 55 modified tracked files + 6 untracked files/directories; no files/Git state modified.
- **Scope hashes:** source `a6776681405492a8214c20c11d68e2f0dc055596f95eb1ae098e42184a4069cb`; change `c3b165ff0b3b7bf0da4ecddec9f8d1f628ac3aff010f3a3c34009d29efeced6d`; all `d9962fb8f2c7dc092eba80ba37d6e363e47000cbc958248ad6068f11f927e7a0`; head `9c5af73…`.
- **Model/host metadata:** observed `opencode-go` / `deepseek-v4.1-flash`; effort/usage unavailable.
- **Verdict:** **Changes requested** — 3 blocking, 3 non-blocking findings.

## Blocking findings

- **B-01 — Archive README claims complete archived-change index that does not exist.** `pentapro/changes/archive/README.md:30` claims complete list below; file has 45 archive directories, README only mentions/links 10; related overclaim in plugin-distribution:215. Validator cannot detect missing index. Correction: generate/append complete directory-derived index with valid links, update claim, add deterministic count/link check.
- **B-02 — Packaged run-directory guide omits required known historical exceptions.** `skills/setup-pentapro/assets/runs-readme.md` lacks exceptions present in `docs/agents/runs/README.md:23-29` (5 foreign-root runs, 8 legacy non-DONE states, I18 ledger); existing tests only assert generic closeout/check-records. Correction: add required exception documentation to packaged guide preserving generic/no-repo-CI wording; update template/ownership tests; run tests.
- **B-03 — Provenance disclosure records incorrect replacement hash.** `docs/agents/runs/factory-metrics-pilot/inputs-disclosure.md:11` says `84ec647e…`; actual post is `41a8acd9904046e9f9c6000cc4ea5318d4fe0f05c17346d9285c7ba076bc3704`. Other values verify (proposal `f1e0e154…`, historical committed post `bff4f6b3…`, 607 lines/15 sections, frozen diffs clean). Correction: update disclosure to actual hash, recheck all hashes and rerun validate_collection.

## Non-blocking findings

- **N-01 — New mutation-sensitive guards work but two assertions lack explicit mutation coverage.** Append ` || true` to CI host check rejected; engine rewrite pattern rollback rejected by assertion, but mutation lists lack explicit cases. Optional: add explicit mutation cases.
- **N-02 — README link for prior host observations targets 2026-12-24 anchor.** Text says prior 2026-12-20/2026-12-11 observations remain preserved, link points `#revalidation-observations-2026-12-24` (all links resolve). Correction: link checklist top or historical anchors.
- **N-03 — Plan Section 9 references §11/LL-081 in prose without clickable cross-link.** Add direct link to archived metrics-pilot change (and optionally lessons file).

## Verified coverage and evidence

Audit fix matches events summary and tested terminal states/human counts; version sync 1.1.1 complete across Cargo/lock/feedback/engine workflow escaped patterns/README/roadmap/parity/engine skill, unrelated litrs 1.1.0 untouched; frozen provenance files diff clean; run-record exception counts accurate; OpenCode permissions verified in host v2.6.7 and local mirror; metrics/retrospective ordering consistent across guidance; authored scenarios exist; CI direct host check + tests; inventory 59 files/scope/stale tests; test targets 31/31; schema mirror negatives; docs/root files verified; collection 1207 MD/3143 links/0 issues; lessons 16/0; active check-records 0 findings.

## Checks executed

validate_collection, check_script_inventory, package_plugin --check, run_skill_evals --check-cases, factory journey PASS, Python 256 OK/14 skipped, Node 27+4, cargo fmt, targeted compat/audit/version/i13/i15 tests, scope/status/events/lessons/host, opencode debug agents/copilot 27/agy 6, git diff --check/frozen diffs, sha256 verification (found B-03), targeted mutation probes. Not executed: full clippy/test/parity/verify.sh (covered by verifier), hosted CI, native non-Linux runtime, T4/T5 steps.

## Limits

Read-only local Linux; no hosted CI/remote/model trials; full generated capability matrix sampled only; T4 archive/acceptance/metrics/publication/retrospective pending.

## PDSA summary

- **Plan:** independently verify fixed snapshot against FRC-R1..R4 and policy/tests/evidence.
- **Do/Study:** broad gates and static/mutation probes pass; three documentation/provenance artifacts incomplete or wrong (B-01..B-03).
- **Act:** Changes requested in one batch; no edits by reviewer.

## Lesson candidates (English; persistence pending)

1. Do not claim a complete generated index unless entries exist and are checked; generate from directory listing and assert count/links.
2. When guidance is required in tracked and packaged copies, assert both locations or centralize source.
3. Compute recorded provenance hashes from final artifact bytes after all edits.
