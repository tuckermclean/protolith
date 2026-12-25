use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

use super::{req, Auth, Connection, Rect, WindowId};

pub(crate) struct Xvfb {
    child: Child,
    pub(crate) display: u32,
    _auth: Option<TempFile>,
}

impl Drop for Xvfb {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub(crate) struct TempFile(pub(crate) std::path::PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Start Xvfb with `depth` and extra arguments; `None` (test skipped) if
/// Xvfb is not installed.
pub(crate) fn xvfb(depth: u8, extra: &[&str], auth: Option<TempFile>) -> Option<Xvfb> {
    let screen = format!("640x480x{depth}");
    let listen = if extra.contains(&"-listen") { &[][..] } else { &["-nolisten", "tcp"][..] };
    let spawned =
        Command::new("Xvfb").args(["-displayfd", "1", "-screen", "0", &screen]).args(listen).args(extra).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            if std::env::var_os("PROTOLITH_REQUIRE_XVFB").is_some() {
                panic!("Xvfb is required but could not be started: {e}");
            }
            eprintln!("skipping: Xvfb not available ({e})");
            return None;
        }
    };
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).expect("Xvfb display number");
    let display = line.trim().parse().unwrap_or_else(|_| panic!("Xvfb printed {line:?}"));
    Some(Xvfb { child, display, _auth: auth })
}

pub(crate) fn name(x: &Xvfb) -> String {
    format!(":{}", x.display)
}

pub(crate) fn open(x: &Xvfb) -> Connection {
    Connection::open_display(&name(x), Some(Auth::none())).expect("connect to Xvfb")
}

/// Read the window's on-screen pixels with GetImage, as `0x00RRGGBB`.
pub(crate) fn screen_pixels(conn: &mut Connection, win: WindowId, area: Rect) -> Vec<u32> {
    let fmt = conn.pixel_format();
    let depth = conn.depth();
    let c = conn.client();
    let reply = c.round_trip(&req::get_image(win.xid(), area.x as i16, area.y as i16, area.width as u16, area.height as u16)).expect("GetImage");
    let (_, _, data) = req::parse_image(&reply).unwrap();
    let stride = c.setup().format(depth).unwrap().row_stride(area.width);
    let bpp = fmt.bytes_per_pixel();
    let mut out = Vec::new();
    for y in 0..area.height as usize {
        for x in 0..area.width as usize {
            out.push(fmt.unpack(fmt.load(&data[y * stride + x * bpp..]).unwrap()));
        }
    }
    out
}
