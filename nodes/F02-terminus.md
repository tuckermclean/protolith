# F02 — terminus

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, G01, F01 | E05, E06, F03, F04, T01 | S |

**Owns:** `src/font/terminus.rs`, the embedded Terminus Font subset (features `font-terminus-*`), and `tools/gen-terminus.py`, the tool that generates its glyph tables from upstream BDF.

## Purpose
`src/font/terminus.rs` (`font::terminus`, compiled when any `font-terminus-*` feature is on; F01 declares it and
re-exports `Terminus`) is a 191-glyph subset of Terminus Font 4.49.1 (© Dimitar Toshkov Zhekov, SIL Open Font
License 1.1, `third_party/terminus-font/`), drawn in any colour:
- `Terminus`, one size and weight: `REGULAR_12` (6 × 12, ascent 10), `REGULAR_16`/`BOLD_16` (8 × 16, ascent 12),
  `REGULAR_20`/`BOLD_20` (10 × 20, ascent 16), `REGULAR_24`/`BOLD_24` (12 × 24, ascent 19) and
  `REGULAR_32`/`BOLD_32` (16 × 32, ascent 26), each a constant that exists only with its own feature
  (`font-terminus-16`, `font-terminus-16-bold`, ...), so a program carries only the bitmaps it names. There is no
  12 px bold: upstream's `ter-u12b.bdf` has the same bitmaps as `ter-u12n.bdf` for all 191 glyphs of the subset
  (the two differ only in six block elements, U+2581 to U+258E).
- Each constant embeds one generated table `src/font/terminus/ter-u<size><n|b>.bin` (out of scope as generated):
  191 glyphs, printable ASCII `0x20..=0x7E` then Latin-1 `0xA0..=0xFF`, each `height` rows of `ceil(width / 8)`
  bytes, most significant bit leftmost, which is the layout G01's `Canvas::fill_mask` draws.
- `cell_width`, `ascent` and `glyph(ch)` (the bitmap of `ch`, or `None` outside ASCII and Latin-1, control
  characters included); as an F01 `Font`, `line_height` is the cell height, every advance is the cell width, and
  `draw_char` draws the glyph through `fill_mask` in `color`, or a hollow box one pixel inside the cell for a
  character outside the subset.
`tools/gen-terminus.py <extracted terminus-font-4.49.1 dir>` writes the nine tables from the upstream BDF files
(whose tarball URL and SHA-256 its docstring gives, to be checked by hand before regenerating; the BDF sources are
not committed). It fails loudly when a glyph is not a full monospaced cell, a bitmap is malformed, a glyph of the
subset is missing, a font's ascent and descent do not add up to its height, or a size's width, height and ascent
differ from the ones `src/font/terminus.rs` hard-codes (its `EXPECTED` table).

## Tests
The unit tests in `src/font/terminus.rs` (`mod tests`, 4 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- font::terminus::`), each run over every table compiled in (all nine under the gate's
`--all-features`); `glyphs_match_upstream_bdf` compares one glyph per table (two, `A` and `é`, at regular 16)
with `BITMAP` lines copied from the upstream 4.49.1 BDF files. No test runs `tools/gen-terminus.py`.
`examples/text` draws the 12, 16, bold 16 and bold 32 px fonts.

## Changes
none: imported

## Gate
- **F02-AC-1** — Every table holds 191 whole glyphs of `height × ceil(width / 8)` bytes; each size's height is twice its width and its ascent is less than its height; the space is blank; `'\u{ff}'` has a glyph and `'\u{7f}'` and `'\u{100}'` have none; no glyph row sets the padding bits past the cell width. *Verify:* `font::terminus::tests::every_table_has_191_whole_glyphs_and_sane_metrics` in `src/font/terminus.rs`.
- **F02-AC-2** — `glyph` indexes ASCII `0x20..=0x7E` from 0 and Latin-1 `0xA0..=0xFF` from 95, and each constant's table, drawn through `draw_char` from the cell's top-left, reproduces the upstream 4.49.1 BDF bitmap of one glyph per table (`W` at 12 px, `A` and `é` at 16, bold `R` at 16, `@` at 20, bold `&` at 20, `ß` at 24, bold `%` at 24, `Q` at 32, bold `g` at 32). *Verify:* `font::terminus::tests::glyphs_match_upstream_bdf` in `src/font/terminus.rs`.
- **F02-AC-3** — A character outside the subset (`'日'`, `'\n'`, `'\u{7f}'`, `'\u{10ffff}'`) draws a one-pixel hollow box one pixel inside the cell, and advances by the cell width. *Verify:* `font::terminus::tests::outside_the_subset_is_a_hollow_box` in `src/font/terminus.rs`.
- **F02-AC-4** — Drawing `"Hi!"` returns the start plus three cell widths, `width` agrees, and glyphs are drawn in the given colour only; drawing glyphs and hollow boxes at `i32::MIN`, `i32::MAX` and partly off the canvas does not panic. *Verify:* `font::terminus::tests::draws_a_line_and_clips_at_any_position` in `src/font/terminus.rs`.
- **F02-AC-5** — `ascent()` is 10, 12, 16, 19 and 26 for the 12, 16, 20, 24 and 32 px sizes. *Verify:* unpinned: the tests check only that the ascent is less than the height.
- **F02-AC-6** — Each constant exists only with its own `font-terminus-*` feature. *Verify:* unpinned: the gate builds with all features; CI builds `--features font-terminus-16` alone, but no test checks what is left out.
- **F02-AC-7** — `tools/gen-terminus.py` writes the nine tables byte for byte from the upstream 4.49.1 BDF files, and refuses a glyph that is not a full cell, a malformed bitmap, a missing glyph, a font whose ascent and descent do not add up to its height, or metrics that differ from `EXPECTED`. *Verify:* unpinned: no test runs the tool, and the BDF sources are not tracked; the tests check one glyph per table (two at regular 16) against upstream.
- **F02-AC-8** — The hollow box is drawn in the given `color`. *Verify:* unpinned: the box test draws in white and checks only which pixels are set, and the clipping test asserts nothing after drawing `'日'`, so a box drawn in any fixed non-zero colour fails no test.

## Risks
- The tables' metrics are written twice: in the `Terminus` constants and in the tool's `EXPECTED`; the tool checks
  its own copy only, so the two must be changed together.
- The hollow box computes `width - 2` and `height - 2` unchecked; every constant is at least 6 × 12, and the fields
  are private, so no `Terminus` with a smaller cell can be built.
- Only one glyph per table (two at regular 16) is checked against upstream; a regenerated table is trusted to the
  tool's checks and to the hand-checked SHA-256 of the upstream tarball.
- SPEC.md says the tables are byte-identical to Stele's. Their bytes differ: Stele stores each row bit-reversed
  (least significant bit leftmost) in Rust constants, so only the glyphs' pixels can match, and no tracked test
  compares them.
