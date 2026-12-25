# C03 — framebuffer

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02 | C04, E03, R01, T01 | M |

**Owns:** `src/fbdev.rs`, the console framebuffer presenter (feature `fbdev`), and `tests/fbdev.rs`, its tests
against a scratch device file and a fake sysfs directory.

## Purpose
`src/fbdev.rs` presents frames on the Linux console framebuffer without `unsafe`: geometry comes from the plain-text
sysfs files (`virtual_size`, `bits_per_pixel`, `stride`, and the visible mode from `mode`, else the first line of
`modes`, else the virtual size), and pixels go out with positioned writes (`pwrite`) instead of `mmap` and ioctls.
- `parse_fb_info` and `read_fb_info` build an `FbInfo` (width, height, bits per pixel, stride) and refuse
  malformed files and a stride shorter than a row; `FbInfo::pixel_format` maps 32 bpp to `XRGB8888`, 24 to packed
  little-endian RGB888 and 16 to `RGB565`, and refuses other depths (`Error::Unsupported`).
- `Framebuffer::open` (`/dev/fb0`), `open_index(n)` and `open_paths(sysfs_dir, device)` open the device;
  `present`, `present_rect` and `clear` convert with C01's `PixelFormat::convert` and write only the rows and
  columns of the clipped area, never the row padding, at the current pan offset (the sysfs `pan` file, re-read on
  every present, since the console scrolls by panning). Rows that span the whole stride go out in one write.
- `Framebuffer` implements C02's `Present`.

## Tests
The unit tests in `src/fbdev.rs` (`mod tests`, 6 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib
-- fbdev::`) cover the sysfs parsing. `tests/fbdev.rs` (9 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --test fbdev`) opens a scratch device file, pre-filled with `0xAA`, through a fake sysfs directory
and checks every byte that lands and every byte that must not.

## Changes
none: imported

## Gate
- **C03-AC-1** — `parse_fb_info` reads a typical geometry (`1024,768`, 32 bpp, stride 4096, mode `U:1024x768p-0`, each with a trailing newline) into `FbInfo { 1024, 768, 32, 4096 }`, whose pixel format is `XRGB8888`. *Verify:* `fbdev::tests::parses_typical_geometry` in `src/fbdev.rs`.
- **C03-AC-2** — The visible mode wins over a larger (panning) virtual size: with virtual size `1024,1536` and mode `U:1024x768p-75` the size is 1024 × 768; 16 bpp is `RGB565`. *Verify:* `fbdev::tests::visible_mode_wins_over_a_panning_virtual_size` in `src/fbdev.rs`.
- **C03-AC-3** — A missing or unparsable mode, or one larger than the virtual size, falls back to the virtual size. *Verify:* `fbdev::tests::missing_or_bogus_modes_fall_back_to_virtual_size` in `src/fbdev.rs`.
- **C03-AC-4** — The mode parser reads `U:1024x768p-75`, `S:640x480i-60` and a bare `800x600`, and returns `None` for an empty line and `U:x`. *Verify:* `fbdev::tests::mode_parser_variants` in `src/fbdev.rs`.
- **C03-AC-5** — `parse_fb_info` refuses an empty or comma-less `virtual_size`, a non-numeric `bits_per_pixel` or `stride`, and a stride shorter than a row. *Verify:* `fbdev::tests::rejects_garbage` in `src/fbdev.rs`.
- **C03-AC-6** — 24 bpp is a 3-byte format; 8 and 1 bpp are refused with `Error::Unsupported`. *Verify:* `fbdev::tests::depths` in `src/fbdev.rs`.
- **C03-AC-7** — A full present at 32 bpp on a device whose stride is wider than a row writes every visible pixel at its row's offset and never touches the row padding, and the device file never grows. *Verify:* `full_present_at_32_bpp_with_padded_stride` in `tests/fbdev.rs`.
- **C03-AC-8** — At 16 and 24 bpp (both strides padded), the device's format has 2 and 3 bytes a pixel, and a full present writes every visible pixel quantized to that format, leaving the padding untouched. *Verify:* `full_present_at_16_and_24_bpp` in `tests/fbdev.rs`.
- **C03-AC-9** — At 24 bpp the device's pixels are little-endian (`[B, G, R]` in memory). *Verify:* unpinned: the test reads pixels back through the device's own format, so a big-endian 24 bpp format passes it too.
- **C03-AC-10** — `present_rect` writes only the pixels of its rectangle. *Verify:* `present_rect_writes_only_its_rectangle` in `tests/fbdev.rs`.
- **C03-AC-11** — A frame smaller than the screen leaves the rest of the screen untouched, and a larger frame is clipped to the screen. *Verify:* `a_smaller_frame_leaves_the_rest_untouched_and_a_larger_one_is_clipped` in `tests/fbdev.rs`.
- **C03-AC-12** — With no `mode` file, `modes` gives the visible size: on a double-height virtual screen the size is the mode's, and `clear` writes XRGB8888 bytes to the visible rows only. *Verify:* `panning_virtual_size_uses_the_visible_mode` in `tests/fbdev.rs`.
- **C03-AC-13** — `Framebuffer` implements `Present`: through `&mut dyn Present`, `size` is the screen's size and `present` fills it (RGB565 at 16 bpp). *Verify:* `works_through_the_present_trait` in `tests/fbdev.rs`.
- **C03-AC-14** — `open_paths` reports a missing sysfs directory or device as `Error::Io`, an 8 bpp (palette) device as `Error::Unsupported`, and a stride shorter than a row as `Error::Protocol`. *Verify:* `clean_errors` in `tests/fbdev.rs`.
- **C03-AC-15** — The current mode (`mode`) wins over the driver's mode list (`modes`), whose first entry is only the preferred mode. *Verify:* `the_current_mode_wins_over_the_mode_list` in `tests/fbdev.rs`.
- **C03-AC-16** — Presents land at the current vertical pan offset (the second number in `pan`), which is re-read on every present: after the console pans back to `0,0`, the next present follows it. *Verify:* `presents_land_at_the_current_pan_offset` in `tests/fbdev.rs`.
- **C03-AC-17** — `Framebuffer::open` and `open_index(n)` use `/sys/class/graphics/fb<n>` and `/dev/fb<n>`. *Verify:* unpinned: no test opens a real framebuffer.
- **C03-AC-18** — A `mode` file that does not parse falls back to `modes`, and an unreadable or malformed `pan` file counts as offset `0,0`. *Verify:* unpinned: no test writes such files.
- **C03-AC-19** — Rows that span the whole stride go out in one positioned write. *Verify:* unpinned: the tests see the bytes written, not the number of writes.
- **C03-AC-20** — I/O errors name the file or device they came from. *Verify:* unpinned: no test checks an error's message.
- **C03-AC-21** — With no `mode` file, it is the first line of `modes` (the preferred mode) that gives the visible size. *Verify:* unpinned: the test's `modes` file has one line, so reading its last line instead passes too.
- **C03-AC-22** — The horizontal pan offset (the first number in `pan`) shifts presents right by that many pixels. *Verify:* unpinned: every test's `pan` has an x offset of 0, so ignoring it fails no test.

## Risks
- Everything is tested against ordinary files; no test runs on a real framebuffer, where the console (fbcon)
  keeps drawing its cursor and messages on the same memory (the module's doc says how to hide them).
- The pixel layouts assume a little-endian framebuffer (every x86 and ARM console in practice); 24 bpp's byte
  order is not pinned (C03-AC-9).
- The pan offset is read from sysfs on every present; the console can pan between that read and the write.
- The horizontal pan offset is never tested (C03-AC-22).
