# Independent review hrf-review-01 — harness-review-followup

- Run: `harness-review-followup`, record `docs/agents/runs/harness-review-followup/run.json` v4 (state VERIFY).
- Invocation: `hrf-review-01`, task `hrf-t5-review`, attempt 1; source input fingerprint `0737298f5df94b4ef7176229744f2376ee30507b6239e72555eb92013bf592ae`.
- Role: factory-reviewer (read-only; this report is the only artifact written).

## Assessment

- **Verdict:** No blocking findings.
- **Coverage:** Complete for the agreed scope (the five corrected files, the new lessons, the change records and the run record). Cargo clippy/test/strict-parity were not re-run; the recorded baseline evidence was not independently reproduced (see gaps).
- **Target:** `/home/dever/workspace/teknolista/pentapro`, branch `main` at `ebd1685ef3b4a9aee206d8b0821a6a5365164c5b` plus the working-tree corrections. Current scope hashes reproduced with `run_state.py scope`: source `0737298f…`, change `110e793c…`, all `5d4ab601…`; `run_state.py check` exits 0 and every hash matches run.json.
- **Scope and exclusions:** `.github/workflows/engine.yml` comments, `docs/agents/lessons-learned.md`, `docs/reference/factory-script-inventory.md`, `docs/script-inventory-manifest.json`, `docs/reviews.md`, `pentapro/changes/harness-review-followup/*`, `docs/agents/runs/harness-review-followup/*`. Rust source, Cargo, parity ledger content, dependencies and workflow jobs are unchanged and outside this correction.
- **Independence:** Fresh factory-reviewer session spawned for this review; the change was not implemented by this session.
- **Intent and contracts:** `pentapro/changes/harness-review-followup/change.md` and `product.md` (HRF-R1–R5); `skills/software-factory/references/run-records.md` and `invocation-events.md`; repository `AGENTS.md`.
- **Review policy and depth:** peer-review method, standard-to-deep on the corrected documents and records; every proof claim checked with the cheapest discriminating command available.

## Findings

### RV-01 — [P2] `hrf-spec-03` has no terminal event although the spec gate is passed citing it

- **Disposition:** Non-blocking (record integrity; product corrections unaffected). Reconcile before the run is marked DONE or archived.
- **Location:** `docs/agents/runs/harness-review-followup/events.jsonl` lines 7–8 (`hrf-spec-03-request`, `hrf-spec-03-dispatched`, no `completed`); `docs/agents/runs/harness-review-followup/run.json` gate `hrf-spec` evidence/reason and task HRF-T1 evidence.
- **Origin:** Introduced by this run's recording.
- **Trigger:** Any audit or resume that reads the invocation ledger, e.g. `run_events.py summary --project . --run-id harness-review-followup`.
- **Expected / actual:** Per the invocation-events lifecycle, a dispatched invocation ends in `completed`, `failed`, `cancelled` or `interrupted`, and "an invocation with no observed terminal event remains open". The summary reports `hrf-spec-03` as `dispatched`, `open: true`, while run.json marks the `hrf-spec` gate `passed` with reason "hrf-spec-03 confirmed no further round required", and change/process records cite `hrf-spec-03` PASS WITH NOTES.
- **Impact:** The gate outcome cannot be reconstructed from durable events; the ledger contradicts the gate state. The gate evidence also points to run.json itself plus conversation-only reports, so no durable artifact records the spec-03 outcome.
- **Evidence:** `run_events.py summary` output: 5 invocations, 3 open (`hrf-spec-03`, `hrf-verify-01`, `hrf-review-01`); the latter two are genuinely in progress, `hrf-spec-03` is not. `run_state.py check` passes because it does not validate events.
- **Confidence:** Confirmed for the record; whether the missing event was observed but not recorded, or never appended, is unknown.
- **Correction:** Append the observed `hrf-spec-03` terminal event with its actual outcome (or explicitly mark capture pending in the gate evidence and task record). Do not fabricate the outcome; use the conversation report if it is the only observation, and add the outcome to HRF-T1 evidence.
- **Verification:** `run_events.py summary` shows only the in-flight verify/review invocations open, and `run_state.py check` still exits 0.

### RV-02 — [P3] Run-record task metadata disagrees with the dispatched roles

- **Disposition:** Non-blocking (metadata accuracy).
- **Location:** `docs/agents/runs/harness-review-followup/run.json` tasks: `HRF-T5` has `"owner": "implementer"`; `HRF-T1` evidence names only `hrf-spec-01 + hrf-spec-02`.
- **Origin:** Introduced by this run's record.
- **Trigger:** Reading the run record to resume or audit the verification/review phase.
- **Expected / actual:** `process.md` defines HRF-T5 as independent verification and review; the ledger dispatches `factory-verifier` `hrf-verify-01` and `factory-reviewer` `hrf-review-01`. The record names an `implementer` owner, and HRF-T1's evidence omits `hrf-spec-03`, which the gate reason relies on.
- **Impact:** A resumer could route the task to the wrong role or miss the third spec round.
- **Evidence:** run.json lines for HRF-T5/HRF-T1 versus events.jsonl lines 7–12 and process.md HRF-T5.
- **Confidence:** Confirmed.
- **Correction:** Set the owner to the actual executing roles/orchestrator and complete the HRF-T1 evidence reference.
- **Verification:** Record fields agree with process.md and events.jsonl.

### RV-03 — [P3] Change status line is stale relative to the run state

- **Disposition:** Non-blocking (documentation consistency).
- **Location:** `pentapro/changes/harness-review-followup/change.md` line 3 (Status: "Implementing corrections … independent verification/review pending").
- **Origin:** Introduced by this change.
- **Trigger:** A reader using change.md to decide the change's lifecycle state.
- **Expected / actual:** The run record is in `VERIFY`, the proof contains final verification, and verification/review are dispatched (in progress). change.md still says "Implementing corrections" and describes verification as pending; the lifecycle line in the same file includes a distinct Verifying state.
- **Impact:** Minor state drift between the contract and the run record; no effect on the corrections themselves.
- **Evidence:** change.md lines 3, 17–18 versus run.json `"state": "VERIFY"` and events.jsonl lines 9–12.
- **Confidence:** Confirmed.
- **Correction:** Update the status wording at the next checkpoint (e.g. Verifying, independent verification/review in progress).
- **Verification:** change.md status matches the run state.

## Verification evidence

| Check / command | Revision and environment | Result | What it establishes / limitation |
| --- | --- | --- | --- |
| `git status` / `git diff` / `git diff --check` | `main` `ebd1685` + working tree | Passed | Exactly the five declared files modified plus the two record directories; lessons diff is 32 insertions, 0 deletions; no whitespace errors; no historical file rewritten. |
| `bash scripts/verify.sh` | Same snapshot, Linux, Python 3.12, Node 26.15.1 | Passed (exit 0) | 1014 Markdown files, 2785 links/anchors, 27 version checks, 0 issues; 67 in-scope files; 20 evaluation cases; 277 root tests (14 skipped) + 14 + 26 + 15 = 332; quiz 27 pass; plugin 4 pass. Matches proof.md. |
| `cargo run --locked -- lessons check … --json` (current) | Same snapshot | Passed | 52 entries, 99 findings, all joined to `LL-001`–`LL-027`; zero findings after `LL-030`; checker exit 0 with findings, as LL-051 states. |
| Same check on `git show ebd1685:docs/agents/lessons-learned.md` | Baseline `ebd1685` | Baseline reproduced | 50 entries, 105 findings; `LL-036`–`LL-038` had exactly 2 each with `missing: ["status","next"]`; supports LL-051 and the "six findings" claim. |
| GitHub refs API for pinned actions | Network via host fetch | Passed | `actions/checkout` `v7.0.1` → `3d3c42e5…`, `v7.1.0` absent; `actions/setup-python` `v7.1.0` → `6d4fd22b…`; `actions/setup-node` `v7.1.0` → `949feb24…`. All four workflow labels are correct, and no `v7.1.0` checkout label remains. |
| `diff -rq -x __pycache__ skills .agents/skills`; same for `plugin`/`.agents/plugin` | Same snapshot | Passed | Empty output; installed collection is synchronized. Without the exclusion, differences are only `__pycache__`, matching LL-052. |
| `check_agent_profiles.py --project .` | Same snapshot | Passed | 18 profiles, all current: 6 github-copilot, 6 opencode, 6 antigravity. |
| `run_state.py check`; `run_state.py scope` | Same snapshot | Passed | Record v4 valid; all/source/change hashes match run.json, including gate `hrf-spec` on the current change hash. |
| `run_events.py summary` | Same snapshot | Finding RV-01 | 5 invocations; `hrf-spec-03`, `hrf-verify-01`, `hrf-review-01` open. |
| `run_events.py summary --run-id engine-i18-network-telemetry` | Historical run | Expected failure reproduced | "Task attempts must increment from one for each new invocation"; the documented I18 gap is real and the record is untouched. |
| `python3 scripts/check_script_inventory.py` | Same snapshot | Passed | 67 in-scope files classified; both manifest `test_status` strings present; no "Indirectly covered" left. |
| Read `scripts/tests/test_receipt_oracle.py`, `test_eval_isolation.py` | Same snapshot | Passed | The oracle test imports `evals/check_receipts.py` and checks replay/conflict, tenant separation, forged shapes and rejected inputs; the isolation suite is dedicated and host-safe (workspace/limits, argv, bootstrap constants). Inventory wording is supported. |
| `docs/reviews.md` link resolution; `validate_collection.py` (via verify.sh) | Same snapshot | Passed | All new links resolve; collection validation reports 0 issues. |
| Parity ledger counts | `pentapro/proof/parity-ledger.json` | Passed | 489 rows, 395 distinct matrix rows, 0 open/unresolved dispositions; matches change.md. |
| Review of recorded logs/artifacts | `/tmp/opencode/*` | Passed for counts | Differential log: 322 PASS / 25 NORMALIZE / 0 FAIL; captured integration assets identical (30 manifest entries + manifest.json); fuzz replay byte-identical (`7d6aa9ac…`). These logs are not bound to the exact producing command. |
| `gh run list` | Hosted CI | Passed | Validate skill collection and Validate Pro5 succeeded on `c1fcb49` and `ebd1685`. |
| `cargo fmt --all --check` | Same snapshot | Passed | Formatting spot check only. |
| `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, strict parity | Same snapshot | Not run | No Rust source changed in this correction; the proof's baseline claims were not independently reproduced. |

## Material questions and gaps

- The `hrf-spec-01/02/03` reports exist only in the factory conversation; I could read their recorded summaries but not the reports themselves.
- Cargo clippy/test/strict parity were not re-run (no Rust change); only `cargo fmt --check` was re-executed.
- The full differential was not re-run (cost); only the recorded log's counts and artifacts were inspected, with no cryptographic binding to the command.
- HRF-R5's delivery half (archive, shipper commit/push, post-push CI) is not yet executed; T6 is pending by design, so it cannot be verified now.
- Native Windows/macOS runtime and host/model trials are not claimed.

## Follow-up

- Reconcile RV-01 (append the observed spec-03 terminal event or mark capture pending), then RV-02/RV-03 metadata at the next checkpoint.
- No source correction is required for HRF-R1–R4: the corrections are correct, complete for their stated scope, and independently reproduced where the environment allowed.
- This report is not a remote approval or release authorization; delivery remains under the recorded developer authority and the factory-shipper gate.
