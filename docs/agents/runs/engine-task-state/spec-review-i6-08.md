# I6 spec review 08

- Invocation: `spec-i6-08`
- Role: `factory_spec` (final narrow review)
- Run: `engine-task-state`
- Input snapshot: `f8040f64a7cac470c24603c7db228121ab44e70e381499282e59524283241672`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL** — dependency authority text, scenario range/link metadata.
- File changes: none.

## Blocking

| ID | Summary |
| --- | --- |
| B3 | `project.md` dependency section still said “Proposed, requires approval”; `process.md` authority section still denied implementation/dependency authority without recording the 2026-12-06 approval. |

## Non-blocking

N8 SC range still `SC01–SC07` while SC08 exists; N9 change timing said “after these fixes” instead of “after review 08/09”; N10 review links omitted 06–08.

## Verified

- Contract set, run record v13, reviews 01–07, maps 01–07, links/anchors, git status.
- No commit/publication authority.

## Not verified

- No Rust implementation, cargo checks, differential harness, `bash scripts/verify.sh` or cross-platform run.
