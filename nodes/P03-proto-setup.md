# P03 — proto-setup

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, P01 | X04, X05 | M |

**Owns:** `src/x11/proto/setup.rs`, connection setup: the request a client opens with, the server's description of
itself that comes back, the choice of visual and pixel format, and the resource-id allocator.

## Purpose
`src/x11/proto/setup.rs` encodes and decodes connection setup, with P01's readers, and turns what the server says
into what the rest of the crate draws with.
- `encode_setup_request(auth_name, auth_data)`: byte order `'l'` (`BYTE_ORDER_LSB_FIRST`), protocol 11.0, the
  lengths of the authorization name and data, then each padded to 4 bytes (both may be empty).
  `setup_reply_body_len(header)` gives the body length from the 8-byte header.
- `parse_setup_reply(buf)`, total over any input: status 1 gives a `Setup` (release, resource-id base and mask,
  maximum request length, image byte order, keycode range, vendor, the pixmap `Format`s, and each `Screen` with
  its root, colormap, white and black pixels, root input masks, size, root visual and depth, and its `Depth`s
  with their `Visual`s, whose `VisualClass` keeps an out-of-range class as `Unknown`); status 0 gives
  `SetupError::Refused` and status 2 `SetupError::Authenticate`, each with the server's reason; a truncated
  reply, an unknown status or image byte order gives `SetupError::Malformed`. `SetupError` has a `Display` and
  implements `std::error::Error`.
- `Screen::has_window_manager` (the root's input masks hold `SubstructureRedirect`, `SUBSTRUCTURE_REDIRECT_MASK`),
  `Screen::visual(id)` (a visual with its depth) and `Screen::choose_visual`: the root visual if it is TrueColor,
  else the deepest TrueColor visual of depth ≤ 24 (deeper ones carry alpha), else the shallowest TrueColor visual
  of any depth, else `None`.
- `Setup::format(depth)` and `Setup::pixel_format(depth, visual)`, the C01 `PixelFormat` of `PutImage`/`GetImage`
  data (the visual's masks, the format's bytes per pixel and the server's image byte order; an error when the
  depth has no format or its bits per pixel are not whole bytes); `Format::row_stride(width)`, a `ZPixmap`
  scanline's bytes, rounded up to the scanline pad (a zero pad counts as 8 bits).
- `IdAllocator`: client resource ids `base | n` with the bits of `n` spread over the mask's set bits, lowest
  first, `None` once the mask's id space is used up; released ids are reused first.

## Tests
The unit tests in `src/x11/proto/setup.rs` (`mod tests`, 12 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- x11::proto::setup::`) build setup replies with the helper `tests::synth_setup` (with
`truecolor` and `formats_24`), which the x11 area's fake server (`src/x11/fake.rs`) uses too. `tests/xvfb.rs`
(the x11 area) connects to real Xvfb servers at depths 24, 16 and 8 through `Connection`.

## Changes
none: imported

## Gate
- **P03-AC-1** — The setup request for `MIT-MAGIC-COOKIE-1` and 16 bytes of data is 48 bytes: `'l'`, 0, protocol 11.0, the name's length 18 and the data's length 16, two unused bytes, the name padded with two zero bytes, then the data; with no authorization it is 12 bytes. *Verify:* `x11::proto::setup::tests::setup_request_bytes` in `src/x11/proto/setup.rs`.
- **P03-AC-2** — `parse_setup_reply` reads these fields of a one-screen reply (release, resource-id base and mask, maximum request length, image byte order 0 as `LsbFirst`, keycodes 8 to 255, vendor, formats, root, root visual and depth, size, white pixel, and the depths with their visuals), and `has_window_manager` is true when the root's input masks hold `SubstructureRedirect`. *Verify:* `x11::proto::setup::tests::parses_every_field` in `src/x11/proto/setup.rs`.
- **P03-AC-3** — A reply with two screens gives both; image byte order 1 is `MsbFirst`; `has_window_manager` is false without the `SubstructureRedirect` bit. *Verify:* `x11::proto::setup::tests::parses_multiple_screens` in `src/x11/proto/setup.rs`.
- **P03-AC-4** — Status 0 gives `Refused` with the reason whose length is byte 1, and its message ends with the reason, trailing whitespace trimmed; status 2 gives `Authenticate` with the reason from the header's body length, trailing NULs trimmed. *Verify:* `x11::proto::setup::tests::refused_and_authenticate_carry_reasons` in `src/x11/proto/setup.rs`.
- **P03-AC-5** — Every truncation of a valid reply, at every length, is an error, including a body shorter than the header's declared length. *Verify:* `x11::proto::setup::tests::every_truncation_is_an_error_not_a_panic` in `src/x11/proto/setup.rs`.
- **P03-AC-6** — `parse_setup_reply` never panics on 2000 random buffers of 0 to 299 bytes (status byte 1 when not empty). *Verify:* `x11::proto::setup::tests::garbage_never_panics` in `src/x11/proto/setup.rs`.
- **P03-AC-7** — With a TrueColor root visual at depth 24 and a 32-bit TrueColor visual, `choose_visual` picks the root's. *Verify:* `x11::proto::setup::tests::choose_visual_prefers_truecolor_root` in `src/x11/proto/setup.rs`.
- **P03-AC-8** — With a PseudoColor root, `choose_visual` picks the TrueColor visual of depth ≤ 24 (the 8-bit one) over a 32-bit one; with only a 32-bit TrueColor visual it picks that one; with no TrueColor visual it gives `None`. *Verify:* `x11::proto::setup::tests::choose_visual_falls_back_from_pseudocolor_root` in `src/x11/proto/setup.rs`.
- **P03-AC-9** — `pixel_format` gives `XRGB8888` for depth 24 (32 bits per pixel) with the usual masks and `RGB565` for depth 16, and an error for depth 1 (not whole bytes) and for a depth with no format. *Verify:* `x11::proto::setup::tests::pixel_format_from_visual_and_format` in `src/x11/proto/setup.rs`.
- **P03-AC-10** — `row_stride` rounds a scanline up to the scanline pad (275 pixels at 32 bpp: 1100; 3 at 16 bpp: 8; 5 at 24 bpp: 16) and treats a zero pad as byte-aligned. *Verify:* `x11::proto::setup::tests::row_stride_rounds_to_scanline_pad` in `src/x11/proto/setup.rs`.
- **P03-AC-11** — `IdAllocator` hands out `base`, `base | 1`, ... over a contiguous mask, spreads `n`'s bits over a sparse mask's set bits lowest first (`0b1010` gives 0, 2, 8, 10 above the base), then gives `None`. *Verify:* `x11::proto::setup::tests::id_allocator_spreads_over_the_mask` in `src/x11/proto/setup.rs`.
- **P03-AC-12** — A released id is handed out again, even once the id space is used up. *Verify:* `x11::proto::setup::tests::id_allocator_reuses_released_ids` in `src/x11/proto/setup.rs`.
- **P03-AC-13** — A TrueColor root visual wins over a deeper TrueColor visual of depth ≤ 24. *Verify:* unpinned: in the test the root visual is also the deepest of depth ≤ 24, so ignoring the root fails no test.
- **P03-AC-14** — `pixel_format` uses the server's image byte order, so a big-endian server gets big-endian pixel data. *Verify:* `x11::connection::tests::present_converts_to_16_bit_and_big_endian_servers` in `src/x11/connection.rs`.
- **P03-AC-15** — An unknown status byte or image byte order is `SetupError::Malformed`. *Verify:* unpinned: the tests never send either.
- **P03-AC-16** — `parse_setup_reply` reads each screen's default colormap (screen bytes 4..8) and black pixel (12..16). *Verify:* unpinned: the test checks neither, and its black pixel is 0, so a parse that gives 0 for both fails no test.
- **P03-AC-17** — Without a TrueColor root visual, `choose_visual` takes the deepest TrueColor visual of depth ≤ 24, depth 24 included. *Verify:* unpinned: each test screen has at most one TrueColor visual of depth ≤ 24, and it is 8 bits deep, so taking the shallowest one, or only depths below 24, fails no test.

## Risks
- The client always declares little-endian; a big-endian client is not supported. Pixel data still follows the
  server's image byte order (P03-AC-14), which only the x11 area's fake server tests, since Xvfb is little-endian.
- `IdAllocator` hands out at most `2^(mask bits)` ids and reuses a released id at once; that a server has freed
  the resource before its id is reused is the caller's job (the x11 area).
- The test helpers `tests::synth_setup`, `truecolor` and `formats_24` are `pub(crate)` and serve the x11 area's
  fake server (`src/x11/fake.rs`); changing them changes that file's tests too.
- `src/error.rs` (C02) wraps `SetupError` in `Error::Setup`.
- Parts of the behaviour are unpinned (P03-AC-13, P03-AC-15 to P03-AC-17).
