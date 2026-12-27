# F04 — page-fonts

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, G01, F01, F02, X04, X05, R01, R03 | none | M |

**Owns:** `src/font/page/`, the shared page API, masks and X11 loader, `tests/page.rs` and `tests/page_x11.rs`,
the consumer and server checks, `examples/page.rs`, `tools/gen-page.py` and `tools/page-fonts/`, the generator and its provenance.

**Resolves:** #30

## Purpose

Offer the same face to a canvas widget and to a caller that reads masks while painting its own clipped bands.
The caller chooses the source and does its own line breaking. No display lookup in the static path.

## Tests

Use the reference at Lodestone `4a727b0` for the masks and positions, with independently generated X.Org data.
Compare the row visitor with baseline drawing. Run `cargo test --all-features --test page` headless.
Use `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --test page_x11` for server-only glyphs,
ordering, warm requests and eviction. Run the example on the console and against Xvfb.

## Changes

1. Extend F01 with a separate face and glyph interface. Select family, weight, slant and a bounded size.
   Keep the existing cell font contract. Use G01 for clipped output and F02 for the two 8 × 16 strikes.
2. Gate the families and server support independently in R01. Record origin, hashes and permission for every
   imported strike. Ship data and notices together. R03 documents the example and the host reflow key.
3. Use X05's existing connection and X04's reply handling to read core font metrics and private masks.
   Release temporary resources. Retain reusable pixels under a byte limit. Fall back to built-in fonts.

## Gate

- **F04-AC-1** — Sans, serif and mono preserve strike selection, styles, bearings, baseline metrics and 1/64 pixel advances. *Verify:* `tests/page.rs` against pinned metrics, including zero and capped sizes.
- **F04-AC-2** — Borrowed rows paint the same clipped glyphs as the software canvas. *Verify:* `tests/page.rs` for accents, narrow and wide runs, replacement, wrapping and descenders.
- **F04-AC-3** — Static strikes reproduce the reference without an X connection. *Verify:* regenerate the data and compare hashes, inspect upstream notices, and run `tests/page.rs` with DISPLAY unset.
- **F04-AC-4** — Live resolution returns readable masks or a deterministic fallback, keeping replies and events ordered. *Verify:* `tests/page_x11.rs` with a real server font and a missing name.
- **F04-AC-5** — Reused faces avoid per-glyph round trips, cache storage is bounded and failed requests release resources. *Verify:* `tests/page_x11.rs`, cold and warm counters, limits and repeated opens.
- **F04-AC-6** — Existing UI builds without the new data. *Verify:* the feature matrix, example, stable and 1.75 gates, and the PR's i486 release table.

## Risks

A different server font can change the layout. Compare metrics before reusing line breaks. A glyph
view borrows its face. External painting must keep that face alive. Server bitmap availability and
encodings vary. Build tools may require host utilities, but the target crate must stay std-only.
