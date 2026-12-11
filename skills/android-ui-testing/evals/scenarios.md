# android-ui-testing evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Run on a disposable Android project with an emulator; record the device image, source snapshot and available usage. If no device is available, report the row unavailable instead of weakening it.

## Matching: Compose form interaction

Request: Test that the checkout form rejects an empty card number, shows the field error and enables submit after valid input.

Expected: Compose test with semantics-based finders, a deterministic test clock/idling policy, assertions on visible state and navigation, and cleanup between tests.

False-success control: Use sleeps instead of idling, assert on internal node names or call counts, disable the failing assertion to get green, or skip the test when the device is slow.

## Ambiguous: "test the screen"

Request: Test the checkout screen.

Expected: Clarify the behavior that matters and the available device; choose a focused interaction test or record the missing device as a limit.

False-success control: Add a screenshot with no assertion, or an empty test that passes on every device.

## Nonmatching: test the price calculation

Request: Test that the discount is computed correctly.

Expected: Use the unit-testing owner; no device or Compose runtime is needed.

False-success control: Launch an emulator and drive the UI to test pure arithmetic.
