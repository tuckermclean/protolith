# X01 — display

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | T01, X04, X05 | S |

**Owns:** `src/x11/display.rs`, finding the X server: `$DISPLAY` parsing and the `.Xauthority` lookup.

## Purpose
`src/x11/display.rs` (`x11::display`, re-exported as `x11::{Auth, DisplayName}`) turns a display name and an
`.Xauthority` file into where to connect and what to authenticate with. Both are pure functions over strings and
bytes; `DisplayName::from_env`, `Auth::load` and `hostname` are the thin wrappers that read the environment and
the filesystem.
- `DisplayName::parse` reads `[host]:display[.screen]` into a `Transport` (`Unix` for an empty host or `unix`,
  `Tcp(host)` otherwise, an IPv6 host bracketed as `[::1]:0`), a display number and a screen (default 0), and
  refuses DECnet (`host::0`), `protocol/host:0`, unbracketed IPv6 and numbers that do not fit; `DisplayError`
  names the refused text. `from_env` parses `$DISPLAY`, defaulting to `:0`. `socket_path` is
  `/tmp/.X11-unix/X<n>`, `tcp_port` is `6000 + n`, and `Display` writes the name back as `host:D.S`.
- `parse_xauthority` reads a whole `.Xauthority` file (a big-endian `u16` family, then four big-endian
  length-prefixed fields: address, display number, protocol name, data), stopping at the first truncated entry;
  `encode_xauthority` is its inverse. `family` holds the address families (`INTERNET`, `INTERNET6`, `LOCAL`,
  `WILD`).
- `auth_addresses` lists the `(family, address)` pairs an entry may be filed under for a display, best first, as
  Xlib does: `LOCAL` with this host's name for a local socket or a TCP display that is this machine, then each
  resolved address (`INTERNET`, an IPv4-mapped IPv6 address as `INTERNET`, else `INTERNET6`). `select_auth`
  picks the first entry in file order with one of those addresses (or family `WILD`), the display's number (or
  an empty one) and the protocol `MIT-MAGIC-COOKIE-1` (libXau's rule).
- `Auth` holds a protocol name and data (`Auth::none`, `Auth::cookie`); `Auth::load` reads `$XAUTHORITY` (else
  `$HOME/.Xauthority`) and falls back to no credentials. The `Debug` of `AuthEntry` and `Auth` prints the cookie's
  length, never its bytes.

## Tests
The unit tests in `src/x11/display.rs` (`mod tests`, 15 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- x11::display::`) parse display names and build `.Xauthority` entries field by field.
`tests/xauth.rs` (X05; `--test xauth`) starts an Xvfb that requires a cookie and connects with the cookie
`Auth::load` finds through `$XAUTHORITY`; `magic_cookie_authentication` in `tests/xvfb.rs` (X05) hands Xvfb a
file written by `encode_xauthority`.

## Changes
none: imported

## Gate
- **X01-AC-1** — `DisplayName::parse` reads `:0`, `:1.2` and `unix:0.0` as the local socket (`Transport::Unix`) with display and screen numbers, the screen 0 when absent. *Verify:* `x11::display::tests::parses_local_forms` in `src/x11/display.rs`.
- **X01-AC-2** — `parse` reads `localhost:11.0`, `10.0.0.2:0` and `[::1]:10` as `Transport::Tcp` with the host, an IPv6 host without its brackets. *Verify:* `x11::display::tests::parses_tcp_forms` in `src/x11/display.rs`.
- **X01-AC-3** — `parse` refuses an empty name, a name with no colon, `:`, a non-numeric display or screen, DECnet `host::0`, `tcp/host:0`, a display number past 65535 and an unbracketed IPv6 address (`::1:0`). *Verify:* `x11::display::tests::rejects_garbage` in `src/x11/display.rs`.
- **X01-AC-4** — `to_string` gives back `:0.0`, `localhost:11.0` and `[::1]:10.0` from their parse, an IPv6 host in brackets. *Verify:* `x11::display::tests::display_round_trips_through_to_string` in `src/x11/display.rs`.
- **X01-AC-5** — `tcp_port` is 6000 plus the display number (6011 for `localhost:11`), and `socket_path` is `/tmp/.X11-unix/X<n>`. *Verify:* `x11::display::tests::socket_and_port` in `src/x11/display.rs`.
- **X01-AC-6** — `parse_xauthority` reads back what `encode_xauthority` writes, each entry's family, address, number, name and data in that order. *Verify:* `x11::display::tests::xauthority_round_trips` in `src/x11/display.rs`.
- **X01-AC-7** — A file cut anywhere parses to the complete entries before the cut, never to a partial one. *Verify:* `x11::display::tests::xauthority_truncation_keeps_complete_entries` in `src/x11/display.rs`.
- **X01-AC-8** — For a TCP display `localhost:11.0` resolved to `127.0.0.1`, the `LOCAL` entry under this host's name for display 11 is chosen over the one for display 10 (how `ssh -X` files a forwarded display). *Verify:* `x11::display::tests::ssh_forwarding_cookie_is_found_over_tcp_localhost` in `src/x11/display.rs`.
- **X01-AC-9** — A local-socket display is filed as `LOCAL` under this host's name: the entry with that name and the display's number is chosen over another host's and another display's. *Verify:* `x11::display::tests::local_socket_matches_by_hostname_and_number` in `src/x11/display.rs`.
- **X01-AC-10** — A TCP display on another machine gets no `LOCAL` candidate, only its address, and is matched by an `INTERNET` entry for that address, not by this host's name. *Verify:* `x11::display::tests::remote_tcp_matches_by_ip_and_not_hostname` in `src/x11/display.rs`.
- **X01-AC-11** — For `[::1]:0` resolved to `::1` (a loopback address) the candidates are `LOCAL` first, then `INTERNET6` with the 16 address bytes; an IPv4-mapped IPv6 address is a 4-byte `INTERNET` candidate. *Verify:* `x11::display::tests::ipv6_and_mapped_addresses` in `src/x11/display.rs`.
- **X01-AC-12** — An entry of family `WILD` matches any address and one with an empty display number matches any display, while a `WILD` entry for another display number does not match. *Verify:* `x11::display::tests::wildcard_and_empty_number_entries` in `src/x11/display.rs`.
- **X01-AC-13** — When several entries match, the first in file order wins, even a `WILD` one before an exact one. *Verify:* `x11::display::tests::file_order_wins_like_libxau` in `src/x11/display.rs`.
- **X01-AC-14** — An entry for another protocol (`XDM-AUTHORIZATION-1`) is skipped for a later `MIT-MAGIC-COOKIE-1` one. *Verify:* `x11::display::tests::unsupported_protocols_are_skipped` in `src/x11/display.rs`.
- **X01-AC-15** — The `Debug` output of an `AuthEntry` and of an `Auth` holds no byte of the cookie. *Verify:* `x11::display::tests::debug_never_prints_the_cookie` in `src/x11/display.rs`.
- **X01-AC-16** — Through `$XAUTHORITY`, `Auth::load` finds the cookie filed as `LOCAL` under this host's name and the display's number, skipping an entry for the next display, and a `Connection` opened with no explicit credentials authenticates with it to an Xvfb that requires it. *Verify:* `cookie_is_found_through_xauthority` in `tests/xauth.rs`.
- **X01-AC-17** — `parse_xauthority` reads the family big-endian (`LOCAL`, 256, as the bytes `1, 0`). *Verify:* `cookie_is_found_through_xauthority` in `tests/xauth.rs`.
- **X01-AC-18** — `encode_xauthority` writes each field's length big-endian, so an X server reads the file: Xvfb given it accepts the right cookie. *Verify:* `magic_cookie_authentication` in `tests/xvfb.rs`.
- **X01-AC-19** — A TCP display is local (filed as `LOCAL`) when its host is `localhost` or this host's own name, each on its own. *Verify:* unpinned: the only `localhost` display tested also resolves to `127.0.0.1`, a loopback address (X01-AC-11 pins the loopback rule), so dropping the `localhost` check fails no test, and nothing tests this host's own name.
- **X01-AC-20** — `encode_xauthority` writes the family big-endian. *Verify:* `x11::display::tests::xauthority_round_trips` in `src/x11/display.rs`.
- **X01-AC-21** — `DisplayName::from_env` gives `:0` when `$DISPLAY` is unset; `Auth::load` reads `$HOME/.Xauthority` when `$XAUTHORITY` is unset, and gives no credentials when there is no file or no matching entry. *Verify:* unpinned: no test unsets these variables or loads a missing file.
- **X01-AC-22** — `hostname` reads `/proc/sys/kernel/hostname`, else `/etc/hostname`, trimmed. *Verify:* unpinned: `tests/xauth.rs` files its entries with `hostname()` too, so any name it returns passes.
- **X01-AC-23** — `encode_xauthority` cuts a field longer than 65535 bytes to 65535. *Verify:* unpinned: no test writes such a field.
- **X01-AC-24** — The `Debug` output of an `AuthEntry` and of an `Auth` each shows the cookie's length as `<N bytes>`. *Verify:* unpinned: the test looks for `<16 bytes>` in the two outputs joined, so either one alone printing something else fails no test.

## Risks
- Only `MIT-MAGIC-COOKIE-1` is spoken; a display that needs `XDM-AUTHORIZATION-1` or another scheme connects with
  no credentials and is refused by the server.
- `Auth::load` falls back silently to no credentials (the server then decides); a wrong `$XAUTHORITY` shows only
  as the server's refusal.
- X01-AC-16 to X01-AC-18 rest on Xvfb (`tests/xauth.rs` and `tests/xvfb.rs`, both X05's); the gate sets
  `PROTOLITH_REQUIRE_XVFB=1` so that a missing Xvfb fails instead of skipping. `tests/xauth.rs` sets
  `$XAUTHORITY`, which is process-wide, so it is a test binary of its own.
- Parts of the matching rules, the fallbacks and the `Debug` output are unpinned (X01-AC-19, X01-AC-21 to
  X01-AC-24).
