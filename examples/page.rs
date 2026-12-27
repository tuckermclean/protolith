//! Use the same strike in a band painter and on a canvas.
use protolith::canvas::Canvas;
use protolith::font::page::{builtin, Family, Request};
use std::time::Instant;

fn main() {
    let request = Request { family: Family::Sans, size_64: 16 * 64, bold: false, italic: false };
    let text = "Wii gj ČĆŽŠĐ é";
    // The default path never reads DISPLAY.
    let face = match std::env::args().nth(1) {
        #[cfg(feature = "page-x11")]
        Some(pattern) => match protolith::x11::Connection::open() {
            Ok(mut display) => {
                use protolith::font::page::Server;
                let mut fonts = Server::new(display.client(), 256 * 1024);
                let start = Instant::now();
                let face = fonts.resolve(&pattern, request);
                let cold = (fonts.requests(), fonts.wire_bytes());
                println!("cold: {} requests, {} bytes, {} us including waits", cold.0, cold.1, start.elapsed().as_micros());
                let _again = fonts.resolve(&pattern, request);
                println!("second lookup: {} requests, {} bytes, {} cache bytes", fonts.requests() - cold.0, fonts.wire_bytes() - cold.1, fonts.cache_bytes());
                face
            }
            Err(e) => {
                eprintln!("No display ({e}), using built-in font");
                builtin(request)
            }
        },
        _ => builtin(request),
    };
    let width = face.measure_64(text);
    let mut surface = Canvas::new(320, 64);
    let start = Instant::now();
    // A band painter clips these rows against its own destination. The
    // mask stays valid until the face is released. The pen is in 1/64 px.
    let mut external = Canvas::new(320, 64);
    let mut pen = 0;
    let mut ink = 0;
    for ch in text.chars() {
        let glyph = face.glyph(ch);
        if glyph.stride != 0 {
            for row in glyph.rows.chunks_exact(glyph.stride) {
                ink += row.iter().map(|b| b.count_ones()).sum::<u32>();
            }
        }
        glyph.for_each_run(2 * 64 + pen, 32, |run| external.fill_rect(run, 0xffffff));
        pen += i64::from(glyph.advance_64);
    }
    assert_eq!(pen, width);
    assert_eq!(face.draw(&mut surface, text, 2, 32, 0xffffff), width);
    assert_eq!(surface.pixels(), external.pixels());
    println!("{:?}: width {width}/64, {ink} native ink pixels, {} us local walk and draw", face.metrics(), start.elapsed().as_micros());
}
