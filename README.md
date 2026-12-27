# protolith

**Pixels in a window with nothing underneath.**

protolith puts a buffer of pixels on screen, in an X11 window or straight onto
the Linux console framebuffer, and hands you back the keyboard and mouse. It
is written directly against the X11 wire protocol and the framebuffer device:

- **no dependencies** — `std` only; no Xlib, no xcb, no C toolchain;
- **no `unsafe`** — `#![forbid(unsafe_code)]`, the whole crate;
- **no surprises** — every byte it sends or parses is covered by a test, and
  every feature that does not need a window manager is tested end to end
  against a real X server.

```rust,no_run
use protolith::x11::{Connection, Event, Key, WindowOptions};
use protolith::Frame;

fn main() -> protolith::Result<()> {
    let mut conn = Connection::open()?;
    let win = conn.create_window(WindowOptions::new(256, 256).title("gradient"))?;
    let pixels: Vec<u32> = (0..256 * 256).map(|i| (i % 256) << 16 | (i / 256) << 8).collect();
    conn.present(win, &Frame::xrgb(&pixels, 256, 256)?)?;
    loop {
        match conn.wait_event()? {
            Event::Key { key: Key::Escape, .. } | Event::CloseRequested { .. } => return Ok(()),
            _ => {}
        }
    }
}
```

## What it does

| | |
|---|---|
| **Connect** | `$DISPLAY` over the local socket or TCP — including SSH X11 forwarding (`localhost:10`) — with `MIT-MAGIC-COOKIE-1` from `.Xauthority`, matched the way Xlib matches it. A TCP display's host is an IP address, `localhost` or a name in `/etc/hosts`; names that need DNS take the `x11-dns` feature (libc's resolver is ~14 KB of a static binary). |
| **Draw** | Present `0x00RRGGBB` or RGBA frames, whole or by rectangle. Converted to any TrueColor visual of 8–32 bits in either byte order; split under the server's request limit. Each window keeps its last frame on the server, so exposure never needs your help. Server-side scrolling. Read-back. |
| **Windows** | Several per connection. Title, class, icon, fixed size, no decorations, always-on-top, override-redirect, transient-for (secondary windows), show/hide, minimize, move/resize, position query. **Non-rectangular** windows via SHAPE, with a mask-to-rectangles helper. **Window dragging** for borderless windows: handed to the window manager when it can, done by protolith when there is none. |
| **Window managers** | `Connection::become_window_manager` (redirection of the root's children; a second WM gets `Access`), frame windows that redirect their children (`WindowOptions::frame`), windows inside other windows (`WindowOptions::parent`), every event about other clients' windows as `Event::Foreign`, and the requests a window manager needs: reparent, save-set, passive key and button grabs, `AllowEvents`, `QueryTree`, server grabs, `KillClient`, synthetic `ConfigureNotify`. |
| **Input** | Keys (Shift, Caps/Shift Lock, Num Lock, autorepeat detection via XKB where available, media keys), buttons, wheel, coalesced motion with root coordinates, enter/leave, focus, close requests. A `Waker` to interrupt the event loop from another thread. |
| **Canvas** *(feature `canvas`)* | Software drawing on an owned image: fills, clipping, alpha blending (exactly rounded), sprite blits — copied, color-keyed or alpha-blended — and nearest-neighbor scaling, all total over any coordinates. Feature `bmp` decodes BMP sprite sheets (1/4/8/16/24/32-bit, RLE8 and RLE4, both row orders, Windows and OS/2 headers) — checked pixel for pixel against an independent decoder on a real classic skin. |
| **Text** *(feature `font`)* | A `Font` trait with two kinds: sprite-sheet fonts cut from a skin image (any cell size, any character order, color key or copy), and a Terminus Font subset (ASCII + Latin-1) drawn in any color — each size and weight its own feature (`font-terminus-16` is 3 KB of glyphs). |
| **Widgets** *(feature `ui`)* | Plain state structs: events in, a `Response` out, drawn onto a canvas when you choose — no widget tree, layout or callbacks. `Button` (fires on release inside), `Toggle`, `Slider` (horizontal or vertical, drag capture, wheel, keys), `List` (selection, double click, scrolling), and `TextField` (selection, word moves, mouse, scrolling; its buffer `TextEdit` needs no window). Focus follows clicks. Each draws a default bevel look, or is skinned from sprite sheets: `ButtonSprites`, `ToggleSprites`, and `SliderSprites` with `Frames` (track pictures that change with the value, linearly or out from the center); lists and text fields skin through colors and a `SheetFont`. |
| **Framebuffer** | `/dev/fbN` at 16/24/32 bpp with partial updates, for machines with no X at all. |
| **Escape hatches** | `x11::Client` sends any request and collects any reply, with sequence numbers, errors and events demultiplexed for you. `x11::proto` is the protocol as pure functions. |

Both backends implement one trait, `Present`, for code that should not care
where its pixels go.

### Bitmap pages

To measure and paint a line without a display, enable `page-sans`, `page-serif`
or `page-mono`. `page-fonts` selects all three. `page-x11` adds the core X
font reader with a small compiled-in mono fallback. Combine it with a
proportional family if you need that family offline. The existing `font` and
`ui` features do not select any of these options.

```rust
# #[cfg(feature = "page-fonts")] {
use protolith::font::page::{builtin, Family, Request};
use protolith::canvas::Canvas;

let face = builtin(Request { family: Family::Sans, size_64: 16 * 64,
                             bold: false, italic: false });
let mut band = Canvas::new(160, 32);
let width = face.measure_64("Wii gj");
assert_eq!(face.draw(&mut band, "Wii gj", 0, 20, 0xffffff), width);
# }
```

Keep the resolved `Face` for both layout and painting. The pen and advances use signed
1/64 pixels. Canvas origins and baselines are in whole pixels. The baseline increases downwards. `glyph` borrows
top-to-bottom, MSB-first rows. Use `for_each_run` for the same pixel spans as
`Face::draw`, including negative bearings and fractional cell boundaries.
For a C painter keep the face alive while reading its rows or copy them first.
The host owns aliases, shaping, line breaking, zoom, clipping and band buffers.
The `Font` adapter retains the widget convention of a top origin and whole
pixel advances.

Sans and serif select the nearest native strike in four styles. Headings
above 36 px use integer enlargement. Mono reuses the regular and bold 8×16
Terminus cells and slants them when requested. Sizes are capped at 128 px.
Zero has no ink or advance. Missing graphics use the face's replacement.
A disabled family falls back to the first enabled family in sans, serif,
mono order.

`Server::new(connection.client(), budget)` borrows an existing X11 client.
Use `list` for discovery, `load` for errors or `resolve` for built-in fallback.
Supply a name like `fixed` or a complete XLFD matching the desired style.
The server chooses the first match for a pattern. A cold load copies masks
from a private pixmap, releases the X resources and caches the face by
pattern and request. Loads may block. Resolve outside the paint loop.
Measurement and band painting then run locally, even after disconnect.
Compare `metrics()` before reusing line breaks when switching providers.
The byte limit covers retained entries. Temporary image replies (up to
8 MiB), allocator overhead and any faces the application keeps are extra.

Try `cargo run --example page --no-default-features --features page-fonts`
headless. Add `,page-x11` to the feature list and `-- fixed` to use the
current X server. [Source hashes and reproduction](tools/page-fonts/README.md)
include instructions to verify against the pinned consumer.

### Staging rectangles

With the default `staging` feature, start a `Pending::default()` for one
window or framebuffer. Use `stage` to snapshot a rectangle, or `stage_rows`
to run a callback between conversion bands. You can poll for events there.
Later writes win where rectangles overlap. Drop the update to cancel,
or pass it to `publish` once. X11 exposures use the previous backing
pixels while you stage. The framebuffer samples its pan at publication.
Publication itself can take several requests or writes and can fail
partway through. After an I/O error repaint the whole target.

## What it doesn't

Deliberately out of scope, so the crate stays small: OpenGL/Vulkan, Wayland
(XWayland works), XInput 2, XKB layout groups and input methods, the
clipboard, MIT-SHM, `BIG-REQUESTS` (large frames are banded instead), palette
(PseudoColor-only) displays, and input from the console framebuffer.

## How it is built

```text
Connection  windows, frames, events          x11::Connection
  Client    one socket, sequence numbers,     x11::Client
            replies / errors / events
    proto   the protocol as pure functions    x11::proto
PixelFormat frame → wire layout conversion    shared with fbdev
```

`proto` is sans-I/O: encoders return the exact request bytes, decoders take a
byte slice and are total — a truncated or hostile buffer gives `None` or
`Err`, never a panic. `Client` counts requests in 64 bits and widens every
16-bit stamp from the server, so a reply or error is always matched to the
request that caused it, even after the wire counter wraps.

## Testing

```sh
cargo test --all-features                            # everything; Xvfb tests skip if Xvfb is absent
PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features   # what CI runs: a missing Xvfb is a failure
```

Four tiers:

1. **Pure protocol and pixels** — every encoder byte-for-byte, every decoder
   (including BMP) against truncation and random input; canvas blits against
   a per-pixel reference over random rectangles and clips, blending
   rounding checked exhaustively.
2. **Fake server** — an in-process, scripted X server over a real socket pair
   drives `Client` and `Connection` deterministically: interleaved events and
   replies, errors routed by sequence number, 70 000-request wraparound,
   hostile byte streams, resize bursts, drags.
3. **End to end** — each test starts its own Xvfb (at 24, 16 and 8 bits deep,
   over Unix sockets, the abstract socket and TCP, with and without cookies,
   including lookup through `$XAUTHORITY`), then checks pixels by reading the
   window back with `GetImage`, injects real input with XTEST (keys, Caps
   Lock, held-key autorepeat, buttons, wheel, drags), and cross-checks window
   properties with `xprop` — oracles that are not protolith checking itself.
   Not covered end to end, because Xvfb runs no window manager: the
   `_NET_WM_MOVERESIZE` hand-off, always-on-top and minimize requests to a
   running WM (all byte-checked against the fake server).
4. **Framebuffer** — a scratch device file and fake sysfs, verifying every
   byte written and every byte that must not be.

Install `xvfb` and `x11-utils` to run all of it locally.

## Examples

```sh
cargo run --example hello     # paint with the mouse
cargo run --example shaped    # a borderless, rounded, draggable little player face
cargo run --example canvas --features bmp   # sprites, color key, blending, 2x scaling
cargo run --example text --features x11,ui,font-terminus-12,font-terminus-16,font-terminus-16-bold,font-terminus-32-bold
cargo run --example widgets --features x11,ui,font-terminus-12
cargo run --example skin --features x11,ui,bmp   # a skinned player face; pass an unpacked classic skin dir to wear it
cargo run --example fbdev     # a test card on /dev/fb0 (from a text console)
```

## Minimum Rust

1.75.

## Origin

protolith began as the X11 and framebuffer backends of
[Stele](https://github.com/tuckermclean/stele-browser), a document-web browser
for the 486 that must fit on a floppy, which is why it has no dependencies and
counts its bytes.

## License

MIT or Apache-2.0, at your option — except the embedded subset of
[Terminus Font](https://terminus-font.sourceforge.net/) by Dimitar Toshkov
Zhekov (`src/font/terminus/`, compiled in only by the `font-terminus-*`
features), which is under the SIL Open Font License 1.1; see
[`third_party/terminus-font/`](third_party/terminus-font/).

The opt-in sans and serif masks are Adobe/DEC X.Org bitmap subsets.
The [copyright and permission notices](tools/page-fonts/NOTICE) apply
to all copies, including binaries that embed the masks.
