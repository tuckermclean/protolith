# U07 — skins

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, G01, U01, U03, U04 | E07, T01 | S |

**Owns:** `src/ui/skin.rs`, sprite-sheet looks for the widgets: where each state's picture is in a sheet, and the `draw_sprite` methods that pick and blit it.

## Purpose
`src/ui/skin.rs` (`ui::skin`, re-exported by U01 as `ui::{ButtonSprites, Frames, SliderSprites, ToggleSprites}`)
lets a program wear a skin's sprite sheet (a C01 `Frame`, typically a G02-decoded BMP's G01 `Canvas`):
- `Frames`, a run of same-sized pictures (a slider's track at each level): `first`, `count`, `columns` per row and
  `step` `(dx, dy)`; `single(rect)`, `column(first, count, dy)`, and `rect(i)`, frame `i`'s rectangle (clamped to
  the last frame; at least one column; positions computed in 64 bits and clamped into `i32`).
- `ButtonSprites` (`up`, `down`), `ToggleSprites` (`off`, `off_down`, `on`, `on_down`) and `SliderSprites`
  (`track: Frames`, `centered`, `thumb`, `thumb_down`; an empty rectangle draws nothing).
- `Button::draw_sprite` and `Toggle::draw_sprite` (on U03's types) blit the picture for the state (`is_down`, and
  `is_on` for a toggle) at the widget's top-left, at the picture's own size.
- `Slider::track_frame(sprites)` (on U04's type) picks the track frame for the value: frame 0 at 0 and the last at
  `max`, evenly between and rounded; with `centered`, counted outward from the middle of the range (a balance
  control); 0 when `max` is 0. `Slider::draw_sprite` blits that frame at the slider's top-left, then the thumb
  (`thumb_down` while dragged) centred on U04's `thumb_rect` across both axes.
- Every blit is G01's `blit_with(..., Blit::Alpha)`, so an RGBA sheet's transparency is kept and an XRGB sheet is
  copied.

## Tests
The unit tests in `src/ui/skin.rs` (`mod tests`, 6 tests, 1 of them with `x11`: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- ui::skin::`), over a 64 × 64 sheet whose every pixel is distinct (`y << 8 | x`). The
example `skin` (`examples/skin.rs`) draws a skin directory's widgets from its BMP files; no test does.

## Changes
none: imported

## Gate
- **U07-AC-1** — `Frames::rect` walks a column (frame 3 of a column 6 pixels apart is 18 pixels down) and a grid of 3 columns row by row, clamps an index past the end to the last frame, gives a single picture for any index, and with no frames and no columns returns frame 0 without panicking. *Verify:* `ui::skin::tests::frames_walk_columns_rows_and_grids` in `src/ui/skin.rs`.
- **U07-AC-2** — `Button::draw_sprite` blits `up` at the button's top-left at the sprite's own size, and `Toggle::draw_sprite` blits `on` when on, and when off neither `off_down` nor `on`. *Verify:* `ui::skin::tests::buttons_and_toggles_pick_their_state` in `src/ui/skin.rs`.
- **U07-AC-3** — Over 0..=100 with 28 track frames, `track_frame` gives 0, 0, 14, 14, 27, 27 for the values 0, 1, 50, 51, 99, 100, and with `centered` 27, 26, 0, 1, 26, 27; it is 0 when `max` is 0 and when there are no frames. *Verify:* `ui::skin::tests::track_frames_follow_the_value_linearly_or_from_the_center` in `src/ui/skin.rs`.
- **U07-AC-4** — `Slider::draw_sprite` blits the track frame for the value at the slider's top-left, then the thumb centred on `thumb_rect` across the track (a 4 × 2 thumb on a 6-pixel-high horizontal slider sits 2 rows down, and a 2 × 4 thumb on a 6-pixel-wide vertical slider 2 columns in). *Verify:* `ui::skin::tests::slider_draws_track_frame_then_centered_thumb` in `src/ui/skin.rs`.
- **U07-AC-5** — Drawn from an RGBA sheet, an opaque sprite pixel is copied and a transparent one leaves the canvas as it was. *Verify:* `ui::skin::tests::rgba_sheets_blend` in `src/ui/skin.rs`.
- **U07-AC-6** — A held-down button draws `down`, and a dragged slider draws `thumb_down`. *Verify:* `ui::skin::tests::pressed_states_use_their_sprites` in `src/ui/skin.rs`.
- **U07-AC-7** — A toggle at rest draws `off` when off, and a held-down toggle draws `off_down` when off and `on_down` when on. *Verify:* unpinned: no test draws a held-down toggle from sprites, and the test's `off` sprite is one pixel of value 0, which the untouched canvas already holds there, so an off toggle that draws nothing fails no test.
- **U07-AC-8** — `Frames::rect` clamps a frame position past the `i32` range instead of wrapping, and a sprite whose rectangle is empty draws nothing. *Verify:* unpinned: the degenerate `Frames` test returns frame 0, whose position needs no clamping, and the empty sprites in the tests are drawn where their absence cannot be seen.
- **U07-AC-9** — The thumb sprite is centred along the track too, when its length differs from `thumb_rect`'s. *Verify:* unpinned: in the tests the thumb sprite is as long as `thumb_rect` along the track, so a `draw_sprite` that centres only across the track fails no test.

## Risks
- Sprites are blitted with `Blit::Alpha` only: a sheet that marks transparency with a key colour (G01's
  `Blit::Key`) shows that colour unless the caller converts the sheet first.
- Sprite rectangles are not checked against the sheet; parts outside it are left out by the blit.
- Toggles, buttons and sliders are the only skinned widgets; the list and text field are skinned through their
  styles and a F01 `SheetFont` instead.
