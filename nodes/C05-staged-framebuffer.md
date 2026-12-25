# C05 — staged-framebuffer

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | C01, C03, C04, R03, T01 | none | M |

**Owns:** nothing new.

**Resolves:** #27

## Purpose

With `staging` and `fbdev`, a caller can draw into a private C04 update, pause to handle input and
publish it to the console. One logical publication observes one pan offset. Presenting immediately is
still an independent operation. The common promise is privacy until publication starts; a display can
scan out while positioned writes are in progress.

## Tests

Use `fbdev::tests` in `src/fbdev/tests.rs` (T01) for pan and write counters and injected I/O failures.
One public path in `tests/fbdev.rs` checks the scratch file before, during and after publication.
Keep the separate immediate-present and panning tests. Run `cargo test --all-features --lib -- fbdev::`
and `cargo test --all-features --test fbdev`. Start with the scratch-device reproducer in issue #27:
the first of two direct rectangle writes is readable before the second is ready.

## Changes

1. In `src/fbdev.rs` (C03), bind C04 to one framebuffer instance and layout, allow polling between
   steps, recheck the destination, and consume the private update on publish. Validate before writes.
2. Take a fresh pan snapshot for each nonempty publication. Plan runs from exact damage and the source
   and device strides. Combine adjacent spans only when both sets of bytes are contiguous. Use the
   same write loop for a counted test sink and the real device. Handle short writes and failures.
3. Document staging, cancellation, failure recovery, the pan policy and the limits of visibility in
   `README.md` and `CHANGELOG.md` (R03). Report retained and peak memory and the i486 release delta.

## Gate

- **C05-AC-1** — The scratch file stays byte-identical across two private rectangles, an intervening input check during conversion, a dropped update and a cancelled conversion. Publication writes the latest clipped pixels, preserving gaps, padded strides and off-screen rows at 16, 24 and 32 bpp. A separate immediate present still takes effect at once. *Verify:* `staged_visibility_and_layout` in `tests/fbdev.rs`, including odd widths, nonzero origins, virtual rows and both pan axes.
- **C05-AC-2** — An empty publication does no I/O. A nonempty one samples pan exactly once, after staging, for every region. The next publication sees a changed offset. Reject foreign, stale or incompatible targets before any device write. *Verify:* `one_pan_snapshot_per_publish` in `src/fbdev/tests.rs` with two equal-sized devices, a counted pan reader and changed geometry.
- **C05-AC-3** — Four hundred adjacent full-stride rows in contiguous storage produce one positioned write when the writer accepts it all. A one-row hole, source gap, horizontal shift or padding splits a run. Isolated dots never overwrite intervening bytes. *Verify:* `batch_only_contiguous_spans` in `src/fbdev/tests.rs`, checking call counts, offsets, lengths and complete bytes.
- **C05-AC-4** — Short writes resume at the first unwritten byte. A zero write or permanent failure returns an error, stops submission and retires the update. An explicit complete repaint recovers the correct visible area without replaying old damage. *Verify:* `short_write_and_publish_recovery` in `src/fbdev/tests.rs` with a scripted writer and a failing second span.
- **C05-AC-5** — fbdev works without X11, documents the visibility boundary, and retains immediate presentation without private storage when staging is disabled. *Verify:* the independent fbdev builds with staging off and on, the C05-AC-1 readbacks, README and CHANGELOG diffs and the i486 size and byte-capacity table in the PR.

## Risks

A console can pan during publication. Refresh on the next publish, never reuse a saved pan from
staging. Earlier rows may have reached the device on failure. Do not claim rollback. Time the
1,000 dots, 400 adjacent rows and fragmented partial repaint of #27 on the guest with separate
conversion, writes and longest time between polls. Report the operation counts. CI checks counts
and bytes; device throughput is a recorded run.
