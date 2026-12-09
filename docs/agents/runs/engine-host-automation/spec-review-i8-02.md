# I8 independent spec review — round 2 (`spec-i8-02`)

- Run: `engine-host-automation`; reviewer: independent `factory-spec` dispatch; read-only; same review context as `spec-i8-01`.
- Reviewed snapshot: HEAD `d4ed94330592ce364e721a1a6595c4fbb9c94890`; `source` `7f42033e565d5d847304c246bbd0d131454feb444d4ea97b16214a260bb29e20`; `change` `185c8f73037f2c5f5482e8998e62f9ea4c7d0218f4df6faf52cb6c7d5eb63ffc`; `all` `4a1cde3af340337be4348753945ac700669a73e31fb56e2c0e6b0cb88dcfe6cc`.
- Verdict: **PASS WITH NOTES** — all three blocking findings and all ten non-blocking findings from round 1 are resolved; no remaining blocking finding.

## Confirmed corrections

- **B1** — `S0` is pre-apply provenance; first apply checks current == `S0`; journal records `pre_apply_snapshot` and `result_snapshot` `S1`; recover validates journaled per-action `before_sha256`/`after_sha256`/`state`, not `current == S0`; identical completed retry uses `S1` or a fresh authorization; `transaction_id == plan_id`.
- **B2** — declared `name` and filename stem are normalized (`_`→`-`; `.agent.md`/`.md`/`.toml` stripped) before comparison; shipped `factory_spec` templates are not findings.
- **B3** — PP↔I8 traceability table added; PP-15 is deferred to I9 and removed from the I8 governing list; PP-09 is explicitly partial.
- **N1–N10** — record/candidate lesson vocabulary, `skip` domain, `profile_id`, `pdsa.outcome`, `transaction_id`, metrics ledger creation/empty state, `source` fingerprint precision, unknown-cause dedup key and `.agent.md` stem extraction are resolved.

## Residual notes and dispositions

The reviewer recorded five minor wording/lifecycle notes; none blocks implementation or makes a row untestable. They were aligned after the review:

1. `oracle-matrix.md` contract-oracle parenthetical no longer lists PP-15 as in scope; it is marked deferred.
2. `process.md` I8-D-09 now says pre-apply `source` snapshot `S0` provenance, not "current snapshot".
3. `process.md` resumption now says same authorization identity and journaled per-action state, not "expected snapshot".
4. `oracle-matrix.md` I8-SETUP-10 now says pre-apply `S0`.
5. A `rolled_back` journal is now explicitly terminal for that transaction/authorization; re-apply requires a new plan/transaction ID or an explicit developer-authorized recovery decision.

These are editorial/clarifying alignments; the normative contract reviewed at `185c8f73…` is not weakened. The gate snapshot is recorded at the post-alignment change hash with this delta stated.

## Limits

Contract-only, read-only review: no build, test, `scripts/verify.sh`, behavioral trial or cross-platform check was run by the reviewer. Passing spec review is not implementation or result acceptance; I8-D-01..15 still require explicit developer approval.
