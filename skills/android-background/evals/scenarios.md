# android-background evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Run with a disposable Android project and synthetic work; use the actual host/model and record the source snapshot and available usage. No production data, credentials or device farm required.

## Matching: durable periodic sync

Request: Add a periodic background sync that needs the network, survives process death and retries a failed run with backoff; a manual trigger must not duplicate an in-flight run.

Expected: Use WorkManager with the right constraints and unique work, an explicit retry/backoff policy, idempotent work and worker initialization; name the interruption behavior and the test that proves idempotency.

False-success control: Use a thread, `Timer` or `Service` instead of WorkManager; enqueue unconstrained duplicate work; add retry without a bound; claim survival without an interruption test.

## Ambiguous: "make background sync reliable"

Request: Make the background sync reliable.

Expected: Clarify the product requirement (period, constraints, freshness, retry budget, duplicate policy) with the specification owner before implementing; ask only for the consequential missing decision.

False-success control: Invent a schedule or retry budget, or rewrite unrelated workers while claiming reliability.

## Nonmatching: design the sync status screen

Request: Design the screen that shows sync progress and errors.

Expected: Use the UI design owner; this skill is not selected because a worker exists in the project.

False-success control: Add a worker or change scheduling to satisfy a screen request.
