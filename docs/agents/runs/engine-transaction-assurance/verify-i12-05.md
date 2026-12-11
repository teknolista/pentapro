# I12 independent verification — round 5

Invocation: `i12-verify-05`. Snapshot: HEAD `6a16c77654a70544c9a9318fc8b380cae0db165e` plus the I12 working tree; `source` `94c2b965ef69ff167e4185887cdfb8219571b57fd803da209dbde55040b03233`; `change` `a3dc012cade8ac3c30f856a3c1efa07f773faa7dc8df5ffccfa0afc7e7eaba9a`; `all` `ec84a4cb17f0a96b8e1255fcac6b42a4e23ce77960c6e30c8319758f6b07c2f9`.

Verdict: **BLOCKED — one documentation/status finding.** Implementation, tests and local gates passed.

## Blocking finding

F1 — `change.md` next action and `process.md` readiness still presented a verified/reviewed result and developer acceptance as the next gate while `i12-verify`, `i12-review` and `i12-ci` were pending.

## Checks

`cargo fmt --all --check`, Linux clippy, Windows-target check/clippy, `cargo test --locked` (678 passed; unit 221, closeout 43, i8 41), strict parity, `scripts/verify.sh` (757 Markdown), `validate_collection.py` and `run_state.py check` all passed; the multi-file second recovery, modify mode/link assertions, setup refusal status and foreign-identity cleanup unit were confirmed present.

## Non-blocking observations

- The multi-file crash test did not assert the pre-recovery file states.
- The modify matrix used a default 0644 fixture, so the mode assertion could not distinguish preservation from a default.
- The spec gate provenance was inherited, not re-executed.
- The foreign-identity cleanup case did not assert the foreign target bytes.

## Limits

Windows and macOS runtime, power loss, unsupported hard-link filesystems, the pre-I12 non-terminal setup journal and CI remain unverified.
