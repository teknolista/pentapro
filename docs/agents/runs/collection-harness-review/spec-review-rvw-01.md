# Specification review rvw-spec-01

- Invocation: `rvw-spec-01` (`factory-spec`)
- Result: **NOT PASS — 3 blocking findings, 4 non-blocking notes**; read-only.
- Blocking:
  - B1 false premise: `scripts/tests/test_agent_profiles.py:134-142` already checks tracked `.github/agents` bodies/metadata through `check_agent_profiles.py`; residual gap is exact six-file presence/no-skip/extra rejection.
  - B2 `.github/agents` is tracked canonical source, not ignored local install; split tracked vs ignored scope and limit metadata-preservation wording.
  - B3 process omitted explicit acceptance/authorization gate before archive/shipper; corrected with recorded advance-authorization/waiver from developer's instruction to correct and call factory-shipper at end.
- Notes: N1 exact pre/post OpenCode metadata check; N2 targeted stale-doc grep/allowlist and exact profile command; N3 synthetic oracle fixture needs package.json type module/isolated Git identity/computed record values and missing-output check; N4 lesson LL-050 conditional wording and run-record bookkeeping.
- Baseline checks confirmed: validate_collection 1002 Markdown/2758 links/0 issues; package/script/eval checks pass; `test_agent_profiles` 10 OK; profiles 18/18 current; hosted CI for `e628be2` and `eed9bb6` all success.
