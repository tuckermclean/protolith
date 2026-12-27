# R01 — manifest

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C03, X05, E01, E02, E03, E04, E05, E06, E07 | C04, F04, R02, R03 | S |

**Owns:** `Cargo.toml`, the package manifest: the crate's metadata, its empty dependency list, its features and
its example and test targets; `rustfmt.toml`, the formatting settings; and `.gitignore`.

## Purpose
`Cargo.toml` describes the package `protolith` 0.1.0, edition 2021, `rust-version = "1.75"`, licensed
`(MIT OR Apache-2.0) AND OFL-1.1` (a comment says the OFL part is the embedded Terminus glyphs, used only by the
`font-terminus-*` features), with `readme = "README.md"` and `exclude = [".github/", "AGENTS.md", "CLAUDE.md"]`
for the published package.
- `[dependencies]` is empty; a comment says this is by design (the X11 protocol is byte-buffer encoding over
  std's sockets, the framebuffer path `std::fs::File`).
- Features, each with a comment: `default = ["x11", "fbdev"]`; `x11`; `x11-dns = ["x11"]` (DNS names for TCP
  displays, kept apart to spare a static binary libc's resolver); `fbdev`; `canvas`; `bmp = ["canvas"]`;
  `font = ["canvas"]`; `font-terminus-12`, `-16`, `-16-bold`, `-20`, `-20-bold`, `-24`, `-24-bold`, `-32` and
  `-32-bold`, each `["font"]`; `ui = ["font"]`.
- Targets with `required-features`: the examples `hello` and `shaped` (`x11`), `canvas` (`x11`, `bmp`), `text`
  (`x11`, `ui`, `font-terminus-12`, `-16`, `-16-bold`, `-32-bold`), `widgets` (`x11`, `ui`, `font-terminus-12`),
  `skin` (`x11`, `ui`, `bmp`) and `fbdev` (`fbdev`); the integration tests `xvfb` and `xauth` (`x11`) and
  `fbdev` (`fbdev`). A build without a target's features skips that target.

`rustfmt.toml` sets `max_width = 160` and `use_small_heuristics = "Max"`, which `cargo fmt` (CI's lint job, and
AGENTS.md's pre-commit list) holds the code to. `.gitignore` ignores `/target`.

## Tests
No test reads the manifest. The gate (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`) builds the crate with
every feature on and the integration tests, examples and doc tests against it by the package name; a manifest
cargo cannot read, or a package renamed, fails the gate with an error, not a `... FAILED` line. With
`--all-features` every feature is on whatever the manifest says of it, so removing a feature that nothing else
names (`x11-dns`, `font-terminus-20`, …), or even `bmp` (cargo only warns that two examples name it), leaves the
gate green: the code behind it is not compiled and its tests drop out. `cargo fmt --check`, the `--no-default-features`
builds and the 1.75 run are CI's other jobs, not the gate.

## Changes
none: imported

## Gate
- **R01-AC-1** — The package is named `protolith`, the name the integration tests, examples and doc tests import it by. *Verify:* the gate's build of `tests/fbdev.rs`, which imports `protolith::…` (`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --test fbdev`; renaming the package fails it with `cannot find module or crate protolith`).
- **R01-AC-2** — `[dependencies]` is empty. *Verify:* unpinned: adding a dependency fails no test.
- **R01-AC-3** — The features are `default = ["x11", "fbdev"]`, `x11`, `x11-dns` (implies `x11`), `fbdev`, `canvas`, `bmp` and `font` (each implies `canvas`), the nine `font-terminus-*` features (each implies `font`) and `ui` (implies `font`). *Verify:* unpinned: the gate turns every feature on, so removing one, or one of its implications, fails no test.
- **R01-AC-4** — Each example and the integration tests `xvfb`, `xauth` and `fbdev` name the features they need in `required-features`, so a build without them skips the target. *Verify:* unpinned: the gate builds with every feature on.
- **R01-AC-5** — `rust-version` is `1.75`, the licence is `(MIT OR Apache-2.0) AND OFL-1.1`, and the published package leaves out `.github/`, `AGENTS.md` and `CLAUDE.md`. *Verify:* unpinned: no test reads them (CI's 1.75 job runs on that toolchain whatever `rust-version` says).
- **R01-AC-6** — The code is formatted to `max_width = 160` with `use_small_heuristics = "Max"`. *Verify:* unpinned: CI's lint job (`cargo fmt --check`) checks it, not the gate.
- **R01-AC-7** — `.gitignore` ignores the build directory `/target`. *Verify:* unpinned: no test reads it.

## Risks
- Nothing in the gate notices a feature dropped or misdeclared: its code silently leaves the build and its tests
  with it. Only CI's feature builds and the examples' `required-features` (a warning, not an error) would show it.
- A new example, test target or feature means an edit here; such a node needs this node among its deps or owns.
- The `--no-default-features` builds in CI cover `x11`, `x11-dns`, `fbdev`, `canvas`, `bmp`, `font`,
  `font-terminus-16` and `ui` alone; the other eight `font-terminus-*` features are built only together, under
  `--all-features`.
