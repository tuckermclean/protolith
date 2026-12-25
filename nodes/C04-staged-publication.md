# C04 — staged-publication

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C01, C02, C03, X05, R01, R03 | none | M |

**Owns:** `src/pending.rs`, the private damage store, `src/pending/tests/staging.rs` and
`src/x11/connection/tests/staging.rs`, the staging unit tests, and `tests/xvfb/server.rs`, the shared Xvfb harness.

## Purpose

A caller can poll for input during a repaint without publishing a partially converted frame.
With `staging` and either backend, collect rectangles in `Pending::default()` using `stage` or
`stage_rows` and consume the update with `publish`. Drop it to cancel. Use the same device or
window throughout. Immediate presents still reach the target individually.

## Tests

Compare the stored updates to an independent pixel array after each write. Check device bytes
against a scratch framebuffer with fake sysfs. Exercise Expose during conversion on Xvfb because
only the server can show what a second client sees after uncovering the window. Run
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features`.

## Changes

1. C02 exports `Pending`. Clip and snapshot in the target format. Start with individual blocks,
   switch to a surface with exact damage when fragmented and keep newer pixels on overlaps.
   Split initialization and conversion into strips. On callback error discard the update.
2. C03 reads pan once at publication. Combine contiguous full rows where the device stride allows.
3. X05 stages outside the backing pixmap. Upload before copying to the window. Group copies
   from the backing pixmap while leaving gaps out of uploads. X06 and X07 own the transport budget.
4. R01 adds staging to the defaults, updating R01-AC-3, and R03 documents the API. The separate staging test paths
   leave T01 free to move the original inline tests. The feature adds no dependency.

## Gate

- **C04-AC-1** — Clipped, overlapping and repeated writes preserve unstaged pixels and the latest value through storage promotion. *Verify:* `changing_rectangles_match_a_pixel_reference_after_every_write` and `rectangles_overlap_and_repeated_writes_keep_the_latest_pixels`.
- **C04-AC-2** — A full repaint replaces previous fragments. *Verify:* `full_repaint_replaces_fragmented_damage`.
- **C04-AC-3** — Polling and Expose during conversion see the published image until publication. *Verify:* `expose_during_conversion_restores_only_the_published_pixels` and `poll_between_bands_keeps_the_last_frame_until_publish`.
- **C04-AC-4** — Staged bands stay private on fbdev while separate immediate calls reach the device independently. *Verify:* `bands_stay_off_the_device_until_publish` and `separate_presents_reach_the_device_one_band_at_a_time`.
- **C04-AC-5** — Publication respects pan, row padding and damage gaps, including when combining full rows. *Verify:* `polling_clipped_rows_preserves_pan_padding_and_damage_gaps` and `contiguous_full_rows_combine_but_skip_gaps_and_take_the_newest_write`.
- **C04-AC-6** — A cancelled conversion clears previous damage. Updates cannot cross devices or connections with identical layouts and ids. *Verify:* `cancelled_conversion_discards_earlier_damage`, `identical_layout_cannot_redirect_staged_pixels` and `matching_xids_on_other_connections_cannot_receive_damage`.
- **C04-AC-7** — Copying prior damage during promotion yields on long blocks. *Verify:* `promotion_polls_while_copying_old_damage`.

## Risks

The row budget bounds conversion strips. Allocation, migration of older pixels, publication and
device latency can still delay input. Fragmented updates can require a full target surface plus
metadata. A callback error clears the update.
Matching layouts do not prove device identity. Publication can fail partway and scanout can overlap
writes. Use a full repaint after a publication error.
