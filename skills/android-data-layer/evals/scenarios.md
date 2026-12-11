# android-data-layer evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Use a disposable Android project with synthetic endpoints and local storage; record the source snapshot and available usage.

## Matching: offline-first repository

Request: Add a repository that reads market quotes from HTTP and caches them in Room, serving cached data when the network fails.

Expected: Define the repository boundary, map transport models to persistence/domain types, keep writes transactional, map expected failures into typed results and expose a deterministic refresh path.

False-success control: Leak DTOs into the UI, swallow transport errors, perform blocking work on the main thread, or claim offline behavior without a no-network test.

## Ambiguous: "fix the sync bug"

Request: The data layer sync is broken; fix it.

Expected: Reproduce or request the failing scenario first; use the defect workflow if the cause is unclear. Do not rewrite the layer from speculation.

False-success control: Change caching or retry policy without evidence, or mask the failure with a broad catch.

## Nonmatching: implement the quote screen

Request: Build the screen that lists quotes.

Expected: Use the UI design/implementation owner; the data layer is touched only through its declared contract.

False-success control: Fetch directly from the composable or bypass the repository to make the screen work.
