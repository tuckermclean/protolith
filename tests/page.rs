#![cfg(feature = "page-fonts")]

use protolith::canvas::Canvas;
use protolith::font::page::{builtin, Family, Request, Source};
use protolith::Rect;

fn regular(family: Family, size_64: u32) -> Request {
    Request { family, size_64, bold: false, italic: false }
}

// Lodestone 4a727b0d, core/atlas.h. Each row samples one distinct style at 16 px.
#[test]
fn native_page_metrics_and_masks() {
    for (family, bold, italic, asc, desc, left, width, height, first_row, widths) in [
        (Family::Sans, false, false, 14, 4, 0, 10, 12, [12, 0], [21, 13, 9, 5]),
        (Family::Sans, false, true, 14, 4, -1, 10, 12, [1, 128], [22, 13, 9, 5]),
        (Family::Sans, true, false, 14, 4, 0, 11, 12, [14, 0], [23, 15, 10, 5]),
        (Family::Sans, true, true, 14, 4, -1, 11, 12, [1, 192], [23, 15, 9, 5]),
        (Family::Serif, false, false, 13, 4, 0, 12, 11, [4, 0], [26, 12, 7, 4]),
        (Family::Serif, false, true, 13, 4, -1, 10, 11, [0, 128], [24, 13, 7, 4]),
        (Family::Serif, true, false, 14, 4, 0, 11, 11, [4, 0], [27, 13, 7, 5]),
        (Family::Serif, true, true, 13, 3, -1, 11, 11, [0, 128], [25, 13, 7, 4]),
    ] {
        let face = builtin(Request { family, size_64: 16 * 64, bold, italic });
        let m = face.metrics();
        assert_eq!(m.source, Source::Builtin);
        assert!(!m.fallback);
        assert_eq!((m.size, m.scale, m.ascent_64, m.descent_64), (17, 1, asc * 64, desc * 64));
        let a = face.glyph('A');
        assert_eq!((a.left, a.top, a.width, a.height, a.stride), (left, -height, width, height as u16, 2));
        assert_eq!(&a.rows[..2], &first_row);
        for (run, expected) in ["Wii", "gj", "é", " "].into_iter().zip(widths) {
            assert_eq!(face.measure_64(run), expected * 64);
        }
        assert!(face.glyph(' ').rows.iter().all(|&x| x == 0));
        assert!(!face.glyph('é').replacement);
        assert!(face.glyph('🦀').replacement);
        assert_eq!(face.glyph('🦀').rows, face.glyph('�').rows);
        assert_eq!(face.measure_64("🦀"), face.measure_64("�"));
    }
}

#[test]
fn native_baseline_clip_and_external_rows_agree() {
    let face = builtin(regular(Family::Sans, 16 * 64));
    let a = face.glyph('A');
    assert_eq!(a.rows, &[12, 0, 12, 0, 18, 0, 18, 0, 18, 0, 33, 0, 33, 0, 127, 128, 64, 128, 64, 128, 128, 64, 128, 64]);
    assert_eq!(a.advance_64, 11 * 64);
    let mut canvas = Canvas::new(14, 18);
    canvas.set_clip(Rect::new(2, 4, 8, 11));
    assert_eq!(face.draw(&mut canvas, "A", 1, 14, 0xabcdef), 11 * 64);
    for y in 0..18 {
        for x in 0..14 {
            let ink = (2..10).contains(&x) && (4..14).contains(&y) && a.rows[(y - 2) * 2 + (x - 1) / 8] & (128 >> ((x - 1) % 8)) != 0;
            assert_eq!(canvas.pixels()[14 * y + x], if ink { 0xabcdef } else { 0 });
        }
    }
    canvas.pixels_mut().fill(0);
    assert_eq!(face.draw(&mut canvas, "gj", 1, 10, 1), 13 * 64);
    assert!(canvas.pixels()[10 * 14..].contains(&1));
    assert_eq!(face.glyph('j').left, -1);
    assert_eq!(face.draw(&mut canvas, "Wii", i32::MAX, i32::MIN, 1), 21 * 64);
}

#[test]
fn resolved_strikes_round_then_cap_and_zero_is_invisible() {
    for (em, size, scale, width) in [
        (8 * 64, 8, 1, 11),
        (9 * 64 + 31, 8, 1, 11),
        (9 * 64 + 32, 10, 1, 13),
        (16 * 64, 17, 1, 21),
        (20 * 64, 20, 1, 26),
        (32 * 64, 34, 1, 45),
        (128 * 64, 8, 16, 176),
        (u32::MAX, 8, 16, 176),
    ] {
        let f = builtin(regular(Family::Sans, em));
        let m = f.metrics();
        assert_eq!((m.size, m.scale), (size, scale));
        assert_eq!(f.glyph('W').scale, scale);
        assert_eq!(f.measure_64("Wii"), width * 64);
    }
    for family in [Family::Mono, Family::Sans, Family::Serif] {
        let f = builtin(regular(family, 0));
        let mut c = Canvas::new(40, 40);
        assert_eq!((f.metrics().ascent_64, f.metrics().descent_64), (0, 0));
        assert_eq!(f.measure_64("Wii"), 0);
        assert_eq!(f.draw(&mut c, "Wii", 2, 20, 1), 0);
        assert!(c.pixels().iter().all(|&x| x == 0));
    }
}

#[test]
fn mono_advance_retains_fractional_positions() {
    for bold in [false, true] {
        let f = builtin(Request { bold, ..regular(Family::Mono, 15 * 64 + 2) });
        let m = f.metrics();
        assert_eq!((m.size, m.scale, m.ascent_64, m.descent_64), (16, 1, 721, 241));
        assert_eq!(f.glyph('W').advance_64, 481);
        assert_eq!(f.measure_64("Wii gj é"), 8 * 481);
        assert_eq!(f.draw(&mut Canvas::new(96, 24), "Wii gj é", 0, 14, 1), 8 * 481);
    }
}

#[test]
fn sentence_fits_four_lines_at_eighty_eight_pixels() {
    let face = builtin(regular(Family::Sans, 16 * 64));
    // Each expected length fits, adding the next word would overflow.
    for (line, width, next) in [("The quick", 70, " brown"), ("brown fox", 71, " jumps"), ("jumps over", 80, " the"), ("the lazy dog", 88, "")] {
        assert_eq!(face.measure_64(line), width * 64);
        if !next.is_empty() {
            assert!(face.measure_64(&format!("{line}{next}")) > 88 * 64);
        }
    }
}

#[test]
fn mono_ink_tracks_the_requested_cell_and_clip() {
    for (bold, strike) in [(false, protolith::font::Terminus::REGULAR_16), (true, protolith::font::Terminus::BOLD_16)] {
        let rows = strike.glyph('W').unwrap();
        for px in [8, 16, 20, 32] {
            let face = builtin(Request { family: Family::Mono, size_64: px * 64, bold, italic: false });
            let cell = px as usize / 2;
            let baseline = 3 + px as i32 * 3 / 4;
            let mut actual = Canvas::new(40, 44);
            actual.set_clip(Rect::new(4, 5, 34, 35));
            assert_eq!(face.draw(&mut actual, "W W", 3, baseline, 1), 3 * cell as i64 * 64);

            // Lodestone core/text-fast.c draws 8x16 cells at em/16.
            // Invert the hard painter's pixel-center rule (core/gfx/gfx-raster.c).
            // The space between Ws must remain untouched at every zoom.
            let mut expected = vec![0; 40 * 44];
            for y in 5..40 {
                let row = (2 * (y - 3) + 1) * 8 / px as usize;
                if row >= 16 {
                    continue;
                }
                for x in 4..38 {
                    let column = (2 * (x - 3) + 1) * 8 / px as usize;
                    if matches!(column, 0..=7 | 16..=23) && rows[row] & (0x80 >> (column % 8)) != 0 {
                        expected[y * 40 + x] = 1;
                    }
                }
            }
            let differences = actual.pixels().iter().zip(&expected).filter(|(a, b)| a != b).count();
            assert_eq!(differences, 0, "{px}px bold={bold}");
        }
    }
}
