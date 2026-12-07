# X07 — banded-uploads

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | C01, P04, X04, X05, X06, T01, R03 | none | M |

**Owns:** nothing new; it changes `src/pixel.rs` (C01), `src/x11/proto/request.rs` (P04), `src/x11/connection.rs`
and `tests/xvfb.rs` (X05), the fake X server `src/x11/fake.rs` (X04), their tests in `src/pixel/tests.rs`, `src/x11/proto/request/tests.rs` and
`src/x11/connection/tests.rs` (T01), and `CHANGELOG.md` (R03).

**Resolves:** #1

## Purpose
Issue #1 part A, its second half: a window update stops holding full-size copies of the pixels it sends. Today
`Connection::present_rect` (`src/x11/connection.rs`) converts the whole area into `self.scratch`, a buffer kept for
the life of the connection at the size of the largest area ever presented (255,200 bytes for phonolite's playlist
window), then `upload` builds one `req::put_image` `Vec` per band, bands split only by the server's maximum request
length (256 KB without BIG-REQUESTS), which `Client` copies once more into its output buffer.

After this node each PutImage is built in place, one band at a time, in the client's output buffer (X06's
`Client::send_built`): the 24-byte PutImage header, then the band's rows converted straight from the frame. The band
height is chosen so that the request stays within the 32 KB budget, `OUT_BUF_CAP` (`SPEC.md`, OD1). `scratch` is
removed; the connection keeps no conversion buffer and allocates none per present.

The pieces:
- `PixelFormat::convert_rows(frame, area, dst_stride, rows, out: &mut Vec<u8>)` (`src/pixel.rs`) appends the
  converted rows `rows` (a range of row offsets within `area`) to `out`, each padded to `dst_stride`, without
  clearing `out`; `convert` keeps its behaviour.
- `req::put_image_header(drawable, gc, width, height, dst_x, dst_y, depth, data_len, out: &mut Vec<u8>)`
  (`src/x11/proto/request.rs`) appends the PutImage header for `data_len` bytes of image data; `put_image` keeps its
  behaviour and equals the header followed by the data.
- A band split by a byte budget: as many whole rows as fit in the budget after the header; when one row alone does
  not fit, the row is sent in pieces of whole pixels (narrower PutImages side by side), so that no request exceeds
  the budget.

## Tests
Unit tests in `pixel::tests` (`src/pixel/tests.rs`), `x11::proto::request::tests` (`src/x11/proto/request/tests.rs`)
and `x11::connection::tests` (`src/x11/connection/tests.rs`) against the fake X server, and one end-to-end test in
`tests/xvfb.rs`. Quick gate: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib -- pixel:: x11::proto::request::
x11::connection::` and `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --test xvfb`.

## Changes
- `src/pixel.rs`: `convert_rows`.
- `src/x11/proto/request.rs`: `put_image_header`; the band split by a byte budget (in place of, or beside,
  `put_image_bands`).
- `src/x11/connection.rs`: `present_rect` and `upload` build each band with `send_built`; `scratch` removed.
- `tests/xvfb.rs`: the readback test of X07-AC-7.
- `src/x11/fake.rs` (and the setup helpers in `src/x11/proto/setup/tests.rs`): a screen with 24 bits per pixel and a
  32-bit scanline pad, for X07-AC-4, if the tester needs one (test infrastructure, a test path for the role guard).
- `CHANGELOG.md`, under the unreleased version: banded uploads at the 32 KB budget, the removed conversion buffer,
  and the release-size delta.

## Gate
- **X07-AC-1** — `convert_rows` appends, without clearing `out`, exactly the bytes `convert` writes for the same rows of the same area, for each supported pixel format, at odd widths and with a stride larger than the row. *Verify:* a new test `pixel::tests::convert_rows_matches_convert` in `src/pixel/tests.rs`.
- **X07-AC-2** — `put_image_header` followed by the image data equals `put_image` with that data, and its length field counts the data. *Verify:* a new test `x11::proto::request::tests::put_image_header_matches_put_image` in `src/x11/proto/request/tests.rs`.
- **X07-AC-3** — `present_rect` of a 275 × 232 area on a depth-16 display (16 bits per pixel) and a depth-24 display with 32 bits per pixel sends PutImages whose image data, concatenated in order, equals `convert` of the whole area, whose positions and heights tile the area, and none of which (header included) is longer than 32,768 bytes. *Verify:* a new test `x11::connection::tests::present_rect_sends_bands_within_budget` in `src/x11/connection/tests.rs`.
- **X07-AC-4** — Band boundaries hold with stride padding: odd widths, and 24 bits per pixel with a 32-bit scanline pad, give the same data as `convert` of the whole area, each band starting on a row boundary. *Verify:* a new test `x11::connection::tests::bands_respect_scanline_padding` in `src/x11/connection/tests.rs`.
- **X07-AC-5** — An area one row of which is longer than the budget (for example 9,000 pixels wide at 32 bits per pixel) is sent as PutImages of at most 32,768 bytes each that together cover the area with the pixels `convert` gives. *Verify:* a new test `x11::connection::tests::rows_wider_than_budget_are_split` in `src/x11/connection/tests.rs`.
- **X07-AC-6** — The connection keeps no conversion buffer: after presenting a 275 × 232 frame twice, and then a 550 × 464 one, the connection holds no buffer of the frame's size (no `scratch`), and the client's output buffer's capacity is at most 32,768 bytes. *Verify:* a new test `x11::connection::tests::present_keeps_no_frame_sized_buffer` in `src/x11/connection/tests.rs`.
- **X07-AC-7** — On Xvfb, a 275 × 232 window presented with a frame of distinct pixels, and then a part of it presented with `present_rect`, reads back through `GetImage` of the window as exactly the presented pixels. *Verify:* a new test in `tests/xvfb.rs`, `banded_present_reads_back`.
- **X07-AC-8** — `CHANGELOG.md`'s unreleased section names the banded uploads, the 32 KB budget and the removed conversion buffer, and the PR reports the release-size delta on the i486 build (non-negotiable 2). *Verify:* the CHANGELOG diff and the size table in the PR.

## Risks
- More, smaller requests per update: at a 32 KB budget a 550 × 464 area at 32 bits per pixel is about 32 PutImages
  instead of four. The issue expects the server to start drawing sooner on a 486; if the PR's measurements show a
  slowdown, it says so.
- The fbdev presenter (`src/fbdev.rs`) also calls `convert`; it is not changed here, and the issue does not cover its
  memory.
- The server-side backing pixmap per window (issue #1, "Related, smaller") stays: it is the price of server-side
  expose handling.
- Issue #1 suggests an allocation test with a counting global allocator; implementing `GlobalAlloc` needs
  `unsafe impl`, which non-negotiable 1 rules out, so X07-AC-6 checks the buffers' capacities instead.
