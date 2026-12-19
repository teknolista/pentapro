# PRODUCT — Pro5 runtime convergence

## Baseline and users

The maintained baseline provides native PentaPRO specifications and factory automation through Pro5, plus skills that previously carried Python runtime helpers. Users are project developers and factory agents running in any supported host; they need deterministic local operations without Python runtime dependencies, stable JSON/human output and honest fallbacks when Pro5 is absent.

## Requirements and observable scenarios

| ID | Change intent | Observable contract / acceptance scenario |
| --- | --- | --- |
| CONV-R1 / CONV-S1 | Add | Given an initialized Git project with active change records, `pro5 run scope --json` reports `all`, `source`, `change`, `head` and active contract hashes; only active `pentapro/changes/` files populate `contracts`; `pro5 delivery receipt` classifies/validates receipt-only staged/committed diffs and rejects source/mixed/corrupt/unconfirmed cases; `pro5 host check` compares templates and reports `metadata_customized` separately; `pro5 setup git-templates` preserves existing bytes/order and is idempotent; `pro5 host check`/diagnostics remain read-only. |
| CONV-R2 / CONV-S2 | Modify | Given empty, missing-value, unknown-flag, malformed-input or help invocations of `task` and the other runtime families, Pro5 exits without panic, returns documented usage/config (2) or operational (1) codes, and emits stable `stderr`/JSON errors when `--json` applies; OpenSpec 2.4.1 facade behavior and pinned version output are unchanged except the documented Pro5 version identity in the manual feedback environment string (`Pro5 1.0.0` → `Pro5 1.1.0`). |
| CONV-R3 / CONV-S3 | Add | Given equivalent disposable fixtures, Pro5 native `init`, `run`, `events`, `receipt exec`, `delivery receipt`, `host check`, `setup git-templates`, `quiz publish` and `prototype check/build` preserve the v1 on-disk formats and documented helper behavior, including duplicate/hash/identity/append-only/safety refusals; native JSON envelopes and human messages are documented explicitly. |
| CONV-R4 / CONV-S4 | Modify | Given the installed skills, active runtime references (including the project `docs/agents/runs/README.md` guide) use Pro5 commands with the installed skill path for bundled assets; when `pro5` is absent they preserve inputs, report the missing automatic check and avoid unvalidated fallback claims. Authored evaluation cases cover normal, missing-binary and operation-failure behavior; local `.agents/skills` mirrors stay byte-identical to source while customized host profile metadata is preserved. |
| CONV-R5 / CONV-S5 | Modify | Given the collection checkout, README/guides/inventory/version metadata reflect Pro5 1.1.0 and bundle 3.8.0 in all manifests; `scripts/package_plugin.py --check`, `scripts/validate_collection.py`, `scripts/check_script_inventory.py`, `scripts/run_skill_evals.py --check-cases`, capability-matrix checks and `scripts/verify.sh` pass; generated plugin metadata and capability artifacts are current. Historical records retain their claims; only the three disclosed dead link locations across two historical files referencing removed helpers were retargeted for link integrity. |
| CONV-R6 / CONV-S6 | Remove | Given the finalized cutover, the nine substituted runtime Python helpers and their dedicated Python tests are absent; repository search finds no active runtime invocation of them; justified exceptions remain documented with owner and reason in `change.md`/`project.md`; native Rust/Python/Node suites, `cargo test --locked`, strict parity, fmt/clippy and Windows-target checks pass; the cutover measurement records observed counts/failures/timing and explicit limits. No new GitHub tag/release is created or claimed. |

## Preserved behavior and exclusions

- Existing `run.json` schema 1, `events.jsonl` schema 1, receipts v1, change-record contract, lesson schema and OpenSpec facade surfaces remain unchanged.
- No network behavior, daemon, global config, model selection change, new dependency or packaged Python runtime helper is introduced.
- Historical lessons, archived changes, run records and prior proof keep their original scope; later documentation changes do not rewrite past evidence except the disclosed link-only retargets.
- Publishing a new GitHub tag/release, stable GA release, merge, deployment, force-push and history rewrite are outside this change's authority; local source build/install is included in the recorded request for local reflection.
