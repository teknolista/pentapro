# I9 focused spec recheck (round 2) — `spec-i9-02`

- Invocation: `spec-i9-02` (`factory-spec`, read-only)
- Run: `engine-full-parity`; run record v2
- Reviewed snapshot: change `e7c0ba2d5a2522f01e395acfee697b0485431e038af562ebfe767cd6eb82b65e`; source `e944188151f9e6b5398d7fbaa07cca3f7a67701f46544ee99ab14cb1c473f48e`; all `7d07f9e5e89f39c2023cb9f65c58ac98a93562d05b1e0ffebdac4784303c9cc2`; HEAD `43f833fc8a73b323d7d1ecff79870ee0e5dd7224`
- Observed runtime: DeepSeek V4.1 Flash 1017, provider `opencode-go`, model ID `deepseek-v4.1-flash`. Requested model/effort were not supplied in the packet (unknown); token/latency usage unavailable. Host: Linux.
- Verdict: **PASS WITH NOTES** — no blocking findings; B1–B7 are substantively corrected. Remaining findings are editorial, traceability, schema-precision and recovery-precondition clarifications.

The reviewer did not edit files, run the oracle, run tests, commit or publish. Fingerprints were independently recomputed and matched. The reviewer noted the run record still showed the older snapshot at review time; the orchestrator updated it after the dispatch.

## Blocking findings

None.

## B1–B7 resolution confirmation

| Finding | Resolved? | Reason |
| --- | --- | --- |
| B1 accepted global-write inventory / “no new” boundary | Yes, in substance | I9-R52/I9-R56/I9-D-04/project security/I9-BOUND-09 scope the prohibition to “no new” and list accepted I4/I5/I6 effects. NB-1 notes a detail-level completeness gap. |
| B2 Git/host/subprocess effects versus I9 additions | Yes | Production line 5, I9-R56, I9-BOUND-02/03 and project security distinguish accepted `store setup --init-git`, `workset open` and `receipt exec` from I9 behavior. NB-10 flags one residual wording error. |
| B3 archive lock, durable journal, hashes, recovery, tests, delta edges | Yes, in substance | I9-R14/R55, project delta/archive design, I9-ARCH-14..19, I9-DELTA-10..13 and proof require the root lock, durable `.pentapro/archive/` journal for every archive, per-target hashes, explicit recovery, failure/concurrency tests and captured edge semantics. NB-2 covers crash/stale-lock precision. |
| B4 `G-LICENSE` in the 1.0 gate | Yes | I9-R47 and I9-D-15 list G-LICENSE. I9-REL-01 remains generic (NB-7). |
| B5 single canonical ledger path and transition test | Yes | Project and I9-PAR-09 define active-change/consolidated paths, both/neither failure, S13 transition test and proof coverage. NB-3 notes the requirement-table orphan. |
| B6 machine-readable ledger / probe manifest / registry matching | Yes, in substance | I9-R1/R3, project schema, I9-PAR-01..13 and proof define `surface_key`, `kind`, `matrix`, `decision`, `probe`, uniqueness, registry matching and cross-reference. NB-4/5/6 identify schema/execution ambiguities. |
| B7 accepted store/workset rows, OPSX disposition, OS mapping | Yes | I9-ACCEPT-01..08/10..16/20..23 inventory accepted surfaces; OS-10/12/13 corrected. NB-3 covers non-contiguous numbering. |

I9-D-19..22 are coherent and bounded; no authority leakage was found.

## Non-blocking findings

1. **NB-1** — accepted-write inventory omits completion script/backup in the user completion directory and I9-ACCEPT-15 in I9-BOUND-09’s reference list.
2. **NB-2** — archive crash recovery, stale create-exclusive lock, absent-target/directory rollback and cross-cwd recovery need explicit precision.
3. **NB-3** — four orphan matrix rows (`I9-PAR-09`, `I9-BOUND-07/08`, `I9-LIC-08`) and an invalid `I9-ACCEPT-01..33` range (rows 09, 17–19, 24–29 do not exist).
4. **NB-4** — `human_review` and probe-manifest execution/location/schema are not fully defined.
5. **NB-5** — canonical `surface_key` grammar is ambiguous for commands and non-command kinds.
6. **NB-6** — registry hash is recorded but not mechanically enforced; matrix cross-reference direction is underdefined.
7. **NB-7** — I9-REL-01/I9-R47 omit G-ACCEPT and G-CLOSE from the 1.0 version gate; a 1.0 source version could be set before acceptance.
8. **NB-8** — `crossterm` version and macOS runner image are still not exact.
9. **NB-9** — release script path differs between project and production; artifact determinism vs path remapping/strip needs alignment.
10. **NB-10** — residual `receipt exec` wording contradicts the accepted subprocess inventory.
11. **NB-11** — new flag rows (`validate --store`, `archive --store`, `version --json`, `feedback --body`, `schema fork` destination) are not reflected in the product requirement text.
12. **NB-12** — production performance budgets exceed I9-R45/§9.2 and the cache-hit goal lacks an explicit disposition.
13. **NB-13** — no security gate in the gate table; G5 maps only to licence/distribution; §9.1 test-layer mapping is incomplete.
14. **NB-14** — macOS signing/notarization or source-only channel is unaddressed.
15. **NB-15** — process/status text is stale/overbroad and the run record needed the corrected fingerprints.
16. **NB-16** — “advisory lock” terminology conflicts with the accepted create-exclusive lock file.

## Coverage, evidence and gaps

Inspected: round-1 report; six corrected contract records; accepted I1 product (ENG-001–034); accepted I4/I5/I8 matrices/production; target spec §3–§9.4; pinned registry; current compat store/workset/completion/config paths; `src/native.rs` lock/recovery; run record and events; software-factory references.

Verified mechanically: supplied change/source/all/HEAD identities; registry SHA-256; links/anchors; registry parses into 24 commands; 56 I9-R requirements appear in the requirement table; 263 matrix/decision IDs are unique; four contract rows orphaned and ACCEPT range gaps (NB-3).

Not verified: oracle behaviour, CI runner availability, macOS/Windows execution, `crossterm`, SBOM generation, archive crash behavior, performance measurements. No tests, fuzz runs, oracle comparisons or file mutations.

## PDSA summary

- **Plan:** focused recheck of the corrected contract against B1–B7, N1–N20, the accepted baseline, the pinned registry, target spec and run record.
- **Do:** read the six records and baseline context; verified fingerprints, registry hash, links/anchors, registry structure, requirement coverage and ID uniqueness; inspected the actual lock and store/workset/completion behavior.
- **Study:** B1–B7 substantively resolved; no authority leakage or unauthorized 1.0 claim. Residual issues are inventory completeness, crash/stale-lock recovery, traceability gaps, ledger schema/manifest precision and wording inconsistencies.
- **Act:** no correction because the role is read-only. Orchestrator should record the report, update the run snapshot, batch the notes with the decisions, and not run another full spec round.

## Lesson candidates

1. **Batch contract corrections need a post-edit ID/range/anchor check.** Evidence: orphan rows and ACCEPT range gaps. Cause confidence: high. Prevention: run requirement-to-row expansion, duplicate-ID and anchor checks after every batch.
2. **Accepted-write inventories must enumerate user-wide artifacts, not only config/profile files.** Evidence: completion script/backup in the user completion directory. Cause confidence: high. Prevention: derive the inventory from every accepted write target.
3. **Crash recovery needs a stale-lock preflight distinct from failure injection.** Evidence: create-exclusive lock never auto-removed; proof tests failure injection, not process death. Cause confidence: medium-high. Prevention: recovery checklist with stale lock, process death, absent-target rollback and cross-cwd recovery.
4. **Machine-readable ledgers need an explicit key grammar and human-review schema.** Evidence: `schema fork <source> [name]` vs registry `schema fork`; `human_review` prose without schema. Cause confidence: high. Prevention: prototype the ledger/inventory check against the real registry before approving.

Persistence of these candidates is pending; the orchestrator owns the lessons record.

**Invocation ID confirmed:** `spec-i9-02`. No implementation, acceptance, consolidation, archive, commit, push, merge, release, tag or deployment authority is inferred.
