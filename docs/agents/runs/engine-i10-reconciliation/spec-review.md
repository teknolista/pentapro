# Specification review — I10 reconciliation

## Round 1 — `spec-rec-01`

Verdict: **reviewable with 5 blocking findings**, not approved.

1. The report snapshot was not defined as a concrete identity, so the I10 stale-snapshot defect could recur.
2. "Apply accepted findings" did not state that a source edit after a report invalidates the gate.
3. The advisory recheck was not pinned/observed at `b6bd079d`.
4. The record-correction plan edited the frozen I10 `run.json` while claiming history untouched; the helper cannot save that shape.
5. Corrected records asserted evidence and acceptance/archive before the artifacts existed.

Ten non-blocking findings covered invariants vs fixed lists, inventory scope, command paths, summary output, CLI probes, CI evidence, the branch-change fixture, post-archive links, acceptance recording and ordering.

## Correction

- Snapshot identity: base `HEAD` + `source` hash + reviewed paths; the shipper must prove the source hash at the shipped revision.
- Any source/skill edit after a report invalidates the gate.
- Advisory database pinned to `b6bd079d` with an observed `rev-parse` equality check.
- Frozen I10 `run.json` restored; `ERRATA.md` owns the stale pointer/next-action facts.
- Forward references marked pending; acceptance/archival wording deferred.
- Acceptance order fixed to acceptance → archive → post-archive validation → publish.
- Archived I10 RR-CLOSE cell restored; errata explains the frozen record.

## Round 2 — `spec-rec-01` recheck

The first recheck still found three blockers: binding to the published revision, acceptance ordering, and the RR-CLOSE cell rewrite. Those were corrected by binding base HEAD + source hash, re-pointing durable docs to the stable run record, restoring the archived cell, and fixing the sequence.

## Round 3 — final contract recheck

Verdict: **PASS WITH NOTES** on contract hash `8922146f…`; all six earlier notes were confirmed applied. Two editorial notes remained (REC-D-06 summary wording and two "HEAD" labels). They were applied after the PASS; the contract changed only editorially (final change-scope `80ce0972…`), with no normative change and no new review required. No blocking finding remains.

## Limits

This is a contract review, not implementation verification. It does not certify semantic correctness or host/model behavior.
