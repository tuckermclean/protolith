# U01 — ui-core

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, G01 | E05, E06, E07, T01, U03, U04, U05, U06, U07 | S |

**Owns:** `src/ui/mod.rs`, the root of the widgets (feature `ui`): `Response`, the default-look `Style`, the bevel and focus-ring helpers the widgets share, and the test helpers their tests share.

## Purpose
`src/ui/mod.rs` (`ui`, compiled with the `ui` feature, which implies `font`; C02's `src/lib.rs` declares it) is the
root of the widget layer: plain state structs that take events and return a `Response`, with no widget tree,
layout or callbacks. Event handling needs the `x11` feature; the state and the drawing do not.
- It declares the submodules `button` (U03), `edit` (U02), `field` (U05), `list` (U06), `skin` (U07) and
  `slider` (U04) and re-exports their public types: `Button`, `Toggle`, `Motion`, `TextEdit`, `FieldStyle`,
  `TextField`, `List`, `ButtonSprites`, `Frames`, `SliderSprites`, `ToggleSprites`, `Orientation` and `Slider`.
- `Response` (`#[non_exhaustive]`): `Ignored` (not for this widget), `Redraw`, `Changed`, `Submit`, `Cancel` and
  `Clicked`.
- `Style`, the colours of the default looks (`face`, `light`, `shadow`, `text`, `background`, `accent`,
  `accent_text`); its `Default` is a grey 1996 palette.
- `DOUBLE_CLICK_MS` (400): two presses on the same list row within that many milliseconds of server time are a
  double click (U06).
- Private helpers the widgets call: `edge` (a one-pixel frame, top and left in one colour, bottom and right in
  another, its far edges computed in 64 bits and clamped into `i32`), `bevel` (raised: light top-left; sunken:
  shadow top-left), `focus_ring` (a shadow frame two pixels inside the widget, drawn only when the widget is
  wider and taller than 4 pixels), and, with `x11`, `click_focus` (a left press inside the widget's rectangle
  focuses it, one outside unfocuses it; returns whether focus changed).
- `pub(crate) mod tests` holds what the widgets' tests share: the test font `Blocks` (2, 6 or 4 pixels wide, 6
  tall, solid blocks), the all-distinct `STYLE`, and, with `x11`, the event builders `click`, `motion`, `key` and
  `scroll` for window 1.

## Tests
The unit test in `src/ui/mod.rs` (`mod tests`, 1 test: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib --
ui::tests::`) draws bevels and focus rings. The module's doc example (a default-look slider and a button drawn from
a sprite sheet) runs as the doc test `src/ui/mod.rs - ui (line 27)` (`cargo test --all-features --doc --
src/ui/mod.rs`); it asserts nothing. The widgets' own tests (U02 to U07) exercise `click_focus`, `bevel` and
`focus_ring` through the widgets, and `tests/xvfb.rs` (X05) drives the widgets with real server input.

## Changes
none: imported

## Gate
- **U01-AC-1** — `bevel(raised)` over an 8 × 8 rectangle draws its top-left corner in `light` and its other three corners in `shadow`, leaving the inside alone; `focus_ring` then draws a `shadow` frame two pixels inside it, leaving the ring's inside alone. *Verify:* `ui::tests::bevels_and_focus_rings` in `src/ui/mod.rs`.
- **U01-AC-2** — `bevel` and `focus_ring` do not panic for an empty rectangle, a 3 × 3 one (too small for a ring), or one at `i32::MAX` with `u32::MAX` sides. *Verify:* `ui::tests::bevels_and_focus_rings` in `src/ui/mod.rs`.
- **U01-AC-3** — A left press inside a widget focuses it and one outside unfocuses it, and the widget learns whether focus changed: a button pressed outside while focused answers `Redraw`, and pressed outside again `Ignored`. *Verify:* `ui::button::tests::input::fires_on_release_inside_only` in `src/ui/button.rs`.
- **U01-AC-4** — The module's example, which imports `Button`, `ButtonSprites`, `Orientation`, `Slider` and `Style` from `protolith::ui`, compiles and runs. *Verify:* the doc test `src/ui/mod.rs - ui (line 27)` in `src/ui/mod.rs`.
- **U01-AC-5** — `Style::default()` is `face` `0xc0c0c0`, `light` `0xffffff`, `shadow` `0x808080`, `text` `0x000000`, `background` `0xffffff`, `accent` `0x000080` and `accent_text` `0xffffff`. *Verify:* unpinned: the doc test draws with the default but asserts nothing, and every unit test uses `STYLE`.
- **U01-AC-6** — `DOUBLE_CLICK_MS` is 400. *Verify:* unpinned: U06's test reads the constant by name, so another value fails no test.
- **U01-AC-7** — A sunken `bevel` draws its top-left corner in `shadow` and its bottom-right corner in `light` (read on a held-down button). *Verify:* `ui::button::tests::draws_raised_sunken_and_disabled` in `src/ui/button.rs`.
- **U01-AC-8** — With `ui` but without `x11`, the crate builds: `click_focus`, the widgets' `handle` methods and the event builders are compiled out. *Verify:* unpinned: CI's `--no-default-features --features ui` build checks it, not the gate, which builds with `--all-features`.

## Risks
- The root and the widgets depend on each other: `mod.rs` declares and re-exports the widget modules, and they
  import `Response`, `Style` and the helpers from it. The graph keeps the widgets' deps on U01 only; a new widget
  file needs a `mod` line and a re-export here.
- `edge` computes a rectangle's far edge in 64 bits and clamps it into `i32`; no test checks the clamp, only that
  nothing panics (U01-AC-2).
- The test module (`#[cfg(test)] mod tests`) imports `x11` for its event builders (X02's `Key` and `Modifiers`,
  X05's `Event`, `MouseButton`, `MouseButtons` and `WindowId`), and its `Blocks` implements F01's `Font`. These
  imports are for its tests only: under the owner's rule (deps come only from code, never from test-only imports,
  whether in a test file or in an in-file test module) they are not deps of U01. A change to those types reaches
  every widget's tests through here.
- `tests/xvfb.rs` (X05) imports `ui` for its two widget tests; under the owner's rule (a node takes deps only from
  its code's `use` lines) that import is not a dep of X05.
