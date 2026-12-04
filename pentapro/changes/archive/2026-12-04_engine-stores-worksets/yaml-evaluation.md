# YAML crate evaluation — 2026-12-04

Status: supporting evidence for the approved I4 dependency decision. This is a bounded feasibility experiment, not a formal differential suite. It was run outside the repository (`/tmp/opencode/yaml-eval`, `/tmp/opencode/yaml-js`) and added no dependency to the project.

## Environment and candidates

- Linux x86_64; Rust/cargo 1.100.x; Node `v26.14.0`; upstream parser `yaml@2.8.3` (the version pinned by OpenSpec 2.2.0).
- `saphyr` 0.4.1 — MIT OR Apache-2.0, rust-version 1.85, pure Rust YAML 1.2.
- `serde_yaml_ng` 0.10.0 — MIT; depends on `unsafe-libyaml` 0.2.11, `indexmap`, `itoa`, `ryu`, `serde`.
- `yaml-rust2` 0.13.2 — MIT OR Apache-2.0, rust-version 1.85, pure Rust.
- `serde-saphyr` 3.0.0-rc.2 — pre-release; not considered for an accepted increment.
- `serde_norway` 0.9.42 / `serde_yml` 0.0.13 — forks; no clear maintenance advantage.

Metadata obtained with `cargo info <crate>`; dependency trees with `cargo tree` using `saphyr = { version = "0.4.1", default-features = false }`.

## Experiment 1 — parse/serialize with saphyr (Rust)

Inputs: canonical `store.yaml`, `registry.yaml`, `worksets.yaml`; duplicate keys; anchors/merge; quoted scalars; comments; flow mapping; empty/comments-only; non-string keys; block scalars; core scalar forms.

Observed:

| Input | saphyr result |
|---|---|
| Canonical store/registry/worksets mappings | Parsed as mapping; insertion order preserved (`LinkedHashMap`); sequence/member order preserved. |
| `id: a` + `id: b` | `ScanError "duplicated key in mapping"` (rejected). |
| `<<: *b` merge | `<<` remains a literal key whose value is the anchored mapping; anchors are resolved. |
| `id: "a: b"`, `remote: 'yes'` | Correct string values; quotes/escapes handled. |
| Comments and trailing comments | Ignored; values correct. |
| Flow `{version: 1, ...}` | Parsed as the equivalent mapping. |
| Empty or comments-only input | Zero documents (not an error). |
| Non-string keys (`1:`, `true:`) | Preserved as non-string keys. |
| `yes`/`on` | Strings (YAML 1.2 core), matching the upstream parser. |
| `0o17`/`0x1f` | Integers 15/31. |
| `.inf`/`.nan` | Floats (inf/NaN). |
| Block `|`/`>` | Literal/folded strings with expected newlines. |

The saphyr **emitter** was also inspected: it prefixes `---`, omits the trailing newline, and quotes some scalars differently (for example `git@example.com:...`). It is therefore not used; I4 will use a custom canonical emitter.

## Experiment 2 — pinned `yaml@2.8.3` (Node)

The same corpus through `parseDocument`/`toJS`/`stringify`:

| Input | `yaml@2.8.3` result |
|---|---|
| Canonical files | Same mappings/order; stringify emits two-space block style, no `---`, trailing newline. |
| Duplicate keys | `Map keys must be unique` error. |
| Merge `<<` | Left as a literal `<<` key (same as saphyr); anchors resolved. |
| `yes`/`on` | Strings; `0o17`/`0x1f` integers; dates/sexagesimal-like values strings. |
| Quoted/block/comments/flow | Same values. |
| Empty/comments-only | Null document (schema-invalid); saphyr returns zero documents (also schema-invalid). |
| Non-string keys | Non-string keys (schema-invalid). |

Algorithmic quirks observed in the pinned inventory (unicode line terminators, etc.) are outside this YAML comparison and remain covered by existing fixtures.

## Conclusion

`saphyr` is a close parser-behavior match for the pinned `yaml` package on the constructs these three files can contain, without C/FFI or the `unsafe-libyaml` dependency. It is approved for I4 with:

- strict manual schema validation over `YamlOwned` (exactly one document; mapping; `version == 1`; string/number types; unknown keys rejected);
- a custom canonical emitter whose bytes are validated against oracle fixtures;
- the recorded divergence I4-D-03 for malformed-parser **detail text**;
- a fixture/fuzz corpus and `cargo audit`/RustSec check at G-IMPL.

## Raw saphyr output (reproducible evaluator)

The retained `/tmp/opencode/yaml-eval` program (`saphyr = { version = "0.4.1", default-features = false }`) was rerun on 2026-12-04; exact output (`cargo run -q`):

```text
--- duplicate ---
ERR: ScanError { mark: Marker { index: 17, line: 3, col: 0 }, info: "duplicated key in mapping" }
--- merge ---
docs=1
---
base:
  x: 1
other:
  "<<":
    x: 1
  y: 2
--- quoted ---
docs=1
---
version: 1
id: "a: b"
remote: "yes"
--- comments ---
docs=1
---
version: 1
id: a
--- flow ---
docs=1
---
version: 1
stores:
  a:
    backend:
      type: git
      local_path: /tmp/a
--- canonical-registry ---
docs=1
---
version: 1
stores:
  acme:
    backend:
      type: git
      local_path: /tmp/acme
  zed:
    backend:
      type: git
      local_path: /tmp/zed path
```

The leading `---` and the emitter's quoting/trailing-newline behavior are why I4 uses a custom canonical emitter. The duplicate/merge/quoted/flow rows in this file now have a retained saphyr-side observation; the Node side remains the `yaml@2.8.3` evaluator described above. This is still a manual comparison, not an automated differential suite.

## Limits

This experiment is manual and source-assisted, not an automated differential suite. It does not prove all YAML edge cases, parser error text, emitter byte equality, or performance. Those remain G-IMPL evidence obligations. No upstream Oracle build/execution was required for this comparison; the Node parser was installed only in the temporary evaluation directory.
