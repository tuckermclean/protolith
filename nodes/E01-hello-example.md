# E01 — hello-example

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, X02, X05 | none | S |

**Owns:** `examples/hello.rs`, the smallest program: a window you paint in with the mouse.

## Purpose
`examples/hello.rs` (the example `hello`; Cargo.toml gives it `required-features = ["x11"]`; README.md runs it with
`cargo run --example hello`) shows the plainest use of the crate: an X05 `Connection`, one window, a C01 `Frame`
of its own `Vec<u32>` pixels, and events in a loop. It uses no canvas, font or widget.
- A 480 × 320 window titled `protolith: hello` shows a gradient (red across, green down, blue fixed at `0x60`).
- Left-press or a drag with the left button held paints a white square of the brush size (6 at the start) centred
  on the pointer, clipped to the window, and presents only the changed pixels (`present_rect`).
- Each wheel step changes the brush size by one (`brush - dy`), kept between 1 and 40; a right-click clears the
  strokes and presents the whole window.
- On `Resized` the gradient is re-rendered at the new size and every stroke is painted again where it was.
- Escape (an X02 `Key`) or the window's close button ends the program; an error of the connection ends it with
  that error (C02's `Result`).

## Tests
No test runs the example. The gate (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`) builds it as a plain
program, as `cargo test` builds every example to check that it compiles, and does not run it;
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example hello` builds it alone, as a test harness that holds
no tests. A compile error fails the gate with a compiler error, not a `... FAILED` line.

## Changes
none: imported

## Gate
- **E01-AC-1** — `examples/hello.rs` compiles against the crate's public API with all features on. *Verify:* the gate's build of the example `hello` in `examples/hello.rs` (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example hello` builds it alone).
- **E01-AC-2** — The 480 × 320 window titled `protolith: hello` shows the gradient; a left-drag paints white squares of the brush size and presents only the changed rectangle; the wheel changes the brush size within 1 to 40; a right-click clears. *Verify:* unpinned: no test runs the example.
- **E01-AC-3** — After a resize the gradient fills the new size and every stroke is painted again at its place. *Verify:* unpinned: no test runs the example.
- **E01-AC-4** — Escape or the close button ends the program with success. *Verify:* unpinned: no test runs the example.

## Risks
- Every dab is kept as a stroke, also off the window and while painting over the same place, and a resize or a
  right-click repaints them all: a long painting session makes resizes slower and memory grow without bound
  (a right-click empties the list).
- The example is checked by hand only (AGENTS.md: driving and screenshotting examples with `xdotool` and
  `x11-apps`); CI runs with `RUSTFLAGS=-D warnings`, so a warning in it fails CI's gate run but not a local one.
