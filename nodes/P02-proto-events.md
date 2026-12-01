# P02 — proto-events

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | P01 | P04, X02, X04, X05 | M |

**Owns:** `src/x11/proto/event.rs`, the decoding of the server's 32-byte events and of the length of every packet
the server sends.

## Purpose
`src/x11/proto/event.rs` decodes what the server sends that is not a reply or an error, with P01's bounds-checked
readers, so every decoder is total.
- `EVENT_LEN` (32) and `code`, the core event codes it names (`KEY_PRESS` 2 to `MAPPING_NOTIFY` 34, and
  `GENERIC_EVENT` 35).
- `packet_len(head)`: the length of the packet whose first bytes are `head`: 32 for errors and core events,
  `32 + 4 × length` for replies (first byte 1) and `GenericEvent`s (code 35, with or without the send-event bit),
  with checked arithmetic; `None` when `head` is too short to tell (under 8 bytes).
- `InputEvent`, the fields shared by key, button and motion events (detail, time, root, event, child, root and
  event coordinates, state), and `RawEvent`, the decoded event: the five input events, `EnterNotify` and
  `LeaveNotify` with their mode, `FocusIn`/`FocusOut`, `Expose`, `DestroyNotify`, `UnmapNotify`, `MapNotify`,
  `ReparentNotify`, `ConfigureNotify`, `PropertyNotify`, `ClientMessage` (format, type, five 32-bit words),
  `MappingNotify`, the window manager's `MapRequest` and `ConfigureRequest` (with its value mask), and `Other(code)`
  for the rest. `RawEvent::window` gives the window an event is about: the event window of input events, the
  window acted on (not the parent it was reported to) for structure and redirect events, `None` for
  `MappingNotify` and `Other`.
- `parse_event(buf)` gives an `Event`: the `RawEvent`, whether the send-event bit (0x80) was set, which is masked
  off before decoding, and the 16-bit sequence, `None` for `KeymapNotify`, the one event without one. It returns
  `None` only for a buffer under 32 bytes or one that is an error (first byte 0) or a reply (1).
- `state`, the `SETofKEYBUTMASK` bits of `InputEvent::state` (Shift, Lock, Control, Mod1 to Mod5, Button1 to
  Button5).

## Tests
The unit tests in `src/x11/proto/event.rs` (`mod tests`, 11 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- x11::proto::event::`) build events byte by byte with the helper `tests::synth`, which the
x11 area's `src/x11/connection.rs` tests use too. Two of them decode what P04's encoders build
(`request::configure_notify`, `request::client_message`). `tests/xvfb.rs` (the x11 area) decodes real events from
Xvfb through `Connection` and `Client`.

## Changes
none: imported

## Gate
- **P02-AC-1** — `packet_len` gives 32 for an error and a core event, `32 + 4 × length` (the 32-bit length at bytes 4..8) for a reply and for a `GenericEvent` with or without the send-event bit, 32 + 4 × `u32::MAX` without overflow, and `None` for a 3-byte reply head. *Verify:* `x11::proto::event::tests::packet_lengths` in `src/x11/proto/event.rs`.
- **P02-AC-2** — A `KeyPress` decodes the detail, time, root, event, the four signed coordinates and the state at the protocol's offsets, and its sequence, with `send_event` false. *Verify:* `x11::proto::event::tests::key_press_carries_every_field` in `src/x11/proto/event.rs`.
- **P02-AC-3** — Codes 3 to 8 decode as `KeyRelease`, `ButtonPress`, `ButtonRelease`, `MotionNotify`, `EnterNotify` and `LeaveNotify`. *Verify:* `x11::proto::event::tests::input_event_codes` in `src/x11/proto/event.rs`.
- **P02-AC-4** — `LeaveNotify`'s mode is byte 30. *Verify:* `x11::proto::event::tests::crossing_mode_is_decoded` in `src/x11/proto/event.rs`.
- **P02-AC-5** — `Expose` (window, area, count), `ConfigureNotify` (the window at bytes 8..12, signed position, size), `DestroyNotify`, `UnmapNotify`, `MapNotify`, `ReparentNotify` (window, parent), `FocusIn` (window, mode), `FocusOut` (window), `PropertyNotify` (window, atom, state) and `MappingNotify` (request, first keycode, count) decode their fields at the protocol's offsets. *Verify:* `x11::proto::event::tests::structure_events` in `src/x11/proto/event.rs`.
- **P02-AC-6** — `MapRequest` decodes parent and window, and its `window()` is the window, not the parent; `ConfigureRequest` decodes every field (stack mode from byte 1, value mask from bytes 26..28); the synthetic `ConfigureNotify` that P04's `configure_notify` builds decodes back to its values. *Verify:* `x11::proto::event::tests::window_manager_events` in `src/x11/proto/event.rs`.
- **P02-AC-7** — A `ClientMessage` built by P04's `client_message` decodes back to its window, format 32, type and five data words. *Verify:* `x11::proto::event::tests::client_message_matches_the_encoder` in `src/x11/proto/event.rs`.
- **P02-AC-8** — The send-event bit is reported in `send_event` and masked off, so a sent `Expose` decodes as `Expose`. *Verify:* `x11::proto::event::tests::send_event_bit_is_reported_and_masked` in `src/x11/proto/event.rs`.
- **P02-AC-9** — `KeymapNotify` has no sequence (`None`) and decodes as `Other(11)`. *Verify:* `x11::proto::event::tests::keymap_notify_has_no_sequence` in `src/x11/proto/event.rs`.
- **P02-AC-10** — `parse_event` returns `None` for an error packet, a reply packet and a 31-byte buffer, and decodes an unknown code as `Other(code)`. *Verify:* `x11::proto::event::tests::non_events_and_short_buffers` in `src/x11/proto/event.rs`.
- **P02-AC-11** — `parse_event`, `packet_len` and P01's `XError::parse` never panic on 5000 random 32-byte buffers. *Verify:* `x11::proto::event::tests::random_bytes_never_panic` in `src/x11/proto/event.rs`.
- **P02-AC-12** — `packet_len` returns `None` for a head under 8 bytes that is not a reply. *Verify:* unpinned: only a short reply head is tested.
- **P02-AC-13** — `EnterNotify`'s mode is byte 30. *Verify:* unpinned: the only `EnterNotify` tested has mode 0 in an all-zero buffer.
- **P02-AC-14** — `RawEvent::window` gives the event window (not the child) of input and crossing events. *Verify:* unpinned: only `MapRequest`'s `window()` is tested directly.
- **P02-AC-15** — `FocusOut`'s mode is byte 8, so a grab's focus-out (mode 1) is told apart. *Verify:* `x11::connection::tests::close_request_and_focus_and_crossing` in `src/x11/connection.rs`.
- **P02-AC-16** — `InputEvent::child` is read from bytes 16..20. *Verify:* unpinned: the only `KeyPress` tested has child 0, so a decoder that always gives 0 fails no test.

## Risks
- Only the events the crate selects are decoded; anything else is `Other(code)`, with its fields dropped, and
  `GenericEvent` bodies (`packet_len` measures them) are never decoded.
- The decoders read little-endian only: a server is always asked for `'l'` at setup (P03), so a big-endian wire
  is never seen.
- The test helper `tests::synth` is `pub(crate)` and shared with the x11 area's tests; changing its signature
  changes `src/x11/connection.rs` too.
- Two tests rely on P04's encoders (`client_message`, `configure_notify`), while P04 uses this file's `EVENT_LEN`
  and `code`; the graph records only P04 → P02.
- Some decoding is unpinned (P02-AC-12 to P02-AC-14, P02-AC-16), and `FocusOut`'s mode rests on a test of the x11
  area (P02-AC-15).
