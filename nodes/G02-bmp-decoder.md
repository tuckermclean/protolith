# G02 — bmp-decoder

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | G01 | E04, E07, G03, T01 | M |

**Owns:** `src/canvas/bmp.rs`, the Windows/OS/2 BMP decoder (feature `bmp`) that turns a skin's sprite sheet into a canvas.

## Purpose
`src/canvas/bmp.rs` (`canvas::bmp`, compiled with the `bmp` feature, which implies `canvas`) has one function,
`decode(bytes) -> Result<Canvas, BmpError>`, which turns a BMP file into a G01 `Canvas` of `0x00RRGGBB` pixels:
- headers: Windows `BITMAPINFOHEADER` (40 bytes) and any longer one (V4, V5, OS/2 2.x 64-byte) read as it,
  and OS/2 1.x `BITMAPCOREHEADER` (12 bytes, 16-bit dimensions, 3-byte palette entries);
- pixels: 1, 4 and 8 bits through a palette (an index past it is black), 16 bits as 5-5-5, 24 and 32 bits as
  B, G, R (the fourth byte ignored); rows padded to 4 bytes, bottom-up, or top-down for a negative height;
- `BI_RLE8` and `BI_RLE4` (runs, literals, end of line, end of bitmap, deltas; never-written pixels stay
  black), which most classic skins use;
- `BmpError`: `NotBmp`, `Truncated`, `Invalid(what)` (an impossible header) and `Unsupported(what)` (bit
  fields, embedded JPEG/PNG, other depths and header sizes), with `Display` and `std::error::Error`.
The decoder is total over hostile input: any bytes give a canvas or an error, never a panic. An uncompressed
image is checked against the file's length, in 64-bit arithmetic, before its canvas is allocated; an RLE
image, which a few bytes can make large, is limited to 16 megapixels.

## Tests
The unit tests in `src/canvas/bmp.rs` (`mod tests`, 19 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- canvas::bmp::`), whose files are built field by field by the helper `bmp(...)`, all but
the OS/2 core-header file, which is built by hand. The module's doc example (a 1 × 1 24-bit file) runs as the doc
test `src/canvas/bmp.rs - canvas::bmp (line 18)` (`cargo test --all-features --doc -- canvas::bmp`). The example
`canvas` decodes a BMP file named on its command line, and `skin` the BMP files of a skin directory named on its;
no test decodes a real skin.

## Changes
none: imported

## Gate
- **G02-AC-1** — A 24-bit image reads each pixel as B, G, R bytes, with rows padded to 4 bytes, bottom row first for a positive height. *Verify:* `canvas::bmp::tests::rgb24_bottom_up_with_row_padding` in `src/canvas/bmp.rs`.
- **G02-AC-2** — A negative height reads the rows top row first. *Verify:* `canvas::bmp::tests::negative_height_is_top_down` in `src/canvas/bmp.rs`.
- **G02-AC-3** — The last row need not carry its padding; a file one byte short of the last row's pixels is `Truncated`. *Verify:* `canvas::bmp::tests::last_row_padding_may_be_missing` in `src/canvas/bmp.rs`.
- **G02-AC-4** — A 32-bit image reads B, G, R and ignores the fourth byte. *Verify:* `canvas::bmp::tests::rgb32_ignores_the_fourth_byte` in `src/canvas/bmp.rs`.
- **G02-AC-5** — A 16-bit image is 5-5-5 with the top bit unused, each 5-bit channel widened by replicating its top bits (`0x7fff` is white, `0x0001` is blue `0x08`). *Verify:* `canvas::bmp::tests::rgb16_is_555_with_bit_replication` in `src/canvas/bmp.rs`.
- **G02-AC-6** — An 8-bit image indexes a palette of 4-byte `[B, G, R, 0]` entries. *Verify:* `canvas::bmp::tests::eight_bit_palette` in `src/canvas/bmp.rs`.
- **G02-AC-7** — In an uncompressed image, an index past the palette's last entry decodes as black. *Verify:* `canvas::bmp::tests::index_past_the_palette_is_black` in `src/canvas/bmp.rs`.
- **G02-AC-8** — A "colours used" of 0 means the full `2^bits` palette, and a 4-bit image reads the high nibble first. *Verify:* `canvas::bmp::tests::colors_used_zero_means_full_palette` in `src/canvas/bmp.rs`.
- **G02-AC-9** — A 1-bit image reads the most significant bit first, its rows crossing byte boundaries. *Verify:* `canvas::bmp::tests::one_bit_rows_cross_byte_boundaries` in `src/canvas/bmp.rs`.
- **G02-AC-10** — A 124-byte V5 header is read like the 40-byte one. *Verify:* `canvas::bmp::tests::v5_header_is_read_like_v3` in `src/canvas/bmp.rs`.
- **G02-AC-11** — A 12-byte OS/2 core header reads 16-bit width and height and a palette of 3-byte `[B, G, R]` entries. *Verify:* `canvas::bmp::tests::os2_core_header_with_three_byte_palette` in `src/canvas/bmp.rs`.
- **G02-AC-12** — An image 0 pixels wide or 0 pixels high decodes, without an error, to a canvas with no pixels. *Verify:* `canvas::bmp::tests::zero_sized_images_decode_empty` in `src/canvas/bmp.rs`.
- **G02-AC-13** — `decode` reports: data not starting with `BM` as `NotBmp`; `BM` alone as `Truncated`; compression 3 as `Unsupported("bit-field compression")`; compression 4 as `Unsupported("embedded JPEG or PNG")`; 2 bits per pixel as `Unsupported("bit depth")`; a negative width as `Invalid("negative width")`; a height of `i32::MIN` as `Invalid("height out of range")`; an 8-bit image with neither palette nor pixels as `Truncated`; a 20-byte header as `Unsupported("header version")`. A 64-byte OS/2 2.x header reads as a 40-byte one. *Verify:* `canvas::bmp::tests::rejects_what_it_cannot_read` in `src/canvas/bmp.rs`.
- **G02-AC-14** — RLE8 decodes runs `(count, index)`, literals `(0, n, …)` padded to an even byte count, end of line `(0, 0)` (to the start of the next row up) and deltas `(0, 2, dx, dy)` that skip right; pixels never written stay black. *Verify:* `canvas::bmp::tests::rle8_runs_literals_and_escapes` in `src/canvas/bmp.rs`.
- **G02-AC-15** — An RLE delta moves down rows; a run longer than the bottom row stops at its right edge; a pixel a delta puts past the right edge of the top row is not drawn. *Verify:* `canvas::bmp::tests::rle_delta_skips_rows_and_runs_stop_at_the_edge` in `src/canvas/bmp.rs`.
- **G02-AC-16** — RLE4 runs alternate the byte's high and low nibble, starting high, and a literal of `n` indices takes `ceil(n / 2)` bytes. *Verify:* `canvas::bmp::tests::rle4_alternates_nibbles` in `src/canvas/bmp.rs`.
- **G02-AC-17** — RLE data without an end-of-bitmap marker decodes what is there, and a literal cut short by the end of the data draws the indices present without a panic; a top-down RLE image, RLE8 at another depth than 8 and RLE4 at another than 4 are `Invalid`; an RLE image over 16 megapixels is `Unsupported("RLE image over 16 megapixels")`; a pixel-data offset past the file's end is `Truncated`. *Verify:* `canvas::bmp::tests::rle_tolerates_a_missing_end_and_rejects_nonsense` in `src/canvas/bmp.rs`.
- **G02-AC-18** — Headers claiming dimensions up to `i32::MAX` × `i32::MAX` over a few bytes are `Truncated`: the pixel data's size is computed in 64 bits, without an overflow. *Verify:* `canvas::bmp::tests::huge_dimensions_are_truncated_not_allocated` in `src/canvas/bmp.rs`.
- **G02-AC-19** — Every prefix of six valid files (24-bit, 4-bit, V5 1-bit, 16-bit, RLE8, RLE4) and 20 000 random corruptions of each decode or fail without a panic, and a decoded canvas holds `width × height` pixels. *Verify:* `canvas::bmp::tests::every_truncation_and_corruption_is_total` in `src/canvas/bmp.rs`.
- **G02-AC-20** — The RLE end-of-bitmap escape `(0, 1)` stops decoding; pairs after it are not drawn. *Verify:* unpinned: in the tests the marker is the data's last pair, so ignoring it fails no test.
- **G02-AC-21** — In an RLE image, an index past the palette decodes as black. *Verify:* unpinned: no RLE test with an assertion uses such an index.
- **G02-AC-22** — A "colours used" above `2^bits` counts as `2^bits`. *Verify:* unpinned: no test gives one.
- **G02-AC-23** — The palette is read only up to the pixel data's offset (or the file's end), and a palette image with no room for one entry is `Truncated` even when its pixels are present. *Verify:* unpinned: the tests' palettes end where the pixels start, and the test of a missing palette has no pixels either, so the pixel-size check reports it.
- **G02-AC-24** — Compression 5 is `Unsupported("embedded JPEG or PNG")`, 6 is `Unsupported("bit-field compression")`, and any value above 6 is `Invalid("unknown compression")`. *Verify:* unpinned: only compressions 0 to 4 are tested.
- **G02-AC-25** — An RLE4 literal whose bytes are odd in number is padded to an even count. *Verify:* unpinned: the tests' RLE4 literal is 2 bytes long.
- **G02-AC-26** — A pixel just past the right edge (`x = width`) of a row above the bottom one is dropped, not drawn on another row. *Verify:* unpinned: the tests overflow only the bottom row (by two pixels, where an unchecked index would panic) or the top row (to `x = 6` on a 3-wide row), so an off-by-one edge check that writes through a safe index fails no test.
- **G02-AC-27** — An uncompressed image allocates nothing before the file is known to hold every pixel it claims. *Verify:* unpinned: no test measures allocation; the oversized-header test fails on an early allocation only when it is too large to request at all.
- **G02-AC-28** — `BmpError`'s `Display` reads "not a BMP file", "BMP file is truncated", "invalid BMP: <what>" and "unsupported BMP: <what>". *Verify:* unpinned: no test formats an error.
- **G02-AC-29** — The palette is read from right after the info header (byte 14 + the header's size), whatever the pixel-data offset. *Verify:* unpinned: in every test the palette ends exactly at the pixel-data offset, so reading it backwards from that offset fails no test.
- **G02-AC-30** — A 0-sized image's canvas keeps the header's other dimension: 0 × 5 is 5 high, 5 × 0 is 5 wide. *Verify:* unpinned: the test checks only the 0 × 5 image's pixels and the 5 × 0 image's height, so returning a 0 × 0 canvas fails no test.

## Risks
- Bit-field compression (`BI_BITFIELDS`, `BI_ALPHABITFIELDS`) is refused, so 16-bit 5-6-5 and some 32-bit files
  written by modern tools do not decode; alpha in 32-bit files is dropped.
- The `planes` field and the file-size field are not read, and for 16 to 32 bits a pixel-data offset inside the
  headers is not refused: the pixels are read from wherever it points.
- README.md says the decoder is "checked pixel for pixel against an independent decoder on a real classic skin",
  and `Cargo.toml`'s comment calls `bmp` "a decoder for uncompressed BMP files"; no tracked test makes the
  first check, and the decoder also reads RLE. Both files are the project area's.
- Part B of issue #1 (SPEC.md's OD2) names a new `bmp::decode_indexed` here, with `decode` unchanged.
