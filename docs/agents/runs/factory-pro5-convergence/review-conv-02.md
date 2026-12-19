# Review conv-review-02

Read-only `factory-reviewer` re-review of run `factory-pro5-convergence` on snapshot source `b23a03dbf56454ca902d175509ce35ec214acfd21d0c5a631de65f8e595c290a`, change `e61b5aedae32653e4d9d73ea7e55c0ac215392067f2fa627a6465b97de809252`, all `ab869151c004b627e5e229e374262601046be8172ef99699ee734e479754ddbc`, head `1ee029be2fe28ce3d16d85da4524797a93766851`; run record v6, state `VERIFY`, 2026-12-19.

Verdict: **NOT READY** — two blocking findings after confirming prior R-01/R-02 and main R-03/R-04 fixes, plus three non-blocking findings.

Blocking:
- B-R-04: HTML scanner still accepted slash-separated active/style/href attributes (`x/onclick`, `x/style`, `x/href`), an unquoted-quote tag desynchronization hiding `<script>`, and named-entity CSS (`url&lpar;...&rpar;`); it also rejected literal `--!>` in ordinary text/attributes due to a global substring precheck.
- B-TOML-01: deep nested arrays/inline tables and long dotted paths could overflow the stack or hang instead of returning `invalid`; dotted table bookkeeping had unbounded/quadratic joins.

Non-blocking: N-TOML-02 residual TOML conformance/normalization edges (quoted dotted keys colliding in string-key bookkeeping, whitespace after multiline continuation backslash, non-ASCII bare keys, control characters in comments, local time with offset, equivalent datetime/nan comparison); N-PROTO-02 output symlink follows/replaces its external target like the baseline `Path.resolve()`; N-N04-02 tests did not cover all tokenizer/parser edges or staging permissions.

Corrections recorded in this revision: stateful start-tag/attribute parser with slash-separated attribute names, unquoted quotes kept inside unquoted values, HTML5 ASCII/whitespace named character reference decoding plus numeric references, comment checks scoped to comments so literal `--!>` text/attributes are accepted; TOML parser nesting limit 128 and key-segment limit 64, segment-vector table bookkeeping, comment control validation, ASCII bare keys, whitespace-tolerant multiline continuation, local-time offset refusal and canonical datetime instant/microsecond normalization; expanded regression and unit tests for blockers and edge cases. Output symlink resolution is retained as baseline-compatible behavior. Re-review required on the corrected snapshot. See run record and `events.jsonl`.
