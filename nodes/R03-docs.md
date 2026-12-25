# R03 — docs

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, X02, X05, R01 | C04, C05, G03, R04, X06, X07, X08 | S |

**Owns:** `README.md`, what the crate is, does and does not do, how it is built, tested and run; `CHANGELOG.md`,
the changes of the unreleased 0.1.0; and `CLAUDE.md`, a pointer to `AGENTS.md`.

## Purpose
- `README.md` says what protolith is (pixels in an X11 window or on the Linux console framebuffer, keyboard and
  mouse back; no dependencies, no `unsafe`), opens with a Rust example (a 256 × 256 gradient window titled
  `gradient`, ended by Escape or the close button), and then has the sections "What it does" (a table: connect,
  draw, windows, window managers, input, canvas, text, widgets, framebuffer, escape hatches), "What it doesn't"
  (the scope's exclusions, as `SPEC.md` lists them), "How it is built" (the `Connection` / `Client` / `proto` /
  `PixelFormat` layers), "Testing" (the gate with and without `PROTOLITH_REQUIRE_XVFB=1`, the four test tiers),
  "Examples" (a `cargo run --example` line for each of the seven examples, with the features each needs),
  "Minimum Rust" (1.75), "Origin" (Stele's backends) and "License" (MIT or Apache-2.0; the Terminus subset under
  OFL-1.1, see `third_party/terminus-font/`).
- C02's `src/lib.rs` includes `README.md` as the doc comment of `ReadmeDoctests` (under `doctest` with `x11`),
  so the README's Rust example is compiled, not run (`no_run`), as a doc test.
- `CHANGELOG.md` has one version, `0.1.0 — unreleased`: the crate extracted from Stele's X11 and framebuffer
  backends, and what it added compared with them (connection, protocol correctness, pixels, windows, input,
  canvas, text, widgets, skins, window-manager support, fbdev), with the measured sizes of the opt-in features.
- `CLAUDE.md` sends the reader to `AGENTS.md` and holds no rules of its own, "so guidance can't drift between two
  places".

## Tests
The README's Rust example is the doc test `src/lib.rs - ReadmeDoctests (line 79)`, compiled by the gate
(`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`, or alone with `... --doc`). A README example that no longer
compiles prints `test src/lib.rs - ReadmeDoctests (line 79) - compile ... FAILED`. Nothing else in these files is
read by a test; principle 5 of `SPEC.md` asks that their claims be things a test checks, which the tests of the
nodes they describe do.

## Changes
none: imported

## Gate
- **R03-AC-1** — The README's Rust example (open a connection, create a window, present a gradient frame, return on Escape or a close request) compiles against the crate's public API. *Verify:* the doc test `src/lib.rs - ReadmeDoctests (line 79)`, generated from `src/lib.rs`.
- **R03-AC-2** — The README's "Examples" commands give each example the features its `required-features` in `Cargo.toml` asks for (with the default `x11` and `fbdev`). *Verify:* unpinned: no test runs the commands.
- **R03-AC-3** — The README's "What it does", "What it doesn't", "How it is built" and "Testing" sections, and the CHANGELOG's entries, describe the crate as built. *Verify:* unpinned: no test reads them; their claims are tested, if at all, by the tests of the nodes that own the code.
- **R03-AC-4** — `CLAUDE.md` points to `AGENTS.md` and holds no rules of its own. *Verify:* unpinned: no test reads it.

## Risks
- The doc test's name carries a line number (`line 79`) that moves when the README's example or `src/lib.rs`
  above it moves; a `known_red` entry or a red target naming it must use the name of the run in question.
- `CLAUDE.md` describes `AGENTS.md` as holding "the agreed roadmap (the UI layer is next, with one open question to
  put to the user)": stale, since `AGENTS.md` now points to `SPEC.md` for the roadmap and `SPEC.md`'s State lists
  the UI layer as done.
- `CHANGELOG.md` prices the BMP decoder at "+5.7 KB more"; `SPEC.md`'s State says "+5.1 KB". Which figure is
  current is not shown here.
- The README's "every byte it sends or parses is covered by a test" and the CHANGELOG's sizes are not checked by
  any test of their own; they hold only as far as the described nodes' tests and the size reports do.
