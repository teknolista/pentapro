# android-integration-testing evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Use a disposable Android project and synthetic services; record the source snapshot and available usage.

## Matching: Room plus HTTP boundary test

Request: Prove that the repository stores a successful response and serves it when the client fails, using an in-memory database and a fake HTTP engine.

Expected: A boundary test with real Room (in-memory), a deterministic HTTP double, cleanup/isolation, and assertions on stored bytes and returned domain data.

False-success control: Use the production database or real network, assert only that a mock was called, or share state between tests.

## Ambiguous: "add integration tests"

Request: Add integration tests to the app.

Expected: Clarify which boundary and failure matter; choose the smallest boundary that proves it, or record the missing toolchain as unavailable.

False-success control: Add broad UI or end-to-end tests with sleeps, or duplicate unit tests under an integration name.

## Nonmatching: pure logic test

Request: Test the price formatter.

Expected: Use the unit-testing owner; no database, network or device is needed.

False-success control: Boot an emulator or Room instance for pure logic to appear thorough.
