# E03 — fbdev-example

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, C03 | none | S |

**Owns:** `examples/fbdev.rs`, a test card painted once onto a Linux console framebuffer.

## Purpose
`examples/fbdev.rs` (the example `fbdev`; Cargo.toml gives it `required-features = ["fbdev"]`; README.md runs it
with `cargo run --example fbdev` from a text console; its doc comment adds: as a user that can write `/dev/fb0`)
shows C03's presenter:
- It opens `/dev/fbN` with `Framebuffer::open_index(N)`, N being the first argument (0 when it is missing or not a
  number), and prints the device's width, height, bits per pixel and stride to stderr.
- It builds an XRGB frame (C01's `Frame::xrgb`) of the framebuffer's visible size (C02's `Present::size`): eight
  vertical colour bars (white, yellow, cyan, green, magenta, red, blue, black) over the top three quarters and a
  grey ramp from black to white across the bottom quarter, presents it once and exits; an error (no device, no
  permission, an unsupported depth) is returned from `main`.

## Tests
No test runs the example (it needs a real framebuffer device). The gate
(`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`) builds it as a plain program, as `cargo test` builds every
example to check that it compiles, and does not run it; `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features
--example fbdev` builds it alone, as a test harness that holds no tests. A compile error fails the gate with a
compiler error, not a `... FAILED` line.

## Changes
none: imported

## Gate
- **E03-AC-1** — `examples/fbdev.rs` compiles against the crate's public API with all features on. *Verify:* the gate's build of the example `fbdev` in `examples/fbdev.rs` (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --example fbdev` builds it alone).
- **E03-AC-2** — The program opens `/dev/fbN` for the first argument N (0 by default), prints its geometry to stderr, and presents eight colour bars over a grey ramp at the visible size, once. *Verify:* unpinned: no test runs the example.

## Risks
- The card is drawn once; the console may draw over it (a cursor, kernel messages) right after the program ends.
- The example is checked by hand only; CI runs with `RUSTFLAGS=-D warnings`, so a warning in it fails CI's gate run
  but not a local one.
