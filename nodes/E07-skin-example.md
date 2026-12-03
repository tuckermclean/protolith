# E07 — skin-example

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, X02, X05, G01, G02, F01, U01, U03, U04, U07 | none | M |

**Owns:** `examples/skin.rs`, a skinned player face: every widget drawn from sprite sheets, from a built-in skin drawn in code or from an unpacked classic skin directory.

## Purpose
`examples/skin.rs` (the example `skin`; Cargo.toml gives it `required-features = ["x11", "ui", "bmp"]`; README.md
runs it with `cargo run --example skin --features x11,ui,bmp`) shows U07's sprite-sheet skins in a 275 × 116 window
titled `protolith: skin`, not resizable. Nothing plays: a clock runs while "playing".
- A skin is eight sheets in the classic 275 × 116 player layout: main, cbuttons, shufrep, volume, balance, posbar,
  numbers and text. With no argument the example draws them in code (its own art: bevels, icons, a 3 × 5 font,
  seven-segment digits). With a directory as the first argument it loads `MAIN.BMP`, `CBUTTONS.BMP`,
  `SHUFREP.BMP`, `VOLUME.BMP`, `BALANCE.BMP`, `POSBAR.BMP`, `NUMBERS.BMP` and `TEXT.BMP` there, names in any case,
  with G02's `bmp::decode`; a missing or undecodable file ends the program with an error naming it (an unreadable
  one with the bare I/O error). No skin is
  tracked (SPEC.md's principle "Original art only").
- Widgets at the classic places, each drawn with `draw_sprite`: six transport buttons (previous, play, pause,
  stop, next, eject) from cbuttons; repeat and shuffle toggles from shufrep; a volume slider (0 to 100, at 80) over
  28 track frames 15 pixels apart; a balance slider (0 to 100, at 50) over 28 frames counted from the centre; a
  seek bar (0 to 210 seconds, step 5) over one frame of posbar, with its own thumbs.
- A clock (minutes and seconds) drawn with a F01 `SheetFont` cut from numbers (9 × 13 cells) and a status line
  drawn with one cut from text (5 × 6 cells, `' '` as the fallback), clipped to its window (`set_clip`).
- Play starts the clock, one second a second (it stops at 210), and the seek bar follows it unless dragged;
  releasing a drag of the seek bar, or moving it with the wheel or a key, sets the clock; pause toggles; stop and
  previous/next (the track number, never below 1) reset it; the status line says
  `TRACK nn PLAYING`/`PAUSED`/`STOPPED`, `EJECT`, `REPEAT ON`/`OFF`, `SHUFFLE ON`/`OFF`, `VOLUME n`,
  `BALANCE CENTER` or `BALANCE n LEFT`/`RIGHT` (n up to 100), or `SEEK TO n`.
- `d` toggles double size (the face nearest-neighbour scaled, pointer positions divided by the scale); Escape or
  the close button end the program. The face is redrawn whole and presented after each event and clock tick.

## Tests
No test runs the example. The gate (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`) builds it as a plain
program, as `cargo test` builds every example to check that it compiles, and does not run it;
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example skin` builds it alone, as a test harness that holds no
tests. A compile error fails the gate with a compiler error, not a `... FAILED` line. U07's unit tests check the
`draw_sprite` methods the example calls.

## Changes
none: imported

## Gate
- **E07-AC-1** — `examples/skin.rs` compiles against the crate's public API with all features on. *Verify:* the gate's build of the example `skin` in `examples/skin.rs` (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example skin` builds it alone).
- **E07-AC-2** — With no argument the face wears the built-in skin drawn in code; with a directory it wears the eight classic bitmaps found there in any case, and a missing or undecodable one ends the program with an error naming it. *Verify:* unpinned: no test runs the example.
- **E07-AC-3** — Buttons, toggles and sliders draw their sprites for their state; the clock runs while playing and the seek bar follows it unless dragged; releasing a drag of the seek bar, or moving it with the wheel or a key, sets the clock; the status line reports each action. *Verify:* unpinned: no test runs the example.
- **E07-AC-4** — `d` toggles between 1× and 2× size, input still hitting the widgets where they are drawn; Escape or the close button end the program. *Verify:* unpinned: no test runs the example.

## Risks
- The sprite rectangles are the classic layout's, hard-coded; a skin whose sheets are smaller or laid out
  otherwise is drawn partly or wrongly, without an error (U07 does not check rectangles against the sheet).
- The volume and balance thumbs are read from `(0, 422)` and `(15, 422)` of their sheets, as the built-in skin
  draws them; whether a given classic skin has them there is not checked here.
- The example is checked by hand only; CI runs with `RUSTFLAGS=-D warnings`, so a warning in it fails CI's gate run
  but not a local one.
