# Lessons triage — evidence

Maintenance run after the I12 follow-ups. Scope: classify all 33 lessons for validity and implementability, implement the actionable subset, and record the result without rewriting history.

## Output

- New review: `docs/agents/lessons-triage-2026-12-11.md` — one row per lesson with validity, artifact type, current control and disposition.
- Summary: 4 implemented now, 22 covered by an existing control, 6 process guidance, 1 retired; 29 hold, 3 hold with a narrowed scope, 1 superseded. No entry was found demonstrably wrong.

## Implemented

- **LL-018** — `docs/agents/continuous-improvement.md` now requires deriving counts, versions and hashes from the final command output and re-reading evidence before delivery; `scripts/tests/test_lessons_triage.py` reconciles the triage summary with its matrix dispositions and the lesson-ID inventory.
- **LL-026** — new `scripts/tests/test_capture_integrations_assets.py` covers the capture helper's `--help` contract and its fail-closed missing-oracle refusal before any output write; script inventory updated.
- **LL-030** — `skills/software-factory/references/roles.md` requires the shipper packet to name the run's `run.json` and `events.jsonl`, including this invocation's dispatch events.
- **LL-033** — `skills/software-factory/SKILL.md` step 6 now persists reviewed lessons before presenting acceptance; the lesson stays `in test` until a following increment confirms it.

## Retired

- **LL-012** — its premise was unavailable host/model metadata; `host inventory|diagnose` and the event model fields now expose it, so the dispatch gate no longer depends on that gap. The historical entry is preserved; the triage records the retirement.

## Version and collection

- `software-factory` 1.4.1 (instruction change); plugin 3.6.6; generated metadata synchronized.
- Installed `.agents/skills`/`.agents/plugin` refreshed from source; profiles unchanged and current.

## Commands actually executed

| Command | Result |
| --- | --- |
| `bash scripts/verify.sh` | exit 0 — 781 Markdown, 2542 local links/anchors, 27 version checks, 0 issues; Python 227 OK (1 skip, including the new CLI and triage reconciliation controls); Node 27 + 4 |
| `python3 -m unittest scripts.tests.test_capture_integrations_assets scripts.tests.test_lessons_triage` | 4 passed |
| `python3 scripts/package_plugin.py --check` | exit 0 |
| `python3 scripts/validate_collection.py` | exit 0 |
| `python3 scripts/check_script_inventory.py` | exit 0, 63 files |
| `cargo fmt --all --check` | exit 0 |
| `cargo test --locked` | 678 passed, 0 failed |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0 |

## Limits

"Covered" is an artifact-level judgment that a control targets the prevention, not mutation testing. The eight process-guidance entries stay unautomated by choice. `LL-033` remains `in test` until a later increment verifies it. The triage is a dated review, not a rewrite of legacy entries.
