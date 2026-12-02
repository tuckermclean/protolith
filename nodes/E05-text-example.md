# E05 — text-example

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, X02, X05, G01, F01, F02, U01, U02, U05 | none | S |

**Owns:** `examples/text.rs`, bitmap text: Terminus at several sizes, a sprite-sheet font, and a text field.

## Purpose
`examples/text.rs` (the example `text`; Cargo.toml gives it `required-features = ["x11", "ui", "font-terminus-12",
"font-terminus-16", "font-terminus-16-bold", "font-terminus-32-bold"]`, and README.md runs it with those features)
shows F01's and F02's text and U05's field in a 420 × 200 window titled `protolith: text`, not resizable:
- Lines drawn with F02's `Terminus` constants: `BOLD_32`, `BOLD_16`, `REGULAR_16` (ASCII and Latin-1 letters) and
  `REGULAR_12` (with CJK characters, which Terminus draws as hollow boxes).
- A F01 `SheetFont` of 6 × 12 cells whose sheet is drawn at start with `REGULAR_12` on magenta (the colour key,
  `Blit::Key`), with `'?'` as its fallback: it shows the field's text in upper case, so a character outside its
  two-row layout (`É`, `Ö`) shows as `?`.
- A U05 `TextField` at the bottom, focused, holding `Type here: héllo, wörld` (U02's `set_text`), drawn in the
  default `FieldStyle` with `REGULAR_16`; Enter shows `Submitted: <text>` above it (U01's `Response::Submit`).
- Escape (the field's `Response::Cancel`, or the key when the field ignores it) or the close button end the
  program. The window is redrawn whole and presented after each event.

## Tests
No test runs the example. The gate (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`) builds it as a plain
program, as `cargo test` builds every example to check that it compiles, and does not run it;
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example text` builds it alone, as a test harness that holds no
tests. A compile error fails the gate with a compiler error, not a `... FAILED` line.

## Changes
none: imported

## Gate
- **E05-AC-1** — `examples/text.rs` compiles against the crate's public API with all features on. *Verify:* the gate's build of the example `text` in `examples/text.rs` (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example text` builds it alone).
- **E05-AC-2** — The window shows Terminus text at 32 bold, 16 bold, 16 and 12 px, unknown characters as hollow boxes, and the field's text in upper case through the sprite-sheet font, with `?` for characters its sheet lacks. *Verify:* unpinned: no test runs the example.
- **E05-AC-3** — The field takes typing and selection; Enter shows `Submitted: ` and the text; Escape or the close button end the program. *Verify:* unpinned: no test runs the example.

## Risks
- The sheet font's sheet is drawn with Terminus at start, standing in for a skin's BMP; nothing loads one here.
- The example is checked by hand only; CI runs with `RUSTFLAGS=-D warnings`, so a warning in it fails CI's gate run
  but not a local one.
