# F01 — font

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, G01 | E05, E06, E07, F02, F04, T01, U03, U05, U06 | S |

**Owns:** `src/font/mod.rs`, bitmap text on a canvas (feature `font`): the `Font` trait and `SheetFont`, glyphs cut from a sprite sheet.

## Purpose
`src/font/mod.rs` (`font`, compiled with the `font` feature, which implies `canvas`; C02's `src/lib.rs` declares it)
draws one line of text onto a G01 `Canvas`, with its top-left at a given point: no layout, wrapping or shaping,
and every glyph of a font one cell wide.
- `Font`, the trait: `line_height`, `advance(ch)` and `draw_char(canvas, ch, x, y, color)` (which returns the
  advance), with two provided methods: `draw(canvas, text, x, y, color)` draws `text` char by char on one line and
  returns the pen after the last one, saturating at `i32::MAX`; `width(text)` sums the advances, saturating at
  `u32::MAX`.
- `SheetFont`, a font cut from an image of fixed-size cells (a skin's `text.bmp` arrangement): `new(sheet,
  cell_width, cell_height, layout)` names the cells by the lines of `layout`, one line per row of cells, left to
  right; a character named twice keeps its first cell. `with_fallback(ch)` draws characters missing from the
  layout as `ch`'s cell (nothing, when `ch` is not in the layout either); `with_blit(mode)` combines cells with the
  canvas per G01's `Blit` (default `Blit::Copy`); `sheet()` gives the sheet back. Its glyphs keep the sheet's own
  colours: `color` is unused. Cell positions are computed in 64 bits and clamped to `i32::MAX`.
- It declares the submodule `terminus` (F02) and re-exports `Terminus` as `font::Terminus` when at least one
  `font-terminus-*` feature is on.
The widgets of `src/ui/` draw their text through `Font`, and lists and text fields can be skinned with a
`SheetFont`; `examples/text` uses both kinds, `examples/skin` only `SheetFont` and `examples/widgets` only
`Terminus`.

## Tests
The unit tests in `src/font/mod.rs` (`mod tests`, 6 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features
--lib -- font::tests::`), over a 6 × 4 sheet of 2 × 2 cells whose colours encode their row and column. The module's
doc example (a 3 × 5-cell digit sheet drawing "1020") runs as the doc test `src/font/mod.rs - font (line 20)`
(`cargo test --all-features --doc -- src/font/mod.rs`). F02's tests exercise `Font`'s provided methods through
`Terminus`.

## Changes
none: imported

## Gate
- **F01-AC-1** — `SheetFont::new` names the cells row by row from the lines of `layout`, left to right, and `draw` puts each character's cell one cell after the last, returning the pen after the last one. *Verify:* `font::tests::layout_lines_are_rows` in `src/font/mod.rs`.
- **F01-AC-2** — A character named twice in the layout draws its first cell; a character missing from the layout, with no fallback, leaves its cell's pixels untouched and still advances the pen by a cell. *Verify:* `font::tests::first_occurrence_wins_and_unknowns_leave_a_gap` in `src/font/mod.rs`.
- **F01-AC-3** — `with_fallback(ch)` draws every character missing from the layout (a non-Latin character, and `'\n'`, which starts no new line) as `ch`'s cell; a fallback character that is not in the layout draws nothing. *Verify:* `font::tests::fallback_draws_for_unknowns` in `src/font/mod.rs`.
- **F01-AC-4** — `with_blit(Blit::Key(colour))` lets the canvas show through where a cell has that colour. *Verify:* `font::tests::blit_mode_applies_to_glyphs` in `src/font/mod.rs`.
- **F01-AC-5** — For 2 × 2 cells, `line_height` and `advance` (for any character) are 2; `width` counts characters, not bytes (`"héllo"` is 5 cells), and is 0 for `""`; `draw` returns the pen from a negative start and saturates it at `i32::MAX`. *Verify:* `font::tests::measures_and_returns_the_pen` in `src/font/mod.rs`.
- **F01-AC-6** — A `u32::MAX` × `u32::MAX` cell size with a two-row layout, drawn at `i32::MIN`, does not panic (cell positions do not overflow), and `width` saturates at `u32::MAX`. *Verify:* `font::tests::huge_cells_and_layouts_do_not_overflow` in `src/font/mod.rs`.
- **F01-AC-7** — The module's example: a 3 × 5-cell sheet with layout `"01\n2"` draws `"1020"` from `x = 2`, returns `14`, and puts the second glyph (`'0'`, the sheet's filled first cell) at `x = 5`. *Verify:* the doc test `src/font/mod.rs - font (line 20)` in `src/font/mod.rs`.
- **F01-AC-8** — `SheetFont` draws its glyphs in the sheet's own colours whatever `color` is given. *Verify:* unpinned: every test passes colour 0, so a `draw_char` that uses a non-zero `color` fails no test.
- **F01-AC-9** — A cell position past `i32::MAX` is clamped to `i32::MAX`, not wrapped. *Verify:* unpinned: the huge-layout test only checks that nothing panics, so a position that wraps to a negative value fails no test.
- **F01-AC-10** — `sheet()` returns the sheet the font was built over. *Verify:* unpinned: no test calls it.
- **F01-AC-11** — `Terminus` is declared and re-exported only when at least one `font-terminus-*` feature is on, so `--features font` builds without it. *Verify:* unpinned: the gate builds with all features; CI's `--features font` build compiles without them but is not a test.
- **F01-AC-12** — With cells that are not square, a cell is cut `cell_width` wide and `cell_height` high at (column × `cell_width`, row × `cell_height`), `line_height` is `cell_height`, and `advance` is `cell_width`. *Verify:* unpinned: the unit tests use only square cells, and the doc test's 3 × 5 cells check only the returned pen and one pixel of the first cell, so swapping width and height in the cell positions, in `line_height` or in `advance` fails no test.

## Risks
- Every glyph is one cell wide: there is no proportional advance, kerning or layout, and `'\n'` is drawn as a
  character (the fallback cell, or nothing), not a line break.
- A character's cell is found by a linear search of the layout on every draw.
- The feature list of the `cfg(any(...))` around `terminus` repeats `Cargo.toml`'s `font-terminus-*` features (the
  project area's); a new size there needs a line here too.
