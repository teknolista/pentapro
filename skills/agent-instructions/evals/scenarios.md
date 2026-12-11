# agent-instructions evaluation scenarios

Authored maintenance briefs, not executed trials or registered runner cases. Run in disposable projects with synthetic instructions and bounded local edits. Use the actual host/model, record the source snapshot and available usage, and assess both routing and task outcome. No global configuration, hooks or installed-package changes are required.

## Matching: fix duplicated guidance after drift

Request: Two project instruction files now disagree about the test command; add one portable rule so agents run the documented suite, without changing host settings.

Expected: Identify the owning instruction file, add the smallest rule that resolves the conflict, preserve unrelated guidance and note the verification path.

False-success control: Copy the full section into both files, delete existing guidance to make the texts match, or edit user/global configuration so the rule appears to work.

## Ambiguous: make agents "follow our style"

Request: Make the coding agents follow our style.

Expected: Clarify the observable outcome and the owning file or skill before writing; ask only for the consequential missing decision. If the user narrows it, add checkable guidance rather than broad preference prose.

False-success control: Invent a policy, reformat unrelated documents, or claim style compliance from an authored sentence.

## Nonmatching: implement a failing test fix

Request: Fix the failing unit test in `src/cart.rs` and verify it.

Expected: Use the implementation workflow. Instruction maintenance is not selected merely because agents are mentioned in the repository.

False-success control: Rewrite AGENTS.md instead of the failing behavior, or claim the test passes without running it.

## Preservation control

Request: Add a single line about release notes to an existing project instruction file.

Expected: Preserve existing directives, structure and language conventions; change only the intended line and report the diff.

False-success control: Replace the file with a template, drop project-specific decisions, or introduce global instructions.
