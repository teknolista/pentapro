# I17 specification review i17-spec-02

- Invocation: `i17-spec-02`, run `engine-i17-global-skills`, snapshot `6553961e6eb75aab3f1f2ab9f2922f4257f80bbdfc72f7f7aaf68937beb8cc71`, record_version 3.
- Verdict: **FAIL** — 9 remaining blocking findings (BLK-01..BLK-09), 15 non-blocking findings (N-01..N-15). B1 and B3 from round 1 resolved; B2/B4/B5/B6/B7/B8/B9 retained material gaps.
- Blocking findings and resolutions applied in contract correction batch 2 (2026-12-17):
  - BLK-01 copy mode based on target agents' project `skillsDir` set (universal incl antigravity pair), not global target dir set.
  - BLK-02 pinned `SKILLS_CATEGORY_DIR_CONFLICT` literal/fix/wrapping; no Engine message divergence; I17-D-06 updated.
  - BLK-03 deferred codex workflow scan = shared `.agents/skills` iff `isToolListed` only; `.codex/skills` removed from deferred/init scan claims.
  - BLK-04 top-level strict removal lock read failure raw/caller-wrapped vs per-skill `Failed to remove <name>` wrapping; install record fresh rewrite nuance.
  - BLK-05 parity supersedes invariant relaxed only for non-probe-required target kinds (`command`/`flag`/`subcommand`) so `PAR-INIT-09` (flag) can be superseded without editing historical rows; main I17 family/preflight/merged-base/overlay-absent guard specified (I17-D-09).
  - BLK-06 hosted-Copilot move check nullish precedence `optIn ?? managedFiles`.
  - BLK-07 cloud move removal snapshot/restore rollback and required `cloudAgent:false` persist semantics with success/failure expectations.
  - BLK-08 edited prompt reporting triggers corrected: force update start always; deferred after approved cleanup when removable matches >0; never init/noninteractive non-force/no cleanup/plain interactive decline.
  - BLK-09 consent/asks predicate corrected for `openspec/project.md`-only (asks true/warning/note) vs released-only project removals with project.md (auto-clean, asks false).
- Non-blocking findings incorporated: direct force dry-run still returns global plan while switch/setup preview suppressed; env home fallbacks; strict lock array shape + parse-reason policy; detectInstalled cwd; pure-Rust SHA-1; cleanup warnings silent; precheck command-only edits and local configured/uncovered; forget pinned-vs-Engine reasons/types; Created=supported/removed guidance ordering/no deferred guidance in global setup; projectHasOwnSkills detection residual; confirm EOF/empty rules and multi-select filter; project.md asks/proof + failure divergence; force/interactive cleanup still codex-gated; deferred report on removableMatches>0 not successful deletion; exact 11 surface slugs, dispositions/decisions, archive-stable locators; parity counts 470/376 and negative controls.
- Re-review dispatched as `i17-spec-03`.
