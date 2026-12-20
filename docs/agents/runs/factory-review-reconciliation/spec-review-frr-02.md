# Delta specification review — frr-spec-02

- Invocation: `frr-spec-02` (role `factory-spec`, read-only, delta after `frr-spec-01`)
- Reviewed snapshot: `f84dbe5512238a5715bcd12b1a2d59e925b42b12439952e3d879852967d090b8`
- Change-scope hash reviewed: `5dfe2b3a69fa30df631a9fe6561e4c6684bb0cae2b23a38d7269958862d45d06`
- Verdict: **NOT READY** for one remaining blocking finding B-04; B-02, B-03 and N-01–N-07 resolved; N-08–N-10 notes.

## Remaining blocking finding

- **B-04 — expanded leading-option routing infeasible/conflicting.** Blanket rule moving/restoring leading `--json`/`--project` conflicts with pre-Clap `compat`/`archive recover` route detection (which inspects `args.first()`), `compat_cli` positional indices, unchanged OpenSpec facade human output (`pro5 --json compat openspec version`), and families without `--project` (`quiz`, `receipt`, `audit`). Fix: define per-consumer leading-option contract; preserve non-runtime/top-level and facade behavior; normalize leading `--json` for custom runtime families including inserted before `--`; normalize leading `--project` only where accepted and classify unsupported leading `--project` before `quiz`/`receipt`/`audit` as explicit usage error; add regression coverage for compat/archive/unsupported-project/leading-json receipt exec.

## Resolved items

- B-01 original gap (quiz/prototype/audit scope + main.rs scope) fixed; B-02 receipt exec `--` delimiter resolved; B-03 usage-vs-validation classification table resolved.
- N-01–N-07 resolved in revised contract/evaluation/parity plan/proof/scope.

## Non-blocking notes

- **N-08:** PROOF FRR-R4 row should enumerate features.md:126,140 / architecture.md:108,112 / README.md:100 (addressed after review).
- **N-09:** PRODUCTION compatibility summary should mention `events summary --input` and audit usage exit-2 reclassifications and quiz/prototype publication/build invalid_content (addressed after review).
- **N-10:** Run record snapshot still stored pre-revision `084d7891…`; reconcile with current `f84dbe55…` before stamping gates/implementation (addressed after review; no source change).

## Checks and limits

Read-only source/contract inspection and targeted baseline probes (`pro5 --json compat openspec version` human success, archive recover help, rule families without `--project`). Full Cargo/collection gates not rerun. No files modified; run/events shared files remain orchestrator-owned.
