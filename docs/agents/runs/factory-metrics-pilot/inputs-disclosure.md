# Inputs hash disclosure — factory-metrics-pilot

- **Date:** 2026-12-24
- **Scope:** provenance disclosure for the inputs committed under `pentapro/changes/archive/2026-12-23_factory-metrics-pilot/inputs/`; no frozen `run.json`, `events.jsonl`, `change.md`, `metrics.jsonl` or existing report was edited.
- **Original preservation hashes recorded before commit (prefixes only):** `4d12eb61…` (proposal) and `968c0b72…` (third-party post), recorded in `docs/agents/runs/factory-metrics-pilot/run.json`, `events.jsonl`, `verify-fmp-01.md` and `verify-fmp-02.md`. Full original digests are not present in the repository and cannot be independently recovered locally; the files were preserved as untracked developer inputs and normalized (trailing hard-break spaces stripped) when moved into the archive in commit `9c5af73`.
- **Previously committed hashes (2026-12-23, before this disclosure):**
  - `pentapro-agent-scale-engineering-proposal.md`: `f1e0e154ebac3e82c7b88796381952ee8d254d3e35c17cec602ffb6c6b49ceec`
  - `tvykruta-i-spent-years-writing-c-and-c-at-microsoft-and-google-the-so.md`: `bff4f6b3d400a012099a8416d65dcc27e690dbafe35605cea4287e5a8f4368d6`
- **Current hashes after this disclosure:**
  - `pentapro-agent-scale-engineering-proposal.md`: `f1e0e154ebac3e82c7b88796381952ee8d254d3e35c17cec602ffb6c6b49ceec` (bytes unchanged)
  - `tvykruta-i-spent-years-writing-c-and-c-at-microsoft-and-google-the-so.md`: `a330f8d3750cf54304b98693c9e5f883b769347c3f208a01b9bc0166c3075c81` (replaced with an attributed summary and source link to avoid redistributing the full third-party text)
- **Cause and confidence:** confirmed; the untracked source files observed at an earlier snapshot were moved/committed after whitespace normalization, so the recorded preservation prefixes no longer match the committed bytes. The substantive proposal text remains intact (607 lines, 15 sections); the replacement summary preserves the source attribution and claims without the full external text.
- **Disposition:** retain the frozen change/run records and proposal bytes unchanged; disclose the normalization and third-party replacement here; verify all other files in `docs/agents/runs/factory-metrics-pilot/` and all other archived inputs/contracts remain byte-unchanged.
