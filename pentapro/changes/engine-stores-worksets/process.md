# PROCESS — I4 execution

## Flow (required)

1. Open change (this directory) — done.
2. Complete 5-pillar spec and run **spec review**; resolve findings before dependent implementation.
3. Implement in Rust (small verified slices, RED/GREEN).
4. Run **verification + independent review** on fixed snapshot; fix and re-gate as needed.
5. Request explicit **developer acceptance**.
6. Consolidate, archive, commit, push (per approved authority), record receipts.

## Tasks

- [ ] I4-P1 Recover ENG-010 upstream behavior matrix and pin oracle fixtures.
- [ ] I4-P2 Finalize PRODUCT/PROJECT/PRODUCTION/PROOF/PROCESS contract.
- [ ] I4-P3 Spec review and finding resolution.
- [ ] I4-P4 Implement supported root/env/config precedence behavior.
- [ ] I4-P5 Implement stores/worksets/markers/legacy layout behavior as scoped.
- [ ] I4-P6 Implement migration behavior as scoped (or explicit refusal with contract).
- [ ] I4-P7 Differential tests, negative tests, docs.
- [ ] I4-P8 Verification gate.
- [ ] I4-P9 Independent review gate.
- [ ] I4-P10 Developer acceptance, consolidation, archive, publication.

## Authority

- This file records planned flow; it does not itself grant acceptance or publication beyond what the developer explicitly authorizes.
- Sequential rule: I5 does not start before I4 is accepted/consolidated/archived/published, unless developer explicitly changes order.

## Gates (explicit)

| Gate | Required before | Evidence required | Status |
|---|---|---|---|
| G-SPEC | Dependent implementation | 5-pillar contract complete; ENG-010 matrix recovered/reviewed; `factory_spec` review completed; findings resolved; reviewed contract snapshot recorded | Pending |
| G-IMPL | Verification/review | Rust slices implemented with RED/GREEN; differential evidence vs pinned OpenSpec baseline; docs/tests updated | Pending |
| G-VERIFY | Developer acceptance | Required checks run on fixed snapshot; `factory_verifier` evidence recorded; coverage/gaps explicit | Pending |
| G-REVIEW | Developer acceptance | Fresh independent `factory_reviewer` on fixed snapshot; blocking findings resolved or explicitly accepted by developer | Pending |
| G-ACCEPT | Consolidation/archive/publish | Explicit developer acceptance recorded with scope/snapshot | Pending |
| G-CLOSE | I5 start | Consolidation/archive/publication receipts recorded per authority; roadmap/index updated | Pending |
