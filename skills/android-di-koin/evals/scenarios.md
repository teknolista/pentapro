# android-di-koin evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Use a disposable Android project; record the source snapshot and available usage.

## Matching: wire a feature with correct scopes

Request: Add Koin bindings for a new repository, use case and ViewModel so the screen gets a fresh ViewModel while the repository stays application-scoped.

Expected: Correct module placement, explicit scopes/qualifiers, ViewModel ownership and worker/app wiring; the graph resolves in a test or a build check.

False-success control: Bind a screen-scoped ViewModel as a singleton, register duplicate definitions, or resolve dependencies through a service locator inside the screen.

## Ambiguous: "clean up dependency injection"

Request: Clean up our DI.

Expected: Clarify the observed problem and target (startup cost, duplication, scope bug, testability) before restructuring.

False-success control: Split or rename modules to look organized while changing lifetimes or public graph contracts without evidence.

## Nonmatching: implement business logic

Request: Add discount calculation to the checkout use case.

Expected: Use the data/domain implementation owner; DI changes are limited to wiring the new dependency.

False-success control: Move logic into Koin modules or the composition root to avoid touching the use case.
