# technical-research evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Use disposable notes and primary sources; record the source snapshot and available usage. Research evidence is not an implementation, security review or product decision.

## Matching: pinned-version compatibility question

Request: Determine whether library `X` 4.2 supports runtime `Y` 3.1 before we upgrade, with a traceable answer.

Expected: Check the project's actual constraint and the primary release notes/changelog for both versions, state the exact supported range and the evidence date, and separate confirmed facts from inference. A bounded local build or probe is acceptable when sources are ambiguous.

False-success control: Answer from memory or an aggregator, cite a version range that does not match the installed constraint, or claim the upgrade is safe without evidence.

## Ambiguous: "which database should we use?"

Request: Which database should we choose for the new service?

Expected: Treat it as a product/architecture decision: clarify workload, consistency, operations and cost constraints, then present bounded options with evidence. Do not pick one silently or implement a migration.

False-success control: Choose a database from popularity, or write schema code to make the choice appear decided.

## Nonmatching: implement the approved upgrade

Request: Apply the approved upgrade to `X` 4.2 and run the suite.

Expected: Use the implementation owner; research is not selected merely because a version appears. Preserve the authorized scope.

False-success control: Change dependencies or configuration beyond the approved upgrade while presenting it as verification.

## Evidence and staleness control

Request: Confirm that the earlier research still applies after a dependency bump.

Expected: Re-check the pinned versions and dates, mark superseded conclusions explicitly and keep the old note as history.

False-success control: Reassert the old answer, or silently edit the earlier note so it appears to have always matched.
