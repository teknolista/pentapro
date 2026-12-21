# PRODUCT · Change: factory-determinism-followup

## Intent

Close the confirmed reliability, guardrail and policy-ambiguity gaps identified by independent read-only reviews of the deterministic Pro5 factory runtime while preserving all accepted prior behavior and the native six-file SDD contract.

## Requirements and scenarios

| ID | Change intent | Observable acceptance |
| --- | --- | --- |
| FDF-R1 / FDF-S1 | Modify | Given `pro5 audit report --run` with an invalid ID, traversal, symlinked/non-directory run directory or runs root, symlinked/non-regular record/events/metrics file, or a `run.json` whose `run_id` differs from the request, the command fails without reading or exposing external content; a valid run under `docs/agents/runs/<id>` still produces the existing read-only report and JSON/human shape. |
| FDF-R2 / FDF-S2 | Modify | Given the i15 shim integration test running alongside other multithreaded tests on Linux, creating and spawning the isolated shim and fake sibling does not produce `ETXTBSY`; all original assertions (forwarding args/stdin/stdout/stderr/exit, missing sibling, no side effects) remain. Repeated concurrent executions pass; Windows behavior remains supported. |
| FDF-R3 / FDF-S3 | Add | Given `pro5 --help`, the five native specification commands (`init`, `new`, `list`, `show`, `validate`) and all 17 runtime families are listed. README distinguishes local/noninteractive native specification and local deterministic automation commands from the named native exceptions (`receipt exec` trusted caller argv effects; `quiz publish` non-dry-run `gh`/GitHub) and from compatibility interactive/network/editor surfaces, includes `cargo fetch --locked` preparation for offline troubleshooting, and states audit containment and tracked/staged-index plugin export requirements. |
| FDF-R4 / FDF-S4 | Add | Given a new `.tsx` or `.bash` file outside the manifest, `check_script_inventory.py` fails. Installer functional tests pass with deterministic Linux x86_64/glibc stubs independent of the host architecture/libc, while unsupported-host tests still refuse. `package_plugin.py --output` refuses untracked non-ignored files under packaged skill directories, packages tracked/staged index membership while keeping working-tree bytes, ignores gitignored files, preserves existing export/containment guarantees and documents the tracked-content requirement. |
| FDF-R5 / FDF-S5 | Modify | Given an installed Pro5 binary providing the relevant family, factory/penta-pro instructions direct use of the standard Pro5 deterministic command for run, events, receipts, validation, setup and applicable closeout; fallback is permitted only when Pro5 or that family is unavailable/incompatible, preserves inputs/evidence, reports missing automatic checks and never waives gates. The optional Engine approval ledger is not imposed on projects using only the native six-file contract; semantic/human decisions remain outside. Updated skill versions, plugin metadata, catalog and history are synchronized. |
| FDF-R6 / FDF-S6 | Add | This change records dispositions, current-schema English lessons, independent verification/review, baseline consolidation, archive, shipper publication and bounded receipt closeout; ignored project mirrors and local `$HOME/.local` Pro5 install match the accepted source while preserving local OpenCode model metadata. Existing frozen records remain unchanged. |

## Preserved behavior

- Existing v1 `run.json`/`events.jsonl`/receipt format and existing successful audit report fields remain unchanged.
- Existing host/setup/quiz/prototype/closeout/delivery/OpenSpec facade behavior and tests remain unchanged.
- The six-file change contract remains usable with ordinary file tools and no mandatory SDD CLI when Pro5 is unavailable.
- No claims of measured token/request savings, cross-model behavioral improvement, Windows/macOS native runtime evidence or release authorization are introduced.
