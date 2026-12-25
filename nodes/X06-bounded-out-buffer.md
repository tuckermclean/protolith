# X06 — bounded-out-buffer

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | X04, T01, R03 | X07, X08 | M |

**Owns:** nothing new; it changes `src/x11/client.rs` (X04), its tests in `src/x11/client/tests.rs` (T01) and
`CHANGELOG.md` (R03).

**Resolves:** #1

## Purpose
Issue #1 part A, its first half: the client's request output buffer `Client::out` stops growing past its cap, the cap
becomes the band budget, and a caller can build a request straight into the buffer, so the banded uploads of X07
need no request `Vec` of their own.

Today (`src/x11/client.rs`) `OUT_BUF_CAP` is 64 KB; `enqueue` copies a request of at most `OUT_BUF_CAP` bytes into
`out` with `extend_from_slice` and writes a larger one straight to the socket; `out` starts at 4 KB, grows by
doubling and `flush` keeps its capacity, so it can reach just under 128 KB (measured on lintel: a 23,064-byte
PutImage then a 28-byte CopyArea left `out` at 46,128 bytes for the life of the connection).

After this node:
- `OUT_BUF_CAP` is 32,768 bytes (32 KB), the band budget (`SPEC.md`, OD1, settled as its default by the owner's
  answer to Q5 on the adoption issue).
- `out` never holds a capacity above `OUT_BUF_CAP`: it is allocated at `OUT_BUF_CAP` once and is never grown past it
  (the implementer may instead shrink it after a flush; the criterion is the capacity, not the method).
- `Client::send_built(len, build)` queues a request without a reply whose `len` bytes the closure
  `build: impl FnOnce(&mut Vec<u8>)` appends to the output buffer. It does what `enqueue` does for a request of
  that length (the sync every `SYNC_INTERVAL` requests, a flush when the request does not fit behind what is
  buffered, the next sequence number, which it returns) and the same checks: after `build` the appended bytes must
  be `len` long, a multiple of 4 and match their own length field; otherwise they are removed again, nothing is
  counted or sent, and the call returns `Error::InvalidArgument`. `len` above `OUT_BUF_CAP` returns
  `Error::InvalidArgument` without calling `build`, and above the server's maximum request length
  `Error::RequestTooLarge`, as `enqueue` does.

## Tests
Unit tests in `x11::client::tests` (`src/x11/client/tests.rs`, T01's file), against the strict fake X server
(`src/x11/fake.rs`), for each criterion below. Quick gate:
`PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features --lib -- x11::client::`.

## Changes
- `src/x11/client.rs`: `OUT_BUF_CAP` to 32 KB; `out` allocated once at `OUT_BUF_CAP` and kept at or below it;
  `send_built`.
- `CHANGELOG.md`, under the unreleased version: the 32 KB cap, the bounded buffer and `send_built`.

## Gate
- **X06-AC-1** — A request of exactly 32,768 bytes is buffered and sent on the next flush; one of 32,772 bytes flushes what is buffered first and is then written straight to the socket; the server sees every request in the order they were sent. *Verify:* a new test `x11::client::tests::out_buf_cap_is_32k` in `src/x11/client/tests.rs`.
- **X06-AC-2** — `out`'s capacity stays at or below `OUT_BUF_CAP`: after enqueueing requests just under `OUT_BUF_CAP` with flushes in between, after a 23,064-byte request followed by a 28-byte one, and after any request larger than `OUT_BUF_CAP`, `out.capacity() <= OUT_BUF_CAP`. *Verify:* a new test `x11::client::tests::out_capacity_stays_within_cap` in `src/x11/client/tests.rs`.
- **X06-AC-3** — `send_built` with a closure that appends a well-formed request sends the same bytes, and returns the same sequence number, as `send` with that request would. *Verify:* a new test `x11::client::tests::send_built_matches_send` in `src/x11/client/tests.rs`.
- **X06-AC-4** — `send_built` flushes first when the request does not fit behind what is buffered, and keeps the sync every `SYNC_INTERVAL` requests that `enqueue` does, so a reply or error to a later request still matches its sequence number. *Verify:* a new test `x11::client::tests::send_built_flushes_and_syncs_like_send` in `src/x11/client/tests.rs`.
- **X06-AC-5** — `send_built` whose closure appends a different number of bytes than `len`, or bytes whose length field disagrees with them, returns `Error::InvalidArgument`, leaves the buffer as it was and sends nothing; `len` above `OUT_BUF_CAP` returns `Error::InvalidArgument` without calling the closure; `len` above the server's maximum request length returns `Error::RequestTooLarge`. *Verify:* a new test `x11::client::tests::send_built_rejects_malformed_requests` in `src/x11/client/tests.rs`.
- **X06-AC-6** — The existing tests still pass, and `CHANGELOG.md`'s unreleased section names the 32 KB cap and `send_built`. *Verify:* the gate in CI, and the CHANGELOG diff in the PR.

## Risks
- A smaller cap makes requests between 32 KB and 64 KB go straight to the socket, after a flush, where they were
  buffered before; X07 keeps PutImages under the cap, so this matters only for other large requests.
- Allocating `out` at 32 KB up front raises the floor for a connection that only ever sends small requests (from
  4 KB); the owner chose the budget as the buffer's size (OD1).
- `send_built` hands the closure the buffer itself: a closure that panics leaves partial bytes. The node either
  truncates them (a guard) or documents that a panic poisons the connection; the PR says which.
