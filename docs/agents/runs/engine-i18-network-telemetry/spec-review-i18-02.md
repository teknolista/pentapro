# I18 specification review i18-spec-02

- Invocation: `i18-spec-02`, run `engine-i18-network-telemetry`, record_version 3, input snapshot `ec927f291e2b90ae0cfcb16ac9cc70a0f0eba11067b2b324be5acf1730dc0cc5`, baseline `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Verdict: **FAIL** — 2 remaining blocking findings (B-1, B-2) and 6 non-blocking findings (N-1..N-6). Round-1 B1-B7 substantively resolved except regressions noted; overlay counts/mapping/supersedes, links, tables and acceptance-only discipline check out.
- Blocking:
  - B-1 Opt-out value sets were omitted and `DO_NOT_TRACK` wording inverted/ambiguous in product R1. Pinned sets: ON `{1,true,yes,on}`, OFF `{"",0,false,no,off}`, trim/lowercase; `OPENSPEC_TELEMETRY` disables when defined and value not ON; `DO_NOT_TRACK` opts out (disables telemetry) when defined and value not OFF; `CI` is true/risky when defined and value not OFF; unset leaves each off. Tests `test/telemetry/index.test.ts:72-139` and `test/utils/ci.test.ts` cover tolerant values.
  - B-2 Exact pinned literals dropped: `POSIX_RUNNER` exact string (`src/commands/install-standalone.ts:103-105`), PostHog API key `phc_Hthu8YvaIJ9QaFKyTG4TbVwkbd5ktcAFzVTKeMmoW2g`, and event timestamp ISO-8601 UTC milliseconds were absent after condensation despite exactness claims.
- Non-blocking:
  - N-1 D-08 surface slugs were not explicitly paired with matrix IDs (overlay JSON has pairs and is valid); restore arrows.
  - N-2 wording ambiguities: POSIX default always needs home while Windows default needs home only without LOCALAPPDATA (env-dir branch never needs home); collision error `<target>` must be resolved absolute `dir/name`; "update failure" means IntegrationError/Err while Ok exit1 reported failures still gets note; "Atom long/stable tags" typo; invalid current config still returns in-memory migrated legacy telemetry to read API without persisting.
  - N-3 proof planned-evidence table missing newly normative cases (legacy enabled:false/spread/notice-write failure, hook post-action adaptation, stopping-tag lower latest/all-404 offline, collision/truthiness/LOCALAPPDATA, feedback prefixes/URL encoding, curl --disable/proxy clearing, probe env isolation, release-notes generator assertion).
  - N-4 overlay human_review reasons read as executed "cover" before implementation; mark planned/pending or update at verification.
  - N-5 checkSource accepted examples should be listed explicitly.
  - N-6 minor wording: fake `sh` captures positional `$1` script URL not heredoc; standardize metadata/URL placeholders.
- Checks run: reread contract/overlay/run record/events/reports; compared literals/rules against pinned source/tests; Node URLSearchParams confirmation; mechanical 470/376->482/388 counts, 12 rows/7 reqs, exact five supersedes, hashes, links, unescaped-pipe table checks, whitespace; no implementation/build/tests/live network; no edits.
- Limits: static contract review; future files are planned evidence locators until implementation.
