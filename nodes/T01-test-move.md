# T01 — test-move

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | C01, C03, P01, P02, P03, P04, X01, X02, X03, X04, X05, G01, G02, F01, F02, U01, U02, U03, U04, U05, U06, U07 | C04, C05, G03, X06, X07, X08 | S |

**Owns:** `src/**/tests.rs`, the unit-test modules in files of their own: each source file's `tests` module, declared in the
source file by `#[cfg(test)] mod tests;`.

## Purpose
Today 22 source files hold their unit tests inline, as `#[cfg(test)] mod tests { … }` at the end of the file. The role
guard lets the tester write only test paths (`.noodlebot/roles.yaml`: `src/**/tests.rs` and `src/x11/fake.rs` on top of
the defaults), so a tester cannot add a unit test to any of them. This node moves each inline module into a file of
its own, leaving `#[cfg(test)] mod tests;` (or `#[cfg(test)] pub(crate) mod tests;` where the module is
`pub(crate)` today) in its place, with the tests unchanged. It comes before the other planned nodes that write unit
tests (`SPEC.md`, "State"; the owner's answer to Q9 on the adoption issue).

The moves (a `mod.rs` keeps its tests in its own folder; any other file gets a folder of its name):

| Source file | Its tests |
|---|---|
| `src/pixel.rs` | `src/pixel/tests.rs` |
| `src/fbdev.rs` | `src/fbdev/tests.rs` |
| `src/x11/proto/mod.rs` | `src/x11/proto/tests.rs` |
| `src/x11/proto/event.rs` | `src/x11/proto/event/tests.rs` |
| `src/x11/proto/setup.rs` | `src/x11/proto/setup/tests.rs` |
| `src/x11/proto/request.rs` | `src/x11/proto/request/tests.rs` |
| `src/x11/display.rs` | `src/x11/display/tests.rs` |
| `src/x11/keyboard.rs` | `src/x11/keyboard/tests.rs` |
| `src/x11/shape.rs` | `src/x11/shape/tests.rs` |
| `src/x11/client.rs` | `src/x11/client/tests.rs` |
| `src/x11/connection.rs` | `src/x11/connection/tests.rs` |
| `src/canvas/mod.rs` | `src/canvas/tests.rs` |
| `src/canvas/bmp.rs` | `src/canvas/bmp/tests.rs` |
| `src/font/mod.rs` | `src/font/tests.rs` |
| `src/font/terminus.rs` | `src/font/terminus/tests.rs` |
| `src/ui/mod.rs` | `src/ui/tests.rs` |
| `src/ui/edit.rs` | `src/ui/edit/tests.rs` |
| `src/ui/button.rs` | `src/ui/button/tests.rs` |
| `src/ui/slider.rs` | `src/ui/slider/tests.rs` |
| `src/ui/field.rs` | `src/ui/field/tests.rs` |
| `src/ui/list.rs` | `src/ui/list/tests.rs` |
| `src/ui/skin.rs` | `src/ui/skin/tests.rs` |

A module stays the same module (`crate::x11::client::tests`), so every test keeps its full name, and `super::`
paths, `use` lines and the helpers other test modules import (`ui::tests`, `x11::proto::event::tests`,
`x11::proto::setup::tests`) keep working unchanged.

## Tests
No new test: the existing unit tests are the evidence, unchanged. The red target is a command that finds an inline
test module: `! grep -rnE --include='*.rs' 'mod tests *\{' src` exits 1 today (22 matches) and 0 after the move.

## Changes
- Each of the 22 source files above: its `#[cfg(test)] mod tests { … }` block replaced by `#[cfg(test)] mod tests;`
  (keeping `pub(crate)` where it is), any attribute or doc comment on the block kept on the declaration.
- Each new `tests.rs`: the block's body, one indentation level less, otherwise byte for byte.

## Gate
- **T01-AC-1** — No source file under `src/` holds an inline test module: each of the 22 files of the table declares `#[cfg(test)] mod tests;` (`pub(crate)` where it was) and its tests are in the file the table names. *Verify:* `! grep -rnE --include='*.rs' 'mod tests *\{' src` exits 0, and the 22 files of the table exist.
- **T01-AC-2** — The tests are the same tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features -- --list` prints the same test names before and after (unit, integration and doc tests; a doc test's line number may change only if the source file's doc comments moved, which this node does not do), and the gate passes. *Verify:* the two `--list` outputs and their empty diff recorded in the PR, and CI's `test (stable)` and `test (1.75)` jobs.
- **T01-AC-3** — The test code is unchanged apart from the indentation: each new `tests.rs`, compared with the block it came from while ignoring whitespace, is identical, and in the source files only the `mod tests` lines change. *Verify:* `git diff -w origin/main HEAD -- src` recorded in the PR and reviewed.
- **T01-AC-4** — CI's other required checks pass: `cargo fmt --check`, clippy with `-D warnings`, rustdoc and the feature builds. *Verify:* the PR's CI run, every job green.

## Risks
- The imported nodes' specs name the source file a test is in (for example "in `src/canvas/bmp.rs`"); after the move
  the test is in that file's `tests.rs`, with the same full name. Those specs are history and stay as they are; a
  test's full name still finds it.
- `src/font/terminus/` already holds the generated `.bin` tables (out of scope); `tests.rs` there is owned here, not
  out of scope (the out-of-scope glob is `src/font/terminus/*.bin`).
- rustfmt may reflow a moved line now that it is one level less indented; that is a whitespace change, which
  T01-AC-3 allows, and `cargo fmt` decides it.
- The node owns every `src/**/tests.rs`, also those added later: a later node that adds unit tests depends on this
  one (see `SPEC.md`'s OD3 for a new source file's tests).
