# U03 — buttons

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, G01, F01, U01, X02, X05 | E06, E07, T01, U07 | M |

**Owns:** `src/ui/button.rs`, `Button` and `Toggle`: push and on/off buttons, their input and their default look.

## Purpose
`src/ui/button.rs` (`ui::button`, re-exported by U01 as `ui::{Button, Toggle}`):
- `Button` at a C01 `Rect`: `new` (enabled, unfocused), `rect`/`set_rect`, `is_down` (held with the pointer over
  it), `is_focused`/`set_focused`, `is_enabled`/`set_enabled` (disabling releases it).
- With `x11`, `handle(event)` takes X05's `Event`s: a left press inside arms it and focuses it (U01's
  `click_focus`; outside, unfocuses it), motion while armed tracks whether the pointer is over it (motion without
  the left button held disarms it: the release went elsewhere), and the release fires `Clicked` only over the button;
  when focused, a fresh (not autorepeated) Space or Enter press (X02's `Key`) fires `Clicked` too. A disabled
  button answers `Ignored` to everything.
- `draw(canvas, font, label, style)`, the default look on a G01 `Canvas`: the face filled, a raised U01 bevel
  (sunken while down), the label centred in F01 `Font` (one pixel right and down while down, in `shadow` when
  disabled) and clipped to the button, and U01's focus ring when focused.
- `Toggle`, a button that stays on or off: `new(rect, on)`, `is_on`/`set_on` (no response), and the button's
  accessors. Its `handle` flips it and answers `Changed` where a button would answer `Clicked`. Its `draw` is the
  button's look, sunken while on or down, with the label moved right past a lamp on its left (at most 6 pixels
  square, at most half the height) lit in `accent` when on, `shadow` when off.
U07 adds sprite-sheet looks (`draw_sprite`) to both.

## Tests
The unit tests in `src/ui/button.rs` (`mod tests`, 8 tests, 5 of them in `mod input` with `x11`:
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib -- ui::button::`), with U01's `Blocks` font, `STYLE` and
event builders. `widgets_take_real_pointer_input` in `tests/xvfb.rs` (X05) clicks a button on a real server.

## Changes
none: imported

## Gate
- **U03-AC-1** — A button's default look fills its face, draws a raised bevel (top-left corner `light`, bottom-right `shadow`) and centres the label in `text` (an 8 × 6 label in a 20 × 10 button at (1, 1) covers (7, 3) to (14, 8)). *Verify:* `ui::button::tests::draws_raised_sunken_and_disabled` in `src/ui/button.rs`.
- **U03-AC-2** — While down, the bevel is sunken (top-left corner `shadow`, bottom-right `light`) and the label moves off its raised place: an 8 × 6 label in a 20 × 10 button at (1, 1) leaves (7, 3) to the face and covers (8, 4). *Verify:* `ui::button::tests::draws_raised_sunken_and_disabled` in `src/ui/button.rs`.
- **U03-AC-3** — Disabling a held button releases it (`is_down` is false), and a disabled button draws its label in `shadow`. *Verify:* `ui::button::tests::draws_raised_sunken_and_disabled` in `src/ui/button.rs`.
- **U03-AC-4** — A label wider than the button draws nothing outside it, and `draw` leaves the canvas's clip as it found it. *Verify:* `ui::button::tests::label_is_clipped_to_the_button` in `src/ui/button.rs`.
- **U03-AC-5** — A 40 × 12 toggle draws its lamp at (4, 3), in `shadow` and raised when off; on, the lamp covers (4, 3) to (9, 8) in `accent` and the toggle is sunken. *Verify:* `ui::button::tests::toggle_lamp_and_look_follow_the_state` in `src/ui/button.rs`.
- **U03-AC-6** — A left press inside answers `Redraw` and leaves the button down and focused; the release inside answers `Clicked`. After a press inside, motion off it answers `Redraw` (no longer down), further motion off it `Ignored`, motion back `Redraw` (down again), and the release outside `Redraw`, not `Clicked`. A press outside never fires it, even when released over it. *Verify:* `ui::button::tests::input::fires_on_release_inside_only` in `src/ui/button.rs`.
- **U03-AC-7** — Motion with the left button no longer held, while armed, disarms the button (`Redraw`, not down), and a later release answers `Ignored`. *Verify:* `ui::button::tests::input::a_missed_release_disarms` in `src/ui/button.rs`.
- **U03-AC-8** — Enter and Space fire a focused button (`Clicked`); Enter on an unfocused one, an autorepeated Space and any other character answer `Ignored`. *Verify:* `ui::button::tests::input::space_and_enter_fire_when_focused` in `src/ui/button.rs`.
- **U03-AC-9** — A disabled button, even focused, answers `Ignored` to a press, a release, Enter and motion. *Verify:* `ui::button::tests::input::disabled_ignores_everything` in `src/ui/button.rs`.
- **U03-AC-10** — A toggle clicked (press and release inside) or given Space when focused flips and answers `Changed`; released outside, it answers `Redraw` and stays as it was. *Verify:* `ui::button::tests::input::toggle_flips_on_click` in `src/ui/button.rs`.
- **U03-AC-11** — A focused button or toggle draws U01's focus ring. *Verify:* unpinned: no test draws a focused button.
- **U03-AC-12** — A toggle's label is centred in the space right of its lamp (indent = lamp + 6), a toggle that is held down but off draws sunken, a toggle under 12 pixels tall gets a lamp half its height, and the lamp is no bigger than that (6 × 6 at 12 pixels tall). *Verify:* unpinned: the toggle test draws an empty label, only off and on at rest, and a 12-pixel height, and reads no pixel just outside the lamp, so a 7 × 7 lamp fails no test.
- **U03-AC-13** — `set_rect`, `Toggle::set_rect`, `Toggle::set_focused` and `Toggle::set_enabled` act on the button they wrap (a moved button is hit and drawn at its new rectangle). *Verify:* unpinned: no test calls them.
- **U03-AC-14** — While down, the label moves exactly one pixel right and one pixel down. *Verify:* unpinned: the test reads only (7, 3) and (8, 4), so a label moved only right, or only down, fails no test.

## Risks
- A `Button` drawn with an empty or narrow rectangle relies on G01's clipping and U01's guards; no test draws one.
- The label is centred by F01's `Font::width`, so a font whose `width` and drawing disagree draws it off centre.
- `handle` uses only the left button and the event's own coordinates; the caller must pass only the events of
  the button's window.
- `tests/xvfb.rs` (X05) uses `Button` in `widgets_take_real_pointer_input`; under the owner's rule that test-only
  import is not a dep of X05.
