# E02 — shaped-example

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, X02, X03, X05 | none | S |

**Owns:** `examples/shaped.rs`, a borderless, round-cornered, draggable little player face drawn in code, with an animated clock and analyzer.

## Purpose
`examples/shaped.rs` (the example `shaped`; Cargo.toml gives it `required-features = ["x11"]`; README.md runs it
with `cargo run --example shaped`) shows the window features the crate was built for, with its own pixel buffer
(no canvas feature):
- A 275 × 116 window titled `protolith: shaped`, class `shaped`/`Protolith`, with no decorations, not resizable,
  created hidden, presented once and then shown (X05's `WindowOptions`, `present`, `show`).
- When the server has SHAPE (`supports_shape`), X03's `rects_from_mask` cuts each corner round: the six pixels of a
  corner whose distances from both edges add up to less than 3.
- Everything is drawn in code: a bevelled face, a title strip with grip lines, a close box, a seven-segment clock
  (minutes and seconds since start) and a 19-bar analyzer moved by sines.
- About every 33 ms (`wait_event_timeout` until the next tick; when behind, it skips ahead instead of catching
  up), unless paused, the clock and analyzer are redrawn and only their two rectangles are presented
  (`present_rect`).
- Input: a left-press on the title strip starts a window-manager move (`begin_drag_move`); a left-press on the
  close box, Escape, `q` or the close button ends the program; space pauses and resumes the animation; `t`
  toggles always-on-top (`set_always_on_top`) and redraws the grip lines amber when on top (space and `t` act on
  a fresh press only); any other key press, an autorepeated space or `t` included, is printed to stderr.

## Tests
No test runs the example. The gate (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`) builds it as a plain
program, as `cargo test` builds every example to check that it compiles, and does not run it;
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example shaped` builds it alone, as a test harness that holds
no tests. A compile error fails the gate with a compiler error, not a `... FAILED` line.

## Changes
none: imported

## Gate
- **E02-AC-1** — `examples/shaped.rs` compiles against the crate's public API with all features on. *Verify:* the gate's build of the example `shaped` in `examples/shaped.rs` (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example shaped` builds it alone).
- **E02-AC-2** — The window is undecorated, not resizable and, with SHAPE, has its corners cut round; it appears only after its first frame is presented. *Verify:* unpinned: no test runs the example.
- **E02-AC-3** — The clock and analyzer animate at about 30 frames a second, sending only their two rectangles; space pauses them. *Verify:* unpinned: no test runs the example.
- **E02-AC-4** — Dragging the title strip moves the window; `t` toggles always-on-top; the close box, Escape, `q` or the close button end the program. *Verify:* unpinned: no test runs the example.

## Risks
- The clock counts wall time since start: after a pause it jumps to the time elapsed, paused time included.
- Without SHAPE the window stays rectangular, silently.
- The example is checked by hand only; CI runs with `RUSTFLAGS=-D warnings`, so a warning in it fails CI's gate run
  but not a local one.
