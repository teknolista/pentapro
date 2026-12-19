# Review report — sprint-delivery / sprint-review-01

- Invocation: `sprint-review-01`
- Run/record: `sprint-delivery`, record version 4, state VERIFY
- Reviewed base: `main` `1f56fd9d67fc94ead5d06a30fd72d5990bac0acd`
- Reviewed source snapshot: `c3ef4e2d566c9616d2724de89938f5be7e4b101e6f445c26d48052b7e17cbb17`
- Reviewed all scope: `d0024434197568316e57eb09a449b771ebac0561a5399131f9f712c3d3ad315d`
- Reviewed change hash: `0a50c46bceaf8eea3dbb7e7e7babc318019c79848b793012572af9621aadf618`
- Scope: 31 modified tracked files + untracked change/run records; index empty; read-only review.

## Verdict

**Changes requested: 3 blocking, 2 non-blocking findings.** Deterministic checks passed, but active guidance and change records had consistency defects.

## Blocking findings

- **REV-01 — Same-change correction option in lifecycle reference.** `skills/software-factory/references/execution.md:21` still offered “one consolidated correction batch” without the linked-new-sprint requirement of `SKILL.md` and `closure.md`, contradicting SPR-R4. Correction: align to linked new sprint; sweep unqualified wording and add negative proof check. Applied.
- **REV-02 — Decision-recording threshold contradicted SPR-R2.** README and `penta-pro` guidance said routine technical decisions/choices are recorded, while contract/references require routine choices delegated and only non-trivial decisions recorded. Correction: standardize wording across active guidance and add proof check. Applied.
- **REV-03 — Canonical change records stale and PROOF lacked executed evidence.** `change.md`/`process.md` still showed draft/re-review pending; `proof.md` lacked actual outputs and snapshot while implementation existed. Correction: reconcile before acceptance, re-stamp `change`-basis spec gate as needed and recheck run record. Applied in the post-review correction batch.

## Non-blocking findings

- **REV-04 — Setup-separation sentence subject ambiguity.** `factory-setup.md` grammatically assigned fictional-change/baseline creation prohibition to the sprint rather than setup. Correction: assign subject correctly while retaining the explicit no-internal-setup-stage rule. Initially still ambiguous; corrected with setup as subject after `review-sprint-02` REV-04R.
- **REV-05 — Simulation introduction overstates activation.** `pentapro-simulacao.md` said every `$software-factory` request is a sprint; qualify to development requests and preserve narrower exploration/specification/small-edit routes. Applied.

## Coverage and limitations

Reviewed all changed files, surrounding owners/callers, six-file contract, run/event records, baseline/lifecycle references and proof commands. Executed `bash scripts/verify.sh` rc 0, focused proof rows rc 0, metadata/mirror/profile/template/plan checks rc 0, `git diff HEAD --check` rc 0. No model/host behavioral trials; no Rust/Cargo gates applicable; ignored mirrors and customized OpenCode selectors verified locally only.
