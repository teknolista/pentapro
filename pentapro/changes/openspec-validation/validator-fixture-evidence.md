# I3 validator differential fixtures — source observations

## Scope and identity

[captured fixtures](validator-fixtures-results.json) contains 45 synthetic UTF-8 spec fixtures, each with the complete parsed JSON from both regular and strict mode (90 actual CLI invocations). The oracle was OpenSpec 2.2.0 commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`, Linux x86_64, Node v26.10.0. The capture checks exact Git HEAD and tracked-source cleanliness; Node, CLI entry and dist entry hashes are recorded in JSON. These hashes identify observed files, not that build output was derived from the stated source. The referenced checkout's ignored dependencies/dist remain unauthenticated. No inference about version 24, Windows/macOS, or other releases is made.

Each subprocess used a synthetic temporary project and isolated HOME/XDG, `DO_NOT_TRACK=1`, `OPENSPEC_TELEMETRY=0`, `OPENSPEC_NO_UPDATE_CHECK=1`, `NO_COLOR=1`, `CI=1`, `TERM=dumb`, and closed stdin, in the restricted network sandbox. Before and after each pair of calls, file bytes and symlink targets under temporary project/HOME were snapshotted and matched; this does not establish absence of transient writes, other paths or concurrent replacement. Absolute synthetic paths are normalized to `<PROJECT>`/`<HOME>`. The `durationMs` field was removed only after checking nonnegative numeric type; arrays, messages, line numbers, key presence, valid flag and exit status remain captured. Cases use only synthetic prose.

Reproduce after supplying an already built checkout and Node binary:

```sh
python3 /tmp/i3-fixtures-probe.py --upstream /path/to/OpenSpec --node /path/to/node --output /tmp/i3-validator-fixtures-replay.json
```

The script does not install or download anything. It executes the supplied Node binary and reference package code, so only use trusted, verified input. It checks tracked cleanliness, not untracked/ignored build components; later product acceptance should use the stronger I2 identity harness and distinct Engine/oracle projects.

## Matrix and source mapping

- `valid`, `purpose_missing`, `purpose_empty`, `requirements_missing`, `requirements_empty`, `requirement_no_body`, `requirement_no_scenario` and `scenario_empty` exercise parser/schema checks and paths from `src/core/schemas/{base,spec}.schema.ts` and `src/core/validation/validator.ts` (compare `test/core/validation.test.ts`). Missing/empty scenarios produce both `ERROR requirements.0.scenarios` and `WARNING requirements[0].scenarios` in that order.
- `purpose_terse`, `_tbd`, `_todo`, `_archive`, `_fenced_quote`, `_real_todo_prose` and UTF-16 49/50/51 exercise `src/core/validation/purpose-placeholder.ts`, `constants.ts` and `test/core/validation.purpose-placeholder.test.ts`. Bare TBD/TODO and archive placeholders have warning line 4; fenced quotations and real TODO prose are not placeholders in these cases. The 49-unit purpose warns, 50 and 51 do not.
- `requirement_header_shall`, `_lowercase`, `_must`, `_fenced_keyword`, `_only_metadata`, `_body_500_utf16`, `_body_501_utf16` and `multilingual_no_english` exercise body extraction, normative keywords and JS UTF-16 lengths. Metadata-only content produced a warning, not a schema error, on this fixture. The 500-unit body produced no length warning and 501 did.
- `scenario_and_only`, `_trigger_only`, `_outcome_only`, `_given_then`, `_underscore_bold`, `_lowercase_plain`, `_fenced_steps`, `_plain_notes`, `_name_keyword_only` exercise `src/core/parsers/requirement-text.ts` and `test/core/validation.scenario-steps.test.ts`. A nonlabeled `#### Notes` child generated no warning on the synthetic main-spec path; AND-only and fenced steps warned. Default accepts warnings; strict rejects them.
- `fake_scenario_fenced`, `fake_requirement_fenced`, `duplicate_requirements_sections`, `delta_header_in_main`, `out_of_section_req`, `crlf`, `bom`, `unicode_separator_heading` exercise heading/fence and structural checks in `src/core/parsers/{markdown-parser,spec-structure,code-fence}.ts`, `validator.ts` and related upstream tests. Duplicate section, delta header and out-of-section heading emitted file errors; ordinary fenced fake requirement did not.
- `bom_first_requirements_with_body` and `bom_first_requirements_no_body` put a literal U+FEFF immediately before the first `## Requirements` and exercise the corrected single-leading-BOM canonical recovery: the structural outside-Requirements error remains while the body finding is recovered. The no-BOM controls and the ordinary `bom` fixture stay separate.
- `combined_issues` produced `ERROR requirements.0.scenarios`, `WARNING overview`, `WARNING requirements[0].scenarios`, `WARNING requirements[0]`, in that exact order. All 45 default/strict pairs retained identical issue arrays; verdict/exit changes with strict warnings.

## Limits and handoff

This matrix supplies observed expected values and inputs; it is not an implementation, acceptance report or proof of full validator equivalence. It does not exercise human output, invalid UTF-8 (fixtures are UTF-8 strings), all Unicode regular-expression cases, adversarially long input, concurrent races, permission errors, multi-root/store configuration, symlink combinations, output locale differences, every structural helper branch or external platform behavior. Existing I3 oracle reports cover some other areas separately. The final differential suite must compare actual Rust and pinned Node on independent equivalent fixture trees, preserve the upstream license when adopting copyrighted material, and test negative oracle identity/dirty checkout controls. Copying this output into project evidence or tests is an orchestrator/implementer decision under their scope; no project source, index, run or lessons were edited in this assignment.
