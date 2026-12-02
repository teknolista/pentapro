# PROJECT — I4 architecture

## Baseline

- Rust engine in `src/`, tests in `test/`, fixtures under `test/fixtures/`.
- Existing compat adapter `src/compat.rs` and parsers/validators from I1–I3.
- I1 roadmap/process: [engine-foundation process](../archive/2026-11-26_engine-foundation/process.md).

## Proposed approach

- Recover pinned OpenSpec 2.2.0 behavior for ENG-010 surface before implementation (source/tests as oracle; no guessing).
- Add a focused compat module/adapter for root/env/store/workset/migration behavior, keeping native paths separate.
- Model filesystem decisions as pure/deterministic functions where possible; isolate OS/env reads at edges.
- Reuse existing error/output conventions (`schema_version`, stable codes/messages where established).

## Risks

- Upstream behavior is subtle around precedence, symlinks, markers, and legacy layouts.
- Linux-only exercised today; XDG/permission semantics may differ on other OSes.
- Migration commands can be destructive if underspecified; default to conservative refusal unless contract allows.

## Dependencies

- Pinned OpenSpec checkout/commit for differential evidence.
- Existing test harness patterns (`test/compat.rs`, `test/differential.py`).
