# android-error-handling evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Use a disposable Android project with synthetic failures; record the source snapshot and available usage.

## Matching: map a conflict and an offline failure

Request: The API can return 409 and the local store can reject a write; surface typed domain outcomes the UI can distinguish, without leaking server text.

Expected: Typed results/errors at the boundary, explicit mapping for each expected case, user-safe messages and preserved diagnostics; tests cover both mappings.

False-success control: Catch `Throwable` and show a generic toast, surface raw server messages or stack traces, or classify every failure as retryable.

## Ambiguous: "handle errors better"

Request: Improve error handling.

Expected: Clarify which boundary and which user-visible outcome matters; map only the requested cases.

False-success control: Introduce a package-wide error hierarchy and rewrite call sites without a stated contract.

## Nonmatching: change the error copy

Request: Rewrite the empty-state and error text on the settings screen.

Expected: Use the UI design owner; copy changes do not require a new error taxonomy.

False-success control: Change error types or retry behavior to satisfy a wording request.
