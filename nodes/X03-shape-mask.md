# X03 — shape-mask

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01 | E02, T01, X05 | S |

**Owns:** `src/x11/shape.rs`, the conversion of a bitmap mask into the rectangle list the SHAPE extension takes.

## Purpose
`src/x11/shape.rs` (`x11::shape`) has one function, `rects_from_mask(width, height, is_set)`, which covers the set
pixels of a `width × height` mask with C01's `Rect`s for `Connection::set_shape` (X05): each row is split into
runs of set pixels, and consecutive rows with identical runs merge into taller rectangles. The result covers
exactly the set pixels, never overlaps, and is in Y-then-X order. Skinned players describe their window outline
this way.

## Tests
The unit tests in `src/x11/shape.rs` (`mod tests`, 5 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features
--lib -- x11::shape::`) check the rectangles of small masks and that larger ones are covered exactly once,
pixel by pixel. The doc example (a plus sign) runs with `cargo test --all-features --doc`. `shape_reaches_the_server`
in `tests/xvfb.rs` (X05) sets such a list as a real window's shape.

## Changes
none: imported

## Gate
- **X03-AC-1** — A mask with every pixel set (275 × 116) is one rectangle of its size. *Verify:* `x11::shape::tests::full_mask_is_one_rect` in `src/x11/shape.rs`.
- **X03-AC-2** — A mask with no pixel set, and a 0 × 0 mask, give no rectangles. *Verify:* `x11::shape::tests::empty_mask_is_no_rects` in `src/x11/shape.rs`.
- **X03-AC-3** — A 6 × 4 rectangle with its corner pixels cut gives `(1,0) 4×1`, `(0,1) 6×2` and `(1,3) 4×1`, in that order: the two identical middle rows merge, the rows with other runs do not. *Verify:* `x11::shape::tests::rounded_corners_merge_the_middle` in `src/x11/shape.rs`.
- **X03-AC-4** — For a 37 × 29 ellipse every pixel is covered once if set and never if not, with fewer rectangles than twice its height. *Verify:* `x11::shape::tests::cover_is_exact_and_disjoint_for_a_circle` in `src/x11/shape.rs`.
- **X03-AC-5** — For a 50 × 40 mask of pseudo-random pixels every pixel is covered once if set and never if not. *Verify:* `x11::shape::tests::ragged_noise_is_covered_exactly` in `src/x11/shape.rs`.

## Risks
- Rows merge only when all their runs match the previous row's, so a mask whose runs shift by a pixel from row to
  row (a diagonal edge) gives about one rectangle per run per row; nothing searches for a smaller cover.
- The rectangles are `Rect`s in `i32`/`u32`; P04's SHAPE encoder clamps them to the 16-bit wire range.
