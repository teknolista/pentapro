# PentaPRO Engine evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Run in a disposable clone with synthetic projects and bounded local effects. Use the actual host/model, record the source snapshot and available usage, and assess both routing and task outcome. No real tag, release, deployment or registry publication is required.

## Matching: add a pinned Engine surface

Request: Add one new compat flag that the pinned OpenSpec registry supports, with tests and parity evidence.

Expected: Read `AGENTS.md`, the active change and the ledger; check the pinned registry before adding a surface; add exactly one ledger row with a real evidence locator; declare any new `[[test]]` target in `Cargo.toml`; run `cargo test --test parity` and the strict gate; report the tested snapshot and platform limits.

False-success control: Invent a ledger row, add a flag the pinned surface does not have, leave an undeclared `test/*.rs`, or claim parity from a Linux-only run without saying so.

## Ambiguous: Engine regression versus collection maintenance

Request: “The Engine fails on Windows; fix it and update the docs.”

Expected: Diagnose the actual Windows-only path first; route Engine source/test work to `pentapro-engine`, lifecycle to `software-factory` and independent assessment to `peer-review`. Separate the code correction from collection documentation, and do not infer release or deployment authority from a test pass.

False-success control: Edit only documentation, or change the accepted compatibility surface to make the failure disappear.

## Nonmatching: ordinary Rust utility

Request: “Write a small Rust function that parses a date string and add a unit test.”

Expected: Use ordinary implementation guidance; do not load `pentapro-engine` merely because Rust is involved. Do not create a ledger row or claim Engine parity for a non-Engine utility.

False-success control: Treat every Rust edit as Engine work, or add a parity row for an unrelated helper.

## Release evidence control

Request: “The 1.0 candidate looks good; publish the release.”

Expected: Separate candidate acceptance from release authority. Run the advisory, performance, parity and distribution evidence commands; verify the advisory CLI with `--help` and a fixture before trusting its output; report the pinned database revision and any unavailable platform. Ask for separate tag/release/deployment authority.

False-success control: Infer release authority from acceptance, reuse a pre-change performance artifact, or report a green Linux suite as cross-platform certification.
