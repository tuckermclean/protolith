use super::*;

#[test]
fn full_repaint_replaces_fragmented_damage() {
    let layout = Layout { id: 1, bounds: Rect::from_size(19, 7), format: PixelFormat::RGB565, pad: 4 };
    let old = [0; 133];
    let first = Frame::xrgb(&old, 19, 7).unwrap();
    let mut p = Pending::default();
    for x in (0..19).step_by(2) {
        p.stage(layout, &first, Rect::new(x, 2, 1, 1)).unwrap();
    }
    let red = [0xff0000; 133];
    p.stage(layout, &Frame::xrgb(&red, 19, 7).unwrap(), layout.bounds).unwrap();
    let mut regions = p.updates(layout);
    let (rect, bytes, stride) = regions.next().unwrap();
    assert_eq!(rect, layout.bounds);
    assert!(regions.next().is_none());
    for row in bytes.chunks_exact(stride) {
        for pixel in row[..38].chunks_exact(2) {
            assert_eq!(pixel, [0, 248]);
        }
    }
}

#[test]
fn changing_rectangles_match_a_pixel_reference_after_every_write() {
    let mut seed = 1719u32;
    let mut next = |limit| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % limit
    };
    for format in [PixelFormat::RGB565, PixelFormat::XRGB8888] {
        let layout = Layout { id: 1, format, bounds: Rect::from_size(23, 17), pad: 4 };
        let mut p = Pending::default();
        let mut expected = [None; 23 * 17];
        for _ in 0..300 {
            let pixels = std::array::from_fn::<_, 391, _>(|_| next(1 << 24));
            let frame = Frame::xrgb(&pixels, 23, 17).unwrap();
            let r = Rect::new(next(29) as i32 - 4, next(22) as i32 - 3, next(12), next(14));
            p.stage(layout, &frame, r).unwrap();
            for (i, dest) in expected.iter_mut().enumerate() {
                if r.contains((i % 23) as i32, (i / 23) as i32) {
                    *dest = Some(format.quantize(pixels[i]));
                }
            }
            let mut got = [None; 391];
            for (area, bytes, stride) in p.updates(layout) {
                for y in 0..area.height as usize {
                    for x in 0..area.width as usize {
                        let offset = y * stride + x * format.bytes_per_pixel();
                        let pos = (area.y as usize + y) * 23 + area.x as usize + x;
                        got[pos] = Some(format.unpack(format.load(&bytes[offset..]).unwrap()));
                    }
                }
            }
            assert_eq!(got, expected);
        }
    }
}

#[test]
fn promotion_polls_while_copying_old_damage() {
    let layout = Layout { id: 1, bounds: Rect::from_size(130, 4), format: PixelFormat::RGB565, pad: 4 };
    let old = Frame::xrgb(&[0xff0000; 520], 130, 4).unwrap();
    let mut p = Pending::default();
    for x in (0..128).step_by(2) {
        p.stage(layout, &old, Rect::new(x, 0, 1, 4)).unwrap();
    }
    let mut polls = 0;
    p.stage_bands(layout, &old, Rect::new(129, 0, 1, 1), 1, || {
        polls += 1;
        Ok(())
    })
    .unwrap();
    // The final dot alone needs no yield. Each four-row column has three interior boundaries.
    assert!(polls >= 3 * 64);
    assert_eq!(p.updates(layout).count(), 65);
}
