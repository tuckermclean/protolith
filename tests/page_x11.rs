#![cfg(feature = "page-x11")]

use protolith::canvas::Canvas;
use protolith::font::page::{builtin, Family, Request, Server, Source};
use protolith::x11::proto::event::RawEvent;
use protolith::x11::proto::request as req;
use protolith::x11::{Auth, Connection, Message, WindowId};
use protolith::Rect;

#[allow(dead_code)]
#[path = "xvfb/server.rs"]
mod server;

fn request() -> Request {
    Request { family: Family::Sans, size_64: 13 * 64, bold: false, italic: false }
}

#[test]
fn fixed_font_supplies_the_software_mask_and_leaves_events_queued() {
    let Some(x) = server::xvfb(24, &[], None) else { return };
    let mut conn = server::open(&x);
    let c = conn.client();
    let root = c.screen().root;
    let wid = c.generate_id().unwrap();
    c.send(&req::create_window(&req::CreateWindow {
        wid,
        parent: root,
        depth: 0,
        x: 0,
        y: 0,
        width: 10,
        height: 10,
        border_width: 0,
        class: req::WindowClass::InputOutput,
        visual: 0,
        attributes: req::WindowAttributes { event_mask: Some(req::event_mask::STRUCTURE_NOTIFY), ..Default::default() },
    }))
    .unwrap();
    c.send(&req::map_window(wid)).unwrap();
    let cookie = c.send_with_reply(&req::get_input_focus()).unwrap();
    let mut ids = [0; 3];
    for id in &mut ids {
        *id = c.generate_id().unwrap();
    }
    for &id in &ids {
        c.release_id(id);
    }
    let begin = c.last_sequence();
    let saved = {
        let mut fonts = Server::new(c, 1 << 20);
        let names = fonts.list("fixed", 1).unwrap();
        assert_eq!(names.len(), 1);
        assert!(names[0].eq_ignore_ascii_case("fixed"));
        let before = fonts.requests();
        let face = fonts.load("fixed", request()).unwrap();
        let cold = fonts.requests() - before;
        assert!(cold > 0);
        assert!(fonts.wire_bytes() > 0);
        assert_eq!(face.metrics().source, Source::Server);
        assert!(!face.metrics().fallback);
        let g = face.glyph('A');
        assert!(!g.replacement);
        assert!(g.rows.iter().any(|&byte| byte != 0));
        assert_eq!(face.glyph('W').advance_64, face.glyph('i').advance_64);
        let mut external = Canvas::new(32, 32);
        for row in 0..usize::from(g.height) {
            for col in 0..usize::from(g.width) {
                if g.rows[row * g.stride + col / 8] & (128 >> (col % 8)) != 0 {
                    let x = 8 + i32::from(g.left) + col as i32;
                    let y = 20 + i32::from(g.top) + row as i32;
                    external.pixels_mut()[y as usize * 32 + x as usize] = 1;
                }
            }
        }
        let mut software = Canvas::new(32, 32);
        assert_eq!(face.draw(&mut software, "A", 8, 20, 1), i64::from(g.advance_64));
        assert_eq!(software.pixels(), external.pixels());
        let warm = (fonts.requests(), fonts.wire_bytes());
        let again = fonts.load("fixed", request()).unwrap();
        assert_eq!(again.metrics(), face.metrics());
        assert_eq!(again.measure_64("Wii gj"), face.measure_64("Wii gj"));
        assert_eq!(again.draw(&mut software, "Wii gj", 0, 14, 1), face.measure_64("Wii gj"));
        assert_eq!((fonts.requests(), fonts.wire_bytes()), warm);
        fonts.clear();
        assert_eq!(fonts.cache_bytes(), 0);
        face
    };
    assert_eq!(c.wait_reply(cookie).unwrap()[0], 1);
    c.check_since(begin + 1).unwrap();
    assert!(matches!(c.poll_message().unwrap(),Some(Message::Event(e)) if e.event == RawEvent::MapNotify {window:wid}));
    // Reusing all three IDs checks both the client allocator and server cleanup.
    let mut reused = [0; 3];
    for id in &mut reused {
        *id = c.generate_id().unwrap();
        c.send(&req::create_pixmap(*id, root, 1, 2, 2)).unwrap();
    }
    ids.sort_unstable();
    reused.sort_unstable();
    assert_eq!(ids, reused);
    for id in reused {
        c.send(&req::free_pixmap(id)).unwrap();
        c.release_id(id);
    }
    c.check_since(begin + 1).unwrap();
    drop(conn);
    assert!(saved.measure_64("Wii") > 0);
    assert!(saved.glyph('A').rows.iter().any(|&b| b != 0));
}

#[test]
fn live_limits_missing_names_and_explicit_builtin() {
    let Some(x) = server::xvfb(24, &[], None) else { return };
    let mut conn = server::open(&x);
    let mut fonts = Server::new(conn.client(), 0);
    let before = fonts.requests();
    for invalid in ["", "é", &"a".repeat(256)] {
        assert!(fonts.list(invalid, 1).is_err());
        assert!(fonts.load(invalid, request()).is_err());
    }
    for limit in [0, 257, u16::MAX] {
        assert!(fonts.list("*", limit).is_err());
    }
    assert_eq!(fonts.requests(), before);
    let missing = "protolith-missing-font-xyz-30";
    assert!(fonts.list(missing, 1).unwrap().is_empty());
    assert!(fonts.load(missing, request()).is_err());
    let fallback = fonts.resolve(missing, request());
    assert!(fallback.metrics().fallback);
    assert_eq!(fallback.metrics().source, Source::Builtin);
    let direct = builtin(request());
    let mut a = Canvas::new(128, 32);
    let mut b = Canvas::new(128, 32);
    let run = "Wii gj é";
    assert_eq!(direct.draw(&mut a, run, 1, 20, 1), fallback.draw(&mut b, run, 1, 20, 1));
    assert_eq!(a.pixels(), b.pixels());
    assert!(a.pixels().contains(&1));
    for _ in 0..2 {
        let before = fonts.requests();
        assert_eq!(fonts.load("fixed", request()).unwrap().metrics().source, Source::Server);
        assert!(fonts.requests() > before);
        assert_eq!(fonts.cache_bytes(), 0);
    }
}

#[test]
fn live_cache_evicts_on_byte_pressure_and_surviving_faces_are_readable() {
    let Some(x) = server::xvfb(24, &[], None) else { return };
    let mut conn = server::open(&x);
    let cost = {
        let mut probe = Server::new(conn.client(), 1 << 20);
        probe.load("fixed", request()).unwrap();
        probe.cache_bytes()
    };
    assert!(cost > 0);
    let mut fonts = Server::new(conn.client(), cost);
    let first = fonts.load("fixed", request()).unwrap();
    assert_eq!(fonts.cache_bytes(), cost);
    let next = Request { size_64: 14 * 64, ..request() };
    fonts.load("fixed", next).unwrap();
    assert_eq!(fonts.cache_bytes(), cost);
    let before = fonts.requests();
    fonts.load("fixed", next).unwrap();
    assert_eq!(fonts.requests(), before);
    let fresh = fonts.load("fixed", request()).unwrap();
    assert!(fonts.requests() > before);
    assert_eq!(first.metrics(), fresh.metrics());
    assert_eq!(first.glyph('A').rows, fresh.glyph('A').rows);
    assert!(fonts.cache_bytes() <= cost);
}
