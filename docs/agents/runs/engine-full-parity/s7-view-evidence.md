# S7 interactive `view` evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S7**.
- Dependency: `crossterm = "=0.29.0"` (MIT, `rust-version 1.63.0`, compatible with the project's Rust 1.100/edition 2024). RustSec advisory database cloned on 2026-12-09 (`rustsec/advisory-db`, shallow) has **no crossterm advisory**; the only crossterm mention is the unmaintained `term` advisory suggesting crossterm as an alternative.
- Decision: I9-D-06 (add crossterm with version/security/MSRV evidence; static fallback if PTY parity fails).

## Behaviour

- On a TTY (and without `--no-color`), `view` enters an alternate screen, hides the cursor, renders the existing dashboard text and supports Up/Down/j/k, PageUp/PageDown, Home/End, q/Esc/Ctrl-C.
- Viewport height follows the terminal rows and clamps the scroll offset; resize events re-render.
- Any TUI error falls back to the static dashboard.
- On exit the alternate screen, cursor and raw mode are restored.
- Non-TTY and `--no-color` keep the deterministic static renderer; no model, network or host call is made.

## Verification

- PTY test `interactive_view_quits_cleanly_on_a_pty` (`script -qec`, input `q`): exit 0, dashboard rendered, no error banner. The test returns early only if `script` is unavailable.
- Existing static/dashboard tests continue to pass (non-TTY path).
- `cargo test`, `clippy -D warnings`, `fmt --check` and `scripts/verify.sh` run after the dependency addition.

## Limits

- The TUI is not byte-identical across terminals; only interaction, exit and restoration are asserted.
- Deep resize/keymatrix fuzzing and Windows ConPTY behaviour are not exercised in this increment; the certified TUI claim is limited to the tested Linux PTY path and the static fallback on other surfaces.
