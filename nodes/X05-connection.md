# X05 — connection

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, P01, P02, P03, P04, X01, X02, X03, X04 | C04, E01, E02, E04, E05, E06, E07, F04, R01, R02, R03, T01, U03, U04, U05, U06, X07 | L |

**Owns:** `src/x11/connection.rs`, `Connection`: windows you present pixels to and the events they get;
`src/x11/mod.rs`, the root of `x11`; `tests/xvfb.rs`, the end-to-end tests against real Xvfb servers; and
`tests/xauth.rs`, the `.Xauthority` lookup end to end.

## Purpose
`src/x11/connection.rs` is the layer most programs use (`x11::{Connection, Event, MouseButton, MouseButtons,
Waker, WindowId, WindowOptions}`), built on X04's `Client`.
- Opening: `open` (`$DISPLAY`), `open_display(name, auth)` and `with_client` choose the screen's TrueColor visual
  (P03; a non-root one gets its own colormap), its image format and C01's pixel format, then send every startup
  request before reading a reply: the atoms the crate uses, SHAPE and XKB presence, the keyboard and modifier
  maps (X02's `Keymap`) and the root's attributes (a window manager is running when some client selects
  `SubstructureRedirect` on the root). With XKB present it asks for detectable autorepeat.
- Windows: `WindowOptions` (size, title, class, position, decorations, resizable, always on top, visible,
  override-redirect, parent, frame, transient-for) and `create_window`, which creates the window with a backing
  pixmap and GC (the pixmap filled black), sets a top-level window's ICCCM and EWMH properties (`WM_NAME` in
  Latin-1, `_NET_WM_NAME` in UTF-8, the icon names, `WM_CLASS`, `WM_PROTOCOLS` with `WM_DELETE_WINDOW`,
  `_NET_WM_PID`, `WM_CLIENT_MACHINE`, `WM_NORMAL_HINTS` with static gravity, and as asked
  `WM_TRANSIENT_FOR`, `_MOTIF_WM_HINTS` and `_NET_WM_STATE_ABOVE`), maps it if visible, and returns any error the
  server reports for it (cleaning up). Then `destroy_window` (the window id is reused only after its
  `DestroyNotify`), `show`, `hide`, `set_title`, `set_position`, `set_size`, `raise`, `focus`,
  `set_always_on_top`, `minimize` (ICCCM `WM_CHANGE_STATE`), `set_decorations`, `set_icon` (`_NET_WM_ICON`),
  `set_shape`/`clear_shape` (P04's SHAPE requests, X03's rectangles), `bell`, `window_position`,
  `begin_drag_move` (`_NET_WM_MOVERESIZE` when the window manager supports it, else following the pointer
  itself), and the queries `pixel_format`, `depth`, `screen_size`, `has_window_manager`, `root`,
  `supports_shape`, `window_size`, `keymap` and `client`.
- Pixels: `present` and `present_rect` convert the frame's clipped area (C01) into a reused scratch buffer, upload
  it to the backing pixmap in `PutImage` bands that fit the server's maximum request (P04's `put_image_bands`),
  and copy it to the window; exposures are repainted from the pixmap, so there is no redraw event. `scroll`
  moves pixels inside an area on the server; `read_pixels` reads the backing pixmap back as `0x00RRGGBB`.
- Events: `poll_event`, `wait_event` and `wait_event_timeout` turn the protocol's events into `Event`s: `Key`
  (X02's decoding; autorepeat flagged, from XKB's detectable autorepeat or from Release+Press pairs with one
  timestamp), `Button`, `Scroll` (buttons 4 to 7), `Motion` (bursts coalesced), `PointerEntered`/`PointerLeft`
  and `Focused` (grab crossings skipped), `Resized` (the backing pixmap regrown, bursts coalesced),
  `CloseRequested`, `Destroyed`, `Wake` and `Error` (an error for a request without a reply). With no window
  manager a window takes the keyboard focus each time it is mapped. A `MappingNotify` reloads the keymap.
- Window management: `become_window_manager` selects `SubstructureRedirect` on the root (the server's `Access`
  error when another client holds it); from then on events about other clients' windows come as
  `Event::Foreign`, and a `frame(true)` window redirects its children's requests to this connection.
- `Waker` (from `waker`) wakes a blocked wait from another thread through a second connection, sending a client
  message to an input-only window; wakes not yet read collapse into one.

`src/x11/mod.rs` documents the three layers, declares `client`, `connection`, `display` (X01), `keyboard` (X02),
`proto` (P01 to P04), `shape` (X03) and, for tests only, `fake` (X04), and re-exports `Client`, `Cookie`,
`Message`, the `Connection` types, `Auth`, `DisplayName`, `Key` and `Modifiers`.

## Tests
The unit tests in `src/x11/connection.rs` (`mod tests`, 42 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- x11::connection::`) run `Connection` against X04's fake server and inspect the requests it
logged, building events with P02's `tests::synth`. `tests/xvfb.rs` (31 tests: `--test xvfb`) starts an Xvfb per
test (`-displayfd`, so they run in parallel) and checks pixels by reading the window back with `GetImage`, sends
input with XTEST, and cross-checks properties with `xprop` when it is installed (CI installs it); two of its tests
(`text_field_takes_real_keys_and_clicks`, `widgets_take_real_pointer_input`) drive the `ui` widgets and need the
`ui` feature. `tests/xauth.rs` (1 test: `--test xauth`) is a binary of its own because it sets `$XAUTHORITY`.
Without Xvfb these tests skip, unless `PROTOLITH_REQUIRE_XVFB` is set, as the gate does.

## Changes
none: imported

## Gate
- **X05-AC-1** — Opening on a depth-24 TrueColor screen gives depth 24, `XRGB8888`, SHAPE support, no window manager, the interned `WM_DELETE_WINDOW`, and a keymap built from the server's maps (Num Lock on Mod2). *Verify:* `x11::connection::tests::opening_reads_everything_in_one_round_trip` in `src/x11/connection.rs`.
- **X05-AC-2** — On an 8-bit PseudoColor root, the 8-bit TrueColor visual is chosen, a colormap is created for it, and windows are created with that visual and with the colormap and border-pixel bits in their value mask. *Verify:* `x11::connection::tests::pseudocolor_root_gets_a_truecolor_visual_and_colormap` in `src/x11/connection.rs`.
- **X05-AC-3** — A top-level window gets `WM_NAME` in Latin-1 (`?` for what Latin-1 lacks), `_NET_WM_NAME` in UTF-8, `WM_CLASS` as `instance\0class\0`, `WM_PROTOCOLS` holding `WM_DELETE_WINDOW`, and `_NET_WM_PID` with the process id. *Verify:* `x11::connection::tests::create_window_sets_wm_properties` in `src/x11/connection.rs`.
- **X05-AC-4** — A positioned, fixed-size window's `WM_NORMAL_HINTS` has the flags USPosition, PPosition, PMinSize, PMaxSize and PWinGravity, the position, static gravity (10), and its size as both minimum and maximum. *Verify:* `x11::connection::tests::create_window_sets_wm_properties` in `src/x11/connection.rs`.
- **X05-AC-5** — With decorations off `_MOTIF_WM_HINTS` is flags 2 with decorations 0; with always-on-top `_NET_WM_STATE` holds `_NET_WM_STATE_ABOVE`; `CreateWindow` carries the x position and the width; a visible window is mapped once; the backing pixmap is filled once. *Verify:* `x11::connection::tests::create_window_sets_wm_properties` in `src/x11/connection.rs`.
- **X05-AC-6** — A window created hidden is not mapped until `show`, which maps it. *Verify:* `x11::connection::tests::hidden_windows_are_not_mapped_until_shown` in `src/x11/connection.rs`.
- **X05-AC-7** — A width or height of 0 or above 32767 is `Error::InvalidArgument`, and no `CreateWindow` is sent. *Verify:* `x11::connection::tests::invalid_sizes_are_rejected_before_the_server` in `src/x11/connection.rs`.
- **X05-AC-8** — When the server fails part of a window's creation, `create_window` returns that error (`Error::X`), the error is not also delivered as an event, and the window is destroyed. *Verify:* `x11::connection::tests::create_window_reports_server_errors_synchronously` in `src/x11/connection.rs`.
- **X05-AC-9** — A failed `create_window` leaves an event already queued for another window in the queue. *Verify:* `x11::connection::tests::a_failed_create_keeps_unrelated_queued_events` in `src/x11/connection.rs`.
- **X05-AC-10** — `present` puts the converted pixels (`XRGB8888` as B, G, R, 0) into the window's backing pixmap, then copies the frame's area from the pixmap to the window. *Verify:* `x11::connection::tests::present_uploads_to_the_pixmap_and_copies_to_the_window` in `src/x11/connection.rs`.
- **X05-AC-11** — `present_rect` uploads only its area: a `PutImage` of that size at that place, holding that many pixels. *Verify:* `x11::connection::tests::present_rect_sends_only_the_area` in `src/x11/connection.rs`.
- **X05-AC-12** — Under a small maximum request (4096 words) a 275 × 116 frame goes up in several `PutImage`s, none past the maximum, whose rows add up to the frame's height. *Verify:* `x11::connection::tests::present_bands_under_a_small_request_limit` in `src/x11/connection.rs`.
- **X05-AC-13** — On a 16-bit server with MSB-first image byte order, pixels are sent as big-endian RGB565. *Verify:* `x11::connection::tests::present_converts_to_16_bit_and_big_endian_servers` in `src/x11/connection.rs`.
- **X05-AC-14** — Presenting to a window the connection does not know is `Error::InvalidArgument`. *Verify:* `x11::connection::tests::present_to_unknown_window_is_an_error` in `src/x11/connection.rs`.
- **X05-AC-15** — An `Expose` makes the connection send a `CopyArea` of the exposed rectangle, at its place, to the window, and surfaces no event. *Verify:* `x11::connection::tests::expose_repaints_from_the_backing_pixmap` in `src/x11/connection.rs`.
- **X05-AC-16** — With no window manager, a window's `MapNotify` makes the connection send a `SetInputFocus`, only one for two `MapNotify`s in a row. *Verify:* `x11::connection::tests::map_without_wm_takes_focus_once` in `src/x11/connection.rs`.
- **X05-AC-17** — With no window manager, a window unmapped and mapped again takes the focus again. *Verify:* `x11::connection::tests::reshowing_a_window_without_a_wm_refocuses_it` in `src/x11/connection.rs`.
- **X05-AC-18** — When the root's event masks include `SubstructureRedirect`, `has_window_manager` is true and a mapped window leaves the focus to the window manager. *Verify:* `x11::connection::tests::map_with_wm_leaves_focus_to_it` in `src/x11/connection.rs`.
- **X05-AC-19** — A key press becomes `Event::Key` with its window, the key and keysym decoded with the event's modifiers (Shift+`a` is `A`), the keycode, pressed, not a repeat, and the modifiers; with Num Lock's bit a keypad key types its digit. *Verify:* `x11::connection::tests::keys_decode_with_modifiers` in `src/x11/connection.rs`.
- **X05-AC-20** — Without detectable autorepeat, a release followed by a press of the same key with the same timestamp, read together, becomes one press flagged `repeat`; a last release, with nothing after it, is a release. *Verify:* `x11::connection::tests::autorepeat_pairs_become_one_repeat_press` in `src/x11/connection.rs`.
- **X05-AC-21** — With detectable autorepeat, a press of a key already held is a repeat, and after its release a press is a fresh one. *Verify:* `x11::connection::tests::with_detectable_autorepeat_a_press_of_a_held_key_is_a_repeat` in `src/x11/connection.rs`.
- **X05-AC-22** — Buttons 1 and 9 are `Button` events (`Left`, `Forward`) with window and root coordinates, modifiers and the server's time; buttons 5 and 6 are `Scroll` with `dy` 1 and `dx` -1 on press, and button 5's release is swallowed. *Verify:* `x11::connection::tests::buttons_wheel_and_motion` in `src/x11/connection.rs`.
- **X05-AC-23** — A burst of motion events read together becomes one `Motion` at the newest position, with the buttons held, and the event after the burst still arrives. *Verify:* `x11::connection::tests::buttons_wheel_and_motion` in `src/x11/connection.rs`.
- **X05-AC-24** — A `WM_DELETE_WINDOW` client message is `CloseRequested`; a normal focus-in is `Focused` true while a grab's focus-out is not reported; entering and leaving are `PointerEntered` (with the position) and `PointerLeft`. *Verify:* `x11::connection::tests::close_request_and_focus_and_crossing` in `src/x11/connection.rs`.
- **X05-AC-25** — A leave caused by a grab (`NotifyGrab`) is not reported. *Verify:* `x11::connection::tests::grab_crossings_are_not_reported` in `src/x11/connection.rs`.
- **X05-AC-26** — A `ConfigureNotify` of the same size reports nothing; a burst read together reports one `Resized` with the last size, which `window_size` gives; a second resize before the first is read replaces it in the queue; each new size gets a new backing pixmap and frees one. *Verify:* `x11::connection::tests::resize_replaces_the_backing_pixmap_and_collapses` in `src/x11/connection.rs`.
- **X05-AC-27** — An error for a request without a reply arrives as `Event::Error`. *Verify:* `x11::connection::tests::async_errors_become_events` in `src/x11/connection.rs`.
- **X05-AC-28** — `set_shape` sends SHAPE's `ShapeRectangles` (minor 1) and `clear_shape` its `ShapeMask` (minor 2), with the major opcode the server gave; without SHAPE, `set_shape` is `Error::Unsupported`. *Verify:* `x11::connection::tests::shape_requests_use_the_extension_opcode` in `src/x11/connection.rs`.
- **X05-AC-29** — Without a window manager, `begin_drag_move` moves the window by the pointer's movement from where the drag began, and once the button is released a motion moves nothing. *Verify:* `x11::connection::tests::drag_without_wm_moves_the_window_itself` in `src/x11/connection.rs`.
- **X05-AC-30** — With a window manager that lists `_NET_WM_MOVERESIZE` in `_NET_SUPPORTED`, `begin_drag_move` ungrabs the pointer and sends the root a `_NET_WM_MOVERESIZE` message with the root position, move (8) and the button. *Verify:* `x11::connection::tests::drag_with_wm_hands_over_via_moveresize` in `src/x11/connection.rs`.
- **X05-AC-31** — For a mapped window under a window manager, `set_always_on_top(true)` sends one `SendEvent`, whose message's first datum is 1 (add). *Verify:* `x11::connection::tests::always_on_top_when_mapped_asks_the_wm` in `src/x11/connection.rs`.
- **X05-AC-32** — For a mapped window under a window manager, `minimize` sends the root a `WM_CHANGE_STATE` message for the window with `IconicState` (3); for a window the connection does not know it is an error; with no window manager and the window not mapped it sends nothing. *Verify:* `x11::connection::tests::minimize_asks_the_wm_and_needs_one` in `src/x11/connection.rs`.
- **X05-AC-33** — A window created with a parent is created inside it, at its position, and gets none of the top-level properties (`WM_NAME`, `WM_CLASS`, `WM_NORMAL_HINTS`, `WM_PROTOCOLS`). *Verify:* `x11::connection::tests::a_child_window_has_its_parent_and_no_top_level_properties` in `src/x11/connection.rs`.
- **X05-AC-34** — `set_size` on a fixed-size window rewrites `WM_NORMAL_HINTS` with the new width as minimum and maximum and keeps USPosition and the last position asked for, which `set_position` updates. *Verify:* `x11::connection::tests::resizing_keeps_the_position_hint` in `src/x11/connection.rs`.
- **X05-AC-35** — A transient window's `WM_TRANSIENT_FOR` is its owner's id (type `WINDOW`, format 32); `window_position` translates the window's origin to the root, and for a window the connection does not know is an error. *Verify:* `x11::connection::tests::transient_owner_and_position` in `src/x11/connection.rs`.
- **X05-AC-36** — `set_icon` writes `_NET_WM_ICON` in format 32 as width, height, then each pixel with alpha 0xff. *Verify:* `x11::connection::tests::icon_property_is_argb_with_size_prefix` in `src/x11/connection.rs`.
- **X05-AC-37** — `destroy_window` sends one `FreeGC`, one `FreePixmap` and one `DestroyWindow`; afterwards `window_size` and a second `destroy_window` are errors. *Verify:* `x11::connection::tests::destroy_frees_resources_and_forgets_the_window` in `src/x11/connection.rs`.
- **X05-AC-38** — Without `become_window_manager`, input and focus events for windows the connection did not create are ignored. *Verify:* `x11::connection::tests::events_for_foreign_windows_are_ignored` in `src/x11/connection.rs`.
- **X05-AC-39** — A destroyed window's id is not reused until its `DestroyNotify` arrives, its late events do not reach the window created meanwhile, and once it arrives the id is reused. *Verify:* `x11::connection::tests::a_recycled_id_is_not_hit_by_the_old_windows_destroy_notify` in `src/x11/connection.rs`.
- **X05-AC-40** — A window destroyed by another client is reported as `Event::Destroyed` and forgotten. *Verify:* `x11::connection::tests::a_window_destroyed_by_someone_else_is_reported` in `src/x11/connection.rs`.
- **X05-AC-41** — `present_rect` clips its area to the window and to the frame, so areas that overhang either send well-formed `PutImage`s (no `BadLength`) and an area outside the frame sends none. *Verify:* `x11::connection::tests::present_rect_overhanging_everything_sends_well_formed_requests` in `src/x11/connection.rs`.
- **X05-AC-42** — `scroll` copies within its area only: scrolling `(10,0) 20×20` by -5 copies from x 15 to x 10, 15 wide. *Verify:* `x11::connection::tests::scroll_copies_only_within_the_area` in `src/x11/connection.rs`.
- **X05-AC-43** — Wakes read together collapse into one `Event::Wake`, even with another event between them. *Verify:* `x11::connection::tests::pending_wakes_collapse_even_with_events_between` in `src/x11/connection.rs`.
- **X05-AC-44** — A connection built over a socket (no display name) cannot make a `Waker`: `Error::Unsupported`. *Verify:* `x11::connection::tests::waker_needs_a_named_display` in `src/x11/connection.rs`.
- **X05-AC-45** — A keyboard `MappingNotify` makes the connection fetch the keyboard map again. *Verify:* `x11::connection::tests::mapping_notify_reloads_the_keymap` in `src/x11/connection.rs`.
- **X05-AC-46** — At depth 24, a 97 × 61 frame shows on the window exactly, and `read_pixels` reads the same pixels back. *Verify:* `presents_exact_pixels_at_depth_24` in `tests/xvfb.rs`.
- **X05-AC-47** — At depth 16, the upload uses the server's padded row stride, the window shows the frame quantized to RGB565, and `read_pixels` gives the same, its 5- and 6-bit channels widened to 8 bits. *Verify:* `presents_exact_pixels_at_depth_16` in `tests/xvfb.rs`.
- **X05-AC-48** — On an 8-bit PseudoColor Xvfb, a window on the 8-bit TrueColor visual with its own colormap shows the frame quantized exactly. *Verify:* `presents_exact_pixels_at_depth_8_via_a_non_root_visual` in `tests/xvfb.rs`.
- **X05-AC-49** — A 640 × 480 frame (1.2 MB, past the server's 256 KB request limit) shows exactly, every band uploaded. *Verify:* `large_frames_are_banded_under_the_request_limit` in `tests/xvfb.rs`.
- **X05-AC-50** — On a real server, `present_rect` changes only its area of the window. *Verify:* `present_rect_updates_only_its_area` in `tests/xvfb.rs`.
- **X05-AC-51** — On a real server, `scroll` by -10 rows moves the pixels up and leaves the uncovered rows as they were. *Verify:* `scroll_moves_pixels_on_the_server` in `tests/xvfb.rs`.
- **X05-AC-52** — A window covered by another and uncovered shows its pixels again, repainted from the backing pixmap. *Verify:* `exposure_is_repainted_from_the_backing_store` in `tests/xvfb.rs`.
- **X05-AC-53** — On a real server the window's `_NET_WM_NAME` and `WM_CLASS` read back as set, and `xprop` reads its name, class, `WM_PROTOCOLS`, minimum and maximum size and `_NET_WM_PID`. *Verify:* `window_properties_reach_the_server` in `tests/xvfb.rs`.
- **X05-AC-54** — On a real server the window's bounding region after `set_shape` covers exactly the mask's pixels, and after `clear_shape` is the whole window. *Verify:* `shape_reaches_the_server` in `tests/xvfb.rs`.
- **X05-AC-55** — With no window manager, a mapped window gets the focus, and keys typed with XTEST arrive as `Event::Key` for it, decoded with Shift held (`a`, `A`). *Verify:* `keyboard_input_with_shift` in `tests/xvfb.rs`.
- **X05-AC-56** — On a real server, pointer motion carries window coordinates, button events carry window and root coordinates and the server's timestamps (a press then its release), and button 5 scrolls down. *Verify:* `pointer_input_arrives_with_window_and_root_coordinates` in `tests/xvfb.rs`.
- **X05-AC-57** — On a real server with no window manager, a drag begun at the press moves the window with the pointer. *Verify:* `drag_move_without_a_window_manager` in `tests/xvfb.rs`.
- **X05-AC-58** — A `WM_DELETE_WINDOW` message sent by another client arrives as `CloseRequested`. *Verify:* `close_request_from_another_client` in `tests/xvfb.rs`.
- **X05-AC-59** — A window resized by another client reports `Resized` and then presents a frame of the new size exactly. *Verify:* `resize_from_outside_is_reported_and_presentable` in `tests/xvfb.rs`.
- **X05-AC-60** — On a real server, `set_size` resizes a fixed-size window (`Resized` with the new size), `set_position` moves it, `window_position` agrees with a raw `TranslateCoordinates`, and a window created at a position is there. *Verify:* `set_size_and_position_apply` in `tests/xvfb.rs`.
- **X05-AC-61** — A `Waker` used from another thread, which then exits, makes a blocked `wait_event` return `Event::Wake`. *Verify:* `waker_interrupts_a_blocking_wait_from_another_thread` in `tests/xvfb.rs`.
- **X05-AC-62** — A `MapWindow` of a window that does not exist surfaces as `Event::Error` with `BadWindow`, the opcode and the bad id. *Verify:* `async_errors_surface_as_events` in `tests/xvfb.rs`.
- **X05-AC-63** — A window created right after another is destroyed gets no stale focus-out and stays presentable. *Verify:* `a_recreated_window_survives_its_predecessors_late_events` in `tests/xvfb.rs`.
- **X05-AC-64** — On a real server, `present_rect` areas that overhang the window or the frame draw only their visible part, with no error. *Verify:* `present_rect_clips_areas_that_overhang_the_window_or_frame` in `tests/xvfb.rs`.
- **X05-AC-65** — On a real server, scrolling a sub-area leaves every pixel outside it as it was, on the window and in the backing pixmap. *Verify:* `scrolling_a_sub_area_leaves_everything_outside_it_alone` in `tests/xvfb.rs`.
- **X05-AC-66** — With no window manager, `set_icon`, `set_decorations` and `set_always_on_top` write `_NET_WM_ICON`, `_MOTIF_WM_HINTS` and `_NET_WM_STATE` directly, and turning the last two back empties the state and sets decorations to 1. *Verify:* `icon_decorations_and_always_on_top_reach_the_server` in `tests/xvfb.rs`.
- **X05-AC-67** — A key held past the server's autorepeat delay arrives as one press, presses flagged `repeat` with no releases between, and one release. *Verify:* `caps_lock_and_server_autorepeat` in `tests/xvfb.rs`.
- **X05-AC-68** — `become_window_manager` succeeds once and makes `has_window_manager` true; a second connection's attempt fails with `Access` (code 10); an application's `MapWindow` then reaches the window manager as `Event::Foreign` `MapRequest`. *Verify:* `a_window_manager_frames_a_window_and_the_save_set_rescues_it` in `tests/xvfb.rs`.
- **X05-AC-69** — A `frame(true)` window receives its reparented child's resize as `Event::Foreign` `ConfigureRequest` (not applied), its own resize still arrives as `Resized`, and when the window manager disconnects the save set puts the child back on the root. *Verify:* `a_window_manager_frames_a_window_and_the_save_set_rescues_it` in `tests/xvfb.rs`.
- **X05-AC-70** — `x11` re-exports `Client`, `Message`, `Connection`, `Event`, `MouseButton`, `WindowId`, `WindowOptions`, `Auth`, `DisplayName` and `Key`, which the Xvfb tests import. *Verify:* `raw_client_sees_raw_events` in `tests/xvfb.rs`.
- **X05-AC-71** — A TrueColor root visual gets no colormap of its own. *Verify:* unpinned: `opening_reads_everything_in_one_round_trip` checks the fake's log before the buffered `CreateColormap` is flushed, so creating one fails no test.
- **X05-AC-72** — Opening sends every startup query (the atoms, SHAPE, XKB, the keyboard and modifier maps, the root's attributes) before waiting for the first reply: one round trip, and with XKB present a second one for detectable autorepeat. *Verify:* unpinned: no test counts round trips.
- **X05-AC-73** — Errors that `create_window`'s own cleanup causes are dropped, and only those. *Verify:* unpinned: the fake fails no cleanup request.
- **X05-AC-74** — Without a window manager, `begin_drag_move` stops at the button's release and also at a motion with no button held, each on its own. *Verify:* unpinned: either check alone passes the tests, and on a real server the pointer leaves the window after the release.
- **X05-AC-75** — `minimize` sends nothing for an unmapped window under a window manager, nor for a mapped one without a window manager. *Verify:* unpinned: the test's window without a window manager is also unmapped, so either check alone passes.
- **X05-AC-76** — With XKB present, opening asks it for detectable autorepeat. *Verify:* unpinned: without it the Release+Press pairs are recognized and the real-server test passes too.
- **X05-AC-77** — A `Waker`'s second connection uses the first one's credentials. *Verify:* unpinned: the Xvfb tests' servers need none.
- **X05-AC-78** — `set_title`, `hide`, `raise`, `focus` and `bell` (clamped to -100..=100) send their requests; `set_always_on_top(false)` under a window manager removes (0) the state, and without one a mapped window set on top is also raised. *Verify:* unpinned: no test calls them or checks those branches (`icon_decorations_and_always_on_top_reach_the_server` takes the raise branch without checking it).
- **X05-AC-79** — Buttons 2, 3 and 8 are `Middle`, `Right` and `Back`, others `Other(n)`; button 4 scrolls up and button 7 right. *Verify:* unpinned: only buttons 1, 5, 6 and 9 are tested.
- **X05-AC-80** — Focus changes while grabbed (mode 3) are reported; a pointer `MappingNotify` does not reload the keymap; positions outside the 16-bit range are clamped. *Verify:* unpinned: no test sends them.
- **X05-AC-81** — After `become_window_manager`, unmapping, destruction, property changes, client messages and grabbed input of other clients' windows arrive as `Event::Foreign`. *Verify:* unpinned: only `MapRequest` and `ConfigureRequest` are tested.
- **X05-AC-82** — A top-level window gets `WM_ICON_NAME`, `_NET_WM_ICON_NAME` and `WM_CLIENT_MACHINE`. *Verify:* unpinned: no test reads them.
- **X05-AC-83** — `CreateWindow` carries the height asked for: a 20 × 40 window shows all 40 rows. *Verify:* `scroll_moves_pixels_on_the_server` in `tests/xvfb.rs`.
- **X05-AC-84** — `destroy_window` frees the window's own GC and pixmap, whose ids the next window then reuses. *Verify:* `a_recreated_window_survives_its_predecessors_late_events` in `tests/xvfb.rs`.
- **X05-AC-85** — The Release+Press pair must share its timestamp, key and window: a release followed by a press at another time, or of another key or window, is a release and then a press. *Verify:* unpinned: the test's one pair matches in all three, and its other release has nothing after it, so dropping any one comparison fails no test.
- **X05-AC-86** — `begin_drag_move`'s `_NET_WM_MOVERESIZE` message gives source 1 (an application). *Verify:* unpinned: the test does not read the message's fifth datum, so any source fails no test.
- **X05-AC-87** — `set_always_on_top`'s message to a window manager goes to the root, has the type `_NET_WM_STATE` and names `_NET_WM_STATE_ABOVE`. *Verify:* unpinned: the test reads only the first datum, so sending it to the window, or with another type or state, fails no test.
- **X05-AC-88** — `set_size` on a fixed-size window writes the new height as minimum and maximum too. *Verify:* unpinned: the test checks only the widths (hints 5 and 7), so writing the width in place of the height fails no test.
- **X05-AC-89** — `Event::Motion` carries the pointer's root coordinates. *Verify:* unpinned: no test reads a motion's `root_x` or `root_y`, so giving the window coordinates there fails no test.
- **X05-AC-90** — The release of a scroll button other than 5 (4, 6 or 7) is swallowed too. *Verify:* unpinned: only button 5's release is sent, so making button 6's release scroll fails no test.

## Risks
- `present` converts the whole clipped area into a scratch buffer kept for reuse, then copies each band into a
  request; SPEC.md's issue #1 work (part A) replaces that with bands written straight into the client's buffer.
- The `Xvfb` tests need `Xvfb` (and `xprop` for its cross-checks, which are skipped without it); the gate sets
  `PROTOLITH_REQUIRE_XVFB=1` so that a missing Xvfb fails instead of skipping. Two tests skip a part on a server
  that does not do it: `tcp_display_connects` when Xvfb does not listen on TCP, and the autorepeat half of
  `caps_lock_and_server_autorepeat` (X05-AC-67) when the server does not autorepeat XTEST keys; neither skipped here.
- A lost wake would hang `waker_interrupts_a_blocking_wait_from_another_thread`; its watchdog exits the test
  process (code 101) after 10 seconds instead.
- `tests/xvfb.rs` imports `canvas` (G01), `font` (F01) and `ui` (U01 to U07) for its two tests of those
  features only; under the owner's rule (a node takes deps only from its code's `use` lines) these test-only
  imports are not deps. Other nodes' criteria cite those tests (X02-AC-13); changing them changes this node's file.
- Other nodes' criteria cite tests of `tests/xvfb.rs` and `tests/xauth.rs` (P01, P04, X01, X02, X04) and of
  `src/x11/connection.rs` (P02-AC-15, P03-AC-14, X04-AC-34); renaming or weakening one of those tests changes
  their evidence.
- The unit tests reach into `Connection`'s private fields (`atoms`, `visual`, `events`, `detectable_repeat`,
  `wake_window`) and call `handle` directly.
- Parts of the connection are unpinned (X05-AC-71 to X05-AC-82, X05-AC-85 to X05-AC-90).
