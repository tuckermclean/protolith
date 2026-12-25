# C02 — crate-root

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01 | C03, C04, E01, E02, E03, E04, E05, E06, E07, F04, R03, X04, X05 | S |

**Owns:** `src/lib.rs`, the crate root, and `src/error.rs`, the crate's error type.

## Purpose
`src/lib.rs` is the crate root: the crate documentation (what protolith is, its pieces and its features, with an
example that opens a window and presents a gradient), the crate-wide attributes (`#![forbid(unsafe_code)]`,
`#![deny(missing_docs)]`, warnings for `rust_2018_idioms` and `unreachable_pub`), the modules behind their
features (`canvas`, `fbdev`, `font`, `ui`, `x11`), the re-exports of `Error`, `Result` and C01's `ByteOrder`,
`Frame`, `FrameError`, `PixelFormat`, `PixelFormatError`, `Pixels` and `Rect`, and the `Present` trait (`size`,
`present`, `present_rect`) that both backends implement. With `x11`, it adds `Connection::target(window)`, which
borrows a window as a `WindowTarget`, the X11 `Present` implementation. Under `doctest` with `x11`, it includes
`README.md` as the doc comment of `ReadmeDoctests`, so the README's Rust example is compiled as a doc test.

`src/error.rs` defines `Error` (`#[non_exhaustive]`: `Io`, `Disconnected`, with `x11` also `Display`, `Setup` and
`X`, then `Protocol`, `RequestTooLarge { bytes, max }`, `Unsupported`, `InvalidArgument`, `OutOfIds`), the alias
`Result<T, E = Error>`, its `Display` and `std::error::Error` (`source` gives the wrapped error of `Io`,
`Display`, `Setup` and `X`), and conversions from `io::Error` (to `Io`), `FrameError` (to `InvalidArgument`) and,
with `x11`, the display, setup and X protocol errors.

## Tests
No test module of its own. `tests/fbdev.rs` imports `Error`, `Frame`, `PixelFormat`, `Present`, `Rect` and
`protolith::Result` from the crate root and uses a `Framebuffer` as `&mut dyn Present`. The doc tests
(`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --doc`) compile the crate example (`src/lib.rs - (line 11)`)
and the README's example (`src/lib.rs - ReadmeDoctests`); they are `no_run`. Eight of `Error`'s ten variants
(all but `Display` and `OutOfIds`) are matched by other modules' tests (`src/fbdev.rs`, `tests/fbdev.rs`,
`src/x11/client.rs`, `src/x11/connection.rs`, `tests/xvfb.rs`).

## Changes
none: imported

## Gate
- **C02-AC-1** — The crate root re-exports `Error`, `Result`, `Frame`, `PixelFormat` and `Rect`, and defines `Present`, so that `tests/fbdev.rs` compiles importing them as `protolith::…`. *Verify:* `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --test fbdev` (`tests/fbdev.rs`).
- **C02-AC-2** — `Present` is object-safe: a `Framebuffer` passed as `&mut dyn Present` reports its size and presents a frame through the trait. *Verify:* `works_through_the_present_trait` in `tests/fbdev.rs`.
- **C02-AC-3** — `Connection::target(window)` gives a `WindowTarget` whose `size`, `present` and `present_rect` are the connection's `window_size`, `present` and `present_rect` for that window. *Verify:* unpinned: no test uses `target` or `WindowTarget`.
- **C02-AC-4** — The crate forbids `unsafe` code (`#![forbid(unsafe_code)]`). *Verify:* unpinned: removing the attribute fails no test.
- **C02-AC-5** — Every public item is documented (`#![deny(missing_docs)]`). *Verify:* unpinned: removing the attribute fails no test.
- **C02-AC-6** — Each module is compiled only with its feature (`canvas`, `fbdev`, `font`, `ui`, `x11`), and the crate builds with any one of them alone or none. *Verify:* unpinned: CI's feature builds check it, not the gate, which builds with `--all-features`.
- **C02-AC-7** — The README's Rust example is compiled as a doc test through `ReadmeDoctests`. *Verify:* unpinned: removing the include removes that doc test without failing any.
- **C02-AC-8** — `Error`'s `Display` gives a message for every variant (for example `invalid argument: …`, `request of N bytes exceeds the server's M-byte limit`), and `source` returns the wrapped error of `Io`, `Display`, `Setup` and `X`. *Verify:* unpinned: no test checks an error's message or source.
- **C02-AC-9** — `?` turns an `io::Error` into `Error::Io` and a `FrameError` into `Error::InvalidArgument` carrying the frame error's message. *Verify:* unpinned: no test checks either conversion's result.

## Risks
- `src/lib.rs` and `src/error.rs` name x11 types (`x11::Connection`, `x11::WindowId`, `DisplayError`,
  `SetupError`, `XError`), which belong to X05, X01, P03 and P01; a node of those that renames them changes these
  files too.
- Most of what these two files promise is unpinned (C02-AC-3 to C02-AC-9): it is kept by the compiler, by CI's
  non-gate checks, or by nothing.
- `Error` is `#[non_exhaustive]`, so adding a variant is not a breaking change; removing or renaming one is.
