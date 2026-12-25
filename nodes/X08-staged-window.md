# X08 — staged-window

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | C01, P04, X04, X05, X06, X07, C04, R03, T01 | none | M |

**Owns:** nothing new.

**Resolves:** #27

## Purpose

With `staging` and `x11`, stage through the same C04 operation as fbdev. The connection stays usable
between steps. On Expose the server must restore the last published image even during allocation or
conversion. Only publication can change the committed backing pixmap. The existing `Present` path,
including issue #1's output bound, stays in force.

## Tests

Use the strict fake for request order, sizes, stale ids, interrupted operations, errors and buffer
capacities. Run the connection tests with `cargo test --all-features --lib -- x11::connection::`.
One Xvfb case in `tests/xvfb.rs` covers depths 16 and 24. Only a real server can discard covered
window contents, generate the uncover event and let an independent client inspect the resulting
window. Run the full Xvfb target with the required-server environment set. Reproduce #27's leak first:
a private upload to the committed pixmap followed by cover, uncover and poll shows the unfinished row.

## Changes

1. Bind C04 to the creating connection, window lifetime, backing generation, dimensions and wire
   format. In `src/x11/connection.rs` (X05) let the caller handle input during preparation. Check the
   binding again before publication. No event dispatch while mutating the committed backing store.
2. Reuse X07's band planner and X06's direct request construction. Pack clipped native rows straight
   into the request, respecting X11 padding. Group compatible runs; finish uploads before copying.
   Treat a failed publication as consumed. If backing pixels are uncertain, require a full repair
   before copying them or accepting further partial work.
3. Extend `src/x11/fake.rs` (X04) only as needed for strict request and fault checks. Add connection
   unit tests in `src/x11/connection/tests.rs` (T01), window readback in `tests/xvfb.rs` (X05) and
   the tested contract in `README.md` and `CHANGELOG.md` (R03).

## Gate

- **X08-AC-1** — At depths 16 and 24, poll real events inside a multi-band conversion. Cover and uncover the window and force an actual Expose. Both the window and backing pixmap still show the complete old pattern then and on cancellation. After publish and a round trip both show the complete new pattern, including unchanged holes and latest overlaps, also after another uncover. *Verify:* `staged_expose_during_conversion` in `tests/xvfb.rs` with independent window GetImage and backing-store readback.
- **X08-AC-2** — No staged image request escapes before publication. Reject another connection with a matching numeric XID, another window, a reused id, a closed target, a resized or replaced backing store or a changed layout before uploading. A poll can observe these changes or cancel. *Verify:* `staged_target_must_still_match` in `src/x11/connection/tests.rs` against scripted events and exact request counts.
- **X08-AC-3** — Each PutImage, including its header and padding, fits the smaller of the server limit and 32,768 bytes. Its scanlines reconstruct exactly the clipped damage at 16, packed 24 and 32 bits per pixel, including odd strides, nonzero origins, horizontal splits and partial last bands. No whole-rectangle repack, retained connection scratch or per-request image copy. *Verify:* `staged_requests_obey_both_limits` in `src/x11/connection/tests.rs` using X07's byte and buffer-capacity oracles.
- **X08-AC-4** — Coalesce 400 compatible consecutive full-width rows into fewer than 400 uploads and visible copies when the server budget permits. Never upload gaps. Exact uploads precede the first visible copy; any expanded final copy reads only authoritative backing pixels. Limit extra copied area and keep isolated updates exact when distant. *Verify:* `staged_copy_plan_preserves_gaps` in `src/x11/connection/tests.rs` checking order, counts, pixel and wire bytes and the copied union for contiguous rows, a 40-column dot grid and two distant dots.
- **X08-AC-5** — Stop on submission failure. Report asynchronous errors through the existing error path. After an interrupted upload, Expose cannot replay partly uploaded backing bytes. A complete repaint restores operation; publication consumes the update once. *Verify:* `failed_staged_upload_requires_recovery` in `src/x11/connection/tests.rs` with a failure after a successful band, a queued Expose and a complete retry.
- **X08-AC-6** — Existing immediate presentation and polling still pass. Both opt-in backends build alone and together. Record i486 release size, request and byte counts, retained and temporary bytes, and timings for conversion, publish return and server fence separately. *Verify:* the full gate including X07-AC-3 to X07-AC-7, feature builds, tested README and CHANGELOG diffs and the PR's measurement table.

## Risks

Repacking a subrectangle into a full-size temporary would undo #1. Polling after changing even one
band of the backing pixmap can expose the next frame early. A valid snapshot does not imply atomic
scanout. The #27 sweep found that grouping sparse copies beyond one grid row increased work. Use a
bound on overdraw. Keep strip cadence separate from PutImage limits. Compare publication and the
longest interval between polls on the same guest; avoid a CI threshold on wall time.
