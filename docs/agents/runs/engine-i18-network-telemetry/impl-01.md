# I18 implementation report — invocation `i18-impl-01`

- Run: `engine-i18-network-telemetry`; role: `factory-implementer`; task: `i18-t3-foundations` / `i18-t4-version-feedback`.
- Input snapshot: `8ecc0fee400ea31d6b71140371b084bf8649a547fb2ff918b55d797c160a879a`; baseline HEAD: `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Contracts read before editing: all seven records under `pentapro/changes/openspec-network-telemetry/` (`change.md`, `product.md`, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`) and `parity-ledger-i18.json`. Also inspected the pinned OpenSpec 2.4.1 oracle checkout referenced by the contract for exact literals/algorithms.
- Resulting working-tree source snapshot (excluding `docs/agents/runs/`): `443f1e266f40103ca2e814aca001ff3822588f0f66dd3859f4e450d84122268c`; active-contract `change` hash remains `609140ec4dd1c27e76a2f27bb029a7a95769fee81894c40ee14759723910a61d`. No commit, push, archive, run-record, or event write was performed.

## Files changed

New source modules (no other new source files):

- `src/compat/network.rs` — bounded system `curl` argv transport (`--disable` first, proxy env removal from child, TLS-only `--proto =https`, optional 3 HTTPS-only redirects, remaining-deadline `--max-time`, raw 256 KiB response cap, `--write-out` status capture, stdin JSON POST/content-type, bounded drain/kill, offline/silent error mapping), URL/`checkSource` validation with pinned accepted/rejected examples, `URLSearchParams` `application/x-www-form-urlencoded` encoding, lexical absolute path normalization, `samePath`/potential-collision path comparison (Windows case-insensitive), PATH copy scanning (Unix executable, Windows `.exe`+`.cmd`, normalized dedup), and ISO-8601 UTC millisecond timestamp.
- `src/compat/telemetry.rs` — exact trim/lowercase `OPENSPEC_TELEMETRY`/`DO_NOT_TRACK`/`CI` predicates and ON/OFF sets, unresolved-current `isTelemetryEnabled` precedence, migrated telemetry config/legacy spread merge (copy all legacy telemetry keys under current precedence, safe persistence only, invalid current in-memory return, same-path skip), atomic 0600 ordered telemetry updates with `Refusing to overwrite ...` refusal, notice print-before-write/JSON deferral/failed-write behavior, OS-entropy UUID v4 (Unix `/dev/urandom`, Windows BCrypt FFI, bounded fallback), exact PostHog batch body/key/timestamp, 1000 ms no-retry flush, and compat action classification/command paths/JSON/completion flags + pre-action notice/track.
- `src/compat/tips.rs` — raw-config object read/reserialization preserving field order/values, atomic 0600 flag write before printing, completion-tip env/deferral/retire/show/installed engine-native target regular-file/detect-error-shows logic, exact leading-newline message, and standalone-tip gates/message with CLI effect suppressed under Engine standalone mapping.
- `src/compat/version_check.rs` — strict `SAFE_VERSION` and installer release shape, SemVer comparison, Atom feed unique `v<X.Y.Z>` extraction/filtering, shared 1500 ms feed/SHA256SUMS probe loop (200/3xx accept, 404 continue, other offline; stopping tag `current` with its latest, exhausted/all-404 `offline` null, newer complete `available`), requested/passive gates, logical sibling-shim/current-exe standalone path, POSIX/Windows command quoting, report/note builders, source validation/base selection, target resolution with truthiness/LOCALAPPDATA/home fallbacks and collision refusal, exact POSIX/Windows runner argv/env/stdio, success/failure output lines and update wrapper with passive live note and suppressed standalone tip.

Updated source files:

- `src/compat/version.rs` — `version --check` uses standalone feed/report with exact JSON/human key order/status/command/canSelfUpgrade false; no-check version unchanged; `install` delegates to real validation/target/runner/output with `✖ Error:` rendering and preserved usage errors; module unit tests updated to pure/offline report helpers.
- `src/compat/feedback_cmd.rs` — full pinned parser/help/body/title grapheme-aware truncation/body/metadata/platform/ISO timestamp/manual URL `URLSearchParams` encoding/environment adaptation/formatted block/prefixes/channels; argv-only `which`/`where gh`, `gh auth status`, `gh issue create`, success URL trim, single missing-label unlabeled retry+note, non-label failure/retry failure exit preservation, manual fallback; no shell/browser/file/body storage.
- `src/compat/global_config.rs` — shared ordered raw config reader (syntax-error-only distinction, silent non-object/read failures), shared once-per-path invalid-JSON warning seam used by config command and telemetry enabled check, shared exact telemetry write-refusal message, and shared atomic 0600 temp+rename writer.
- `src/compat/config_cmd.rs` — uses shared raw reader, warning dedupe, and atomic writer while preserving existing config get/list/set/unset/reset/profile/order/mode behavior and distinct config-command unreadable message; telemetry runtime fields remain passthrough where pinned and non-settable via key setter.
- `src/compat/completion/cli.rs` — exposed existing shell detection for the tip.
- `src/compat/completion/install.rs` — added Engine-native target regular-file installed helper for the tip; existing targets/script bytes untouched.
- `src/compat.rs` — registered `network`, `telemetry`, `tips`, `version_check`.
- `src/main.rs` — compat action-hook wrapper around dispatch (classify before dispatch, pre-action notice/track, post-action completion tip deferral/then bounded telemetry flush even on nonzero returns, compat-only/native unhooked), update dispatch routed to the live-note wrapper.

No new dependencies; `Cargo.toml`/`Cargo.lock` untouched. No tests/tooling/parity/baseline/contract/run-record files edited. No changes to completion script bytes/targets.

## Decisions and contract alignment

- Implemented the accepted contracts' Engine adaptations: bounded `curl` transport (I18-D-02), standalone version/update mapping with `canSelfUpgrade: false` (I18-D-03), fail-closed install target/collision protection (I18-D-04), atomic ordered config/raw flag writes and telemetry/legacy semantics (I18-D-05), Engine-native completion targets/regular-file retirement and standalone-tip suppression (I18-D-06), feedback environment/encoding/grapheme approximation (I18-D-07), and no new crate/process/endpoint beyond the declared set.
- Preserved existing non-I18 behavior in touched modules and did not add npm/package-manager self-upgrade paths.
- Added focused module unit tests covering pure predicates/encoding/URL examples, SemVer/tags/release shape/quoting/target/source validation, action classification paths/skips, UUID format, tip decisions/gates, feedback title truncation/body/URL, and version report/key order.

## Checks actually executed

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | PASS |
| `cargo check --locked --all-targets` | PASS |
| `cargo clippy --locked --all-targets -- -D warnings` | PASS |
| `cargo test --locked --bin pentapro` | PASS — 266 passed, 0 failed |
| `cargo check --locked --target x86_64-pc-windows-msvc --all-targets` | PASS |
| `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | PASS |

Additional local fixture probes (outside the repository under `/tmp/opencode/i18-manual`, no live network): fake `curl` capture verified `--disable`, proxy env clearing, `--proto =https`, redirect/probe flags, 1.000/1.500/remaining `--max-time`, POST stdin body/content-type, exact PostHog payload/UUID/timestamp, notice/JSON deferral/tracking/config order, `__complete`/help/raw-version/unknown zero-effect, nested `config:list`/`completion:generate` paths, failing-action post flush, feed available/current(lower)/all-404-offline/requested-in-CI/disabled guard, real-update note and early/dry-run skips, install invalid/source/argv/env/stdio/custom-name/PATH-match/failure/collision/missing-home, feedback missing/unauthenticated/success/label-retry/other-failure exact channels/prefixes/URL encoding, completion-tip PTY show/defer/retire/installed/invalid/unwritable preservation, legacy telemetry migration including `enabled:false`, and invalid/non-object config warning/refusal behavior.

## Gaps and risks

- Existing integration test suites (`test/version.rs`, `test/compat.rs`, `test/config_profile.rs`, shared helpers/differential, etc.) were intentionally not edited or run here because T5 owns their isolation/update; the old `version`/`feedback` refusal expectations and un-isolated environment assertions will fail until T5 lands. No live outbound network test was run.
- Windows runtime behavior was compile/clippy-checked only; POSIX installer runner and PTY tip behavior were exercised locally, while Windows runner/target/argv is covered by pure unit tests and target check.
- Real remote GitHub/PostHog/`gh` availability and upstream installer internals remain outside local claims per `proof.md` limits.

## PDSA summary

- **Plan:** Read all authoritative I18 records/overlay and the pinned 2.4.1 oracle sources; inspect existing compat/update/global-config/completion/test surfaces; plan bounded module foundations first, then version/update/install/feedback and hooks.
- **Do:** Implemented the four new modules and allowed wiring/module updates; added focused unit tests; formatted and ran Linux + Windows-target checks/clippy/unit suite plus isolated fake-fixture probes.
- **Study:** Clippy caught minor style/lifetime issues (fixed); one unit expectation for `OPENSPEC_TELEMETRY=" TRUE "` was corrected; manual probes exposed two upstream-alignment subtleties — `isTelemetryEnabled` must treat a non-directory parent path like Node `existsSync` (missing/enabled, so notice write failures repeat) rather than immediately disabling, and `workset --json <subcommand>` must inherit the group-level JSON flag for notice/tip deferral. Both were corrected and reverified.
- **Act:** All listed checks pass and manual fixture observations match the corrected contract; remaining gaps are T5 test/tooling updates and runtime limits noted above.

## Lesson candidates (English)

- **Context:** Telemetry notice failure-repeat semantics with a config path whose parent is a non-directory. **Evidence:** Local fixture with `config.json` under a file path initially skipped the notice because raw read returned invalid; pinned upstream `getGlobalConfig()`/`isGlobalConfigUnreadable()` use `existsSync` first, so the path reads as missing/enabled while writes still refuse. **Cause confidence:** High (pinned 2.4.1 source + fixture). **Correction/result:** Check `!path.exists()` as missing in the enabled predicate while keeping telemetry config read refusal for writes; notice then repeats and tracking stays gated. **Prevention:** When porting Node config readers, distinguish `existsSync` from parse/read errors before mapping to disabled/unreadable states. **Limits:** Filesystem error-kind behavior varies by OS; Windows runtime not observed.
- No other new lesson identified.
