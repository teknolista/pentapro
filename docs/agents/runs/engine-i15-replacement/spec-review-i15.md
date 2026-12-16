# I15 specification review — round 1

Invocation `i15-spec-01` (session `ses_d8130de47ffeU7GxYPmMHm10Rw`, `factory-spec`, read-only), run `engine-i15-replacement`.
Reviewed snapshot: change `744389e6a386f84aa200c4df2c6c466e4ee72736d2cf15955eda64f99141f400`, whole `5f1d39afd1007be55ff7a431257890e66f999f08549d12b840c030b6340ed4a9`, HEAD `ea6fdfcf5c6f72410113a064bc4d387e911399de`.

## Verdict: FAIL (3 blocking, 8 non-blocking)

### Blocking findings

- **B1 — `I15-R3`/`I15-D-03` config-save semantics contradicted 2.4.1 and existing Engine guards.** Existing Engine refuses unparseable config/pointer and symlinked/non-regular managed paths before mutation (`store_pointer_invalid`/`unsafe_path` exit 1); oracle does not treat unparseable config as non-fatal; valid-YAML non-map and anchor/alias failures are non-fatal `Could not save the skills location in <config>. <reason>` + manual guidance exit 0; existing `skillsScope: global` is replaced by `project` preserving its inline comment; alias resolving to project is no-op; no persistence when any selected tool setup fails; oracle normalizes existing config via YAML serializer while Engine proposed byte preservation (must be explicit divergence/behavior); config path precedence yaml then yml; atomicity/mode rules missing.
- **B2 — `I15-R8` explicit-null comment claim contradicted 2.4.1 and existing accepted I14 test.** Oracle drops `# tag` comments on `presets: !!null # tag`, `null`, `~`, next-line tag and URI tag, preserving only `presets: [] # keep`; Engine I14 test preserves comments on `!!null # tag`/`Null # note`/`[] # keep`. Contract must either preserve Engine behavior as an explicit divergence (with exact bytes/ledger row and remove "matches 2.4.1 raw comments") or adopt oracle dropping and supersede I14 test. Oracle confirms lowercase `!!null`, next-line `!!null`, lowercase full URI tag accepted; uppercase tag rejected `preset_link_invalid` "must be a list".
- **B3 — `I15-R5`/`D-05` legacy cleanup semantics incomplete/contradictory.** Oracle is all-or-nothing: if any project-local legacy artifact is consent-requiring (`projectFilesUnedited=false`), dry-run and real noninteractive non-force run perform no project-local cleanup at all (including released subset), emit exact warning/note and `asks:true`; interactive prompt cleans all on yes/leaves all on no; `--force` cleans all; purely released set auto-removes. Scope "never delete edited file without consent" to update; init keeps unconditional noninteractive cleanup. Pin exact note/warning/prompt/decline strings and add mixed fixture.

### Non-blocking findings

- **N1 — Literals/doctor semantics:** pin exact `skip_specs` warning constant, skipped dependency description/status, blocked warning; pin doctor status messages/fixes, store drift/behind-only/quiet-ahead, no-upstream omission, nested-repo guard, human literals/indent, sanitization choice, `--store-path`; update `oracle-matrix` and proof.
- **N2 — Router stale/retired references:** oracle refreshes missing/edited references and deletes retired `references/without-skills.md`; router present with any ≥1 workflow, removed only at zero; specify folder pruning/update semantics and tests instead of only missing/refresh claims.
- **N3 — Asks predicate:** define exact project-has-own-skills predicate from configured tools/globalSkillsDir, not skill-file presence; combined formula and truth table for saved/unsaved/force/devin/legacy/marker-only/command-only/configured tools; differential normalization only global residual.
- **N4 — skip dependencies:** skipped dependencies must be `done:true` + `skipped:true`, no blocked warning for dependents; add assertions and apply/status consistency.
- **N5 — Init test churn:** all `init_options` tests with explicit project scope now save `skillsScope: project` and print Saved; enumerate affected tests/assertions and atomic/partial-write/mode/alias rules.
- **N6 — Ledger/parity visibility:** name I15 overlay path, tooling extension (I15 family/matrix/requirements, supersedes, capability matrix, merge), negative controls, exact supersede/retain mapping and divergence rows; all 11 matrix rows/R1-R9 covered.
- **N7 — Legacy details:** define marker-aware directory detection vs file-based patterns, markerless same-name force behavior, symlink/no-follow preservation, empty-dir pruning, init separate mode, exact reporting/note dedupe.
- **N8 — Evidence/platform:** shim failing-exit/stdin/no-files tests; Unix gating for symlink/permission tests; deterministic prompt decision tests (do not rely on silent PTY skip); packaging/CI harness notes; differential executed-or-unavailable recording.

No repository edits or implementation occurred. Correction batch and focused re-review follow; I15-SPEC remains pending.
