# Delta specification review `fsr-spec-02`

- **Task:** `FSR-T1`; **Run:** `factory-sync-release` (run record v3, `CONTRACT`); **Invocation:** `fsr-spec-02`, attempt 2
- **Reviewed snapshot:** `2d174d614788152216170c09e36b0ee4c98b226fe5e96afe3a2f1fd181201d40` at HEAD `34b223099bc63e6e439475728634553386d6926a`; `change` hash `d917c37db42aa9246c48978aee33383e0bfe2004331123c4eacbf3f36f97861f`
- **Verdict:** **NOT READY** — 1 blocking finding (`DB-01`), 6 non-blocking findings (`DN-01`–`DN-06`). Prior `fsr-spec-01` blocking findings B-01–B-04 and B-05 are resolved or covered except the mixed-reference contradiction and listed precision issues.
- **Scope:** Read-only; no files modified by the reviewer.

## Blocking finding

- **DB-01 — Mixed active/archived/missing reference precedence contradicts archived findings/exit rules.** `product.md:19`/`project.md:7` return `findings: []` for archived scope while `product.md:20` says missing references in the archived branch still yield findings; `product.md:26` orders `change_missing`; no matrix for `active+missing`, `archived+missing`, `active+archived+missing`, or `active+archived`. Correction: publish exact resolution matrix for every combination (`scope`, `applicable`, `change`, `tasks_checked`, `findings`, exit code) and align text/tests.

## Non-blocking findings

- **DN-01:** `proof.md` groups invalid change references under `scope: none` though malformed change references are `invalid_content`; split ignored non-change strings from malformed references in tests.
- **DN-02:** Correct proof path `scripts/setup-pentapro/...` to `skills/setup-pentapro/assets/runs-readme.md` and check both packaged and tracked project guide.
- **DN-03:** Pin one exact error code per symlink/non-regular case (record, directory, active `change.md`/`process.md`, archived reference file) and state whether archived mode inspects the referenced file or only the archive directory.
- **DN-04:** Clarify the fenced-code line-parser rule, remove the impossible "ignored unless it otherwise begins with the exact prefix" phrasing, and require `change_missing.message` to identify the unresolved reference with deterministic order after deduplication.
- **DN-05:** Specify rejection of other run options (`--objective`, `--contract`, `--input`, `--expect-version`, `--orchestrator`) and the error-envelope `command` field for parse-level usage errors; add tests.
- **DN-06:** Reconcile `scripts/install/install.sh:11` "Test-only release channel" and stale `test_release_distribution.py` tokens with the new `v1.1.0` heading/warning while retaining historical `v1.0.0-test.1` and limits.

## Checks performed (read-only)

- `pro5 run scope` matched the supplied snapshot; `git status --short` showed only untracked change/run directories; re-read six contract files, README/test assertion locations, `test_release_distribution.py`, `install.sh`, Setup PentaPRO guide, `docs/agents/runs/README.md`, and existing `src/run_state.rs` parser/error behavior.
- Did not run full `verify.sh`, Cargo/parity, hosted release/CI or model trials (spec-review scope).

## PDSA summary

- **Plan:** Verify prior corrections and check for new contradictions.
- **Do/Study:** Prior corrections substantively addressed; found DB-01 and six precision/alignment notes; snapshot unchanged.
- **Act:** Read-only return; correct in one batch and rerun focused delta review.
