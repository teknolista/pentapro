# I13 reference-safety evidence

This record locates the reference rendering checks for the I13 overlay effect
rows. It is implementation evidence, not a verifier result and not a release
claim.

- Artifact text/JSON: `test/i13.rs`
  (`i13_references_are_rendered_and_json_keeps_raw_ids`) asserts hostile
  store root/spec IDs/summaries, escaped `referenced_stores` content, raw JSON
  identifiers and the invalid declared hostile ID.
- Apply Markdown: the same test asserts `### Referenced Stores`, the escaped
  store root/summary and the absence of the raw breakout.
- Context human output: the same test asserts escaped store IDs/paths and the
  invalid declared hostile ID.
- Context envelope/special characters: `test/i13.rs`
  (`i13_text_envelopes_and_operation_literals`) asserts `<project_context>`,
  the literal comment, order and special characters.
- Zero-spec/truncation/self/no-reference messages: `test/i13.rs`
  (`i13_reference_normalization_zero_specs_and_truncation`,
  `i13_context_reference_messages_and_store_precedence`).

The I13-D-17 divergence is intentional: text/Markdown/human output sanitizes
then escapes envelope tags; JSON keeps the raw values (and the upstream-
sanitized summary).
