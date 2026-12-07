# G03 — indexed-images

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | G01, G02, T01, R03 | none | M |

**Owns:** `src/canvas/indexed.rs`, `canvas::IndexedImage`: an image of one palette index per pixel, its drawing and
its blits into a `Canvas`. It also changes `src/canvas/mod.rs` (G01), `src/canvas/bmp.rs` (G02), their tests in
`src/canvas/tests.rs` and `src/canvas/bmp/tests.rs` (T01), and `CHANGELOG.md` and `README.md` (R03).

**Resolves:** #1

## Purpose
Issue #1 part B: palette images kept at one byte per pixel. Today `canvas::bmp::decode` expands every 1-, 4- and
8-bit pixel through the palette into a `Canvas`, which is always `0x00RRGGBB` `u32`s, so an 8-bit sprite sheet costs
four times its size for as long as it is kept (about 1.09 MB of skin sheets in phonolite, about 0.27 MB at one byte
per pixel).

After this node (`SPEC.md`, OD2, settled as its default by the owner's answer to Q5 on the adoption issue):
- `canvas::IndexedImage` (feature `canvas`, in `src/canvas/indexed.rs`, re-exported from `canvas`): a width, a height,
  one `u8` per pixel and a palette of up to 256 `0x00RRGGBB` colours. `IndexedImage::new(width, height, palette)`
  makes an image of index 0; `width()`, `height()`, `palette()`, `pixels()` read it; `index(x, y) -> Option<u8>`
  reads a pixel, `set_index(x, y, i)` and `fill_rect(rect, i)` draw by index (clipped to the image; nothing outside
  it is written); `color(i)` looks an index up, an index past the palette's end being black (`0`);
  `to_canvas()` gives the expanded `Canvas`.
- `canvas::bmp::decode_indexed(bytes) -> Result<IndexedImage, BmpError>` (feature `bmp`) reads every 1-, 4- and
  8-bit BMP `decode` reads (Windows and OS/2 headers, top-down and bottom-up, `BI_RLE8` and `BI_RLE4`) with the same
  checks and limits, total over hostile input; a 16-, 24- or 32-bit file is `BmpError::Unsupported`. `decode` is
  unchanged.
- `Canvas::blit_indexed(src: &IndexedImage, from: Rect, to: Rect, mode: Blit)` draws like `Canvas::blit_with`
  (nearest-neighbour scaling, the clip, positions outside the source left alone) with each source pixel looked up
  through the palette at blit time: `Blit::Copy` copies, `Blit::Key(c)` skips the pixels whose looked-up colour is
  `c`, `Blit::Alpha` is `Copy` (an indexed image is opaque).

## Tests
Unit tests in `canvas::tests` (`src/canvas/tests.rs`, where `IndexedImage`'s tests go by `SPEC.md`'s OD3) and
`canvas::bmp::tests` (`src/canvas/bmp/tests.rs`), reusing the field-by-field BMP builder `bmp(...)` there. Quick gate:
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib -- canvas::`.

## Changes
- `src/canvas/indexed.rs`: `IndexedImage` and its methods.
- `src/canvas/mod.rs`: `mod indexed; pub use indexed::IndexedImage;` and `Canvas::blit_indexed`.
- `src/canvas/bmp.rs`: `decode_indexed`, sharing the header, palette and RLE code with `decode`.
- `README.md` and `CHANGELOG.md`: the indexed images, claimed only as far as the tests check them, and the
  release-size delta.

## Gate
- **G03-AC-1** — For each 1-, 4- and 8-bit BMP the existing `canvas::bmp` tests build (uncompressed, RLE8, RLE4, OS/2 core header, top-down), `decode_indexed(..).to_canvas()` equals `decode(..)` pixel for pixel, and the image's `pixels()` holds `width × height` bytes. *Verify:* a new test `canvas::bmp::tests::decode_indexed_matches_decode` in `src/canvas/bmp/tests.rs`.
- **G03-AC-2** — `decode_indexed` of a 16-, 24- or 32-bit file returns `BmpError::Unsupported`; a truncated or impossible 1-, 4- or 8-bit file returns the same error `decode` returns for it. *Verify:* a new test `canvas::bmp::tests::decode_indexed_errors` in `src/canvas/bmp/tests.rs`.
- **G03-AC-3** — Palette indices past the palette's end come out black, through `color`, `to_canvas` and `blit_indexed`, as they do in `decode` today. *Verify:* a new test `canvas::tests::indexed_out_of_palette_is_black` in `src/canvas/tests.rs`.
- **G03-AC-4** — `blit_indexed` with `Blit::Copy`, `Blit::Key(c)` and `Blit::Alpha`, unscaled and scaled, partly outside the source and partly outside the clip, gives the same canvas as `blit_with` from the image's `to_canvas()` with the same arguments. *Verify:* a new test `canvas::tests::blit_indexed_matches_blit_of_expanded` in `src/canvas/tests.rs`.
- **G03-AC-5** — `IndexedImage::new` gives an image of index 0; `set_index` and `fill_rect` write the index inside the image and nothing outside it; `index` returns `None` outside the image. *Verify:* a new test `canvas::tests::indexed_image_drawing` in `src/canvas/tests.rs`.
- **G03-AC-6** — `README.md` and `CHANGELOG.md` name `IndexedImage` and `decode_indexed`, and the PR reports the release-size delta on the i486 build (non-negotiable 2). *Verify:* the README and CHANGELOG diff and the size table in the PR.

## Risks
- `ui::skin`'s `draw_sprite` methods (U07) take a `&Canvas` sheet; a program that keeps its sheets indexed blits
  them itself with `blit_indexed` until a later node gives the skins an indexed source. That is a new issue, not
  this node.
- `Key` matches the looked-up colour, not the index, so a key colour that two palette entries share skips both; it
  matches what `Key` does on the expanded canvas, which the issue asks for.
- One palette load per pixel at blit time; the issue judges it cheap next to the blit on a 486.
