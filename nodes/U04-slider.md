# U04 — slider

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, G01, U01, X02, X05 | E06, E07, T01, U07 | M |

**Owns:** `src/ui/slider.rs`, `Slider`: a value from 0 to `max` set by dragging a thumb along a track, horizontal or vertical, with its input and default look.

## Purpose
`src/ui/slider.rs` (`ui::slider`, re-exported by U01 as `ui::{Orientation, Slider}`) is a volume, balance, seek or
equalizer control:
- `Orientation`: `Horizontal` (minimum at the left) or `Vertical` (minimum at the bottom).
- `Slider::new(rect, orientation, max)`: value 0; the thumb as long as the track is wide (square); the step a
  twentieth of `max`, at least 1. `with_thumb(length)`, `with_step(step)`; `value`/`set_value` (clamped to `max`,
  no response), `max`/`set_max` (the value clamped into the new range), `rect`/`set_rect`, `is_dragging`,
  `is_focused`/`set_focused`, `is_enabled`/`set_enabled` (disabling ends a drag).
- `thumb_rect()`: where the thumb is, the thumb no longer than the track, its offset from the minimum end
  `value × travel / max` rounded to the nearest pixel (0 when `max` is 0); a vertical thumb is placed from the
  bottom. Offsets are computed in 64 bits and clamped into `i32`.
- With `x11`, `handle(event)` takes X05's `Event`s. A left press inside focuses it (U01's `click_focus`) and starts
  a drag: on the thumb it keeps the point where it was grabbed, elsewhere on the track it first jumps the thumb's
  centre there. The drag follows the pointer anywhere (the value clamped to the range) until the release, which
  answers `Submit`; motion without the left button held also ends it with `Submit`. A new value answers
  `Changed`. The wheel over the slider changes the value by `(dx − dy) × step`; when focused, X02's arrow keys
  (Right/Up up, Left/Down down) by a step, Page Up/Down by ten steps, Home and End to the ends. A disabled slider
  answers `Ignored` to everything.
- `draw(canvas, style)`, the default look on a G01 `Canvas`: the face, a sunken groove 4 pixels across along the
  middle of the track filled with `background`, and a raised thumb filled with `face` (`shadow` when disabled;
  sunken while dragged), with U01's focus ring when focused.
U07 adds sprite-sheet looks (`track_frame`, `draw_sprite`).

## Tests
The unit tests in `src/ui/slider.rs` (`mod tests`, 9 tests, 6 of them in `mod input` with `x11`:
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib -- ui::slider::`), with U01's `STYLE` and event builders.
`widgets_take_real_pointer_input` in `tests/xvfb.rs` (X05) drags a slider past a real window's edge.

## Changes
none: imported

## Gate
- **U04-AC-1** — A new slider's thumb is as long as the track is wide: on a 100 × 10 horizontal track over 0..=9 at x = 5, the values 0 to 9 put the thumb at x = 5, 15, ..., 95, and at 9 it is `(95, 0, 10, 10)`; a 10 × 100 vertical one at y = 5 puts it at `(0, 95, 10, 10)` at 0 and `(0, 5, 10, 10)` at 9 (the minimum at the bottom); offsets round to the nearest pixel (a 20-pixel track with a 10-pixel thumb over 0..=3 gives 0, 3, 7, 10). *Verify:* `ui::slider::tests::thumb_position_maps_the_whole_range` in `src/ui/slider.rs`.
- **U04-AC-2** — `set_value` clamps to `max` and `set_max` clamps the value into the new range; an empty slider with `max` 0, a thumb longer than its track, and a `u32::MAX`-sized slider at `i32::MAX` over `0..=u32::MAX` draw and give a `thumb_rect` without panicking, in both orientations. *Verify:* `ui::slider::tests::values_clamp_and_degenerate_geometry_is_total` in `src/ui/slider.rs`.
- **U04-AC-3** — The default look on a 40 × 10 horizontal slider at its maximum draws the groove on rows 3 to 6 (sunken: `shadow` on top, `light` at the bottom, `background` inside) and a raised thumb at x = 30 to 39 (top-left `light`, bottom-right `shadow`, `face` inside). *Verify:* `ui::slider::tests::draws_groove_and_thumb` in `src/ui/slider.rs`.
- **U04-AC-4** — A press on the track away from the thumb focuses the slider, centres the thumb on the pointer and answers `Changed` with the new value; motion while dragging answers `Changed` with each new value and `Ignored` when the value stays; the drag follows the pointer outside the slider (to the maximum or 0, clamped); the release answers `Submit` and motion after it is `Ignored`. *Verify:* `ui::slider::tests::input::press_on_the_track_jumps_then_drags_until_release` in `src/ui/slider.rs`.
- **U04-AC-5** — With the thumb at x = 30 to 39 (value 3 of 0..=9 on a 100-pixel track), a press 8 pixels into the thumb leaves the value at 3 (`Redraw`), and motion 10 pixels to the right then moves the value to 4 (`Changed`). *Verify:* `ui::slider::tests::input::press_on_the_thumb_keeps_the_grab_point` in `src/ui/slider.rs`.
- **U04-AC-6** — A vertical slider's value grows upward: a press near the top gives the maximum, a drag to near the bottom 0; at 0, a press on the thumb's top row (y = 90 of a 100-pixel track) answers `Redraw` and one on the row above answers `Changed`. *Verify:* `ui::slider::tests::input::vertical_runs_upward` in `src/ui/slider.rs`.
- **U04-AC-7** — Motion without the left button held during a drag ends it and answers `Submit`. *Verify:* `ui::slider::tests::input::a_missed_release_ends_the_drag` in `src/ui/slider.rs`.
- **U04-AC-8** — With step 3 over 0..=100: a wheel notch up over the slider raises the value by a step and down lowers it (`Changed`), clamped at 0 (`Redraw` when nothing changes); a wheel notch not over it is `Ignored`; keys are `Ignored` until focused; focused, Right and Up add a step, Down subtracts one, Page Up adds ten (clamped at `max`), End goes to `max` and Home to 0, and Left at 0 stays 0. The default step of a slider over 0..=7 is 1. *Verify:* `ui::slider::tests::input::wheel_and_keys_step` in `src/ui/slider.rs`.
- **U04-AC-9** — Disabling a slider during a drag ends the drag, and a disabled slider, even focused, answers `Ignored` to a press, motion, the wheel and keys. *Verify:* `ui::slider::tests::input::disabled_ignores_everything` in `src/ui/slider.rs`.
- **U04-AC-10** — The default step is a twentieth of `max` once `max` is 20 or more; Page Down subtracts ten steps; Left subtracts a step; a horizontal wheel (`dx`) changes the value by `dx` steps. *Verify:* unpinned: the tests use `with_step(3)` or a `max` under 20, press no Page Down, press Left only at 0 and scroll only vertically.
- **U04-AC-11** — The default look fills a disabled slider's thumb with `shadow`, draws a dragged thumb sunken, places a vertical groove down the middle of the track, and draws U01's focus ring when focused. *Verify:* unpinned: the drawing test draws one enabled, idle, unfocused horizontal slider.
- **U04-AC-12** — A press on the thumb keeps the point where it was grabbed for the drag, rather than re-centring the thumb on the pointer. *Verify:* unpinned: in the tests' geometry a re-centred thumb rounds to the same values, so `press_on_the_thumb_keeps_the_grab_point` and `vertical_runs_upward` still pass.

## Risks
- `thumb_rect` computes the thumb's offset in 64 bits and clamps it into `i32`; no test checks the clamp (an
  offset that wraps instead still passes `values_clamp_and_degenerate_geometry_is_total`).
- A press on the track puts the thumb's centre at the pointer, rounded to the nearest value; with few values
  over a long track the thumb then snaps away from the pointer.
- `handle` uses the event's own coordinates and the left button only; the caller passes only the slider's
  window's events. The drag ends only on a release or motion seen by this window, which X's implicit grab
  delivers (`widgets_take_real_pointer_input`).
- `tests/xvfb.rs` (X05) uses `Slider` and `Orientation`; under the owner's rule that test-only import is not a dep
  of X05.
