# G01 — canvas

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01 | E04, E05, E06, E07, F01, F02, F04, G02, G03, T01, U01, U03, U04, U05, U06, U07 | M |

**Owns:** `src/canvas/mod.rs`, the software canvas (feature `canvas`): an owned `0x00RRGGBB` image with a clip rectangle, fills, alpha blending and blits.

## Purpose
`src/canvas/mod.rs` (`canvas`, compiled with the `canvas` feature; C02's `src/lib.rs` declares it) is where a
program draws a window's contents before presenting them:
- `Canvas`, an owned `width × height` buffer of `0x00RRGGBB` words with a clip rectangle that is always inside
  its bounds. It is built black (`new`), over a `Vec<u32>` (`from_pixels`, refused with C01's `FrameError` when
  too short, extra pixels dropped) or as a copy of any C01 `Frame` (`from_frame`, alpha dropped). It reads back
  as pixels, a pixel (`get`) or a `Frame` (`frame()`), so it can be presented or blitted from.
- Drawing, every operation clipped to the canvas and its clip rectangle and total over any `Rect`: `put`,
  `fill`, `fill_rect`, `blend_rect` (a colour at an opacity), `fill_mask` (a 1-bit mask, rows of
  `ceil(width / 8)` bytes, most significant bit leftmost: the BDF/PSF glyph layout the `font` feature draws
  with), `blit` (a copy of an area of a frame) and `blit_with`, which scales nearest-neighbour from a `from`
  area to a `to` area and combines per `Blit`: `Copy`, `Key(colour)` (sprite transparency) or `Alpha` (the
  source's RGBA alpha; an XRGB source is opaque).
- Blending is straight-alpha source-over per channel, rounded exactly (`div255`), so alpha 255 is the source
  and alpha 0 the destination, bit for bit.
The `bmp` feature adds the submodule `canvas::bmp` (G02), declared here. The `font` and `ui` features draw onto
a `Canvas`.

## Tests
The unit tests in `src/canvas/mod.rs` (`mod tests`, 20 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- canvas::tests::`). The module's doc example (a two-sprite sheet blitted, then doubled)
runs as the doc test `src/canvas/mod.rs - canvas (line 11)` (`cargo test --all-features --doc -- src/canvas/mod.rs`). The
`font` and `ui` tests draw on canvases, and `tests/xvfb.rs` (X05) presents a drawn canvas to a real server.

## Changes
none: imported

## Gate
- **G01-AC-1** — `Canvas::new(w, h)` is black and `w × h`, its clip is its bounds, `get` reads a pixel inside it and returns `None` at `x = width`, its `frame()` has the canvas's bounds, and a canvas 0 pixels wide holds no pixels. *Verify:* `canvas::tests::new_is_black_and_sized` in `src/canvas/mod.rs`.
- **G01-AC-2** — `Canvas::from_pixels` refuses fewer than `width × height` pixels with `FrameError { needed, got }` (6 and 5 for a 3 × 2 canvas over 5 pixels), and drops the pixels past `width × height`. *Verify:* `canvas::tests::from_pixels_checks_length` in `src/canvas/mod.rs`.
- **G01-AC-3** — `Canvas::from_frame` copies a frame: an `Rgba8` frame's alpha is dropped, and a strided `Xrgb8888` frame is read at its stride with each word's top byte cleared. *Verify:* `canvas::tests::from_frame_copies_and_drops_alpha` in `src/canvas/mod.rs`.
- **G01-AC-4** — `fill_rect` fills exactly the part of the rectangle inside the canvas, with the colour's top byte cleared. *Verify:* `canvas::tests::fill_rect_clips_to_canvas` in `src/canvas/mod.rs`.
- **G01-AC-5** — `fill_rect`, `blend_rect`, `set_clip`, `reset_clip`, `blit` and `blit_with` in every mode do not panic for rectangles at the far ends of `i32` and `u32`, given as the source area, the destination or both. *Verify:* `canvas::tests::extreme_rects_do_not_panic` in `src/canvas/mod.rs`.
- **G01-AC-6** — `set_clip` intersects the rectangle with the canvas; with a clip set, `fill`, `fill_rect`, `blend_rect`, `put`, `blit` and a scaled `Blit::Alpha` `blit_with` leave every pixel outside the clip unchanged; `reset_clip` makes the clip the canvas's bounds again. *Verify:* `canvas::tests::clip_restricts_every_operation` in `src/canvas/mod.rs`.
- **G01-AC-7** — Blending divides by 255 rounded to nearest: `div255(x)` equals `round(x / 255)` for every `x` up to 255 × 255. *Verify:* `canvas::tests::div255_rounds_exactly` in `src/canvas/mod.rs`.
- **G01-AC-8** — Blending at alpha 255 gives the source and at alpha 0 the destination, each with its top byte cleared; white over black at 128 is `0x808080` and black over white `0x7f7f7f`; each channel blends on its own (`0xff0000` over `0x0000ff` at 51 is `0x3300cc`). *Verify:* `canvas::tests::blend_endpoints_and_midpoint` in `src/canvas/mod.rs`.
- **G01-AC-9** — `blend_rect` blends the colour over the canvas at the given alpha inside the rectangle and leaves the pixels outside it unchanged. *Verify:* `canvas::tests::blend_rect_blends` in `src/canvas/mod.rs`.
- **G01-AC-10** — `blit` copies a sub-rectangle of a source whose stride is wider than its width, reading each row at the source's stride and never its padding. *Verify:* `canvas::tests::blit_copies_a_sub_rect_from_a_strided_source` in `src/canvas/mod.rs`.
- **G01-AC-11** — A `blit` whose area starts above and left of the source, drawn partly off the canvas, draws the rest at its offset: the rows of the area outside the source and the parts off the canvas leave the canvas unchanged. *Verify:* `canvas::tests::blit_partly_outside_source_and_canvas` in `src/canvas/mod.rs`.
- **G01-AC-12** — An unscaled `blit_with` in `Copy` or `Key` mode matches the per-pixel definition over 3000 random clips, source areas (partly outside the source) and positions: a canvas pixel changes exactly when its source position is inside the area, inside the source and on the clip, and (for `Key`) the source pixel is not the key colour. *Verify:* `canvas::tests::unscaled_blit_matches_reference` in `src/canvas/mod.rs`.
- **G01-AC-13** — `fill_mask` reads rows of `ceil(width / 8)` bytes, most significant bit leftmost, across byte boundaries, ignoring the unused low bits of each row's last byte. *Verify:* `canvas::tests::fill_mask_is_msb_first_and_multi_byte` in `src/canvas/mod.rs`.
- **G01-AC-14** — `fill_mask` respects the clip and the canvas's edges; a mask shorter than its rows draws only the rows it has; an empty mask and a mask 0 pixels wide draw nothing; a `u32::MAX`-sized mask at `i32::MIN` does not panic. *Verify:* `canvas::tests::fill_mask_clips_and_tolerates_short_masks` in `src/canvas/mod.rs`.
- **G01-AC-15** — `Blit::Key` skips exactly the source pixels equal to the key's low 24 bits (the key's top byte ignored); a colour one bit away from the key is drawn. *Verify:* `canvas::tests::color_key_skips_only_the_key` in `src/canvas/mod.rs`.
- **G01-AC-16** — `Blit::Alpha` blends an `Rgba8` source by its alpha (0 keeps the canvas, 51 blends, 255 replaces), treats an `Xrgb8888` source as opaque, and `Blit::Copy` ignores alpha. *Verify:* `canvas::tests::alpha_blit_uses_rgba_alpha_and_treats_xrgb_as_opaque` in `src/canvas/mod.rs`.
- **G01-AC-17** — Scaling up by two repeats each source pixel as a 2 × 2 block (the mapping rounds down). *Verify:* `canvas::tests::scaled_up_by_two_repeats_each_pixel` in `src/canvas/mod.rs`.
- **G01-AC-18** — Scaling down by two takes the first pixel of each 2 × 2 block (even rows and columns). *Verify:* `canvas::tests::scaled_down_by_two_takes_every_other_pixel` in `src/canvas/mod.rs`.
- **G01-AC-19** — A scaled destination cut off by the canvas's left edge keeps its mapping from the destination's own origin, not from the first visible column. *Verify:* `canvas::tests::scaled_blit_clipped_on_the_left_keeps_its_mapping` in `src/canvas/mod.rs`.
- **G01-AC-20** — The scale mapping does not overflow: for a `u32::MAX`-wide destination at `i32::MIN`, the canvas, 2³¹ pixels into it, shows the second half of the source. *Verify:* `canvas::tests::huge_scaled_destination_is_bounded_by_the_canvas` in `src/canvas/mod.rs`.
- **G01-AC-21** — `put(x, y, colour)` sets the pixel at `(x, y)` inside the clip. *Verify:* unpinned: the tests only check that `put` leaves the pixels outside the clip alone, so a `put` that draws nothing fails no test.
- **G01-AC-22** — `get` returns `None` for `y ≥ height`. *Verify:* unpinned: only `x = width` is tested; a `get` without the `y` check fails no test.
- **G01-AC-23** — `fill_mask` writes the colour with its top byte cleared. *Verify:* unpinned: the one test whose colour has a top byte (`0xffab_cdef`) reads the pixels through `get`, which clears that byte itself, so a `fill_mask` that keeps it fails no test.
- **G01-AC-24** — On a 32-bit target, `Canvas::new` panics ("canvas size overflows usize") when `width × height` does not fit `usize`, like any oversized allocation. *Verify:* unpinned: the tests run on 64-bit hosts, where a `u32` × `u32` count fits.

## Risks
- `pixels_mut` writes are not clipped and may set a word's top byte; `get` clears it, and `frame()` presents the
  words as `Xrgb8888`, whose top byte C01's conversion ignores.
- The canvas reads a strided frame through C01's `Frame::stride`, which is `pub(crate)` and exists only with the
  `canvas` feature.
- Scaling is nearest-neighbour only, with no filtering; `Blit::Alpha` is straight (not premultiplied) alpha.
- Every operation is total over any `Rect`, but `Canvas::new` (and `from_frame`, through it) allocates
  `width × height` words with no limit of its own.
- Part B of issue #1 (SPEC.md's OD2) names a new `canvas::IndexedImage` that would be added to the `canvas` module.
