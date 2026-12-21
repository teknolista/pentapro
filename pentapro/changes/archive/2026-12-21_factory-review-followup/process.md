# PROCESS · Change: factory-review-followup

## Authority and sprint state

- Developer request 2026-12-21: evaluate attached independent review responses carefully, fix genuine pending items, consider the set approved and archive the change, trigger `factory-shipper` for publication, then review recent changes/factory process/skills/agents/harness/Pro5 usage/script testing/artifacts/README, apply corrections, archive and ship again; refresh the project-installed PentaPRO collection and update local Pro5. This change consolidates all genuine corrections into one sprint under normal branch commit/push authority plus one bounded receipt-only closeout. Excluded: tag/release/deploy/merge/force-push/history rewrite/dependencies/host-global config. Accepted under recorded developer approval.
- Run record: `docs/agents/runs/factory-review-followup/run.json` and `events.jsonl`; only orchestrator writes. Required gates: `frf-spec`, `frf-verify`, `frf-review`, `frf-accept`.
- Execution note: independent review reports were read-only; implementation starts only after this contract passes spec review. `frf-spec-01` NOT READY findings (B-01 save/archive lifecycle contradiction, B-02 read-only role vs metrics write, NB-01..NB-06) were corrected in this contract before a delta review. Ignored local `.agents/`/`.opencode/` copies are refreshed before the first T3 `verify.sh`/host check while preserving the three recorded OpenCode `model:` lines; they remain outside the reviewed fingerprint.

## Tasks

- [x] FRF-T1 Contract and specification review — `frf-spec-01` NOT READY corrected (B-01/B-02/NB-01..06); `frf-spec-02` ready for implementation (0 blocking; 4 notes applied); reviewed change `008be3ae…` → final pre-implementation `44e15b55…`.
- [x] FRF-T2 Implementation — transition-aware Pro5 guard + tests, specific receipt diagnostics + tests, skills/guides/templates wired, verify.sh/CI checks + tests, archive/review notices, versions 3.9.0/SF 1.8.0/PentaPRO 4.3.2/Setup 2.12.0, README/AGENTS/distribution/parity sync, LL-077/LL-078, ignored copies refreshed preserving 3 OpenCode model lines.
- [x] FRF-T3 Verification/review — `frf-verify-01` PASS WITH NOTES/0 blocking; `frf-review-01` no blocking (FRF-REV-01..04); corrections FRF-REV-01..03 applied; `frf-verify-02` PASS delta; `frf-review-02` no blocking; full local collection/Cargo/parity/Windows-target/profile checks green.
- [x] FRF-T4 Acceptance/closure records — developer approval recorded in acceptance gate; baseline pillars, archive notice/index, README review pointer and run record reconciled; change archived preserving pre-archive `change` gate; lessons 8/0; publication pending.
- [ ] FRF-T5 Ship via `factory-shipper`, confirm remote/CI, complete bounded receipt-only closeout, reinstall/verify local Pro5 binary and final ignored collection/profile state (pending at archival snapshot; final outcomes owned by run.json/events.jsonl and Git).

## Write scope

- Planned paths in `project.md`; active change `pentapro/changes/factory-review-followup/*`; run evidence `docs/agents/runs/factory-review-followup/*`; affected baseline pillars and archive README/indexes at closure.
- Frozen/read-only: archived changes and historical run records/review reports, `Cargo.lock` (no dependency change), release/tag/deploy authority, host-global configuration.
- Ignored local installs (`.agents/skills`, `.agents/plugin`, `.agents/agents`, `.opencode/agents`) refreshed before the first T3 verification while preserving existing metadata customizations, rechecked after local Pro5 reinstall/at closure, and never committed.

## Reviews, resumption and next action

- Next action: publish the archived snapshot through `factory-shipper` and complete bounded receipt-only closeout; run.json/events own confirmed outcomes.
- Stop conditions: named blocker, unavailable required evidence, or developer instruction. Bounded corrections followed PDSA; two review rounds produced no blocking finding.
