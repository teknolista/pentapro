# I6 review 06 and audit pendências — resolutions

- Source: spec review 06 (PASS WITH NON-BLOCKING NOTES) plus the independent audit.
- Developer approval: 2026-12-06, for the specification set and implementation after these fixes.

| Item | Resolution |
| --- | --- |
| D-03 status enum order | Complete enum including `scope_overlap` restated in process D-03. |
| Error catalog label | Renamed “Error and outcome catalog” with a sentence separating stdout data statuses from stderr error codes. |
| Invalid-plan data vs envelope | Added I6-D-21 and a “Plan output channels” section: init/update and status/evidence use error envelopes; validate/show/next use defined data shapes; exit rules explicit. |
| Ordered JSON mechanism | Added I6-D-19: in-tree `strict_json` ordered AST/parser/emitter, duplicate-key rejection, no `serde_json/preserve_order`/`indexmap`. |
| Evidence read integrity | Added I6-D-20 and “Evidence verification depth”: validate/done re-hash receipt evidence; next checks structure; non-receipt evidence has no digest; done does not require current snapshot. |
| Minor exit codes | `task plan show` 0 for readable invalid plan, 1 unreadable; `run status` 0 on report, `run reconcile` 1 on findings. |
| Collection verify split | Proof now states that `scripts/verify.sh` excludes cargo and that Rust gates run separately. |
| Status metadata | Change/proof/run record were updated first; review 07 caught stale `process.md` and `index.md` text and an unrevised roadmap. This pass corrects all four and the approval range to I6-D-01..21. |
| Sources table fix | The local correction remains in `skills/setup-pentapro/references/sources.md`; it is not part of the I6 contract and will be committed separately or with the I6 delivery. |
| `__pycache__` | Removed from installed skills (gitignored). |
| Event metrics | Historical events remain unchanged; future dispatches may record `model_observed`/usage when exposed. Usage was unavailable. |
