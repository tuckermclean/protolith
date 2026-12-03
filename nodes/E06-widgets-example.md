# E06 — widgets-example

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, X02, X05, G01, F01, F02, U01, U02, U03, U04, U05, U06 | none | S |

**Owns:** `examples/widgets.rs`, every widget in its default look, wired together: buttons, a toggle, sliders, a list with a scroll bar and a text field.

## Purpose
`examples/widgets.rs` (the example `widgets`; Cargo.toml gives it `required-features = ["x11", "ui",
"font-terminus-12"]`; README.md runs it with those features) shows the widgets of U03 to U06 in U01's default
`Style`, with F02's `REGULAR_12`, in a 320 × 220 window titled `protolith: widgets`, not resizable:
- `Play` and `Stop` buttons and a `Shuffle` toggle; a horizontal volume slider (0 to 100, at 70, a 10-pixel thumb);
  a vertical balance slider (0 to 20, step 1, at 10, shown as `bal -10` to `bal +10`); a 40-row list of tracks
  (`01. Track number 1` ...) with a vertical slider beside it as its scroll bar; a text field; and a status area
  that shows the last message in up to five lines of 13 bytes.
- The scroll bar runs bottom-up: its maximum is the list's last possible top row (`max_top()`), its value
  `max_top - top`; moving it scrolls the list, and a list change moves it.
- Play reports `Playing <track>` for the selected row, or `Pick a track first`; Stop reports `Stopped`; the toggle
  reports `Shuffle on`/`off`; a double-click or Enter in the list plays its row; Enter in the field selects the first track whose
  name contains the text, ignoring case (`Found ...`), or reports `No match for ...`.
- Tab moves the focus forward through Play, Stop, Shuffle, volume, list and field, Shift+Tab backward; the balance
  slider and the scroll bar are not in the Tab order, and Tab takes the focus from them, but a left press on
  either focuses it, as on any slider, and it then takes the slider keys until the next Tab or a press elsewhere.
  Escape or the close button end the program. The window is redrawn whole and presented after each event.

## Tests
No test runs the example. The gate (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`) builds it as a plain
program, as `cargo test` builds every example to check that it compiles, and does not run it;
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example widgets` builds it alone, as a test harness that holds
no tests. A compile error fails the gate with a compiler error, not a `... FAILED` line.

## Changes
none: imported

## Gate
- **E06-AC-1** — `examples/widgets.rs` compiles against the crate's public API with all features on. *Verify:* the gate's build of the example `widgets` in `examples/widgets.rs` (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example widgets` builds it alone).
- **E06-AC-2** — Every widget is drawn in the default look; the buttons, toggle, list and field report their actions in the status area, and the field's Enter finds and selects a track. *Verify:* unpinned: no test runs the example.
- **E06-AC-3** — The list and its bottom-up scroll bar stay in step whichever of the two moves. *Verify:* unpinned: no test runs the example.
- **E06-AC-4** — Tab and Shift+Tab cycle the focus over the six widgets in the Tab order; Escape or the close button end the program. *Verify:* unpinned: no test runs the example.

## Risks
- The status area cuts the message every 13 bytes, not characters: a search text with a non-ASCII character can be
  split inside it and shown with a replacement character.
- Escape always ends the program, before the focused field can take it.
- The example is checked by hand only; CI runs with `RUSTFLAGS=-D warnings`, so a warning in it fails CI's gate run
  but not a local one.
