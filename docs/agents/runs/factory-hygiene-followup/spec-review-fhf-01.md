# Specification review `fhf-spec-01`

- **Task:** `FHF-T1`
- **Run:** `factory-hygiene-followup`
- **Invocation:** `fhf-spec-01`
- **Record:** `docs/agents/runs/factory-hygiene-followup/run.json` v1
- **Input fingerprint:** `492bcb7eaf94e2353b2438ed679d5742c71315a44b2309301c6f621d4d908ddf`
- **Reviewed snapshot:** `492bcb7eaf94e2353b2438ed679d5742c71315a44b2309301c6f621d4d908ddf` at HEAD `6bc0390c98e471bcc14c32c6d21c92ba3cdd56fc` (unchanged after read-only review)
- **Scope hashes:** source `bb0a3638ea86868a9adb42600597704dc3280563efa0f86e6afa031bc7863437`; change `77cb01cbdc5edb47514361ba3900f4576146314a2716bc5b737829307610c271`
- **Verdict: NOT READY — 3 blocking findings, 4 non-blocking findings.**

## Blocking

- **B-01 — "remaining/every test binary" fixture claim was false.** `test/workset_open.rs` (`write_executable`), `test/store_setup.rs` (`pre-commit` hook), `test/worksets.rs` and `test/version.rs` still created executable fixtures in-process while `change.md`/`product.md`/`project.md` scoped only four files and `LL-069` claimed every test binary. Correction: expand scope and convert remaining writers or narrow claim; correct `LL-069` and add a source sweep.
- **B-02 — Archive contains two newly added lessons and preservation wording was inaccurate.** Baseline HEAD `6bc0390` has 68 entries (`LL-001`–`LL-068`); archive has new `LL-069`/`LL-070`. `proof.md` claimed "SHA-256 recorded" without a value. Correction: scope new entries explicitly, preserve `LL-001`–`LL-068` byte-for-byte, record archive SHA-256, and correct `LL-069` per B-01.
- **B-03 — Lifecycle/gate evidence ahead of actual gates.** Change/proof claimed accepted/recorded gates while verification/review were pending and run record was at INTAKE with no gates/tasks/events beyond dispatch. Correction: state actual phase, update run record through the Pro5 record route with required gates/tasks/state and evidence references; only mark accepted/archived/published after corresponding gates/effects.

## Non-blocking

- **N-01 — Explicit write/shipping scope needed.** Enumerate new/moved/deleted paths in process/shipper packet and verify untracked destinations are staged; PR-08 wording should remain planned until shipment confirmed.
- **N-02 — Closure must index this run in `docs/history/reviews/README.md` and update link count/locator.**
- **N-03 — Proof provenance/editorial precision.** Bind checks to tested snapshot hashes, distinguish preceding-session vs final evidence, report planned filenames, align `--locked` and "tag/release" vs branch publication wording, record dispositions hash.
- **N-04 — Preserved-behavior summary omitted manifest/checker path, test coverage and lessons/plan documentation changes.**

## Verified checks

Manifest bytes identical (`4133b826...`); inventory 55 in scope; review index 62 links resolved; validate collection 0 issues; PR-01 archive pointer and PR-05 engine workflow test pass; PR-03 rejected with all support consumers non-Windows/unix-gated; lessons check active 0 entries/0 findings, archive 70 entries with legacy findings confined to `LL-001`–`LL-030`; `git diff --check` clean.

## Coverage gaps

Full `verify.sh`, Node suites, Cargo/parity/Windows-target checks, independent verification/review, archive move, shipper publication and receipt closeout remained for later phases. No files were edited by this role.

## PDSA summary

Plan: reconstruct intended closure from six-file contract, baseline, diff, run record and prior evidence. Do/Study: confirmed moves/gating/PR fixes; found scope/archive/lifecycle mismatches. Act: return NOT READY with corrections; rerun delta spec review on corrected contract.
