# Re-review — I4 fixed snapshot

- Invocation: `review-i4-02` (attempt 2, same run)
- Run: `engine-stores-worksets` (record version 14, input fingerprint `92678f793dd8a5e15121ecc268e9b2defabcf6670c19de6c8048e158a4b86ef3`, HEAD `5003a266d2f5f87b50e851510ef3f2f229ccfb42`)
- Role: `factory_reviewer` (read-only)
- Observed engine: `target/debug/pentapro`, sha256 `f12804dbde7a4881062d9fc081b5b7e8255fd2c3993373ff21527415c1f18b46`
- Oracle: `/tmp/opencode/openspec-oracle`, HEAD `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean; Node `v26.14.0`

## Verdict

**pass with non-blocking findings**

Both `review-i4-01` blocking findings are fixed and independently verified against source, tests, and the pinned oracle. The full Rust suite and full differential harness are green (221 tests; 314 PASS / 253 I4 / 24 normalizations), with no weakened assertions or new over-normalization that hides the fixed outputs. The remaining items are edge-case parity gaps, documentation/contract drift, and test-evidence gaps; none is a material defect for this increment.

## Blocking findings from review-i4-01 — both fixed

### B1. `workset list --json` no longer loads/validates openers

- **Source**: `src/compat/workset/cli.rs:338-374` returns the JSON payload from raw state before `needs_table`/`load_opener_table`; the human path loads openers afterwards and now also prints the global-config warning (`src/compat/workset/cli.rs:119-125`).
- **Test**: `test/worksets.rs:417-449` now asserts JSON list success with the saved worksets and human list failure; `test/worksets.rs:452-497` asserts the invalid-JSON warning is emitted only when openers are loaded. The differential adds `env/invalid openers saved tool list json` and `... human` (`test/differential.py:1965-1970`) plus exact invalid-JSON create/list cases (`test/differential.py:1980-1991`).
- **Oracle probe**: saved tool-bearing workset + `{"openers":"invalid"}` → both sides exit 0 on `workset list --json` with identical workset data. Human list fails on both sides.
- **Status**: fixed; the previously wrong assertion is corrected, not weakened.

### B2. Multi-document config is rejected by `validate`

- **Source**: `src/compat/yaml.rs:102-108` now delegates `check_parseable` to `load_optional_document`, which rejects two or more documents, matching `yaml.parse`; used by `src/compat/root.rs:652`.
- **Test**: `src/compat/yaml.rs:426-434`; differential `superseded/multi-document config validate json/human` (`test/differential.py:2285-2292`).
- **Oracle probe**: `config.yaml` with `schema: spec-driven\n---\nschema: spec-driven\n` → both sides exit 1 with `unparseable_config`.
- **Status**: fixed.

## Other reported fixes verified

- **Metadata I/O phase split**: `store_metadata_io` is used only for root-resolution fallback (`src/compat/store/inspect.rs:534-538`, propagated through `src/compat/root.rs:60-68,431,453`, converted to the command fallback at `src/compat.rs:292-298`). `store` operations keep `invalid_store_metadata` with the Node-style text (`src/compat/store/operations.rs:79-85`, `src/compat/store/setup.rs:415-429`), and doctor keeps `store_metadata_invalid` with the Node-style text (`src/compat/store/inspect.rs:393-405`). Probes with chmod-000 metadata now match the oracle exactly for explicit `--store`, show, validate, doctor, setup, remove, register, declared and global-default resolution; the differential covers all of them (`test/differential.py:1068-1110`).
- **Managed-parent symlink guards**: `src/compat/store/mod.rs:139-174` checks the final managed file and its immediate managed directory, while allowing unrelated ancestor aliases; `src/compat/store/setup.rs:356-368` preflights registry and metadata parents before creating artifacts. Unit test `src/compat/store/mod.rs:812-857`; integration test `test/store_setup.rs:1130-1160`. Probe: symlinked `stores/` parent → `unsafe_managed_path`, no registry write and no store-root creation.
- **Help variants**: generic help interception at `src/compat/store/cli.rs:351-368` makes `store --help`, `store list --help`, `store doctor --help`, `store ls --help`, and `store --json --help` exit 0 with usage. Differential asserts exit 0, usage text and no writes (`test/differential.py:1891-1900`).
- **Degraded probe warning**: `src/compat/git.rs:62-68,122-128` emits a warning on timeout/overflow. Verified with an oversize fake `git` for `status`/`remote`/`remote get-url origin`.
- **Early setup preflight**: setup checks a symlinked registry/metadata parent before artifact creation; test `test/store_setup.rs:1130-1160` proves nothing is created in the target or the symlink destination.

## Remaining non-blocking findings

### N1. `path_kind` still swallows non-ENOENT stat errors

- `src/compat/store/setup.rs:165-173`, `src/compat/store/operations.rs:36-44`, `src/compat/store/inspect.rs:36-44`.
- Probe: `store setup acme --path hidden/acme` where `hidden/` is mode 000. Oracle: `store_error` with `EACCES: permission denied, stat '<path>'`; Engine: `store_setup_path_not_directory` (or `store_root_not_directory` in doctor). Upstream `pathKind` rethrows non-ENOENT errors. Edge permission case; same family as the fixed metadata/registry I/O work but not addressed.

### N2. Non-string `defaultStore` still diverges

- `src/compat/global_config.rs:47-51` accepts only JSON strings; upstream spreads the parsed object and treats `5`/`true` as a truthy store id.
- Probe: `{"defaultStore":5}` with no root. Oracle: `no_registered_stores` with `Global defaultStore '5'…`; Engine: `no_openspec_root`. Malformed-config edge; no matrix row.

### N3. Unreadable worksets state still uses Rust OS text

- `src/compat/workset/file_state.rs:168-174` emits `Could not read the worksets file: <Rust io error>`; upstream `readFile` failure falls back to `workset_error` with `EACCES: permission denied, open '<path>'`. Not covered by differential; same OS-text family as the fixed managed-state reads.

### N4. Degraded probe warning is not upstream-shaped and over-fires for `has_commits`/`top_level`

- `src/compat/git.rs:161-167` routes `rev-parse --verify --quiet HEAD` through the warning-emitting probe; upstream `gitHasCommits` uses `execFileAsync` directly and returns `null` silently on a resource failure. `git::top_level` (`git.rs:386-397`) similarly warns where the setup nested-repo check does not.
- Probe with an oversize fake git: Engine warns for `rev-parse`, `status`, `remote`, `get-url`; oracle warns only for `status`, `remote`, `get-url`. Oracle warnings are Node `(node:PID) OpenSpecGitProbeWarning: …` lines plus the trace hint; Engine prints `Warning: git …`.
- `i4-store-git-probe-timeout` is still named in `oracle-matrix.md:114` but has no harness/test case; the warning is now implemented but unverified by the suite.

### N5. `i4-store-registry-changed` is still unit-only

- Matrix rows I4-STORE-10/11/12 name the differential case; `test/differential.py` still contains no `store_registry_changed` scenario. Unit tests cover the pre-lock change for unregister and remove (`src/compat/store/registry.rs:437-517`), so behaviour is evidenced, but not by the named differential case.

### N6. Contract/documentation drift persists

- **D-09 parent wording**: `oracle-matrix.md:203` now includes the immediate managed parent, but still quotes `Refusing to use <path>: managed state path is a symlink.` and `Replace it with a regular file or remove it.`; the implementation emits `...managed state directory is a symlink.` and `Replace it with a real directory or remove it.` for the parent case (`src/compat/store/mod.rs:152-160`). Tests assert the implementation wording. Reconcile the matrix (or code) before acceptance.
- **Secondary docs**: `production.md:70` and `project.md:165` still describe only final-component checks; `project.md:24-40,79` still lists `compat/cli.rs`, a single `workset.rs` and an `Env.git_location` field that do not exist. `process.md:35-40` still marks every gate `Pending` and I4-P3 `In progress`, while `run.json` records G-SPEC passed; the orchestrator owns that ledger. `product.md:61` and `proof.md:90` are now corrected.
- **D-11 help subset**: `store list --help`/`doctor --help` now print the shared group usage rather than subcommand-specific usage; this is consistent with the documented supported-subset rule but should stay explicitly recorded as such.

### N7. Residual safety/quality notes

- D-09 parent checks still happen after lock-file creation for registry/workset mutations (`src/compat/store/registry.rs:293-306`, `src/compat/workset/file_state.rs:228-231`), so a symlinked managed directory can briefly receive a lock file before refusal. Setup preflights before this; other writers do not.
- `store register` still writes metadata with `fs::write` after an `lstat` (`src/compat/store/operations.rs:104-127`), leaving the final-component TOCTOU window (setup uses `create_new`).
- `repo_name_from_git_url` still strips `.git` case-sensitively (`src/compat/git.rs:391-398`) versus upstream `/i`; `serde_json::Map` ordering still differs from upstream JSON insertion order for multi-row `openers` (`src/compat/openers.rs:136`). Both are hint/tool-list edge cases.
- `#[allow(dead_code)]` remains on three small helpers (`store/mod.rs:314`, `workset/mod.rs:97`, `diagnostic.rs:96`).

## Test integrity and normalizations

- No assertion was weakened. The prior B1 test was corrected to expect JSON success and human failure, with new warning-count assertions; the B2 unit/differential cases are additive.
- JSON list with a saved tool and invalid openers is compared **without** parser normalization; the metadata I/O cases are compared exactly; only the human invalid-opener detail and the multi-document parser text use the existing I4-D-03 normalizer. The normalizer was not broadened (`test/differential.py:531-552`).
- Normalizations increased 21→24 because three new parser-detail cases were added (two multi-document validate, one human invalid-opener detail). The exact JSON invalid-opener case and all metadata fallback cases remain exact.
- `test/worksets.rs` and the differential now cover both state-present and empty states for the opener-read behavior.

## Commands and results (actually executed)

```text
cargo fmt --all --check                                  -> rc 0
cargo clippy --locked --offline --all-targets -- -D warnings -> rc 0
cargo test --locked --offline                            -> rc 0
  119 unit + 12 cli + 28 compat + 29 store_mutate + 20 store_setup + 13 worksets = 221 passed
python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"
                                                         -> rc 0; 314 PASS (253 I4, 61 I1–I3); 24 NORMALIZE I4
git diff --check                                         -> rc 0
```

Focused oracle/engine probes (temporary `/tmp/opencode` trees): B1 JSON list, invalid-JSON warning on create/human list, multi-document validate, unreadable metadata for `--store`/doctor/setup/remove/register/declared/global, help variants, D-09 parent, `path_kind` EACCES, non-string `defaultStore`, and an oversize fake `git` warning comparison. The B1/B2/metadata/help/D-09 probes matched after only temp-root normalization; N1/N2/N4 probes still diverge.

Not run: `cargo audit` (not installed), Windows/macOS, model trials; collection validators were not applicable.

## PDSA

- **Plan**: verify the two blocking fixes first, re-run all gates and the full differential, then re-test the previously reported non-blocking families and inspect for regressions/test weakening.
- **Do**: read the changed modules/tests; ran fmt/clippy/test/full differential/`git diff --check`; re-ran the prior oracle probes plus new fake-git warning probes.
- **Study**: B1 and B2 are fixed with exact oracle evidence; metadata fallback, D-09 parent handling, help variants and warning propagation work; no new blocking defects. Remaining gaps are edge-case parity, missing named differential cases, and documentation drift. The full differential count/warnings match the implementer's report.
- **Act**: verdict pass with non-blocking findings; no source changes (read-only).

## Lesson candidate (English)

**Context**: A fix round closed the two review blockers and simultaneously added adjacent safety/help/warning work. Full gates and differential are green, but several edge families still diverge (stat EACCES, non-string config fields, workset-file EACCES, degraded-probe warning shape).

**Evidence**: targeted oracle probes for `path_kind` EACCES, `{"defaultStore":5}`, and an oversize fake `git`; source/test inspection of `i4-store-registry-changed` and `i4-store-git-probe-timeout`; matrix-vs-code wording for D-09 parent.

**Cause confidence**: high for the probes; medium for whether the remaining edges are in acceptance scope.

**Correction/result**: fix or explicitly record the edge divergences; add the two named differential cases or remove the claims; reconcile D-09 parent wording and stale module/process docs.

**Prevention**: close each review finding with the exact oracle case plus a negative adjacency probe, and update the normative matrix wording in the same change that adds a guard, so code, tests and contract do not drift.

**Limits**: these are edge/permission/diagnostic cases; the main I4 store/workset/root behavior and all gates are green.
