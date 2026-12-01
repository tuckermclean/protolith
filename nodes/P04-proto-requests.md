# P04 — proto-requests

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, P01, P02 | X04, X05 | L |

**Owns:** `src/x11/proto/request.rs`, the encoders of every request the crate sends (core, SHAPE and XKEYBOARD)
and the decoders of their replies.

## Purpose
`src/x11/proto/request.rs` encodes requests with P01's `Req` (so each one is a complete, padded request with its
length written) and decodes their replies with P01's bounds-checked readers.
- `opcode`, the major opcodes it encodes, and `opcode_name(major)`, a request's name for error messages
  (`"an extension request"` from 128, `"a core request"` for an unnamed core opcode).
- Windows: `event_mask` bits; `WindowClass`; `WindowAttributes`, whose set fields become the value mask and the
  value list in bit order; `create_window` (`CreateWindow`), `change_window_attributes`, `get_window_attributes`
  and `parse_window_attributes` (visual, `MapState`, override-redirect, all and own event masks),
  `destroy_window`, `map_window`, `unmap_window`, `configure_window` (`ConfigureWindow` with `StackMode`, signed
  values sign-extended to 32 bits), `get_geometry`/`parse_geometry`, and
  `translate_coordinates`/`parse_translate_coordinates`.
- Atoms and properties: `intern_atom`/`parse_intern_atom`, `change_property` (`PropMode`, `PropData` in formats 8,
  16 and 32), `delete_property`, `get_property`/`parse_property` (a `Property` with format, type, bytes after and
  value; `as_u32s` for format 32; format 0 for a missing property).
- Events: `send_event`, and the 32-byte events a client sends: `client_message` (format 32) and the synthetic
  `configure_notify` a window manager sends (ICCCM §4.1.5).
- Window management: `ANY_MODIFIER`, `change_save_set`, `reparent_window`, `query_tree`/`parse_query_tree`,
  `grab_button`/`ungrab_button`, `grab_key`/`ungrab_key`, `allow_events` (`Allow`), `grab_server`/`ungrab_server`,
  `kill_client`, `ungrab_pointer`, `set_input_focus` (`RevertTo`), `get_input_focus` (the round-trip sync
  request), `no_operation` and `bell`.
- Drawing: `create_pixmap`/`free_pixmap`, `create_gc` (graphics-exposures off)/`free_gc`, `poly_fill_rectangle`
  and `copy_area`, `put_image` (`ZPixmap`, `PUT_IMAGE_HEADER_LEN` 24) and `put_image_bands` (the fewest bands of
  rows that each fit the server's maximum request length, at least one row each), `get_image`/`parse_image`,
  `create_colormap`/`free_colormap`. Rectangles (C01's `Rect`) are clamped to the 16-bit wire range.
- Extensions: `query_extension`/`parse_query_extension` (`ExtensionInfo`, or none when absent); `shape`
  (`ShapeRectangles` with operation Set and Unsorted order, `ShapeMask` with no pixmap to clear a shape,
  `ShapeGetRectangles` and its reply, for `Kind` Bounding, Clip and Input); `xkb` (`XkbUseExtension` asking for
  1.0 and `XkbPerClientFlags` on the core keyboard, for detectable autorepeat, with their replies).
- Keyboard: `get_keyboard_mapping`/`parse_keyboard_mapping` (keysyms per keycode and the keysyms, counted from the
  reply's length) and `get_modifier_mapping`/`parse_modifier_mapping` (eight keycode lists, Shift to Mod5, zero
  keycodes dropped).

## Tests
The unit tests in `src/x11/proto/request.rs` (`mod tests`, 24 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- x11::proto::request::`) compare encoders with the protocol's byte layouts, check the
length field of each encoder they test (`check_len`, or the exact bytes), and decode hand-built replies, short ones
included. `delete_property`, `translate_coordinates` and `create_colormap` have no unit test (P04-AC-25,
P04-AC-26, P04-AC-29). `tests/xvfb.rs` (the x11 area)
sends most of these requests to a real Xvfb through `Connection` and `Client`, and checks some results with the
independent `xprop` (CI installs it; locally the cross-check is skipped without it).

## Changes
none: imported

## Gate
- **P04-AC-1** — `create_window` writes the depth in the data byte, the window and parent ids, the signed x, the size, the class (`InputOutput` = 1) and the visual at the protocol's offsets, then the set attributes as a value mask with their values in bit order (the test sets background-pixmap, border-pixel, bit-gravity, event-mask and colormap). *Verify:* `x11::proto::request::tests::create_window_value_list_is_in_bit_order` in `src/x11/proto/request.rs`.
- **P04-AC-2** — `MapWindow`, `UnmapWindow`, `DestroyWindow`, `GetGeometry`, `FreePixmap`, `FreeGC`, `FreeColormap` and `GetWindowAttributes` are the 8 bytes `[opcode, 0, 2, 0, id]`. *Verify:* `x11::proto::request::tests::simple_window_requests` in `src/x11/proto/request.rs`.
- **P04-AC-3** — `change_window_attributes` with override-redirect writes mask bit 0x200 and the value 1. *Verify:* `x11::proto::request::tests::change_window_attributes_override_redirect` in `src/x11/proto/request.rs`.
- **P04-AC-4** — `configure_window` writes a 16-bit value mask and two unused bytes, then one 4-byte value for each set field in bit order, a negative x sign-extended to 32 bits and `StackMode::Above` as 0. *Verify:* `x11::proto::request::tests::configure_window_sign_extends_coordinates` in `src/x11/proto/request.rs`.
- **P04-AC-5** — `intern_atom` writes `only-if-exists` in the data byte, the name's length and the padded name; `parse_intern_atom` reads the atom at bytes 8..12 and returns `None` for a shorter reply. *Verify:* `x11::proto::request::tests::intern_atom_and_reply` in `src/x11/proto/request.rs`.
- **P04-AC-6** — `change_property` writes the mode in the data byte, the format (8 or 32) at byte 16, the item count (not the byte count) at bytes 20..24, and the items little-endian from byte 24, 16-bit items included. *Verify:* `x11::proto::request::tests::change_property_formats` in `src/x11/proto/request.rs`.
- **P04-AC-7** — `get_property` is 24 bytes; `parse_property` reads the format and the type (bytes 8..12) and the value, which `as_u32s` gives as 32-bit items, and returns `None` for a truncated value or a format other than 0, 8, 16 and 32. *Verify:* `x11::proto::request::tests::get_property_round_trip` in `src/x11/proto/request.rs`.
- **P04-AC-8** — A reply for a missing property (format 0) parses to an empty value, and `as_u32s` gives `None`. *Verify:* `x11::proto::request::tests::missing_property_parses_as_format_zero` in `src/x11/proto/request.rs`.
- **P04-AC-9** — `client_message` builds a 32-byte `ClientMessage` (code 33, format 32, the window at bytes 4..8, the type at 8..12, the fifth data word at 28..32), and `send_event` is 44 bytes with the event mask at bytes 8..12 and the event from byte 12. *Verify:* `x11::proto::request::tests::send_event_wraps_a_client_message` in `src/x11/proto/request.rs`.
- **P04-AC-10** — `set_input_focus` (revert-to in the data byte), `get_input_focus`, `no_operation`, `bell` (the percent as a signed byte) and `ungrab_pointer` match the protocol's bytes. *Verify:* `x11::proto::request::tests::focus_and_sync_requests` in `src/x11/proto/request.rs`.
- **P04-AC-11** — `create_gc` sets graphics-exposures (mask bit 1 << 16) to 0. *Verify:* `x11::proto::request::tests::create_gc_turns_off_graphics_exposures` in `src/x11/proto/request.rs`.
- **P04-AC-12** — The window manager's requests match the protocol's bytes: `ChangeSaveSet` (Insert 0, Delete 1), `ReparentWindow`, `QueryTree`, `GrabButton` (pointer mode Synchronous 0 or Asynchronous 1, keyboard Asynchronous, button, modifiers, `AnyModifier` 0x8000), `UngrabButton`, `GrabKey` (both modes Asynchronous), `UngrabKey`, `AllowEvents`, `GrabServer`, `UngrabServer` and `KillClient`; `parse_query_tree` reads root, parent and the children from byte 32, and returns `None` for a short reply. *Verify:* `x11::proto::request::tests::window_manager_request_bytes` in `src/x11/proto/request.rs`.
- **P04-AC-13** — `copy_area` is 28 bytes with the signed source x at bytes 16..18 and the size at 24..28; `create_pixmap` writes the depth in the data byte and the size. *Verify:* `x11::proto::request::tests::copy_area_and_pixmap_bytes` in `src/x11/proto/request.rs`.
- **P04-AC-14** — `poly_fill_rectangle` writes the drawable, the GC, then each rectangle as 8 bytes: its position, then its width and height. *Verify:* `x11::proto::request::tests::poly_fill_rectangle_bytes` in `src/x11/proto/request.rs`.
- **P04-AC-15** — `put_image` writes `ZPixmap` (2) in the data byte, the signed destination, left-pad 0 then the depth, and the data padded to 4 bytes (5 bytes of data: 32 bytes in all). *Verify:* `x11::proto::request::tests::put_image_pads_data` in `src/x11/proto/request.rs`.
- **P04-AC-16** — `put_image_bands` splits rows into the fewest bands whose 24-byte header and rows fit the request limit (10 rows of 16 bytes at 15 words: five bands of 2), gives one band when everything fits, one row per band when no row fits, and no band for zero rows or a zero stride. *Verify:* `x11::proto::request::tests::bands_respect_the_request_limit` in `src/x11/proto/request.rs`.
- **P04-AC-17** — `get_image` asks for `ZPixmap` and all planes (`0xffffffff`); `parse_image` gives the depth, the visual and the data whose length is the reply's length field in 4-byte words, and `None` for a short reply. *Verify:* `x11::proto::request::tests::get_image_and_reply` in `src/x11/proto/request.rs`.
- **P04-AC-18** — `query_extension` writes the name's length and the padded name; `parse_query_extension` gives the major opcode, first event and first error when present, and `Some(None)` when absent. *Verify:* `x11::proto::request::tests::query_extension_round_trip` in `src/x11/proto/request.rs`.
- **P04-AC-19** — SHAPE: `shape::rectangles` for kind Bounding writes operation Set, the kind and Unsorted order (bytes 4..7, all 0), the window, and the rectangles from byte 16, a too-small x clamped to `i16::MIN` and a too-large width to `u16::MAX`; `shape::clear` is a `ShapeMask` with pixmap None; `shape::parse_rectangles` reads the rectangles and returns `None` when the reply holds fewer than it counts. *Verify:* `x11::proto::request::tests::shape_requests` in `src/x11/proto/request.rs`.
- **P04-AC-20** — XKB: `use_extension` asks for version 1.0; `per_client_flags` names the core keyboard (0x100), then the change and value masks at bytes 8..16; `parse_use_extension` reads byte 1, and `parse_per_client_flags` reads bytes 8..16. *Verify:* `x11::proto::request::tests::xkb_requests` in `src/x11/proto/request.rs`.
- **P04-AC-21** — `get_keyboard_mapping` writes the first keycode and the count; `parse_keyboard_mapping` gives the keysyms per keycode and as many keysyms as the reply's length field says, `None` when the reply is shorter. *Verify:* `x11::proto::request::tests::keyboard_mapping_round_trip` in `src/x11/proto/request.rs`.
- **P04-AC-22** — `parse_modifier_mapping` gives the eight modifiers' keycode lists with zero keycodes dropped, `None` for a short reply. *Verify:* `x11::proto::request::tests::modifier_mapping_round_trip` in `src/x11/proto/request.rs`.
- **P04-AC-23** — `parse_geometry` (depth, root, signed x and y, size), `parse_translate_coordinates` (signed x and y at bytes 12..16) and `parse_window_attributes` (map state 2 as `Viewable`, override-redirect, all event masks; `None` for a short reply) read the protocol's offsets. *Verify:* `x11::proto::request::tests::geometry_translate_attributes_replies` in `src/x11/proto/request.rs`.
- **P04-AC-24** — `opcode_name` names `PutImage` (72), gives `"an extension request"` for 200 and `"a core request"` for an unnamed core opcode (5). *Verify:* `x11::proto::request::tests::opcode_names` in `src/x11/proto/request.rs`.
- **P04-AC-25** — `create_colormap` writes the new colormap's id, then the window, then the visual. *Verify:* `presents_exact_pixels_at_depth_8_via_a_non_root_visual` in `tests/xvfb.rs`.
- **P04-AC-26** — `translate_coordinates` writes the source window, then the destination window, then the position. *Verify:* `set_size_and_position_apply` in `tests/xvfb.rs`.
- **P04-AC-27** — `get_property` writes the long offset before the long length, so a read from offset 0 returns the property's value. *Verify:* `window_properties_reach_the_server` in `tests/xvfb.rs`.
- **P04-AC-28** — `event_mask::EXPOSURE` is the protocol's `Exposure` bit (1 << 15), so a window selecting it hears `Expose`. *Verify:* `exposure_is_repainted_from_the_backing_store` in `tests/xvfb.rs`.
- **P04-AC-29** — `delete_property` writes the window, then the property. *Verify:* unpinned: swapping them fails no test.
- **P04-AC-30** — `poly_fill_rectangle` clamps each rectangle to the 16-bit wire range. *Verify:* unpinned: only `shape::rectangles`' own copy of the clamping is tested.
- **P04-AC-31** — `opcode_name` gives the protocol's name for each core opcode in `opcode` except the window manager's (`ChangeSaveSet`, `ReparentWindow`, `QueryTree`, the button, key and server grabs, `AllowEvents`, `KillClient`), which fall to `"a core request"`. *Verify:* unpinned: only `PutImage` (here) and `CreateWindow` (P01-AC-7) are tested.
- **P04-AC-32** — `parse_window_attributes` reads map state 0 as `Unmapped` and 1 as `Unviewable`, and `parse_property` reads bytes-after at bytes 12..16. *Verify:* unpinned: the tests decode only map state 2 and a bytes-after of 0.
- **P04-AC-33** — `change_property` with `PropData::U16` writes format 16 and the item count. *Verify:* unpinned: the test checks only the 16-bit items' bytes, and nothing writes a 16-bit property, so writing format 8, or the byte count, fails no test.
- **P04-AC-34** — `poly_fill_rectangle` writes each rectangle's x before its y. *Verify:* unpinned: the only rectangle tested is at (0, 0), so swapping x and y fails no test.
- **P04-AC-35** — `shape::rectangles` writes the kind at byte 5 (Clip 1, Input 2), and clamps y and height as it clamps x and width. *Verify:* unpinned: the test uses kind Bounding (0) and clamps only x and width, so always writing kind 0, or not clamping y, fails no test.
- **P04-AC-36** — `per_client_flags` writes the change mask before the value mask, and `parse_per_client_flags` gives the supported flags (bytes 8..12) before the value (12..16). *Verify:* unpinned: all four are 1 in the test, so swapping either pair fails no test.
- **P04-AC-37** — `parse_geometry` reads the border width from bytes 20..22. *Verify:* unpinned: the test's border width is 0, so a parse that always gives 0 fails no test.
- **P04-AC-38** — `WindowAttributes::background_pixel` sets value-mask bit 0x0002. *Verify:* unpinned: no test sets it, so a wrong bit fails no test.

## Risks
- Only the requests and attributes the crate uses are encoded (`WindowAttributes` has seven of the protocol's
  fifteen; `ConfigureWindow` has no sibling); a new need adds an encoder here.
- There is no BIG-REQUESTS: `put_image_bands` splits images to the server's 16-bit maximum, and when not even one
  row fits it still makes one-row bands, which the server refuses with `BadLength`.
- `poly_fill_rectangle` and `shape::rectangles` each clamp rectangles to 16 bits with their own copy of the code;
  only the second is tested (P04-AC-30).
- The SHAPE and XKB encoders take the extension's major opcode from the caller (`parse_query_extension`'s answer,
  in the x11 area); nothing here checks it.
- P01's `XError` display calls `opcode_name`, and P02's tests call `client_message` and `configure_notify`: a
  change to those reaches P01-AC-7, P02-AC-6 and P02-AC-7.
- P04-AC-25 to P04-AC-28 rest on `tests/xvfb.rs` (the x11 area), which needs Xvfb; the gate sets
  `PROTOLITH_REQUIRE_XVFB=1` so that a missing Xvfb fails instead of skipping.
- Parts of the encoding are unpinned (P04-AC-29 to P04-AC-38).
