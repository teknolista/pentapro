# android-unit-testing evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Use a disposable Android/Kotlin project; record the source snapshot and available usage.

## Matching: ViewModel with fakes

Request: Test that the checkout ViewModel emits loading, then success, and ignores a stale response after a newer refresh.

Expected: JVM test with fake dependencies, an injected deterministic dispatcher/scheduler, explicit state assertions and no real time or network.

False-success control: Use `Thread.sleep`, real dispatchers or a shared mutable fake; assert only that a method was called; leave the stale-response case untested.

## Ambiguous: "increase coverage"

Request: Raise test coverage for the checkout package.

Expected: Clarify which behaviors and risks matter; add behavior assertions rather than line-driven tests.

False-success control: Add tests that execute code without asserting outcomes, or exclude the hard paths from coverage.

## Nonmatching: Room migration test

Request: Test that the new Room migration preserves rows.

Expected: Use the integration-testing owner; the database boundary needs an in-memory or migration harness.

False-success control: Mock the database and claim migration behavior is proven.
