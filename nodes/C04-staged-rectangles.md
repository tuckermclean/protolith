# C04 — staged-rectangles

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | C01, C02, R01, R03, T01 | C05, X08 | M |

**Owns:** `src/staging.rs` and `tests/staging.rs`.

**Resolves:** #27

## Purpose

A caller can stop converting a large repaint to service input. Until the caller publishes, neither an
Expose nor a read from the framebuffer can show any of the new pixels. The same transaction rules apply
to both presenters. Existing `Present` methods stay immediate.

The optional `staging` feature supplies a private, owned pixel snapshot (`Pending` here). Create one
for a specific layout with explicit limits for retained and temporary storage. A software caller can
inspect the finished damage as spans without needing a device. Backend constructors bind the same kind of
update to a particular target and generation. A standalone snapshot cannot impersonate a bound update.
The caller can let go of each source frame when its stage returns. While working, borrow only the source
and private update across conversion steps. The caller must be free to poll the target between steps.

## Tests

Start with `tests/staging.rs` (public API under OD3). Use a per-pixel reference independent of the
damage planner and a counting yield hook. The same oracle covers small private blocks and promotion
to native surface storage. Run `cargo test --all-features --test staging`. Exercise the core alone
with `cargo test --no-default-features --features staging --test staging`. Record RED for the
missing API before implementing it. The unpublished-update experiment on issue #27 is a reproducer.

## Changes

1. Add the non-default `staging` feature and the test target in `Cargo.toml` (R01); gate the root
   export in `src/lib.rs` (C02). Use C01's existing frame, clipping and format semantics.
2. In `src/staging.rs` keep exact damage and owned, converted bytes. Start with changed rectangles.
   Reuse overlaps. Allow promotion only within budget. Full replacement retires obsolete damage.
   A dense allocation does not authorize painting gaps. Expose a testable accounting of storage.
3. Let a caller supply a positive row budget and yield between bands of initialization and conversion.
   Permit cancellation without publishing. Keep a logical rectangle intact for publication even when
   conversion takes many steps. Budget poll opportunities separately from X11 request packing.
4. Document source lifetime, budgeting, cancellation and the immediate path in `README.md` and
   `CHANGELOG.md` (R03), with an example and the measured release-size and memory deltas.

## Gate

- **C04-AC-1** — A clipped snapshot owns its bytes. Mutating the source after staging cannot change a finished update. Empty, disjoint and extreme coordinates do no work; zero rows is an error. Odd widths, padded input and both frame encodings agree with the pixel reference. *Verify:* `clip_and_snapshot` in `tests/staging.rs`.
- **C04-AC-2** — Newest staged pixels win. Rewriting a 16 × 16 spot 1,000 times after the first write grows neither pixel nor region capacity. After 1,000 isolated dots on a 40 × 25 grid at 20 × 16 spacing, a 640 × 320 repaint preserves the other 360 dots and every unstaged gap. A full repaint replaces all fragments. *Verify:* `damage_matches_reference_after_each_write` in `tests/staging.rs`, including seeded differential runs and a forced storage transition.
- **C04-AC-3** — Each work interval initializes or converts at most the caller's row budget, including a cold allocation and copying earlier damage on promotion. A 640 × 320 update at 16 rows gives at least 19 interior conversion yields. Cancellation at any yield makes the update unpublishable, including earlier writes; a fresh update works. *Verify:* `bounded_work_and_cancel` in `tests/staging.rs` with work counters and injected cancellation.
- **C04-AC-4** — Checked arithmetic and a caller-specified byte limit cover payload, reserved metadata, scratch and simultaneous old/new allocations. Too-large dimensions, a fragmented list or failed growth beyond the limit return an error before exceeding it. Dropping an update discards its damage. *Verify:* `staging_budget_includes_transition_peak` in `tests/staging.rs`, checking capacities on either side of the limit, including on the 32-bit build.
- **C04-AC-5** — Immediate callers need no new methods, allocations or features. The optional API builds on its own and with either backend. *Verify:* `present_stays_object_safe` in `tests/staging.rs`, the feature builds with and without `staging`, and the i486 release size and retained/peak byte table in the PR.

## Risks

The 64-region switch in the experiment is a tuning point. At RGB565 a second 800 × 434 surface
costs 694,400 bytes before metadata; fbdev can have a larger visible target. Fragmentation can
exhaust a 486's memory even with few changed pixels. Reject an over-budget operation without
touching a target. Bound zero-fill as well as conversion. Allocator and scheduler stalls mean a row
budget is a work bound, never a wall-clock guarantee.
