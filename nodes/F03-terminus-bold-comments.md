# F03 — terminus-bold-comments

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | F02 | none | S |

**Owns:** nothing new; it changes comments in `src/font/terminus.rs` and `tools/gen-terminus.py` (F02).

**Resolves:** #15

## Purpose
Two comments say more than is true. `src/font/terminus.rs` (the doc comment on `Terminus`: "its `ter-u12b` is a copy
of the regular 6×12") and `tools/gen-terminus.py` (the comment on `SKIP`: "its ter-u12b is a copy of ter-u12n") call
upstream's 12 px bold a copy of the 12 px regular. Upstream's `ter-u12b.bdf` is not a copy of `ter-u12n.bdf`: six
block elements (U+2581 to U+258E) and its header lines differ. All 191 glyphs of the subset protolith ships are
identical in the two, though, so the regular table serves both and the generator skips 12 px bold.

After this node both comments say that: for the glyph subset protolith ships, upstream's 12 px bold is identical to
its 12 px regular, so there is no separate 12 px bold; the two upstream files differ outside that subset. F02's
Purpose already says the same ("the same bitmaps ... for all 191 glyphs of the subset (the two differ only in six
block elements, U+2581 to U+258E)"); it is history and stays as it is.

Comments only: no code, no generated table and no behaviour changes.

## Tests
No new test. The red target is `! grep -nE 'copy of (the regular|ter-u12n)' src/font/terminus.rs tools/gen-terminus.py`,
which exits 1 today and 0 after. F02's tests keep passing: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib --
font::terminus::`, and `cargo doc` builds the changed doc comment.

## Changes
- `src/font/terminus.rs`: the doc comment on `Terminus` about 12 px bold.
- `tools/gen-terminus.py`: the comment above `SKIP`. The upstream README's own words ("A copy of the normal 6x12 font
  is installed as bold") may stay as a quotation, marked as upstream's, next to what is true.

## Gate
- **F03-AC-1** — Neither comment calls upstream's 12 px bold a copy of the 12 px regular; both say that the two are identical for the glyph subset protolith ships and differ outside it (six block elements, U+2581 to U+258E). *Verify:* `! grep -nE 'copy of (the regular|ter-u12n)' src/font/terminus.rs tools/gen-terminus.py` exits 0, and the two comments in the PR's diff.
- **F03-AC-2** — Only comments change: the diff touches no code line, `tools/gen-terminus.py`'s `SKIP` is unchanged, and the gate and `cargo doc --all-features --no-deps` pass. *Verify:* the PR's diff and CI's `test` and `doc` jobs.

## Risks
- None beyond wording; the generated tables (`src/font/terminus/*.bin`, out of scope) are not regenerated.
