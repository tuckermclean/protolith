# U05 — text-field

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, G01, F01, U01, U02, X02, X05 | E05, E06, T01 | M |

**Owns:** `src/ui/field.rs`, `TextField`: a `TextEdit` on screen, with keyboard focus, mouse placement and drag-selection, horizontal scrolling and its drawing.

## Purpose
`src/ui/field.rs` (`ui::field`, re-exported by U01 as `ui::{FieldStyle, TextField}`) is a single-line text input:
- `TextField` holds a public U02 `TextEdit` (`edit`, edited directly as the caller likes) placed at a C01 `Rect`:
  `new(rect)` (empty, unfocused, 3 pixels of padding), `with_padding`, `rect`/`set_rect`, `text_area()` (the
  rectangle less its padding, the padding cut to half the width and height), `is_focused`/`set_focused`
  (unfocusing ends a drag).
- With `x11`, `handle(event, font)` takes X05's `Event`s and the same F01 `Font` the field is drawn with. A left
  press inside focuses it and puts the cursor at the character boundary nearest the pointer (a character's left
  half is before it), extending the selection with Shift, and starts a drag that selects until the release (or
  until motion arrives without the left button); a press outside unfocuses it. Keys (X02's `Key`) while focused:
  characters type (not with Ctrl or Alt), Backspace and Delete delete (a word with Ctrl), Left and Right move (a
  word with Ctrl), Home and End, Shift with any move selects, Ctrl+A selects all, Enter answers `Submit`, Escape
  `Cancel`; an edit answers `Changed`, another key it uses `Redraw`, anything else `Ignored`. Focus stays on Enter
  and Escape.
- The field scrolls horizontally so the one-pixel cursor stays inside the text area, and no further than the text
  needs.
- `FieldStyle`: `background` and `bevel` (`None` leaves the canvas alone, for a skin that paints its own field),
  `text`, `selection`, `selected_text` and `cursor` (`None` hides it; alternate to blink it). Its `Default` is a
  sunken white box with black text and a navy selection.
- `draw(&mut self, canvas, font, style)` scrolls first (after direct edits), then fills the background, draws
  U01's one-pixel `edge` as the bevel, and draws the text clipped to the text area, vertically centred; when
  focused, the selection in `selected_text` on a `selection` band and the cursor bar. Pen positions are computed in
  64 bits and clamped into `i32`; the canvas's clip is restored.

## Tests
The unit tests in `src/ui/field.rs` (`mod tests`, 11 tests, 6 of them in `mod input` with `x11`:
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib -- ui::field::`), with a `Blocks` test font of their own
(the same as U01's), most of them on a 30 × 12 field at (10, 5) whose text area is (13, 8, 24, 6);
`degenerate_rects_and_fonts_do_not_panic` uses four other rectangles.
`text_field_takes_real_keys_and_clicks` in `tests/xvfb.rs` (X05) types into a field with XTEST on a real server
and compares what it draws with the window.

## Changes
none: imported

## Gate
- **U05-AC-1** — A new 30 × 12 field at (10, 5) draws along its text row the bevel's dark edge at x = 10, background at x = 11 and 12, the text from x = 13 (3 pixels of padding), background up to the bevel's light edge at x = 39, and nothing outside its rectangle; `draw` restores the canvas's clip. *Verify:* `ui::field::tests::draws_box_text_and_nothing_outside` in `src/ui/field.rs`.
- **U05-AC-2** — When focused, the selected characters are drawn in `selected_text` and a cursor bar in `cursor` follows the cursor's character; unfocused, the same field draws neither. *Verify:* `ui::field::tests::focus_shows_cursor_and_selection` in `src/ui/field.rs`.
- **U05-AC-3** — With `background` and `bevel` both `None`, the field draws only its text, leaving the rest of the canvas alone. *Verify:* `ui::field::tests::skins_can_skip_the_box` in `src/ui/field.rs`.
- **U05-AC-4** — `draw` scrolls the text so the cursor stays in view: with 40 pixels of text in a 24-pixel area and the cursor at the end it scrolls 17 pixels and draws the cursor in the area's last column; Home scrolls back to 0; a move inside the view does not scroll; shortening the text pulls the scroll back to 0. *Verify:* `ui::field::tests::long_text_scrolls_to_keep_the_cursor_visible` in `src/ui/field.rs`.
- **U05-AC-5** — Fields that are empty, 5 × 1, `u32::MAX` wide at `i32::MAX`, or at `i32::MIN`, each with `u32::MAX` padding, draw focused with a selection and with a bare cursor without panicking. *Verify:* `ui::field::tests::degenerate_rects_and_fonts_do_not_panic` in `src/ui/field.rs`.
- **U05-AC-6** — An unfocused field answers `Ignored` to a typed character; focused, each typed character is inserted and answers `Changed`. *Verify:* `ui::field::tests::input::keys_are_ignored_until_focused` in `src/ui/field.rs`.
- **U05-AC-7** — Focused: Ctrl+Backspace deletes a word (`Changed`) and Ctrl+Left moves a word; Backspace with nothing to delete answers `Redraw`; Shift+End selects to the end and typing replaces the selection; Delete and Ctrl+Delete delete forward; Ctrl+A (also with `A`) selects all (`Redraw`); Ctrl with another letter and Alt with a letter answer `Ignored`; Shift with a letter types it. *Verify:* `ui::field::tests::input::editing_keys` in `src/ui/field.rs`.
- **U05-AC-8** — Focused: Enter answers `Submit` and Escape `Cancel`, leaving the field focused; Tab, F1 and a key release answer `Ignored`. *Verify:* `ui::field::tests::input::enter_escape_and_unknown_keys` in `src/ui/field.rs`.
- **U05-AC-9** — A left press inside focuses the field (`Redraw`) and puts the cursor at the nearest character boundary (in `"mix"` from x = 13: x 15 → 0, 16 → 1, 19 → 1, 20 → 2, 22 → 2, 23 → 3, 39 → 3, 11 → 0); Shift+press extends the selection; a press outside unfocuses it (`Redraw`), and another press outside answers `Ignored`. *Verify:* `ui::field::tests::input::clicks_focus_place_the_cursor_and_unfocus` in `src/ui/field.rs`.
- **U05-AC-10** — Motion with the left button held after a press inside selects to the pointer (`Redraw`; `Ignored` when the cursor stays); after the release, or after motion without the button, motion is `Ignored`; a press outside starts no drag. *Verify:* `ui::field::tests::input::drag_selects_until_release` in `src/ui/field.rs`.
- **U05-AC-11** — A press places the cursor in the scrolled text: with the text scrolled 17 pixels, window x = 13 is text x = 17, inside the fifth character's left half, so the cursor goes to 4. *Verify:* `ui::field::tests::input::clicks_account_for_scrolling` in `src/ui/field.rs`.
- **U05-AC-12** — `FieldStyle::default()` is a white background, a `0x808080`/`0xffffff` bevel, black text, a `0x000080` selection with white selected text and a black cursor. *Verify:* unpinned: `text_field_takes_real_keys_and_clicks` draws with the default but compares the window with the field's own drawing, so other colours pass.
- **U05-AC-13** — The text is centred vertically in the text area; the `selection` band shows behind selected text where the glyphs leave it; `cursor: None` hides the cursor; `set_focused(false)` ends a drag; the padding is cut to half the rectangle's width and height. *Verify:* unpinned: the test font fills its 6-pixel cells in a 6-pixel area, every style has a cursor colour, no test unfocuses during a drag, and the degenerate fields are only checked not to panic.
- **U05-AC-14** — Without Ctrl, Backspace and Delete delete one character and Right moves one character; Ctrl+Right moves a word. *Verify:* unpinned: the tests press plain Backspace only at the start of the text, plain Delete only just before a Ctrl+Delete that takes the rest of the word, and Right never, so making those keys word motions, or Ctrl+Right a one-character move, fails no test.

## Risks
- Every draw, hit test and scroll walks the text from its start, measuring each character with the font.
- `handle` and `draw` must be given the same font, or clicks land on the wrong characters.
- The field scrolls only horizontally; there is no multi-line text.
- `tests/xvfb.rs` (X05) uses `TextField` and `FieldStyle`; under the owner's rule that test-only import is not a
  dep of X05.
