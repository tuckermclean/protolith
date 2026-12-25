# C01 — pixel

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | C02, C03, C04, C05, E01, E02, E03, E04, E05, E06, E07, F01, F02, G01, P03, P04, R03, T01, U01, U03, U04, U05, U06, U07, X03, X05, X07, X08 | M |

**Owns:** `src/pixel.rs`, the frames, rectangles and pixel-format conversion that both presenters share.

## Purpose
`src/pixel.rs` holds the types every backend uses (re-exported at the crate root by C02):
- `Rect`, an integer rectangle (`i32` origin, `u32` size) with `intersect`, `union` and `contains`, computed in
  64 bits so no edge overflows;
- `Frame`, a borrowed image in one of two source layouts (`Pixels::Xrgb8888`, `0x00RRGGBB` words with an optional
  row stride, or `Pixels::Rgba8`, `[R, G, B, A]` bytes), validated at construction (`FrameError { needed, got }`)
  so every later read is in bounds;
- `PixelFormat`, a destination layout (channel masks, 1–4 bytes per pixel, `ByteOrder`), built from masks with
  `PixelFormat::new` (`PixelFormatError` when they are unusable) or taken from the constants `XRGB8888` and
  `RGB565`. It packs, unpacks, quantizes, loads and stores pixels, and `convert` turns an area of a frame into
  the destination's bytes. Narrow channels keep their top bits (no dithering); wide channels replicate.
  `XRGB8888` has a fast path in `convert`.
Conversion is a pure function of a frame and a format, tested here with no display involved.

## Tests
The unit tests in `src/pixel.rs` (`mod tests`, 24 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib
-- pixel::`). The framebuffer tests (`tests/fbdev.rs`, C03) and the X11 tests also go through `convert`.

## Changes
none: imported

## Gate
- **C01-AC-1** — `Rect::intersect` returns the overlap of two rectangles, and an empty rectangle when they are disjoint or only touch at an edge. *Verify:* `pixel::tests::intersect_overlapping_and_disjoint` in `src/pixel.rs`.
- **C01-AC-2** — `Rect::union` returns the smallest rectangle covering both, and an empty rectangle on either side contributes nothing (the other is returned as it is). *Verify:* `pixel::tests::union_covers_both_and_ignores_empty` in `src/pixel.rs`.
- **C01-AC-3** — `Rect::contains` is half-open: the left and top edges are inside, the right and bottom edges outside. *Verify:* `pixel::tests::contains_is_half_open` in `src/pixel.rs`.
- **C01-AC-4** — `intersect` and `union` do not panic on rectangles at the far ends of `i32` and `u32`, and `contains` reports the origin of such a rectangle as inside it. *Verify:* `pixel::tests::intersect_survives_extreme_coordinates` in `src/pixel.rs`.
- **C01-AC-5** — `Frame::xrgb`, `Frame::xrgb_with_stride` and `Frame::rgba8` refuse a buffer shorter than the dimensions need, `Frame::xrgb`'s `FrameError { needed, got }` giving both pixel counts, and `xrgb_with_stride` refuses a stride narrower than the width. *Verify:* `pixel::tests::frame_rejects_short_buffers` in `src/pixel.rs`.
- **C01-AC-6** — The last row of a strided frame need not be padded out: `(height − 1) × stride + width` pixels suffice, and one fewer is refused. *Verify:* `pixel::tests::frame_last_row_need_not_be_padded` in `src/pixel.rs`.
- **C01-AC-7** — A zero-sized frame over an empty buffer is valid, its bounds are empty, and `Frame::get(0, 0)` on it returns `None`. *Verify:* `pixel::tests::frame_zero_size_is_fine_and_empty` in `src/pixel.rs`.
- **C01-AC-8** — A `u32::MAX` × `u32::MAX` frame over a four-element buffer is refused by `Frame::xrgb` and `Frame::rgba8` without a panic (the RGBA byte count overflows `usize` and is refused, not computed with a panicking multiply). *Verify:* `pixel::tests::frame_huge_dimensions_do_not_overflow` in `src/pixel.rs`.
- **C01-AC-9** — On a 32-bit target (the i486 build), a frame whose pixel count overflows `usize` is refused rather than wrapped, for `Frame::xrgb` and `Frame::xrgb_with_stride` too. *Verify:* unpinned: the tests run on 64-bit hosts, where a `u32` × `u32` pixel count does not overflow `usize`.
- **C01-AC-10** — `Frame::get` returns `0x00RRGGBB`: the top byte of an `Xrgb8888` word is ignored, and an `Rgba8` pixel reads R, G, B in that order. *Verify:* `pixel::tests::frame_get_reads_both_layouts` in `src/pixel.rs`.
- **C01-AC-11** — `PixelFormat::new` refuses a pixel size above 4 bytes (`PixelFormatError::BytesPerPixel`), a zero or non-contiguous mask (`Mask`), and a mask that does not fit the pixel or overlaps another (`Layout`). *Verify:* `pixel::tests::rejects_bad_formats` in `src/pixel.rs`.
- **C01-AC-12** — The constants `PixelFormat::XRGB8888` and `PixelFormat::RGB565` equal the formats `new` builds from their masks (`0xff0000/0xff00/0xff`, 4 bytes; `0xf800/0x07e0/0x1f`, 2 bytes; both little-endian). *Verify:* `pixel::tests::constants_match_their_masks` in `src/pixel.rs`.
- **C01-AC-13** — Packing into channels narrower than 8 bits keeps the top bits (truncates, no rounding): in RGB565 white is `0xffff`, the primaries fill their masks, and `0x070307` packs to 0. *Verify:* `pixel::tests::pack_rgb565_truncates` in `src/pixel.rs`.
- **C01-AC-14** — A one-byte TrueColor format with masks red `0x07`, green `0x38`, blue `0xc0` (Xvfb's 8-bit visual) packs each primary into its own mask and white into `0xff`. *Verify:* `pixel::tests::pack_bgr233_eight_bit_truecolor` in `src/pixel.rs`.
- **C01-AC-15** — Channels wider than 8 bits replicate the 8-bit value, so white packs to all ones (`0x3fffffff` at 10 bits a channel) and 8 → 10 → 8 bits is lossless. *Verify:* `pixel::tests::wide_channels_replicate_so_white_stays_white` in `src/pixel.rs`.
- **C01-AC-16** — `unpack` expands narrow channels by bit replication, so `quantize` keeps black, white and the three primaries unchanged in XRGB8888, RGB565, RGB555, the one-byte format and a 3-byte MSB-first format with red in the low byte. *Verify:* `pixel::tests::unpack_inverts_pack_at_full_and_zero` in `src/pixel.rs`.
- **C01-AC-17** — `quantize` is idempotent: quantizing a quantized grey changes nothing, for all 256 grey levels in RGB565 and the one-byte format. *Verify:* `pixel::tests::quantize_is_idempotent_for_every_channel_value` in `src/pixel.rs`.
- **C01-AC-18** — Storing and `load` follow the byte order (LSB-first puts the low byte first, MSB-first the high byte first), and `load` from fewer bytes than a pixel returns `None`. *Verify:* `pixel::tests::store_and_load_respect_byte_order` in `src/pixel.rs`.
- **C01-AC-19** — `convert` of an `Xrgb8888` frame to `XRGB8888` writes `[B, G, R, 0]` per pixel, the source's top byte cleared, and returns the converted area. *Verify:* `pixel::tests::convert_xrgb_fast_path_is_bgrx` in `src/pixel.rs`.
- **C01-AC-20** — `convert` of an `Rgba8` frame to RGB565 writes the little-endian packed value of its R, G, B, the alpha ignored. *Verify:* `pixel::tests::convert_rgba8_to_rgb565_little_endian` in `src/pixel.rs`.
- **C01-AC-21** — `convert` clears `out` first and pads each row from its pixels' end to `dst_stride` with zeros. *Verify:* `pixel::tests::convert_pads_rows_to_stride_with_zeros` in `src/pixel.rs`.
- **C01-AC-22** — `convert` takes a sub-rectangle of a frame whose row stride is wider than its width, reading each row at the source stride. *Verify:* `pixel::tests::convert_sub_rect_with_source_stride` in `src/pixel.rs`.
- **C01-AC-23** — `convert` clips the area to the frame and returns the clipped area; an area wholly outside the frame converts nothing and leaves `out` empty. *Verify:* `pixel::tests::convert_clips_to_the_frame` in `src/pixel.rs`.
- **C01-AC-24** — A `dst_stride` narrower than one converted row converts nothing: `convert` returns an empty area and leaves `out` empty. *Verify:* `pixel::tests::convert_with_too_narrow_stride_converts_nothing` in `src/pixel.rs`.
- **C01-AC-25** — `XRGB8888`'s fast path and the generic path (taken for an `Rgba8` source) produce the same bytes for the same colours. *Verify:* `pixel::tests::fast_and_generic_paths_agree` in `src/pixel.rs`.
- **C01-AC-26** — `Frame::rgba8`'s `FrameError` counts bytes: for a short buffer, `needed` is 4 × width × height and `got` is the buffer's length. *Verify:* unpinned: the test checks only that a short RGBA buffer is refused, not the error's counts.
- **C01-AC-27** — `Frame::get` returns `None` for any point of a non-empty frame with `x ≥ width` or `y ≥ height`. *Verify:* unpinned: only a zero-sized frame's `(0, 0)` is tested, so dropping either the `x` or the `y` bound check fails no test.
- **C01-AC-28** — `Frame::get` ignores an `Rgba8` pixel's alpha byte. *Verify:* unpinned: the test reads only a pixel whose alpha is 0, so a `get` that put alpha in the top byte passes it.
- **C01-AC-29** — `PixelFormat::new` refuses a pixel size of 0 bytes with `PixelFormatError::BytesPerPixel(0)`. *Verify:* unpinned: no test builds a 0-byte format; without the lower bound it is still refused, but as `Layout` or `Mask`.

## Risks
- `src/pixel.rs` is a private module; its public items reach users only through the crate root's re-exports (C02).
  `Frame::stride` is `pub(crate)` and exists only with the `canvas` feature.
- The 32-bit overflow paths (C01-AC-9) matter on the i486 target, but the gate runs only on 64-bit hosts, where a `u32` × `u32` pixel count cannot overflow `usize`, so those paths never run there.
- `convert`'s output is checked here against hand-computed bytes for a few formats; the X11 backend derives its
  formats from the server's visual (`src/x11/proto/setup.rs`, x11-proto area), where other masks and byte orders occur.
