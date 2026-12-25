//! The framebuffer presenter against a scratch "device": an ordinary file
//! plus a fake sysfs directory. Exercises the real open/`pwrite` path and
//! checks every byte that lands — and every byte that must not.

use std::path::{Path, PathBuf};

use protolith::fbdev::Framebuffer;
use protolith::{Error, Frame, PixelFormat, Present, Rect};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A fake fb: `width x height` at `bpp`, rows `stride` bytes apart, the
/// device pre-filled with `0xAA` so untouched bytes are visible.
fn fake_fb(width: u32, height: u32, bpp: u32, stride: u32, modes: Option<&str>) -> (Scratch, PathBuf, PathBuf) {
    fake_fb_with(width, height, bpp, stride, &[("modes", modes)])
}

fn fake_fb_with(width: u32, height: u32, bpp: u32, stride: u32, files: &[(&str, Option<&str>)]) -> (Scratch, PathBuf, PathBuf) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let root = std::env::temp_dir().join(format!("protolith-fb-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let sysfs = root.join("fb0");
    std::fs::create_dir_all(&sysfs).unwrap();
    std::fs::write(sysfs.join("virtual_size"), format!("{width},{height}\n")).unwrap();
    std::fs::write(sysfs.join("bits_per_pixel"), format!("{bpp}\n")).unwrap();
    std::fs::write(sysfs.join("stride"), format!("{stride}\n")).unwrap();
    for (name, contents) in files {
        if let Some(c) = contents {
            std::fs::write(sysfs.join(name), c).unwrap();
        }
    }
    let dev = root.join("dev-fb0");
    std::fs::write(&dev, vec![0xAA; (stride * height) as usize]).unwrap();
    (Scratch(root), sysfs, dev)
}

fn pattern(w: u32, h: u32) -> Vec<u32> {
    (0..w * h).map(|i| i.wrapping_mul(0x9e37_79b9) >> 8).collect()
}

fn pixel_at(bytes: &[u8], fmt: PixelFormat, stride: u32, x: u32, y: u32) -> u32 {
    let off = (y * stride) as usize + x as usize * fmt.bytes_per_pixel();
    fmt.unpack(fmt.load(&bytes[off..]).unwrap())
}

fn check(dev: &Path, fmt: PixelFormat, stride: u32, w: u32, h: u32, expect: impl Fn(u32, u32) -> Option<u32>) {
    let bytes = std::fs::read(dev).unwrap();
    assert_eq!(bytes.len(), (stride * h) as usize, "the device never grows");
    for y in 0..h {
        for x in 0..w {
            match expect(x, y) {
                Some(c) => assert_eq!(pixel_at(&bytes, fmt, stride, x, y), fmt.quantize(c), "({x},{y})"),
                None => {
                    let off = (y * stride) as usize + x as usize * fmt.bytes_per_pixel();
                    assert!(bytes[off..off + fmt.bytes_per_pixel()].iter().all(|&b| b == 0xAA), "({x},{y}) must be untouched");
                }
            }
        }
        // Row padding beyond the visible width is never written.
        let pad_start = (y * stride) as usize + w as usize * fmt.bytes_per_pixel();
        assert!(bytes[pad_start..((y + 1) * stride) as usize].iter().all(|&b| b == 0xAA), "row {y} padding");
    }
}

#[test]
fn full_present_at_32_bpp_with_padded_stride() {
    let (_s, sysfs, dev) = fake_fb(37, 21, 32, 37 * 4 + 12, None);
    let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    assert_eq!(fb.pixel_format(), PixelFormat::XRGB8888);
    let px = pattern(37, 21);
    fb.present(&Frame::xrgb(&px, 37, 21).unwrap()).unwrap();
    check(&dev, PixelFormat::XRGB8888, 37 * 4 + 12, 37, 21, |x, y| Some(px[(y * 37 + x) as usize]));
}

#[test]
fn full_present_at_16_and_24_bpp() {
    for (bpp, stride) in [(16, 64), (24, 3 * 20 + 4)] {
        let (_s, sysfs, dev) = fake_fb(20, 9, bpp, stride, None);
        let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
        let fmt = fb.pixel_format();
        assert_eq!(fmt.bytes_per_pixel() as u32 * 8, bpp);
        let px = pattern(20, 9);
        fb.present(&Frame::xrgb(&px, 20, 9).unwrap()).unwrap();
        check(&dev, fmt, stride, 20, 9, |x, y| Some(px[(y * 20 + x) as usize]));
    }
}

#[test]
#[cfg(feature = "staging")]
fn rectangles_overlap_and_repeated_writes_keep_the_latest_pixels() {
    for depth in [16, 24, 32] {
        let old = [0x0000ff; 35];
        let mut expected = old;
        let (_s, sysfs, dev) = fake_fb(7, 5, depth, 32, None);
        let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
        fb.present(&Frame::xrgb(&old, 7, 5).unwrap()).unwrap();
        let before = std::fs::read(&dev).unwrap();
        let mut pending = protolith::Pending::default();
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
            fb.stage(&mut pending, &frame, rect).unwrap();
            assert_eq!(std::fs::read(&dev).unwrap(), before);
        }
        fb.publish(pending).unwrap();
        check(&dev, fb.pixel_format(), 32, 7, 5, |x, y| Some(expected[(7 * y + x) as usize]));
    }
}

#[test]
#[cfg(feature = "staging")]
fn bands_stay_off_the_device_until_publish() {
    let (_s, sysfs, dev) = fake_fb(2, 2, 16, 4, None);
    let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    fb.clear(0x0000ff).unwrap();
    let old = std::fs::read(&dev).unwrap();
    let pixels = [0xff0000, 0xff0000, 0x00ff00, 0x00ff00];
    let frame = Frame::xrgb(&pixels, 2, 2).unwrap();

    let mut pending = protolith::Pending::default();
    fb.stage(&mut pending, &frame, Rect::new(0, 0, 2, 1)).unwrap();
    let between = std::fs::read(&dev).unwrap();
    fb.stage(&mut pending, &frame, Rect::new(0, 1, 2, 1)).unwrap();
    let before_publish = std::fs::read(&dev).unwrap();
    fb.publish(pending).unwrap();
    check(&dev, fb.pixel_format(), 4, 2, 2, |x, y| Some(pixels[(2 * y + x) as usize]));
    assert_eq!(between, old, "first band reached the device early");
    assert_eq!(before_publish, old, "both bands must stay private until publication");
}

#[test]
fn separate_presents_reach_the_device_one_band_at_a_time() {
    let (_s, sysfs, dev) = fake_fb(2, 2, 16, 4, None);
    let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    fb.clear(0x0000ff).unwrap();
    let red = Frame::xrgb(&[0xff0000; 4], 2, 2).unwrap();
    fb.present_rect(&red, Rect::new(0, 0, 2, 1)).unwrap();
    check(&dev, fb.pixel_format(), 4, 2, 2, |_, y| Some(if y == 0 { 0xff0000 } else { 0x0000ff }));
    fb.present_rect(&red, Rect::new(0, 1, 2, 1)).unwrap();
    check(&dev, fb.pixel_format(), 4, 2, 2, |_, _| Some(0xff0000));
}

#[test]
fn present_rect_writes_only_its_rectangle() {
    let (_s, sysfs, dev) = fake_fb(30, 20, 32, 30 * 4, None);
    let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    let px = pattern(30, 20);
    let area = Rect::new(4, 3, 9, 7);
    fb.present_rect(&Frame::xrgb(&px, 30, 20).unwrap(), area).unwrap();
    check(&dev, PixelFormat::XRGB8888, 120, 30, 20, |x, y| area.contains(x as i32, y as i32).then(|| px[(y * 30 + x) as usize]));
}

#[test]
fn a_smaller_frame_leaves_the_rest_untouched_and_a_larger_one_is_clipped() {
    let (_s, sysfs, dev) = fake_fb(16, 16, 32, 64, None);
    let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    let small = pattern(5, 4);
    fb.present(&Frame::xrgb(&small, 5, 4).unwrap()).unwrap();
    check(&dev, PixelFormat::XRGB8888, 64, 16, 16, |x, y| (x < 5 && y < 4).then(|| small[(y * 5 + x) as usize]));

    let big = pattern(40, 40);
    fb.present(&Frame::xrgb(&big, 40, 40).unwrap()).unwrap();
    check(&dev, PixelFormat::XRGB8888, 64, 16, 16, |x, y| Some(big[(y * 40 + x) as usize]));
}

#[test]
fn panning_virtual_size_uses_the_visible_mode() {
    // A double-height virtual screen; only the visible top half is ours.
    let (_s, sysfs, dev) = fake_fb(8, 12, 32, 32, Some("U:8x6p-60\n"));
    let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    assert_eq!(Present::size(&fb).unwrap(), (8, 6));
    fb.clear(0x123456).unwrap();
    let bytes = std::fs::read(&dev).unwrap();
    assert!(bytes[..6 * 32].chunks(4).all(|p| p == [0x56, 0x34, 0x12, 0]));
    assert!(bytes[6 * 32..].iter().all(|&b| b == 0xAA), "the off-screen half is untouched");
}

#[test]
fn works_through_the_present_trait() {
    fn draw(target: &mut dyn Present) -> protolith::Result<()> {
        let (w, h) = target.size()?;
        let px = vec![0x00ff_0000u32; (w * h) as usize];
        target.present(&Frame::xrgb(&px, w, h)?)
    }
    let (_s, sysfs, dev) = fake_fb(4, 4, 16, 8, None);
    let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    draw(&mut fb).unwrap();
    check(&dev, PixelFormat::RGB565, 8, 4, 4, |_, _| Some(0xff0000));
}

#[test]
fn clean_errors() {
    let missing = std::env::temp_dir().join(format!("protolith-definitely-missing-{}", std::process::id()));
    assert!(matches!(Framebuffer::open_paths(&missing, &missing), Err(Error::Io(_))));

    let (_s, sysfs, dev) = fake_fb(4, 4, 8, 4, None);
    assert!(matches!(Framebuffer::open_paths(&sysfs, &dev), Err(Error::Unsupported(_))), "8 bpp palette");

    let (_s2, sysfs, _) = fake_fb(4, 4, 32, 16, None);
    assert!(matches!(Framebuffer::open_paths(&sysfs, &missing), Err(Error::Io(_))), "no device node");

    std::fs::write(sysfs.join("stride"), "8\n").unwrap();
    assert!(matches!(Framebuffer::open_paths(&sysfs, &missing), Err(Error::Protocol(_))), "stride shorter than a row");
}

#[test]
fn the_current_mode_wins_over_the_mode_list() {
    // `modes` lists the preferred 8x12 first; `mode` says 8x6 is in use.
    let (_s, sysfs, dev) = fake_fb_with(8, 12, 32, 32, &[("modes", Some("U:8x12p-60\nU:8x6p-60\n")), ("mode", Some("U:8x6p-60\n"))]);
    let fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    assert_eq!(Present::size(&fb).unwrap(), (8, 6));
}

#[test]
fn presents_land_at_the_current_pan_offset() {
    let (_s, sysfs, dev) = fake_fb_with(8, 12, 32, 32, &[("mode", Some("U:8x6p-60\n")), ("pan", Some("0,6\n"))]);
    let mut fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    fb.clear(0x0000ff).unwrap();
    let bytes = std::fs::read(&dev).unwrap();
    assert!(bytes[..6 * 32].iter().all(|&b| b == 0xAA), "the panned-away half is untouched");
    assert!(bytes[6 * 32..].chunks(4).all(|p| p == [0xff, 0, 0, 0]));

    // The console scrolls back to 0,0: the next present follows it.
    std::fs::write(sysfs.join("pan"), "0,0\n").unwrap();
    let px = vec![0x00ff00u32; 8 * 6];
    fb.present_rect(&Frame::xrgb(&px, 8, 6).unwrap(), Rect::new(2, 1, 3, 2)).unwrap();
    let bytes = std::fs::read(&dev).unwrap();
    assert_eq!(&bytes[32 + 8..32 + 12], &[0, 0xff, 0, 0]);
}

#[test]
#[cfg(feature = "staging")]
fn polling_clipped_rows_preserves_pan_padding_and_damage_gaps() {
    const W: u32 = 67;
    const H: u32 = 7;
    let (_s, sysfs, dev) = fake_fb_with(W, 2 * H, 16, 144, &[("mode", Some("U:67x7p-60\n")), ("pan", Some("0,0\n"))]);
    let fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    let original = std::fs::read(&dev).unwrap();
    let pixels = pattern(W, H);
    let source = Frame::xrgb(&pixels, W, H).unwrap();
    let mut p = protolith::Pending::default();
    for x in 0..65 {
        fb.stage(&mut p, &source, Rect::new(x, 0, 1, 1)).unwrap();
    }
    let mut calls = 0;
    assert!(fb.stage_rows(&mut p, &source, source.bounds(), 0, |_| panic!("invalid budget")).is_err());
    fb.stage_rows(&mut p, &source, Rect::new(-1, 1, 66, 5), 2, |_| {
        calls += 1;
        assert_eq!(std::fs::read(&dev).unwrap(), original);
        Ok(())
    })
    .unwrap();
    assert_eq!(calls, 2);
    for y in 1..6 {
        fb.stage(&mut p, &source, Rect::new(65, y, 2, 1)).unwrap();
    }
    assert_eq!(std::fs::read(&dev).unwrap(), original);
    std::fs::write(sysfs.join("pan"), "0,7\n").unwrap();
    assert!(fb.publish_batch(&p, 0).is_err());
    assert_eq!(std::fs::read(&dev).unwrap(), original);
    fb.publish(p).unwrap();
    check(&dev, fb.pixel_format(), 144, W, 2 * H, |x, y| {
        let r = y.checked_sub(H)?;
        (r < 6 && (r != 0 || x < 65)).then(|| pixels[(r * W + x) as usize])
    });
}

#[test]
#[cfg(feature = "staging")]
fn contiguous_full_rows_combine_but_skip_gaps_and_take_the_newest_write() {
    let (_s, sysfs, dev) = fake_fb(4, 72, 16, 8, None);
    let fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    let red = vec![0xff0000; 4 * 72];
    let frame = Frame::xrgb(&red, 4, 72).unwrap();
    let mut pending = protolith::Pending::default();
    for y in 0..72 {
        if y != 67 {
            fb.stage(&mut pending, &frame, Rect::new(0, y, 4, 1)).unwrap();
        }
    }
    let green = vec![0x00ff00; 4 * 72];
    fb.stage(&mut pending, &Frame::xrgb(&green, 4, 72).unwrap(), Rect::new(1, 68, 1, 3)).unwrap();
    fb.publish(pending).unwrap();
    check(&dev, fb.pixel_format(), 8, 4, 72, |x, y| {
        if y == 67 {
            None
        } else if x == 1 && (68..71).contains(&y) {
            Some(0x00ff00)
        } else {
            Some(0xff0000)
        }
    });
}

#[cfg(feature = "staging")]
#[test]
fn cancelled_conversion_discards_earlier_damage() {
    let (_s, sysfs, dev) = fake_fb(2, 2, 16, 4, None);
    let fb = Framebuffer::open_paths(&sysfs, &dev).unwrap();
    let before = std::fs::read(&dev).unwrap();
    let frame = Frame::xrgb(&[0xff0000; 4], 2, 2).unwrap();
    let mut p = protolith::Pending::default();
    let area = Rect::from_size(2, 2);
    fb.stage(&mut p, &frame, area).unwrap();
    let error = fb.stage_rows(&mut p, &frame, area, 1, |_| Err(Error::InvalidArgument("cancel".into()))).unwrap_err();
    assert!(matches!(error, Error::InvalidArgument(reason) if reason == "cancel"));
    fb.publish(p).unwrap();
    assert_eq!(std::fs::read(dev).unwrap(), before);
}

#[cfg(feature = "staging")]
#[test]
fn identical_layout_cannot_redirect_staged_pixels() {
    let (_a, sys_a, dev_a) = fake_fb(2, 2, 16, 4, None);
    let (_b, sys_b, dev_b) = fake_fb(2, 2, 16, 4, None);
    let a = Framebuffer::open_paths(&sys_a, &dev_a).unwrap();
    let b = Framebuffer::open_paths(&sys_b, &dev_b).unwrap();
    let before = std::fs::read(&dev_b).unwrap();
    let frame = Frame::xrgb(&[0xff0000; 4], 2, 2).unwrap();
    let mut p = protolith::Pending::default();
    let area = Rect::from_size(2, 2);
    a.stage(&mut p, &frame, area).unwrap();
    assert!(b.stage(&mut p, &frame, area).is_err());
    assert!(b.publish(p).is_err());
    assert_eq!(std::fs::read(dev_b).unwrap(), before);
}
