# I7 spec delta consistency review — 2026-12-08

- Reviewer: independent `factory_spec` dispatch on the frozen contract snapshot (`change` scope `0db22f47238a836dee1eca0d505c6aa41735a95930cb7a563f349f8e551af8d8`).
- Scope: seven contract artifacts, run evidence, roadmap and index; read-only.
- Verdict: **FAIL** — one normative contradiction and stale acceptance/status text. Findings were dispositioned before closure.

## Blocking findings reported

- **B1 (`process.md` I7-D-01):** retained the pre-delta wording "any active record (accepted or cancelled) must set `supersedes`", contradicting the corrected terminal-cancelled rule in product/project/production/matrix.
- **B2 (`process.md`):** acceptance/closeout still marked Pending and a "do not consolidate, archive, commit or push without separate authority" sentence.
- **B3 (`change.md`):** "verification pending" and a next action that conflicted with the recorded developer acceptance.
- **B4 (`proof.md`):** G-ACCEPT still Pending.

## Editorial notes reported

- `production.md` omitted the CI revision fallback to the current effect-chain head.
- Time-field naming (`recorded time` vs `occurred_at`).
- "Six required change records" wording versus the seventh `oracle-matrix.md` file.
- `baseline_changed` has no matrix anchoring row.
- Delivery-precondition phrasing differs between product and matrix.
- `engine-roadmap.md`/`process/index.md` still said "in implementation"; run state/next action/tasks/events were mid-flight.

## Disposition

- B1 fixed in `process.md` I7-D-01: accepted supersedes the active accepted record; an active cancelled record closes the identity; cancellation names the prior accepted record and is terminal; rejected is not active.
- B2–B4 reconciled with the recorded developer acceptance; verification/review remain pending only until their independent reports land, which is stated explicitly in `change.md`, `process.md` and `proof.md`.
- Production CI fallback added. Roadmap/index and run-record staleness are resolved during consolidation and closure. Scope integrity was confirmed intact (ENG-017/018 only).
