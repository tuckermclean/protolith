# P01 — proto-core

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | P02, P03, P04, X02, X04, X05 | S |

**Owns:** `src/x11/proto/mod.rs`, the root of the pure X11 protocol layer: its id types, predefined atoms, the
bounds-checked readers, the request builder and the X protocol error.

## Purpose
`src/x11/proto/mod.rs` is the root of `x11::proto`, the X11 core protocol as pure functions (bytes in, values out
and back, no socket), and declares its three submodules `event` (P02), `request` (P04) and `setup` (P03). Its
module doc states the layer's contract: every encoder returns the exact request bytes, every decoder is total (a
truncated or hostile buffer gives `None`/`Err`, never a panic or an out-of-bounds read), and every multi-byte field
is little-endian, because the client always declares `'l'` at connection setup.
- The aliases `Xid`, `Atom` and `Keysym` (all `u32`), `NONE` (0), and `atom`, the core protocol's predefined atoms
  (`ATOM` 4, `CARDINAL` 6, `STRING` 31, `WINDOW` 33, `WM_ICON_NAME` 37, `WM_NAME` 39, `WM_NORMAL_HINTS` 40,
  `WM_SIZE_HINTS` 41, `WM_CLASS` 67, `WM_TRANSIENT_FOR` 68).
- `pad(n)`, the bytes that pad `n` up to a multiple of 4.
- `ReadLe` (crate-private), implemented for `[u8]`: `u8_at`, `u16_at`, `i16_at` and `u32_at` read little-endian
  values at an offset and return `None` past the end, with no overflow on a huge offset.
- `Req` (crate-private), the builder every encoder uses: `new(opcode, data)` and `with_capacity` start the 4-byte
  header, `u8`/`u16`/`i16`/`u32`/`bytes`/`skip`/`padded` append fields, and `finish` pads the request to a multiple
  of 4 and writes its length in 4-byte words at bytes 2..4, or 0 when the length does not fit 16 bits (which
  `Client::send` refuses before the wire). `request_len_words` reads that length back.
- `XError`, an X protocol error: `parse` decodes a 32-byte error packet (code, 16-bit sequence, bad value, minor
  and major opcode), `code_name` names the core error codes 1 to 17 (`"extension error"` past them), and its
  `Display` names the error and the failed request (through P04's `request::opcode_name`) with the code, opcodes,
  sequence and value. It implements `std::error::Error`.

## Tests
The unit tests in `src/x11/proto/mod.rs` (`mod tests`, 6 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- x11::proto::tests::`) cover `pad`, the request builder, the readers and `XError`. P02's
`random_bytes_never_panic` also feeds 5000 random 32-byte buffers to `XError::parse`. Every request encoder of P04
is built with `Req`, so P04's encoder tests exercise it too; P03's setup request and P04's two 32-byte events
(`client_message`, `configure_notify`) are built without it.

## Changes
none: imported

## Gate
- **P01-AC-1** — `pad(n)` gives the bytes that pad `n` to a multiple of 4: 0, 3, 2, 1, 0, 3 for `n` = 0 to 5. *Verify:* `x11::proto::tests::pad_rounds_up_to_four` in `src/x11/proto/mod.rs`.
- **P01-AC-2** — `Req::new(opcode, data)` starts the request with those two bytes, and `finish` pads it with zeros to a multiple of 4 and writes its length in 4-byte words at bytes 2..4 (one `u8` field gives `[99, 7, 2, 0, 1, 0, 0, 0]`), which `request_len_words` reads back. *Verify:* `x11::proto::tests::req_finish_pads_and_sets_length` in `src/x11/proto/mod.rs`.
- **P01-AC-3** — A request whose only field is `padded(b"abcde")` is 12 bytes: the header, the five bytes, then three zero bytes. *Verify:* `x11::proto::tests::req_padded_field` in `src/x11/proto/mod.rs`.
- **P01-AC-4** — A request too long for the 16-bit length field (280,004 bytes) is written with length 0. *Verify:* `x11::proto::tests::oversized_request_gets_zero_length` in `src/x11/proto/mod.rs`.
- **P01-AC-5** — The `ReadLe` readers are little-endian and bounds-checked: `u16_at` and `u32_at` return `None` when the value does not fit before the end, and `u32_at` also at offset `usize::MAX`. *Verify:* `x11::proto::tests::read_le_is_bounds_checked` in `src/x11/proto/mod.rs`.
- **P01-AC-6** — `XError::parse` decodes a 32-byte packet whose first byte is 0: the code (byte 1), the sequence (bytes 2..4), the bad value (4..8) and the major opcode (byte 10); it returns `None` for a 31-byte buffer and for a packet whose first byte is not 0 (a reply). *Verify:* `x11::proto::tests::xerror_parse_and_display` in `src/x11/proto/mod.rs`.
- **P01-AC-7** — An `XError`'s `Display` names the error code (`BadMatch` for code 8) and the failed request (`CreateWindow` for major opcode 1). *Verify:* `x11::proto::tests::xerror_parse_and_display` in `src/x11/proto/mod.rs`.
- **P01-AC-8** — `code_name` gives `BadWindow` for code 3, the error a server sends for a `MapWindow` of a window that does not exist. *Verify:* `async_errors_surface_as_events` in `tests/xvfb.rs`.
- **P01-AC-9** — `code_name` gives the protocol's name for each other core error code 1 to 17 and `"extension error"` past them. *Verify:* unpinned: only codes 8 and 3 are tested; renaming another code fails no test.
- **P01-AC-10** — An `XError`'s `Display` also gives the code, the major and minor opcode, the sequence and the bad value in hex. *Verify:* unpinned: the test checks only the two names.
- **P01-AC-11** — The atoms `ATOM` (4), `CARDINAL` (6), `STRING` (31), `WM_SIZE_HINTS` (41) and `WM_CLASS` (67) have the core protocol's values, so the independent `xprop` reads the properties written with them. *Verify:* `window_properties_reach_the_server` in `tests/xvfb.rs`.
- **P01-AC-12** — The atoms `WINDOW` (33), `WM_ICON_NAME` (37), `WM_NAME` (39), `WM_NORMAL_HINTS` (40) and `WM_TRANSIENT_FOR` (68) have the core protocol's values. *Verify:* unpinned: their users write and read through the same constant, so a wrong value round-trips.
- **P01-AC-13** — `padded` pads its own field, so a field that follows a padded one starts on a 4-byte boundary. *Verify:* unpinned: every encoder puts its padded field last, where `finish` pads too, so dropping `padded`'s padding fails no test.
- **P01-AC-14** — `i16_at` is `u16_at` reinterpreted as signed, so `0xffff` reads as -1. *Verify:* `x11::proto::event::tests::key_press_carries_every_field` in `src/x11/proto/event.rs`.
- **P01-AC-15** — `u16_at` returns `None` at offset `usize::MAX`. *Verify:* unpinned: only `u32_at` is called at `usize::MAX`, so computing `u16_at`'s end with a plain `+` fails no test.
- **P01-AC-16** — `XError::parse` reads the minor opcode from bytes 8..10. *Verify:* unpinned: the test's minor opcode is 0 and no test makes an extension request fail, so a parse that always gives 0 fails no test.

## Risks
- `XError`'s `Display` calls P04's `request::opcode_name`, while P04 builds on this file's `Req` and `ReadLe`:
  the two files depend on each other. The graph records only P04 → P01, so a change to `opcode_name` reaches
  P01-AC-7.
- `src/error.rs` (C02) wraps `XError` in `Error::X`; renaming it or its fields changes C02's file too.
- The 16-bit length field is the only length the layer writes: there is no BIG-REQUESTS support, so a request
  over the server's maximum is refused by `Client::send` (the x11 area), not split here.
- P01-AC-8 and P01-AC-11 rest on `tests/xvfb.rs` (the x11 area): it needs Xvfb, and P01-AC-11 needs `xprop`,
  which CI installs; without `xprop` the test skips that cross-check, and P01-AC-11 may go unchecked.
- Half the predefined atoms, most error names, the minor opcode and one reader bound are unpinned (P01-AC-9,
  P01-AC-10, P01-AC-12, P01-AC-13, P01-AC-15, P01-AC-16).
