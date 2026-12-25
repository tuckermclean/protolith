//! X11 core fonts. Capture glyphs once, then paint from local memory.
use super::{builtin, Face, Mask, Request};
use crate::x11::{
    proto::{request, ReadLe, Req},
    Client,
};
use crate::{ByteOrder, Error, Rect, Result};
use std::collections::VecDeque;
use std::hash::{Hash, Hasher};

struct Entry {
    name: Box<str>,
    request: Request,
    face: Face,
}

impl Entry {
    fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.name.len() + self.face.storage_bytes()
    }
}

/// A cache of X core fonts on one existing display connection.
///
/// The budget covers retained face data, keys and entry metadata, excluding
/// allocator overhead, temporary replies and faces held by the application.
/// Loading snapshots a complete strike. No server resources survive loading.
/// A returned face can outlive this cache and the X connection.
pub struct Server<'a> {
    client: &'a mut Client,
    cache: VecDeque<Entry>,
    budget: usize,
    used: usize,
    wire: usize,
    sent: usize,
}

impl<'a> Server<'a> {
    /// Borrow a connection and retain up to `budget` bytes. Zero disables caching.
    pub fn new(client: &'a mut Client, budget: usize) -> Self {
        Self { client, cache: VecDeque::new(), budget, used: 0, wire: 0, sent: 0 }
    }

    /// Bytes retained by the cache.
    pub fn cache_bytes(&self) -> usize {
        self.used
    }

    /// Core requests issued by this adapter, including cleanup.
    pub fn requests(&self) -> usize {
        self.sent
    }

    /// Request and successful reply bytes, excluding unrelated events.
    pub fn wire_bytes(&self) -> usize {
        self.wire
    }

    /// Forget cached fonts, for example after a server font-path change.
    pub fn clear(&mut self) {
        self.cache = VecDeque::new();
        self.used = 0;
    }

    fn send(&mut self, data: &[u8]) -> Result<()> {
        self.client.send(data)?;
        self.wire += data.len();
        self.sent += 1;
        Ok(())
    }

    fn reply(&mut self, data: &[u8]) -> Result<Vec<u8>> {
        let cookie = self.client.send_with_reply(data)?;
        self.wire += data.len();
        self.sent += 1;
        let reply = self.client.wait_reply(cookie)?;
        self.wire += reply.len();
        Ok(reply)
    }

    /// List up to 256 core font names matching an X11 pattern (`*` or `?`).
    pub fn list(&mut self, pattern: &str, limit: u16) -> Result<Vec<String>> {
        if limit == 0 || limit > 256 {
            return Err(Error::InvalidArgument("font list limit must be 1..=256".into()));
        }
        let len = name_length(pattern)?;
        let reply = self.reply(&Req::new(49, 0).u16(limit).u16(len).bytes(pattern.as_bytes()).finish())?;
        let count = reply.u16_at(8).filter(|&n| n <= limit).ok_or_else(malformed)?;
        let mut pos = 32;
        let mut result = Vec::new();
        for _ in 0..count {
            let len = usize::from(reply.u8_at(pos).ok_or_else(malformed)?);
            pos += 1;
            let name = reply.get(pos..pos + len).ok_or_else(malformed)?;
            result.push(name.iter().copied().map(char::from).collect());
            pos += len;
        }
        Ok(result)
    }

    /// Open a named strike, or use the built-in match on failure.
    /// Zero-size text always uses the empty built-in path.
    pub fn resolve(&mut self, pattern: &str, request: Request) -> Face {
        self.load(pattern, request).unwrap_or_else(|_| {
            let mut face = builtin(request);
            face.metrics.fallback = true;
            face
        })
    }

    /// Open an exact name, alias or XLFD pattern; report errors instead of falling back.
    /// The X server picks the first match. For a particular encoding or style
    /// select the complete name from [`Self::list`]. ISO8859-1 and ISO10646-1
    /// are supported. Metrics exceeding 128 pixels and temporary image
    /// replies larger than 8 MiB are rejected.
    pub fn load(&mut self, pattern: &str, request: Request) -> Result<Face> {
        if request.pixels() == 0 {
            return Ok(builtin(request));
        }
        let len = name_length(pattern)?;
        if let Some(i) = self.cache.iter().position(|e| &*e.name == pattern && e.request == request) {
            let entry = self.cache.remove(i).unwrap();
            let face = entry.face.clone();
            self.cache.push_back(entry);
            return Ok(face);
        }
        let font = self.client.generate_id()?;
        let first = self.client.last_sequence() + 1;
        let face = self.capture(font, pattern, len, request);
        // Failed OpenFont can cause a cascade of BadFont errors. Consume
        // only errors from our own requests, leaving queued events intact.
        let closed = self.send(&Req::new(46, 0).u32(font).finish());
        self.client.release_id(font);
        self.sent += 1;
        self.wire += 4;
        let checked = self.client.check_since(first);
        if checked.is_ok() {
            self.wire += 32;
        }
        self.client.discard_errors_since(first);
        let face = face?;
        closed?;
        checked?;
        let entry = Entry { name: pattern.into(), request, face: face.clone() };
        let bytes = entry.bytes();
        if bytes <= self.budget {
            while self.used > self.budget - bytes {
                self.used -= self.cache.pop_front().unwrap().bytes();
            }
            self.used += bytes;
            self.cache.push_back(entry);
        }
        Ok(face)
    }

    fn capture(&mut self, font: u32, pattern: &str, len: u16, request: Request) -> Result<Face> {
        self.send(&Req::new(45, 0).u32(font).u16(len).skip(2).bytes(pattern.as_bytes()).finish())?;
        let data = self.reply(&Req::new(47, 0).u32(font).finish())?;
        let info = FontInfo::parse(&data)?;
        // FONT (predefined atom 18) contains the actual XLFD even when
        // OpenFont took an alias such as "fixed".
        let atom = info.properties.chunks_exact(8).find(|p| p.u32_at(0) == Some(18)).and_then(|p| p.u32_at(4)).ok_or_else(malformed)?;
        let name = self.reply(&Req::new(17, 0).u32(atom).finish())?;
        let n = usize::from(name.u16_at(8).ok_or_else(malformed)?);
        let xlfd = name.get(32..32 + n).ok_or_else(malformed)?;
        let mut encoding = xlfd.rsplitn(3, |&b| b == b'-');
        let latin = match (encoding.next(), encoding.next()) {
            (Some(b"1"), Some(registry)) if registry.eq_ignore_ascii_case(b"iso8859") => true,
            (Some(b"1"), Some(registry)) if registry.eq_ignore_ascii_case(b"iso10646") => false,
            _ => return Err(Error::Unsupported("unknown X11 font encoding".into())),
        };
        let mut glyphs = info.glyphs(latin)?;
        let pixmap = self.client.generate_id()?;
        let gc = match self.client.generate_id() {
            Ok(gc) => gc,
            Err(e) => {
                self.client.release_id(pixmap);
                return Err(e);
            }
        };
        let result = self.rasterize(font, pixmap, gc, &mut glyphs);
        let free_gc = self.send(&request::free_gc(gc));
        let free_pixmap = self.send(&request::free_pixmap(pixmap));
        self.client.release_id(gc);
        self.client.release_id(pixmap);
        result?;
        free_gc?;
        free_pixmap?;
        let size = (info.ascent + info.descent) as u16;
        let scale = ((request.pixels() + u32::from(size) / 2) / u32::from(size)).clamp(1, 16) as u8;
        let mut key = std::collections::hash_map::DefaultHasher::new();
        xlfd.hash(&mut key);
        // Reply sequence numbers and atom IDs can change on reload.
        // Fingerprint the resolved mask data and metrics instead.
        (info.ascent, info.descent, scale).hash(&mut key);
        let mut masks = Vec::with_capacity(glyphs.len());
        for (_, m) in glyphs {
            (m.ch, m.left, m.top, m.width, m.height, m.advance_64, &m.bits).hash(&mut key);
            masks.push(m);
        }
        Ok(Face::server(request, size, scale, info.ascent, info.descent, masks, key.finish()))
    }

    // One private pixmap, one PolyText16 per visible glyph, one GetImage.
    // Render at the root depth: ZPixmap uses the ordinary screen format,
    // independent of depth-one bitmap scanline units and bitmap bit order.
    fn rasterize(&mut self, font: u32, pixmap: u32, gc: u32, glyphs: &mut [(u16, Mask)]) -> Result<()> {
        let root = self.client.screen().root;
        let depth = self.client.screen().root_depth;
        let fmt = self.client.setup().format(depth).ok_or_else(malformed)?;
        let order = self.client.setup().image_byte_order;
        if !matches!(fmt.bits_per_pixel, 8 | 16 | 24 | 32) || !matches!(fmt.scanline_pad, 8 | 16 | 32) {
            return Err(malformed());
        }
        let cols = 16;
        let w = glyphs.iter().map(|(_, m)| m.width).max().unwrap_or(0).max(1);
        let h = glyphs.iter().map(|(_, m)| m.height).max().unwrap_or(0).max(1);
        let width = w * cols;
        let height = h * (glyphs.len() as u16).div_ceil(cols);
        let stride = fmt.row_stride(width.into());
        // Bound temporary image readback independently of the LRU. The
        // largest useful 128px pages rarely contain 128×128 ink in every cell.
        if stride * usize::from(height) > 8 * 1024 * 1024 {
            return Err(Error::Unsupported("font atlas exceeds 8 MiB".into()));
        }
        self.send(&request::create_pixmap(pixmap, root, depth, width, height))?;
        self.send(&request::create_gc(gc, pixmap))?;
        self.send(&request::poly_fill_rectangle(pixmap, gc, &[Rect::from_size(width.into(), height.into())]))?;
        // ChangeGC: set foreground to one and install the queried font.
        self.send(&Req::new(56, 0).u32(gc).u32((1 << 2) | (1 << 14)).u32(1).u32(font).finish())?;
        let origin = |index: usize| (index as u16 % cols * w, index as u16 / cols * h);
        for (i, (code, mask)) in glyphs.iter().enumerate() {
            if mask.width == 0 || mask.height == 0 {
                continue;
            }
            let (x, y) = origin(i);
            // CHAR2B is high byte first regardless of the connection's byte order.
            let draw = Req::new(75, 0).u32(pixmap).u32(gc).i16(x as i16 - mask.left).i16(y as i16 - mask.top).u8(1).u8(0).bytes(&code.to_be_bytes()).finish();
            self.send(&draw)?;
        }
        let reply = self.reply(&request::get_image(pixmap, 0, 0, width, height))?;
        let (actual, _, data) = request::parse_image(&reply).ok_or_else(malformed)?;
        if actual != depth || data.len() < stride * usize::from(height) {
            return Err(malformed());
        }
        let bpp = usize::from(fmt.bits_per_pixel / 8);
        let low = if order == ByteOrder::LsbFirst { 0 } else { bpp - 1 };
        for (i, (_, mask)) in glyphs.iter_mut().enumerate() {
            let (x, y) = origin(i);
            let row_bytes = usize::from(mask.width).div_ceil(8);
            mask.bits.resize(row_bytes * usize::from(mask.height), 0);
            for row in 0..usize::from(mask.height) {
                let start = (usize::from(y) + row) * stride + usize::from(x) * bpp + low;
                for col in 0..usize::from(mask.width) {
                    if data[start + col * bpp] & 1 != 0 {
                        mask.bits[row * row_bytes + col / 8] |= 0x80 >> (col % 8);
                    }
                }
            }
        }
        Ok(())
    }
}

fn name_length(pattern: &str) -> Result<u16> {
    if pattern.is_empty() || pattern.len() > 255 || !pattern.is_ascii() || pattern.contains('\0') {
        return Err(Error::InvalidArgument("expected 1..=255 non-NUL ASCII font name bytes".into()));
    }
    Ok(pattern.len() as u16)
}

fn malformed() -> Error {
    Error::Protocol("invalid X11 core font data".into())
}

// QueryFont's character table is a rectangular matrix indexed by the
// high and low bytes. With no table a single metric applies throughout.
struct FontInfo<'a> {
    ascent: i16,
    descent: i16,
    default: u16,
    lo: u16,
    hi: u16,
    first: u8,
    last: u8,
    properties: &'a [u8],
    table: &'a [u8],
    common: &'a [u8],
}

impl<'a> FontInfo<'a> {
    fn parse(data: &'a [u8]) -> Result<Self> {
        let count = data.u32_at(56).ok_or_else(malformed)?;
        let ascent = data.i16_at(52).ok_or_else(malformed)?;
        let descent = data.i16_at(54).ok_or_else(malformed)?;
        let lo = data.u16_at(40).ok_or_else(malformed)?;
        let hi = data.u16_at(42).ok_or_else(malformed)?;
        let first = data[49];
        let last = data[50];
        if lo > hi || hi > 255 || first > last || !(0..=128).contains(&ascent) || !(0..=128).contains(&descent) || ascent + descent == 0 {
            return Err(malformed());
        }
        let cells = u32::from(hi - lo + 1) * (u32::from(last - first) + 1);
        if count != 0 && count != cells {
            return Err(malformed());
        }
        let props_end = 60 + usize::from(data.u16_at(46).ok_or_else(malformed)?) * 8;
        let properties = data.get(60..props_end).ok_or_else(malformed)?;
        let table = &data[props_end..];
        if table.len() != count as usize * 12 {
            return Err(malformed());
        }
        Ok(Self { ascent, descent, lo, hi, first, last, default: data.u16_at(44).ok_or_else(malformed)?, properties, table, common: &data[8..20] })
    }

    fn metric(&self, code: u16) -> Option<&[u8]> {
        let [row, col] = code.to_be_bytes();
        let col = u16::from(col);
        if !(self.lo..=self.hi).contains(&col) || !(self.first..=self.last).contains(&row) {
            return None;
        }
        if self.table.is_empty() {
            return Some(self.common);
        }
        let index = usize::from(row - self.first) * usize::from(self.hi - self.lo + 1) + usize::from(col - self.lo);
        let metric = self.table.get(index * 12..index * 12 + 12)?;
        metric.iter().any(|&v| v != 0).then_some(metric)
    }

    fn glyphs(&self, latin: bool) -> Result<Vec<(u16, Mask)>> {
        let mut glyphs = Vec::new();
        let extras = "ĆćČčĐđŠšŽžŒœŸ–—‘’‚“”„•…′″€−";
        let chars = (' '..='~').chain('\u{a0}'..='ÿ').chain(extras.chars().filter(|_| !latin)).chain(['�']);
        for ch in chars {
            let code = if ch == '�' {
                if self.metric(self.default).is_some() {
                    self.default
                } else {
                    u16::from(b'?')
                }
            } else {
                ch as u16
            };
            let Some(info) = self.metric(code) else { continue };
            let left = info.i16_at(0).ok_or_else(malformed)?;
            let right = info.i16_at(2).ok_or_else(malformed)?;
            let advance = info.i16_at(4).ok_or_else(malformed)?;
            let ascent = info.i16_at(6).ok_or_else(malformed)?;
            let descent = info.i16_at(8).ok_or_else(malformed)?;
            let width = i32::from(right) - i32::from(left);
            let height = i32::from(ascent) + i32::from(descent);
            if !(0..=128).contains(&width)
                || !(0..=128).contains(&height)
                || !(-128..=128).contains(&left)
                || !(-128..=128).contains(&ascent)
                || !(-128..=128).contains(&advance)
            {
                return Err(malformed());
            }
            glyphs.push((
                code,
                Mask { ch, left, top: -ascent, width: width as u16, height: height as u16, advance_64: i32::from(advance) * 64, bits: Vec::new() },
            ));
        }
        if !glyphs.iter().any(|(_, m)| m.ch == '�') {
            return Err(malformed());
        }
        Ok(glyphs)
    }
}

#[cfg(test)]
#[path = "tests/bounds.rs"]
mod tests;
