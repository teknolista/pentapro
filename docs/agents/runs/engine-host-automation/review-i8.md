# I8 independent review report — final PASS (`review-i8-03`)

- Run: `engine-host-automation`; reviewer role: `factory-reviewer`; read-only.
- Reviewed snapshot: HEAD `d4ed94330592ce364e721a1a6595c4fbb9c94890`; `source` `36bae45d4a32109c7878f8410588a34d996681c9e6fddb05f1696eb04adb731b`; `all` `ffad0708e624f8e0975559c2829911ed336191f25949b443a8006b5309797cb8`.
- Final verdict: **PASS**, no residual blocking finding.

## History

| Round | Invocation | Verdict | Finding |
| --- | --- | --- | --- |
| 1 | `review-i8-01` | FAIL | B1: completed retry did not validate per-action `after_sha256`, hiding a deleted `docs/agents/` target. Notes N1–N8. |
| 2 | `review-i8-02` | FAIL | B2: the B1 check produced a false conflict for an empty `ensure_lines` action with an absent target. |
| 3 | `review-i8-03` | **PASS** | B2 closed; B1 and N1–N8 remain fixed; no new defect. |

## Corrections covered

- B1: `verify_completed` re-reads every journaled action through `managed_target`/`read_absolute`, compares `after_sha256` and the ensure-lines prefix, and fails `conflict` on drift.
- B2: `validate_plan` rejects an empty `lines` array, closing the semantically empty action at the schema boundary.
- N1 strict bundle `files`; N2 confidence tokens; N3 finite `details`; N4 nested `tools` → unknown; N5 `denied` cosmetic rationale; N6 plain command naming; N7 superseded `next`; N8 human control-character sanitization.

## Evidence

- `cargo test --locked --offline`: 20 suites, 621 tests passed.
- `cargo fmt --all --check` rc 0; `cargo clippy --locked --offline --all-targets -- -D warnings` rc 0; `cargo build --locked --offline` ok.
- I1–I7 regression green; new commands route natively, never the compat facade.
- Journal state machine, strictness edges, privacy and compatibility re-checked with no new defect.

## Accepted residuals

- `confidence_token` still accepts prose such as "not confirmed" because it matches whole tokens; recorded as a bounded heuristic.
- `profile.denied` is always empty because weakening fails `policy_invalid`; cosmetic.

## Limits

- Review is not developer result acceptance or publication authority.
- Linux runtime only; no cross-platform, live-host or model-availability verification.
