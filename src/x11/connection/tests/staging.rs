use super::*;

#[test]
fn rectangles_overlap_and_repeated_writes_keep_the_latest_pixels() {
    for depth in [16, 24] {
        let old = [0x0000ff; 35];
        let mut expected = old;
        let Some(x) = server::xvfb(depth, &[], None) else { return };
        let mut conn = server::open(&x);
        let win = conn.create_window(WindowOptions::new(7, 5).position(0, 0)).unwrap();
        conn.present(win, &Frame::xrgb(&old, 7, 5).unwrap()).unwrap();
        let format = conn.pixel_format();
        let area = Rect::from_size(7, 5);
        let mut pending = crate::Pending::default();
        // Gaps, clipped edges, a cross, and an update spanning earlier regions.
        let changes =
            [Rect::new(1, 1, 5, 2), Rect::new(2, 0, 2, 5), Rect::new(-2, 2, 6, 4), Rect::new(4, 0, 8, 2), Rect::new(10, 10, 2, 1), Rect::new(1, 2, 5, 2)];
        for (i, rect) in changes.into_iter().chain(std::iter::repeat(Rect::new(2, 2, 1, 1)).take(1000)).enumerate() {
            let pixels = std::array::from_fn::<_, 35, _>(|j| ((i * 32003 + j * 5371) & 0xffffff) as u32);
            let frame = Frame::xrgb(&pixels, 7, 5).unwrap();
            for (j, pixel) in expected.iter_mut().enumerate() {
                if rect.contains((j % 7) as i32, (j / 7) as i32) {
                    *pixel = pixels[j];
                }
            }
            conn.stage(win, &mut pending, &frame, rect).unwrap();
            while conn.poll_event().unwrap().is_some() {}
            assert_eq!(server::screen_pixels(&mut conn, win, area), old);
        }
        conn.publish(win, pending).unwrap();
        let expected = expected.map(|c| format.quantize(c));
        assert_eq!(server::screen_pixels(&mut conn, win, area), expected);
        assert_eq!(conn.read_pixels(win, area).unwrap(), expected);
    }
}

#[test]
fn expose_during_conversion_restores_only_the_published_pixels() {
    let Some(x) = server::xvfb(24, &[], None) else { return };
    let mut conn = server::open(&x);
    let win = conn.create_window(WindowOptions::new(2, 2).position(0, 0)).unwrap();
    let area = Rect::from_size(2, 2);
    let old = [0x0000ff; 4];
    let new = [0xff0000, 0xff0000, 0x00ff00, 0x00ff00];
    conn.present(win, &Frame::xrgb(&old, 2, 2).unwrap()).unwrap();
    conn.client.sync().unwrap();
    while conn.poll_event().unwrap().is_some() {}
    assert_eq!(server::screen_pixels(&mut conn, win, area), old);

    let frame = Frame::xrgb(&new, 2, 2).unwrap();
    let mut pending = crate::Pending::default();
    let mut calls = 0;
    conn.stage_rows(win, &mut pending, &frame, area, 1, |conn| {
        calls += 1;
        // Force a real Expose between bands. The round trip queues the
        // uncover events before we poll, without a timing race.
        let cover = conn.create_window(WindowOptions::new(2, 2).position(0, 0).override_redirect(true)).unwrap();
        conn.present(cover, &Frame::xrgb(&[0; 4], 2, 2).unwrap()).unwrap();
        assert_eq!(server::screen_pixels(conn, cover, area), [0; 4]);
        conn.destroy_window(cover).unwrap();
        conn.client.sync().unwrap();
        while conn.poll_event().unwrap().is_some() {}
        assert_eq!(server::screen_pixels(conn, win, area), old);
        Ok(())
    })
    .unwrap();
    // Two rows of private initialization, then one yield between conversions.
    assert_eq!(calls, 3);
    assert_eq!(server::screen_pixels(&mut conn, win, area), old);
    conn.publish(win, pending).unwrap();
    assert_eq!(server::screen_pixels(&mut conn, win, area), new);
    assert_eq!(conn.read_pixels(win, area).unwrap(), new);
}

#[test]
fn poll_between_bands_keeps_the_last_frame_until_publish() {
    let Some(x) = server::xvfb(24, &[], None) else { return };
    let mut conn = server::open(&x);
    let win = conn.create_window(WindowOptions::new(2, 2).position(0, 0)).unwrap();
    let area = Rect::from_size(2, 2);
    let old = [0x0000ff; 4];
    let new = [0xff0000, 0xff0000, 0x00ff00, 0x00ff00];
    conn.present(win, &Frame::xrgb(&old, 2, 2).unwrap()).unwrap();
    conn.client.sync().unwrap();
    while conn.poll_event().unwrap().is_some() {}
    assert_eq!(server::screen_pixels(&mut conn, win, area), old);

    let frame = Frame::xrgb(&new, 2, 2).unwrap();
    let mut pending = crate::Pending::default();
    conn.stage(win, &mut pending, &frame, Rect::new(0, 0, 2, 1)).unwrap();
    assert_eq!(server::screen_pixels(&mut conn, win, area), old);

    // Force a real Expose between bands. The round trip queues the
    // uncover events before we poll, without a timing race.
    let cover = conn.create_window(WindowOptions::new(2, 2).position(0, 0).override_redirect(true)).unwrap();
    conn.present(cover, &Frame::xrgb(&[0; 4], 2, 2).unwrap()).unwrap();
    assert_eq!(server::screen_pixels(&mut conn, cover, area), [0; 4]);
    conn.destroy_window(cover).unwrap();
    conn.client.sync().unwrap();
    while conn.poll_event().unwrap().is_some() {}
    let between = server::screen_pixels(&mut conn, win, area);

    conn.stage(win, &mut pending, &frame, Rect::new(0, 1, 2, 1)).unwrap();
    let before_publish = server::screen_pixels(&mut conn, win, area);
    conn.publish(win, pending).unwrap();
    assert_eq!(server::screen_pixels(&mut conn, win, area), new);
    assert_eq!(conn.read_pixels(win, area).unwrap(), new);
    assert_eq!(between, old, "unpublished band visible after Expose");
    assert_eq!(before_publish, old, "both bands must stay private until publication");
}

#[test]
fn matching_xids_on_other_connections_cannot_receive_damage() {
    let Some(first) = server::xvfb(24, &[], None) else { return };
    let Some(second) = server::xvfb(24, &[], None) else { return };
    let mut a = server::open(&first);
    let mut b = server::open(&second);
    let wa = a.create_window(WindowOptions::new(2, 2).position(0, 0)).unwrap();
    let wb = b.create_window(WindowOptions::new(2, 2).position(0, 0)).unwrap();
    assert_eq!(wa.xid(), wb.xid());
    let area = Rect::from_size(2, 2);
    b.present(wb, &Frame::xrgb(&[0; 4], 2, 2).unwrap()).unwrap();
    let mut p = crate::Pending::default();
    let red = Frame::xrgb(&[0xff0000; 4], 2, 2).unwrap();
    a.stage(wa, &mut p, &red, area).unwrap();
    assert!(b.stage(wb, &mut p, &red, area).is_err());
    assert!(b.publish(wb, p).is_err());
    assert_eq!(server::screen_pixels(&mut b, wb, area), [0; 4]);
    assert_eq!(b.read_pixels(wb, area).unwrap(), [0; 4]);
}
