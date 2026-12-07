# U06 — list

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, G01, F01, U01, X02, X05 | E06, T01 | M |

**Owns:** `src/ui/list.rs`, `List`: scrolling rows of text with one selected (a playlist, a file picker), its input and its default look.

## Purpose
`src/ui/list.rs` (`ui::list`, re-exported by U01 as `ui::List`):
- `List` has public `items: Vec<String>`, edited freely: the selection and the scroll position are kept in range
  when read. `new(rect, row_height)` (empty, the row height at least 1), `rect`/`set_rect`, `row_height`,
  `selected`, `select(row)` (an `Option<usize>`: `None`, or an out-of-range row, selects nothing; a selected row is
  scrolled into view), `top`
  (the first row shown) and `set_top` (both clamped to `max_top`), `visible_rows` (whole rows that fit),
  `max_top` (the last row at the bottom), `row_at(x, y)` (the row under a point, partly shown rows included),
  `is_focused`/`set_focused`, `is_enabled`/`set_enabled`. A scroll bar is a vertical U04 `Slider` over `max_top`
  kept in step through `top` and `set_top`.
- With `x11`, `handle(event)` takes X05's `Event`s. A left press inside focuses it (U01's `click_focus`); on a row
  it selects the row (`Changed`, or `Redraw` when already selected), and a second press on the same row within
  U01's `DOUBLE_CLICK_MS` of server time (wrapping) answers `Submit`; a third press starts over. The wheel over
  the list scrolls three rows a notch (`Redraw`, or `Ignored` when it cannot move). When focused and not empty,
  X02's Up/Down, Page Up/Down (the visible rows less one, at least one), Home and End move the selection (with
  none, Down, Page Up/Down and Home start at the first row, Up at the last), and Enter answers `Submit` when a row
  is selected. A disabled list answers `Ignored` to everything.
- `draw(canvas, font, style)`, the default look on a G01 `Canvas`: `background`, every row at least partly visible
  drawn in F01 `Font` 2 pixels from the left and centred in its row, the selected row on `accent` in
  `accent_text` (`shadow` text when disabled), clipped to the list, and U01's focus ring when focused.

## Tests
The unit tests in `src/ui/list.rs` (`mod tests`, 7 tests, 4 of them in `mod input` with `x11`:
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib -- ui::list::`), on a 40 × 35 list of 10-pixel rows
(three whole rows and part of a fourth), with U01's `Blocks` font, `STYLE` and event builders.
`widgets_take_real_pointer_input` in `tests/xvfb.rs` (X05) double-clicks a row timed by a real server's clock.

## Changes
none: imported

## Gate
- **U06-AC-1** — On a 35-pixel list of 10-pixel rows over 10 items, `visible_rows` is 3 and `max_top` 7; `row_at` gives row 0 for y = 0 and 9, row 1 for y = 10, row 3 (partly shown) for y = 34, and `None` below or right of the list and below the last item; after `set_top(99)`, `top` is 7 and y = 25 is row 9; a row height of 0 becomes 1. *Verify:* `ui::list::tests::geometry` in `src/ui/list.rs`.
- **U06-AC-2** — `select` scrolls the row into view: down so it is the last whole row (row 5 gives top 3), up so it is the first (row 1 gives top 1), not at all when it is visible; selecting past the end selects nothing; after the items shrink, `selected` drops a row past the end and `top` is clamped. *Verify:* `ui::list::tests::selecting_scrolls_into_view_and_edits_stay_in_range` in `src/ui/list.rs`.
- **U06-AC-3** — The default look fills `background`, draws each row from `top` 2 pixels from the left and centred in its row in `text`, the selected row across the list's width on `accent` in `accent_text`, the partly shown last row, and nothing outside the list; the canvas's clip is restored. *Verify:* `ui::list::tests::draws_visible_rows_with_the_selection` in `src/ui/list.rs`.
- **U06-AC-4** — A press on a row selects it and focuses the list (`Changed`), and its release is `Ignored`; a second press on the same row exactly `DOUBLE_CLICK_MS` later answers `Submit`; a third press right after answers `Redraw` (a new first press); a press on another row is `Changed` and not a double click with the row before it; a press after more than `DOUBLE_CLICK_MS` is `Redraw`; a double click across the wrap of the server's 32-bit time answers `Submit`; a press below the last row only focuses (`Redraw`, nothing selected), and one outside unfocuses (`Redraw`, then `Ignored`). *Verify:* `ui::list::tests::input::click_selects_and_double_click_submits` in `src/ui/list.rs`.
- **U06-AC-5** — Keys are `Ignored` until the list is focused, and Enter with nothing selected is `Ignored`; focused over 10 items, Down, Down, Page Down × 4, Up, Page Up, Home, Up, End and Down select rows 0, 1, 3, 5, 7, 9, 8, 6, 0, 0, 9, 9, leaving row 9 in view; Enter then answers `Submit`; Up with nothing selected selects the last row; keys on an empty list are `Ignored`. *Verify:* `ui::list::tests::input::keys_move_the_selection` in `src/ui/list.rs`.
- **U06-AC-6** — A wheel notch over the list scrolls three rows (`Redraw`), clamped to `max_top` and 0, and answers `Ignored` when it cannot scroll further. *Verify:* `ui::list::tests::input::wheel_scrolls_three_rows` in `src/ui/list.rs`.
- **U06-AC-7** — A disabled list, even focused, answers `Ignored` to a press, the wheel and keys, and selects nothing. *Verify:* `ui::list::tests::input::disabled_ignores_everything` in `src/ui/list.rs`.
- **U06-AC-8** — A disabled list draws its text in `shadow`, a focused one draws U01's focus ring, Page Up or Page Down with nothing selected selects the first row, and a wheel notch outside the list is `Ignored` even where the list could scroll. *Verify:* unpinned: the drawing test draws one enabled, unfocused list, the key test starts its page moves from a selection, and the wheel test's notch outside the list comes when the list is at its top and scrolls up.

## Risks
- Rows are plain strings drawn on one line each, cut by the list's clip; there are no columns, icons or
  multi-selection.
- The double click compares server timestamps, so events from different sources (synthetic events with time 0)
  can make false double clicks.
- `tests/xvfb.rs` (X05) uses `List`; under the owner's rule that test-only import is not a dep of X05.
