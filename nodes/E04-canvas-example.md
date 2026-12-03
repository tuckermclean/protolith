# E04 — canvas-example

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, X02, X05, G01, G02 | none | S |

**Owns:** `examples/canvas.rs`, software drawing with the canvas: a sprite sheet drawn in code, then blitted, colour-keyed, blended and scaled into a window.

## Purpose
`examples/canvas.rs` (the example `canvas`; Cargo.toml gives it `required-features = ["x11", "bmp"]`; README.md
runs it with `cargo run --example canvas --features bmp`) shows G01's canvas and G02's decoder:
- At start it draws a 112 × 20 sprite sheet in code: a bevelled button up and down (48 × 20 each) and a 16 × 16
  shaded ball on magenta (`0xff00ff`, the colour key).
- With a path as the first argument it decodes that BMP (`bmp::decode`; a decoding error is returned as C02's
  `Error::InvalidArgument`) and uses it, scaled to fit, as the background; without one the background is a green
  gradient.
- Every frame it composes a 200 × 120 scene: the background, a translucent white panel (`blend_rect`, alpha 64),
  the button sprite (the down picture from a left press inside it until the left button's release) and the ball,
  colour-keyed (`Blit::Key`), centred on the pointer; then the scene, nearest-neighbour scaled (`blit_with`,
  `Blit::Copy`) to the window, is presented whole, after each event.
- `d` toggles double size (the window is set to 400 × 240 and back, pointer positions divided by the scale);
  Escape, `q` or the close button end the program.

## Tests
No test runs the example. The gate (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`) builds it as a plain
program, as `cargo test` builds every example to check that it compiles, and does not run it;
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example canvas` builds it alone, as a test harness that holds
no tests. A compile error fails the gate with a compiler error, not a `... FAILED` line.

## Changes
none: imported

## Gate
- **E04-AC-1** — `examples/canvas.rs` compiles against the crate's public API with all features on. *Verify:* the gate's build of the example `canvas` in `examples/canvas.rs` (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example canvas` builds it alone).
- **E04-AC-2** — The window shows the background (a given BMP scaled to fit, else a gradient), a translucent panel, the button sprite, pressed from a left press on it until the release, and the colour-keyed ball following the pointer. *Verify:* unpinned: no test runs the example.
- **E04-AC-3** — `d` toggles between 1× and 2× size, input still hitting the scene where it is drawn; Escape, `q` or the close button end the program. *Verify:* unpinned: no test runs the example.

## Risks
- The whole scene is redrawn and the whole window presented after every event, pointer motion included.
- The window is not resizable; after `d` it relies on the window manager honouring `set_size`.
- The example is checked by hand only; CI runs with `RUSTFLAGS=-D warnings`, so a warning in it fails CI's gate run
  but not a local one.
