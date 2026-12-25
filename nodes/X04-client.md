# X04 — client

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | C02, P01, P02, P03, P04, X01 | F04, T01, X05, X06, X07 | M |

**Owns:** `src/x11/client.rs`, one protocol connection: the socket, sequence numbers and the sorting of what the
server sends into replies, errors and events; and `src/x11/fake.rs`, the in-process fake X server the x11 unit
tests run against.

## Purpose
`src/x11/client.rs` (`x11::Client`, `Cookie`, `Message`) is the middle layer between P01 to P04's pure protocol
and X05's `Connection`.
- Connecting: `Client::connect` opens the local socket `/tmp/.X11-unix/X<n>` (on Linux falling back to the
  abstract socket of the same name) or TCP to port `6000 + n` of each of the host's addresses in turn (10 s
  timeout, `TCP_NODELAY`). Hosts are resolved without DNS (`resolve_locally`: an IP literal, a name in
  `/etc/hosts`, or `localhost` as `127.0.0.1` and `::1`); real DNS needs the `x11-dns` feature. With no explicit
  credentials it takes X01's `Auth::load` for the display (for TCP, for the address reached). `connect_env` uses
  `$DISPLAY`; `from_unix_stream` runs setup over a socket the caller connected. The handshake sends P03's setup
  request and parses its reply; a refusal is C02's `Error::Setup`, and the display's screen must exist.
- Sending: `send` and `send_with_reply` (a `Cookie`) check a request's length field and the server's maximum
  (`Error::RequestTooLarge`, `Error::InvalidArgument`), buffer it (flushed when the next would pass 64 KiB,
  `OUT_BUF_CAP`, on `flush` and before any wait; a larger request is written straight to the socket) and count
  it. Before the 16-bit wire counter could wrap with nothing stamped in between (`SYNC_INTERVAL`, 0xf000
  requests) it inserts a round trip.
- Receiving: every 16-bit stamp is widened to the 64-bit count against the last one seen. A reply or error for a
  request awaiting one goes to that request (`wait_reply`, `round_trip`; an error as `Error::X`); errors for
  requests without replies and events are queued in order as `Message`s (`poll_message`, which never blocks;
  `wait_message` with an optional timeout). `sync` round-trips; `check_since(seq)` syncs and takes the first
  queued error caused by a request from `seq` on. Packets announcing more than 256 MiB are `Error::Protocol`; a
  closed socket is `Error::Disconnected`.
- Dropping a `Client` flushes and, when requests are unanswered, waits up to a second for one more round trip, as
  `XCloseDisplay` does, since a server discards what a departed client left unread.
- `Client` gives its setup, screen, display name, resource ids (P03's allocator) and its socket (`AsFd`) for
  `poll(2)`.

`src/x11/fake.rs` (`#[cfg(test)]`) is a scripted X server on a `UnixStream::pair()` thread: it records every
request, answers the reply-bearing requests the unit tests send with plausible replies (atoms from 100,
properties kept per window, a small keymap with Num Lock on Mod2, SHAPE at major opcode 129; it does not answer
`GetImage`, which `read_pixels` sends, and reports no XKB), refuses a connection or fails
chosen opcodes with `BadMatch` on demand, answers a `PutImage` whose data disagrees with its geometry with
`BadLength`, and lets a test push raw bytes. It uses P03's `setup::tests` helpers to build its setup reply.

## Tests
The unit tests in `src/x11/client.rs` (`mod tests`, 20 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features
--lib -- x11::client::`) run against the fake server, which X05's unit tests use too. `tests/xvfb.rs` (X05)
connects real Xvfb servers over the Unix socket, its abstract twin, TCP and with a cookie.

## Changes
none: imported

## Gate
- **X04-AC-1** — Connection setup over a socket gives the server's setup: screen 0 with root depth 24 and the vendor `protolith test`. *Verify:* `x11::client::tests::handshake_parses_setup` in `src/x11/client.rs`.
- **X04-AC-2** — The setup request carries the credentials: the name `MIT-MAGIC-COOKIE-1` and the cookie's bytes. *Verify:* `x11::client::tests::handshake_sends_credentials` in `src/x11/client.rs`.
- **X04-AC-3** — A server that refuses the connection gives `Error::Setup` holding its reason. *Verify:* `x11::client::tests::refused_setup_is_a_setup_error` in `src/x11/client.rs`.
- **X04-AC-4** — Events that arrive ahead of a reply stay queued after the reply is collected. *Verify:* `x11::client::tests::events_queued_before_a_reply_are_kept_in_order` in `src/x11/client.rs`.
- **X04-AC-5** — An error in place of a reply goes to the request's waiter as `Error::X` with the request's opcode and sequence number, and is not also queued as a message. *Verify:* `x11::client::tests::error_for_a_reply_request_goes_to_its_waiter` in `src/x11/client.rs`.
- **X04-AC-6** — An error for a request without a reply is queued; `check_since` returns it (opcode and sequence 2 of 3) and removes it, so a second `check_since` succeeds. *Verify:* `x11::client::tests::error_for_a_void_request_is_queued_and_found_by_check` in `src/x11/client.rs`.
- **X04-AC-7** — `check_since` ignores an error of an earlier request and leaves it queued. *Verify:* `x11::client::tests::check_since_ignores_older_errors` in `src/x11/client.rs`.
- **X04-AC-8** — Two pipelined replies can be collected in either order, each by its own cookie, and a cookie redeemed once gives an error the second time. *Verify:* `x11::client::tests::pipelined_replies_are_matched_by_sequence` in `src/x11/client.rs`.
- **X04-AC-9** — After 70,000 requests without replies, which make the client insert round trips of its own (`GetInputFocus`), a reply still reaches its cookie and the last stamp seen equals the last request sent. *Verify:* `x11::client::tests::sequence_numbers_survive_16_bit_wraparound` in `src/x11/client.rs`.
- **X04-AC-10** — A 16-bit stamp is widened against the last one seen: with 0x1_fff0 seen and 0x2_0005 sent, 0xfff8 is 0x1_fff8 and then 0x0002 is 0x2_0002, which becomes the last seen. *Verify:* `x11::client::tests::widen_handles_wrap_relative_to_last_seen` in `src/x11/client.rs`.
- **X04-AC-11** — A request over the server's maximum is refused with `Error::RequestTooLarge` naming the maximum in bytes, one shorter than 4 bytes or whose length field disagrees with its size with `Error::InvalidArgument`, and none of them is counted. *Verify:* `x11::client::tests::oversized_and_malformed_requests_are_refused_locally` in `src/x11/client.rs`.
- **X04-AC-12** — `wait_message` with a timeout and nothing to read returns `None` after about that long, and a message once one arrives. *Verify:* `x11::client::tests::wait_with_timeout_returns_none` in `src/x11/client.rs`.
- **X04-AC-13** — Dropping a client with an unanswered request sends one `GetInputFocus` after it. *Verify:* `x11::client::tests::dropping_a_client_syncs_so_queued_requests_are_not_lost` in `src/x11/client.rs`.
- **X04-AC-14** — Dropping a client whose requests were all answered sends nothing. *Verify:* `x11::client::tests::dropping_an_idle_client_sends_nothing` in `src/x11/client.rs`.
- **X04-AC-15** — Dropping a client whose server has gone returns in under 2 seconds. *Verify:* `x11::client::tests::dropping_a_client_of_a_dead_server_does_not_hang` in `src/x11/client.rs`.
- **X04-AC-16** — A closed connection is `Error::Disconnected`. *Verify:* `x11::client::tests::disconnect_is_reported` in `src/x11/client.rs`.
- **X04-AC-17** — A packet split across reads is held until its rest arrives, then delivered whole. *Verify:* `x11::client::tests::events_split_across_reads_are_reassembled` in `src/x11/client.rs`.
- **X04-AC-18** — Random bytes from the server (40 streams) give errors or messages but never a panic or a hang, a stamp past the last request sent included. *Verify:* `x11::client::tests::a_hostile_byte_stream_never_panics` in `src/x11/client.rs`.
- **X04-AC-19** — A reply announcing a length past the 256 MiB limit is `Error::Protocol`. *Verify:* `x11::client::tests::absurd_reply_length_is_a_protocol_error` in `src/x11/client.rs`.
- **X04-AC-20** — `resolve_locally` gives an IP literal (an IPv6 one bracketed or not) as itself, the addresses `/etc/hosts` lists for a name, compared without case, `127.0.0.1` and `::1` for `localhost` in any case even without a hosts file, and nothing for a name it lacks. *Verify:* `x11::client::tests::hosts_resolve_without_dns` in `src/x11/client.rs`.
- **X04-AC-21** — With the display's socket file removed, `connect` reaches the server through the abstract socket of the same name. *Verify:* `connects_through_the_abstract_socket_when_the_file_is_gone` in `tests/xvfb.rs`.
- **X04-AC-22** — An Xvfb that requires a cookie accepts a connection with it, refuses one with a wrong cookie (`Error::Setup`, its message saying `refused`) and one with none. *Verify:* `magic_cookie_authentication` in `tests/xvfb.rs`.
- **X04-AC-23** — A raw `Client` on a real server receives a `MapNotify` for a window it mapped as `Message::Event`, and round-trips `GetGeometry`. *Verify:* `raw_client_sees_raw_events` in `tests/xvfb.rs`.
- **X04-AC-24** — On a real server, an error for a request sent after 70,000 others carries that request's full sequence number. *Verify:* `sequence_numbers_survive_wraparound_on_a_real_server` in `tests/xvfb.rs`.
- **X04-AC-25** — A `localhost:N` display connected over TCP carries the whole session (setup, a window, a present read back). *Verify:* `tcp_display_connects` in `tests/xvfb.rs`.
- **X04-AC-26** — TCP connects to port `6000 + N`, trying each resolved address in turn. *Verify:* unpinned: `tcp_display_connects` skips when the connection is refused, so a wrong port fails no test.
- **X04-AC-27** — With no explicit credentials, a TCP connection looks them up for the address it reached. *Verify:* unpinned: the only test that loads credentials (`tests/xauth.rs`, X01-AC-16) connects over the Unix socket.
- **X04-AC-28** — Requests are buffered and written on `flush`, before a wait, or when the next would pass 64 KiB; a request larger than the buffer is written to the socket directly, not copied into it. *Verify:* unpinned: the tests see what reaches the server, not when or through which buffer.
- **X04-AC-29** — A reply is matched to its request by its sequence number, not by the order replies arrive. *Verify:* unpinned: a server answers in order, so matching replies in arrival order fails no test.
- **X04-AC-30** — In `/etc/hosts`, text after `#` is ignored. *Verify:* unpinned: the test's comments sit where an unparsed word changes nothing.
- **X04-AC-31** — The display's screen (`:0.1` is screen 1) is used, and a screen the server lacks is `Error::InvalidArgument`; a server with no screens is `Error::Protocol`. *Verify:* unpinned: every test uses screen 0.
- **X04-AC-32** — Dropping a client waits at most one second for its last round trip; a reply nobody waits for is dropped; the body of a `GenericEvent` is skipped. *Verify:* unpinned: no test has a slow server, and none checks what happens to a stray reply or a generic event.
- **X04-AC-33** — With `x11-dns` a name `resolve_locally` lacks is looked up in DNS; without it, connecting to one is an `Io` error (`NotFound`) naming the feature. *Verify:* unpinned: no test connects to such a name.
- **X04-AC-34** — Events are queued in the order they arrive. *Verify:* `x11::connection::tests::autorepeat_pairs_become_one_repeat_press` in `src/x11/connection.rs`.

## Risks
- Breaking the automatic round trip makes `sequence_numbers_survive_16_bit_wraparound` hang (its `wait_reply`
  never returns) instead of failing; CI then fails on its time limit.
- The output buffer holds up to 64 KiB, and SPEC.md's issue #1 work (part A) changes how large frames reach it.
- `fake.rs` is test-only and imports P03's `setup::tests` helpers; it answers only the requests the crate's tests
  need, so a test of a new reply-bearing request extends it. AGENTS.md treats it as a test path.
- The Xvfb criteria (X04-AC-21 to X04-AC-25) rest on `tests/xvfb.rs` (X05); the gate sets
  `PROTOLITH_REQUIRE_XVFB=1` so that a missing Xvfb fails instead of skipping.
- The order of queued events (X04-AC-34) rests on a unit test of X05's `src/x11/connection.rs`: the test of
  X04-AC-4 queues two identical events.
- Parts of the client are unpinned (X04-AC-26 to X04-AC-33).
