//! Page and widget text from the same borrowed one-bit masks.
//!
//! Measure and draw with the same [`Face`]. [`Face::draw`] positions by the
//! baseline, whereas the older [`Font`] trait starts at the top of a line.
//! The page API accumulates 1/64-pixel advances. Integer strikes round the
//! pen to the nearest pixel (ties up). Mono samples at pixel centers after
//! fitting its cell to the requested em, including any synthetic slant.
//! The widget trait rounds each individual advance to a whole pixel.

use super::Font;
use crate::{canvas::Canvas, Rect};

#[cfg(feature = "page-x11")]
pub mod server;
#[cfg(feature = "page-x11")]
pub use server::Server;

/// Requested generic typeface.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Family {
    /// Proportional sans serif.
    Sans,
    /// Proportional serif.
    Serif,
    /// Fixed-pitch.
    Mono,
}

/// Pixel size after the host has applied its zoom policy.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Request {
    /// Generic family.
    pub family: Family,
    /// Em size in 1/64 px. Zero suppresses all ink and advance.
    pub size_64: u32,
    /// Prefer heavy strokes.
    pub bold: bool,
    /// Prefer italic or oblique forms.
    pub italic: bool,
}

impl Request {
    /// Nearest whole pixel (ties up), capped at 128 for strike selection.
    pub fn pixels(self) -> u32 {
        (self.size_64.saturating_add(32) / 64).min(128)
    }
}

/// Origin of the resolved strike.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Source {
    /// Program data, independent of DISPLAY.
    Builtin,
    /// A private copy of masks from an X11 core font.
    Server,
}

/// Line metrics and the chosen strike.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Metrics {
    /// Native strike size in pixels before integer enlargement.
    pub size: u16,
    /// Integer enlargement (nearest whole factor for mono). Zero denotes
    /// an empty run. Use [`Glyph::for_each_run`] for exact raster geometry.
    pub scale: u8,
    /// Distance above the baseline in 1/64 px after enlargement.
    pub ascent_64: i32,
    /// Distance below the baseline in 1/64 px after enlargement.
    pub descent_64: i32,
    /// Provider used by the face.
    pub source: Source,
    /// Another family, style or provider was substituted.
    pub fallback: bool,
    /// Compare when reusing a layout. A changed key calls for remeasurement.
    pub key: u64,
}

/// One native monochrome mask. Its rows borrow the face. Copy the rows
/// before releasing the face if a foreign painter needs longer ownership.
#[derive(Clone, Copy, Debug)]
pub struct Glyph<'a> {
    /// Horizontal offset from the pen in native pixels.
    pub left: i16,
    /// Top relative to the baseline in native pixels (positive down).
    pub top: i16,
    /// Mask width before enlargement.
    pub width: u16,
    /// Mask height before enlargement.
    pub height: u16,
    /// Bytes per row. Rows are packed independently.
    pub stride: usize,
    /// Top row first, high bit at the left. Blank glyphs may have zero-filled rows.
    pub rows: &'a [u8],
    /// Scaled advance in 1/64 px.
    pub advance_64: i32,
    /// The requested character did not have a mask.
    pub replacement: bool,
    /// Integer enlargement, rounded for mono. [`Self::for_each_run`]
    /// accounts for fractional scaling and italic cell positions.
    pub scale: u8,
    #[cfg(feature = "page-mono")]
    cell: Option<(i32, bool)>,
}

#[cfg(feature = "page-x11")]
struct Mask {
    ch: char,
    left: i16,
    top: i16,
    width: u16,
    height: u16,
    advance_64: i32,
    bits: Vec<u8>,
}

#[derive(Clone)]
enum Strike {
    #[cfg(any(feature = "page-sans", feature = "page-serif"))]
    Table(&'static [u8], bool),
    #[cfg(feature = "page-mono")]
    Cell(super::Terminus, i32, bool),
    #[cfg(feature = "page-x11")]
    Live(std::sync::Arc<Vec<Mask>>),
}

/// A resolved strike. Measurement and drawing do not contact the server.
#[derive(Clone)]
pub struct Face {
    metrics: Metrics,
    strike: Strike,
    fallback: bool,
}

/// Choose a compiled-in face, even when a server is available.
///
/// Ties prefer the smaller strike at the lowest scale. Enlargement starts
/// above 36 px. A disabled family falls back to sans, then serif, then mono.
pub fn builtin(request: Request) -> Face {
    #[cfg(feature = "page-sans")]
    if request.family == Family::Sans {
        return proportional(request, Family::Sans, include_bytes!("data/sans.bin"));
    }
    #[cfg(feature = "page-serif")]
    if request.family == Family::Serif {
        return proportional(request, Family::Serif, include_bytes!("data/serif.bin"));
    }
    #[cfg(feature = "page-mono")]
    if request.family == Family::Mono {
        return mono(request);
    }
    #[cfg(feature = "page-sans")]
    return proportional(request, Family::Sans, include_bytes!("data/sans.bin"));
    #[cfg(all(not(feature = "page-sans"), feature = "page-serif"))]
    return proportional(request, Family::Serif, include_bytes!("data/serif.bin"));
    #[cfg(not(any(feature = "page-sans", feature = "page-serif")))]
    mono(request)
}

#[cfg(feature = "page-mono")]
fn mono(request: Request) -> Face {
    let font = if request.bold { super::Terminus::BOLD_16 } else { super::Terminus::REGULAR_16 };
    let em = request.size_64.min(128 * 64) as i32;
    let scale = if em == 0 { 0 } else { ((request.pixels() + 8) / 16).max(1) as u8 };
    let key = (1 << 48) | ((request.bold as u64) << 32) | ((request.italic as u64) << 33) | em as u64;
    let metrics =
        Metrics { size: 16, scale, ascent_64: em * 3 / 4, descent_64: em - em * 3 / 4, source: Source::Builtin, fallback: request.family != Family::Mono, key };
    Face { metrics, strike: Strike::Cell(font, em, request.italic), fallback: false }
}

#[cfg(any(feature = "page-sans", feature = "page-serif"))]
const RECORDS: usize = 219 * 8;

#[cfg(any(feature = "page-sans", feature = "page-serif"))]
fn word(data: &[u8]) -> usize {
    u16::from_le_bytes([data[0], data[1]]) as usize
}

#[cfg(any(feature = "page-sans", feature = "page-serif"))]
fn proportional(request: Request, family: Family, mut data: &'static [u8]) -> Face {
    let style = usize::from(request.bold) * 2 + usize::from(request.italic);
    // Packed in style order (R, I, B, BI); the selected group has nine strikes.
    let mut strikes = [data; 9];
    for index in 0..(style + 1) * 9 {
        let (strike, rest) = data.split_at(5 + RECORDS + word(&data[3..]));
        strikes[index % 9] = strike;
        data = rest;
    }
    let target = request.pixels();
    // Scale first, then size: min_by_key keeps the first equal candidate.
    let scales = if target > 36 { 16 } else { 1 };
    let (strike, scale) = (1..=scales).flat_map(|k| strikes.iter().map(move |&s| (s, k))).min_by_key(|(s, k)| (u32::from(s[0]) * k).abs_diff(target)).unwrap();
    let scale = if request.size_64 == 0 { 0 } else { scale as u8 };
    let unit = i32::from(scale) * 64;
    let key = ((family as u64) << 32) | ((style as u64) << 16) | (u64::from(strike[0]) << 8) | u64::from(scale);
    let metrics = Metrics {
        size: strike[0].into(),
        scale,
        ascent_64: i32::from(strike[1]) * unit,
        descent_64: i32::from(strike[2]) * unit,
        source: Source::Builtin,
        fallback: request.family != family,
        key,
    };
    Face { metrics, strike: Strike::Table(&strike[5..], family == Family::Serif && style == 0), fallback: false }
}

impl Face {
    /// Inspect the selected strike and scaled line metrics.
    pub fn metrics(&self) -> Metrics {
        Metrics { fallback: self.metrics.fallback || self.fallback, ..self.metrics }
    }

    /// Bytes reserved by this face for owned mask records and their row data.
    /// Shared static assets require no owned storage.
    pub fn storage_bytes(&self) -> usize {
        match &self.strike {
            #[cfg(feature = "page-x11")]
            Strike::Live(masks) => masks.capacity() * std::mem::size_of::<Mask>() + masks.iter().map(|m| m.bits.capacity()).sum::<usize>(),
            _ => 0,
        }
    }

    #[cfg(feature = "page-x11")]
    fn server(request: Request, size: u16, scale: u8, ascent: i16, descent: i16, masks: Vec<Mask>, key: u64) -> Face {
        let scale = if request.size_64 == 0 { 0 } else { scale };
        let unit = i32::from(scale) * 64;
        let metrics =
            Metrics { size, scale, ascent_64: i32::from(ascent) * unit, descent_64: i32::from(descent) * unit, source: Source::Server, fallback: false, key };
        Face { metrics, strike: Strike::Live(std::sync::Arc::new(masks)), fallback: false }
    }

    /// Borrow a baseline-relative glyph. A missing character gets the face's replacement.
    pub fn glyph(&self, ch: char) -> Glyph<'_> {
        let scale = self.metrics.scale;
        if scale == 0 {
            return Glyph {
                left: 0,
                top: 0,
                width: 0,
                height: 0,
                stride: 0,
                rows: &[],
                advance_64: 0,
                replacement: false,
                scale,
                #[cfg(feature = "page-mono")]
                cell: None,
            };
        }
        #[cfg(any(feature = "page-sans", feature = "page-serif", feature = "page-x11"))]
        let factor = i32::from(scale);
        match &self.strike {
            #[cfg(any(feature = "page-sans", feature = "page-serif"))]
            Strike::Table(data, primes) => {
                const EXTRA: &str = "ĆćČčĐđŠšŽžŒœŸ–—‘’‚“”„•…′″€−�";
                let index = match ch {
                    ' '..='~' => ch as usize - 32,
                    '\u{a0}'..='ÿ' => ch as usize - 160 + 95,
                    _ => 191 + EXTRA.chars().position(|c| c == ch).unwrap_or(27),
                };
                let record = &data[index * 8..];
                let width = u16::from(record[6]);
                let height = u16::from(record[7]);
                let stride = usize::from(width).div_ceil(8);
                let offset = RECORDS + word(record);
                let rows = &data[offset..offset + stride * usize::from(height)];
                let replacement = index == 218 || (!primes && matches!(ch, '′' | '″'));
                Glyph {
                    left: i16::from(record[4] as i8),
                    top: i16::from(record[5] as i8),
                    width,
                    height,
                    stride,
                    rows,
                    advance_64: word(&record[2..]) as i32 * factor,
                    replacement,
                    scale,
                    #[cfg(feature = "page-mono")]
                    cell: None,
                }
            }
            #[cfg(feature = "page-mono")]
            Strike::Cell(font, em, italic) => {
                const BOX: [u8; 16] = [0, 126, 66, 66, 66, 66, 66, 66, 66, 66, 66, 66, 66, 66, 126, 0];
                let rows = font.glyph(ch);
                Glyph {
                    left: 0,
                    top: -12,
                    width: 8,
                    height: 16,
                    stride: 1,
                    rows: rows.unwrap_or(&BOX),
                    advance_64: *em / 2,
                    cell: Some((*em, *italic)),
                    replacement: rows.is_none(),
                    scale,
                }
            }
            #[cfg(feature = "page-x11")]
            Strike::Live(masks) => {
                let found = masks.iter().find(|m| m.ch == ch);
                let mask = found.or_else(|| masks.iter().find(|m| m.ch == '�')).expect("server face has a replacement");
                Glyph {
                    left: mask.left,
                    top: mask.top,
                    width: mask.width,
                    height: mask.height,
                    stride: usize::from(mask.width).div_ceil(8),
                    rows: &mask.bits,
                    advance_64: mask.advance_64 * factor,
                    replacement: found.is_none() || ch == '\u{fffd}',
                    cell: None,
                    scale,
                }
            }
        }
    }

    /// Width of one line in 1/64 px. No kerning or shaping.
    pub fn measure_64(&self, text: &str) -> i64 {
        text.chars().fold(0_i64, |pen, ch| pen.saturating_add(self.glyph(ch).advance_64.into()))
    }

    /// Paint one line starting at (`x`, `baseline`). Return its advance in 1/64 px.
    pub fn draw(&self, canvas: &mut Canvas, text: &str, x: i32, baseline: i32, color: u32) -> i64 {
        let mut pen = 0_i64;
        for ch in text.chars() {
            let g = self.glyph(ch);
            g.for_each_run(pen.saturating_add(i64::from(x) * 64), baseline, |r| canvas.fill_rect(r, color));
            pen = pen.saturating_add(i64::from(g.advance_64));
        }
        pen
    }
}

impl Glyph<'_> {
    /// Emit nonempty ink rectangles in device pixels for an external painter.
    /// `pen_64` is the x position in 1/64 pixels, `baseline` is in whole
    /// pixels. The caller clips each rectangle to its paint band. Advancing
    /// by [`Self::advance_64`] reproduces [`Face::draw`] without a canvas.
    pub fn for_each_run(&self, pen_64: i64, baseline: i32, mut emit: impl FnMut(Rect)) {
        if self.stride == 0 || self.scale == 0 {
            return;
        }
        let k = i32::from(self.scale);
        let origin = pen_64 >> 6;
        let phase = (pen_64 & 63) as i32;
        for (row, bytes) in self.rows.chunks_exact(self.stride).enumerate() {
            let row = row as i32;
            let (y, height) = ((i32::from(self.top) + row) * k, k);
            #[cfg(feature = "page-mono")]
            let (y, height) = if let Some((em, _)) = self.cell {
                // A native row is em/16 pixels. Sample cell edges at pixel
                // centers: ceil(edge - 1/2). Include fractional ascent.
                let start = row * em - (em * 3 / 4) * 16;
                let y = (start + 511) >> 10;
                let height = ((start + em + 511) >> 10) - y;
                if height == 0 {
                    continue;
                }
                (y, height)
            } else {
                (y, height)
            };
            let edge = |column: i32| {
                #[cfg(feature = "page-mono")]
                if let Some((em, italic)) = self.cell {
                    // The italic shear shifts each row by (12-row)/5
                    // native columns, before scaling and pen rounding.
                    let shift = if italic { 12 - row } else { 0 };
                    return (phase * 80 + (5 * column + shift) * em + 2559).div_euclid(5120);
                }
                (phase >> 5) + (i32::from(self.left) + column) * k
            };
            let ink = |col: i32| bytes[col as usize / 8] & (128 >> (col % 8)) != 0;
            let mut col = 0;
            while col < i32::from(self.width) {
                if !ink(col) {
                    col += 1;
                    continue;
                }
                let left = edge(col);
                col += 1;
                while col < i32::from(self.width) && ink(col) {
                    col += 1;
                }
                let width = edge(col) - left;
                if let (Ok(x), Some(y)) = (i32::try_from(origin + i64::from(left)), baseline.checked_add(y)) {
                    if width > 0 {
                        emit(Rect::new(x, y, width as u32, height as u32));
                    }
                }
            }
        }
    }
}

impl Font for Face {
    fn line_height(&self) -> u32 {
        ((self.metrics.ascent_64 + self.metrics.descent_64).max(0) as u32).div_ceil(64)
    }

    fn advance(&self, ch: char) -> u32 {
        ((self.glyph(ch).advance_64.saturating_add(32) >> 6).max(0)) as u32
    }

    fn draw_char(&self, canvas: &mut Canvas, ch: char, x: i32, y: i32, color: u32) -> u32 {
        let baseline = y.saturating_add((self.metrics.ascent_64 + 32) >> 6);
        self.draw(canvas, ch.encode_utf8(&mut [0; 4]), x, baseline, color);
        self.advance(ch)
    }
}
